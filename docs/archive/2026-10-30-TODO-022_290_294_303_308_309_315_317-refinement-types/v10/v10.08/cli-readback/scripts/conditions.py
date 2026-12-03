#!/usr/bin/env python3
"""固定票の節本文にある報告・環境・状態の追加条件を読む。"""
import collections
import hashlib
import json
from pathlib import Path
import re
import subprocess

import argparse
import html
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--evidence', type=Path, required=True)
parser.add_argument('--repo', type=Path, required=True, help='候補CのGitオブジェクトを読めるリポジトリ')
parser.add_argument('--out', type=Path, required=True, help='readback.pyが作った読解出力先')
args = parser.parse_args()
HERE = args.out
CAP = args.evidence / 'capture'
sha = lambda b: hashlib.sha256(b).hexdigest()
load = lambda p: json.loads(p.read_text())
frozen = load(args.evidence / 'expected.json')
scope = {row['id']: row for row in load(HERE / 'rows.json')}
rows = {row['id']: row for row in frozen['rows']}
observed = {o['id']: o for o in map(json.loads, (CAP / 'observations.jsonl').read_text().splitlines())}
version = json.loads(observed['O120/version']['stdout'])
producer = {k: version[k] for k in ['name', 'version', 'build']}
records = []
REPO = args.repo
CHANGE = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
def candidate_file(path):
    return subprocess.run(['git', '--no-optional-locks', '-C', str(REPO), 'show', frozen['candidate'] + ':' + path], check=True, capture_output=True).stdout
check_document = candidate_file(CHANGE + '/v10/cli-expectations.md')
assert sha(check_document) == frozen['document_sha256']
for original_row in load(CAP / 'rows.json'):
    assert original_row['raw'].encode() in check_document


def check(row, label, condition, actual=None, expected=None):
    records.append({'id': row, 'condition': label, 'ok': bool(condition), 'actual': actual, 'expected': expected})


def objects(o):
    result = []
    for stream in ['stdout', 'stderr']:
        for line in o[stream].splitlines():
            try:
                value = json.loads(line)
            except ValueError:
                continue
            if isinstance(value, dict):
                result.append((stream, value))
    return result


def report(id):
    return next(value for stream, value in objects(observed[id]) if value.get('kind') in ['runPreflight', 'checkReport', 'testCheckReport'])


def contents(id, phase, name):
    meta = observed[id][phase + '_files'].get(name)
    return None if not meta or meta['kind'] != 'file' else (CAP / meta['content_file']).read_bytes()


