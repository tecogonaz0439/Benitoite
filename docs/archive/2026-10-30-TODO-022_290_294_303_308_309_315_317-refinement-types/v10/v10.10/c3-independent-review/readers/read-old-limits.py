#!/usr/bin/env python3
"""受領済み旧9原本の指紋と、停止の発行→照会→応答→最終を読む。製品は起動しない。"""
import collections, hashlib, json
from pathlib import Path
R=Path(__file__).resolve().parent.parent
ROOT=R/'c3-formal-intake/observed/old-limits-01'
OUT=R/'c3-formal-reading/old-limits-readback.json'
def sha(b):return hashlib.sha256(b).hexdigest()
def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def ident(v):return canonical([v['path'],v['index'],v['candidate']])
def context(v):return {k:v[k] for k in ('premises','goal','sorts','productionLimit','comparisonLimit')}
def short(v):return {k:v[k] for k in v if k!='query'}
def main():
 raw=(ROOT/'request.json').read_bytes();q=json.loads(raw);receipt=json.loads((ROOT/'receipt.json').read_bytes())
 assert sha(raw)==receipt['requestSha256']
 assert q['resultsSha256']=={'old':'b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359'}
 refs=q['files'];assert len(refs)==receipt['references']==receipt['objects']==9
 assert {p.name for p in (ROOT/'objects').iterdir()}=={x['sha256']for x in refs}
 docs={}
 for ref in refs:
  b=(ROOT/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];docs[ref['sha256']]=json.loads(b)
 assert sum(x['bytes']for x in refs)==receipt['uniqueBytes']==117658755
 wasm={x['path']:x for x in refs if x['part']=='surface-all-0024'}
 def read(p):return docs[wasm[p]['sha256']]
 issued=read('input-0000/program/report-0.json')['proofExchange']; final=read('input-0000/program/report-1.json')['proofExchange'];queries=read('input-0000/program/queries-0/queries.json');response=read('input-0000/program/response-0-0.json')
 assert response['queriesSha256']==wasm['input-0000/program/queries-0/queries.json']['sha256']
 assert issued['basis']==queries['basis']==response['basis']==final['basis']
 assert len(queries['queryRows'])==len(response['responses'])==85
 assert {ident(x)for x in queries['queryRows']}=={ident(x)for x in response['responses']}
 assert len({ident(x)for x in queries['queryRows']})==85
 trials=final['tableTrials'];accepted=next(x['candidate']for x in trials if x['tried']and x['accepted'])
 stops=[]
 for ri,answer in enumerate(response['responses']):
  if answer['status']!='stopped':continue
  key=ident(answer)
  qm=[(i,x)for i,x in enumerate(queries['queryRows'])if ident(x)==key]
  om=[(i,x)for i,x in enumerate(issued['observations'])if ident(x['query'])==key]
  fm=[(i,x)for i,x in enumerate(final['comparisonLimitExceeded'])if ident(x)==key]
  assert len(qm)==len(om)==len(fm)==1
  qi,query=qm[0];oi,observation=om[0];fi,stop=fm[0]
  assert observation['query']==query==stop['query']
  assert answer['status']=='stopped'and answer['reason']=='comparisonStepsExhausted'
  assert answer['certificate']is None and answer['actions']==[]
  assert type(answer['usedOperations'])is int and query['comparisonLimit']<=answer['usedOperations']+1 and answer['usedOperations']<=query['comparisonLimit']
  assert all(stop[k]==answer[k]for k in ('path','index','candidate','status','reason','usedOperations'))
  assert observation['obligation']=='branchFact'and observation['status']=='required'
  assert answer['candidate']==accepted
  assert not any(ident(x['query'])==key for x in final['observations'])
  stops.append({'identity':json.loads(key),'query':query,'query_canonical_sha256':sha(canonical(query).encode()),'context_sha256':sha(canonical(context(query)).encode()),'issued_observation':observation,'answer':answer,'final_stop':stop,'pointers':{'issued':f'/proofExchange/observations/{oi}','queries':f'/queryRows/{qi}','response':f'/responses/{ri}','final':f'/proofExchange/comparisonLimitExceeded/{fi}'},'same_accepted_candidate':True,'valid_comparison_stop_contract':True,'issued_optional_obligation':'branchFact','final_observation_absent':True,'c3_counterpart_read':False})
 assert len(stops)==len(final['comparisonLimitExceeded'])==4
 summaries=[]
 for ref in refs:
  if not(ref['path'].endswith('report-1.json')or ref['path'].endswith('batch/report-0.json')):continue
  doc=docs[ref['sha256']]
  exchanges=[('/proofExchange',doc['proofExchange'])]if 'proofExchange'in doc else [(f'/outcomes/{i}/proofExchange',x['proofExchange'])for i,x in enumerate(doc['outcomes'])if x.get('proofExchange',{}).get('basis',{}).get('entry')==ref['entry_key']['entry']]
  assert len(exchanges)==1
  pointer,exchange=exchanges[0];above=exchange['aboveProductionLimit']
  assert exchange['stage']=='rechecked'and exchange['reason']is None and not exchange['rejectedCertificates']
  for item in above:
   assert item['usedOperations']>item['query']['productionLimit']
   assert item['query']['productionLimit']==100000 and item['query']['comparisonLimit']==1000000
  summaries.append({'entry_key':ref['entry_key'],'source':ref,'pointer':pointer,'stage':exchange['stage'],'round':exchange['round'],'reason':exchange['reason'],'aboveProductionLimit':len(above),'comparisonLimitExceeded':len(exchange['comparisonLimitExceeded']),'rejectedCertificates':len(exchange['rejectedCertificates']),'above_records':[dict(short(x),query_sha256=sha(canonical(x['query']).encode()),context_sha256=sha(canonical(context(x['query'])).encode()))for x in above],'tableTrials':exchange['tableTrials'],'observation_counts':[{'status':k[0],'obligation':k[1],'count':v}for k,v in sorted(collections.Counter((x['status'],x['obligation'])for x in exchange['observations']).items())]})
 assert len(summaries)==6 and sum(x['aboveProductionLimit']for x in summaries)==92 and sum(x['comparisonLimitExceeded']for x in summaries)==4
 result={'candidate_side':'old R50 only','request_sha256':sha(raw),'receipt_sha256':sha((ROOT/'receipt.json').read_bytes()),'all_9_raw_bytes_match':True,'unique_bytes':117658755,'source_refs':refs,'final_entries':summaries,'wasm_response_statuses':dict(collections.Counter(x['status']for x in response['responses'])),'wasm_accepted_table':accepted,'four_stops':stops,'interpretation':{'baseline_above_count':92,'baseline_comparison_stop_count':4,'stops_in_above_are_same_four':all(any(ident(x)==ident(s['answer'])for x in final['aboveProductionLimit'])for s in stops),'above_counters_are_not_unique_query_counts':True,'branchFact_is_optional_obligation_in_fixed_reader':True,'final_absence_requires_issued_observation_for_role':True,'c3_reading_complete':False,'designer_acceptance':False,'remaining':'C3実final・同入口の照会/応答・旧新proof-compareのD1全欄を受領後に対応付ける。旧基点92と別範囲の48/56を同じ分母にしない。'}}
 with OUT.open('x')as f:json.dump(result,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({'output':str(OUT.relative_to(R)),'bytes':OUT.stat().st_size,'sha256':sha(OUT.read_bytes()),'entries':len(summaries),'stops':len(stops),'baseline_above':92},ensure_ascii=False))
if __name__=='__main__':main()
