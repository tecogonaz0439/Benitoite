#!/usr/bin/env python3
"""既知四入力の旧新全応答と新21文書を実読して、公式作業量差と残差を数値で分離する。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent
NAMES={'testdata/packages/json-pure-depth-array','testdata/packages/json-pure-depth-object','testdata/packages/json-pure-same','testdata/packages/json-wasm-same'}
def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();refs={}
 for side,source in [('old',HERE/'old-proof-entry-index.jsonl.gz'),('c3',HERE/'actual-c3-index/proof-entries.jsonl.gz')]:
  with gzip.open(source,'rt')as f:
   for line in f:
    row=json.loads(line);key=row['entry_key']
    if key['input'][1]not in NAMES or key['entry']!={'mode':'program','target':None,'variant':'original'}:continue
    for round_ in row['rounds']:
     if round_['responses']is not None:refs[side,key['input'][1]]=dict(row=row,reference=round_['responses'])
 assert len(refs)==8
 details=[];sum_delta=collections.Counter()
 for name in sorted(NAMES):
  sides={};source_refs={}
  for side in('old','c3'):
   ref=refs[side,name]['reference'];files=list((R/'c3-formal-intake/observed').glob('*/objects/'+ref['sha256']));assert files;raw=files[0].read_bytes();assert len(raw)==ref['bytes']and sha(raw)==ref['sha256'];doc=json.loads(raw);sides[side]=doc['responses'];source_refs[side]={'part':refs[side,name]['row']['part'],'part_sha256':refs[side,name]['row']['part_sha256'],'reference':ref,'collection':files[0].parent.parent.name}
  assert len(sides['old'])==len(sides['c3']);pairs=[];totals={}
  for side,rows in sides.items():totals[side]={'actions':sum(len(x['actions'])for x in rows),'usedOperations':sum(x['usedOperations']or 0 for x in rows),'responses':len(rows),'statuses':dict(collections.Counter(x['status']for x in rows))}
  for i,(old,new)in enumerate(zip(sides['old'],sides['c3'])):
   assert all(old[k]==new[k]for k in('path','index','candidate','status','reason'))
   stable={k:v for k,v in old.items()if k not in('actions','usedOperations')};other={k:v for k,v in new.items()if k not in('actions','usedOperations')}
   pairs.append({'response':i,'identity':{k:old[k]for k in('path','index','candidate')},'status':old['status'],'reason':old['reason'],'fields_except_actions_and_used_equal':stable==other,'old_actions':len(old['actions']),'c3_actions':len(new['actions']),'old_usedOperations':old['usedOperations'],'c3_usedOperations':new['usedOperations'],'old_actions_canonical_sha256':sha(c(old['actions']).encode()),'c3_actions_canonical_sha256':sha(c(new['actions']).encode())})
  delta={k:totals['c3'][k]-totals['old'][k]for k in('actions','usedOperations')};sum_delta.update(delta);details.append({'input':name,'sources':source_refs,'totals':totals,'delta':delta,'responses':pairs})
 new=json.loads((HERE/'new-proof-answer-keys-original.json').read_bytes());added={'actions':sum(x['actions']for row in new['answers']for x in row['appearances']),'usedOperations':sum(x['usedOperations']or 0 for row in new['answers']for x in row['appearances'])}
 official_path=R/'c3-formal-intake/observed/old-01/received/files/run/proof-compare.json';official_raw=official_path.read_bytes();assert sha(official_raw)=='c36664992500779047829c853b337a2cb84ae0895b605a9b00645ca599b75737';official=json.loads(official_raw);whole={k:official['totals']['right'][k]-official['totals']['left'][k]for k in('actions','usedOperations')};remaining={k:whole[k]-sum_delta[k]-added[k]for k in whole}
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','official_proof_original':{'bytes':len(official_raw),'sha256':sha(official_raw)},'official_document_counts':{'old':1018,'c3':1039},'four_common_input_response_documents':details,'four_common_delta':dict(sum_delta),'new_21_document_delta':added,'whole_official_delta':whole,'remaining_common_delta':remaining,'all_measured_response_fields_except_actions_used_equal':all(x['fields_except_actions_and_used_equal']for row in details for x in row['responses']),'scope':'Actions and usedOperations are actual work counters, separate from proof statuses/certificates, elapsed time and assessment proved totals. Exact residual is retained; all other common response action sequences have not been re-transferred.','designer_acceptance':False}
 a.out.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'four_delta':dict(sum_delta),'added_delta':added,'whole_delta':whole,'residual':remaining,'other_fields_equal':out['all_measured_response_fields_except_actions_used_equal']}))
if __name__=='__main__':main()
