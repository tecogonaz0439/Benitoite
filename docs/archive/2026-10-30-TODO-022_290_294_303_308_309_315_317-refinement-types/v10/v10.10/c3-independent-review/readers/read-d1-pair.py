#!/usr/bin/env python3
"""旧/C3の同じD1四停止を発行・照会・応答・最終の実原本に結ぶ。"""
import hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
OLD=R/'c3-formal-intake/observed/old-limits-01';CURRENT=R/'c3-formal-intake/observed/current-details-01';CHILD=R/'c3-formal-intake/observed/child-and-d1-01'
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def sha(b):return hashlib.sha256(b).hexdigest()
def key(x):return c([x['path'],x['index'],x['candidate']])
def load(p):return json.loads(p.read_bytes())
def raw(root,ref):
 b=(root/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];return json.loads(b)
def main():
 request=load(HERE/'d1-c3-01.request.json');oldreq=load(OLD/'request.json');pins={x['role']:x for x in request['files']};oldpins={x['path']:x for x in oldreq['files']if x['part']=='surface-all-0024'};provenance=[];docs={}
 for role,pin in pins.items():
  root=CHILD if role=='responses'else CURRENT;source_req=load(root/'request.json');receipt=load(root/'receipt.json');assert sha((root/'request.json').read_bytes())==receipt['requestSha256'];matches=[x for x in source_req['files']if all(x[k]==pin[k]for k in('side','machine','part','path','bytes','sha256'))];assert len(matches)==1
  docs[role]=raw(root,pin);provenance.append({'role':role,'ref':pin,'collection':root.name,'collection_request_sha256':receipt['requestSha256'],'collection_receipt_sha256':sha((root/'receipt.json').read_bytes())})
 issued,queries,response=docs['issued']['proofExchange'],docs['queries'],docs['responses'];assert response['queriesSha256']==pins['queries']['sha256'];assert issued['basis']==queries['basis']==response['basis']
 oq=raw(OLD,oldpins['input-0000/program/queries-0/queries.json']);oraw=raw(OLD,oldpins['input-0000/program/response-0-0.json']);oi=raw(OLD,oldpins['input-0000/program/report-0.json'])['proofExchange']
 assert queries['queryRows']==oq['queryRows']and len(queries['queryRows'])==len(response['responses'])==85
 assert issued['observations']==oi['observations']
 c3ref=next(x['c3']for x in load(HERE/'actual-c3-index/actual-key-correspondence.json')['proof_entries']['changed_assessments']if x['entry_key']['input'][1].endswith('json-wasm-same'))
 final_path=R/'c3-formal-intake/observed/close-01/received/files/run/merged'/Path(c3ref['metadata']).parent/c3ref['final']['path'];b=final_path.read_bytes();assert len(b)==c3ref['final']['bytes']and sha(b)==c3ref['final']['sha256'];final=json.loads(b)['proofExchange'];assert final['basis']==issued['basis']
 accepted=next(x['candidate']for x in final['tableTrials']if x['tried']and x['accepted']);stops=[]
 for i,a in enumerate(response['responses']):
  if a['status']!='stopped':continue
  ident=key(a);qis=[(j,x)for j,x in enumerate(queries['queryRows'])if key(x)==ident];obs=[(j,x)for j,x in enumerate(issued['observations'])if key(x['query'])==ident];end=[(j,x)for j,x in enumerate(final['comparisonLimitExceeded'])if key(x)==ident];old=[(j,x)for j,x in enumerate(oraw['responses'])if key(x)==ident]
  assert len(qis)==len(obs)==len(end)==len(old)==1
  qi,q=qis[0];oii,o=obs[0];fi,f=end[0];oldi,olda=old[0]
  assert a==olda and q==o['query']==f['query']and a['candidate']==accepted
  assert a['reason']=='comparisonStepsExhausted'and a['certificate']is None and a['actions']==[]and q['comparisonLimit']<=a['usedOperations']+1 and a['usedOperations']<=q['comparisonLimit']
  assert o['obligation']=='branchFact'and o['status']=='required'
  assert all(a[k]==f[k]for k in('path','index','candidate','status','reason','usedOperations'))
  assert not any(key(z['query'])==ident for z in final['observations'])
  stops.append({'identity':json.loads(ident),'query':q,'query_sha256':sha(c(q).encode()),'context_sha256':sha(c({k:q[k]for k in('premises','goal','sorts','productionLimit','comparisonLimit')}).encode()),'issued_observation':o,'old_answer':olda,'c3_answer':a,'c3_final_stop':f,'pointers':{'c3_queries':'/queryRows/'+str(qi),'c3_issued':'/proofExchange/observations/'+str(oii),'c3_response':'/responses/'+str(i),'old_response':'/responses/'+str(oldi),'c3_final':'/proofExchange/comparisonLimitExceeded/'+str(fi)},'old_c3_full_answer_equal':True,'same_accepted_candidate':True,'fixed_optional_obligation':True,'valid_comparison_stop_contract':True})
 assert len(stops)==len(final['comparisonLimitExceeded'])==4
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','results_sha256':request['resultsSha256']['c3'],'provenance':provenance,'c3_final':c3ref['final'],'c3_part_sha256':c3ref['part_sha256'],'old_c3_all_85_queries_exactly_equal':True,'old_c3_all_issued_observations_exactly_equal':True,'four_stops':stops,'scope_judgment':'旧新同じ4つの任意branchFactの比較上限停止。固定読解器が要求する停止構造を全件満たす。原proof-compareのD1全欄との対応は受領後に確認する。','proof_compare_all_fields_read':False,'all_formal_differences_attributed':False,'designer_acceptance':False}
 p=HERE/'d1-pair-readback.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(p.name,p.stat().st_size,sha(p.read_bytes()))
if __name__=='__main__':main()