for id, reviewed in scope.items():
    if reviewed['kind'] != 'execute':
        continue
    row, o = rows[id], observed[id]
    check(id, 'LC_ALL=C,TZ=UTC', o['environment']['LC_ALL'] == 'C' and o['environment']['TZ'] == 'UTC')
    expected_home_unset = 'HOME 未設定' in row['environment']
    home_instruction = re.search(r'HOME=(<root>/[^ ]+)', html.unescape(row['environment']))
    expected_home = home_instruction.group(1).replace('<root>', o['root']) if home_instruction else o['root'] + '/home'
    check(id, 'HOMEの指定/解除', ('HOME' not in o['environment']) if expected_home_unset else o['environment'].get('HOME') == expected_home)
    check(id, '開発用の環境変数の標準/指定差分', ({'BENITOITE_DEV_PANIC', 'BENITOITE_DEV_IO_MODE', 'NO_COLOR'} <= set(o['unset_environment'])) and ((o['environment'].get('BENITOITE_DEV_PROOF_ATTEMPTS') == '1') if 'BENITOITE_DEV_PROOF_ATTEMPTS=1' in row['environment'] else 'BENITOITE_DEV_PROOF_ATTEMPTS' in o['unset_environment']))
    for item in o['input_files']:
        source = row['source_files'][item['destination']]
        check(id, '配置原本SHA:' + item['destination'], item['source_sha256'] == source['sha256'])
        if 'text' in source:
            expected = source['text'].encode()
            for token, replacement in o['substitutions'].items():
                expected = expected.replace(token.encode(), replacement.encode())
            check(id, '配置本文:' + item['destination'], contents(id, 'before', item['destination']) == expected)
    for stream, value in objects(o):
        kind = value.get('kind')
        if kind in ['checkReport', 'testCheckReport', 'skillDocument', 'skillList']:
            check(id, kind + '.producer', value.get('producer') == producer)
        if kind not in ['runPreflight', 'checkReport', 'testCheckReport']:
            continue
        check(id, kind + '.executed=false', value.get('executed') is False)
        if kind in ['checkReport', 'testCheckReport']:
            expected_schema = 2 if kind == 'testCheckReport' and '--doc' in row['argv'] else 1
            check(id, '検査報告のstdout一件/LF/stderr空/版', stream == 'stdout' and o['stdout'].endswith('\n') and o['stdout'].count('\n') == 1 and o['stderr'] == '' and value['schemaVersion'] == expected_schema)
            check(id, '検査報告の終了/採否/完了', (o['exit_code'] == 2 and 'usageError' in row['expectation'] and value['status'] == 'usageError' and value['complete'] is False) or (o['exit_code'] == 0 and value['status'] == 'ok' and value['complete'] is True) or (o['exit_code'] == 2 and value['status'] == 'checkError' and value['complete'] is False))
            if kind == 'testCheckReport':
                check(id, '通常testの上限もTargetだけ', 'limits' not in value and 'proofSteps' not in value)
        if id in ['O100/both-project', 'O100/both-single', 'O100/entry-only-single', 'O106/dependency-only', 'O106/language-only', 'O120/language-0.0.13', 'O120/language-0.0.4', 'O120/language-99.0.0']:
            check(id, '準備拒否ではmain/limits/proofSteps未確定', all(t.get('main') is None and t.get('limits') is None and t.get('proofSteps') is None for t in value.get('targets', [])))
        if kind == 'runPreflight':
            check(id, '実行前報告はLFで終わる', o[stream].splitlines(keepends=True)[0].endswith('\n'))
            check(id, '実行前のcwd固定', value['pathBases']['cwd'] == {'path': o['cwd'], 'source': 'workingDirectory'})
            if expected_home_unset:
                check(id, 'HOME未設定の報告', value['pathBases']['home']['path'] is None)
            else:
                check(id, 'HOME固定の報告', value['pathBases']['home']['path'] == o['environment']['HOME'])
            expected_effects = sorted(set(re.findall(r'\b(?:Console\.Write|Process\.Environment|File\.(?:Read|Write)|Http\.Connect|State|Assert\.Check)\b', row.get('main_declaration', '').partition(' uses ')[2])))
            file_uses = [line[5:] for source in row['source_files'].values() for line in source.get('text', '').splitlines() if line.startswith('uses ')]
            expected_effects = sorted(set(expected_effects + re.findall(r'\b(?:Console\.Write|Process\.Environment|File\.(?:Read|Write)|Http\.Connect|State|Assert\.Check)\b', ' '.join(file_uses))))
            if 'main_declaration' in row:
                check(id, '実行前の宣言効果', value['declaredEffects'] == expected_effects, value['declaredEffects'], expected_effects)
            check(id, '実行前の上限値/出どころ', value['limits'] == row['execution_limits'])
        else:
            if value.get('schemaVersion') == 2:
                check(id, '版2の全体に上限欄なし', 'limits' not in value and 'proofSteps' not in value)
            for target in value.get('targets', []):
                if row.get('entry_facts'):
                    check(id, '対象の入口の種類/起点の由来', target['entryForm'] == row['entry_facts']['entryForm'] and target['rootSource'] == row['entry_facts']['rootSource'])
                if value.get('schemaVersion') == 2:
                    check(id, '版2の対象に上限欄なし', 'limits' not in target and 'proofSteps' not in target)
                elif target.get('limits') is not None and 'execution_limits' in row:
                    check(id, '対象の上限値/出どころ', target['limits'] == row['execution_limits'])
                if target.get('proofSteps') and 'entry_proof_limit' in row:
                    expected_proof = {'O147/entry-and-dependencies': {'value': 17000, 'source': 'entryPackage'}, 'O151/without-cli': {'value': 40000, 'source': 'entryPackage'}}.get(id, row['entry_proof_limit'])
                    check(id, '対象のproof-steps値/出どころ（票本文を優先）', target['proofSteps']['limit'] == expected_proof, target['proofSteps']['limit'], expected_proof)
                main = target.get('main')
                if main is not None and 'main_declaration' in row:
                    names = re.findall(r'\b(?:Console\.Write|Process\.Environment|File\.(?:Read|Write)|Http\.Connect|State|Assert\.Check)\b', row['main_declaration'].partition(' uses ')[2])
                    for source in row['source_files'].values():
                        for line in source.get('text', '').splitlines():
                            if line.startswith('uses '):
                                names += re.findall(r'\b(?:Console\.Write|Process\.Environment|File\.(?:Read|Write)|Http\.Connect|State|Assert\.Check)\b', line)
                    expected_effects = sorted(set(names))
                    check(id, 'mainの宣言効果（Stateを維持）', main['effects']['expanded'] == expected_effects, main['effects']['expanded'], expected_effects)
                    check(id, 'mainの効果のbasis', main['effects']['basis'] == main['contracts']['basis'] == 'declaredUpperBound')

