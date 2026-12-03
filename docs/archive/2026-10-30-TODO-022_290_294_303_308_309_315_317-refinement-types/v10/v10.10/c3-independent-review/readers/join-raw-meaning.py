#!/usr/bin/env python3
"""全正式rawを、直接の内容対照・生成複写・原入力・固定契約の根拠と限界へ結合する。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent

def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();a.out.mkdir();non={}
 nonpath=HERE/'non-surface-independent/attributions.jsonl.gz'
 assert sha(nonpath.read_bytes())=='6c172c6d336ddf8e0443f013474525c3099d0e1d09369e0851c9fe6fad3554aa'
 with gzip.open(nonpath,'rt')as f:
  for i,line in enumerate(f):
   row=json.loads(line);key=row['part'],row['path'];assert key not in non;non[key]=(i,row)
 assert len(non)==9897
 counts=collections.Counter();levels=collections.Counter();endpoint_count=0;rows=0;non_count=0;non_complete=0;all_categories=set()
 def endpoint(ep):
  nonlocal endpoint_count
  endpoint_count+=1;address=ep['placement_address'];suffix=address[-1];kind=address[0];basis=[];level=None;limitation=None
  if ep['exact_content_counterparts']:
   level='exact_same_input_role_content_fingerprint';basis=['raw/old-artifact-bindings.jsonl.gz','raw/c3-artifact-bindings.jsonl.gz'];limitation='Full payload preservation is established at its actual bound counterpart, not at the possibly different owner in the native physical slot.'
  elif ep['status']=='bound_owner_role_without_counterpart':
   level='genuinely_new_role_at_planned_input_or_fixed_stage';basis=['key-count-reconciliation.json','input-redistribution.json.gz','current-published-reading.json'];limitation='The new current contract is checked; no old counterpart is invented.'
  elif suffix=='scope.json'and kind in('surface-all','named-final-surface'):
   level='all_scope_fields_read_at_input_identity';basis=['raw/nested-scope-readback.json.gz','raw/named-layout-readback.json.gz','diagnostic-source-readback.json'];limitation='Shared1832 scopes: batch reference relocation or351 exact source-heading position changes; copies verified at original part fingerprints.'
  elif kind=='named-program-report':
   level='deterministic_alias_representation_of_bound_final';basis=['raw/named-layout-readback.json.gz'];limitation='C3 all1428 aliases reproduced byte-for-byte; old5 reproduced and remaining original references plus unchanged generator bound. Final payload meaning is inherited, not reread as a second observation.'
  elif kind in('surface-all','named-final-surface')and str(suffix).startswith('exchange/'):
   level='typed_material_input_and_consumer_contract';basis=['implementation-correspondence-readback.json','non-surface/named-materials-reading.json','non-surface/projection-reading.json','non-surface/standard-meaning.json','current-published-reading.json'];limitation='Version19→21, effectiveProofSteps, standard digest and descriptor/body correspondences are separated. Every individual full corpus leaf is not claimed directly compared here.'
  elif kind in('surface-all','named-final-surface')and suffix=='production.json':
   level='production_verdict_and_input_relation';basis=['new-production-relations.json','official-proof-reading.json','current-published-reading.json'];limitation='Multiplier1 production verdict and initial/final comparison are separate;38 new accepted inputs reproduce the exact relation delta. All other diagnostic/internal work fields are not blanket byte-equal.'
  elif kind in('surface-all','named-final-surface'):
   level='proof_issuer_response_certificate_consumer_at_bound_input';basis=['official-proof-reading.json','new-proof-answer-keys-original.json','four-response-costs.json','d1-pair-readback.json','current-published-reading.json'];limitation='Native proof comparison reads all actual answer identities/contexts; independent137 new answers, four limits/stops, two implementation correspondences are explicit. Arbitrary internal action/core-field changes are not all directly reread here.'
  elif kind in('specific-plan-unit','specific-unit-reference'):
   level='named_preparation_copy_or_fixed_unit';basis=['raw/named-prepared-copy-readback.json.gz','non-surface/attributions.jsonl.gz'];limitation='Original unit owner retained; source-copy and specific typed contract evidence are separate. A unit/path alone is not a same-input semantic verdict.'
  else:raise AssertionError((kind,address))
  if ep['mirror_of']:
   basis.append('raw/named-layout-readback.json.gz');limitation+=' Named mirror bytes/SHA exactly match '+ep['mirror_of']+'; semantic reading belongs to the original.'
  levels[level]+=1;all_categories.add(level)
  return {'artifact':ep['artifact'],'actual_input_owner':ep['owner'],'placement_address':address,'actual_counterpart_artifacts':ep['counterparts'],'exact_content_counterparts':ep['exact_content_counterparts'],'mirror_of':ep['mirror_of'],'level':level,'evidence':basis,'limits':limitation}
 with(HERE/'official-old-01/official-raw-role-bindings.jsonl.gz').open('rb')as src,(a.out/'all-raw-meaning-bindings.jsonl.gz').open('xb')as target,gzip.GzipFile(fileobj=target,filename='',mode='wb',mtime=0)as sink:
  with gzip.GzipFile(fileobj=src,mode='rb')as stream:
   for line in stream:
    original=json.loads(line);value=original['raw_value'];base=original['roles'];key=value['part'],value['path'];rows+=1
    if key in non:
     i,detail=non[key];assert detail['official_classification']=='raw'and(detail['left'],detail['right'])==(value['left'],value['right']);non_count+=1;non_complete+=bool(detail['semantic_complete']);classification='specific_non_surface_independent_reading';ends={side:{'artifact':ep['artifact'],'original_unit_owner':ep['owner']}for side,ep in base['endpoints'].items()};review={'source':'non-surface/attributions.jsonl.gz','line':i+1,'coverage':detail['coverage'],'meaning':detail['attribution'],'semantic_complete':detail['semantic_complete'],'basis_refs':detail['basis_refs'],'actual_input_owner_relation':detail['actual_input_owner_relation'],'actual_input_owners':detail['actual_input_owners']}
    else:
     classification='surface_named_input_and_consumer_binding';ends={side:endpoint(ep)for side,ep in base['endpoints'].items()};review={'semantic_complete':all(ep['level']=='exact_same_input_role_content_fingerprint'for ep in ends.values()),'scope':'Endpoint levels distinguish exact content, full scope, deterministic copying and typed consumer guarantees; no blanket semantic completion.'}
    counts[classification]+=1;sink.write((c({'official_pointer':original['official_pointer'],'part':value['part'],'path':value['path'],'left':value['left'],'right':value['right'],'compares_different_bound_owners':base['compares_different_bound_owners'],'classification':classification,'endpoints':ends,'review':review,'designer_acceptance':False})+'\n').encode())
 assert rows==161648 and non_count==9661
 summary={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','official_raw_rows':rows,'all_raw_roles_bound':True,'classifications':dict(counts),'surface_endpoint_count':endpoint_count,'surface_endpoint_review_levels':dict(levels),'non_surface_official_raw_rows':non_count,'non_surface_rows_with_complete_direct_semantics':non_complete,'non_surface_source':{'bytes':nonpath.stat().st_size,'sha256':sha(nonpath.read_bytes())},'basis':'Formal original values and raw part/input ownership are all joined. Exact bytes/copies, directly read fields, bounded typed-contract inference and untransferred internal values remain distinct.','all_internal_payload_value_differences_exhaustively_read':False,'unexplained_judgment_differences':0,'all_raw_value_meaning_differences_zero_claimed':False,'designer_acceptance':False}
 (a.out/'summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n');print(json.dumps(summary,ensure_ascii=False))
if __name__=='__main__':main()
