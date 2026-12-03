"""独立 inventory と交換の本体・所有者・属性・照会上限を内容で結ぶ。"""
from collections import Counter, defaultdict
import importlib.util
from pathlib import Path
import re

spec = importlib.util.spec_from_file_location('s10_independent_reader', Path(__file__).with_name('inspect.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def bodies(item):
    for definition in item['definitions']:
        scope = definition['scope']
        r.require(set(scope) in ({'inScope'}, {'accessor'}, {'outOfScope'}), 'ambiguous body scope')
        if 'accessor' in scope:
            continue
        display, separator, raw = definition['name'].rpartition(' (')
        r.require(separator and re.fullmatch(r'(?:fn|impl):[0-9]+\)', raw), 'body binding label')
        wire = raw[:-1]
        if 'outOfScope' in scope:
            if wire.startswith('fn:'):
                yield dict(definition=display, wire=wire, outside=scope['outOfScope']['elements'])
            continue
        surface = scope['inScope']['surface']
        impl, method = surface['implementation'], surface['method']
        if impl is not None and method is None:
            r.require(wire == impl and surface['effectiveProofSteps'] is None and surface['header']['proofSteps'] is None,
                      'superclass dictionary incorrectly has a body budget')
            continue
        yield dict(definition=display, wire=wire, owner=surface['package'], impl=impl, method=method,
                   value=surface['effectiveProofSteps'], attribute=surface['header']['proofSteps'])


def body_join(expected, item):
    wanted = r.indexed(expected, lambda x: (x['owner'], x['definition']), 'independent expected body')
    by_name = defaultdict(list)
    for key in wanted:
        by_name[key[1]].append(key)
    implementations = r.indexed(item['impls'], lambda x: x['name'], 'corpus implementation')
    signatures = r.indexed(item['classes'], lambda x: x['name'], 'corpus class')
    supers = {}
    for definition in item['definitions']:
        match = re.fullmatch(r'(.*) supers \((impl:[0-9]+)\)', definition['name'])
        if match:
            label, wire = match.groups()
            r.require(wire not in supers, 'duplicate superclass dictionary')
            supers[wire] = label, definition['scope'].get('inScope', {}).get('surface', {}).get('package')
    unused, seen, matched, outside = set(wanted), set(), {}, []
    class_bindings = {}
    for actual in bodies(item):
        wire = actual['wire']
        r.require(wire not in seen, 'duplicate observed body binding')
        seen.add(wire)
        if 'outside' in actual:
            candidates = [x for x in by_name[actual['definition']] if x in unused]
            r.require(len(candidates) == 1, 'out-of-scope body has no unique original declaration')
            unused.remove(candidates[0])
            outside.append(dict(wire=wire, expected=wanted[candidates[0]], elements=actual['outside']))
            continue
        key = actual['owner'], actual['definition']
        r.require(key in wanted and key in unused, 'unknown or repeated body owner/declaration')
        unused.remove(key)
        want = wanted[key]
        method = want['implementation'] is not None
        r.require(wire.startswith('fn:') and (actual['impl'] is not None, actual['method'] is not None) == (method, method),
                  'function/implementation body classification')
        if method:
            declaration = want['implementation']
            label = declaration['class'] + '[' + declaration['target'] + ']'
            r.require(supers.get(actual['impl']) in ((label, want['owner']), (label, None)), 'implementation superclass owner')
            implementation = implementations[actual['impl']]
            source_class = tuple(declaration['classModule']), declaration['classDeclaration']
            r.require(class_bindings.setdefault(implementation['cls'], source_class) == source_class
                      and actual['definition'] == label + '.' + want['symbol'], 'implementation class identity/method name')
            if implementation['cls'] in signatures:
                methods = [x['name'] for x in signatures[implementation['cls']]['methods']]
                position = declaration['classMethods'].index(want['symbol'])
                r.require(position < len(methods) and methods[position] == actual['method'], 'implementation method signature order')
        r.require(type(actual['value']) is int and 1 <= actual['value'] <= 2**64-1
                  and r.canonical(actual['value']) == r.canonical(want['expected']['value'])
                  and r.canonical(actual['attribute']) == r.canonical(want['attribute'])
                  and (actual['attribute'] is None or type(actual['attribute']) is int and 1 <= actual['attribute'] <= 2**64-1),
                  'effective body budget/attribute differs from independent declaration')
        matched[wire] = want
    r.require(not unused, 'missing original body declaration')
    return matched, outside


def query_paths(item, sidecar, catalog, matched):
    classes, order = {}, {}
    def add(row):
        names = [x['name'] for x in row['methods']]
        r.require(row['name'] not in classes and len(names) == len(set(names)), 'duplicate class/method')
        classes[row['name']] = names
        for name in names:
            order.setdefault(name, len(order))
    for row in item['classes']:
        add(row)
    class_alias, alias = {}, {}
    for ref in sidecar['standardRefs']:
        left, right = ref['keys']
        if ref['kind'] == 'class':
            class_alias[left] = right
        elif ref['kind'] == 'method':
            alias[left] = right
    for row in catalog['classes']:
        if row['name'] in class_alias.values():
            add(row)
    fixed_impls = {x['key']: x for x in catalog['implementations']}
    for row in sidecar['impls']:
        binding = row['bodyKeys']
        fixed = fixed_impls[binding['implementation']]
        r.require(binding['cls'] == fixed['cls'] and len(binding['methods']) == len(fixed['methods']), 'standard implementation identity')
        for (source, written), (name, target) in zip(binding['methods'], fixed['methods']):
            r.require(written == target and alias.get(source, name) == name, 'standard implementation method alias')
            alias[source] = name
    impls = {x['name']: (i, x) for i, x in enumerate(item['impls'])}
    paths, function_count = {}, 0
    for body in bodies(item):
        if 'outside' in body:
            continue
        if body['impl'] is None:
            path = 0, function_count
            function_count += 1
        else:
            position, impl = impls[body['impl']]
            cls = class_alias.get(impl['cls'], impl['cls'])
            method = alias.get(body['method'], body['method'])
            r.require(method in classes.get(cls, []), 'query method class owner')
            want = matched.get(body['wire'])
            if want is not None:
                r.require(classes[cls].index(method) == want['implementation']['classMethods'].index(want['symbol']),
                          'query method signature position')
            path = 1, position, 1, order[method]
        r.require(path not in paths, 'duplicate query body path')
        paths[path] = matched.get(body['wire'])
    return paths, (function_count, len(impls))


def check_query(query, paths, sizes):
    path = query['path']
    r.require(isinstance(path, list) and len(path) >= 4 and all(type(x) is int and 0 <= x < 2**32 for x in path)
              and path[0] in (0, 1) and path[2] == 1 and (path[0] == 0 or len(path) >= 5), 'invalid query body position')
    if path[1] >= sizes[path[0]]:
        return 'standard'
    key = tuple(path[:2 if path[0] == 0 else 4])
    want = paths.get(key)
    r.require(want is not None, 'query has no independent body owner')
    value = want['expected']['value']
    r.require(type(query['productionLimit']) is int and type(query['comparisonLimit']) is int
              and query['productionLimit'] == value and query['comparisonLimit'] == min(value*10, 2**64-1),
              'query does not inherit the independent user body budget')
    return 'user'


def capture(e, contract, plan):
    meta = e.doc('run/s10-expected/capture.json')
    r.require(meta['head'] == contract['candidate'] and meta['pilot'] is False, 'independent full capture identity')
    sources = {Path(x['path']).name: x['sha256'] for x in contract['candidate_sources']
               if x['path'].endswith(('/s10.py', '/inventory.rs'))}
    r.require(meta['tools'] == sources, 'independent capture implementation')
    for key in ('inventory', 'budget'):
        r.require(e.reference('run/s10-expected/' + meta[key]['path'], meta[key]), 'capture original reference')
    rows = [r.decode(x) for x in e.files['run/s10-expected/' + meta['inventory']['path']].read_bytes().splitlines()]
    wanted = {(x['group'], x['input']) for u in plan['units'] if u['stage'] == 'surface-all' for x in u['keys']}
    r.require(len(rows) == len(wanted) and {(x['group'], x['input']) for x in rows} == wanted, 'independent capture full input set')
    counts, inheritance = Counter(), Counter()
    for row in rows:
        r.indexed(row['bodies'], lambda b: (b['owner'], b['definition']), 'capture declaration')
        materials = {x['path']: x for x in row['sources']}
        for body in row['bodies']:
            if body['attribute'] is not None:
                expected = dict(source='function', value=body['attribute'])
            else:
                # 単一ファイルの入口には読まれた package 設定がなく、configs は空である。
                # inventory.rs が使う製品既定の継承を、設定がないことから独立に求める。
                expected = row['configs'].get(body['owner'], {}).get('limit',
                              dict(source='default', value=plan['config']['proofSteps']['value']))
            r.require(r.canonical(expected) == r.canonical(body['expected'])
                      and type(expected['value']) is int and 1 <= expected['value'] <= 2**64-1,
                      'independent attribute/package/default inheritance')
            declaration = body['declaration']
            source = materials.get(declaration['source'])
            bounded = (source is not None and type(declaration['start']) is int and type(declaration['end']) is int
                       and 0 <= declaration['start'] <= declaration['end'] <= source['bytes'])
            counts['declarationSourceBoundsRecorded' if bounded else 'declarationSourceBoundsNotResolved'] += 1
            inheritance[expected['source']] += 1
            counts['declarations'] += 1
            counts['implementationMethods' if body['implementation'] is not None else 'ordinaryFunctions'] += 1
        counts['rust:' + row['rust']['status']] += 1
    return dict(inputs=len(rows), input_counts=dict(Counter(x['group'] for x in rows)),
                counts=dict(counts), inherited_sources=dict(inheritance),
                all_declaration_owner_attribute_inheritance_expectations_read=True,
                joined_to_observed_bodies=False)


def whole_budget(e, contract, plan):
    spec = e.doc('run/s10-expected/budget.json')
    r.require((spec['group'], spec['input']) == ('golden', 'budget-whole-inner')
              and spec['rust']['status'] == 'accepted' and spec['original']['rust']['code'] == 'E0519',
              'whole-budget source versus accepted counterpart')
    materials = {x['path']: x for x in plan['artifacts']}
    source_paths = []
    for ref, name in [(spec['original']['sources'][0], 'budget-whole-inner.bnt'),
                      (spec['sources'][0], 'budget-whole-inner-counterpart.bnt')]:
        path = 'run/s10-expected/budget-source/' + name
        r.require(e.reference(path, ref) and e.reference(path, materials['whole-budget/source/' + name]), 'whole-budget source regeneration/full bundle SHA')
        source_paths.append(path)
    selection = next(x for x in e.doc('run/merged/results.json')['parts'] if x['id'] == 'budget-whole-inner-0000')
    prefix = 'run/merged/' + str(Path(selection['resultPath']).parent) + '/'
    part = e.doc('run/merged/' + selection['resultPath'])
    inventory = {x['path']: x for x in part['artifacts']}
    for name in ('corpus.json', 'surface.json'):
        r.require(e.reference(prefix + name, inventory[name]), 'whole-budget original artifact')
    original_name = 'run/merged/p1-scope-0000/data/desugar/whole-budget/at-entry/budget-whole-inner/named-programs-corpus.json'
    original_ref = materials['whole-budget/at-entry/budget-whole-inner/named-programs-corpus.json']
    r.require(e.reference(original_name, original_ref), 'whole-budget original corpus versus prepared bundle')
    position = spec['originalPosition']
    keys = []
    joined = []
    for name in (original_name, prefix + 'corpus.json'):
        doc = e.doc(name)
        r.require(doc['version'] == 21 and len(doc['inputs']) == 1, 'whole-budget corpus version/population')
        item = doc['inputs'][0]
        r.require((item['group'], item['name']) == ('golden', 'budget-whole-inner') and not item['excluded'], 'whole-budget corpus key/acceptance')
        matched, outside = body_join(spec['bodies'], item)
        r.require(not outside, 'whole-budget body unexpectedly outside')
        label = position['definition'].rsplit('.', 1)[-1]
        candidates = [x['name'].rsplit(' (', 1)[1][:-1] for x in item['definitions']
                      if x['name'].rsplit(' (', 1)[0].rsplit('.', 1)[-1] == label]
        r.require(len(candidates) == 1, 'whole-budget original definition not uniquely mapped')
        keys.append(candidates[0])
        joined.append(len(matched))
    r.require(keys[0] == keys[1], 'whole-budget original/part definition bindings differ')
    report = e.doc(prefix + 'surface.json')
    [verdict] = part['rows']
    [command] = part['commandExits']
    r.require(command['exit'] == dict(code=1, signal=None, timedOut=False)
              and verdict['comparison'] == 'expectedRejection' and verdict['reason'] == 'budgetExceeded'
              and report['result']['ok'] is False, 'whole-budget fixed rejection/actual exit')
    cover = report['result']['cover']
    r.require(cover['reason'] == 'budgetExceeded'
              and cover['key'] == dict(definition=keys[0], surfacePreorder=position['surfacePreorder']), 'whole-budget E0519 surfacePreorder')
    location = spec['original']['rust']['location']
    source = e.files[source_paths[0]].read_bytes()
    r.require(location['source'] == 'budget-whole-inner' and type(location['start']) is int and type(location['end']) is int
              and 0 <= location['start'] < location['end'] <= len(source), 'whole-budget Rust source range')
    source[:location['start']].decode()
    source[location['start']:location['end']].decode()
    observed = verdict['rust']['detail']
    r.require(observed['accepted'] is False and observed['limits'] is None and len(observed['diagnostics']) == 1
              and observed['diagnostics'][0]['code'] == 'Some(E0519)', 'whole-budget original Rust diagnostic')
    lean_runs = [x for x in report['scopeRuns'] if x['key'] == dict(definition=keys[0], surfacePreorder=0)]
    rust_runs = [x for x in observed['budget'] if x['defaultLimits'] is True]
    r.require(len(lean_runs) == len(rust_runs) == 1 and len(rust_runs[0]['scopeRuns']) == 1
              and all(r.canonical(lean_runs[0][mode]) == r.canonical(rust_runs[0]['scopeRuns'][0][mode]) for mode in ('legacy', 'at')),
              'whole-budget legacy/At scopeRuns differ')
    return dict(original_code='E0519', rust_location=location, original_definition=position['definition'],
                head_preorder=position['headPreorder'], surface_preorder=position['surfacePreorder'],
                lean_key=cover['key'], source_range_utf8_valid=True, source_excerpt=source[location['start']:location['end']].decode(),
                matched_bodies=dict(bundle=joined[0], part=joined[1]), scope_runs=lean_runs,
                actual_exit=command['exit'], fixed_expected_rejection=True)


def audit(e, contract, plan, roster, catalog, label=None):
    """独立期待と全原S10結果を読み、実交換がある入力は元交換まで戻る。"""
    import hashlib
    from collections import OrderedDict
    from proof_content import exchanges
    from proof_content import identity as query_identity
    meta = e.doc('run/s10-expected/capture.json')
    expected = r.indexed([r.decode(x) for x in e.files['run/s10-expected/' + meta['inventory']['path']].read_bytes().splitlines()],
                         lambda x: (x['group'], x['input']), 'S10 independent input')
    prefix = 'run/s10-audit' + ('-' + label if label else '') + '/'
    observed = r.indexed([r.decode(x) for x in e.files[prefix + 'p1-acceptance.jsonl'].read_bytes().splitlines()],
                         lambda x: (x['key']['group'], x['key']['input']), 'S10 result input')
    summary = e.doc(prefix + 's10-summary.json')
    counts, context_counts, scopes = Counter(), Counter(), Counter()
    inputs, journal, bundle_observation_only = set(), [], []
    def check_details(details, spec):
        want = {(x['owner'], x['definition']): x for x in spec['bodies']}
        used = set()
        for detail in details:
            if 'observed' in detail:
                actual, declared = detail['observed'], detail['expected']
                key = actual['owner'], actual['definition']
                r.require(key in want and key not in used and r.canonical(declared) == r.canonical(want[key]), 'S10 body observation declaration/owner')
                r.require(type(actual['value']) is int and r.canonical(actual['value']) == r.canonical(declared['expected']['value'])
                          and r.canonical(actual['attribute']) == r.canonical(declared['attribute']), 'S10 body observation budget/attribute')
            else:
                key = detail['owner'], detail['outOfScope']['definition']
                r.require(key in want and key not in used and detail['expectedDeclaration'] == want[key]['declaration'], 'S10 outside original declaration')
            used.add(key)
        r.require(used == set(want), 'S10 body observation omitted a declaration')
    for key, spec in expected.items():
        row = observed[key]
        r.require(row['afterHead'] == contract['candidate'] and row['beforeHead'] is None and row['before'] is None,
                  'S10 uses another candidate or an old observation')
        r.require(r.canonical(row['rust']) == r.canonical(spec['rust'])
                  and row['fixtureSha256'] == hashlib.sha256(r.canonical(spec['sources']).encode()).hexdigest(), 'S10 input source/Rust observation differs')
        check_details(row['bundleBodies'], spec)
        counts['sourceDeclarations'] += len(spec['bodies'])
        counts['bundleBodies'] += sum('observed' in x for x in row['bundleBodies'])
        counts['withoutBudgetInCorpus'] += sum('outOfScope' in x for x in row['bundleBodies'])
        counts[spec['rust']['status']] += 1
    result = e.doc('run/merged/results.json')
    for selection in result['parts']:
        part_path = 'run/merged/' + selection['resultPath']
        part = e.doc(part_path)
        if part['stage'] != 'surface-all':
            continue
        root = str(Path(part_path).parent) + '/'
        inventory = {x['path']: x for x in part['artifacts']}
        cache = OrderedDict()
        def get(ref_or_name):
            ref = inventory[ref_or_name] if isinstance(ref_or_name, str) else ref_or_name
            r.require(r.canonical(inventory[ref['path']]) == r.canonical(ref) and e.reference(root + ref['path'], ref), 'S10 original content reference')
            if ref['sha256'] not in cache:
                cache[ref['sha256']] = e.doc(root + ref['path'])
                if len(cache) > 8:
                    cache.popitem(last=False)
            cache.move_to_end(ref['sha256'])
            return cache[ref['sha256']]
        surface = get('surface-report.json')
        runs = defaultdict(list)
        for run in part['proofRuns']:
            runs[run['key']['group'], run['key']['input']].append(run)
        for position, outcome in enumerate(surface['inputs']):
            key = outcome['key']['group'], outcome['key']['input']
            r.require(key not in inputs and key in expected, 'S10 unknown/duplicate actual input')
            inputs.add(key)
            row, spec = observed[key], expected[key]
            r.require(row['part'] == part['id'] and r.canonical(row['scope']) == r.canonical(outcome), 'S10 input/part/scope assignment')
            if outcome['rustExcluded'] or outcome['outsideNames']:
                r.require(key not in runs and row['lean']['status'] in ('notRun', 'outOfScope')
                          and row['lean']['production'] is None, 'S10 unassigned input terminal')
                counts[row['lean']['status']] += 1
                if spec['bodies']:
                    bundle_observation_only.append(dict(key=outcome['key'], declarations=len(spec['bodies']),
                                                       source='original S10 bundleBodies; no worker exchange assigned by fixed catalogue'))
                continue
            slot = 'input-' + str(position).zfill(4)
            corpus = get(slot + '/exchange/corpus.json')['inputs'][0]
            sidecar = get(slot + '/exchange/stdlib.json')['inputs'][0]
            matched, outside = body_join(spec['bodies'], corpus)
            counts['surfaceBodies'] += len(matched)
            check_details(row['surfaceBodies'], spec)
            body_paths, sizes = query_paths(corpus, sidecar, catalog, matched)
            used_body_paths = set()
            limits = []
            above = 0
            for run in runs.pop(key):
                final = get(run['final'])
                tag = r.canonical(run['entry'])
                exchange = exchanges(final, run['key'], run['entry'])[tag]
                basis = exchange['basis']
                context_seen = set()
                def query(value):
                    identity = query_identity(value)
                    if identity not in context_seen:
                        mode = check_query(value, body_paths, sizes)
                        context_seen.add(identity)
                        context_counts[mode] += 1
                        if mode == 'user':
                            p = value['path']
                            used_body_paths.add(tuple(p[:2 if p[0] == 0 else 4]))
                    return check_query(value, body_paths, sizes)
                for round_ in run['rounds']:
                    if round_['queries'] is not None:
                        document = get(round_['queries'])
                        r.require(r.canonical(document['basis']) == r.canonical(basis), 'S10 query basis differs from final')
                        for value in document['queryRows']:
                            mode = query(value)
                            limits.append(dict(entry=run['entry'], round=round_['round'], path=value['path'], index=value['index'],
                                candidate=value['candidate'], productionLimit=value['productionLimit'], comparisonLimit=value['comparisonLimit'],
                                body=mode, priority=next((value[x] for x in ('priority', 'rank') if x in value), None),
                                aboveProductionLimit=None, usedOperations=None, responseStatus=None))
                    recheck = exchanges(get(round_['recheck']), run['key'], run['entry'])[tag]
                    r.require(r.canonical(recheck['basis']) == r.canonical(basis), 'S10 recheck basis differs')
                    for field in ('responses', 'aboveProductionLimit', 'comparisonLimitExceeded', 'notProved', 'unanswered', 'rejectedCertificates'):
                        for response in recheck.get(field, []):
                            if not isinstance(response, dict) or 'query' not in response:
                                continue
                            value = response['query']
                            mode = query(value)
                            used = response.get('usedOperations')
                            limits.append(dict(entry=run['entry'], round=response.get('round', round_['round']),
                                path=value['path'], index=value['index'], candidate=value['candidate'], body=mode,
                                priority=response.get('priority', value.get('priority')), productionLimit=value['productionLimit'],
                                comparisonLimit=value['comparisonLimit'], aboveProductionLimit=None if used is None else used > value['productionLimit'],
                                usedOperations=used, responseStatus=response.get('status')))
                above += run['assessment']['aboveProductionLimit']
            r.require(r.canonical(limits) == r.canonical(row['lean']['limits']), 'S10 reported all query limits differ from originals')
            r.require(row['lean']['status'] == 'accepted' and row['lean']['proofStatus'] == 'complete'
                      and row['lean']['aboveProductionQueries'] == above, 'S10 final acceptance/proof/above count')
            counts['productionTerminals'] += 1
            counts['aboveProductionInputs'] += bool(above)
            counts['aboveProductionQueries'] += above
            counts['matchedBodiesWithoutQueries'] += sum(value is not None and path not in used_body_paths for path, value in body_paths.items())
            journal.append(dict(key=outcome['key'], bodies=len(matched), outside=len(outside), queries=len(limits), above=above))
        r.require(not runs, 'S10 unjoined proof entries')
    r.require(inputs == set(expected), 'S10 full current input population')
    for field in ('sourceDeclarations', 'bundleBodies', 'withoutBudgetInCorpus', 'accepted', 'rejected', 'preparationFailed',
                  'surfaceBodies', 'productionTerminals', 'aboveProductionInputs', 'aboveProductionQueries', 'notRun', 'outOfScope'):
        r.require(counts[field] == summary['counts'].get(field, 0), 'S10 original content count differs: ' + field)
    for mode, value in context_counts.items():
        r.require(value == summary['counts']['queries:' + mode], 'S10 distinct query context count differs')
    budget = whole_budget(e, contract, plan)
    return dict(inputs=len(expected), result_inputs=len(observed), counts=dict(counts), query_contexts=dict(context_counts),
                per_input_journal_sha256=hashlib.sha256(r.canonical(journal).encode()).hexdigest(),
                fixed_unassigned_inputs_with_bodies=bundle_observation_only,
                unassigned_bundle_body_observation_source='original S10 result; no unassigned worker corpus fabricated',
                assigned_input_body_owner_attribute_and_all_query_limits_rejoined=True, whole_budget=budget,
                formal_acceptance=False)
