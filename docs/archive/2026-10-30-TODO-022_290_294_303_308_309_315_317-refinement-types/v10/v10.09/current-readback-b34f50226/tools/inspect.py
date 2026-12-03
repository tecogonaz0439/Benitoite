#!/usr/bin/env python3
"""受領済み C3 原票だけを読む。正式段・製品・通信・Git を起動しない。"""
import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import re

HERE = Path(__file__).resolve().parent
FIELDS = ('id', 'stage', 'first', 'last', 'keys', 'rowKeys', 'expected')
COUNTS = ('accepted', 'rejected', 'matched', 'mismatched', 'knownNarrower',
          'expectedRejection', 'notComparable', 'excluded', 'notReached', 'preparationFailed')


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False)


def pairs(values):
    result = dict(values)
    require(len(result) == len(values), 'duplicate JSON member')
    return result


def decode(data):
    return json.loads(data, object_pairs_hook=pairs,
                      parse_constant=lambda v: (_ for _ in ()).throw(ValueError('nonfinite JSON: ' + v)))


def read(path):
    return decode(path.read_bytes())


def regular(root, name):
    rel = PurePosixPath(name)
    require(not rel.is_absolute() and str(rel) == name and '..' not in rel.parts, 'unsafe relative path')
    path = root / name
    require(path.is_file() and path.resolve() == path, 'missing or symlink: ' + name)
    return path


def indexed(rows, key, label):
    out = {key(row): row for row in rows}
    require(len(out) == len(rows), 'duplicate ' + label)
    return out


def is_build(stage):
    return stage.startswith('build-') or stage in ('lean-build', 'proof-rust-build')


def exit_ok(value):
    require(type(value['code']) is int and value['code'] == 0
            and value['signal'] is None and value['timedOut'] is False, 'part did not succeed')


def baseline():
    contract = read(HERE / 'contract.json')
    values = {}
    for item in contract['baseline']:
        packed = regular(HERE, item['path']).read_bytes()
        require(len(packed) == item['compressed_bytes'] and sha(packed) == item['compressed_sha256'],
                'baseline gzip fingerprint')
        raw = gzip.decompress(packed)
        require(len(raw) == item['bytes'] and sha(raw) == item['sha256'], 'baseline original fingerprint')
        values[Path(item['path']).name.removesuffix('.gz')] = raw
    return contract, values


