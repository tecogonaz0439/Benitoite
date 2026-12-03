#!/usr/bin/env python3
"""基準と HEAD の処理系で同じ .bnt を check し、終了状態と（符号・重さ・主位置）の列を比べる。"""
import json, pathlib, subprocess, sys
base, head, root = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
extra = [pathlib.Path(p) for p in sys.argv[4:]]
files = sorted(set(root.glob('crates/benitoite/testdata/**/*.bnt')) | set(root.glob('crates/benitoite/tests/**/*.bnt'))
               | set(root.glob('tools/derive/examples/*.bnt')) | set(root.glob('docs/2026-10-30-*/r60/**/*.bnt'))
               | {f for d in extra for f in d.glob('*.bnt')})
def run(binary, f):
    try:
        p = subprocess.run([binary, 'check', '--diagnostics=json', str(f)], cwd=root, capture_output=True, text=True, timeout=120)
    except subprocess.TimeoutExpired:
        return ('timeout', ())
    rows = []
    for line in (p.stdout + "\n" + p.stderr).splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if isinstance(d, dict) and 'code' in d:
            pr = d.get('primary') or {}
            rows.append((d.get('code'), d.get('severity'), json.dumps(pr.get('start')), json.dumps(pr.get('end'))))
    return (p.returncode, tuple(rows))
diff = 0
for f in files:
    a, b = run(base, f), run(head, f)
    if a != b:
        diff += 1
        print('DIFF', f.relative_to(root) if f.is_relative_to(root) else f, a, b)
print('inputs', len(files), 'diff', diff)
