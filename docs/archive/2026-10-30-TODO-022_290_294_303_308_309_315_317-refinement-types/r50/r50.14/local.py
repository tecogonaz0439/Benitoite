"""R50.14 の局所照合。引数は MANIFEST-DIR VM-DIR CLI OUTPUT。"""
import copy
import json
from collections import Counter
from pathlib import Path
import runpy
import sys

root = Path.cwd()
manifest_dir, vm_dir, cli, tmp = (Path(value).resolve() for value in sys.argv[1:])
sys.path[:0] = [str(root/'formal/tests'), str(root/'scripts/check')]
from interval_artifacts import exclusions, observed_bodies, validate_coverage
from test_interval_exchange import Runner, fixtures, selected_fuel
import interval_vm_compare

exe = root/'formal/.lake/build/bin/intervalDiff'
module = runpy.run_path(str(root/'crates/benitoite/tests/desugar_export/interval/check-manifest.py'))
check_source = module['check_source']

def read(file):
    return json.loads(file.read_text())

def write(file, obj):
    file.write_text(json.dumps(obj))

def source_check():
    check_dir = tmp/'manifest-check'
    check_dir.mkdir()
    summary = check_source(manifest_dir, check_dir, exe)
    assert summary['inputs'] == 18 and summary['manifestMatched'] and summary['readerExit'] == 1
    assert [(r['input'], r['definition'], r['reasons'], r['bodies']) for r in summary['excluded']] == [
        ('golden:testdata/eval/range-selection-waits.bnt', '.size', ['outsideRangeVariable'], ['.size']),
        ('golden:testdata/eval/range-selection-waits.bnt', '.main', ['outsideRangeVariable'], ['.main']),
        ('golden:testdata/eval/tester-outside-refinement.bnt', '.show', ['outsideGeneratedTester'], ['.show']),
        ('golden:testdata/eval/tester-outside-refinement.bnt', '.main', ['outsideGeneratedTester'],
         ['.main', '.main%body:16:0'])]
    write(tmp/'manifest-summary.json', summary)
    print('manifest:', {k: summary[k] for k in ('inputs', 'readerExit', 'manifestMatched', 'counts')})

    md = read(manifest_dir/'interval-manifest.json')
    od = read(manifest_dir/'interval-observations.json')
    print('kind:', Counter(row['kind'] for inp in od['inputs'] for row in inp['bodies']))
    success = next(row for row in md['inputs'] if row['name'] == 'boolean')
    observed = {row['name']: row for row in od['inputs']}
    assert exclusions(success, observed[success['input']]) == []
    cases = [('excluded',), ('counts', 'excludedDefinitions'), ('counts', 'excludedBodies'),
             ('excluded', 0, 'definition'), ('excluded', 0, 'reasons'), ('excluded', 0, 'bodies'),
             ('manifest-body', 'coverage'), ('observation', 'kind'), ('observation', 'coverage'),
             ('observation', 'unknown-kind'), ('observation', 'wrong-kind'), ('unobserved', 'stopped')]
    for index, path in enumerate(cases):
        source = tmp/('damaged-'+str(index))
        output = source/'out'
        output.mkdir(parents=True)
        if path[0] == 'observation':
            altered = copy.deepcopy(od)
            bodies = next(row['bodies'] for row in altered['inputs'] if row['name'] == 'random:random-0.bnt')
            row = next(row for row in bodies if row['kind'] == 'separate')
            if path[1] in ('kind', 'coverage'):
                del row[path[1]]
                expected = path[1]
            else:
                row['kind'] = 'unknown' if path[1] == 'unknown-kind' else 'definition'
                expected = 'invalid body kind or key'
            file = 'interval-observations.json'
        else:
            altered = copy.deepcopy(md)
            if path[0] == 'unobserved':
                row = next(row for row in altered['inputs'] if row['name'] == 'wholeBudget')
                row['whole']['stopped'] = None
                expected = 'missing whole stop'
            else:
                row = next(row for row in altered['inputs']
                           if row['name'] == ('testdata/eval/tester-outside-refinement.bnt' if 3 <= index <= 5 else 'boolean'))
                if path[0] == 'manifest-body':
                    row = row['bodies'][0]
                else:
                    for field in path[:-1]:
                        row = row[field]
                del row[path[-1]]
                expected = path[-1]
            file = 'interval-manifest.json'
        for name in ('interval-manifest.json','interval-observations.json',
                     'interval-material.json','interval-manifest-corpus.json'):
            if name == file:
                write(source/name, altered)
            else:
                (source/name).symlink_to(manifest_dir/name)
        try:
            check_source(source, output, exe)
        except (KeyError, AssertionError) as error:
            assert expected in str(error), (path, error)
            assert not (output/'source-manifest.report.json').exists()
            print('rejected:', '/'.join(map(str, path)), str(error))
        else:
            raise AssertionError(('damaged manifest accepted', path))

    stop_row = next(row for row in md['inputs'] if row['name'] == 'wholeBudget')
    validate_coverage(stop_row, observed_bodies(observed[stop_row['input']]))
    for key in ['.many10', '.many11', '.many12', '.many13', '.many14', '.many15']:
        body = next(body for body in stop_row['bodies'] if body['definition'] == key)
        assert body['coverage'] == 'notAnalyzed'
        assert key in stop_row['whole']['remainingDefinitions']
    for kind, names in [
        ('observations', ['manifest:empty', 'manifest:boolean', 'golden:testdata/eval/tester-outside-refinement.bnt']),
        ('manifest', ['empty', 'invalid', 'testdata/eval/tester-outside-refinement.bnt'])
    ]:
        doc = od if kind == 'observations' else md
        key = 'name'
        write(tmp/('lean-'+kind+'.json'), dict(doc, inputs=[row for row in doc['inputs'] if row[key] in names]))


