from collections import Counter
import gzip
import json
from pathlib import Path
import sys

directory = Path(sys.argv[1])
reports = sorted(directory.glob('source-analysis-*.report.json'))
assert len(reports) == 11, len(reports)
wanted = Counter(range=25, **{'range-existing': 2, 'fake-range': 1,
                             'rangeFake': 1, 'rangeUnrecognized': 1})
counts = Counter()
bodies = independent = 0
for report_path in reports:
    report = json.loads(report_path.read_text())
    assert report['version'] == 2 and report['accepted'] and report['matched'], report_path
    assert report['excludedCount'] == report['phaseDepthCount'] == '0'
    input_path = report_path.with_name(report_path.name.replace('.report.json', '.json.gz'))
    with gzip.open(input_path, 'rt') as file:
        corpus = json.load(file)
    assert (corpus['version'], corpus['surfaceVersion'], corpus['traversalVersion']) == (2, 18, 1)
    inp, = corpus['inputs']
    result, = report['inputs']
    assert result['name'] == inp['name']
    expected = {d['name']: d['expected'] for m in inp['modules'] for d in m['definitions']}
    expected.update({d['definition']: d['expected'] for d in inp['expectedBodies']})
    for body in result['bodies']:
        assert body['mismatches'] == [] and body['comparisonEligible']
        gold = expected.pop(body['definition'])
        actual = body['actual']
        assert len(gold['independent']) == len(actual['independent'])
        for left, right in zip(gold['independent'], actual['independent']):
            assert left['key'] == right['key'] and left['coverage'] == right['coverage']
            for field in ('returnedInteger', 'returnedWidths'):
                assert left[field] == right[field], (result['name'], left['key'], field)
            if left['coverage'] == 'unsupported':
                assert left['returnedInteger'] == 'top'
                assert len(left['returnedWidths']) == 6 and set(left['returnedWidths'].values()) == {'top'}
                counts[result['name'].split(':', 1)[1]] += 1
            independent += 1
        bodies += 1
    assert not expected, (result['name'], expected)
assert bodies == 65 and counts == wanted, (bodies, counts)
print(json.dumps(dict(inputs=len(reports), bodies=bodies, independentInputs=independent,
                      unsupportedIndependentInputs=sum(counts.values()), byInput=counts,
                      accepted=True, mismatches=0)))
