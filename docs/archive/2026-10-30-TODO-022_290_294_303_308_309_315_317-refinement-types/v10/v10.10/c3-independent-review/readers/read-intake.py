#!/usr/bin/env python3
"""親が受領済みと通知したC3原束の全ファイルを再読する。採否は判定しない。"""
import argparse,hashlib,json
from pathlib import Path
C3='b34f502269fa717c98150c05cc792f2a10e42012'
TREE='498a7086df56c14e50801f92925781d4a398b79f'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
WORKER='e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676'
RUN='f-final-c3-20261202'
CONFIG='a0c47687760c11f798e066a7575461d413283c3049edb2440190cc8141a8eb24'
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def load(p):return json.loads(p.read_bytes())
def audit(root):
 root=root.resolve();m=load(root/'manifest.json');ticket=load(root/'intake.json');files=root/'files'
 assert (m['candidate'],m['candidate_tree'],m['plan_sha256'],m['worker_decision_sha256'])==(C3,TREE,PLAN,WORKER)
 assert m['run']==RUN
 assert m['fixture_mode'] is False and ticket['fixture_mode'] is False
 assert ticket['transport_validated'] is True and ticket['raw_bytes_unchanged'] is True and ticket['formal_acceptance'] is False
 assert ticket['phase']==m['phase'] and ticket['label']==m['label'] and ticket['node']==m['node']
 for ref in m['files']:
  name=Path(ref['path']);assert not name.is_absolute() and '..'not in name.parts and '\x00'not in ref['path']
 entries={x['path']:x for x in m['files']};assert len(entries)==len(m['files'])==m['file_count']
 actual={str(p.relative_to(files)) for p in files.rglob('*') if p.is_file()};assert actual==set(entries)
 for name,ref in entries.items():
  path=files/name;assert not path.is_symlink() and path.resolve()==path
  assert path.stat().st_size==ref['bytes'] and sha(path)==ref['sha256'],name
 assert sum(x['bytes'] for x in entries.values())==m['file_bytes']==ticket['file_bytes']
 run=files/'run';worker=load(run/'worker-decision.json');assert sha(run/'worker-decision.json')==WORKER and worker['retryPolicy']=='none'
 assert worker['candidateCommit']==C3 and worker['candidateTree']==TREE and worker['planSha256']==PLAN and worker['run']==RUN
 plan_name='pack-'+m['node']+'/execution-plan.json' if m['phase']=='node-logs' else 'prep/execution-plan.json'
 assert sha(run/plan_name)==PLAN and load(run/plan_name)['head']==C3
 for field,name in [('bodyLimitsSha256','body-limits.json'),('partsSha256','parts.tsv'),('scriptSha256','scripts.tree.json'),('stage08ReceiptSha256','stage08-receipt.json')]:assert sha(run/name)==worker[field]
 phase_name=Path(m['phase_receipt']).name;suffix='--'+m['label'] if m['label'] else ''
 allowed=[m['node']+'-'+m['phase']+suffix+'.json'] if m['phase']!='node-logs' else [m['node']+'-seal-results.json',m['node']+'-worker.json']
 assert m['phase_receipt']=='farm/'+phase_name and phase_name in allowed
 stamp=load(run/m['phase_receipt']);assert stamp['candidate_commit']==C3 and stamp['candidate_tree']==TREE and stamp['state']=='finished' and type(stamp['exit'])is int and stamp['exit']==m['phase_exit']
 assert stamp['node']==m['node'] and stamp['run']==RUN and stamp['config_sha256']==CONFIG
 assert type(m['phase_success'])is bool and m['phase_success']==(stamp['exit']==0)
 assert type(m['metadata_complete_for_requested_phase'])is bool and (not m['metadata_complete_for_requested_phase']or(stamp['exit']==0 and not m['missing']))
 result={'candidate':C3,'candidate_tree':TREE,'phase':m['phase'],'label':m['label'],'node':m['node'],'manifest_sha256':sha(root/'manifest.json'),'intake_sha256':sha(root/'intake.json'),'files_rehashed':len(entries),'bytes_rehashed':m['file_bytes'],'phase_exit':m['phase_exit'],'phase_success_reported':m['phase_success'],'metadata_complete_reported':m['metadata_complete_for_requested_phase'],'missing_reported':m['missing'],'all_raw_bytes_match':True,'semantic_reading_complete':False,'attribution_complete':False,'accepted':False,'product_or_remote_execution':False}
 return result
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('received',type=Path);p.add_argument('--output',type=Path,required=True);a=p.parse_args();assert not a.output.exists();r=audit(a.received)
 with a.output.open('x') as out:json.dump(r,out,ensure_ascii=False,indent=2);out.write('\n')
 print(json.dumps(r,ensure_ascii=False))
