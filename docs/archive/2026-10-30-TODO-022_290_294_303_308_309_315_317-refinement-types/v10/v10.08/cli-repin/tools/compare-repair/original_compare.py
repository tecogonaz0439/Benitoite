#!/usr/bin/env python3
"""V10.08: 固定票だけから期待を凍結し、採取済み CLI の記録と比較する。

freeze は候補を起動しない。compare は出力から期待を補わない。
全行の本文と節全体を保全し、自動比較を通っても読解照合が未記入なら pending とする。
"""
import argparse
import base64
import hashlib
import html
import json
import re
import posixpath
from collections import Counter
from pathlib import Path

CANDIDATE = '5beeec48237a76ea28af6f566c295c8745fdfbb5'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')


def cells(line):
    # 表の区切りはコード内の | と区別する。
    out, start, ticks = [], 1, False
    for i, char in enumerate(line[1:], 1):
        if char == '`':
            ticks = not ticks
        elif char == '|' and not ticks and line[i-1] != '\\':
            out.append(line[start:i].strip())
            start = i + 1
    return out


def scalar(text):
    text = html.unescape(text)
    if text.startswith('"') and text.endswith('"'):
        return json.loads(text)
    # 固定票の文字列は JSON のエスケープを使う。Unicode 文字は保つ。
    return json.loads('"' + text.replace('"', '\\"') + '"')


def read_rows(path):
    lines = path.read_text().splitlines()
    starts = [(i, m.group(1)) for i, s in enumerate(lines)
              if (m := re.fullmatch(r'### (O\d+|DET-[LR]\d+)', s))]
    rows, sections = [], []
    for index, (start, section) in enumerate(starts):
        end = starts[index + 1][0] if index + 1 < len(starts) else len(lines)
        block = '\n'.join(lines[start:end]) + '\n'
        sections.append(dict(id=section, line=start+1, text=block))
        for line_index in range(start+1, end):
            logical = lines[line_index]
            if logical.startswith('|') and not logical.endswith('|'):
                cursor = line_index + 1
                while cursor < end and not logical.endswith('|'):
                    logical += '\n' + lines[cursor]
                    cursor += 1
            c = cells(logical) if logical.startswith('|') else []
            if len(c) not in (5, 6) or c[0] in ('ケース', '---'):
                continue
            name, inputs, env, argv, expectation = c[:5]
            raw_args = re.fullmatch(r'`(\[.*\])`', argv)
            args = json.loads(raw_args.group(1)) if raw_args else None
            kind = 'execute' if args is not None or 'シェバン' in argv else 'review'
            alias = None
            if args is None and re.fullmatch(r'(O\d+|DET-[LR]\d+)/.+', name):
                alias, kind = name, 'alias'
            if 'CLI 対象外' in expectation:
                kind = 'excluded'
            row = dict(id=section+'/'+name.split()[0], section=section, case=name.split()[0], case_label=name, line=line_index+1,
                       kind=kind, alias_of=alias, input=inputs, environment=env, argv=args,
                       argv_text=argv, expectation=expectation,
                       row_sha256=digest(logical.encode()))
            rows.append(row)
    return rows, sections