class Evidence:
    def __init__(self, directories, contract):
        self.files = {}
        self.phases = {}
        self.origins = {}
        self.requests = {}
        self.refs_checked = 0
        self.hash_read_operations = 0
        for directory in directories:
            directory = directory.absolute()
            manifest = read(regular(directory, 'manifest.json'))
            intake = read(regular(directory, 'intake.json'))
            require(intake['transport_validated'] is True and intake['raw_bytes_unchanged'] is True,
                    'unvalidated transport')
            require(manifest['fixture_mode'] is False, 'fixture is not C3 evidence')
            for name, field in [('candidate', 'candidate'), ('candidate_tree', 'tree'),
                                ('run', 'run'), ('plan_sha256', 'plan_sha256'),
                                ('worker_decision_sha256', 'worker_decision_sha256')]:
                require(manifest[name] == contract[field], 'intake identity: ' + name)
            phase = (manifest['phase'], manifest['label'], manifest['node'])
            require(phase not in self.phases, 'duplicate phase/label/node')
            self.phases[phase] = manifest
            entries = indexed(manifest['files'], lambda x: x['path'], 'intake member')
            require(len(entries) == manifest['file_count'], 'intake file count')
            require(sum(x['bytes'] for x in entries.values()) == manifest['file_bytes'], 'intake bytes')
            for name, item in entries.items():
                p = regular(directory / 'files', name)
                raw = p.read_bytes()
                self.hash_read_operations += 1
                require((len(raw), sha(raw)) == (item['bytes'], item['sha256']), 'raw intake fingerprint: ' + name)
                if name in self.files:
                    require(self.origins[name]['sha256'] == item['sha256'], 'changed shared phase evidence: ' + name)
                self.files[name] = p
                self.origins[name] = dict(bytes=item['bytes'], sha256=item['sha256'])
            stamp = self.doc('run/' + manifest['phase_receipt'])
            require(stamp['candidate_commit'] == contract['candidate'] and stamp['candidate_tree'] == contract['tree']
                    and stamp['run'] == contract['run'] and stamp['node'] == manifest['node'], 'phase raw receipt identity')
            require(stamp['state'] == 'finished' and type(stamp['exit']) is int
                    and stamp['exit'] == manifest['phase_exit'], 'phase raw receipt state/exit')
            for stage in manifest['stages']:
                raw = self.doc('run/logs/' + manifest['node'] + '/' + stage['id'] + '/status.json')
                require(raw['state'] == stage['state'] and canonical(raw['exit']) == canonical(stage['exit']),
                        'phase raw stage state/exit')
            require(self.origins['run/worker-decision.json']['sha256'] == contract['worker_decision_sha256'],
                    'worker decision fingerprint')
            ticket = self.doc('run/worker-decision.json')
            require(ticket['retryPolicy'] == contract['retry_policy'], 'worker retry policy')
            plan_name = ('pack-' + manifest['node'] + '/execution-plan.json') if manifest['phase'] == 'node-logs' else 'prep/execution-plan.json'
            for field, filename in [('planSha256', plan_name),
                                    ('bodyLimitsSha256', 'body-limits.json'), ('partsSha256', 'parts.tsv'),
                                    ('scriptSha256', 'scripts.tree.json'), ('stage08ReceiptSha256', 'stage08-receipt.json')]:
                require(self.origins['run/' + filename]['sha256'] == ticket[field], 'frozen input changed: ' + filename)

    def doc(self, name):
        require(name in self.files, 'required metadata not collected: ' + name)
        return read(self.files[name])

    def reference(self, name, ref, owner=None, reason=None):
        # 不足する原実体を成功に変えない。再採取要求には原目録の指紋を使う。
        if name in self.files:
            observed = self.origins[name]
            require(observed == {k: ref[k] for k in ('bytes', 'sha256')}, 'referenced raw fingerprint: ' + name)
            self.refs_checked += 1
            return True
        if owner is not None:
            machine, part, relative = owner
            key = machine, part, relative
            record = dict(side='c3', machine=machine, part=part, path=relative,
                          bytes=ref['bytes'], sha256=ref['sha256'], reasons=[])
            prior = self.requests.setdefault(key, record)
            require((prior['bytes'], prior['sha256']) == (ref['bytes'], ref['sha256']), 'conflicting raw reference')
            if reason not in prior['reasons']:
                prior['reasons'].append(reason)
        return False

    def add_selected(self, directory):
        directory = directory.absolute()
        raw = regular(directory, 'request.json').read_bytes()
        request = decode(raw)
        receipt = read(regular(directory, 'receipt.json'))
        require(receipt['requestSha256'] == sha(raw), 'selected request SHA')
        require(request['resultsSha256']['c3'] == self.origins['run/merged/results.json']['sha256'],
                'selected request refers to another result')
        result = self.doc('run/merged/results.json')
        selected = indexed(result['parts'], lambda x: (x['machine'], x['id']), 'selected part')
        objects = {}
        current_owner, inventory = None, None
        for item in request['files']:
            require(item['side'] == 'c3', 'not current-side supplemental object')
            owner = item['machine'], item['part']
            selection = selected[owner]
            part_path = 'run/merged/' + selection['resultPath']
            if owner != current_owner:
                part = self.doc(part_path)
                inventory = indexed(part['artifacts'], lambda x: x['path'], 'supplemental owner inventory')
                current_owner = owner
            require(canonical(inventory[item['path']]) == canonical({k: item[k] for k in ('path', 'bytes', 'sha256')}),
                    'selected supplemental object not in original owner inventory')
            path = regular(directory, 'objects/' + item['sha256'])
            if item['sha256'] not in objects:
                data = path.read_bytes()
                self.hash_read_operations += 1
                require(len(data) == item['bytes'] and sha(data) == item['sha256'], 'supplemental original bytes/SHA')
                objects[item['sha256']] = item['bytes']
            name = str(PurePosixPath(part_path).parent / item['path'])
            expected = {k: item[k] for k in ('bytes', 'sha256')}
            require(name not in self.origins or self.origins[name] == expected, 'changed supplemental original')
            self.files[name] = path
            self.origins[name] = expected
        require(receipt['objects'] == len(objects) and receipt['references'] == len(request['files'])
                and receipt['uniqueBytes'] == sum(objects.values()), 'selected receipt population')
        return dict(references=len(request['files']), objects=len(objects), original_bytes=sum(objects.values()),
                    request_sha256=sha(raw))