# O082/O083: rootとcwdが同じかどうかではなく、それぞれの入口の由来を検査する。
for id, suffix in [('O082/project-from-work', '/work'), ('O082/project-from-entry', '/scripts')]:
    q, o = report(id), observed[id]
    check(id, 'project root', q['pathBases']['root'] == {'path': o['root'] + '/scripts', 'source': 'projectRoot'})
    check(id, 'requested', q['requested'] == ('../scripts' if suffix == '/work' else '.'))
for id, suffix in [('O083/work-run', '/work/input.txt'), ('O083/entry-run', '/scripts/input.txt')]:
    q, o = report(id), observed[id]
    atoms = [a for a in q['contracts']['atoms'] if a['name'] == 'File.Read' and a['scope']['kind'] == 'basedPathExact']
    check(id, 'File.Read basedPathExact の固定値', len(atoms) == 1 and atoms[0]['fixed'] == {'path': o['root'] + suffix, 'at': 'run'}, atoms)
for id, suffix in [('O083/work', '/work/input.txt'), ('O083/entry', '/scripts/input.txt')]:
    q, o = report(id), observed[id]
    atoms = [a for a in q['targets'][0]['main']['contracts']['atoms'] if a['name'] == 'File.Read' and a['scope']['kind'] == 'basedPathExact']
    check(id, 'File.Read basedPathExact の観測値', len(atoms) == 1 and atoms[0]['observed'] == {'path': o['root'] + suffix, 'at': 'check'}, atoms)

# O087: 同じ部品バイトでも別パスの通常ファイルであることとState宣言を保つ。
id = 'O087/external-deep'
for name in ['x.wasm', 'y.wasm']:
    check(id, 'Wasmの固定原本:' + name, len(contents(id, 'before', name)) == 554 and sha(contents(id, 'before', name)) == '6e9352d7b3762e1fc9b0cc1297d0d4a52165eab23a3fddbf47382395e5772cd2')
check(id, '二部品は別の通常ファイル', observed[id]['before_files']['x.wasm']['kind'] == observed[id]['before_files']['y.wasm']['kind'] == 'file')
check(id, 'transferのState宣言', 'uses State' in contents(id, 'before', 'main.bnt').decode())

# O092 の追加照合は新しい実行を作らない。
for case, count in [('empty', 0), ('second-atom', 2), ('outside', 1), ('dynamic-unregistered', None)]:
    id = 'O092/' + case
    expected = {'name': 'secrets', 'count': count, 'source': 'notRegistered' if count is None else 'commandLine'}
    check(id, '追加照合secrets:値は表示しない', report(id)['pathBases']['secrets'] == expected, report(id)['pathBases']['secrets'], expected)