def assertions(row, repo, document):
    e, args = row['expectation'], row['argv'] or []
    a = []
    m = re.search(r'終了\s*([012])', e)
    if m:
        a.append(dict(op='exit', value=int(m[1])))
    elif '受理' in e:
        a.append(dict(op='exit', value=0))
    elif '拒否' in e:
        a.append(dict(op='exit', value=2))
    for stream in ('stdout', 'stderr'):
        if re.search(stream+r'\s*(?:は\s*)?空', e):
            a.append(dict(op='bytes', stream=stream, base64=''))
        m = re.search(stream+r'\s*(?:は\s*)?`([^`]+)`', e)
        if m:
            value = html.unescape(m[1])
            p = repo/value
            if p.is_file():
                data = p.read_bytes()
            else:
                try:
                    data = scalar(value).encode()
                except (ValueError, json.JSONDecodeError):
                    continue
            a.append(dict(op='bytes', stream=stream,
                          base64=base64.b64encode(data).decode()))
    codes = list(dict.fromkeys(re.findall(r'\b[ERW]\d{4}\b', e)))
    for code in codes:
        # 「Stop ではない」などの説明中の符号も原資料に保全するが、存在期待にはしない。
        a.append(dict(op='diagnostic', code=code))
    # 括弧内の全位置を採る。複数の位置を一件に縮めない。
    for m in re.finditer(r'\[(\d+),\s*(\d+)\)', e):
        before = e[:m.start()]
        files = re.findall(r'`([^`]+\.bnt)`|[、\s]([\w./-]+\.bnt)\s*\[', before)
        filename = next((x or y for x, y in reversed(files)), None)
        a.append(dict(op='position', start=int(m[1]), end=int(m[2]), file=filename,
                      code=codes[0] if len(codes) == 1 else None))
    # 元ソースとゴールデンが同じ名前の場合だけ全診断を直接対応させる。
    if 'ゴールデンを参照' in e:
        sources = re.findall(r'← `([^`]+\.bnt)`', row['input'])
        candidates = [repo/s for s in sources if (repo/s).with_suffix('.diag.json').is_file()]
        if len(candidates) == 1:
            source = candidates[0]
            expected = [json.loads(line) for line in source.with_suffix('.diag.json').read_text().splitlines() if line]
            a.append(dict(op='golden', diagnostics=expected))
    return a


LIMIT_KEYS = {'max-call-stack': 'maxCallStack', 'wasm-memory': 'wasmMemory',
              'wasm-fuel': 'wasmFuel', 'wasm-transfer': 'wasmTransfer'}


def size_bytes(text):
    m = re.fullmatch(r'(\d+)(B|KiB|MiB|GiB)?', text)
    return int(m[1]) * {'B': 1, 'KiB': 1024, 'MiB': 1024**2, 'GiB': 1024**3, None: 1}[m[2]] if m else None


def source_facts(row, repo, document):
    files = {}
    for dest, source in re.findall(r'`([^`]+)` ← `([^`]+)`', row['input']):
        p = (document.parent if source.startswith('cli-inputs/') else repo)/source
        if p.is_file():
            files[dest] = dict(source=source, sha256=digest(p.read_bytes()))
            if dest.endswith('.bnt'):
                files[dest]['text'] = p.read_text()
    row['source_files'] = files
    argv = row['argv'] or []
    # 単一入口だけをここで自動解決する。複数対象と文書例は節本文を用いた照合に残す。
    positional = [x for x in argv[1:] if isinstance(x, str) and not x.startswith('-')]
    if len(positional) != 1 or argv[0:1] not in (['check'], ['run'], ['test']):
        return
    cwd_m = re.match(r'`([^`]+)`', row['environment'])
    cwd = cwd_m[1] if cwd_m else '.'
    target = posixpath.normpath(posixpath.join(cwd, positional[0]))
    single = target.endswith('.bnt')
    directory = posixpath.dirname(target) if single else target
    entry = target if single else posixpath.normpath(directory+'/main.bnt')
    package = posixpath.normpath(directory+'/package.bnt')
    config_text = files.get(package, {}).get('text', '') if not single else ''
    row['entry_facts'] = dict(entry=entry, package=package if not single else None,
                              entryForm='singleFile' if single else 'project',
                              rootSource='entryParent' if single else 'projectRoot')
    config = dict(re.findall(r'^(proof-steps|max-call-stack|wasm-memory|wasm-fuel|wasm-transfer)\s+"([^"\n]+)"', config_text, re.M))
    # 全体の limits は解決の規則が固定済みであり、実測から値を採らない。
    defaults = {'max-call-stack': '1GiB', 'wasm-memory': '64MiB',
                'wasm-fuel': '10000000000', 'wasm-transfer': '256MiB', 'proof-steps': '100000'}
    selected = {}
    for key, default in defaults.items():
        value, source = config.get(key, default), ('entryPackage' if key in config else 'default')
        options = [x.split('=', 1)[1] for x in argv if isinstance(x, str) and x.startswith('--'+key+'=')]
        if options:
            value, source = options[-1], 'commandLine'
        n = size_bytes(value)
        if n is None or n == 0:
            continue
        if key == 'proof-steps':
            row['entry_proof_limit'] = dict(value=n, source=source)
        elif key == 'wasm-fuel':
            selected[LIMIT_KEYS[key]] = dict(value=n, source=source)
        else:
            selected[LIMIT_KEYS[key]] = dict(value=value, bytes=n, source=source)
    row['execution_limits'] = selected
    text = files.get(entry, {}).get('text', '')
    main = re.search(r'^function main\([^\n]*\)\s*->\s*(.+)$', text, re.M)
    if main:
        row['main_declaration'] = main[0]
        tail = main[1].split(' uses ', 1)
        if len(tail) == 1:
            row['main_expanded'] = []
        else:
            effects = re.findall(r'\b(?:Console|File|Process|Http|Time|Random|Assert|External)\.[A-Z]\w*', tail[1])
            if effects and 'IO.All' not in tail[1]:
                row['main_expanded'] = sorted(set(effects))
    functions = []
    for dest, details in files.items():
        text = details.get('text', '')
        for m in re.finditer(r'@proofSteps\((\d+)\)\s*function\s+(\w+)', text):
            functions.append(dict(file=dest, symbol=m[2], value=int(m[1]), source='function'))
    row['function_limits'] = functions