def rows_check(unit, part):
    for field in FIELDS:
        require(canonical(part[field]) == canonical(unit[field]), 'part differs from plan: ' + field)
    actual = indexed(part['rows'], lambda r: canonical(r['key']), 'row')
    require(set(actual) == {canonical(k) for k in unit['rowKeys']}, 'row key set differs from plan')
    expected = indexed(unit['expected'], lambda r: canonical(r['key']), 'expected row')
    differences = set()
    counts = dict.fromkeys(COUNTS, 0)
    inventory = indexed(part['artifacts'], lambda r: r['path'], 'part artifact')
    for key, row in actual.items():
        comparison = row['comparison']
        require(comparison in COUNTS[2:-1] and comparison not in ('mismatched', 'notReached'), 'failed row')
        rust, lean = (row[side]['status'] for side in ('rust', 'lean'))
        proof = row.get('proof')
        require(proof is None or (proof['status'] == 'complete' and proof['reason'] is None
                                 and proof['p1Candidate'] is False), 'incomplete proof')
        require(not (row['key']['kind'] == 'program' and (rust, lean) == ('accepted', 'rejected')), 'P1 violation')
        require('preparationFailed' not in (rust, lean), 'preparation failure')
        counts[comparison] += 1
        if rust == lean and rust in ('accepted', 'rejected'):
            counts[rust] += 1
        require(row['witnesses'] and set(row['witnesses']) <= inventory.keys(), 'missing registered witness')
        if comparison == 'matched':
            require(rust == lean and rust in ('accepted', 'rejected') and row['reason'] is None, 'false matched')
            for field in ('code', 'location'):
                require(canonical(row['rust'][field]) == canonical(row['lean'][field]), 'diagnostic mismatch')
            batch = row['batch']
            require(batch is None or (batch['category'] not in ('unconverted', 'outOfScope', 'lazyRestriction')
                                      and batch['check']['status'] == lean), 'false matched batch')
        else:
            require(key in expected, 'unapproved difference')
            fixed = expected[key]
            differences.add(key)
            for field in ('comparison', 'batch', 'reason'):
                require(canonical(row[field]) == canonical(fixed[field]), 'fixed row differs: ' + field)
            for side in ('rust', 'lean'):
                require(canonical({k: row[side][k] for k in fixed[side]}) == canonical(fixed[side]),
                        'fixed judgment differs')
    require(differences == set(expected), 'fixed difference not observed')
    require(canonical(counts) == canonical(part['counts']), 'row count mismatch')
    return counts


def plan_materials(plan):
    # formal_plan._stage_destination の区分をデータ名から独立に適用する。
    def area(name):
        if name.startswith('coverage-source/'):
            return 'coverage'
        if name.startswith('interval/'):
            return 'interval'
        return 'desugar'
    out = {k: [] for k in ('desugar', 'coverage', 'interval')}
    for ref in plan['artifacts']:
        out[area(ref['path'])].append(dict(ref, path='bundle/' + ref['path']))
    return out


