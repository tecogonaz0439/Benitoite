"""段15の控え・最終ソース・ログの保存値と相対リンクを照合する。"""
from pathlib import Path
import datetime,hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4];record=Path(__file__).resolve().parent;external=Path(sys.argv[1])
def sha(data):return hashlib.sha256(data).hexdigest()
manifest=json.loads((record/'s15-final-manifest.json').read_text())
for name,expected in manifest.items():
 p=repo/name
 assert {'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())}==expected,name
patch=subprocess.check_output(['git','diff','edda68cc5','--','formal'],cwd=repo)
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
for name in new:
 run=subprocess.run(['git','diff','--no-index','--','/dev/null',name],cwd=repo,capture_output=True)
 assert run.returncode in (0,1),name
 patch+=run.stdout
 assert all(line.rstrip()==line for line in (repo/name).read_text().splitlines()),name
cps=json.loads((record/'s15-checkpoints.json').read_text())
for cp in cps:
 data=(external/cp['name']).read_bytes()
 assert len(data)==cp['bytes'] and sha(data)==cp['sha256'],cp['name']
assert patch==(external/cps[-1]['name']).read_bytes(),'最後の控えと最終ソースの差'
print(f'形式化{len(manifest)}ファイル・全{len(cps)}控え・最後の控え{cps[-1]["name"]}と最終差分: 一致')
print(f'最終差分: {len(patch)} bytes、SHA-256 {sha(patch)}')
runs=[json.loads(x) for x in (record/'s15-runs.jsonl').read_text().splitlines()];logs={}
for run in runs:
 data=(external/(run['name']+'.log')).read_bytes()
 assert len(data)==run['bytes'] and sha(data)==run['sha256'],run['name']
 norm=data.decode(errors='replace').replace(str(repo),'<repo>').replace(str(Path.home()/'.elan'),'<elan>')
 if len(data)<=200000:
  p=record/(run['name']+'.log');assert p.read_text()==norm,run['name']
 else:
  p=record/(run['name']+'-summary.log')
  expected='\n'.join(line for line in norm.splitlines() if 'error:' in line or 'Build completed' in line or 'LMR_BUILD_MEASUREMENT' in line or 'sysctl' in line)+'\n'
  assert p.read_text()==expected,run['name']
  assert not (record/(run['name']+'.log')).exists(),run['name']
 logs[run['name']]={'raw_bytes':len(data),'raw_sha256':sha(data),'saved':p.name,'saved_bytes':p.stat().st_size,'saved_sha256':sha(p.read_bytes())}
(record/'s15-log-manifest.json').write_text(json.dumps(logs,ensure_ascii=False,indent=2)+'\n')
print(f'{len(runs)}実行ログ: 生値と保存値・正規化・200 KB上限を照合')
links=0
for p in list(record.glob('s15*'))+[record/'audit-s15-structure.py']:
 if not p.is_file():continue
 assert p.stat().st_size<=200000,p.name
 s=p.read_text();assert not re.search(r'/(?:Users|home)/[^/ \n]+/|/private/var/(?:folders)/',s),p.name
 if p.suffix=='.md':
  for ref in re.findall(r'\]\(([^)]+)\)',s):
   if ref.startswith(('https:','http:','#','<')):continue
   target=ref.split('#')[0]
   assert (p.parent/target).exists(),(p.name,ref)
   links+=1
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print(f'新規ソースと変更行の空白・記録の具体的な絶対パス不在・相対リンク{links}件: OK')
print('最終照合時刻:',datetime.datetime.now().astimezone().isoformat())
