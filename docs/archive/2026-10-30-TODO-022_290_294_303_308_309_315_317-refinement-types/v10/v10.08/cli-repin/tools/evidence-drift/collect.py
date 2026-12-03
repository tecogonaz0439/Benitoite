#!/usr/bin/env python3
"""台帳の指紋に一致する履歴と候補 C の差を読む。候補 CLI は起動しない。"""
import difflib
import hashlib
import json
from pathlib import Path
import os
import subprocess

HERE = Path(__file__).resolve().parent
REPO = Path(os.environ['CLI_CANDIDATE_REPO'])
C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
DOC = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/cli-expectations.md'


def git(*args):
    return subprocess.check_output(['git', '-C', str(REPO), *args])


def sha(data):
    return hashlib.sha256(data).hexdigest()


def save(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def changes(left, right, path=''):
    if type(left) is not type(right):
        return [dict(path=path, old=left, candidate=right)]
    if isinstance(left, dict):
        return [change for key in sorted(left.keys() | right.keys())
                for change in changes(left.get(key), right.get(key), path+'/'+key)]
    if isinstance(left, list):
        return [change for index in range(max(len(left), len(right)))
                for change in changes(left[index] if index < len(left) else None,
                                      right[index] if index < len(right) else None, path+'/'+str(index))]
    return [] if left == right else [dict(path=path, old=left, candidate=right)]


def main():
    expected = json.loads((HERE.parent/'expected.json').read_text())
    ledger = {r['path']: r for r in expected['input_verification'] if not r['okay']}
    document = git('show', C+':'+DOC).decode()
    versions = ['03bbb8113e8dd5575c8ad7a33c7a305d69484bdf', '8b055a83b1f1ea6d60f4aba8fa5f2453143f4115']
    records = []
    for index, (path, mismatch) in enumerate(ledger.items(), 1):
        search = list(dict.fromkeys(versions + git('log', '--format=%H', C, '--', path).decode().splitlines()))
        found = None
        checked = []
        for version in search:
            try:
                data = git('show', version+':'+path)
            except subprocess.CalledProcessError:
                continue
            checked.append(dict(commit=version, sha256=sha(data)))
            if sha(data) == mismatch['expected_sha256']:
                found = (version, data)
                break
        if not found:
            raise RuntimeError('履歴で期待指紋を発見できない: '+path)
        old, old_data = found
        new_data = git('show', C+':'+path)
        child = HERE/f'{index:02d}'
        save(child/'fixed', old_data)
        save(child/'candidate', new_data)
        diff = ''.join(difflib.unified_diff(old_data.decode().splitlines(True), new_data.decode().splitlines(True), fromfile=old+':'+path, tofile=C+':'+path))
        save(child/'change.diff', diff.encode())
        commits = git('log', '--reverse', '--format=%H%x09%s', old+'..'+C, '--', path).decode().splitlines()
        refs = []
        section = None
        for line_no, line in enumerate(document.splitlines(), 1):
            if line.startswith('### '):
                section = line[4:]
            if Path(path).name in line:
                refs.append(dict(line=line_no, section=section, text=line))
        row = dict(index=index, path=path, expected_sha256=mismatch['expected_sha256'],
                   fixed_reference_commit=old, fixed_blob=git('rev-parse', old+':'+path).decode().strip(),
                   candidate_commit=C, candidate_blob=git('rev-parse', C+':'+path).decode().strip(),
                   candidate_sha256=sha(new_data), fixed_bytes=len(old_data), candidate_bytes=len(new_data),
                   history_search=checked, changed_commits=[dict(zip(('commit', 'subject'), x.split('\t', 1))) for x in commits],
                   fixed_expectation_references=refs, diff_file=str((child/'change.diff').relative_to(HERE)))
        if path.endswith('.diag.json'):
            old_diags = [json.loads(x) for x in old_data.decode().splitlines() if x]
            new_diags = [json.loads(x) for x in new_data.decode().splitlines() if x]
            row['diagnostic_diff'] = dict(old_count=len(old_diags), candidate_count=len(new_diags), changes=changes(old_diags, new_diags))
        records.append(row)
    save(HERE/'drift.json', (json.dumps(records, ensure_ascii=False, indent=2)+'\n').encode())
    print(json.dumps([dict(index=r['index'], path=r['path'], fixed=r['fixed_reference_commit'][:9],
                           commits=[x['commit'][:9]+' '+x['subject'] for x in r['changed_commits']],
                           diagnostic_diff=r.get('diagnostic_diff')) for r in records], ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
