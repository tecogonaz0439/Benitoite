"""段13の最終候補と控え・ログ・読者の証拠を照合する。引数は外部控えの場所。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4];record=Path(__file__).resolve().parent;external=Path(sys.argv[1])
def sha(data):return hashlib.sha256(data).hexdigest()
manifest=json.loads((record/'s13-final-manifest.json').read_text())
for path,h in manifest.items():
 data=(repo/path).read_bytes();assert len(data)==h['bytes'] and sha(data)==h['sha256'],path
patch=subprocess.check_output(['git','diff','db211208c','--','formal'],cwd=repo)
for path in subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines():
 result=subprocess.run(['git','diff','--no-index','--','/dev/null',path],cwd=repo,capture_output=True)
 assert result.returncode in [0,1]
 patch+=result.stdout
assert patch==(external/'s13-005.patch').read_bytes()
assert patch==(record/'s13-definitions.patch').read_bytes()
cps=json.loads((record/'s13-checkpoints.json').read_text())
for h in cps:
 data=(external/h['name']).read_bytes();assert len(data)==h['bytes'] and sha(data)==h['sha256'],h['name']
rows=[json.loads(l) for l in (record/'s13-runs.jsonl').read_text().splitlines()]
for h in rows:
 data=(external/(h['name']+'.log')).read_bytes();assert len(data)==h['bytes'] and sha(data)==h['sha256'],h['name']
 saved=record/(h['name']+'.log' if h['bytes']<=200000 else h['name']+'-summary.log')
 assert saved.exists(),h['name']
 if 'saved_sha256' in h:
  assert saved.stat().st_size==h['saved_bytes'] and sha(saved.read_bytes())==h['saved_sha256']
for p in record.glob('s13-*'):
 if not p.is_file():continue
 assert p.stat().st_size<=200000,p.name
 assert not re.search(r'/(?:Users|private/tmp)/',p.read_text()),p.name
for path in subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines():
 assert not any(l.rstrip()!=l for l in (repo/path).read_text().splitlines()),path
part=(record/'results.md').read_text().split('## 段13:')[1]
assert not re.search(r'/(?:Users|private/tmp)/',part)
assert '607・結果607' in part and 'lake自体の終了0' in part
for path in ['s13-statements.md','s13-definitions.md','s13-readers.md','s13-structure-final.log',
 's13-axioms-final.log','s13-axioms-audit.log','s13-signatures.log','s13-default-build-final-summary.log','s13-work.log']:
 assert (record/path).exists(),path
for path in ['s13-structure-final.log','s13-axioms-audit.log','s13-signatures.log']:
 assert '判定: OK' in (record/path).read_text(),path
assert 'Build completed successfully (2465 jobs).' in (record/'s13-default-build-final-summary.log').read_text()
assert '"lake_exit": 0' in (record/'s13-default-build-final-summary.log').read_text()
assert 'selected checks passed' in (record/'s13-work.log').read_text()
assert (record/'s13-holes-final.log').stat().st_size==0
assert (record/'s13-axiom-declarations-final.log').stat().st_size==0
assert subprocess.run(['git','diff','--check'],cwd=repo,capture_output=True).returncode==0
print(f'形式化{len(manifest)}ファイルの最終ハッシュ、控え{len(cps)}件と完全差分、{len(rows)}実行ログの大きさとSHA-256: OK')
print('全既定8入口・work・607件の公理監査・主な言明・段固有の構造監査の証拠: OK')
print('200KB上限・具体的な絶対パスの不在・新規ファイルを含む行末・git diff --check: OK')
print('判定: OK')
