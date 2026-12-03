# coding: utf-8
"""段12bの最終ソース・控え・実行記録・保存上限を照合する。"""
from pathlib import Path
import hashlib,json,re,subprocess
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
external=repo.parent/'Benitoite'/'work'/'m014'/'lmr'/'codex-checkpoints'
rows=[json.loads(s) for s in (record/'s12b-runs.jsonl').read_text().splitlines()]
for row in rows:
 raw=(external/(row['name']+'.log')).read_bytes()
 assert len(raw)==row['bytes'] and hashlib.sha256(raw).hexdigest()==row['sha256'],row['name']
 normalized=raw.replace(str(repo).encode(),b'<repo>').replace(str(Path.home()/'.elan').encode(),b'<elan>').replace(b'/private/tmp/',b'<tmp>/')
 row['command']=[s.replace('/private/tmp/','<tmp>/') for s in row['command']]
 row['normalized_bytes']=len(normalized);row['normalized_sha256']=hashlib.sha256(normalized).hexdigest()
 row['lean_diagnostics']=len(re.findall(rb'^(?:error: .*\.lean:|.*\.lean:\d+:\d+: error)',raw,re.M))
 if len(raw)<=200000:(record/(row['name']+'.log')).write_bytes(normalized)
 else:assert not (record/(row['name']+'.log')).exists(),row['name']
(record/'s12b-runs.jsonl').write_text(''.join(json.dumps(row,ensure_ascii=False)+'\n' for row in rows))
manifest=json.loads((record/'s12b-final-manifest.json').read_text())
for name,meta in manifest.items():
 data=(repo/name).read_bytes()
 assert len(data)==meta['bytes'] and hashlib.sha256(data).hexdigest()==meta['sha256'],name
patch=subprocess.check_output(['git','diff','1b2fd636c','--','formal'],cwd=repo)
for name in subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines():
 p=subprocess.run(['git','diff','--no-index','--','/dev/null',name],cwd=repo,stdout=subprocess.PIPE)
 assert p.returncode in (0,1);patch+=p.stdout
checkpoints=[r for r in rows if 'checkpoint' in r]
assert checkpoints
last=checkpoints[-1]
assert patch==(external/last['checkpoint']).read_bytes(),last['checkpoint']
metadata=[]
for row in checkpoints:
 data=(external/row['checkpoint']).read_bytes()
 metadata.append({'checkpoint':row['checkpoint'],'command':row['command'],'finished':row['finished'],
   'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()})
(record/'s12b-checkpoints.json').write_text(json.dumps(metadata,ensure_ascii=False,indent=2)+'\n')
for p in record.glob('s12b-*'):
 if p.suffix not in ('.md','.lean','.json','.jsonl','.tsv','.log'):continue
 data=p.read_bytes()
 assert b'/Users/' not in data and b'/private/tmp/' not in data,p.name
 if p.suffix=='.log':assert len(data)<=200000,p.name
 for n,line in enumerate(data.splitlines(),1):assert line==line.rstrip(),(p.name,n)
for name in manifest:
 previous=subprocess.run(['git','show','1b2fd636c:'+name],cwd=repo,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
 oldlines=set(previous.stdout.splitlines()) if previous.returncode==0 else set()
 for n,line in enumerate((repo/name).read_bytes().splitlines(),1):
  assert line==line.rstrip() or line in oldlines,(name,n)
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print(f'最終formal {len(manifest)}ファイル、{len(rows)}実行のログ、{len(checkpoints)}控えを照合')
print(f'最終差分 {len(patch)} bytes SHA-256 {hashlib.sha256(patch).hexdigest()}、{last["checkpoint"]}と一致')
print('200 KB上限、手元の絶対パス不在、新規ソースと記録の行末空白: OK')