# O095/O109: 継続状態、mainの維持、非書換え、編集と巻戻しを別々に読む。
id = 'O095/unchanged'
check(id, 'unchangedのmain内容/mode/mtime不変', observed[id]['before_files']['main.bnt'] == {**observed[id]['after_files']['main.bnt'], 'content_file': observed[id]['before_files']['main.bnt']['content_file']})
for id in [name for name in observed if name.startswith('O109/') and name in scope]:
    o = observed[id]
    if any(piece in id for piece in ['directory', '/main', 'settings-']):
        before, after = contents(id, 'before', 'main.bnt'), contents(id, 'after', 'main.bnt')
        check(id, 'mainの内容/不在を維持', before == after)
        package = contents(id, 'after', 'package.bnt').decode()
        expected_hash = '65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541' if id.endswith('-update') else '702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb'
        expected_effect = 'File.Write' if id.endswith('-update') else 'File.Read'
        check(id, 'packageのhash/effects/上限保持', 'sha256:' + expected_hash in package and 'effects "' + expected_effect + '"' in package and 'proof-steps "7" // keep' in package)
    if any(part in id for part in ['other-', 'rollback-']):
        names = set(o['before_files']) | set(o['after_files'])
        check(id, '拒否後のファイル内容/不在を保持', all(contents(id, 'before', name) == contents(id, 'after', name) for name in names))
id = 'O109/move'
check(id, '移動後mainの0755とpackageの0644', observed[id]['after_files']['main.bnt']['mode'] == '0o755' and observed[id]['after_files']['package.bnt']['mode'] == '0o644')
check(id, 'mainの先頭コメントとimport保持', contents(id, 'after', 'main.bnt').decode().startswith('//! main\n') and 'import Text.Value\n' in contents(id, 'after', 'main.bnt').decode())
check(id, '設定へversionとlanguage/dependency移動', contents(id, 'after', 'package.bnt').decode().startswith('// version\nlanguage "0.0.14"') and 'dependency Text' in contents(id, 'after', 'package.bnt').decode())

# O096: HTTPは本体と重複ヘッダを受信した原バイトから検査する。
id = 'O096/http-retained'
o = observed[id]
request = (CAP / o['http']['connections'][0]['file']).read_bytes()
head, body = request.split(b'\r\n\r\n', 1)
check(id, 'POST経路/クエリ/重複ヘッダ/本文', head.startswith(b'POST /retained?q=%2F HTTP/1.1\r\n') and head.lower().count(b'x-probe: one') == head.lower().count(b'x-probe: two') == 1 and body == 'posted猫'.encode())
check(id, '元の口1/decoy0/一応答', o['http']['retained_connections'] == 1 and o['http']['decoy_connections'] == 0 and o['http']['errors'] == [] and o['http']['response_sent'])
check(id, '応答の原SHA', o['http']['response_sha256'] == sha(contents(id, 'before', 'response.http')))
for case, wanted in [('readTextIn', b'cwd target'), ('readBytesIn', b'cwd target'), ('writeTextIn', b'new'), ('writeBytesIn', b'new'), ('appendTextIn', b'cwd target+'), ('appendBytesIn', b'cwd target+')]:
    id = 'O096/' + case + '-run'
    check(id, '保持したdata/aの内容', contents(id, 'after', 'data/a') == wanted)
    check(id, 'aとdecoy/aは変更なし', all(contents(id, 'before', name) == contents(id, 'after', name) for name in ['a', 'decoy/a']))
for id in ['O094/fixed-home', 'O115/fixed-preflight', 'O096/http-retained']:
    events = [event for event in observed[id]['stream_events'] if 'preflight' in event]
    check(id, '子の終了前/EOF/追加入力なしで実行前報告を受信', len(events) == 1 and events[0]['preflight'] == {'child_alive': True, 'child_poll': None, 'stdin': 'EOF', 'response_input_sent': False})
    if id == 'O096/http-retained':
        check(id, '実行前報告の後にHTTP要求/その後に応答', events[0]['monotonic_ns'] < observed[id]['http']['connections'][0]['received_monotonic_ns'] and observed[id]['http']['response_gated_on_preflight'])

