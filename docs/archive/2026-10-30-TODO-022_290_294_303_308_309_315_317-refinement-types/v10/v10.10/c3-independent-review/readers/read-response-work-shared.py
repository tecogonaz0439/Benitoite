#!/usr/bin/env python3
"""共用の1014文書/6997応答投影を全行読み、元part指紋と全体計数へ独立に結合する。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent;PUBLIC=R/'c3-acceptance/response-costs-public'
def sha(b):return hashlib.sha256(b).hexdigest()
def c(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();mraw=(PUBLIC/'manifest.json').read_bytes();assert sha(mraw)=='627d19d1678482023ef94c7beca9d507aede114bec688567a22b37c560d5daa6';manifest=json.loads(mraw)
 entries=manifest['files'];entries=entries.values()if isinstance(entries,dict)else entries
 pins=[]
 for ref in entries:
  name=ref.get('path',ref.get('name'));data=(PUBLIC/name).read_bytes();assert len(data)==ref['bytes']and sha(data)==ref['sha256'];pins.append({'public_path':'../c3-response-costs/'+name,'bytes':len(data),'sha256':sha(data)})
 summary=json.loads((PUBLIC/'summary.json').read_bytes());index_raw=gzip.decompress((PUBLIC/'index.json.gz').read_bytes());index=json.loads(index_raw);assert len(index_raw)==summary['observedInputs']['otherCommonIndex']['bytes']and sha(index_raw)==summary['observedInputs']['otherCommonIndex']['sha256'];assert index['warnings']==[]and index['unmatched_identity_context_documents']==[]
 roots={'old':R/'c2-formal-reading/old-source-metadata','c3':R/'c3-formal-intake/observed/close-01/received/files/run/merged'};parts={};selections={}
 for side,root in roots.items():
  data=(root/'results.json').read_bytes();assert sha(data)==summary['twoResults'][side];j=json.loads(data);selections[side]={x['id']:x for x in j['parts']if x['id'].startswith('surface-all-')}
 def check_source(side,source):
  identifier=source['part']['id'];sel=selections[side][identifier];assert sel['sha256']==source['part']['sha256']and sel['machine']==source['part']['machine']and sel['resultPath']==source['part']['path']
  key=side,identifier
  if key not in parts:
   data=(roots[side]/sel['resultPath']).read_bytes();assert sha(data)==sel['sha256']and len(data)==source['part']['bytes'];j=json.loads(data);parts[key]={x['path']:x for x in j['artifacts']}
  for name in('queries','responses'):assert parts[key][source[name]['path']]==source[name]
 documents={x['document_id']:x for x in index['documents']};assert len(documents)==1014;seen=set();counts=collections.Counter();ops=collections.Counter();random906=[]
 with gzip.open(PUBLIC/'response-deltas.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);doc=documents[row['document_id']];assert row['input']==doc['input']and row['entry']==doc['entry']and row['round']==doc['round'];key=row['document_id'],c(row['identity']),row['context_canonical']['sha256'];assert key not in seen;seen.add(key)
   for side in('old','c3'):
    source=row['sources'][side];check_source(side,source);assert source['queries']==doc[side]['references']['queries']and source['responses']==doc[side]['references']['responses'];assert source['input']==row['input']and source['entry']==row['entry'];assert source['query_row_canonical']==row['sources']['old']['query_row_canonical']
   assert set(row['differing_fields'])<={'actions','usedOperations'}and row['old']['status']==row['c3']['status']and row['old']['reason']==row['c3']['reason']and row['old']['certificate']==row['c3']['certificate']
   for field in('actions','usedOperations'):
    delta=row['c3'][field]-row['old'][field];assert delta==row['delta'][field];counts[field]+=delta
   counts['answers']+=1;counts['action_changed_answers']+=not row['actual_action_content_equal'];assert row['actual_action_content_equal']==(row['old']['actions_canonical']==row['c3']['actions_canonical'])
   if not row['actual_action_content_equal']:
    for item in row['actual_action_multiset_deltas']:
     action=item['action'];assert set(action)=={'work'}and set(action['work'])=={'phase','op'}and item['delta']==item['c3']-item['old'];assert item['canonical_content']=={'bytes':len(c(action).encode()),'sha256':sha(c(action).encode())};ops[action['work']['phase'],action['work']['op']]+=item['delta']
   if row['input']=={'group':'random','input':'random-906.bnt'}and row['entry']=={'mode':'program','target':None,'variant':'original'}and row['identity']['path']==[0,38,1,0,0,3]and row['identity']['index']==0:random906.append({'identity':row['identity'],'round':row['round'],'old_used':row['old']['usedOperations'],'c3_used':row['c3']['usedOperations'],'actions_equal':row['actual_action_content_equal'],'old_actions':row['old']['actions'],'c3_actions':row['c3']['actions']})
 assert counts['answers']==6997 and counts['actions']==5150 and counts['usedOperations']==141146 and counts['action_changed_answers']==2953,dict(counts)
 assert dict(ops)=={('search','element'):144,('search','node'):2053,('writeCertificate','node'):2953},dict(ops)
 assert len(random906)==6 and all(x['old_used']==8307 and x['c3_used']==29629 and x['actions_equal']and x['old_actions']==x['c3_actions']==0 for x in random906),random906
 old=summary['allTotals']['old'];new=summary['allTotals']['c3'];four=json.loads((HERE/'four-response-costs.json').read_bytes());remaining={}
 for field in('actions','usedOperations'):
  delta=new[field]-old[field];remaining[field]=delta-four['four_common_delta'][field]-four['new_21_document_delta'][field]-counts[field];assert remaining[field]==0
 result={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','shared_publication_manifest':{'bytes':len(mraw),'sha256':sha(mraw)},'public_path_base':'directory containing results.md of this independent review','shared_publication_pins':pins,'all1014_documents_and6997_answers_bound':True,'actual_part_artifact_maps_rechecked':len(parts),'answer_counter_totals':dict(counts),'actual_action_multiset_changes':[{'phase':phase,'op':op,'delta':value}for(phase,op),value in sorted(ops.items())],'random906_six_empty_action_answers':random906,'random906_operations_delta':127932,'random906_internal_cause':'not inferable from the recorded empty action arrays; not explained by the5150 trace-element increase','residual_after_four_plus_new21_plus_shared1014':remaining,'status_reason_certificate_differences':0,'native_original_totals':summary['allTotals'],'all_response_work_counter_deltas_accounted':True,'all_raw_internal_instruction_causes_identified':False,'scope':'Original shared reader verified query/response source bytes and every identity/context; this independent pass rechecks every projected row, actual selected part/artifact refs, all sums and the shared original hashes. Large response payloads are not copied twice.','designer_acceptance':False}
 a.out.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'answers':len(seen),'parts':len(parts),'remaining':remaining,'counts':dict(counts)}))
if __name__=='__main__':main()
