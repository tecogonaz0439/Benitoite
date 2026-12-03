#!/usr/bin/env python3
"""比較器の差分・対照を、元ファイルに書かず独立に再読する。"""
import copy
import difflib
import hashlib
import importlib.util
import json
from pathlib import Path
import os
from unittest.mock import patch

HERE=Path(__file__).resolve().parent
REPAIR=HERE.parent/'compare-repair'
SOURCE=Path(os.environ['CLI_OBSERVATIONS'])
CAP=SOURCE/'capture'
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def module(p,name):
    spec=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);return m
def main():
    original=HERE.parent/'repin/original_compare.py';repaired=REPAIR/'original_compare.py';origin=json.loads((REPAIR/'origin.json').read_bytes())
    assert digest(original)==origin['original_sha256']=='f53102f76a164d98d9086eafa5f05da5143eda5f6519586e1877c578bf995b3d'
    assert digest(repaired)==origin['repaired_sha256']=='cbb0a9fdb2fe1f59ae99f8a61a537dd4a04fb7ad12ba2f1ee93804944c1f8751'
    before={str(p):digest(p) for p in [original,repaired,SOURCE/'expected.json',CAP/'observations.jsonl',REPAIR/'selftest-result.json']}
    delta=''.join(difflib.unified_diff(original.read_text().splitlines(True),repaired.read_text().splitlines(True),fromfile='original_compare.py.before',tofile='original_compare.py'))
    assert delta==(REPAIR/'original_compare.patch').read_text()
    test=module(REPAIR/'selftest.py','independent_selftest');saved={}
    def capture_write(path,data,*a,**kw):
        assert path==REPAIR/'selftest-result.json',str(path)
        saved['result']=json.loads(data);return len(data)
    with patch.object(Path,'write_text',capture_write):test.main()
    assert len(saved['result']['cases'])==25
    old=module(original,'original_readback');new=module(repaired,'repaired_readback')
    expected=json.loads((SOURCE/'expected.json').read_bytes());rows={x['id']:x for x in expected['rows']};obs={x['id']:x for x in map(json.loads,(CAP/'observations.jsonl').read_bytes().splitlines())}
    version=json.loads((CAP/obs['O120/version']['stdout_file']).read_bytes());producer={k:version[k] for k in ['name','version','build']}
    changed=[];extra=[]
    for identifier,o in obs.items():
        r=rows[identifier];after=new.check_row(r,o,CAP,expected['candidate'],producer)
        try:
            previous=old.check_row(r,o,CAP,expected['candidate'],producer)
            prev_names={x['check'] for x in previous['failures']};new_names={x['check'] for x in after['failures']}
            if prev_names!=new_names:changed.append(dict(id=identifier,before=sorted(prev_names),after=sorted(new_names)))
        except Exception as e:changed.append(dict(id=identifier,previous_exception=repr(e),after_failures=after['failures']))
    def control(name,identifier,modify,required):
        r=rows[identifier];o=copy.deepcopy(obs[identifier]);raw={s:(CAP/o[s+'_file']).read_bytes() for s in ['stdout','stderr']}
        modify(raw)
        for s in raw:o.pop(s+'_file',None);o[s]=raw[s].decode()
        result=new.check_row(r,o,CAP,expected['candidate'],producer);failures=[x['check'] for x in result['failures']]
        assert required in failures,(name,failures)
        extra.append(dict(name=name,id=identifier,required=required,failures=failures))
    def edit_report(stream,key,value):
        def change(raw):
            report=json.loads(raw[stream]);report[key]=value;raw[stream]=(json.dumps(report)+'\n').encode()
        return change
    for field,value,required in [('schemaVersion',2,'報告の版'),('executed',True,'非実行'),('status','checkError','報告 status/complete'),('producer',dict(producer,version='0.0.13'),'producer 名前・版')]:
        control('check '+field+'改変拒否','O070/data-contravariant-inference',edit_report('stdout',field,value),required)
    control('通常runのstdout全バイト検査保存','O091/refinement-ok',lambda raw:raw.update(stdout=b'43\n'),'stdout 全バイト')
    for value in [{},None,1,'targets']:
        control('test targetsの型 '+repr(value),'O145/test-default',edit_report('stdout','targets',value),'test 報告の targets は object の配列')
    def mutate_preflight(raw):
        lines=raw['stderr'].splitlines();line=next(i for i,x in enumerate(lines) if json.loads(x).get('kind')=='runPreflight');report=json.loads(lines[line]);report['proofSteps']['limit']['value']+=1;lines[line]=json.dumps(report).encode();raw['stderr']=b'\n'.join(lines)+b'\n'
    control('preflight上限の改変拒否','O135/codec-valid',mutate_preflight,'入口 proofSteps.limit の入力設定と引数からの独立比較')
    assert before=={str(p):digest(p) for p in map(Path,before)}
    output=dict(status='passed',original_sha256=digest(original),repaired_sha256=digest(repaired),patch_identical=True,original_25_controls=saved['result'],extra_negative_controls=extra,actual568_changed_failures=changed,input_hashes_unchanged=before,candidate_executed=False,expectation_or_observation_modified=False)
    (HERE/'compare-review.json').write_text(json.dumps(output,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(status='passed',original_controls=25,extra_controls=len(extra),actual_changed_rows=changed),ensure_ascii=False))
if __name__=='__main__':main()
