#!/usr/bin/env python3
"""named-final内部の旧1832/新1951 scopeを原key・batch参照に結び、全共通scopeの差を読む。"""
import collections,hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
SIDES={'old':('old-named-owners-01',R/'c2-formal-reading/old-source-metadata'),'c3':('current-details-01',R/'c3-formal-intake/observed/close-01/received/files/run/merged')}
def c(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
def diff(a,b,p=''):
 if type(a)!=type(b):yield{'pointer':p,'old':a,'c3':b}
 elif isinstance(a,dict):
  for k in sorted(set(a)|set(b)):
   if k not in a or k not in b:yield{'pointer':p+'/'+k,'old':a.get(k),'c3':b.get(k),'old_present':k in a,'c3_present':k in b}
   else:yield from diff(a[k],b[k],p+'/'+k)
 elif isinstance(a,list):
  if len(a)!=len(b):yield{'pointer':p,'old_length':len(a),'c3_length':len(b)}
  for i,(x,y)in enumerate(zip(a,b)):yield from diff(x,y,p+'/'+str(i))
 elif a!=b:yield{'pointer':p,'old':a,'c3':b}
def main():
 docs={};sources=[]
 for side,(label,metadata)in SIDES.items():
  root=R/'c3-formal-intake/observed'/label;req=load(root/'request.json');receipt=load(root/'receipt.json');assert sha((root/'request.json').read_bytes())==receipt['requestSha256']
  result=load(metadata/'results.json');selected=next(x for x in result['parts']if x['id']=='named-final-0000');pb=(metadata/selected['resultPath']).read_bytes();assert sha(pb)==selected['sha256'];part=json.loads(pb);inventory={x['path']:x for x in part['artifacts']};own={}
  for ref in req['files']:
   if ref['side']!=side or ref['part']!='named-final-0000'or'surface-check/surface-all-'not in ref['path']or not ref['path'].endswith('/scope.json'):continue
   b=(root/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];assert all(ref[k]==inventory[ref['path']][k]for k in('path','bytes','sha256'));scope=json.loads(b);key=c(scope['key']);assert key not in own
   bref=scope['batch'].get('report')if scope.get('batch')else None;target=None
   if bref:
    target=str(Path(ref['path']).parent.parent/bref['path']);assert inventory[target]==dict(bref,path=target)
   own[key]={'scope':scope,'ref':ref,'batch_full_path':target,'part_sha256':selected['sha256']}
  docs[side]=own;sources.append({'side':side,'collection':label,'request_sha256':receipt['requestSha256'],'receipt_sha256':sha((root/'receipt.json').read_bytes()),'scope_count':len(own),'named_part_sha256':selected['sha256']})
 assert len(docs['old'])==1832 and len(docs['c3'])==1951 and docs['old'].keys()<=docs['c3'].keys()
 diagnosed={c({'group':x['key']['group'],'input':x['key']['input']}):x for x in load(HERE/'diagnostic-source-readback.json')['rows']};rows=[];count=collections.Counter()
 for key,a in docs['old'].items():
  b=docs['c3'][key];all_diff=list(diff(a['scope'],b['scope']));meaning=[x for x in all_diff if not x['pointer'].startswith('/batch/report/')]
  if not meaning:reason='same_scope_fields_except_bound_batch_reference'
  else:
   assert {x['pointer']for x in meaning}=={'/rustDiagnostic/location/start','/rustDiagnostic/location/end'}and key in diagnosed
   d=diagnosed[key];assert a['scope']['rustDiagnostic']['location']==d['old_location']and b['scope']['rustDiagnostic']['location']==d['c3_location'];reason='same_source_lexeme_with_translated_heading_offset'
  count[reason]+=1;rows.append({'key':json.loads(key),'old':a,'c3':b,'all_differences':all_diff,'scope_difference_attributed':True,'cause':reason,'batch_payload_meaning_separate':True,'designer_acceptance':False})
 assert count==collections.Counter({'same_scope_fields_except_bound_batch_reference':1481,'same_source_lexeme_with_translated_heading_offset':351})
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','source_pins':sources,'old_scopes':1832,'c3_scopes':1951,'shared':1832,'new_scope_keys':[json.loads(k)for k in sorted(docs['c3'].keys()-docs['old'].keys())],'attribution_counts':dict(count),'all_common_scope_bodies_read':True,'all_batch_refs_match_exact_selected_part_inventory':True,'rows':rows,'all_raw_meaning_differences_attributed':False,'designer_acceptance':False};p=HERE/'nested-scope-readback.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(p.name,p.stat().st_size,sha(p.read_bytes()))
if __name__=='__main__':main()