# O101/O107: 例と対象を混同せず、準備エラーを期待エラーの成功にしない。
q = report('O101/unobserved-settings')
docs = q['targets'][0]['docExamples']
check('O101/unobserved-settings', '二例とも未完了/準備拒否', len(docs) == 2 and all(d['complete'] is False and d['status'] == 'checkError' and d['effects'] is None and d['observedDiagnostics'][0]['code'] == 'E0933' for d in docs))
q = report('O107/file-doc')
check('O107/file-doc', '単体docはE0318/未確定', q['schemaVersion'] == 2 and q['complete'] is False and all(d['mode'] == 'test' and d['status'] == 'checkError' and d['complete'] is False and d['effects'] is None and d['observedDiagnostics'][0]['code'] == 'E0318' for t in q['targets'] for d in t['docExamples']))
for id in ['O101/documented-import', 'O107/project-doc']:
    values = [v for stream, v in objects(observed[id])]
    check(id, '依存文書neverを対象にしない', all('never' not in str(v.get('name', '')) and all('never' not in str(d.get('id', '')) for t in v.get('targets', []) for d in t.get('docExamples', [])) for v in values))
for id, other in [('O106/dependency-only', False), ('O106/language-only', True), ('O106/settings-loaded', True)]:
    sources = report(id)['sources']
    check(id, 'Other設定の選択', any(source.get('displayPath', '').endswith('deps/other/package.bnt') for source in sources) == other)
values = [v for stream, v in objects(observed['O101/documented-import'])]
executed_docs = [v for v in values if v.get('kind') == 'docExample']
check('O101/documented-import', '実行した例一件/summary成功1', len(executed_docs) == 1 and len(executed_docs[0]['tests']) == 1 and executed_docs[0]['tests'][0]['function'] == 'number' and executed_docs[0]['tests'][0]['outcome'] == 'passed' and values[-1] == {'kind': 'testSummary', 'passed': 1, 'failed': 0, 'filesNotRun': 0, 'interrupted': False})

# O103/O108: 同じ件数だけで対象を同一としない。
q = report('O103/inspect')
tests = [test for target in q['targets'] for test in target.get('tests', [])]
check('O103/inspect', 'first/secondと宣言効果', sorted(t['function'] for t in tests) == ['first', 'second'] and all(t['effects']['expanded'] == ['Assert.Check', 'Process.Environment'] for t in tests))
check('O108/collect', 'rootTest/nestedTestだけ実行', observed['O108/collect']['stdout'].count(' ... ok\n') == 2 and 'rootTest' in observed['O108/collect']['stdout'] and 'nestedTest' in observed['O108/collect']['stdout'] and 'packageTest' not in observed['O108/collect']['stdout'])
for name, value in [('package.bnt', '25000'), ('nested/package.bnt', '0')]:
    expected = 'language "0.0.14"\n\npackage Textkit\n  license "MIT"\nend package\n\nlimits\n  proof-steps "' + value + '"\nend limits\n'
    check('O108/format', '設定の整形全文:' + name, contents('O108/format', 'after', name) == expected.encode())
