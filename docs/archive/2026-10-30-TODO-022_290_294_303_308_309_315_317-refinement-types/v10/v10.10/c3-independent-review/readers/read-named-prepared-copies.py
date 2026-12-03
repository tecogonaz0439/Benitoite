#!/usr/bin/env python3
"""named-finalの新規data出力を固定prepare入力コピーへ全指紋で結ぶ。入力自身の意味は別票。"""
import ast,gzip,hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
ROOT=R/'c3-formal-intake/observed/close-01/received/files/run'
def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 source=(R/'c2-watch-fix/overlay/scripts/check/formal_plan.py').read_bytes();assert sha(source)=='520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd';t=ast.parse(source);fn=next(x for x in t.body if isinstance(x,ast.FunctionDef)and x.name=='_stage_destination');env={};exec(compile(ast.Module(body=[fn],type_ignores=[]),'fixed-pure-stage-destination','exec'),env)
 plan=json.loads((ROOT/'prep/execution-plan.json').read_bytes());assert sha((ROOT/'prep/execution-plan.json').read_bytes())=='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
 prepare={}
 for a in plan['artifacts']:
  target='data/'+env['_stage_destination'](a['path']);assert target not in prepare;prepare[target]=a
 result=json.loads((ROOT/'merged/results.json').read_bytes());sel=next(x for x in result['parts']if x['id']=='named-final-0000');b=(ROOT/'merged'/sel['resultPath']).read_bytes();assert sha(b)==sel['sha256'];p=json.loads(b);inv={x['path']:x for x in p['artifacts']}
 paths=[]
 with gzip.open(HERE/'raw-preparation-03/raw-candidates.jsonl.gz','rt')as stream:
  for line in stream:
   item=json.loads(line);e=item['endpoints'].get('c3')
   if item['part']=='named-final-0000'and e and e['status']=='bound_owner_role_without_counterpart'and e['placement_address'][0]=='specific-plan-unit':paths.append(item['path'])
 assert len(paths)==263
 rows=[]
 for path in paths:
  actual=inv[path];origin=prepare.get(path);matched=origin is not None and all(actual[k]==origin[k]for k in('bytes','sha256'))
  rows.append({'part':'named-final-0000','machine':sel['machine'],'part_sha256':sel['sha256'],'path':path,'left':None,'right':[actual['bytes'],actual['sha256']],'fixed_prepare_input':origin,'copy_source_and_target_fingerprint_equal':matched,'fixed_copy_contract':'_gate_inputs(named-final) returns empty prefix; _stage_inputs_copy copies every fixed plan artifact through _stage_destination and checks its full fingerprint','payload_original_read':False,'input_meaning_attribution_separate':True,'semantic_attribution_scope':'exactly the recorded fixed prepared input copy; not a new solver or language outcome','designer_acceptance':False})
 out={'candidate':result['head'],'results_sha256':sha((ROOT/'merged/results.json').read_bytes()),'plan_sha256':sha((ROOT/'prep/execution-plan.json').read_bytes()),'source_sha256':sha(source),'pure_destination_ast_sha256':sha(ast.dump(fn,include_attributes=False).encode()),'rows':rows,'new_named_non_surface_files':263,'matched_fixed_prepare_copies':sum(x['copy_source_and_target_fingerprint_equal']for x in rows),'unmatched':[x for x in rows if not x['copy_source_and_target_fingerprint_equal']],'all_input_meanings_read':False,'formal_acceptance':False}
 path=HERE/'named-prepared-copy-readback.json';path.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(path.name,path.stat().st_size,sha(path.read_bytes()),'matched',out['matched_fixed_prepare_copies'])
if __name__=='__main__':main()
