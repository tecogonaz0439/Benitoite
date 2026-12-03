#!/usr/bin/env python3
"""公開viewの全指紋・三部分・OS副記録・見積り・判断の連鎖を読む。製品起動なし。"""
import argparse,csv,gzip,hashlib,json,re
from pathlib import Path
C3='b34f502269fa717c98150c05cc792f2a10e42012'
TREE='498a7086df56c14e50801f92925781d4a398b79f'
HOSTS=['m1macmini','intelmacmini','mpgz690edgew']
PARTS={'m1macmini':'91074e7f059923cd8c6383b80eb7fef08d889684c56dbbf4503f847486ec3aeb','intelmacmini':'2a7f47464d6c2b7efb065419ea2e726a0bc31f0fcf363084c25e925a2d2c457a','mpgz690edgew':'42db0d6106c023b2332f32137a92aaa8bfdf6d8d5090df9cc765418ee61a9e16'}
fp=lambda b:{'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
load=lambda p:json.loads(p.read_bytes())
canon=lambda x:json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def verify(root):
 root=Path(root);m=load(root/'manifest.json');assert m['candidate']==C3 and m['tree']==TREE and m['production_results_claimed'] is False and m['final_acceptance'] is False
 assert {x['path'] for x in m['files']}=={str(p.relative_to(root)) for p in root.rglob('*') if p.is_file() and p!=root/'manifest.json'}
 for row in m['files']:
  p=root/row['path'];assert not p.is_symlink() and fp(p.read_bytes())=={k:row[k] for k in ['bytes','sha256']}
  data=p.read_bytes();data=gzip.decompress(data) if p.suffix=='.gz' else data
  if p.suffix!='.py':assert not any(x in data for x in [b'/Users/',b'/home/',b'/Volumes/',b'bocaboca',b'/user.slice/',b'work/'+b'm014/'])
 entries=load(root/'evidence-index.json')['entries'];by={x['source']:x for x in entries};assert len(by)==len(entries)==m['source_entries']
 def data(source):
  row=by[source];raw=(root/row['public']['path']).read_bytes();assert fp(raw)=={k:row['public'][k] for k in ['bytes','sha256']}
  if row.get('compression')=='gzip':raw=gzip.decompress(raw);assert fp(raw)==row['uncompressed_public']
  if row['identical_original_bytes']:assert row['original']==fp(raw)
  return raw
 def get(source):return json.loads(data(source))
 for name in by:data(name)
 plan=get('generated/execution-plan.json');units={x['id']:x for x in plan['units']};assert len(units)==149 and plan['head']==C3
 assert by['generated/execution-plan.json']['original']['sha256']=='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
 assert len(get('generated/scripts.tree.json'))==87
 pilot=get('authorization/pilot.json');stage08=get('authorization/stage08.json');assert pilot['approvalAuthority']=='operator' and pilot['approvalStatus']=='approved' and pilot['retryPolicy']=='none'
 assert stage08['complete'] is True and stage08['globalV10AcceptanceEvaluated'] is False
 counts={};sidecount=0;proofrefs=0;finals=set()
 for h in HOSTS:
  prefix='primary/'+h+'/';part=get(prefix+'part.json');status=get(prefix+'status.json');wrapper=get(prefix+'wrapper.json');memory=get(prefix+'memory.json');readback=get(prefix+'readback.json')
  assert by[prefix+'part.json']['original']['sha256']==PARTS[h]
  assert wrapper['candidate_commit']==part['environment']['head']==C3 and wrapper['candidate_tree']==TREE
  assert wrapper['exit']==status['exit']==part['exit']['code']==0 and wrapper['pilot_status']==status
  assert wrapper['pilot_part']['sha256']==PARTS[h] and wrapper['pilot_status_sha256']==by[prefix+'status.json']['original']['sha256']
  for name,ref in readback['files'].items():assert by[prefix+name]['original']=={k:ref[k] for k in ['bytes','sha256']}
  u=units[part['id']]
  for k in ['keys','rowKeys','expected','stage']:assert part[k]==u[k]
  assert len(part['keys'])==40 and len(part['rows'])==len(part['rowKeys'])
  rk=lambda k:tuple(k[x] for x in ['group','input','kind','name'])
  rows={rk(x['key']):x for x in part['rows']};expected={rk(x['key']):x for x in part['expected']};assert set(rows)=={rk(x) for x in u['rowKeys']}
  diff=set();inv={x['path']:x for x in part['artifacts']}
  for k,x in rows.items():
   assert x['witnesses'] and set(x['witnesses'])<=set(inv)
   if x['proof'] is not None:assert x['proof']['status']=='complete' and x['proof']['reason'] is None and x['proof']['p1Candidate'] is False
   if x['comparison']=='matched':assert x['rust']['status']==x['lean']['status'] and x['rust']['code']==x['lean']['code'] and x['rust']['location']==x['lean']['location'] and x['reason'] is None
   else:
    diff.add(k);f=expected[k]
    for field in ['comparison','batch','reason']:assert x[field]==f[field]
    for side in ['rust','lean']:assert {field:x[side][field] for field in f[side]}==f[side]
  assert diff==set(expected)
  if h!='mpgz690edgew':assert all(k not in memory and status[k] is None for k in ['cgroup','scopePeakBytes','scopeMemoryMaxBytes','scopeSwapMaxBytes'])
  else:assert status['scopeMemoryMaxBytes']==64*2**30 and status['scopeSwapMaxBytes']==0
  assert memory['peakRssBytes']==status['peakRssBytes']
  for child in part['commandExits']:
   ref=child['artifact'];out=Path(ref['path']).with_suffix('.outcome.log').as_posix();source='extra/'+h+'/part/'+out
   assert by[source]['original']=={k:inv[out][k] for k in ['bytes','sha256']}
   raw=get(source);assert canon(raw)==canon({'version':1,'osExit':{'code':0,'signal':None},'monitorExit':{'code':0,'signal':None,'timedOut':False},'reason':None})
   assert raw['monitorExit']==child['exit'];sidecount+=1
  for run in part['proofRuns']:
   source='extra/'+h+'/part/'+run['final']['path'];assert by[source]['original']=={k:run['final'][k] for k in ['bytes','sha256']};get(source);proofrefs+=1;finals.add(source)
  counts[h]={'inputs':40,'rows':len(rows),'counts':part['counts'],'commands':len(part['commandExits']),'stage_seconds':status['wallSeconds'],'part_seconds':part['wallNanos']/1e9}
 assert sidecount==241 and proofrefs==257 and len(finals)==158
 estimate=get('common/pilot-estimate.json');assert estimate['approvalStatus']=='not-a-decision'
 table=list(csv.DictReader(data('primary/m1macmini/parts.tsv').decode().splitlines(),delimiter='\t'));assert len(table)==len({x['id'] for x in table})==139
 for h in HOSTS:
  x=estimate['nodes'][h];selected=[units[row['id']] for row in table if row['machine']==h and row['wave']==('parallel' if h=='mpgz690edgew' else 'main') and units[row['id']]['stage']=='surface-all'];weight=sum(3 if k['group']=='random' else 1 for u in selected for k in u['keys']);rate=counts[h]['part_seconds']/40
  assert x['remaining_ordinary_surface_parts']==len(selected) and x['remaining_weight']==weight and abs(x['seconds_per_weight']-rate)<1e-12
  assert abs(x['sequential_work_seconds']-weight*rate)<1e-8 and abs(x['ideal_parallel_floor_seconds']-weight*rate/(5 if h=='mpgz690edgew' else 1))<1e-8
 excluded={r['id']:{'machine':r['machine'],'wave':r['wave'],'stage':units[r['id']]['stage']} for r in table if r['wave']!='pilot' and (r['wave'] in ['serial','final'] or units[r['id']]['stage']!='surface-all')};assert len(excluded)==75 and estimate['excluded']==excluded
 if m['worker_decision_received']:
  worker=get('authorization/worker-decision.json');assert by['authorization/worker-decision.json']['original']['sha256']=='e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676'
  assert worker['approvalAuthority']=='designer' and worker['approvalStatus']=='approved' and worker['retryPolicy']=='none' and worker['candidateCommit']==C3 and worker['candidateTree']==TREE
  chain=get('full-approval/binding.json');assert len(chain['receipts'])==18 and by['full-approval/binding.json']['original']['sha256']=='3210ea9c30f331dedcf55b0850d5c418a361bece1f24f29ab0f8f81f1c5d0638'
  for role,ref in chain['receipts'].items():assert by['full-approval/'+ref['path']]['original']=={k:ref[k] for k in ['bytes','sha256']}
 links=[];external=[]
 for target in re.findall(r'\]\(([^)]+)\)',(root/'results.md').read_text()):
  assert not target.startswith(('/', 'http:', 'https:'));p=(root/target.split('#')[0]).resolve()
  if p.is_relative_to(root.resolve()):assert p.is_file(),target;links.append(target)
  else:external.append(target)
 return {'candidate':C3,'files_rehashed':len(m['files']),'source_entries':len(entries),'unique_evidence_views':len({x['public']['path'] for x in entries}),'pilot_parts':3,'inputs':120,'row_keys':298,'fixed_exception_rows':41,'OS_outcomes':sidecount,'proof_references':proofrefs,'unique_final_reports':158,'script_tree_entries':87,'estimate_excluded_parts':75,'worker_decision_received':m['worker_decision_received'],'retry_policy':'none','internal_links':len(links),'external_links':external,'production_results_claimed':False,'final_acceptance':False,'product_executions':0}
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('directory',type=Path);a=p.parse_args();print(json.dumps(verify(a.directory),ensure_ascii=False,indent=2))