def close_check(e, c, plan, allocation):
    final_commands = {}
    for phase, options in [('merge', ('--plan', '--input', '--results', '--output')),
                           ('verify', ('--plan', '--output'))]:
        status = e.doc('run/logs/mpgz690edgew/' + phase + '/status.json')
        argv = status['command']
        require(status['state'] == 'finished' and type(status['exit']) is int and status['exit'] == 0,
                'final stage did not finish zero')
        require(len(argv) == 4 + 2 * len(options) and Path(argv[1]).name == 'check-formal.sh'
                and argv[2] == phase and tuple(argv[3:-1:2]) == options and argv[-1] == '--final',
                'actual final command differs')
        require(argv[4].endswith('/' + c['run'] + '/prep/execution-plan.json')
                and argv[-2].endswith('/' + c['run'] + '/merged'), 'final actual input/output run')
        final_commands[phase] = argv
    require(final_commands['merge'][4] == final_commands['verify'][4]
            and final_commands['merge'][-2] == final_commands['verify'][-2], 'merge/verify actual paths differ')
    r = e.doc('run/merged/results.json')
    require(r['head'] == c['candidate'] and r['planSha256'] == c['plan_sha256'], 'merged identity')
    require(r['judgment']['reused'] == [] and 'reuse' not in r, 'reused result')
    require(not r['failed'] and not r['notReached'], 'failed or unreached part')
    require(e.doc('run/retry-ledger.json') == {}, 'retry none ledger is nonempty')
    require(e.doc('run/merged/execution-plan.json') == plan, 'merged plan differs')
    units = indexed(plan['units'], lambda u: u['id'], 'plan unit')
    want = {(a['machine'], k) for k, a in allocation['comparisons'].items()}
    want |= {(a['machine'], a['id']) for a in allocation['builds']}
    seen = set()
    totals = Counter(dict.fromkeys(COUNTS, 0))
    records = []
    proof_totals = Counter()
    final_refs = set()
    tool_fingerprints = {}
    final_content = []
    for selection in r['parts']:
        node, identifier = selection['machine'], selection['id']
        key = node, identifier
        require(key not in seen and key in want, 'duplicate/unknown selected machine/part')
        seen.add(key)
        unit = units[identifier]
        expected_path = ('machines/' + node + '/' if is_build(unit['stage']) else '') + identifier + '/part.json'
        require(selection['resultPath'] == expected_path, 'selected part placement')
        path = 'run/merged/' + expected_path
        require(path in e.files and e.origins[path]['sha256'] == selection['sha256'], 'selected part SHA')
        attempts = selection['attempts']
        require(len(attempts) == 1, 'retry none has multiple or absent attempts')
        attempt = attempts[0]
        require(attempt['outcome'] == 'passed' and attempt['rerunOf'] is None
                and attempt['path'] == expected_path and attempt['sha256'] == selection['sha256'], 'first/adopted attempt chain')
        require(e.reference('run/merged/' + attempt['path'], attempt), 'missing first attempt')
        part = e.doc(path)
        require(part['planSha256'] == c['plan_sha256'] and part['environment']['worker'] == node
                and part['environment']['head'] == c['candidate'], 'part identity')
        require(canonical(part['environment']['leanArgs']) == canonical(plan['config']['leanArgs']), 'machine Lean arguments differ')
        for tool in part['toolArtifacts']:
            tool_key = node, tool['name']
            fingerprint = (tool['version'], tool['sha256'])
            require(tool_fingerprints.setdefault(tool_key, fingerprint) == fingerprint,
                    'same-machine executable differs from machine build')
        exit_ok(part['exit'])
        totals.update(rows_check(unit, part))
        root = str(PurePosixPath(path).parent)
        artifacts = indexed(part['artifacts'], lambda x: x['path'], 'part artifact')
        for ref in artifacts.values():
            require(ref['path'] not in ('reuse.json', 'reuse-manifest.json', 'adoption.json'), 'reuse artifact')
        for run in part.get('proofRuns', []):
            assessment = run['assessment']
            require(assessment['status'] == 'complete' and assessment['reason'] is None
                    and assessment['p1Candidate'] is False and assessment['rejectedCertificates'] == 0,
                    'incomplete proof assessment')
            proof_totals['runs'] += 1
            for field in ('needed', 'proved', 'used', 'unused', 'undetermined', 'unresolved',
                          'aboveProductionLimit', 'comparisonLimitExceeded'):
                proof_totals[field] += assessment.get(field, 0)
            ref = run['final']
            require(canonical(artifacts[ref['path']]) == canonical(ref), 'unregistered final proof')
            final_refs.add((root + '/' + ref['path'], ref['sha256']))
            e.reference(root + '/' + ref['path'], ref, (node, identifier, ref['path']), 'all final proof reports')
            # 正式 S10 が読む照会の上限と再検査の原報告を、全 run から列挙する。
            # 応答器の全 stdout や証明書群を無条件に回収する要求にはしない。
            for round_ in run['rounds']:
                for field in ('queries', 'recheck'):
                    ref = round_[field]
                    if ref is not None:
                        require(canonical(artifacts[ref['path']]) == canonical(ref), 'unregistered proof round')
                        e.reference(root + '/' + ref['path'], ref, (node, identifier, ref['path']),
                                    'S10 all query limits/recheck reports')
        # 本文の独立再読に必要な原実体。原目録に載るものだけを要求する。
        for name, ref in artifacts.items():
            needed = (name == 'surface-report.json' or name.endswith(('/scope.json', '/production.json'))
                      or re.fullmatch(r'input-\d+/(?:exchange/(?:corpus|builtins|stdlib)\.json|program/report-0\.json)', name)
                      or re.fullmatch(r'input-\d+/batch/report-\d+\.json', name)
                      or name.startswith('data/desugar/') and name.endswith('-report.json')
                      or 'manifest-interval/' in name and name.endswith(('interval-summary.json', 'interval-material.json', 'interval-observations.json')))
            if needed:
                e.reference(root + '/' + name, ref, (node, identifier, name), 'report/S10 independent content')
        if part.get('proofRuns') and all(root + '/' + x['final']['path'] in e.files for x in part['proofRuns']):
            # 全終端は採取器の最初の束に含まれる。内容の集計を part の数値だけに委ねない。
            from proof_content import inspect as proof_inspect
            def get(ref):
                require(canonical(artifacts[ref['path']]) == canonical(ref), 'final not in part inventory')
                require(e.reference(root + '/' + ref['path'], ref), 'final raw report missing')
                return e.doc(root + '/' + ref['path'])
            final_content.append(dict(machine=node, part=identifier, **proof_inspect(part, get)))
        records.append(dict(machine=node, id=identifier, stage=unit['stage'], rows=len(part['rows']),
                            attempts=1, sha256=selection['sha256'], leanArgs=part['environment']['leanArgs'],
                            leanToolchain=part['environment']['leanToolchain'],
                            memoryLimitBytes=part['environment']['memoryLimitBytes'],
                            peakRssBytes=part['environment']['peakRssBytes']))
        if unit['stage'] == 'named-final':
            command = part['commandExits'][0]
            artifact = command['artifact']
            require(e.reference(root + '/' + artifact['path'], artifact, (node, identifier, artifact['path']),
                                'named-final original counts'), 'named-final original log missing')
            text = e.files[root + '/' + artifact['path']].read_text()
            matches = re.findall(r'^named programs: (\d+) inputs, (\d+) definitions, (\d+) coverage entries agree$', text, re.M)
            require(matches == [tuple(str(c['named_final'][k]) for k in ('inputs', 'definitions', 'coverage'))],
                    'named-final original counts differ from candidate roster')
    require(seen == want, 'missing selected comparison/build')
    require(canonical(dict(totals)) == canonical(r['counts']), 'merged count mismatch')
    refs = plan_materials(plan)
    for ref in r['artifacts']:
        tail = ref['path'].partition('/data/')[2]
        area = tail.partition('/')[0]
        refs[area if area in ('coverage', 'interval') else 'desugar'].append(ref)
    manifests = []
    for area, artifacts in refs.items():
        observed = e.doc('run/merged/manifests/' + area + '.json')
        want_manifest = dict(version=1, root=area, planSha256=c['plan_sha256'], artifacts=artifacts)
        require(canonical(observed) == canonical(want_manifest), 'root manifest contents: ' + area)
        present = sum(e.reference('run/merged/' + a['path'], a) for a in artifacts)
        manifests.append(dict(root=area, references=len(artifacts), locally_present=present,
                              all_bytes_rehashed=present == len(artifacts)))
    return dict(selected=len(records), comparisons=sum(not is_build(x['stage']) for x in records),
                machine_builds=sum(is_build(x['stage']) for x in records), counts=dict(totals),
                attempts=len(records), failed_attempts=0, parts=records, proof_assessment_totals=dict(proof_totals),
                unique_final_reports=len(final_refs), manifests=manifests,
                same_machine_tool_fingerprints_checked=len(tool_fingerprints),
                raw_final_proof_content=final_content,
                content_readback_complete=False)


