from pathlib import Path
import copy
import json
import subprocess
import sys

sys.path.insert(0, str(Path.cwd() / 'formal/tests'))
import interval_source_compare as source

directory, executable, output = map(Path, sys.argv[1:])
output.mkdir()
read = source.read
manifest = read(directory / 'interval-manifest.json')
material = source.unique(read(directory / 'interval-material.json')['inputs'], 'name')
observation = source.unique(read(directory / 'interval-observations.json')['inputs'], 'name')
reader = read(directory / 'interval-manifest-corpus.json')
header = {k: v for k, v in reader.items() if k != 'inputs'}
def canonical(value, kind):
    return 'top' if value == {'closed': list(map(str, source.KINDS[kind]))} else value

def expected(row, entries, api):
    result = source.expectation(row, entries, api)
    assert len(result['independent']) == len(row['independent'])
    for rv, observed in [(result, row), *zip(result['independent'], row['independent'])]:
        data = observed['value']
        assert data is not None, ('unavailable', row['definition'], observed)
        rv['returnedInteger'] = canonical(data['returnedInteger'], 'Integer')
        rv['returnedWidths'] = {kind: canonical(data['returnedWidths'][kind], kind)
                                for kind in source.KINDS if kind != 'Integer'}
    return result

for i, m in enumerate(manifest['inputs']):
    assert m['checker'] == 'succeeded'
    assert not m['excluded'], (m['input'], m['excluded'])
    inp = copy.deepcopy(material[m['input']])
    obs = source.unique([b for b in observation[m['input']]['bodies'] if b.get('kind') != 'whole'], 'definition')
    entries = source.correspondence(m)
    sites = {s['declaration']: s['name'] for s in inp['standards']}
    for module in inp['modules']:
        for d in module['definitions']:
            d['expected'] = expected(obs[d['name']], entries[d['name']], sites)
    inp['expectedBodies'] = [dict(definition=name, expected=expected(obs[name], entries[name], sites))
                             for name in m['manifest'] if '%body:' in name]
    inp['expected'] = dict(after=dict(body=dict(operations='0', temporary='0', saved='0', peak='0'),
                                whole=m['whole']['after']),
                           counts={k: m['counts'][k] for k in source.COUNT_FIELDS})
    path, report = output / (str(i)+'.json'), output / (str(i)+'.report.json')
    path.write_text(json.dumps(dict(header, inputs=[inp])))
    result = subprocess.run([str(executable), 'analyze', str(path), str(report)], capture_output=True, text=True, timeout=30)
    reduced = json.loads(report.read_text())
    print(m['name'], 'exit', result.returncode, 'compared', reduced.get('comparedCount'), 'error', reduced.get('invalidInput'), flush=True)
    for row in reduced.get('inputs', []):
        for body in row['bodies']:
            if body['mismatches']:
                actual = body['actual']
                exp = obs[body['definition']]
                print(' ', body['definition'], actual['coverage'], body['mismatches'],
                      'Rust Integer', exp['value']['returnedInteger'], 'Lean Integer', actual['returnedInteger'], flush=True)
