# coding: utf-8
"""段12aの最終ソース・実行ログ・控え・記録を照合する。"""
from pathlib import Path
import hashlib,json,subprocess
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
external=repo.parent/'Benitoite/work/m014/lmr/codex-checkpoints'
manifest=json.loads((record/'s12a-final-manifest.json').read_text())
for path,entry in manifest.items():
 raw=(repo/path).read_bytes()
 assert len(raw)==entry['bytes'] and hashlib.sha256(raw).hexdigest()==entry['sha256'],path
patch=subprocess.check_output(['git','diff','1c3bb83a0','--','formal'],cwd=repo)
newfiles=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
for path in newfiles:
 out=subprocess.run(['git','diff','--no-index','--','/dev/null',path],cwd=repo,stdout=subprocess.PIPE)
 assert out.returncode in (0,1)
 patch+=out.stdout
assert patch==(external/'s12a-306.patch').read_bytes()
assert patch==(record/'s12a-definitions.patch').read_bytes()
rows=[json.loads(line) for line in (record/'s12a-all-runs.jsonl').read_text().splitlines()]
for entry in rows:
 raw=(external/(entry['name']+'.log')).read_bytes()
 assert len(raw)==entry['bytes'] and hashlib.sha256(raw).hexdigest()==entry['sha256'],entry['name']
 if len(raw)<=200000:
  saved=(record/(entry['name']+'.log')).read_bytes()
  assert len(saved)==entry['normalized_bytes'] and hashlib.sha256(saved).hexdigest()==entry['normalized_sha256']
checkpoints=json.loads((record/'s12a-checkpoints.json').read_text())
for entry in checkpoints:
 raw=(external/entry['name']).read_bytes()
 assert len(raw)==entry['bytes'] and hashlib.sha256(raw).hexdigest()==entry['sha256']
for p in record.glob('s12a*'):
 assert p.stat().st_size<=200000,p.name
 assert ('/'+'Users/') not in p.read_text(),p.name
 if p.suffix in ('.md','.py'):
  assert all(line.rstrip()==line for line in p.read_text().splitlines()),p.name
for path in newfiles:
 assert all(line.rstrip()==line for line in (repo/path).read_text().splitlines()),path
section=(record/'results.md').read_text().split('## 段12a:')[1]
assert ('/'+'Users/') not in section
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print(f'形式化{len(manifest)}ファイル・最終控え306・完全差分が一致')
print(f'全{len(rows)}実行ログ・{len(checkpoints)}控えの大きさとSHA-256が一致')
print('記録の200 KB上限・絶対パス不在・ソースと文書の空白: OK')
print('判定: OK')