def report_check(e, c, label):
    prefix = 'run/summary' + ('-' + label if label else '') + '/'
    s = e.doc(prefix + 'summary.json')
    require(s['planSha256'] == c['plan_sha256'], 'summary plan')
    require(s['parts'] == dict(planned=c['comparison_parts'], selected=c['comparison_parts'],
                              withBuilds=c['selected_parts'], buildPairs=c['machine_build_parts'],
                              usedBuildPairs=c['machine_build_parts']), 'summary selection counts')
    require(s['namedFinal'] == c['named_final'] and s['surfaceBatchCounts'] == c['surface_batch_counts'],
            'named/batch counts differ from independent roster')
    require(s['failedAttempts'] == [], 'retry none summary')
    require(all(type(v) is int and v == 0 for v in s['terminal'].values()), 'summary terminal failure')
    require(all(type(v) is int and v == 0 for v in s['externalReasonRows'].values()), 'old external exclusion')
    above_rows = e.doc(prefix + 'above-production.json')
    require({canonical(x['key']) for x in above_rows} == {canonical(x) for x in c['above_production_expected_keys']}
            and len(above_rows) == 5 and s['aboveProductionInputs'] == 5, 'above production five fixed input keys')
    for child in ('production', 'c16', 'external', 'stages'):
        e.doc(prefix + child + '.json')
    return dict(summary=prefix, named_final=s['namedFinal'], parts=s['parts'],
                terminal=s['terminal'], above_production_inputs=s['aboveProductionInputs'],
                report_contents_recomputed=False)


