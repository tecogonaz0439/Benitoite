"""R50.14 の返却域の照合。引数は IDENTITY-DIR OUTPUT。"""
import json
from pathlib import Path
import sys
root = Path.cwd()
src, output = (Path(value).resolve() for value in sys.argv[1:])
sys.path.insert(0, str(root/'formal/tests'))
from test_interval_exchange import Runner
import interval_source_compare
from interval_artifacts import comparison_evidence

material = output/'selected'
material.mkdir(parents=True)
key = 'interval:return-widths'
files = ['manifest', 'material', 'observations']
docs = {}
for name in files:
    subject = 'interval-'+name+'.json'
    doc = json.loads((src/subject).read_text())
    label = 'input' if name == 'manifest' else 'name'
    row = next(row for row in doc['inputs'] if row[label] == key)
    docs[name] = row
    (material/subject).write_text(json.dumps(dict(doc, inputs=[row])))

runner = Runner(output, root/'formal/.lake/build/bin/intervalDiff')
summary = interval_source_compare.exercise(runner, material)
r = json.loads((output/'source-analysis-0.report.json').read_text())
rows = {row['definition']: row['actual'] for row in r['inputs'][0]['bodies']}
bounds = {'Integer': '19', 'Integer8': '-127', 'Integer16': '-256', 'Integer32': '-65537',
          'UnsignedInteger16': '65535', 'UnsignedInteger32': '4294967295',
          'UnsignedInteger64': '18446744073709551615'}
for ty, value in bounds.items():
    normal, early = rows['.normal'+ty], rows['.early'+ty]
    point = {'closed': [value, value]}
    if ty == 'Integer':
        assert normal['integer'] == early['returnedInteger'] == point
        assert normal['returnedInteger'] == early['integer'] == 'bottom'
    else:
        assert normal['widths'][ty] == early['returnedWidths'][ty] == point
        assert normal['returnedWidths'][ty] == early['widths'][ty] == 'bottom'
parent = rows['.separate']
child = rows['.separate%body:3:0']
assert parent['returnedWidths']['UnsignedInteger64'] == {'closed': ['11','11']}
assert child['returnedWidths']['UnsignedInteger64'] == {'closed': ['23','23']}
assert parent['widths']['UnsignedInteger64'] == child['widths']['UnsignedInteger64'] == 'bottom'
assert rows['.skipped']['returnedInteger'] == 'top'
assert set(rows['.skipped']['returnedWidths'].values()) == {'top'}
evidence = comparison_evidence(docs['manifest'], r, docs['observations'])
print('return widths:', len(bounds), 'owners:', parent['returnedWidths']['UnsignedInteger64'], child['returnedWidths']['UnsignedInteger64'],
      'compared:', summary['comparedBodies'], 'informative:', summary['informativeBodies'], 'evidence:', evidence)
