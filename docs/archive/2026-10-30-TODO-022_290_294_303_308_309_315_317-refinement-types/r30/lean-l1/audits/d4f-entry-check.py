"""R30.33の保存入力を実入口へ渡し、recordの受理と誤った欄の拒否を保存する。"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument('binary', type=Path)
parser.add_argument('inputs', type=Path)
parser.add_argument('output', type=Path)
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
source = {k: json.loads((args.inputs / f'named-programs-{k}.json').read_text())
          for k in ('corpus', 'builtins', 'stdlib')}
rows = []
for case in ('legacy-request', 'wrong-response-body', 'opaque-response-success'):
    inputs = copy.deepcopy(source)
    if case == 'wrong-response-body':
        decl = next(d for d in inputs['builtins']['inputs'][0]['dataDecls'] if d['typeName'] == 'Response')
        decl['ctors'][0]['args'][2] = {'base': {'name': 'String'}}
    if case == 'opaque-response-success':
        prim = next(p for p in inputs['builtins']['inputs'][0]['prims']
                    if p['name'] in ('Http.sendIn', 'Benitoite.Network.Http.sendIn'))
        prim['ret']['data']['args'][0] = {'opaque': {'name': 'Http.Response', 'ix': {'fixed': 'top'}}}
    files = []
    for kind in ('corpus', 'builtins', 'stdlib'):
        path = args.output / f'{case}-{kind}.json'
        path.write_text(json.dumps(inputs[kind], ensure_ascii=False) + '\n')
        files.append(path)
    report = args.output / f'{case}-surface.json'
    command = [str(args.binary), *map(str, files), 'golden', 'legacy-request', str(report)]
    start = time.monotonic()
    result = subprocess.run(command, capture_output=True, text=True, timeout=60)
    raw = result.stdout + result.stderr
    (args.output / f'{case}.log').write_text(raw)
    data = json.loads(report.read_text()) if report.exists() else None
    expected = (0 if case == 'legacy-request' else 2)
    marker = ('data declaration disagrees with the standard table' if case == 'wrong-response-body'
              else 'builtin signature disagrees with the standard table')
    ok = result.returncode == expected and (data['result'] == {'ok': True} if expected == 0
                                           else marker in raw)
    rows.append({'case': case, 'exit': result.returncode, 'expected_exit': expected, 'ok': ok,
                 'seconds': time.monotonic() - start, 'report': data,
                 'inputs': [{'name': p.name, 'bytes': p.stat().st_size,
                             'sha256': hashlib.sha256(p.read_bytes()).hexdigest()} for p in files]})
(args.output / 'comparison.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2) + '\n')
print(json.dumps([{k: row[k] for k in ('case', 'exit', 'ok', 'seconds')} for row in rows], ensure_ascii=False))
raise SystemExit(0 if all(row['ok'] for row in rows) else 1)
