#!/usr/bin/env python3
"""比較器を呼ばず、凍結済み期待と採取済み証拠を読む。製品実行なし。"""
import base64
import collections
import hashlib
import json
import posixpath
from pathlib import Path
import re

import argparse
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--evidence', type=Path, required=True, help='expected.jsonとcapture/を持つ原採取ディレクトリ')
parser.add_argument('--out', type=Path, required=True, help='存在しない新規の読解出力先')
args = parser.parse_args()
assert not args.out.exists(), '出力先は新規でなければならない'
args.out.mkdir(parents=True)
HERE = args.out
OBS = args.evidence
CAP = OBS / 'capture'
sha = lambda b: hashlib.sha256(b).hexdigest()
load = lambda p: json.loads(p.read_text())
frozen = load(OBS / 'expected.json')
manifest = load(CAP / 'manifest.json')
rows = {r['id']: r for r in frozen['rows']}
reading = {r['id']: r for r in load(CAP / 'rows.json')}
observed = {o['id']: o for o in map(json.loads, (CAP / 'observations.jsonl').read_text().splitlines())}
selected = list(frozen['rows'])
assert len(observed) == 568 and len(rows) == 821 and len(selected) == 821
assert frozen['candidate'] == manifest['candidate'] == '5beeec48237a76ea28af6f566c295c8745fdfbb5'
assert frozen['document_sha256'] == manifest['document_sha256']
assert manifest['binary_sha256'] == manifest['binary_final_sha256'] == 'dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46'
for frozen_row in frozen['rows']:
    original_row = reading[frozen_row['id']]
    assert sha(original_row['raw'].encode()) == frozen_row['row_sha256']
    assert all(frozen_row[key] == original_row[key] for key in ['id', 'line', 'expectation'])
    if frozen_row['kind'] == 'execute':
        assert frozen_row['argv'] == original_row['argv']
    else:
        assert not frozen_row.get('argv') and not original_row.get('argv')


def parsed(o):
    result = []
    for stream in ['stdout', 'stderr']:
        for line in o[stream].splitlines():
            try:
                value = json.loads(line)
            except (ValueError, TypeError):
                continue
            if isinstance(value, dict):
                result.append((stream, value))
    return result


def diagnostics(o):
    result = []
    for stream, value in parsed(o):
        if 'severity' in value and 'code' in value:
            result.append(value)
        result.extend(value.get('diagnostics') or [])
        for target in value.get('targets', []):
            for example in target.get('docExamples', []):
                for diag in example.get('observedDiagnostics', []):
                    if diag not in result:
                        result.append(diag)
    return result


def canon_file(file, row, o):
    for destination, source in row['source_files'].items():
        if file == source['source'] or source['source'].endswith('/' + file):
            return destination
    path = posixpath.normpath(posixpath.join(o['cwd'], file))
    root = o['root']
    if path.startswith(root + '/'):
        return path[len(root) + 1:]
    return file


def canon_diagnostic(value, row, o):
    if isinstance(value, list):
        return [canon_diagnostic(v, row, o) for v in value]
    if not isinstance(value, dict):
        return value
    return {k: canon_file(v, row, o) if k == 'file' and isinstance(v, str)
            else canon_diagnostic(v, row, o) for k, v in value.items()}


