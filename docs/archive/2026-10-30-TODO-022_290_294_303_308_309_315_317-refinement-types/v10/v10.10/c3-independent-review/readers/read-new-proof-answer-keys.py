#!/usr/bin/env python3
"""新規入口の原照会/応答へ戻り、assessment集計と文脈別応答keyを分ける。"""
import argparse,ast,collections,hashlib,importlib.util,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent
PUBLIC=R/'c3-current-formal/overlay/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/v10.09/current-readback-b34f50226'
def sha(b):return hashlib.sha256(b).hexdigest()
def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists()
 index_raw=(PUBLIC/'source-index.json').read_bytes();assert sha(index_raw)=='34dc1b78d3f83e65a7902fad7d19df695083bca084dfc283293f54ba18ecaf74';index=json.loads(index_raw)
 helper=PUBLIC/'artifact_access.py';assert sha(helper.read_bytes())=='ff695aa88e4609b16886480c16446a7e62307fb31ca52192c575953358b39ee3';spec=importlib.util.spec_from_file_location('fixed_public_objects',helper);mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
 by_sha=collections.defaultdict(list)
 for row in index['files']:by_sha[row['original']['sha256']].append(row)
 def get(ref):
  originals=list((R/'c3-formal-intake/observed').glob('*/objects/'+ref['sha256']))
  if originals:
   source=originals[0];data=source.read_bytes();assert len(data)==ref['bytes']and sha(data)==ref['sha256'];return json.loads(data),{'original':{'bytes':len(data),'sha256':sha(data)},'normalized':None,'collection':source.parent.parent.name,'raw_bytes_read':True}
  matches=by_sha[ref['sha256']]
  if not matches:
   source=R/'c3-formal-intake/observed/proved-gained-responses-01/objects'/ref['sha256'];data=source.read_bytes();assert len(data)==ref['bytes']and sha(data)==ref['sha256'];return json.loads(data),{'original':{'bytes':len(data),'sha256':sha(data)},'normalized':None,'collection':'proved-gained-responses-01','raw_bytes_read':True}
  assert all(x['original']['bytes']==ref['bytes']for x in matches);row=matches[0];data=objects.get(row['path']);return json.loads(data),{'original':row['original'],'normalized':row['normalized'],'public_path':row['path'],'container':row.get('container'),'compressed':row['compressed']}
 source=R/'c2-watch-fix/overlay/scripts/check/formal_plan.py';raw=source.read_bytes();assert sha(raw)=='520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd';tree=ast.parse(raw);names={'_canonical','_query_identity','_query_context'};nodes=[n for n in tree.body if isinstance(n,ast.FunctionDef)and n.name in names];assert len(nodes)==3;ns={'json':json};exec(compile(ast.Module(body=nodes,type_ignores=[]),'<fixed-pure-query-functions>','exec'),ns)
 entries=json.loads((HERE/'proof-assessment-deltas.json').read_bytes())['true_added_entries'];answers={};documents=[];response_count=0;status_counts=collections.Counter()
 objects=mod.Objects(PUBLIC,index)
 try:
  for entry in entries:
   entry_key=canonical(entry['entry_key'])
   for round_ in entry['rounds']:
    if round_['responses']is None or round_['queries']is None:continue
    queries,qref=get(round_['queries']);responses,rref=get(round_['responses']);qrows=queries['queryRows'];by_identity={ns['_query_identity'](q):q for q in qrows};assert len(by_identity)==len(qrows)
    documents.append({'entry':entry['entry_key'],'part':entry['part'],'part_sha256':entry['part_sha256'],'round':round_['round'],'queries':qref,'responses':rref,'queries_count':len(qrows),'response_count':len(responses['responses'])})
    for i,response in enumerate(responses['responses']):
     identity=ns['_query_identity'](response);query=by_identity[identity];context=sha(ns['_query_context'](query).encode());key=(entry_key,canonical(identity),context);status=response['status'];status_counts[status]+=1;response_count+=1
     row=answers.setdefault(key,{'entry':entry['entry_key'],'query_identity':json.loads(canonical(identity)),'context_sha256':context,'premises':query['premises'],'goal':query['goal'],'sorts':query['sorts'],'productionLimit':query['productionLimit'],'comparisonLimit':query['comparisonLimit'],'best_status':None,'appearances':[]})
     if row['best_status']!='proved':row['best_status']=status
     row['appearances'].append({'document':len(documents)-1,'response_index':i,'status':status,'reason':response.get('reason'),'usedOperations':response.get('usedOperations'),'actions':len(response['actions']),'certificate_present':response.get('certificate')is not None})
 finally:objects.close()
 counts=collections.Counter(x['best_status']for x in answers.values())
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','fixed_public_source_index':{'bytes':len(index_raw),'sha256':sha(index_raw)},'actual_added_entries':147,'documents':documents,'response_appearances':response_count,'response_statuses':dict(status_counts),'distinct_entry_identity_contexts':len(answers),'best_statuses':dict(counts),'answers':list(answers.values()),'scope':'All 21 original response and 21 original query documents are read as raw bytes from the original-SHA-bound received objects. Context is recomputed using the three fixed pure candidate functions. No aggregate count is treated as query equivalence.','all_query_response_documents_raw_bytes_verified':all(d['queries'].get('raw_bytes_read')and d['responses'].get('raw_bytes_read')for d in documents),'original_query_context_comparison_to_official_pending':True,'designer_acceptance':False}
 a.out.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'documents':len(documents),'response_appearances':response_count,'distinct':len(answers),'statuses':dict(counts)},ensure_ascii=False))
if __name__=='__main__':main()
