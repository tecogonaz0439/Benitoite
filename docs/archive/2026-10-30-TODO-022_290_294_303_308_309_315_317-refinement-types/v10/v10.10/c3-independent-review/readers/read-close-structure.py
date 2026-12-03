#!/usr/bin/env python3
"""close原本の計画/全四欄/初回採用/先行2部分の結合と、位置差351の固定期待を読む。"""
import collections,hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
ROOT=R/'c3-formal-intake/observed/close-01/received/files/run';MERGED=ROOT/'merged'
def read(p):return json.loads(p.read_bytes())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 result=read(MERGED/'results.json');plan=read(ROOT/'prep/execution-plan.json');unit={x['id']:x for x in plan['units']};assert len(unit)==len(plan['units'])==149
 assert result['failed']==result['notReached']==result['attemptP1Violations']==[]and result['judgment']['reused']==[]
 assert sha(MERGED/'results.json')=='5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099'
 assert sha(MERGED/'execution-plan.json')==sha(ROOT/'prep/execution-plan.json')=='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
 parts={};stages=collections.Counter();machines=collections.Counter();surface_expected={};count=0
 for s in result['parts']:
  p=read(MERGED/s['resultPath']);assert sha(MERGED/s['resultPath'])==s['sha256'];assert p['keys']==unit[p['id']]['keys']and p['rowKeys']==unit[p['id']]['rowKeys']and p['expected']==unit[p['id']]['expected'];parts[p['id']]=p;stages[p['stage']]+=1;machines[s['machine']]+=1
  assert p['exit']=={'code':0,'signal':None,'timedOut':False}
  assert len(s['attempts'])==1;s0=s['attempts'][0];assert s0['path']==s['resultPath']and s0['sha256']==s['sha256']and s0['outcome']=='passed'and s0['cause']is None and s0['fix']is None and s0['rerunOf']is None
  if p['stage']!='surface-all':continue
  assert {c(x['key'])for x in p['rows']}=={c(x)for x in unit[p['id']]['rowKeys']}and len(p['rows'])==len(unit[p['id']]['rowKeys'])
  expected={c(x['key']):x for x in p['expected']};assert len(expected)==len(p['expected'])
  for row in p['rows']:
   e=expected.get(c(row['key']))
   if row['comparison']!='matched':
    assert e is not None and row['comparison']==e['comparison']and row['reason']==e['reason']and row['batch']==e['batch']
    for side in('rust','lean'):
     for k,v in e[side].items():assert row[side][k]==v
   else:
    assert e is None and row['reason']is None and row['rust']['status']==row['lean']['status']and row['rust']['status']in('accepted','rejected')
    assert all(row['rust'][f]==row['lean'][f]for f in('code','location'))
   if row['comparison']=='matched':
    proof=row['proof'];assert proof['status']=='complete'and proof['reason']is None and not proof['p1Candidate']and proof['undetermined']==proof['unresolved']==proof['rejectedCertificates']==0
   if e is not None:surface_expected[c(row['key'])]=e
   count+=1
 assert set(parts)==set(unit)and count==53922
 index=read(HERE/'actual-c3-index/actual-key-correspondence.json');locations=[]
 oldroot=R/'c2-formal-reading/old-source-metadata';oldresult=read(oldroot/'results.json');oldparts={}
 for x in index['rows']['changed_judgment_fields']:
  if x['different_fields']!=['rust']:continue
  o,n=x['old'],x['c3'];oldpart=oldparts.setdefault(o['metadata'],read(oldroot/o['metadata']));oe=next(z for z in oldpart['expected']if z['key']==x['key']);ne=surface_expected[c(x['key'])]
  assert oe['rust']['location']==o['rust']['location']and ne['rust']['location']==n['rust']['location']
  assert {k:v for k,v in oe['rust']['location'].items()if k not in('start','end')}=={k:v for k,v in ne['rust']['location'].items()if k not in('start','end')}
  assert oe['comparison']==ne['comparison']=='excluded'and oe['reason']==ne['reason']=='rustDiagnostic'
  assert {k:v for k,v in oe['rust'].items()if k!='location'}=={k:v for k,v in ne['rust'].items()if k!='location'}
  locations.append({'key':x['key'],'old_expected_rust':oe['rust'],'c3_expected_rust':ne['rust'],'old_approval':oe['approval'],'c3_approval':ne['approval'],'old_evidence':oe['evidence'],'c3_evidence':ne['evidence'],'old_part_sha256':o['part_sha256'],'c3_part_sha256':n['part_sha256'],'actual_matches_each_side_fixed_expected':True,'source_lexeme_reading':'pending Git-source request','meaning_attribution_complete':False,'accepted':False})
 assert len(locations)==351
 prior=read(R/'c3-formal-intake/observed/merge-implementation-01/receipt.json');rebound=[]
 for name,pin in prior['parts'].items():
  ss=next(x for x in result['parts']if x['id']==name and x['machine']==pin['machine']);assert ss['sha256']==pin['sha256']and(MERGED/ss['resultPath']).stat().st_size==pin['bytes']
  rebound.append({'id':name,'selection':ss,'original':pin,'raw_sha256':sha(MERGED/ss['resultPath'])})
 out={'candidate':result['head'],'result_sha256':sha(MERGED/'results.json'),'plan_sha256':sha(MERGED/'execution-plan.json'),'selected_parts':len(result['parts']),'unique_planned_units':len(unit),'stages':dict(stages),'machines':dict(machines),'all_part_keys_rowKeys_expected_match_actual_plan':True,'all_actual_surface_rows_match_each_fixed_expected':count,'all_selected_parts_first_attempt_only':True,'failed':result['failed'],'notReached':result['notReached'],'attemptP1Violations':result['attemptP1Violations'],'reused':result['judgment']['reused'],'implementation_rebound':rebound,'diagnostic_location_changes':locations,'source_lexeme_reading_complete':False,'proof_context_comparison_complete':False,'all_differences_attributed':False,'designer_acceptance':False}
 p=HERE/'close-structure-readback.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({'output':p.name,'bytes':p.stat().st_size,'sha256':sha(p),'parts':len(result['parts']),'surface_rows':count,'fixed_location_changes':len(locations)},ensure_ascii=False))
if __name__=='__main__':main()
