#!/usr/bin/env python3
"""保存済みpilot原本の公開viewを新規出力へ作る。別機・製品は起動しない。"""
import argparse,gzip,hashlib,json,re,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
R=HERE.parent
C3='b34f502269fa717c98150c05cc792f2a10e42012'
TREE='498a7086df56c14e50801f92925781d4a398b79f'
D=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types')
PUBLIC=D/'v10/f-final/pilots-b34f50226'
HOSTS=['m1macmini','intelmacmini','mpgz690edgew']
def load(p):return json.loads(p.read_text())
def fp(b):return {'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
def enc(o):return (json.dumps(o,ensure_ascii=False,indent=2)+'\n').encode()
def write(p,b):
 p.parent.mkdir(parents=True,exist_ok=True)
 with p.open('xb') as f:f.write(b)
def redact(b):
 b=re.sub(rb'/(?:home|Users)/[^/\s"\x00]+/src/benitoite-m014/v10-c3-formal',b'<candidate-repo>',b)
 b=re.sub(rb'/(?:home|Users)/[^/\s"\x00]+',b'<home>',b)
 b=re.sub(rb'/user\.slice/[^"\s\x00]+',b'<scope>',b)
 b=re.sub(rb'/Volumes/[^"\s\x00]+',b'<local-volume>',b)
 b=re.sub(rb'/private/(?:tmp|var/folders)/[^"\s\x00]+',b'<temporary>',b)
 for old,new in [(b'bocaboca-m1mac.lan',b'm1macmini'),(b'bocaboca-m1mac',b'm1macmini'),(b'bocaboca-intelmacmini',b'intelmacmini'),(b'bocaboca-mpgz690edgew',b'mpgz690edgew')]:b=b.replace(old,new)
 b=re.sub(rb'bocaboca[-]+',b'',b)
 b=b.replace(b'<home>/src/Benitoite/work/m014/v10/release-codex/',b'<operator-evidence>/')
 b=b.replace(b'work/m014/v10/release-codex/',b'<operator-evidence>/')
 b=b.replace(b'c3-pilot-ops/observed/',b'<received-pilot>/').replace(b'c3-pilot-live/',b'<pilot-evidence>/')
 return b
def main():
 a=argparse.ArgumentParser(description=__doc__);a.add_argument('--output',type=Path,required=True);a.add_argument('--repo',type=Path,required=True);a.add_argument('--worker-decision',type=Path);a.add_argument('--worker-sha256');args=a.parse_args()
 assert not args.output.exists() and args.output.resolve().is_relative_to(R.resolve())
 primary=load(HERE/'received-primary.json');extra=load(HERE/'received-extra.json');estimate=load(HERE/'received-estimate.json');binding=load(HERE/'received-bindings.json');pin=load(HERE/'pre-receipt.json')
 assert primary['candidate']==extra['candidate']==estimate['candidate']==binding['candidate']==C3
 worker=None
 if args.worker_decision:
  assert args.worker_sha256 and fp(args.worker_decision.read_bytes())['sha256']==args.worker_sha256
  worker=load(args.worker_decision)
  assert worker['candidateCommit']==C3 and worker['candidateTree']==TREE
  assert worker['approvalStatus']=='approved' and worker['approvalAuthority']=='designer' and worker['retryPolicy']=='none'
  assert worker['planSha256']==pin['expected_plan_sha256'] and worker['partsSha256']==pin['expected_parts_sha256'] and worker['scriptSha256']==pin['expected_script_tree_sha256'] and worker['bodyLimitsSha256']==pin['expected_body_limits_sha256']
  assert worker['stage08ReceiptSha256']==pin['stage08_sha256'] and worker['pilotDecisionSha256']==pin['pilot_decision_sha256']
  for h in HOSTS:assert worker['pilotReceipts'][h]==fp((R/'c3-pilot-ops/observed'/h/'wrapper.json').read_bytes())['sha256']
 else:assert args.worker_sha256 is None
 dest=args.output/PUBLIC;dest.mkdir(parents=True)
 entries=[];unique={};originals=[]
 def add(source,path,role):
  assert path.is_file() and not path.is_symlink()
  raw=path.read_bytes();view=redact(raw);compressed=len(view)>128*1024 or source.startswith('generated/');stored=gzip.compress(view,mtime=0) if compressed else view
  key=fp(stored)['sha256']
  if key not in unique:
   target=Path('evidence')/source
   if compressed:target=target.with_name(target.name+'.gz')
   else:target=target.with_name(target.stem+'.redacted'+target.suffix)
   write(dest/target,stored);unique[key]=target.as_posix()
  item={'source':source,'role':role,'original':fp(raw),'public':{'path':unique[key],**fp(stored)},'changed':view!=raw,'identical_original_bytes':view==raw}
  if compressed:item.update(compression='gzip',uncompressed_public=fp(view))
  entries.append(item);originals.append((path,fp(raw)))
 for h in HOSTS:
  root=R/'c3-pilot-ops/observed'/h
  for f in sorted(root.iterdir()):
   if f.is_file():add('primary/'+h+'/'+f.name,f,'原8票および読戻し。源の観測と読取補足を区別')
  base=R/'c3-pilot-live'/h
  add('extra/'+h+'/extra-index.json',base/'extra-index.json','全副次原本の原索引')
  for row in load(base/'extra-index.json')['files']:add('extra/'+h+'/'+row['path'],base/'extra-raw'/row['path'],'原command/outcome/最終報告と固定生成物。原part索引へ照合済み')
  add('collector/'+h+'/supplement.json',base/'collector-read-supplement.json','miniの未観測scopeキーの読取補足。製品再実行ではない')
 for label,name in [('execution-plan.json','prep/execution-plan.json'),('body-limits.json','body-limits.json'),('scripts.tree.json','scripts.tree.json')]:add('generated/'+label,R/'c3-ops/prepare-original'/name,'C3の正式生成原本の圧縮view')
 for name in ['stage06','stage07','stage08','pilot']:add('authorization/'+name+'.json',R/'c3-pilot-ops/receipts'/(name+'.json'),'C3の原署名票。pilotはoperator、workerの設計者判断とは区別')
 add('common/pilot-estimate.json',R/'c3-pilot-live/pilot-estimate.json','正規estimate一回の原出力。判断票ではない')
 add('common/capacity-reference.json',R/'c3-pilot-ops/space-draft.json','pack前の容量草案。現在のC3実占有/容量承認として使わない')
 add('common/config.json',R/'c3-farm-live/config.json','C3実config')
 add('common/farm-kit-manifest.json',R/'c3-farm-live/kit/package-manifest.json','C3実farm kit manifest')
 add('collector/read-pilot-mini-compatible.py',R/'c3-pilot-live/read-pilot-mini-compatible.py','実際の読取補足コード')
 add('collector/exchange-formal-record.py',R/'c3-pilot-ops/exchange-formal-record.py','補足前の原回収器。原本は変更しない')
 if worker:
  add('authorization/worker-decision.json',args.worker_decision,'設計者の今回の実回答を親が署名した正式票。全件一回、異常停止、retry none')
  approval=R/'c3-full-ops/approval';chain=load(approval/'binding.json');assert fp((approval/'binding.json').read_bytes())['sha256']=='3210ea9c30f331dedcf55b0850d5c418a361bece1f24f29ab0f8f81f1c5d0638' and len(chain['receipts'])==18
  add('full-approval/binding.json',approval/'binding.json','18承認原票の固定結合')
  for role,ref in chain['receipts'].items():
   path=approval/ref['path'];assert fp(path.read_bytes())=={k:ref[k] for k in ['bytes','sha256']};add('full-approval/'+ref['path'],path,'18票の原バイト。今回の署名と三pilotの連結')
  transfer=R/'c3-pilot-live/full-receipt-transfer'
  for node in HOSTS:
   if (transfer/node).exists():
    for path in sorted((transfer/node).glob('*.json')):add('full-transfer/'+node+'/'+path.name,path,'承認票の配布/再読。worker本番起動ではない')
 # 公開する集計に作業用パスを出所として残さない。
 summary={'candidate':C3,'tree':TREE,'machines':primary['machines'],'C2_reference':load(R/'c2-pilot-public/overlay'/D/'v10/f-final/pilots-402196448/timing-analysis.json')['machines'], 'single_pilot_per_machine_not_benchmark':True,'C2_results_adopted_as_C3':False,'worker_decision_received':worker is not None,'reader_authorizes_worker':False,'full_worker_completed':False,'final_acceptance':False}
 write(dest/'timing-analysis.json',redact(enc(summary)))
 independent={'candidate':C3,'tree':TREE,'part_contracts_verified':True,'input_count':120,'row_count':298,'fixed_exception_rows':41,'all_241_OS_and_monitor_exit_zero':True,'outcomes':extra['outcomes'],'final_report_references':extra['proof_final_references'],'nodes':extra['nodes'],'proof_query_histories_and_certificates_revalidated':False,'packs':binding['packs'],'script_tree_entries':87,'allocation_rows':139,'estimate':estimate,'reader_authorizes_worker':False,'full_worker_completed':False,'final_acceptance':False}
 write(dest/'independent-reading.json',redact(enc(independent)))
 write(dest/'evidence-index.json',enc({'candidate':C3,'tree':TREE,'entries':entries,'original_paths_relative_to_received_groups':True,'original_and_public_fingerprints_distinguished':True}))
 origins=[]
 for path in [D/'v10/f-final'/n for n in ['README.md','launch.md','run.sh','retry.py','readback.py']]+[Path('scripts/check/formal_plan.py')]:
  data=subprocess.check_output(['git','--no-optional-locks','-C',str(args.repo),'show',C3+':'+str(path)]);origins.append({'commit':C3,'path':str(path),**fp(data)})
 write(dest/'source-origins.json',enc(origins))
 write(dest/'results.md',(HERE/'results.md').read_bytes())
 for name in ['prepare.py','verify.py']:write(dest/name,(HERE/name).read_bytes())
 for path,wanted in originals:assert fp(path.read_bytes())==wanted
 files=[{'path':str(p.relative_to(dest)),**fp(p.read_bytes())} for p in sorted(dest.rglob('*')) if p.is_file()]
 write(dest/'manifest.json',enc({'candidate':C3,'tree':TREE,'files':files,'source_entries':len(entries),'worker_decision_received':worker is not None,'production_results_claimed':False,'final_acceptance':False,'product_executions':0}))
 print(json.dumps({'output':str(args.output),'files':len(files),'source_entries':len(entries),'unique_views':len(unique),'worker_decision_received':worker is not None}))
if __name__=='__main__':main()