for id in ['O095/add', 'O095/update', 'O109/directory', 'O109/directory-update', 'O109/main', 'O109/main-update', 'O109/settings-no-main', 'O109/settings-no-main-update', 'O109/settings-with-main', 'O109/settings-with-main-update']:
    included = [(name[len('deps/words/'):], meta) for name, meta in observed[id]['before_files'].items() if name.startswith('deps/words/') and meta['kind'] == 'file']
    assert sorted(name for name, meta in included) == ['Value.bnt', 'package.bnt']
    summary_bytes = ''.join(meta['sha256'] + '  ' + name + '\n' for name, meta in sorted(included)).encode()
    computed = 'sha256:' + sha(summary_bytes)
    recorded = contents(id, 'after', 'main.bnt' if id.startswith('O095/') else 'package.bnt').decode()
    check(id, '配置した二ファイルから内容ハッシュを独立再計算', computed in recorded, computed)
    if id.startswith('O095/'):
        check(id, '先頭に依存を追加しmain本体保持', recorded.startswith('dependency Text\n') and recorded.endswith('function main() -> Unit\n  ()\nend function\n'))
        if id.endswith('/update'):
            check(id, 'effectsの増減表示', '+ File.Write' in observed[id]['stdout'] and '- File.Read' in observed[id]['stdout'])

# O115: 集約、main/test、docの範囲とsource位置の区分。
bounds = [{'name': 'File.Write', 'scope': {'kind': 'pathTree', 'path': '/backup'}}, {'name': 'File.Write', 'scope': {'kind': 'pathTree', 'path': '/data'}}, {'name': 'Http.Connect', 'scope': {'kind': 'endpoint', 'host': {'kind': 'cidr', 'family': 'v4', 'address': '192.168.1.0', 'prefixLength': 24}, 'ports': {'minimum': 443, 'maximum': 445}}}]
effects = {'basis': 'declaredUpperBound', 'expanded': ['File.Write', 'Http.Connect'], 'bounds': bounds}
for prefix in ['file', 'function']:
    for kind in ['check', 'test-check']:
        id = 'O115/' + prefix + '-' + kind
        q = report(id)
        subject = q['targets'][0]['main'] if kind == 'check' else q['targets'][0]['tests'][0]
        check(id, '集約とmain/testの範囲付き効果', q['aggregateEffects'] == subject['effects'] == effects)
    for kind in ['run-deny', 'test-deny']:
        id = 'O115/' + prefix + '-' + kind
        ds = [v for stream, v in objects(observed[id]) if v.get('code') == 'E0512']
        check(id, '拒否のnotes/secondary区分', len(ds) == 1 and ds[0]['notes'][0] == 'effects not allowed: File.Write' and bool(ds[0]['secondary']) == (prefix == 'file'))
id = 'O115/doc-bounds'
q = report(id)
docs = [d for t in q['targets'] for d in t['docExamples']]
expected = {'basis': 'declaredUpperBound', 'expanded': ['File.Write'], 'bounds': [{'name': 'File.Write', 'scope': {'kind': 'pathTree', 'path': '/data'}}]}
check(id, 'doc一件/test一件/同じ効果', len(docs) == 1 and docs[0]['mode'] == 'test' and docs[0]['status'] == 'ok' and docs[0]['complete'] is True and docs[0]['effects'] == q['aggregateEffects'] == expected and len(docs[0]['tests']) == 1 and docs[0]['tests'][0]['effects'] == expected)
for id in ['O110/same', 'O110/other']:
    ds = [value for stream, value in objects(observed[id]) if value.get('code') == 'W0406']
    messages = '\n'.join(ds[0]['notes'] + [help['message'] for help in ds[0]['helps']])
    check(id, 'W0406の一件/通常warning/案内の各起点/不正オプションなし', len(ds) == 1 and ds[0]['severity'] == 'warning' and all(token in messages for token in ['{cwd}/data/**', 'pattern', 'target', '{root}', '{cwd}', '{home}', 'HOME']) and '--root' not in messages and '--project-root' not in messages)
for case in ['range-undetermined', 'scope-effect-at-help']:
    id = 'O117/' + case + '-text'
    text = observed[id]['stderr']
    check(id, '人向け診断に内部のsurface preorderを出さない', 'surface preorder' not in text and not re.search(r'`\.[A-Za-z_]', text))

