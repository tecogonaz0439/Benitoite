#!/usr/bin/env python3
"""旧新の同じ4入口のfinalを全応答識別子で対応し、上限数差64を帰属する。"""
import json,hashlib,collections
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
ROOT=R/'c3-formal-intake/observed/close-01/received/files/run/merged';OLD=R/'c3-formal-intake/observed/old-limits-01/objects'
def c(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def key(x):return c([x['path'],x['index'],x['candidate']])
def load(p,ref):
 b=p.read_bytes();assert len(b)==ref['bytes']and hashlib.sha256(b).hexdigest()==ref['sha256'];return json.loads(b)['proofExchange']
def main():
 idx=json.loads((HERE/'actual-c3-index/actual-key-correspondence.json').read_text());cases=[]
 for entry in idx['proof_entries']['changed_assessments']:
  l,r=entry['old'],entry['c3'];a=load(OLD/l['final']['sha256'],l['final']);path=ROOT/Path(r['metadata']).parent/r['final']['path'];b=load(path,r['final'])
  assert a['stage']==b['stage']=='rechecked'and a['round']==b['round']==1 and a['reason']is b['reason']is None
  left={key(x):x for x in a['responses']};right={key(x):x for x in b['responses']};assert len(left)==len(a['responses'])and len(right)==len(b['responses'])and left.keys()==right.keys()
  for k,x in left.items():
   y=right[k];assert x['query']==y['query']and x['status']==y['status']and x['reason']==y['reason']
  pairs=[]
  for i,x in enumerate(a['aboveProductionLimit']):
   old=left[key(x)];new=right[key(x)];remains=any(key(z)==key(x)for z in b['aboveProductionLimit'])
   assert old['query']==new['query']and old['status']==new['status']and old['reason']==new['reason']
   if remains:assert old['status']==new['status']=='stopped'and old['usedOperations']==new['usedOperations']==1000000
   else:assert old['usedOperations']>old['query']['productionLimit']==100000>=new['usedOperations']
   pairs.append({'identity':json.loads(key(x)),'query_sha256':hashlib.sha256(c(old['query']).encode()).hexdigest(),'old_above_pointer':'/proofExchange/aboveProductionLimit/'+str(i),'status':old['status'],'reason':old['reason'],'productionLimit':old['query']['productionLimit'],'comparisonLimit':old['query']['comparisonLimit'],'old_usedOperations':old['usedOperations'],'c3_usedOperations':new['usedOperations'],'remains_above':remains,'query_all_fields_exactly_equal':True,'old_response_pointer':'/proofExchange/responses/'+str(next(n for n,z in enumerate(a['responses'])if key(z)==key(x))),'c3_response_pointer':'/proofExchange/responses/'+str(next(n for n,z in enumerate(b['responses'])if key(z)==key(x)))})
  assert {k:v for k,v in l['assessment'].items()if k!='aboveProductionLimit'}=={k:v for k,v in r['assessment'].items()if k!='aboveProductionLimit'}
  cases.append({'entry_key':entry['entry_key'],'old_source':{k:l[k]for k in('machine','part','part_sha256','pointer','final')},'c3_source':{k:r[k]for k in('machine','part','part_sha256','pointer','final')},'old_assessment':l['assessment'],'c3_assessment':r['assessment'],'all_final_response_queries_status_reason_equal':True,'response_count':len(left),'above_pairs':pairs,'explanation':'同じ照会・同じstatus/reasonの応答で操作数がproductionLimit未満へ減少。必要数・証明数・使用/不使用数・候補数・比較停止数は不変。D1は発行/応答原本を別途読む。'})
 newabove=[{'entry_key':x['entry_key'],'assessment':x['assessment'],'source':{k:x[k]for k in('machine','part','part_sha256','pointer','final')}}for x in idx['proof_entries']['c3_only']if x['assessment']['aboveProductionLimit']]
 assert sum(x['assessment']['aboveProductionLimit']for x in newabove)==28
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','results_sha256':'5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099','shared_assessment_changes':cases,'old_total_above':92,'removed_shared_above':64,'new_entry_above':28,'c3_total_above':56,'accounting':'92 - (16 * 4) + 28 = 56','new_above_entries':newabove,'D1_full_original_response_reading_complete':False,'operation_algorithm_change_source_attribution':'範囲外。ここでは原応答の実操作数減少と同じ意味の照会/応答状態だけを記録。','all_proof_differences_attributed':False,'designer_acceptance':False}
 p=HERE/'shared-limits-attribution.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(p.name,p.stat().st_size,hashlib.sha256(p.read_bytes()).hexdigest())
if __name__=='__main__':main()
