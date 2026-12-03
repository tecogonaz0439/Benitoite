"""段14の控え、ソース、ログ、記録の保存値を最終候補へ照合する。"""
from pathlib import Path
import datetime,hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
external=Path(sys.argv[1])
def sha(data):return hashlib.sha256(data).hexdigest()
manifest=json.loads((record/'s14-final-manifest.json').read_text())
for name,expected in manifest.items():
 p=repo/name
 if expected.get('deleted'):assert not p.exists(),name
 else:assert {'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())}==expected,name
patch=subprocess.check_output(['git','diff','02aab22dc','--','formal'],cwd=repo)
for name in subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines():
 p=subprocess.run(['git','diff','--no-index','--','/dev/null',name],cwd=repo,capture_output=True)
 assert p.returncode in (0,1),name
 patch+=p.stdout
cps=json.loads((record/'s14-checkpoints.json').read_text())
for cp in cps:
 data=(external/cp['name']).read_bytes()
 assert len(data)==cp['bytes'] and sha(data)==cp['sha256'],cp['name']
assert patch==(external/cps[-1]['name']).read_bytes(),'最後の控えと最終ソースの差'
print(f'形式化{len(manifest)}ファイル、全{len(cps)}控え、最後の控え{cps[-1]["name"]}と最終差分: 一致')
print(f'最終差分: {len(patch)} bytes、SHA-256 {sha(patch)}')
runs=[json.loads(x) for x in (record/'s14-runs.jsonl').read_text().splitlines()]
logs={}
for run in runs:
 data=(external/(run['name']+'.log')).read_bytes()
 assert len(data)==run['bytes'] and sha(data)==run['sha256'],run['name']
 norm=data.decode(errors='replace').replace(str(repo),'<repo>').replace(str(Path.home()/'.elan'),'<elan>')
 if len(data)<=200000:
  p=record/(run['name']+'.log')
  assert p.read_text()==norm,run['name']
 else:
  p=record/(run['name']+'-summary.log')
  expected='\n'.join(line for line in norm.splitlines() if 'error:' in line or 'Build completed' in line or 'LMR_BUILD_MEASUREMENT' in line or 'sysctl' in line)+'\n'
  assert p.read_text()==expected,run['name']
  assert not (record/(run['name']+'.log')).exists(),run['name']
 logs[run['name']]={'raw_bytes':len(data),'raw_sha256':sha(data),'saved':p.name,'saved_bytes':p.stat().st_size,'saved_sha256':sha(p.read_bytes())}
(record/'s14-log-manifest.json').write_text(json.dumps(logs,ensure_ascii=False,indent=2)+'\n')
print(f'{len(runs)}実行ログ: 生値と保存値の大きさ・SHA-256・正規化・200 KB上限を照合')
for p in list(record.glob('s14*'))+[record/'audit-s14-structure.py']:
 if p.is_dir():continue
 assert p.stat().st_size<=200000,p.name
 assert not re.search(r'/(?:Users|home)/[^/ \n]+/|/private/var/(?:folders)/',p.read_text()),p.name
for p in (repo/'formal').rglob('*.lean'):
 if '.lake' in p.parts:continue
 if p.name=='CheckNoRangeClauses.lean':
  previous=subprocess.check_output(['git','show','02aab22dc:formal/Benitoite/Release/Refinement/Surface/Check.lean'],cwd=repo,text=True)
  expected=previous.replace('checkClausesAt','checkClausesAt_no_ranges').replace('e@(.opName _ _ [])','e@(.opName _ _ _)').replace('e@(.opDicts _ _ ds names ps [])','e@(.opDicts _ _ ds names ps _)')
  assert p.read_text()==expected,'移動元の空白も含むソースの照合'
  continue
 # 既存の末尾空白は直さず、新規のソースの全行だけを点検する。
 if str(p.relative_to(repo)) in manifest and subprocess.run(['git','cat-file','-e','02aab22dc:'+str(p.relative_to(repo))],cwd=repo,capture_output=True).returncode:
  assert all(line.rstrip()==line for line in p.read_text().splitlines()),str(p.relative_to(repo))
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print('新規ソースの空白・移動元の既存空白の保持・変更行の空白・記録の具体的な絶対パス不在: OK')
print('最終照合時刻:',datetime.datetime.now().astimezone().isoformat())