# DET-R21: 正値、未登録、使用法エラーを混ぜない。
for base in ['work', 'tmp', 'secrets']:
    for kind in ['relative', 'self', 'absolute', 'home']:
        id = 'DET-R21/' + base + '-' + kind
        o = observed[id]
        if kind in ['relative', 'self']:
            check(id, '登録引数は使用法で拒否/実行前報告なし', o['exit_code'] == 2 and o['stdout'] == '' and 'runPreflight' not in o['stderr'] and o['stderr'].endswith('run `benitoite --help` for usage\n'))
        else:
            value = report(id)['pathBases'][base]
            expected = {'source': 'commandLine', 'count': 1, 'name': 'secrets'} if base == 'secrets' else {'source': 'commandLine', 'path': o['root'] + ('/home' if kind == 'home' else '') + '/registration'}
            check(id, '登録した基準の報告', value == expected, value, expected)

# O120: 形式とproducer、本文の固定ハッシュ。依存の出力から期待を作らない。
check('O120/version', '九formats/版/候補', len(version['formats']) == 9 and version['version'] == '0.0.14' and version['build']['commit'] == frozen['candidate'])
listing = json.loads(observed['O120/skill-list']['stdout'])
names = [d['name'] for d in listing['documents']]
check('O120/skill-list', '辞書順/重複なし/日本語なし', names == sorted(set(names)) and len(names) == 74 and not any('/ja/' in name for name in names))
for case, name, size, digest in [('grammar', 'grammar.md', 15662, 'b7668c3212f609e77122b53b04d24c9ab3c59b0f0b51498a24782f6700e2cc90'), ('diagnostics', 'diagnostics.md', 140137, '9a55392fc3d4498ffd15b5abee2a4e19aafb650723d9920f4500e4f4571ac67b'), ('inspection', 'inspection.md', 26465, 'd6cd40b4b1ce8ab0b4f51364e6de08ecc0f7a63567db94732ed2eb2f43c768d6')]:
    id = 'O120/skill-' + case
    value = json.loads(observed[id]['stdout'])
    data = value['text'].encode()
    row = next(d for d in listing['documents'] if d['name'] == 'references/' + name)
    check(id, '固定本文のbytes/SHA/一覧と一致', len(data) == value['byteLength'] == row['byteLength'] == size and sha(data) == value['contentHash']['value'] == row['contentHash']['value'] == digest)
old = json.loads(candidate_file('crates/benitoite/testdata/packages/older-language.diag.json'))
new = json.loads(candidate_file('crates/benitoite/testdata/packages/newer-config.diag.json'))
for case, golden in [('language-0.0.4', old), ('language-99.0.0', new)]:
    id = 'O120/' + case
    actual = report(id)['diagnostics'][0]
    check(id, '移行message/notes/helpsを候補原本に全文照合', all(actual[k] == golden[k] for k in ['message', 'notes', 'helps']))
id = 'O120/language-0.0.13'
actual = report(id)['diagnostics'][0]
check(id, '0.0.13からは0.0.14の案内一件だけ/editsなし', actual['message'] == 'this file was written for Benitoite 0.0.13, and the language changed incompatibly in 0.0.14' and actual['notes'] == old['notes'][-1:] and actual['helps'] == old['helps'][-1:] and actual['helps'][0]['edits'] == [])

summary = {'checks': len(records), 'passed': sum(r['ok'] for r in records), 'failed': [r for r in records if not r['ok']],
           'comparison_imported': False, 'product_executed': False,
           'type_note': '型は採取した原入力の注釈と消費側の型検査から読む。報告にない内部推論型を補わない',
           'uncompleted': ['非CLIの形式比較・交換・所要・独立レビューの受け入れへの接続', '固定期待への差の原因と処置', '全節の参照と非CLIの正式根拠への統合'],
           'historical_reference_note': '歴史資料は由来の説明として扱う。局所段の実行件数を今回の観測へ移さない。歴史資料全体の再レビューを追加の一律条件とはしない'}
(HERE / 'extra-checks.json').write_text(json.dumps(records, ensure_ascii=False, indent=2) + '\n')
(HERE / 'extra-summary.json').write_text(json.dumps(summary, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(summary, ensure_ascii=False, indent=2))