def freeze(args):
    repo, doc = args.repo.resolve(), args.document.resolve()
    rows, sections = read_rows(doc)
    hashes, missing, verification = {}, [], []
    for line in (doc.parent/'cli-inputs/sha256.tsv').read_text().splitlines():
        parts = line.split('\t')
        if parts == ['sha256', 'bytes', 'path']:
            continue
        if len(parts) != 3 or not re.fullmatch('[a-f0-9]{64}', parts[0]) or not parts[1].isdigit():
            raise SystemExit('入力台帳の行形式が異なる: '+repr(parts))
        sha, length, name = parts
        p = (doc.parent if name.startswith('cli-inputs/') else repo)/name
        actual = p.read_bytes() if p.is_file() else None
        okay = actual is not None and digest(actual) == sha and len(actual) == int(length)
        verification.append(dict(path=name, expected_sha256=sha, expected_bytes=int(length),
                                 actual_sha256=digest(actual) if actual is not None else None,
                                 actual_bytes=len(actual) if actual is not None else None, okay=okay))
        if not okay:
            missing.append(name)
        hashes[name] = sha
    if not hashes:
        raise SystemExit('入力台帳が0件である')
    for row in rows:
        row['assertions'] = assertions(row, repo, doc)
        source_facts(row, repo, doc)
    data = dict(version=1, candidate=CANDIDATE, document=str(doc),
                document_sha256=digest(doc.read_bytes()), repo=str(repo),
                input_hashes=hashes, input_failures=missing, ready=not missing,
                input_verification=verification, rows=rows, sections=sections,
                common_text=doc.read_text().split('## 型と契約')[0])
    save(args.output, data)
    print(json.dumps(dict(rows=len(rows), kinds=Counter(r['kind'] for r in rows),
                          sections=len(sections), assertions=sum(len(r['assertions']) for r in rows),
                          input_files=len(hashes), input_failures=missing,
                          ready=not missing, sha256=digest(args.output.read_bytes())), ensure_ascii=False))
    return 0 if not missing else 1


def walk(value):
    yield value
    if isinstance(value, dict):
        for child in value.values():
            yield from walk(child)
    elif isinstance(value, list):
        for child in value:
            yield from walk(child)


def normalize(value, root):
    if isinstance(value, str):
        return value.replace(root, '<root>') if root else value
    if isinstance(value, dict):
        return {k: normalize(v, root) for k, v in value.items()}
    if isinstance(value, list):
        return [normalize(v, root) for v in value]
    return value


def stream_bytes(obs, stream, base):
    if stream+'_file' in obs:
        path = Path(obs[stream+'_file'])
        return (path if path.is_absolute() else base/path).read_bytes()
    return obs.get(stream, '').encode()


def json_lines(raw):
    values = []
    for line in raw.splitlines():
        try:
            values.append(json.loads(line))
        except (json.JSONDecodeError, UnicodeDecodeError):
            pass
    return values