results = []
checks = collections.Counter()
for row in selected:
    entry = {'id': row['id'], 'section': row['section'], 'line': row['line'],
             'row_sha256': row['row_sha256'], 'kind': reading[row['id']]['kind'],
             'expectation': row['expectation'], 'checks': [], 'differences': []}
    if row['kind'] != 'execute':
        if row['kind'] == 'alias':
            trail, target = [row['id']], row['alias_of']
            while target and rows[target]['kind'] == 'alias':
                assert target not in trail
                trail.append(target)
                target = rows[target]['alias_of']
            entry['reference_chain'] = trail + [target]
            entry['resolved_kind'] = reading[target]['kind']
            if target in observed:
                entry['observation'] = {'id': target, 'stdout_sha256': observed[target]['stdout_sha256'],
                                        'stderr_sha256': observed[target]['stderr_sha256'],
                                        'exit_code': observed[target]['exit_code']}
            entry['result'] = '明示参照。参照先の行と追加条件を別に確認する'
        else:
            entry['result'] = '実行対象外の説明・追加照合・節参照を保留'
        results.append(entry)
        continue
    o = observed[row['id']]
    assert o['status'] == 'captured' and not o['timed_out']
    assert o['binary_sha256'] == manifest['binary_sha256']
    assert o['argv'] == row['argv']
    if row['id'] == 'O104/shebang':
        script = (CAP / o['before_files']['scripts/main.bnt']['content_file']).read_text().splitlines()[0]
        assert script == '#!/usr/bin/env benitoite'
        assert o['environment']['PATH'] == str(Path(manifest['binary']).parent)
    else:
        assert bytes.fromhex(o['actual_argv_hex'][0]).decode() == manifest['binary']
    actual_args = [bytes.fromhex(value) for value in o['actual_argv_hex']]
    expected_args = [] if row['id'] == 'O104/shebang' else [manifest['binary'].encode()]
    for argument in row['argv']:
        if isinstance(argument, dict):
            expected_args.append(bytes.fromhex(argument['bytesHex']))
        else:
            for token, value in o['substitutions'].items():
                argument = argument.replace(token, value)
            expected_args.append(argument.encode())
    assert actual_args == expected_args
    assert o['cwd'] == posixpath.normpath(posixpath.join(o['root'], reading[row['id']]['cwd_relative']))
    assert o['stdin'] == 'EOF'
    assert load(CAP / 'cases' / row['section'] / row['case'] / 'result.json') == o
    for stream in ['stdout', 'stderr']:
        data = (CAP / o[stream + '_file']).read_bytes()
        assert len(data) == o[stream + '_bytes'] and sha(data) == o[stream + '_sha256']
        assert data.decode() == o[stream]
    for phase in ['before_files', 'after_files']:
        for name, metadata in o[phase].items():
            if metadata['kind'] == 'file':
                data = (CAP / metadata['content_file']).read_bytes()
                assert len(data) == metadata['bytes'] and sha(data) == metadata['sha256']
    entry['observation'] = {'id': row['id'], 'exit_code': o['exit_code'],
                            'stdout': o['stdout_file'], 'stdout_sha256': o['stdout_sha256'],
                            'stderr': o['stderr_file'], 'stderr_sha256': o['stderr_sha256']}
    ds = diagnostics(o)
    entry['diagnostics'] = [{'code': d['code'], 'severity': d['severity'], 'primary': d.get('primary')} for d in ds]
    for assertion in row['assertions']:
        op = assertion['op']
        actual = None
        if op == 'exit':
            actual = o['exit_code']; ok = actual == assertion['value']
        elif op == 'bytes':
            data = base64.b64decode(assertion['base64'])
            for token, value in o['substitutions'].items():
                data = data.replace(token.encode(), value.encode())
            actual = o[assertion['stream']].encode()
            ok = actual == data
        elif op == 'diagnostic':
            actual = [d['code'] for d in ds]
            ok = assertion['code'] in actual or bool(re.search(r'\[' + re.escape(assertion['code']) + r'\]', o['stderr']))
        elif op == 'position':
            candidates = [d for d in ds if (not assertion.get('code') or d['code'] == assertion['code']) and d.get('primary')]
            # O106本文はpackage.bntを補助位置と明示する。主位置へ読み替えない。
            role = 'secondary' if row['section'] == 'O106' and assertion.get('file') == 'package.bnt' else 'primary'
            locations = [d['primary'] for d in candidates] if role == 'primary' else [location for d in candidates for location in d.get('secondary', [])]
            actual = [{'file': canon_file(location['file'], row, o), 'role': role,
                       'start': location['start']['offset'], 'end': location['end']['offset']} for location in locations]
            ok = any(d['start'] == assertion['start'] and d['end'] == assertion['end'] and
                     (not assertion.get('file') or d['file'] == assertion['file']) for d in actual)
            if row['id'] == 'O162/fmt-package-syntax':
                data = (CAP / o['before_files']['package.bnt']['content_file']).read_bytes()
                start, end = assertion['start'], assertion['end']
                line = data[:start].count(b'\n') + 1
                column = len(data[:start].split(b'\n')[-1].decode()) + 1
                ok = (data[start:end] == b'0' and ('--> ./package.bnt:' + str(line) + ':' + str(column)) in o['stderr'] and '^ unexpected an integer literal' in o['stderr'])
                actual = {'human_diagnostic': True, 'line': line, 'column': column, 'quoted_source': data[start:end].decode()}
        elif op == 'golden':
            actual = [canon_diagnostic(d, row, o) for d in ds]
            expected = [canon_diagnostic(d, row, o) for d in assertion['diagnostics']]
            ok = actual == expected
        else:
            raise AssertionError(op)
        checks[op] += 1
        entry['checks'].append({'op': op, 'ok': ok})
        if not ok:
            entry['differences'].append({'assertion': assertion, 'actual': actual.decode(errors='replace') if isinstance(actual, bytes) else actual})
    entry['result'] = '基本期待の差あり' if entry['differences'] else '基本期待を照合。節本文の追加義務の読解は別記'
    entry['reports'] = [{'stream': stream, 'kind': value.get('kind'), 'schemaVersion': value.get('schemaVersion'),
                          'complete': value.get('complete'), 'status': value.get('status'),
                          'executed': value.get('executed')} for stream, value in parsed(o) if value.get('kind')]
    results.append(entry)

summary = {'candidate': manifest['candidate'], 'document_sha256': frozen['document_sha256'],
           'frozen_expected_sha256': sha((OBS / 'expected.json').read_bytes()),
           'observations_sha256': sha((CAP / 'observations.jsonl').read_bytes()),
           'scope_rows': len(selected), 'scope_sections': len(set(r['section'] for r in selected)),
           'kinds': dict(collections.Counter(reading[r['id']]['kind'] for r in selected)),
           'independent_basic_checks': dict(checks),
           'execute_rows_with_basic_differences': [r['id'] for r in results if r['differences']],
           'comparison_implementation_imported_or_executed': False,
           'candidate_executed_by_this_script': False, 'acceptance': '未受け入れ。追加義務・差の処置が残る'}
(HERE / 'rows.json').write_text(json.dumps(results, ensure_ascii=False, indent=2) + '\n')
(HERE / 'summary.json').write_text(json.dumps(summary, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(summary, ensure_ascii=False, indent=2))