def interval_check():
    directory = tmp/'few'
    directory.mkdir()
    runner = Runner(directory, exe)
    base, flow = fixtures()
    checked = dict(flow, inputs=[i for i in flow['inputs'] if i['name'] in ('M.returned', 'M.lazy')])
    for inp in checked['inputs']:
        inp['fuel'] = str(selected_fuel(checked))
    r = runner.invoke('normal-return-and-separate', 'analyze', checked, 0)
    assert r['comparedCount'] == '3' and r['informativeCount'] == '2'
    returned, lazy = r['inputs']
    actual = returned['bodies'][0]['actual']
    assert actual['integer'] == 'bottom' and actual['returnedInteger'] == {'closed': ['7','7']}
    assert actual['widths'] == actual['returnedWidths'] and set(actual['widths'].values()) == {'bottom'}
    assert [x['definition'] for x in lazy['bodies']] == ['M.lazy', 'M.lazy%body:1:0']
    assert lazy['bodies'][1]['actual']['integer'] == {'closed': ['9','9']}
    print('separate and return:', r['comparedCount'], r['informativeCount'], actual['returnedInteger'], lazy['manifest'])
    bad = copy.deepcopy(checked)
    bad['inputs'][-1]['expectedBodies'][0]['definition'] = 'M.returned%body:1:0'
    runner.invoke('wrong-body-owner', 'analyze', bad, 2, 'expected body outside embedded manifest')
    bad = copy.deepcopy(checked)
    bad['inputs'][-1]['expectedBodies'].clear()
    r = runner.invoke('omitted-body', 'analyze', bad, 1, 'missing body expectation')
    assert not r['matched']
    for fuel, code in [(1, 1), (int(checked['inputs'][0]['fuel']), 0)]:
        c = copy.deepcopy(checked)
        for inp in c['inputs']:
            inp['fuel'] = str(fuel)
        r = runner.invoke('fuel-'+str(fuel), 'analyze', c, code)
        if code:
            assert 'depthExclusions' in r['acceptanceReasons'] and int(r['excludedCount']) > 0
        else:
            assert r['matched'] and r['comparedCount'] == '3'
        print('fuel:', fuel, 'exit:', code, 'compared:', r['comparedCount'], 'excluded:', r['excludedCount'])


def vm_check():
    directory = tmp/'vm-local'
    directory.mkdir()
    runner = Runner(directory, exe)
    interval_vm_compare.exercise(runner, vm_dir, cli)
    summary = read(directory/'vm-summary.json')
    r = next(run for run in summary['runs'] if run['definition'] == '.returned')
    print('vm:', summary['compared'], 'sites:', summary['operations'], 'early return:', r)
    print('early return stdout:', (directory/'returned.stdout').read_text().strip().replace('\n', ' | '))

source_check()
interval_check()
vm_check()
