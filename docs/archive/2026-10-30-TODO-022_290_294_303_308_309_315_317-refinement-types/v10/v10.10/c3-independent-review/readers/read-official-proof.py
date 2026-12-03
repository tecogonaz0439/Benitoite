#!/usr/bin/env python3
"""正式proof全11欄と全配列を原入口・新回答・実装対応・停止・作業量へ結ぶ。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent
FIELDS={'version','left','right','failures','totals','proved','proofUsage','entryChanges','preparation','stops','rows'}
def sha(b):return hashlib.sha256(b).hexdigest()
def c(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def load(p):return json.loads(p.read_bytes())
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists()
 path=R/'c3-formal-intake/observed/old-01/received/files/run/proof-compare.json';raw=path.read_bytes();assert sha(raw)=='c36664992500779047829c853b337a2cb84ae0895b605a9b00645ca599b75737';doc=json.loads(raw);assert set(doc)==FIELDS and doc['version']==1
 assert doc['left'].endswith('/r50q/target/fconn-r50q4/merged-4a')and doc['right'].endswith('/v10-c3-formal/target/f-final-c3-20261202/merged')
 deltas=load(HERE/'proof-assessment-deltas.json');answers=load(HERE/'new-proof-answer-keys-original.json');cost=load(HERE/'four-response-costs.json');d1=load(HERE/'d1-pair-readback.json');impl=load(HERE/'implementation-correspondence-readback.json')
 expected_old=[x['old']['entry_key']for x in deltas['explicit_two_implementation_correspondences']];expected_new=[x['entry_key']for x in deltas['true_added_entries']]+[x['c3']['entry_key']for x in deltas['explicit_two_implementation_correspondences']]
 usage=doc['proofUsage'];assert set(usage)=={'compared','differing','onlyLeft','onlyRight','moved'}and usage['compared']==53250 and usage['differing']==[];assert sorted(map(c,usage['onlyLeft']))==sorted(map(c,expected_old));assert sorted(map(c,usage['onlyRight']))==sorted(map(c,expected_new));assert len(set(map(c,usage['onlyRight'])))==149 and usage['moved']=={'usedToUndetermined':0,'undeterminedToUsed':0}
 expected_changes=[{'entry':x['key'],'stage':['rechecked','rechecked'],'aboveProductionLimit':[x['differences']['aboveProductionLimit']['old'],x['differences']['aboveProductionLimit']['c3']]}for x in deltas['literal_common_changes']];assert sorted(map(c,doc['entryChanges']))==sorted(map(c,expected_changes))
 assert answers['all_query_response_documents_raw_bytes_verified']is True and len(answers['documents'])==21 and answers['best_statuses']=={'proved':137,'unsupported':5,'unproved':32};assert doc['proved']=={'lost':[],'missingWithCompleteExchange':[],'gained':answers['best_statuses']['proved']}
 assert doc['preparation']=={'right':[],'uncertifiedOnly':[],'leftOutcomes':[]}and doc['stops']=={'acceptedByD1':[],'invalid':[]};assert len(d1['four_stops'])==4 and all(x['same_accepted_candidate']and x['fixed_optional_obligation']and x['valid_comparison_stop_contract']and x['old_c3_full_answer_equal']for x in d1['four_stops'])
 def rowkey(entry):return {'group':entry['input'][0],'input':entry['input'][1],'kind':entry['entry']['mode'],'name':entry['entry']['target']}
 regressions=[{'key':rowkey(x),'right':None}for x in expected_old];rows=doc['rows'];assert rows['left']==53694 and rows['right']==53922 and rows['otherChanges']==[]and rows['p1Violations']==[]and rows['onlyRight']==230;assert sorted(map(c,rows['regressions']))==sorted(map(c,regressions));assert set(rows)=={'left','right','regressions','otherChanges','onlyRight','p1Violations'}
 assert doc['failures']==[{'condition':'proofUsage','count':2},{'condition':'rows','count':2}]
 for side,native in [('old','left'),('c3','right')]:
  for field in('rejectedCertificates','aboveProductionLimit','comparisonLimitExceeded','used','unused','undetermined','proved'):assert doc['totals'][native][field]==deltas['totals'][side][field]
 response_docs={}
 for side,source in [('left',HERE/'old-proof-entry-index.jsonl.gz'),('right',HERE/'actual-c3-index/proof-entries.jsonl.gz')]:
  count=0
  with gzip.open(source,'rt')as f:
   for line in f:count+=sum(x['responses']is not None and x['queries']is not None for x in json.loads(line)['rounds'])
  response_docs[side]=count;assert doc['totals'][side]['responseDocuments']==count
 assert response_docs=={'left':1018,'right':1039}
 for status in('proved','unproved','unsupported','stopped'):
  assert doc['totals']['right']['status:'+status]-doc['totals']['left']['status:'+status]==answers['response_statuses'].get(status,0)
 assert all(type(v)is int and v>=0 for side in doc['totals'].values()for v in side.values())
 sources=[]
 for name in ['proof-assessment-deltas.json','new-proof-answer-keys-original.json','four-response-costs.json','implementation-correspondence-readback.json','d1-pair-readback.json']:
  b=(HERE/name).read_bytes();sources.append({'path':name,'bytes':len(b),'sha256':sha(b)})
 public_doc={k:v for k,v in doc.items()if k not in('left','right')};public_doc['left']='<OLD-MERGED>';public_doc['right']='<C3-MERGED>'
 meanings={'version':'exact version1','left':'exact fixed old aggregate; only public locator is replaced','right':'exact fixed C3 aggregate; only public locator is replaced','failures':'formal command exited1: onlyLeft2 and row regressions2 refer to the same two old implementation IDs; source class/target/methods/empty supers and scope prove the two explicit counterparts; original keys/report unmodified','totals':'assessment fields and 1018/1039 response documents independently recounted; status increase equals new174 original answers; actions/used counters split into four common inputs,21 added documents and explicitly retained residual','proved':'all 137 gained proved answers reconstructed from original queries and responses in genuinely new entries; lost/missing arrays are empty in the exact official report; existing old/new answer sets were read by the formal original reader, not rerun here','proofUsage':'all53250 common entries usage agrees; all149 onlyRight=147 new+2 exact implementation counterparts; all2 onlyLeft mapped explicitly; differing empty and moved zeros','entryChanges':'all4 exact aboveProductionLimit changes; original final queries/statuses read and four rechecked stages verified','preparation':'all three arrays empty, no preparation exception inferred','stops':'acceptedByD1 and invalid both empty; existing4 are valid optional branchFact stops in the same accepted candidate, so not four D1 candidate-difference entries','rows':'all2 regressions are old implementation keys whose explicit new counterparts are read; otherChanges and P1 empty; literal onlyRight230=228 new+2 counterparts'}
 result={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','official_original':{'bytes':len(raw),'sha256':sha(raw)},'full_report_with_only_two_root_locators_replaced':public_doc,'all_root_fields_read':{k:{'read':True,'meaning':meanings[k]}for k in sorted(FIELDS)},'all_array_members_bound':True,'formal_original_exit_code':1,'proof_and_row_failure_records_explained_by_two_explicit_counterparts':True,'new_proved_context_answers':137,'response_document_counts':response_docs,'work_accounting_residual':cost['remaining_common_delta'],'work_accounting_residual_scope':'1014 common response documents other than the four explicitly reread; individual residual action sequences not re-transferred','all_individual_action_differences_read':False,'unexplained_proof_judgment_changes':0,'all_raw_payload_differences_attributed':False,'sources':sources,'formal_acceptance':False,'designer_acceptance':False}
 a.out.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'root_fields':len(FIELDS),'unexplained_proof_judgment_changes':0,'residual':cost['remaining_common_delta'],'formal_acceptance':False}))
if __name__=='__main__':main()