def comparable_diagnostic(value):
    # ゴールデンの testdata/… と配置先の差だけを正規化する。本文・位置は保つ。
    if isinstance(value, dict):
        return {key: (Path(v).name if key == 'file' and isinstance(v, str) else comparable_diagnostic(v))
                for key, v in value.items()}
    if isinstance(value, list):
        return [comparable_diagnostic(v) for v in value]
    return value


def check_row(row, obs, base, candidate, version_producer):
    failures, checked = [], []
    def require(name, okay, actual=None):
        checked.append(name)
        if not okay:
            failures.append(dict(check=name, actual=actual))
    root = obs.get('root', '')
    e, argv = row['expectation'], row['argv'] or []
    raw = {s: stream_bytes(obs, s, base) for s in ('stdout', 'stderr')}
    values = {s: normalize(json_lines(raw[s]), root) for s in raw}
    # runのstdoutはプログラムの値であり、JSONでも報告・診断として読まない。
    ordinary_run = argv[0:1] not in (['check'], ['test']) and row['section'] != 'O120'
    structured = dict(values, stdout=[] if ordinary_run else values['stdout'])
    all_objects = list(walk(structured))
    diagnostics = [v for v in all_objects if isinstance(v, dict) and 'code' in v and 'severity' in v]
    # 同じ報告の target/aggregate で反復している診断を二度数えない。
    diagnostics = list({json.dumps(v, sort_keys=True): v for v in diagnostics}.values())
    report = values['stdout'][0] if not ordinary_run and len(values['stdout']) == 1 else None
    preflight = next((v for v in values['stderr'] if isinstance(v, dict) and v.get('kind') == 'runPreflight'), None)
    require('採取時の異常がない', not obs.get('error'), obs.get('error'))
    if obs.get('exit_code') == 0:
        require('受理・正常終了時にエラー診断がない', not any(d.get('severity') == 'error' for d in diagnostics), diagnostics)
    first = re.search(r'先頭エラー(?:は)?\s*`?([EW]\d{4})', e)
    if first and diagnostics:
        errors = [d['code'] for d in diagnostics if d.get('severity') == 'error']
        require('先頭エラーの順序', bool(errors) and errors[0] == first[1], errors)
    count = re.search(r'([EW]\d{4})`?\s*(?:が|は)\s*(\d+)\s*件', e)
    if count:
        require('符号別の診断件数', sum(d['code'] == count[1] for d in diagnostics) == int(count[2]), diagnostics)
    for assertion in row['assertions']:
        op = assertion['op']
        if op == 'exit':
            require('終了状態', obs.get('exit_code') == assertion['value'], obs.get('exit_code'))
        elif op == 'bytes':
            actual = raw[assertion['stream']]
            if root:
                actual = actual.replace(root.encode(), b'<root>')
            require(assertion['stream']+' 全バイト', actual == base64.b64decode(assertion['base64']),
                    dict(bytes=len(actual), sha256=digest(actual)))
        elif op == 'diagnostic':
            code = assertion['code']
            # テキスト診断も符号は確認できる。主位置・本文は別項で確認する。
            require('診断 '+code, any(d['code'] == code for d in diagnostics)
                    or code.encode() in raw['stderr'], [d['code'] for d in diagnostics])
        elif op == 'position':
            matches = []
            for d in diagnostics:
                p = d.get('primary')
                if not isinstance(p, dict):
                    continue
                if assertion['code'] and d['code'] != assertion['code']:
                    continue
                if (p.get('start', {}).get('offset'), p.get('end', {}).get('offset')) != (assertion['start'], assertion['end']):
                    continue
                if assertion['file'] and not p.get('file', '').endswith(assertion['file']):
                    continue
                matches.append(p)
            # JSON 診断がないテキスト表示の位置は読解照合へ回す。
            if diagnostics:
                require('診断主位置 '+str(assertion), bool(matches), diagnostics)
        elif op == 'golden':
            actual = comparable_diagnostic(diagnostics)
            expected = comparable_diagnostic(assertion['diagnostics'])
            require('診断ゴールデン全文・主補助位置', actual == expected, actual)
    if '--report=json' in argv:
        require('stdout 単一 JSON・末尾 LF', len(values['stdout']) == 1 and raw['stdout'].endswith(b'\n'), raw['stdout'][:120].decode(errors='replace'))
        require('報告の stderr 空', raw['stderr'] == b'', raw['stderr'].decode(errors='replace'))
        require('報告は JSON object', isinstance(report, dict), report)
        if isinstance(report, dict):
            test = argv[0] == 'test'
            require('報告の種別', report.get('kind') == ('testCheckReport' if test else 'checkReport'), report.get('kind'))
            require('報告の版', report.get('schemaVersion') == (2 if '--doc' in argv else 1), report.get('schemaVersion'))
            require('非実行', report.get('executed') is False, report.get('executed'))
            if test:
                require('testCheckReport のトップに上限欄がない', 'limits' not in report and 'proofSteps' not in report)
                if '--doc' in argv:
                    targets = report.get('targets', [])
                    require('doc Target に上限欄がない', isinstance(targets, list) and all(isinstance(t, dict) and 'limits' not in t and 'proofSteps' not in t for t in targets))
            if obs.get('exit_code') in (0, 2) and '使用法' not in e:
                success = obs['exit_code'] == 0
                require('報告 status/complete', (report.get('status'), report.get('complete')) == ('ok' if success else 'checkError', success),
                        [report.get('status'), report.get('complete')])
    if '--preflight=json' in argv:
        absent = '実行前報告なし' in e
        require('実行前報告の有無', (preflight is None) == absent, preflight)
        if preflight is not None:
            require('実行前報告の版と非実行', preflight.get('schemaVersion') == 1 and preflight.get('executed') is False)
            # 採取器が子の終了前に受信した時刻を記録する。文字列保存順は使わない。
            timeline = obs.get('timeline', {})
            observed_before = obs.get('preflight_before_exit', timeline.get('preflight_before_exit'))
            if observed_before is not None:
                require('子の完了前の実行前報告', observed_before is True, timeline)
    # 正常な報告の producer はすべて同じビルドを指す。
    for value in all_objects:
        if not isinstance(value, dict) or 'producer' not in value:
            continue
        p = value['producer']
        require('producer 名前・版', p.get('name') == 'benitoite' and p.get('version') == '0.0.14', p)
        require('producer 候補 C', p.get('build', {}).get('commit') == candidate, p)
        if version_producer is not None:
            require('producer と版照会の一致', p == version_producer, p)
    proof_objects = []
    if '--report=json' in argv and isinstance(report, dict):
        if argv[0:1] == ['check']:
            proof_objects.append(report)
        elif argv[0:1] == ['test']:
            targets = report.get('targets', [])
            require('test 報告の targets は object の配列', isinstance(targets, list) and all(isinstance(t, dict) for t in targets), targets)
            if isinstance(targets, list):
                proof_objects.extend(t for t in targets if isinstance(t, dict))
    if preflight:
        proof_objects.append(preflight)
    m = re.search(r'proofSteps\.limit は ([\d,]+)・(\w+)', e)
    for obj in proof_objects:
        proof = obj.get('proofSteps')
        limits = obj.get('limits')
        if isinstance(limits, dict):
            require('各実行上限の入力設定と引数からの独立比較', limits == row.get('execution_limits', limits), limits)
        for null_key in ('limits', 'proofSteps'):
            if null_key+' は null' in e or 'limits と proofSteps は null' in e:
                require(null_key+' null', obj.get(null_key) is None, obj.get(null_key))
        if not isinstance(proof, dict):
            continue
        if 'entry_proof_limit' in row:
            require('入口 proofSteps.limit の入力設定と引数からの独立比較', proof.get('limit') == row['entry_proof_limit'], proof.get('limit'))
        if m:
            expected = dict(value=int(m[1].replace(',', '')), source=m[2])
            require('proofSteps.limit 固定値', proof.get('limit') == expected, proof.get('limit'))
        for function in row.get('function_limits', []):
            found = [f for f in proof.get('functions', []) if f.get('symbol') == function['symbol']
                     and f.get('location', {}).get('file', '').endswith(function['file'])]
            require('関数 '+function['symbol']+' の @proofSteps 上限', bool(found) and all(f.get('limit') == {k: function[k] for k in ('value', 'source')} for f in found), found)
    if obs.get('exit_code') == 0 and 'main_expanded' in row:
        mains = [v['main'] for v in all_objects if isinstance(v, dict) and isinstance(v.get('main'), dict)]
        for main in mains:
            require('入力宣言に対応する主関数 expanded', sorted(main.get('effects', {}).get('expanded', [])) == row['main_expanded'], main.get('effects'))
        if preflight:
            require('入力宣言に対応する実行前 declaredEffects', sorted(preflight.get('declaredEffects', [])) == row['main_expanded'], preflight.get('declaredEffects'))
    if '純粋' in e and obs.get('exit_code') == 0:
        mains = [v['main'] for v in all_objects if isinstance(v, dict) and isinstance(v.get('main'), dict)]
        if preflight:
            mains.append(preflight)
        for main in mains:
            effects = main.get('effects')
            if isinstance(effects, dict):
                require('純粋な主関数の expanded', effects.get('expanded') == [], effects)
    if row['section'] == 'O120' and report:
        case = row['case']
        if case == 'version':
            require('版照会', report.get('version') == '0.0.14' and report.get('schemaVersion') == 1
                    and report.get('kind') == 'version' and report.get('name') == 'benitoite', report)
            require('版照会のビルド候補', report.get('build', {}).get('commit') == candidate, report.get('build'))
            formats = {'version': [1], 'diagnostics': [1], 'testResults': [1, 2], 'checkReport': [1], 'testCheckReport': [1, 2],
                       'effectLimit': [1], 'loaderEnvironment': [1], 'skillList': [1], 'skillDocument': [1]}
            require('formats の九鍵と版', report.get('formats') == formats, report.get('formats'))
        elif case.startswith('skill-') and case != 'skill-list':
            require('Skill 本文の種別', report.get('kind') == 'skillDocument' and report.get('schemaVersion') == 1)
            require('Skill 論理名', report.get('name') == argv[-1], report.get('name'))
            text = report.get('text', '').encode()
            sha = re.search(r'SHA-256 `([a-f0-9]{64})`', e)
            require('候補実行前に固定した Skill 本文 SHA-256', bool(sha) and digest(text) == sha[1], digest(text))
    return dict(failures=failures, checked=checked,
                facts=dict(diagnostics=diagnostics, reports=values,
                           main_declaration=row.get('main_declaration'),
                           execution_limits=row.get('execution_limits'), entry_proof_limit=row.get('entry_proof_limit')),
                observation_sha256=digest(json.dumps(obs, sort_keys=True, ensure_ascii=False).encode()),
                stdout_sha256=digest(raw['stdout']), stderr_sha256=digest(raw['stderr']))


