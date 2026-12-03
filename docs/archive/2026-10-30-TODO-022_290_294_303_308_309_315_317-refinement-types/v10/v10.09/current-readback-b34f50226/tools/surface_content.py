"""全表層の原 scope・倍率 1・交換・batch・照会を内容から結ぶ。"""
from collections import Counter, OrderedDict
import importlib.util
from pathlib import Path, PurePosixPath
import re

spec = importlib.util.spec_from_file_location('current_surface_reader', Path(__file__).with_name('inspect.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def pair(key):
    return key['group'], key['input']


def inspect(e, contract, plan, roster):
    known = {(x['group'], x['name']): x for x in roster['programs']}
    result = e.doc('run/merged/results.json')
    totals = Counter()
    batches = {'golden': Counter(), 'random': Counter()}
    bins = {'initial': Counter(), 'rechecked': Counter()}
    bucket = {(True, True): 'acceptedAtBoth', (True, False): 'comparisonOnly',
              (False, True): 'productionOnly', (False, False): 'acceptedAtNeither'}
    observed_inputs = set()
    positives, non_top, c16 = [], [], []
    query_limits = Counter()
    exclusions = Counter()
    query_keys = set()
    for selection in result['parts']:
        part_path = 'run/merged/' + selection['resultPath']
        part = e.doc(part_path)
        if part['stage'] != 'surface-all':
            continue
        root = str(PurePosixPath(part_path).parent)
        inventory = {x['path']: x for x in part['artifacts']}
        cache = OrderedDict()
        def get(name_or_ref):
            ref = inventory[name_or_ref] if isinstance(name_or_ref, str) else name_or_ref
            r.require(r.canonical(inventory[ref['path']]) == r.canonical(ref), 'surface raw reference not registered')
            r.require(e.reference(root + '/' + ref['path'], ref), 'surface original not collected: ' + ref['path'])
            if ref['sha256'] not in cache:
                cache[ref['sha256']] = e.doc(root + '/' + ref['path'])
                if len(cache) > 8:
                    cache.popitem(last=False)
            cache.move_to_end(ref['sha256'])
            return cache[ref['sha256']]
        surface = get('surface-report.json')
        r.require('reuseSha256' not in surface and not surface.get('reused'), 'surface reuse')
        r.require(r.canonical(surface['proofRuns']) == r.canonical(part['proofRuns'])
                  and r.canonical(surface['commandExits']) == r.canonical(part['commandExits']), 'surface ledger differs from part')
        r.require([x['key'] for x in surface['inputs']] == part['keys'], 'surface input order')
        program = {pair(x['key']): x for x in part['rows'] if x['key']['kind'] == 'program'}
        indexed = {r.canonical(x['key']): x for x in part['rows']}
        children = r.indexed([x for x in part['commandExits'] if x['proofExchange'] is None],
                             lambda x: pair(x['key']), 'production child')
        original_runs = r.indexed([x for x in part['proofRuns'] if x['entry'] == dict(mode='program', target=None, variant='original')],
                                  lambda x: pair(x['key']), 'strict original proof run')
        part_non_top = 0
        for position, outcome in enumerate(surface['inputs']):
            key = pair(outcome['key'])
            r.require(key in known and key not in observed_inputs, 'unknown/duplicate surface input')
            observed_inputs.add(key)
            slot = 'input-' + str(position).zfill(4)
            r.require(r.canonical(get(slot + '/scope.json')) == r.canonical(outcome), 'scope original differs')
            expected = known[key]
            outside = expected.get('p1Outside', roster['p1OutsideByGroup'].get(key[0], []))
            r.require(outcome['outsideNames'] == outside and outcome['rustExcluded'] == expected.get('excluded', []), 'scope differs from independent roster')
            row = program[key]
            if row['rust']['status'] == 'rejected':
                diagnostic = outcome['rustDiagnostic']
                if diagnostic is not None:
                    r.require(r.canonical(diagnostic) == r.canonical({k: row['rust'][k] for k in ('code', 'location')}), 'C16 scope code/location differs')
                c16.append(dict(key=outcome['key'], part=part['id'], code=row['rust']['code'], location=row['rust']['location'], reason=row['reason']))
            if outcome['rustExcluded'] or outside:
                r.require(key not in children and key not in original_runs and outcome['original'] is None and outcome['batch'] is None,
                          'unassigned input has terminal')
                r.require(slot + '/exchange/corpus.json' not in inventory and slot + '/production.json' not in inventory,
                          'unassigned input has exchange or production')
                totals['rustExcluded' if outcome['rustExcluded'] else 'catalogOutside'] += 1
                continue
            r.require(row['rust']['status'] == 'accepted', 'compared input is not Rust accepted')
            docs = {role: get(slot + '/exchange/' + role + '.json') for role in ('corpus', 'builtins', 'stdlib')}
            items = {}
            for role, document in docs.items():
                want_version = plan['config']['exchangeVersions']['corpus' if role == 'corpus' else 'table']
                r.require(type(document['version']) is int and document['version'] == want_version and len(document['inputs']) == 1,
                          'exchange version or input population')
                item = document['inputs'][0]
                r.require((item['group'], item['name']) == key, 'exchange belongs to another input')
                items[role] = item
            corpus = items['corpus']
            for definition in corpus['definitions']:
                scope = definition['scope']
                if 'outOfScope' in scope:
                    elements = scope['outOfScope']['elements']
                    for text in elements:
                        for name, pattern in [('externaltype', r'external[\s_-]*type'), ('externalfunction', r'external[\s_-]*(?:function|fn)')]:
                            if re.search(pattern, text, re.I):
                                exclusions[name] += 1
            run = original_runs.pop(key)
            terminal = get(run['final'])
            initial = get(slot + '/program/report-0.json')
            r.require(r.canonical(terminal['result']) == r.canonical(outcome['original']['result']), 'strict final result differs from scope')
            production = get(slot + '/production.json')
            child = children.pop(key)
            argv = child['argv']
            r.require(len(argv) == 9 and Path(argv[0]).name == 'surfaceCheck' and argv[4:6] == list(key)
                      and [Path(x).name for x in argv[1:4]] == ['corpus.json', 'builtins.json', 'stdlib.json']
                      and Path(argv[6]).name == 'production.json' and Path(argv[6]).parent.name == slot
                      and argv[7:] == ['--proof-steps', str(plan['config']['proofSteps']['value'])], 'production multiplier1 actual command')
            r.require(all(Path(x).parent == Path(argv[6]).parent / 'exchange' for x in argv[1:4]), 'production actual source paths')
            r.require((production['group'], production['input'], production['definition']) == (*key, None)
                      and 'proofExchange' not in production and production['effectiveDefaultProofSteps'] == plan['config']['proofSteps']['value'],
                      'production source/limit differs')
            ok = production['result'] == {'ok': True}
            ex = child['exit']
            r.require(type(ex['code']) is int and ex['code'] == (0 if ok else 1)
                      and ex['signal'] is None and ex['timedOut'] is False, 'production actual exit differs from verdict')
            bins['initial'][bucket[initial['result'] == {'ok': True}, ok]] += 1
            bins['rechecked'][bucket[terminal['result'] == {'ok': True}, ok]] += 1
            batch = get(outcome['batch']['report'])
            r.require(batch['inputKeys'] == [outcome['key']] and type(batch['nonTopRanges']) is int, 'batch input/non-Top')
            part_non_top += batch['nonTopRanges']
            count = Counter()
            for raw in batch['outcomes']:
                if raw.get('standardBody') is True:
                    continue
                wire = r.canonical(dict(group=raw['group'], input=raw['input'], kind=raw['kind'], name=raw['definition']))
                r.require(wire in indexed and indexed[wire]['batch']['category'] == raw['category'], 'batch row differs from selected row')
                count['outOfScope' if raw['category'] == 'unconverted' else raw['category']] += 1
            r.require(dict.fromkeys(batch['counts'], 0) | dict(count) == batch['counts'], 'batch counts differ from raw rows')
            batches[key[0]].update(count)
            totals['productionTerminals'] += 1
            totals['ordinaryDefinitions'] += len(corpus['definitions'])
            if corpus['externals']:
                r.require(terminal['result'] == {'ok': True} and row['lean']['status'] == 'accepted', 'external positive is not accepted')
                positives.append(dict(key=outcome['key'], declarations=corpus['externals'], part=part['id'],
                                      corpus=inventory[slot + '/exchange/corpus.json'], final=run['final']))
        r.require(not children and not original_runs, 'unjoined production child or strict proof run')
        non_top.append(dict(part=part['id'], surfaceBatch=part_non_top))
        for run in part['proofRuns']:
            basis = None
            for round_ in run['rounds']:
                if round_['queries'] is None:
                    continue
                document = get(round_['queries'])
                this_basis = document['basis']
                r.require(this_basis['key'] == dict(run['key'], kind='program', name=None)
                          and this_basis['entry'] == run['entry'] and this_basis['proofMultiplier'] == 10,
                          'query document source/entry/multiplier')
                if basis is not None:
                    r.require(r.canonical(this_basis) == basis, 'query basis changed across rounds')
                basis = r.canonical(this_basis)
                for query in document['queryRows']:
                    r.require(type(query['productionLimit']) is int and query['productionLimit'] > 0
                              and type(query['comparisonLimit']) is int and query['comparisonLimit'] > 0, 'query step limit type/value')
                    qkey = r.canonical(dict(input=run['key'], entry=run['entry'], path=query['path'], index=query['index'],
                                           candidate=query['candidate'], premises=query['premises'], goal=query['goal'], sorts=query['sorts'],
                                           productionLimit=query['productionLimit'], comparisonLimit=query['comparisonLimit']))
                    query_keys.add(qkey)
                    query_limits['queryRowsRead'] += 1
    r.require(observed_inputs == set(known), 'full surface input set differs')
    for group, values in batches.items():
        r.require(dict.fromkeys(roster['programReports']['surfaceCounts'][group], 0) | dict(values)
                  == roster['programReports']['surfaceCounts'][group], 'full batch counts differ from independent roster')
    for phase, counts in bins.items():
        got = dict.fromkeys(bucket.values(), 0) | dict(counts)
        r.require(got == result['productionLimit'][phase], 'production four-way classification differs')
    return dict(surface_inputs=len(observed_inputs), input_counts=dict(Counter(g for g, _ in observed_inputs)),
                totals=dict(totals), production={k: dict.fromkeys(bucket.values(), 0) | dict(v) for k, v in bins.items()},
                batch_counts={k: dict(v) for k, v in batches.items()}, c16_rejected_rows=len(c16), c16=c16,
                ordinary_external_positives=positives, ordinary_legacy_external_exclusions=dict(exclusions),
                non_top_by_surface_part=non_top, query_documents_read=dict(query_limits), unique_query_contexts=len(query_keys),
                surface_scope_production_exchange_batch_content_read=True,
                independent_inventory_owner_attribute_join=False, named_independent_interval_content_read=False)
