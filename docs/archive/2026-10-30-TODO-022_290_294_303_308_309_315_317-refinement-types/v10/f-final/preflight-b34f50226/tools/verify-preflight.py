#!/usr/bin/env python3
"""終了済みC3事前17段と5入力/56照会を原JSONから読み取る。製品は起動しない。"""
import argparse
from collections import Counter
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess

HEAD = 'b34f502269fa717c98150c05cc792f2a10e42012'
TREE = '498a7086df56c14e50801f92925781d4a398b79f'
CHANGE = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
ORDER = ['interval', 's10-capture', 'above-run', 'above-count', 'width-independent',
         'named-independent', 'extensible-independent', 'try-independent', 'batch2-independent',
         'batch3-independent', 'batch4-independent', 'range-independent', 'certificate-scan',
         'proof-recheck', 'record-projection', 'proof-rust-clippy', 'proof-rust-test']


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(',', ':'))


def reference(root, path):
    return dict(path=str(path.relative_to(root)), bytes=path.stat().st_size, sha256=sha(path))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', type=Path, required=True)
    p.add_argument('--run', default='f-final-c3-20261202')
    p.add_argument('--out', type=Path, required=True)
    a = p.parse_args()
    repo = a.repo.resolve()
    root = repo / 'target' / a.run
    before = repo / 'target' / (a.run + '-preflight17')
    summary = read(before / 'preflight17-summary.json')
    assert type(summary['exit']) is int
    assert (summary['candidate_commit'], summary['candidate_tree'], summary['state'], summary['exit']) == (HEAD, TREE, 'finished', 0)
    assert summary['adopted_formal_parts'] == [] and summary['official_pilot_executed'] is False
    assert [x['id'] for x in summary['stages']] == ORDER
    for item in summary['stages']:
        assert item['receipt']['state'] == 'finished' and type(item['receipt']['exit']) is int and item['receipt']['exit'] == 0
        assert sha(Path(item['status'])) == item['status_sha256']
        if item['id'] == 's10-capture':
            assert item['scope64']['scopeMemoryMaxBytes'] == 64 * 1024**3 and item['scope64']['scopeSwapMaxBytes'] == 0
        else:
            assert item['scope24']['memory_max_bytes'] == 24 * 1024**3 and item['scope24']['swap_max_bytes'] == 0
    plan_path = root / 'prep/execution-plan.json'
    plan = read(plan_path)
    assert plan['head'] == HEAD and plan['profile'] == 'full' and sha(plan_path) == summary['formal_plan_sha256']
    roster_path = repo / 'crates/benitoite/tests/desugar_export/exchange-manifest.json'
    roster = read(roster_path)
    programs = roster['programs']
    expected_keys = {(x['group'], x['name']) for x in programs}
    surface = [u for u in plan['units'] if u['stage'] == 'surface-all']
    keys = [(k['group'], k['input']) for u in surface for k in u['keys']]
    assert len(keys) == len(set(keys)) == len(programs) == 1951 and set(keys) == expected_keys
    groups = dict(Counter(g for g, _ in keys))
    assert groups == {'golden': 951, 'random': 1000}
    named = dict(inputs=len(programs), definitions=sum(x['definitions'] for x in programs),
                 coverage=sum(sum((x['coverage'] or {}).values()) for x in programs))
    assert named == dict(inputs=1951, definitions=74127, coverage=22535)
    surface_rows = Counter(row['kind'] for u in surface for row in u['rowKeys'])
    fixed_matched = {g: x['matched'] for g, x in roster['programReports']['surfaceCounts'].items()}
    assert fixed_matched == {'golden': 1193, 'random': 50778}
    assert surface_rows['definition'] + surface_rows['implementation'] == sum(fixed_matched.values())
    legacy_path = repo / CHANGE / 'k10/k10.08/aggregate/above-production.json'
    legacy = read(legacy_path)
    want = {(x['key']['group'], x['key']['input']) for x in legacy}
    assert len(legacy) == len(want) == 4
    adopted = ('golden', 'testdata/types/function-proof-steps-accepted.bnt')
    assert adopted not in want
    want.add(adopted)
    parts = read(before / 'above-parts.json')
    selected = [u['id'] for u in surface if want & {(k['group'], k['input']) for k in u['keys']}]
    assert parts == selected and len(parts) == len(set(parts))
    found = Counter()
    proof_refs = []
    for identifier in parts:
        folder = before / 'above-probe' / identifier
        part = read(folder / 'part.json')
        assert type(part['exit']['code']) is int and part['exit']['timedOut'] is False
        assert part['exit'] == dict(code=0, signal=None, timedOut=False) and part['planSha256'] == sha(plan_path)
        for run in part['proofRuns']:
            assert run['assessment']['status'] == 'complete'
            ref = run['final']
            path = folder / ref['path']
            assert not Path(ref['path']).is_absolute() and '..' not in Path(ref['path']).parts
            assert path.stat().st_size == ref['bytes'] and sha(path) == ref['sha256']
            raw = read(path)
            key = (run['key']['group'], run['key']['input'])
            if 'proofExchange' in raw:
                assert (raw['group'], raw['input']) == key and raw['definition'] is None
                exchange = raw['proofExchange']
            else:
                assert raw['version'] == 2 and raw['inputKeys'] == [run['key']]
                assert raw['preparationErrors'] == [] and raw['tailMatchAgrees'] is True
                matches = [x['proofExchange'] for x in raw['outcomes'] if 'proofExchange' in x
                           and canonical(x['proofExchange']['basis']['entry']) == canonical(run['entry'])]
                assert len(matches) == 1
                exchange = matches[0]
            selected_queries = set()
            for row in [*exchange.get('aboveProductionLimit', []), *exchange.get('responses', [])]:
                used, query = row['usedOperations'], row['query']
                if used is not None and used > query['productionLimit']:
                    identity = (tuple(query['path']), query['index'], canonical(query['candidate']))
                    context = canonical({k: query[k] for k in ('premises', 'goal', 'sorts', 'productionLimit', 'comparisonLimit')})
                    selected_queries.add((identity, context))
            assert len(selected_queries) == run['assessment']['aboveProductionLimit']
            if selected_queries:
                found[key] += len(selected_queries)
                proof_refs.append(reference(before, path))
    assert set(found) == want and len(found) == 5 and sum(found.values()) == 56
    identity = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', 'HEAD', 'HEAD^{tree}'], text=True).splitlines()
    assert identity == [HEAD, TREE]
    assert not subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'status', '--porcelain=v1', '--untracked-files=all'])
    operational = repo.parent / 'v10-c3-ops/farm-live-mpgz690edgew-b34f5022'
    assert any(line.startswith('preparation-exit 0 phase=finished-stopped-before-pilot ')
               for line in (operational / 'preparation-r2.status').read_text().splitlines())
    process_text = subprocess.check_output(['ps', '-eo', 'pid,ppid,stat,pcpu,pmem,comm'], text=True)
    heavy = []
    for line in process_text.splitlines()[1:]:
        fields = line.split()
        if len(fields) >= 6 and not fields[2].startswith('Z'):
            comm = fields[-1]
            if comm in {'cargo', 'rustc', 'lean', 'lake', 'clippy-driver', 'surfaceCheck', 'surfaceCheckAll', 'benitoite'} or comm.startswith('answer_proof'):
                heavy.append(line)
    assert not heavy, 'other live compiler/product process before regression: ' + repr(heavy)
    result = dict(schema_version=1, observed_at_utc=datetime.now(timezone.utc).isoformat(),
                  candidate_commit=HEAD, candidate_tree=TREE, run=a.run, git_clean=True,
                  summary=reference(repo, before / 'preflight17-summary.json'), stage_count=17,
                  all_stage_exits_zero=True, scope24_count=16, scope64_count=1,
                  surface_population=dict(inputs=1951, groups=groups, parts=len(surface), row_kinds=dict(surface_rows), fixed_matched=fixed_matched),
                  named_reference_population=named, named_final_executed=False,
                  roster=reference(repo, roster_path), plan=reference(repo, plan_path),
                  above_expectation=reference(repo, legacy_path), above_input_count=5, above_query_count=56,
                  above_per_input=[dict(group=g, input=i, queries=n) for (g, i), n in sorted(found.items())],
                  proof_reports=proof_refs, adopted_formal_parts=[], official_pilot_executed=False,
                  other_live_compiler_or_product_processes=heavy,
                  final_executed=False, candidate_acceptance=False)
    with a.out.open('x') as stream:
        stream.write(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(result, ensure_ascii=False))


if __name__ == '__main__':
    main()
