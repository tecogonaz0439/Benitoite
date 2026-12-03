#!/usr/bin/env python3
"""公開ディレクトリだけで指紋・元Gitバイト・raw役割の内部整合を再読する。受入を代行しない。"""
import argparse,collections,gzip,hashlib,json,tarfile
from pathlib import Path
PRIVATE=(bytes.fromhex('2f55736572732f'),bytes.fromhex('2f686f6d652f'),bytes.fromhex('2f707269766174652f'),b'work'+b'/m014',b'private'+b'/AGENTS',b'docs'+b'/todo/')
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(gzip.decompress(p.read_bytes())if p.name.endswith('.gz')else p.read_bytes())
def scan_gzip(p):
 h=hashlib.sha256();n=0;tail=b''
 with gzip.open(p,'rb')as f:
  for b in iter(lambda:f.read(1024*1024),b''):
   assert not any(x in tail+b for x in PRIVATE),str(p);h.update(b);n+=len(b);tail=(tail+b)[-128:]
 return {'bytes':n,'sha256':h.hexdigest()}
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--public',type=Path,default=Path('.'));ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();root=a.public.resolve();assert not a.out.exists();manifest=load(root/'manifest.json');seen=set();gzip_checks=[]
 for ref in manifest['files']:
  path=Path(ref['path']);assert not path.is_absolute()and'..'not in path.parts and ref['path']not in seen;seen.add(ref['path']);p=root/path;b=p.read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];assert not any(x in b for x in PRIVATE)
  if p.suffix=='.gz':gzip_checks.append({'path':ref['path'],**scan_gzip(p)})
 assert len(seen)==manifest['file_count'];assert {str(p.relative_to(root))for p in root.rglob('*')if p.is_file()and p.name!='manifest.json'}==seen
 objects={x['sha256']:x for x in load(root/'original-objects.json')['objects']}
 for digest,ref in objects.items():b=(root/ref['path']).read_bytes();assert len(b)==ref['bytes']and sha(b)==digest
 d=load(root/'evidence/diagnostic-source-readback.json');diagnostic_count=0
 for row in d['rows']:
  b={}
  for side in('old','c3'):
   ref=row[side+'_source'];raw=(root/objects[ref['sha256']]['path']).read_bytes();assert len(raw)==ref['bytes']and sha(raw)==ref['sha256'];assert hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==ref['blob'];b[side]=raw
  l,r=row['old_location'],row['c3_location'];assert b['old'][l['start']:l['end']]==b['c3'][r['start']:r['end']]==bytes.fromhex(row['selected_bytes_hex']);assert r['start']-l['start']==sum(x['byte_delta']for x in row['comment_changes']);diagnostic_count+=1
 assert diagnostic_count==351
 with tarfile.open(root/'originals/old-named-scopes.tgz','r:gz')as tar:
  scopes={}
  for member in tar:
   assert member.isfile()and not Path(member.name).is_absolute()and'..'not in Path(member.name).parts;raw=tar.extractfile(member).read();assert not any(x in raw for x in PRIVATE)
   if member.name.startswith('objects/'):
    digest=member.name.split('/')[1];assert sha(raw)==digest;scope=json.loads(raw);key=json.dumps(scope['key'],sort_keys=True);assert key not in scopes;scopes[key]=digest
   else:assert member.name=='receipt.json'
 assert len(scopes)==1832
 role_root=root/'evidence/raw';artifact={};group_ids=set()
 with gzip.open(role_root/'proof-role-groups.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);assert row['id']not in group_ids;group_ids.add(row['id'])
 for side in('old','c3'):
  with gzip.open(role_root/(side+'-artifact-bindings.jsonl.gz'),'rt')as f:
   for line in f:
    row=json.loads(line);assert row['id']not in artifact and row['owner_binding']is not None;assert set(row['proof_role_groups'])<=group_ids
    artifact[row['id']]={'bytes':row['bytes'],'sha256':row['sha256'],'owner':row['owner'],'mirror_of':row.get('mirror_of')}
 mirrors=0
 for ident,item in artifact.items():
  if item['mirror_of']:
   other=artifact[item['mirror_of']];assert(item['bytes'],item['sha256'])==(other['bytes'],other['sha256'])and item['owner']==other['owner'];mirrors+=1
 assert mirrors==147746 and len(group_ids)==4877
 rawcount=0;endcount=0
 with gzip.open(role_root/'raw-candidates.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);assert row['designer_acceptance']is False
   for side,e in row['endpoints'].items():
    ref=artifact[e['artifact']];expected=row['left']if side=='old'else row['right'];assert [ref['bytes'],ref['sha256']]==expected and ref['owner']==e['owner'];endcount+=1
   rawcount+=1
 assert rawcount==161951 and endcount==199126
 same_slots=0;same_owners=0;different_owners=0
 with gzip.open(role_root/'same-fingerprint/same-fingerprint-slots.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);left,right=row['old'],row['c3']
   for endpoint in(left,right):
    ref=artifact[endpoint['id']];assert(ref['bytes'],ref['sha256'],ref['owner'])==(endpoint['bytes'],endpoint['sha256'],endpoint['owner'])
   assert(left['bytes'],left['sha256'])==(right['bytes'],right['sha256']);assert row['logical_owner_equal']==(left['owner']==right['owner']);assert row['designer_acceptance']is False;same_slots+=1
   if row['logical_owner_equal']:same_owners+=1
   else:different_owners+=1
 assert(same_slots,same_owners,different_owners)==(62499,12679,49820)
 layout=load(role_root/'named-layout-readback.json.gz');assert layout['alias_counts']=={'old':1390,'c3':1428}and layout['alias_target_bytes_reproduced']=={'old':5,'c3':1428}
 assert [x['key']for x in layout['extra_ordinal_1390_to_1427']]==[{'group':'random','input':f'random-{n}.bnt'}for n in range(962,1000)]
 official=load(root/'evidence/official-proof-reading.json');proof=official['full_report_with_only_two_root_locators_replaced'];assert len(official['all_root_fields_read'])==11 and all(x['read']for x in official['all_root_fields_read'].values())
 assert proof['proved']=={'lost':[],'missingWithCompleteExchange':[],'gained':137}and proof['proofUsage']['compared']==53250 and len(proof['proofUsage']['onlyLeft'])==2 and len(proof['proofUsage']['onlyRight'])==149
 assert len(proof['entryChanges'])==4 and len(proof['rows']['regressions'])==2 and proof['rows']['onlyRight']==230 and proof['rows']['p1Violations']==[]and not official['formal_acceptance']
 newer=load(root/'evidence/new-proof-answer-keys-original.json');assert newer['all_query_response_documents_raw_bytes_verified']and len(newer['documents'])==21 and len(newer['answers'])==174
 context_keys=set()
 for answer in newer['answers']:
  context={key:answer[key]for key in('premises','goal','sorts','productionLimit','comparisonLimit')};canonical=json.dumps(context,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();assert sha(canonical)==answer['context_sha256']
  identity=json.dumps([answer['entry'],answer['query_identity'],answer['context_sha256']],sort_keys=True,separators=(',',':'),ensure_ascii=False);assert identity not in context_keys;context_keys.add(identity)
 answer_statuses=collections.Counter(x['best_status']for x in newer['answers']);assert answer_statuses=={'proved':137,'unproved':32,'unsupported':5}
 cost=load(root/'evidence/four-response-costs.json')
 for field in('actions','usedOperations'):assert cost['whole_official_delta'][field]==cost['four_common_delta'][field]+cost['new_21_document_delta'][field]+cost['remaining_common_delta'][field]
 original_raw_count=0
 with gzip.open(root/'evidence/official-raw-role-bindings.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);value=row['raw_value'];basis=row['roles'];assert(value['part'],value['path'],value['left'],value['right'])==(basis['part'],basis['path'],basis['left'],basis['right']);assert not row['accepted'];original_raw_count+=1
 assert original_raw_count==161648
 redistribution=load(root/'evidence/input-redistribution.json.gz');assert len(redistribution['all_input_correspondences'])==1951
 assert sum(x['old']is not None for x in redistribution['all_input_correspondences'])==1832 and sum(x['new_input']for x in redistribution['all_input_correspondences'])==119
 assert sum(redistribution['new_part_input_origins']['old_existing'].values())==300 and not redistribution['new_part_input_origins']['genuinely_new']
 obligations=load(root/'obligations59.json');assert len(obligations['rows'])==59 and not obligations['designer_final_acceptance']and all(not row['designer_final_acceptance']for row in obligations['rows'])
 result={'public_manifest_sha256':sha((root/'manifest.json').read_bytes()),'files_checked':len(seen),'private_path_tokens_found':0,'gzip_content_checks':gzip_checks,'small_objects_checked':len(objects),'diagnostic_Git_pairs_checked':351,'old_nested_raw_scopes':len(scopes),'artifact_role_records':len(artifact),'proof_role_groups':len(group_ids),'exact_mirrors_rejoined':mirrors,'raw_candidate_pairs':rawcount,'raw_candidate_endpoints':endcount,'official_raw_rows_checked':original_raw_count,'official_proof_root_fields_checked':11,'new_proved_context_answers_checked':137,'actual_input_correspondences_checked':1951,'same_fingerprint_slots_checked':same_slots,'same_fingerprint_owner_equal':same_owners,'same_fingerprint_owner_changed':different_owners,'obligations':59,'designer_acceptance':False,'formal_raw_or_proof_meaning_acceptance_evaluated':False,'product_or_remote_execution':False}
 with a.out.open('x')as f:json.dump(result,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({k:v for k,v in result.items()if k!='gzip_content_checks'},ensure_ascii=False))
if __name__=='__main__':main()
