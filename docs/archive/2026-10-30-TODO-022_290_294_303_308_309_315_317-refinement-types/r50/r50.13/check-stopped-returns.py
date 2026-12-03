import json
from pathlib import Path
import sys
sys.path.insert(0, str(Path.cwd() / 'formal/tests'))
import interval_source_compare as source
from test_interval_exchange import Runner

root, lean, work = map(Path, sys.argv[1:])
subset, reports = work / 'stop-inputs-final', work / 'stop-reports-final'
subset.mkdir()
reports.mkdir()
names = {'interval-budget:bodyBudget', 'interval-range:rangeSaved'}
for fname, key in [('interval-manifest.json', 'input'), ('interval-material.json', 'name'),
                   ('interval-observations.json', 'name')]:
    manifest = source.read(root / 'manifest/manifest-interval' / fname)
    ranges = source.read(root / 'range/interval' / fname)
    assert {k: v for k, v in manifest.items() if k != 'inputs'} == {k: v for k, v in ranges.items() if k != 'inputs'}
    manifest['inputs'] = [r for r in manifest['inputs'] + ranges['inputs'] if r.get(key) in names]
    assert len(manifest['inputs']) == 2 and {r[key] for r in manifest['inputs']} == names
    (subset / fname).write_text(json.dumps(manifest))
result = source.exercise(Runner(reports, lean), subset)
report = json.loads((reports / 'source-analysis-0.report.json').read_text())
inp, = report['inputs']
assert inp['name'] == 'interval-budget:bodyBudget'
body, = inp['bodies']
assert not body['mismatches'] and body['definition'] == '.many0'
value = body['actual']
assert value['coverage'] == {'stopped': {'kind': 'exceeded', 'scope': 'body', 'resource': 'operations'}}
assert value['returnedInteger'] == 'top'
assert len(value['returnedWidths']) == 6 and set(value['returnedWidths'].values()) == {'top'}
print(json.dumps(dict(inputs=result['inputs'], comparedBodies=result['comparedBodies'], stopped=value['coverage'],
                      returnedInteger=value['returnedInteger'], returnedWidths=value['returnedWidths'])))
