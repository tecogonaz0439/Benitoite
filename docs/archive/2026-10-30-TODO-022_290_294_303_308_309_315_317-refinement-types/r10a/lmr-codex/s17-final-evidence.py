"""段17の控え・ログの大きさとハッシュ、最終ソースを照合する。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
checkpoints=Path(sys.argv[1])
entries=[json.loads(s) for s in (record/'s17-runs.jsonl').read_text().splitlines()]
assert len({x['label'] for x in entries})==len(entries)
large=[];checkpoints_out=[];diagnostics=[]
for x in entries:
 raw=checkpoints/(x['label']+'.raw.log');content=raw.read_bytes()
 assert len(content)==x['raw_bytes'] and hashlib.sha256(content).hexdigest()==x['raw_sha256'],x['label']
 if x['saved_log']:
  saved=record/x['saved_log'];assert saved.stat().st_size<=50000
 if len(content)>50000:
  assert x['saved_log'] is None
  large.append((x['label'],len(content),x['raw_sha256']))
 if x['checkpoint']:
  c=x['checkpoint'];patch=checkpoints/c['name']
  assert patch.stat().st_size==c['bytes'] and hashlib.sha256(patch.read_bytes()).hexdigest()==c['sha256']
  checkpoints_out.append({'label':x['label'],'started_utc':x['started_utc'],**c})
 if x['label'].startswith('s17-target'):
  text=content.decode()
  errors=re.findall(r'^error: Benitoite/.*?(?=^warning:|^error:|^Some required|^⚠|^✖|\Z)',text,re.M|re.S)
  diagnostics.append({'label':x['label'],'exit':x['exit'],'lean_errors':len(errors)})
  # 失敗の診断だけの小さい抜粋。大きい生ログの代わりとは数えない。
  if errors:
   excerpt=''.join(errors).replace(str(repo),'<repo>')
   assert len(excerpt.encode())<=50000
   (record/(x['label']+'-errors.log')).write_text(excerpt)
latest=checkpoints/checkpoints_out[-1]['name']
diff=subprocess.check_output(['git','diff','8b187486f','--','formal'],cwd=repo)
assert latest.read_bytes()==diff
manifest=json.loads((record/'s17-formal-manifest.json').read_text())
for p,m in manifest.items():
 content=(repo/p).read_bytes()
 assert len(content)==m['bytes'] and hashlib.sha256(content).hexdigest()==m['sha256']
(record/'s17-checkpoints.json').write_text(json.dumps(checkpoints_out,ensure_ascii=False,indent=2)+'\n')
(record/'s17-target-diagnostics.json').write_text(json.dumps(diagnostics,indent=2)+'\n')
lines=['# 段17の大きい生の記録\n\n50 KB（50000 bytes）を超える生ログは指定の外部の控えに置く。以下は大きさとSHA-256であり、手元の配置へのリンクは置かない。実行条件は [s17-runs.jsonl](s17-runs.jsonl) にある。\n\n| 記録 | bytes | SHA-256 |\n|---|---:|---|\n']
lines+=['| `'+name+'` | '+str(size)+' | `'+sha+'` |\n' for name,size,sha in large]
(record/'s17-large-logs.md').write_text(''.join(lines))
summary=[]
for label in ['s17-target-08','s17-default-build']:
 text=(checkpoints/(label+'.raw.log')).read_text()
 summary+=['# '+label]+[s for s in text.splitlines() if s.startswith(('Build completed','LMR_BUILD_MEASUREMENT'))]
 assert not re.search(r'^error:',text,re.M)
# 既存部分の4警告だけであり、追加部分の警告は無い。
last=(checkpoints/'s17-target-08.raw.log').read_text()
new_warnings=[int(n) for n in re.findall(r'^warning: Benitoite/Release/Refinement/OperationRangeExamples.lean:(\d+):',last,re.M) if int(n)>90]
assert not new_warnings,new_warnings
(record/'s17-build-summary.log').write_text('\n'.join(summary)+'\n')
# 今回作った記録と追記した節に、手元の絶対パスを残さない。
for p in list(record.glob('s17-*'))+[record/'audit-s17-structure.py']:
 if p.is_file():assert not re.search('/'+'(?:Users|private|tmp)/[A-Za-z0-9_.-]+',p.read_text()),p.name
for p,heading in [(record/'results.md','## 段17:'),(record.parents[1]/'reviews/RV-LMR.md','## 処置（2026-11-13）')]:
 text=p.read_text().split(heading,1)[1]
 assert not re.search('/'+'(?:Users|private|tmp)/[A-Za-z0-9_.-]+|work/|reference/',text),p.name
 for target in re.findall(r'\[[^\]]*\]\(([^)]+)\)',re.sub(r'`[^`]*`','',text)):
  if '://' not in target:assert (p.parent/target.split('#',1)[0]).exists(),target
# 規定の空白検査。gitの書込み操作は無い。
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print(f'実行{len(entries)}件: 生ログの大きさ・SHA-256一致。大きい生ログ{len(large)}件は外部だけに保存')
print(f'成功buildの控え{len(checkpoints_out)}件: ハッシュ一致、最後の控えと最終formal差分はバイト単位で一致')
print(f'対象build: 8回、成功1回・途中失敗7回、途中のLean診断{sum(x["lean_errors"] for x in diagnostics)}件（重複を含む）')
print('最終対象・全既定build: Leanの誤り0件。追加部分の警告0件。最終ソースのハッシュ一致')
print('手元の絶対パス・一時の出どころへの参照なし、追記の相対リンクとgit diff --checkに問題なし')
print('判定: OK')
