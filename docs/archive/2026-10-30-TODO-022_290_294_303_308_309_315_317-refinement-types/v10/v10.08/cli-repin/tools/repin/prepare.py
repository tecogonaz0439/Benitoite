#!/usr/bin/env python3
"""候補 C の Git の内容と既に列挙した15差分だけから再固定案を生成する。"""
import hashlib
import json
from pathlib import Path
import os
import subprocess

HERE = Path(__file__).resolve().parent
REPO = Path(os.environ['CLI_CANDIDATE_REPO'])
CANDIDATE = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
DOCUMENT = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/cli-expectations.md'
LEDGER = DOCUMENT.replace('cli-expectations.md', 'cli-inputs/sha256.tsv')


def git(*args):
    return subprocess.check_output(['git','-C',str(REPO),*args])


def sha(data):
    return hashlib.sha256(data).hexdigest()


def dump(name, value):
    data = (json.dumps(value, ensure_ascii=False, separators=(',', ':'))+'\n').encode()
    (HERE/name).write_bytes(data)
    return sha(data)


def parse(data):
    lines = data.decode().splitlines()
    assert lines[0] == 'sha256\tbytes\tpath'
    out = []
    for line_no, line in enumerate(lines[1:], 2):
        digest, size, path = line.split('\t')
        out.append(dict(line=line_no, sha256=digest, bytes=int(size), path=path))
    assert len(out) == 718 and len({r['path'] for r in out}) == 718
    return out