def s10_check(e, c, plan, label):
    capture = e.doc('run/s10-expected/capture.json')
    require(capture['head'] == c['candidate'] and capture['pilot'] is False, 'S10 capture identity/full')
    tools = {Path(x['path']).name: x['sha256'] for x in c['candidate_sources']
             if x['path'].endswith(('/s10.py', '/inventory.rs'))}
    require(capture['tools'] == tools, 'S10 independent inventory implementation differs')
    for field in ('inventory', 'budget'):
        require(e.reference('run/s10-expected/' + capture[field]['path'], capture[field]), 'missing S10 expected data')
    source = e.files['run/s10-expected/' + capture['inventory']['path']]
    expected = indexed([decode(line) for line in source.read_bytes().splitlines()],
                       lambda x: (x['group'], x['input']), 'S10 input')
    planned = {(x['group'], x['input']) for u in plan['units'] if u['stage'] == 'surface-all' for x in u['keys']}
    require(set(expected) == planned, 'S10 independent expected/planned input set')
    prefix = 'run/s10-audit' + ('-' + label if label else '') + '/'
    s = e.doc(prefix + 's10-summary.json')
    require(s['head'] == c['candidate'] and s['planSha256'] == c['plan_sha256'], 'S10 audit identity')
    require(s['inputCounts'] == c['surface_inputs'] and s['wholeBudgetInputs'] == 1, 'S10 input population')
    require(s['differences'] == [] and all(type(v) is int and v == 0 for v in s['violations'].values()), 'S10 violations')
    require(s['counts'].get('unresolvedLean', 0) == 0, 'S10 unresolved Lean')
    rows = [decode(line) for line in e.files[prefix + 'p1-acceptance.jsonl'].read_bytes().splitlines()]
    actual = indexed(rows, lambda x: (x['key']['group'], x['key']['input']), 'S10 result')
    require(set(actual) == planned | {('golden', 'budget-whole-inner')}, 'S10 result full population')
    for key, row in actual.items():
        require(row['afterHead'] == c['candidate'] and row['beforeHead'] is None and row['before'] is None,
                'S10 result candidate/old evidence')
        require(row['after']['exit'] is None, 'library observation incorrectly has CLI exit')
        if key in expected:
            require(canonical(row['rust']) == canonical(expected[key]['rust']), 'S10 result vs independent Rust observation')
    return dict(expected_inputs=len(expected), result_inputs=len(actual), violations=s['violations'],
                result_content_rejoined_to_exchanges=False)


