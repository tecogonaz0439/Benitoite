"""保存した R30.33 の入力を surfaceCheck の実入口で検査する。"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument('output', type=Path)
args = parser.parse_args()
here = Path(__file__).resolve().parent
repo = next(p for p in here.parents if (p / 'Cargo.toml').exists())
binary = repo / 'formal/.lake/build/bin/surfaceCheck'
args.output.mkdir(parents=True, exist_ok=True)
rows = []

def replace_ranges(value, ranges):
    count = 0
    if isinstance(value, dict):
        for key, child in value.items():
            if key in ('prim', 'primName') and child.get('name') == 'Scope.checkPathInAt':
                child['ranges'] = copy.deepcopy(ranges)
                count += 1
            else:
                count += replace_ranges(child, ranges)
    elif isinstance(value, list):
        count = sum(replace_ranges(child, ranges) for child in value)
    return count

cases = [(name, None, True) for name in ('range-minimal', 'range-variable')]
cases += [
    ('missing-range', [], False),
    ('extra-range', [{'rvar': 0}, {'rvar': 0}], False),
    ('outside-index', [{'rvar': 1}], False),
    ('wrong-kind', [{'rvar': 0}], False),
    ('different-variable', [{'rvar': 0}], False),
    ('two-variables-same', [{'rvar': 0}], True),
]
for name, ranges, accepted in cases:
    source = here / 'd4d-inputs' / (name if ranges is None else 'range-minimal')
    files = [source / f'named-programs-{kind}.json' for kind in ('corpus', 'builtins', 'stdlib')]
    selected = name if ranges is None else 'range-minimal'
    if ranges is not None:
        corpus = json.loads(files[0].read_text())
        assert replace_ranges(corpus, ranges) == 2
        if name in ('wrong-kind', 'different-variable', 'two-variables-same'):
            scope = corpus['inputs'][0]['definitions'][0]['scope']['inScope']
            for layer in ('core', 'surface'):
                scope[layer]['header']['rangeParams'] = ['endpoint'] if name == 'wrong-kind' else ['path', 'path']
            if name == 'different-variable':
                for layer in ('core', 'surface'):
                    scope[layer]['header']['ret']['data']['args'][0]['opaque']['ix'] = {'rvar': 1}
        changed = args.output / f'{name}-corpus.json'
        changed.write_text(json.dumps(corpus, ensure_ascii=False) + '\n')
        files[0] = changed
    report = args.output / f'{name}-surface.json'
    report.unlink(missing_ok=True)
    start = time.monotonic()
    result = subprocess.run([str(binary), *map(str, files), 'golden', selected, str(report)],
                            capture_output=True, text=True, timeout=60)
    (args.output / f'{name}-surface.log').write_text(result.stdout + result.stderr)
    output = json.loads(report.read_text()) if report.exists() else None
    actual = None if output is None else output['result']
    if accepted:
        matches = result.returncode == 0 and actual == {'ok': True}
    else:
        # 番号は読者、個数・種類は署名、変数の取り違えは結果型の照合で拒否する。
        expected = {
            'ok': False, 'error': {'path': [0, 0, 1, 0, 0], 'reason': 'call signature is invalid'}}
        if name == 'different-variable':
            expected = {'ok': False, 'error': {'path': [0, 0, 1], 'reason': 'type or certificate check failed'}}
        matches = result.returncode == 1 and actual == expected
        if name == 'outside-index':
            matches = result.returncode == 2 and actual is None and result.stderr.strip() == 'surfaceCheck: range variable outside declaration'
    rows.append({'name': name, 'expectedAccepted': accepted, 'exit': result.returncode,
                 'result': actual, 'stderr': result.stderr.strip(), 'matches': matches,
                 'seconds': round(time.monotonic() - start, 3),
                 'inputs': [{'file': f.name, 'bytes': f.stat().st_size,
                             'sha256': hashlib.sha256(f.read_bytes()).hexdigest()} for f in files]})
    print(json.dumps(rows[-1], ensure_ascii=False))
(args.output / 'comparison.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2) + '\n')
raise SystemExit(0 if all(row['matches'] for row in rows) else 1)
