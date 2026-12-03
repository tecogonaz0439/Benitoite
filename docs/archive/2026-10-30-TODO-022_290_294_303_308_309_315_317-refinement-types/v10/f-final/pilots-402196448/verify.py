#!/usr/bin/env python3
"""小試行の公開指紋・判断の連鎖・時刻/件数を読む。製品起動なし。"""
import argparse
import csv
import gzip
import hashlib
import json
from pathlib import Path
import re

fp = lambda b: dict(bytes=len(b), sha256=hashlib.sha256(b).hexdigest())
load = lambda p: json.loads(p.read_bytes())


def verify(root):
    root = Path(root)
    manifest = load(root / 'manifest.json')
    assert {x['path'] for x in manifest['files']} == {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p.name != 'manifest.json'}
    for item in manifest['files']:
        path = root / item['path']
        assert path.is_file() and not path.is_symlink() and fp(path.read_bytes()) == {k: item[k] for k in ['bytes', 'sha256']}
        data = path.read_bytes()
        if path.suffix == '.gz':
            data = gzip.decompress(data)
        # 台本内の汎用的な検出パターンは実パスではない。証拠・本文に実表記を残さない。
        if path.suffix != '.py':
            assert not any(x in data for x in [b'work/' + b'm014/', b'/Users/', b'/home/', b'/Volumes/', b'bocaboca', b'/user.slice/'])
    index = load(root / 'evidence-index.json')['entries']
    assert len(index) == 31
    by_source = {x['source']: x for x in index}
    for item in index:
        assert fp((root / item['public']['path']).read_bytes()) == {k: item['public'][k] for k in ['bytes', 'sha256']}
        public_data = (root / item['public']['path']).read_bytes()
        if item.get('compression') == 'gzip':
            public_data = gzip.decompress(public_data)
            assert fp(public_data) == item['uncompressed_public']
        if item['identical_original_bytes']:
            assert item['original'] == fp(public_data)
    def get(key):
        entry = by_source[key]
        data = (root / entry['public']['path']).read_bytes()
        return json.loads(gzip.decompress(data) if entry.get('compression') == 'gzip' else data)
    decision = get('worker-decision.json')
    assert by_source['worker-decision.json']['original']['sha256'] == '381caa97fedd02c4c590339deb2ccadf4ae583010883c758118059e27c97c549'
    assert decision['approvalAuthority'] == 'designer' and decision['approvalStatus'] == 'approved' and decision['retryPolicy'] == 'rss-watch-race-once'
    assert decision['pilotDecisionSha256'] == by_source['pilot-decision.json']['original']['sha256']
    assert decision['stage08ReceiptSha256'] == by_source['stage08-receipt.json']['original']['sha256']
    assert decision['scriptSha256'] == by_source['preparation/scripts.tree.json']['original']['sha256']
    assert decision['bodyLimitsSha256'] == by_source['preparation/body-limits.json']['original']['sha256']
    assert decision['planSha256'] == by_source['preparation/prep/execution-plan.json']['original']['sha256']
    plan = get('preparation/prep/execution-plan.json')
    assert plan['head'] == decision['candidateCommit']
    times = load(root / 'timing-analysis.json')['machines']
    for host in ['mpgz690edgew', 'm1macmini', 'intelmacmini']:
        part, wrapper, status = [get(host + '/' + name) for name in ['part.json', 'wrapper.json', 'status.json']]
        assert decision['pilotReceipts'][host] == by_source[host + '/wrapper.json']['original']['sha256']
        assert wrapper['pilot_part']['sha256'] == by_source[host + '/part.json']['original']['sha256']
        assert status == wrapper['pilot_status']
        assert times[host]['part_seconds'] == part['wallNanos'] / 1e9
        assert times[host]['stage_seconds'] == status['wallSeconds']
        assert len(part['keys']) == 40 and part['exit']['code'] == status['exit'] == wrapper['exit'] == 0
        assert times[host]['child_count'] == len(part['commandExits'])
        assert abs(times[host]['child_wall_sum_seconds'] - sum(x['wallNanos'] for x in part['commandExits']) / 1e9) < 1e-9
    estimate = get('pilot-estimate.json')
    units = {u['id']: u for u in plan['units']}
    table = list(csv.DictReader((root / by_source['mpgz690edgew/parts.tsv']['public']['path']).read_text().splitlines(), delimiter='\t'))
    assert len(table) == len({r['id'] for r in table}) == 139 and len(units) == 149
    for host, measurement in estimate['nodes'].items():
        wave = 'parallel' if host == 'mpgz690edgew' else 'main'
        selected = [units[r['id']] for r in table if r['machine'] == host and r['wave'] == wave and units[r['id']]['stage'] == 'surface-all']
        weight = sum(3 if k['group'] == 'random' else 1 for u in selected for k in u['keys'])
        rate = times[host]['part_seconds'] / 40
        assert measurement['remaining_ordinary_surface_parts'] == len(selected)
        assert measurement['remaining_weight'] == weight
        assert abs(measurement['seconds_per_weight'] - rate) < 1e-12
        assert abs(measurement['sequential_work_seconds'] - rate * weight) < 1e-8
        assert abs(measurement['ideal_parallel_floor_seconds'] - rate * weight / (5 if host == 'mpgz690edgew' else 1)) < 1e-8
    excluded = {r['id']: dict(machine=r['machine'], wave=r['wave'], stage=units[r['id']]['stage']) for r in table
                if r['wave'] != 'pilot' and (r['wave'] in ['serial', 'final'] or units[r['id']]['stage'] != 'surface-all')}
    assert len(excluded) == 75 and excluded == estimate['excluded']
    assert len(get('preparation/scripts.tree.json')) == 32
    links = 0
    # この公開ディレクトリの内部リンクだけを検証する。上位の正式原本はsource-originsに別記した。
    external_links = []
    for target in re.findall(r'\]\(([^)]+)\)', (root / 'results.md').read_text()):
        assert not target.startswith(('/', 'http:', 'https:'))
        path = (root / target.split('#')[0]).resolve()
        if path.is_relative_to(root.resolve()):
            assert path.is_file(), target
            links += 1
        else:
            external_links.append(target)
    return dict(candidate=manifest['candidate'], files_rehashed=len(manifest['files']), source_entries=31,
                unique_evidence_files=len({x['public']['path'] for x in index}),
                decisions_preserved_as_original_bytes=all(by_source[n]['identical_original_bytes'] for n in ['worker-decision.json', 'pilot-decision.json', 'stage08-receipt.json', 'pilot-estimate.json']),
                pilot_parts=3, pilot_inputs=120, stage_seconds=[times[h]['stage_seconds'] for h in times], stage_exits=[0, 0, 0],
                estimate_excluded_parts=75, internal_links=links, external_links=external_links,
                product_executions=0, production_results_claimed=False)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    args = parser.parse_args()
    print(json.dumps(verify(args.directory), ensure_ascii=False, indent=2))
