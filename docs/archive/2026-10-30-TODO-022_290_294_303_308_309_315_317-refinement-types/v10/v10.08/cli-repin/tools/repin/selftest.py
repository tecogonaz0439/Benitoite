#!/usr/bin/env python3
"""再固定案の正常・改変の別検査。候補CLIは起動しない。"""
import argparse
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import validation as v

HERE=Path(__file__).resolve().parent


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate-repo',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    outcomes=[]
    def okay(name,fn):
        fn()
        outcomes.append(dict(check=name,result='passed'))
    def denied(name,fn):
        try:
            fn()
        except (v.InvalidEvidence,ValueError):
            outcomes.append(dict(check=name,result='rejected'))
        else:
            raise AssertionError('改変を拒否しなかった: '+name)
    origin,table,diagnostics,pair=v.load_package(HERE/'sha256.tsv')
    old=(HERE/'original-sha256.tsv').read_bytes()
    new=(HERE/'sha256.tsv').read_bytes()
    okay('正規の旧新718件・15置換・703維持',lambda:v.verify_ledger_pair(old,new,table))
    lines=new.decode().splitlines(True)
    def lines_data(values):
        return ''.join(values).encode()
    denied('旧台帳を新台帳として使う',lambda:v.verify_ledger_pair(old,old,table))
    denied('元台帳を一バイト変更',lambda:v.verify_ledger_pair(old.replace(b'718',b'719',1)+b'\n',new,table))
    denied('新台帳の行を一件欠落',lambda:v.verify_ledger_pair(old,lines_data(lines[:-1]),table))
    denied('新台帳の行を複製',lambda:v.verify_ledger_pair(old,lines_data(lines+[lines[1]]),table))
    swapped=lines[:]
    swapped[1],swapped[2]=swapped[2],swapped[1]
    denied('新台帳の順序入替え',lambda:v.verify_ledger_pair(old,lines_data(swapped),table))
    changed=lines[:]
    columns=changed[1].split('\t')
    columns[1]=str(int(columns[1])+1)
    changed[1]='\t'.join(columns)
    denied('維持する703件のbytesを改変',lambda:v.verify_ledger_pair(old,lines_data(changed),table))
    bad_table=copy.deepcopy(table)
    bad_table[0]['old']['blob']='0'*40
    denied('正規表の旧blobを改変',lambda:v.verify_ledger_pair(old,new,bad_table))
    denied('正規表の組を複製',lambda:v.verify_ledger_pair(old,new,table+[table[0]]))
    denied('正規表の組を欠落',lambda:v.verify_ledger_pair(old,new,table[:-1]))
    root='/private/tmp/repin-fixture'
    for case in diagnostics['cases']:
        expected=case['expected_diagnostics']
        okay(case['id']+' 正常な全構造',lambda c=case:v.compare_diagnostic_structure(copy.deepcopy(c['expected_diagnostics']),root,c))
        def root_paths(value):
            if isinstance(value,list):
                return [root_paths(x) for x in value]
            if isinstance(value,dict):
                return {key:(root+'/'+x if key=='file' else root_paths(x)) for key,x in value.items()}
            return value
        okay(case['id']+' root付き配置パスだけを正規化',lambda c=case:v.compare_diagnostic_structure(root_paths(c['expected_diagnostics']),root,c))
        for label,mutate in (
            ('主位置',lambda d:d[0]['primary']['start'].update(offset=d[0]['primary']['start']['offset']+1)),
            ('注記',lambda d:d[0]['notes'].append('unexpected')),
            ('本文',lambda d:d[0].update(message=d[0]['message']+' '+root)),
            ('符号',lambda d:d[0].update(code='E0000')),
            ('余分な欄',lambda d:d[0].update(unexpected=True)),
            ('同じbasenameを持つ別パス',lambda d:d[0]['primary'].update(file='/other/'+case['placement'])),
            ('診断の複製',lambda d:d.append(copy.deepcopy(d[0]))),
            ('診断の欠落',lambda d:d.pop())):
            bad=copy.deepcopy(expected)
            mutate(bad)
            denied(case['id']+' '+label,lambda b=bad,c=case:v.compare_diagnostic_structure(b,root,c))
        if len(expected)==2:
            denied(case['id']+' 診断の順序',lambda c=case:v.compare_diagnostic_structure(list(reversed(c['expected_diagnostics'])),root,c))
        previous=copy.deepcopy(expected)
        if case['id'].startswith('O161/'):
            for diagnostic in previous:
                diagnostic['notes'][1]=diagnostic['notes'][1].replace('used 6203 ','used 6202 ')
        else:
            previous[0]['notes'][3]='known facts: `List.length([0, 1]) = 2`, 1 that refer to call arguments or unnamed values'
        denied(case['id']+' 旧版の注記を拒否',lambda p=previous,c=case:v.compare_diagnostic_structure(p,root,c))
    denied('JSONの重複した鍵',lambda:v.decode_json_unique('{"diagnostics":[],"diagnostics":[]}'))
    # packageの改変は実ファイルのハッシュ固定から拒否される。
    with tempfile.TemporaryDirectory(prefix='repin-selftest-',dir=HERE) as folder:
        temporary=Path(folder)
        package=temporary/'package'
        package.mkdir()
        for name in ('origin.json','replacements.json','original-sha256.tsv','sha256.tsv','diagnostic-expectations.json'):
            (package/name).write_bytes((HERE/name).read_bytes())
        okay('控えた正規package',lambda:v.load_package(package/'sha256.tsv'))
        for name in ('origin.json','replacements.json','original-sha256.tsv','sha256.tsv','diagnostic-expectations.json'):
            original=(package/name).read_bytes()
            (package/name).write_bytes(original+b'\n')
            denied(name+'の一バイト改変',lambda:v.load_package(package/'sha256.tsv'))
            (package/name).write_bytes(original)
        if args.candidate_repo:
            repo=args.candidate_repo.resolve()
            doc=repo/origin['source_document']['path']
            verified,_,_=v.verify_candidate_inputs(repo,doc,HERE/'sha256.tsv')
            outcomes.append(dict(check='候補HEAD/木・追跡木・旧新blob・実718件',result='passed',files=len(verified['input_verification'])))
            def cli(script,output,*extra):
                command=[sys.executable,'-B',str(HERE/script),'freeze','--repo',str(repo),'--document',str(doc),'--output',str(output),*extra]
                return subprocess.run(command,capture_output=True,text=True)
            legacy=cli('original_compare.py',temporary/'legacy.json')
            normal=cli('compare.py',temporary/'normal.json')
            assert legacy.returncode==normal.returncode==1,(legacy.stderr,normal.stderr)
            assert (temporary/'legacy.json').read_bytes()==(temporary/'normal.json').read_bytes()
            outcomes.append(dict(check='--ledger未指定時の旧モードとの同一性（旧台帳15不一致で停止）',result='passed'))
            explicit=cli('compare.py',temporary/'repinned.json','--ledger',str(HERE/'sha256.tsv'))
            assert explicit.returncode==0,explicit.stderr
            outcomes.append(dict(check='--ledger明示時の厳密freeze',result='passed'))
            frozen=json.loads((temporary/'repinned.json').read_text())
            frozen['rows'][0]['expectation']+=' changed'
            (temporary/'tampered.json').write_text(json.dumps(frozen))
            command=[sys.executable,'-B',str(HERE/'compare.py'),'compare','--expected',str(temporary/'tampered.json'),
                     '--observations',str(temporary/'absent-observations.jsonl'),'--output',str(temporary/'never.json'),
                     '--ledger',str(HERE/'sha256.tsv')]
            failed=subprocess.run(command,capture_output=True,text=True)
            assert failed.returncode==2 and '凍結済みの全行' in failed.stderr,failed.stderr
            assert not (temporary/'never.json').exists()
            outcomes.append(dict(check='凍結期待の改変を観測ファイルを読む前に拒否',result='rejected'))
    result=dict(version=1,checks=outcomes,count=len(outcomes),candidate_cli_output_read=False,
                candidate_execution_performed=False,designer_decision_recorded=False,
                integration_executed=args.candidate_repo is not None,independent_review='not-performed-by-this-script')
    args.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(count=len(outcomes),integration_executed=result['integration_executed'],
        candidate_execution_performed=False,designer_decision_recorded=False),ensure_ascii=False))


if __name__=='__main__':
    main()