def compare(args):
    frozen = json.loads(args.expected.read_text())
    if not frozen.get('ready') or not frozen.get('input_hashes') or frozen.get('input_failures'):
        raise SystemExit('固定入力の前提が未充足: freeze の台帳照合を先に完了する')
    observations = [json.loads(line) for line in args.observations.read_text().splitlines() if line]
    by_id = {}
    for obs in observations:
        if obs['id'] in by_id:
            raise SystemExit('採取 ID の重複: '+obs['id'])
        by_id[obs['id']] = obs
    capture_rows = json.loads(args.capture_rows.read_text()) if args.capture_rows else []
    if isinstance(capture_rows, dict):
        capture_rows = capture_rows.get('rows', [])
    capture_aliases = {r['id']: r['alias_of'] for r in capture_rows if r.get('kind') == 'alias'}
    def observation_for(identifier):
        visited = set()
        while identifier not in by_id and identifier in capture_aliases:
            if identifier in visited:
                raise ValueError('採取台帳の循環参照: '+identifier)
            visited.add(identifier)
            identifier = capture_aliases[identifier]
        return by_id.get(identifier)
    version = by_id.get('O120/version')
    producer = None
    if version:
        v = json.loads(stream_bytes(version, 'stdout', args.observations.parent))
        producer = {key: v[key] for key in ('name', 'version', 'build')}
    reviews = json.loads(args.reviews.read_text()) if args.reviews else {}
    result, queue = [], []
    for row in frozen['rows']:
        identifier, kind = row['id'], row['kind']
        entry = dict(id=identifier, line=row['line'], kind=kind, row_sha256=row['row_sha256'])
        if kind == 'alias':
            entry.update(status='alias', alias_of=row['alias_of'])
        elif kind == 'execute':
            obs = observation_for(identifier)
            if obs is None:
                entry.update(status='missing')
            else:
                entry.update(check_row(row, obs, args.observations.parent, frozen['candidate'], producer))
                if obs['id'] != identifier:
                    entry['shared_observation'] = obs['id']
                entry['status'] = 'failed' if entry['failures'] else 'pendingReview'
        else:
            entry['status'] = 'pendingReview'
        if entry['status'] in ('pendingReview', 'missing'):
            queue.append(dict(id=identifier, line=row['line'], expectation=row['expectation'],
                              input=row['input'], environment=row['environment'], argv=row['argv'],
                              row_sha256=row['row_sha256'], observation_sha256=entry.get('observation_sha256'),
                              automatic_checks=entry.get('checked', []),
                              required='固定票の行全文と節本文の義務を原資料と照合する。位置、型と効果、各上限、候補一覧、producer、前後関係、書換えは省略しない。'))
        review = reviews.get(identifier)
        if review and entry['status'] == 'pendingReview':
            valid = review.get('row_sha256') == row['row_sha256'] and review.get('observation_sha256') == entry.get('observation_sha256')
            valid = valid and bool(review.get('reviewer')) and bool(review.get('evidence')) and review.get('result') == 'matched'
            if valid:
                entry['status'] = 'excludedReviewed' if kind == 'excluded' else 'matched'
            else:
                entry['review_error'] = '照合票の指紋、担当、根拠または判定が不足'
        result.append(entry)
    # 引用先がない、または未完了の引用は独立の成功にしない。
    result_by_id = {r['id']: r for r in result}
    def resolve_alias(entry, visited):
        if entry['kind'] != 'alias':
            return entry['status'] in ('matched', 'excludedReviewed')
        if entry['id'] in visited:
            return False
        target = result_by_id.get(entry['alias_of'])
        return bool(target) and resolve_alias(target, visited | {entry['id']})
    for entry in result:
        if entry['kind'] == 'alias':
            entry['status'] = 'aliasMatched' if resolve_alias(entry, set()) else 'aliasPending'
    expected_ids = {r['id'] for r in frozen['rows'] if r['kind'] == 'execute'}
    extra = sorted(set(by_id)-expected_ids)
    report = dict(expected_sha256=digest(args.expected.read_bytes()), observations_sha256=digest(args.observations.read_bytes()),
                  candidate=frozen['candidate'], counts=Counter(r['status'] for r in result), extra_observations=extra, rows=result)
    report['accepted'] = not extra and all(r['status'] in ('matched', 'aliasMatched', 'excludedReviewed') for r in result)
    save(args.output, report)
    save(args.output.with_name('review-queue.json'), queue)
    # 節本文の範囲・根拠・追加表は行の短縮された期待だけから落とさない。
    args.output.with_name('section-review.md').write_text('\n'.join(s['text'] for s in frozen['sections']))
    print(json.dumps(dict(accepted=report['accepted'], counts=report['counts'], extra=extra), ensure_ascii=False))
    return 0 if report['accepted'] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    p = sub.add_parser('freeze')
    p.add_argument('--repo', type=Path, required=True)
    p.add_argument('--document', type=Path, required=True)
    p.add_argument('--output', type=Path, required=True)
    p = sub.add_parser('compare')
    p.add_argument('--expected', type=Path, required=True)
    p.add_argument('--observations', type=Path, required=True)
    p.add_argument('--reviews', type=Path)
    p.add_argument('--capture-rows', type=Path)
    p.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    return freeze(args) if args.command == 'freeze' else compare(args)


if __name__ == '__main__':
    raise SystemExit(main())
