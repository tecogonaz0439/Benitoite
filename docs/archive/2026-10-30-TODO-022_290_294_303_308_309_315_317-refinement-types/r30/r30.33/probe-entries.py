"""同じ短い At 入力で全比較の入口の所要を測る。全体の成功には数えない。"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

repo = next(p for p in Path(__file__).resolve().parents if (p / 'Cargo.toml').is_file())
source = repo / sys.argv[1]
output = repo / sys.argv[2]
output.mkdir(parents=True, exist_ok=True)
corpus = source / 'named-programs-corpus.json'
builtins = source / 'named-programs-builtins.json'
stdlib = source / 'named-programs-stdlib.json'
coverage = source / 'named-programs-coverage.json'
rows = []
for tool, args in [
    ('desugarDiff', [corpus]),
    ('builtinCheck', [corpus, builtins]),
    ('coverageProgramDiff', [coverage, builtins]),
    ('surfaceCheck', [corpus, builtins, stdlib, 'golden', 'absolute']),
    ('surfaceCheckAll', [corpus, builtins, stdlib]),
]:
    report = output / (tool + '.json')
    report.unlink(missing_ok=True)
    start = time.monotonic()
    result = subprocess.run([str(repo / 'formal/.lake/build/bin' / tool), *map(str, args), str(report)],
                            capture_output=True, timeout=60)
    raw = result.stdout + result.stderr
    (output / (tool + '.log')).write_bytes(raw)
    data = json.loads(report.read_text()) if report.is_file() else None
    row = {'tool': tool, 'exit': result.returncode, 'seconds': round(time.monotonic()-start, 3),
           'bytes':len(raw), 'sha256':hashlib.sha256(raw).hexdigest(), 'report':data}
    rows.append(row)
    print(json.dumps({k:row[k] for k in ('tool','exit','seconds','bytes')},ensure_ascii=False), flush=True)
(output / 'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
raise SystemExit(0 if all(r['exit'] == 0 and r['report'] is not None for r in rows) else 1)