def main():
    old_data = git('show', CANDIDATE+':'+LEDGER)
    old_rows = parse(old_data)
    document = git('show', CANDIDATE+':'+DOCUMENT)
    drifts = json.loads((HERE.parent/'evidence-drift/drift.json').read_text())
    assert len(drifts) == 15
    table = []
    for drift in drifts:
        entry = next(r for r in old_rows if r['path'] == drift['path'])
        fixed = git('show',drift['fixed_reference_commit']+':'+drift['path'])
        new = git('show',CANDIDATE+':'+drift['path'])
        assert sha(fixed) == entry['sha256'] == drift['expected_sha256'] and len(fixed) == entry['bytes']
        assert sha(new) == drift['candidate_sha256']
        commit=drift['changed_commits'][-1]['commit']
        assert git('rev-parse',commit+':'+drift['path']).decode().strip()==drift['candidate_blob']
        table.append(dict(line=entry['line'], path=drift['path'],
            old=dict(blob=drift['fixed_blob'], sha256=sha(fixed), bytes=len(fixed),
                     commit=drift['fixed_reference_commit'], ledger_commit=drift['cli_ledger_entry_fixed_commit']),
            new=dict(blob=drift['candidate_blob'], sha256=sha(new), bytes=len(new),
                     commit=drift['changed_commits'][-1]['commit']),
            review_commits=list(dict.fromkeys(e['commit'] for e in drift['independent_review_evidence'])),
            handling=drift['proposed_handling']))
    table.sort(key=lambda r:r['line'])
    by_path = {r['path']:r for r in table}
    new_lines = ['sha256\tbytes\tpath']
    for row in old_rows:
        path = str(Path(DOCUMENT).parent/row['path']) if row['path'].startswith('cli-inputs/') else row['path']
        old_content = (git('cat-file','blob',by_path[row['path']]['old']['blob'])
                       if row['path'] in by_path else git('show',CANDIDATE+':'+path))
        assert (sha(old_content),len(old_content))==(row['sha256'],row['bytes']), path
        new = by_path[row['path']]['new'] if row['path'] in by_path else row
        new_lines.append(f"{new['sha256']}\t{new['bytes']}\t{row['path']}")
    new_data = ('\n'.join(new_lines)+'\n').encode()
    new_rows = parse(new_data)
    changed = [a['line'] for a,b in zip(old_rows,new_rows) if a != b]
    assert changed == [r['line'] for r in table]
    for row in new_rows:
        path = str(Path(DOCUMENT).parent/row['path']) if row['path'].startswith('cli-inputs/') else row['path']
        content = git('show',CANDIDATE+':'+path)
        assert sha(content) == row['sha256'] and len(content) == row['bytes'], path
    (HERE/'original-sha256.tsv').write_bytes(old_data)
    (HERE/'sha256.tsv').write_bytes(new_data)
    table_sha = dump('replacements.json',table)
    cases = []
    declarations = [
      ('O161/refinement-e0481-coefficient-representation',558,'refinement-e0481-coefficient-representation',False),
      ('O161/refinement-e0481-coefficient-representation-details',559,'refinement-e0481-coefficient-representation',True),
      ('O114/refinement-o069-standard-signature',1025,'refinement-o069-standard-signature',False)]
    for identifier,line,name,details in declarations:
        source = 'crates/benitoite/testdata/types/'+name+'.bnt'
        diagnostic = source.removesuffix('.bnt')+'.diag.json'
        new = by_path[diagnostic]['new']
        data = git('show',new['commit']+':'+diagnostic)
        assert sha(data) == new['sha256']
        original_source = git('show',CANDIDATE+':'+source)
        placed = 'main.bnt' if details else name+'.bnt'
        input_source = str(Path(DOCUMENT).parent/'cli-inputs/O161/refinement-e0481-coefficient-representation-details/main.bnt') if details else source
        input_data = git('show',CANDIDATE+':'+input_source)
        assert input_data == original_source
        diagnostics = [json.loads(s) for s in data.decode().splitlines() if s]
        def placed_paths(v):
            if isinstance(v,dict):
                return {k:(placed if k=='file' and x=='testdata/types/'+name+'.bnt' else placed_paths(x)) for k,x in v.items()}
            return [placed_paths(x) for x in v] if isinstance(v,list) else v
        expected = placed_paths(diagnostics)
        cases.append(dict(id=identifier,line=line,source_diagnostic=diagnostic,
            diagnostic_commit=new['commit'],diagnostic_blob=new['blob'],diagnostic_sha256=new['sha256'],
            input_source=input_source,input_sha256=sha(input_data),input_bytes=len(input_data),
            placement=placed,argv=['check','--report=json',placed],
            environment_difference={'BENITOITE_DEV_PROOF_ATTEMPTS':'1'} if details else {},
            expected_diagnostics=expected,
            normalization=dict(allowed_files=[placed,'<root>/'+placed],canonical_file=placed,
                expected_original_file='testdata/types/'+name+'.bnt',changes='fileの配置名だけ。行・列・offset・label・全ての他の欄・配列順は不変。')))
    assert sum(len(c['expected_diagnostics']) for c in cases)==5
    diagnostic_sha=dump('diagnostic-expectations.json',dict(version=1,candidate=CANDIDATE,refrozen_rows=3,diagnostic_occurrences=5,cases=cases))
    origin=dict(version=1,status='proposal-awaiting-review-and-designer-decision',candidate=CANDIDATE,
        candidate_tree=git('rev-parse',CANDIDATE+'^{tree}').decode().strip(),
        source_document=dict(path=DOCUMENT,blob=git('rev-parse',CANDIDATE+':'+DOCUMENT).decode().strip(),sha256=sha(document),bytes=len(document)),
        original_ledger=dict(path=LEDGER,blob=git('rev-parse',CANDIDATE+':'+LEDGER).decode().strip(),sha256=sha(old_data),bytes=len(old_data),rows=718),
        effective_ledger=dict(file='sha256.tsv',sha256=sha(new_data),bytes=len(new_data),rows=718,changed=15,unchanged=703),
        replacements_file=dict(file='replacements.json',sha256=table_sha,rows=15),
        diagnostic_expectations=dict(file='diagnostic-expectations.json',sha256=diagnostic_sha,rows=3,occurrences=5),
        replacements=table,expectation_repin_rows=[c['id'] for c in cases],
        unchanged=['その他703行','元台帳の行順・行番号・パス','実行原本と配置先','引数・版・契約','位置・診断件数・診断符号・その他の診断欄','引用行'],
        candidate_cli_output_read=False,candidate_execution_performed=False,designer_decision_recorded=False)
    origin_sha=dump('origin.json',origin)
    base=(HERE.parent/'compare.py').read_bytes()
    (HERE/'original_compare.py').write_bytes(base)
    dump('generation.json',dict(origin_sha256=origin_sha,replacements_sha256=table_sha,
        original_ledger_sha256=sha(old_data),effective_ledger_sha256=sha(new_data),
        diagnostic_expectations_sha256=diagnostic_sha,original_comparator_sha256=sha(base),rows=718,changed=15,unchanged=703,
        original_ledger_reconstructed_from_git=718,old_version_blobs=15,unchanged_candidate_blobs=703,
        verification='生成時にGitのblobから718件全てのbytes/shaを比較。正常・改変の自己検査と独立レビューは別に実施する。'))
    print(json.dumps(dict(origin_sha256=origin_sha,original_ledger_sha256=sha(old_data),effective_ledger_sha256=sha(new_data),
                         replacements_sha256=table_sha,diagnostics_sha256=diagnostic_sha,changed_lines=changed),ensure_ascii=False))


if __name__=='__main__':
    main()
