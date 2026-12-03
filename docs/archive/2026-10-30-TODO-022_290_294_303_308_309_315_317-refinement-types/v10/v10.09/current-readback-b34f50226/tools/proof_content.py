"""現在側の proof 終端を原内容から読む純粋な補助関数。"""
from collections import Counter, OrderedDict
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location('current_proof_reader', Path(__file__).with_name('inspect.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def identity(query):
    return (tuple(query['path']), query['index'], r.canonical(query['candidate']),
            r.canonical({k: query[k] for k in ('premises', 'goal', 'sorts', 'productionLimit', 'comparisonLimit')}))


def exchanges(document, key, entry):
    if entry == dict(mode='program', target=None, variant='original'):
        r.require((document['group'], document['input']) == (key['group'], key['input'])
                  and document['definition'] is None, 'strict final belongs to another input/definition')
        return {r.canonical(entry): document['proofExchange']}
    r.require(type(document['version']) is int and document['version'] == 2
              and document['inputKeys'] == [key] and len(document['inputOutcomes']) == 1
              and document['inputOutcomes'][0]['status'] == 'checked'
              and document['preparationErrors'] == [] and document['tailMatchAgrees'] is True,
              'batch final input/version/preparation')
    found = {}
    for row in document['outcomes']:
        if 'proofExchange' in row:
            exchange = row['proofExchange']
            tag = r.canonical(exchange['basis']['entry'])
            r.require(tag not in found, 'duplicate final batch entry')
            found[tag] = exchange
    return found


def inspect(part, get):
    """get(ref) は原 part 目録の bytes/SHA を照合して JSON を返す。"""
    cache = OrderedDict()
    totals = Counter()
    final_objects = set()
    entry_keys = set()
    above_inputs = set()
    inventory = {x['path']: x for x in part['artifacts']}
    for run in part['proofRuns']:
        key, entry, final = run['key'], run['entry'], run['final']
        tag = r.canonical(entry)
        logical = r.canonical(key), tag
        r.require(logical not in entry_keys, 'duplicate proof logical entry')
        entry_keys.add(logical)
        raw_tag = final['path'], final['sha256']
        cache_tag = raw_tag + (entry == dict(mode='program', target=None, variant='original'),)
        if cache_tag not in cache:
            document = get(final)
            cache[cache_tag] = exchanges(document, key, entry)
            if len(cache) > 4:
                cache.popitem(last=False)
        cache.move_to_end(cache_tag)
        exchange = cache[cache_tag][tag]
        basis = exchange['basis']
        r.require(r.canonical(basis['key']) == r.canonical(dict(key, kind='program', name=None))
                  and r.canonical(basis['entry']) == tag and type(basis['proofMultiplier']) is int
                  and basis['proofMultiplier'] == 10, 'proof basis input/entry/multiplier differs')
        prefix = final['path'].split('/')[0]
        for role in ('corpus', 'builtins', 'stdlib'):
            name = prefix + '/exchange/' + role + '.json'
            if name in inventory:
                r.require(basis[role + 'Sha256'] == inventory[name]['sha256'], 'proof basis exchange SHA differs')
        counts = {}
        responses = exchange.get('responses', [])
        for status in ('used', 'unused', 'undetermined'):
            counts[status] = len({identity(x['query']) for x in responses if x['status'] == status})
        counts['rejectedCertificates'] = len({identity(x['query']) for x in exchange.get('rejectedCertificates', [])})
        counted_above = {identity(x['query']) for x in [*exchange.get('aboveProductionLimit', []), *responses]
                         if x.get('usedOperations') is not None and x['usedOperations'] > x['query']['productionLimit']}
        counts['aboveProductionLimit'] = len(counted_above)
        for field, value in counts.items():
            r.require(type(run['assessment'][field]) is int and run['assessment'][field] == value,
                      'final proof assessment differs from raw ' + field)
        if counted_above:
            above_inputs.add(r.canonical(key))
        for response in responses:
            query = response['query']
            r.require(type(query['productionLimit']) is int and query['productionLimit'] > 0
                      and type(query['comparisonLimit']) is int and query['comparisonLimit'] > 0,
                      'invalid query limits')
        totals.update(counts)
        totals['runs'] += 1
        final_objects.add(raw_tag)
    return dict(runs=totals['runs'], unique_final_report_objects=len(final_objects),
                counts=dict(totals), above_input_keys=[r.decode(x) for x in sorted(above_inputs)],
                full_query_body_owner_join=False)