def local_check(e, c, plan):
    report = e.doc('run/constant-controls/report.json')
    require(report['head'] == c['candidate'] and report['planSha256'] == c['plan_sha256'], 'constant report identity')
    default = plan['config']['proofSteps']['value']
    cases = {'single.bnt': (default, 'default', {}, {'value': 1}, 'root'),
             'dependency': (1, 'entryPackage', {'Dep': {'value': default, 'source': 'default'}}, {}, 'package:Dep'),
             'partial-application.bnt': (default, 'default', {}, {'partialFunction': 5000, 'partialConstructor': 5000}, 'root')}
    require(set(report['cases']) == set(cases), 'constant control case set')
    for name, (value, source, packages, overrides, owner) in cases.items():
        result = report['cases'][name]
        proof = result['proofSteps']
        require(proof['limit'] == dict(value=value, source=source), 'constant entry value/source')
        require({x['alias']: x['limit'] for x in proof['packages']} == packages, 'constant dependency value/source')
        require({x['symbol']: x['limit'] for x in proof['functions']} ==
                {k: dict(value=v, source='function') for k, v in overrides.items()}, 'constant function value/source')
        formal = result['formalCheck']
        require(formal['rust']['status'] == formal['lean']['status'] == 'accepted'
                and formal['lean']['reason'] is None and formal['lean']['detail']['result'] == {'ok': True},
                'constant formal-check acceptance')
        constants = result['shapes']['constants']
        require(len(constants) == len({x['name'] for x in constants}) == 2
                and all(x['package'] == owner and type(x['effectiveProofSteps']) is int
                        and x['effectiveProofSteps'] == default for x in constants), 'constant declaration owner/value')
        prefix = 'run/constant-controls/' + name.removesuffix('.bnt') + '/'
        for ref in result['files']:
            require(e.reference(prefix + ref['path'], ref), 'constant source evidence missing')
        ordinary = e.doc(prefix + 'check.json')
        require(ordinary['kind'] == 'checkReport' and ordinary['status'] == 'ok'
                and ordinary['complete'] is True and ordinary['executed'] is False
                and canonical(ordinary['proofSteps']) == canonical(proof), 'constant ordinary raw result')
        require(canonical(e.doc(prefix + 'formal-check.json')) == canonical(formal), 'constant formal-check raw result')
        exchange = e.doc(prefix + 'exchange/corpus.json')
        require(exchange['version'] == 21 and len(exchange['inputs']) == 1, 'constant corpus version/input count')
        item = exchange['inputs'][0]
        require((item['group'], item['name']) == ('constant-limit-control', name) and not item['excluded'], 'constant corpus source or exclusion')
        require(canonical(item['constants']) == canonical(constants), 'constant report declarations differ from raw exchange')
        def constant_refs(value):
            if isinstance(value, dict):
                if 'constName' in value:
                    yield value['constName']['name']
                for child in value.values():
                    yield from constant_refs(child)
            elif isinstance(value, list):
                for child in value:
                    yield from constant_refs(child)
        ids = {x['name'] for x in constants}
        edges = [(x['name'], target) for x in constants for target in constant_refs(x['body'])]
        require(len(edges) == 1 and set(edges[0]) == ids, 'constant raw reference edge')
        declarations = {}
        for definition in item['definitions']:
            if 'inScope' not in definition['scope']:
                continue
            body = definition['scope']['inScope']['surface']
            if body['package'] != 'root' or body['implementation'] is not None:
                continue
            symbol = definition['name'].rsplit(' (fn:', 1)[0].rsplit('.', 1)[-1]
            require(symbol not in declarations, 'duplicate constant consumer')
            require(type(body['effectiveProofSteps']) is int and body['effectiveProofSteps'] == overrides.get(symbol, value)
                    and canonical(body['header']['proofSteps']) == canonical(overrides.get(symbol)), 'consumer raw limit or attribute')
            declarations[symbol] = list(constant_refs(body['body']))
        consumers = set(overrides) if overrides else {'value'}
        require(consumers <= declarations.keys() and all(declarations[k] == [edges[0][0]] for k in consumers),
                'constant consumer does not reference declaration owner')
    guards = ['#guard checked nestedHeader 0 (rows nestedHeader nestedUses)',
              '#guard checked pureHeader 1 (rows nestedHeader nestedUses)']
    handwritten = 'formal/Benitoite/Exchange/FormatExamples.lean'
    source = e.files.get('source/' + handwritten)
    require(source is not None and all(x in source.read_text().splitlines() for x in guards), 'hand-written external guards')
    pin = next(x for x in c['candidate_sources'] if x['path'] == handwritten)
    require(e.origins['source/' + handwritten] == {k: pin[k] for k in ('bytes', 'sha256')}, 'hand-written C3 original')
    sample = e.doc('run/p1-sample-surface/proof-report.json')
    expected_keys = {('random', 'random-' + str(i) + '.bnt') for i in [*range(16), *range(984, 1000)]}
    require({(x['key']['group'], x['key']['input']) for x in sample['inputs']} == expected_keys
            and len(sample['inputs']) == 32, 'P1 sample not the two fixed generator endpoints')
    plan_materials = {x['path']: x for x in plan['artifacts']}
    for _, name in expected_keys:
        require(e.reference('run/p1-sample-writer/' + name, plan_materials[name]), 'P1 sample source differs from candidate full bundle')
    for ref in sample['sourceArtifacts']:
        require(e.reference('run/p1-sample-writer/' + ref['path'], ref), 'P1 sample exchange source changed')
    corpus = e.doc('run/p1-sample-writer/named-programs-corpus.json')
    require(corpus['version'] == 21 and {(x['group'], x['name']) for x in corpus['inputs']} == expected_keys,
            'P1 sample corpus inputs/version')
    prefix = 'run/p1-sample-surface/'
    def get(ref):
        require(e.reference(prefix + ref['path'], ref), 'P1 sample original report missing')
        return e.doc(prefix + ref['path'])
    originals = indexed([x for x in sample['proofRuns'] if x['entry'] == dict(mode='program', target=None, variant='original')],
                        lambda x: (x['key']['group'], x['key']['input']), 'P1 sample strict run')
    batch_totals = Counter()
    for outcome in sample['inputs']:
        key = outcome['key']['group'], outcome['key']['input']
        require(not outcome['rustExcluded'] and not outcome['outsideNames']
                and outcome['original']['result'] == {'ok': True}, 'P1 sample input failed/excluded')
        require(get(originals[key]['final'])['result'] == {'ok': True}, 'P1 sample raw strict terminal rejected')
        batch = get(outcome['batch']['report'])
        require(batch['inputKeys'] == [outcome['key']] and batch['preparationErrors'] == []
                and batch['tailMatchAgrees'] is True, 'P1 sample batch preparation/input')
        counted = Counter(x['category'] for x in batch['outcomes'] if x.get('standardBody') is not True)
        require(dict.fromkeys(batch['counts'], 0) | dict(counted) == batch['counts'], 'P1 sample batch raw rows/counts')
        batch_totals.update(counted)
    require(dict.fromkeys(sample['counts'], 0) | dict(batch_totals) == sample['counts'], 'P1 sample total counts')
    require(all(v == 0 for k, v in sample['counts'].items() if k != 'matched'), 'P1 sample batch difference')
    from proof_content import inspect as inspect_proofs
    fake_part = dict(proofRuns=sample['proofRuns'], artifacts=[dict(path=name[len(prefix):], **ref)
                        for name, ref in e.origins.items() if name.startswith(prefix)])
    for run in sample['proofRuns']:
        require(run['assessment']['status'] == 'complete' and run['assessment']['p1Candidate'] is False
                and run['assessment']['reason'] is None, 'P1 sample incomplete proof')
    proof_readback = inspect_proofs(fake_part, get)
    return dict(constant_cases=len(cases), constant_report_and_originals_checked=True,
                hand_written_guards=len(guards), p1_sample_inputs=32, p1_sample_source_sha_matches_full_plan=True,
                p1_sample_batch_counts=dict(batch_totals), p1_sample_proofs=proof_readback,
                p1_sample_content_readback_pending=False)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--intake', type=Path, action='append', default=[])
    p.add_argument('--selected', type=Path, action='append', default=[])
    p.add_argument('--out', type=Path, required=True)
    a = p.parse_args()
    require(not a.out.exists() and not a.out.is_symlink(), 'output already exists')
    c, b = baseline()
    plan, allocation = decode(b['execution-plan.json']), decode(b['allocations.json'])
    e = Evidence(a.intake, c)
    supplements = [e.add_selected(path) for path in a.selected]
    checks = []
    for (phase, label, node), manifest in e.phases.items():
        require(manifest['phase_success'] is True and manifest['metadata_complete_for_requested_phase'] is True,
                'phase did not complete; retain original failure for human review')
        for stage in manifest['stages']:
            allowed = (0, 1) if phase == 'old' and stage['id'] in ('compare-results', 'proof-compare') else (0,)
            # 非当該段の既存 status はこの段の成功判定へ混ぜない。
            if stage['id'] in {'parallel', 'serial', 'pilot', 'main'}:
                continue
            require(stage['state'] == 'finished' and type(stage['exit']) is int and stage['exit'] in allowed,
                    'phase stage failure: ' + stage['id'])
        if phase == 'close':
            checks.append(dict(phase=phase, result=close_check(e, c, plan, allocation)))
            if a.selected:
                from surface_content import inspect as inspect_surface
                checks.append(dict(phase='surface-current-content', result=inspect_surface(e, c, plan, decode(b['exchange-manifest.json']))))
            if 'run/merged/named-input-named-declarations-0000/data/desugar/named-declarations-ranges-corpus.json' in e.files:
                from independent_content import inspect as inspect_independent
                checks.append(dict(phase='independent-current-content', result=inspect_independent(e, c, plan, decode(b['exchange-manifest.json']))))
        elif phase == 'report':
            checks.append(dict(phase=phase, label=label, result=report_check(e, c, label)))
        elif phase == 's10-audit':
            checks.append(dict(phase=phase, label=label, result=s10_check(e, c, plan, label)))
            from s10_content import audit as inspect_s10
            checks.append(dict(phase='s10-current-content', result=inspect_s10(e, c, plan, decode(b['exchange-manifest.json']), decode(b['catalog.json']), label)))
        elif phase == 'local-controls':
            checks.append(dict(phase=phase, result=local_check(e, c, plan)))
        elif phase == 's10-capture':
            from s10_content import capture as inspect_capture, whole_budget
            checks.append(dict(phase=phase, result=inspect_capture(e, c, plan)))
            if 'run/merged/budget-whole-inner-0000/corpus.json' in e.files:
                checks.append(dict(phase='whole-budget-content', result=whole_budget(e, c, plan)))
        else:
            checks.append(dict(phase=phase, label=label, stage_metadata_checked=True, content_readback_pending=True))
    result_sha = e.origins.get('run/merged/results.json', {}).get('sha256')
    requests = [dict((k, v) for k, v in x.items() if k != 'reasons') for x in e.requests.values()]
    by_hash = {x['sha256']: x['bytes'] for x in requests}
    output = dict(candidate=c['candidate'], tree=c['tree'], plan_sha256=c['plan_sha256'],
                  state='received-metadata-readback' if a.intake else 'prepared; no full result intake',
                  phases=checks, registered_original_relative_paths=len(e.files),
                  raw_file_hash_read_operations=e.hash_read_operations,
                  unique_original_content_hashes=len({x['sha256'] for x in e.origins.values()}),
                  original_references_checked=e.refs_checked,
                  supplemental_originals=supplements,
                  missing_content_references=len(requests), missing_content_objects=len(by_hash),
                  missing_content_bytes=sum(by_hash.values()), all_current_content_read=False,
                  formal_acceptance=False, remote_execution=False, product_execution=False)
    a.out.mkdir(parents=True)
    (a.out / 'readback.json').write_text(json.dumps(output, ensure_ascii=False, indent=2) + '\n')
    if requests:
        request = dict(resultsSha256={'c3': result_sha}, files=requests)
        (a.out / 'selected-current.json').write_text(json.dumps(request, ensure_ascii=False, indent=2) + '\n')
        (a.out / 'selected-reasons.json').write_text(json.dumps(list(e.requests.values()), ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({k: v for k, v in output.items() if k != 'phases'}, ensure_ascii=False))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError, AssertionError) as error:
        raise SystemExit('current formal readback stopped: ' + str(error))
