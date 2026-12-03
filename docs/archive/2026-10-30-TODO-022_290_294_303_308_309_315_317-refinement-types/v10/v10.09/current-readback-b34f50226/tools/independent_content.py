"""候補の固定目録と独立 named・区間の原報告を結ぶ。製品を呼ばない。"""
from collections import Counter
import importlib.util
from pathlib import Path, PurePosixPath

spec = importlib.util.spec_from_file_location('independent_reader', Path(__file__).with_name('inspect.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def non_top(value):
    if isinstance(value, list):
        return sum(non_top(x) for x in value)
    if not isinstance(value, dict):
        return 0
    total = 0
    for key, child in value.items():
        if key == 'candidates':
            continue
        if key == 'ix' and isinstance(child, dict) and child.get('fixed', 'top') != 'top':
            total += 1
        if key == 'ranges':
            total += sum(x != {'fixed': 'top'} for x in child)
        total += non_top(child)
    return total


def inspect(e, c, plan, roster):
    selections = {x['id']: x for x in e.doc('run/merged/results.json')['parts']}
    def view(identifier):
        selection = selections[identifier]
        root = 'run/merged/' + str(PurePosixPath(selection['resultPath']).parent)
        part = e.doc('run/merged/' + selection['resultPath'])
        inventory = {x['path']: x for x in part['artifacts']}
        def get(name):
            ref = inventory[name]
            r.require(e.reference(root + '/' + name, ref), 'independent original missing: ' + identifier + '/' + name)
            return e.doc(root + '/' + name)
        return part, inventory, get
    named = []
    from proof_content import inspect as inspect_proofs
    for fixed in roster['named']:
        stem = fixed['stem']
        part, inventory, get = view('named-input-' + stem + '-0000')
        prefix = 'data/desugar/' + stem
        corpus = get(prefix + ('-ranges-corpus.json' if fixed.get('rangeComparison') else '-corpus.json'))
        r.require(corpus['version'] == 21 and len(corpus['inputs']) == 1, 'named corpus version/input')
        item = corpus['inputs'][0]
        r.require((item['group'], item['name']) == ('golden', stem) and not item['excluded']
                  and len(item['definitions']) == fixed['definitions'], 'named source/input/definition population')
        scopes = Counter(next(iter(x['scope'])) for x in item['definitions'])
        r.require(scopes == fixed.get('scopes', {'inScope': fixed['definitions']}), 'named fixed scopes differ')
        reports = {tool: get(prefix + '-' + tool + '-report.json')
                   for tool in ('desugarDiff', 'builtinCheck', 'surfaceCheck', 'surfaceCheckAll')}
        r.require(reports['desugarDiff']['mismatches'] == [] and reports['desugarDiff']['golden']['definitions'] ==
                  dict(matched=fixed['definitions'], mismatched=0, outside=0, excluded=0), 'named desugar definitions')
        r.require(reports['builtinCheck']['errors'] == [] and reports['surfaceCheck']['result'] == {'ok': True},
                  'named builtin/strict acceptance')
        count = fixed.get('surfaceChecks', fixed.get('scopes', {}).get('inScope', fixed['definitions']))
        r.require(reports['surfaceCheckAll']['counts'] == dict(matched=count, tailMatchNormalized=0, outOfScope=0,
                  lazyRestriction=0, mismatched=0, preparationFailure=0), 'named fixed batch counts')
        for role in ('builtins', 'stdlib'):
            table = get(prefix + '-' + role + '.json')
            r.require(table['version'] == 10 and table['standardTable'] == corpus['standardTable']
                      and [(x['group'], x['name']) for x in table['inputs']] == [('golden', stem)], 'named auxiliary table')
        if fixed.get('rangeComparison'):
            r.require(stem == 'named-declarations', 'range fixture not covered by fixed source')
            [definition] = [x for x in item['definitions'] if x['name'].partition(' (')[0] == 'project']
            ix = definition['scope']['inScope']['surface']['body']['bind']['ty']['data']['args'][0]['opaqueApp']['ix']
            r.require(ix == {'fixed': {'path': {'tree': ['data']}}} and non_top(corpus) == 17,
                      'named source bind range or independent non-Top count')
            r.require(reports['desugarDiff']['nonTopRanges'] == reports['surfaceCheckAll']['nonTopRanges'] == 17,
                      'named non-Top reports differ from source')
        coverage_count = None
        if fixed['coverage'] is not None:
            coverage = get(prefix + '-coverage.json')
            r.require(coverage['version'] == 9 and len(coverage['inputs']) == 1, 'named coverage source')
            row = coverage['inputs'][0]
            r.require((row['group'], row['name']) == ('golden', stem)
                      and {k: len(row[k]) for k in ('matches', 'bindings')} == fixed['coverage'], 'named coverage fixed input/counts')
            coverage_count = sum(fixed['coverage'].values())
            if coverage_count:
                report = get(prefix + '-coverage-report.json')
                r.require(report['matched'] == coverage_count and report['mismatched'] == report['outOfScope'] == report['fuelExhausted'] == 0,
                          'named coverage result')
        ledger_name = prefix + '-proof/proof-report.json'
        ledger = get(ledger_name)
        proof_prefix = str(PurePosixPath(ledger_name).parent) + '/'
        def proof_get(ref):
            name = proof_prefix + ref['path']
            r.require(r.canonical(inventory[name]) == r.canonical(dict(ref, path=name)), 'named proof raw reference differs')
            return get(name)
        fake = dict(proofRuns=ledger['proofRuns'], artifacts=[dict(x, path=name[len(proof_prefix):])
                        for name, x in inventory.items() if name.startswith(proof_prefix)])
        proof = inspect_proofs(fake, proof_get)
        named.append(dict(stem=stem, definitions=fixed['definitions'], scope_counts=dict(scopes),
                          surface_checks=count, coverage=coverage_count, desugar_non_top=reports['desugarDiff']['nonTopRanges'],
                          batch_non_top=reports['surfaceCheckAll']['nonTopRanges'], proof=proof))
    _, _, get = view('program-desugar-0000')
    desugar = get('data/desugar/report.json')
    expected = {}
    for group in ('golden', 'random'):
        defs, programs = Counter(dict(matched=0, mismatched=0, outside=0, excluded=0)), Counter(dict(matched=0, mismatched=0, outside=0, excluded=0))
        for row in roster['programs']:
            if row['group'] != group or row.get('p1Outside', roster['p1OutsideByGroup'].get(group, [])):
                continue
            outside = row['scopes'].get('outOfScope', 0)
            defs['outside'] += outside
            defs['matched'] += row['definitions'] - outside
            programs['excluded' if row.get('excluded') else 'outside' if outside or not row['definitions'] else 'matched'] += 1
        expected[group] = dict(definitions=dict(defs), programs=dict(programs))
        for kind in ('definitions', 'programs'):
            r.require(desugar[group][kind] == expected[group][kind], 'ordinary desugar fixed count')
    r.require(desugar['mismatches'] == [], 'ordinary desugar mismatch')
    _, _, get = view('interval-manifest-0000')
    prefix = 'data/interval/manifest/manifest-interval/'
    summary = get(prefix + 'interval-summary.json')['inputs']
    materials = get(prefix + 'interval-material.json')['inputs']
    observations = get(prefix + 'interval-observations.json')['inputs']
    checked = [x for x in summary if x['checker'] == 'succeeded']
    failed = [x for x in summary if x['checker'] != 'succeeded']
    r.require(len(summary) == 18 and len(checked) == len(materials) == len(observations) == 17
              and [(x['name'], x['checker'], x['excluded']) for x in failed] == [('invalid', 'failed', [])], 'interval input/checker population')
    excluded = {
        'golden:testdata/eval/range-selection-waits.bnt': [dict(definition='.main', reasons=['outsideRangeVariable'], bodies=['.main'])],
        'golden:testdata/eval/tester-outside-refinement.bnt': [dict(definition='.show', reasons=['outsideGeneratedTester'], bodies=['.show']),
            dict(definition='.main', reasons=['outsideGeneratedTester'], bodies=['.main', '.main%body:16:0'])]}
    for row in checked:
        key = row['group'] + ':' + row['name']
        want = excluded.get(key, [])
        r.require(row['enumerationComplete'] is True and row['excluded'] == want
                  and row['counts']['excludedDefinitions'] == str(len(want))
                  and row['counts']['excludedBodies'] == str(sum(len(x['bodies']) for x in want)), 'interval fixed exclusion content')
    external = {'testdata/external/resource': {'.createMany': 1, '.main': 1},
                'testdata/external/wit-docs-declarations': {'.main': 1},
                'testdata/packages/json-wasm-same': {'.compare': 2, '.pointers': 3},
                'testdata/packages/wasm-regex-same': {'WasmRegex.Pattern.' + name: 1 for name in ('compile', 'isMatch', 'find', 'findAll', 'replaceAll', 'count')}}
    material = {x['name']: x for x in materials}
    observed = {x['name']: x for x in observations}
    external_bodies = []
    for name, definitions in external.items():
        key = 'golden:' + name
        typed = {x['name']: x for mod in material[key]['modules'] for x in mod['definitions']}
        for definition, count in definitions.items():
            body = typed[definition]
            r.require(isinstance(body['params'], list) and body['type'] and body['types'] and body['body'], 'interval typed external body absent')
            names = [x['definition'] for x in observed[key]['bodies'] if x['definition'] == definition or x['definition'].startswith(definition + '%body:')]
            r.require(len(names) == count and definition in names, 'interval external separate body count')
            external_bodies.append(dict(input=name, definition=definition, bodies=names))
    return dict(named_inputs=len(named), named=named, ordinary_desugar_counts=expected,
                ordinary_desugar_non_top=desugar['nonTopRanges'], independent_named_non_top=17,
                interval_inputs=18, interval_checker_successes=17, interval_expected_invalid=1,
                interval_fixed_excluded_definitions=3, interval_fixed_excluded_bodies=4,
                interval_external_bodies=external_bodies, independent_named_interval_content_read=True)
