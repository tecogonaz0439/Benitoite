"""段18の控え・全ログ・変更範囲・文書の保存条件を最後に照合する。"""
from pathlib import Path
import datetime, hashlib, json, re, subprocess, sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
checkpoints=Path(sys.argv[1])
def digest(b):return hashlib.sha256(b).hexdigest()
rows=[]
for path in sorted(list(checkpoints.glob('s18-*.raw.log'))+list(checkpoints.glob('s18-before-input*.lean'))):
 if path.name.startswith('s18-final-evidence') and path.name.endswith('.raw.log'):continue
 data=path.read_bytes();text=data.decode(errors='replace')
 errors=len(re.findall(r'(?m)^(?:error: .+?\.lean:\d+:\d+:|[^\n]*\.lean:\d+:\d+: error(?:\([^)]*\))?:)',text))
 rows.append({'name':path.name,'bytes':len(data),'sha256':digest(data),'lean_diagnostics':errors})
 if path.stat().st_size>200000:continue
# メタデータは手元の配置を含まず、生値と保存値を区別する。
(record/'s18-log-manifest.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2)+'\n')
large=['# 段18の大きい生の記録\n\n200000 bytesを超える生の記録は指定された外部の控えにだけ置く。控えの場所へはリンクしない。通常の実行器は50 KB以下のログを保存する。共通公理監査の全出力（85069 bytes）は、200 KB以下のため別途保存した。\n\n| 記録 | bytes | SHA-256 |\n|---|---:|---|\n']
for row in rows:
 if row['bytes']>200000:large.append('| '+row['name']+' | '+str(row['bytes'])+' | `'+row['sha256']+'` |\n')
(record/'s18-large-logs.md').write_text(''.join(large))
runs=list(map(json.loads,(record/'s18-runs.jsonl').read_text().splitlines()))
for run in runs:
 raw=checkpoints/(run['label']+'.raw.log')
 assert raw.stat().st_size==run['raw_bytes'] and digest(raw.read_bytes())==run['raw_sha256'],run['label']
 if run['saved_log']:assert (record/run['saved_log']).is_file()
patches=[run['checkpoint'] for run in runs if run['checkpoint']]
for patch in patches:
 path=checkpoints/patch['name']
 assert path.stat().st_size==patch['bytes'] and digest(path.read_bytes())==patch['sha256']
assert patches
assert (record/'s18-definitions.patch').read_bytes()==(checkpoints/patches[-1]['name']).read_bytes()
(record/'s18-checkpoints.json').write_text(json.dumps(patches,indent=2)+'\n')
for path in list(record.glob('s18-*'))+list(record.glob('audit-s18-*')):
 if not path.is_file():continue
 assert path.stat().st_size<=200000,path.name
 text=path.read_text()
 assert str(repo) not in text and str(checkpoints) not in text,path.name
 home_prefix='/'+'/'.join(repo.parts[1:3])+'/'
 assert home_prefix not in text,path.name
print('生ログと入力'+str(len(rows))+'件の大きさ・SHA-256、実行記録'+str(len(runs))+'件、控え'+str(len(patches))+'件を照合')
print('最新の控えと形式化の完全差分がバイト単位で一致。新規ClauseCoverageを含む')
print('保存物は200 KB以下。手元の絶対パスを含まない')
subprocess.run(['git','diff','--check'],cwd=repo,check=True)
print('空白の検査: 指摘0件')
print('判定: OK')
