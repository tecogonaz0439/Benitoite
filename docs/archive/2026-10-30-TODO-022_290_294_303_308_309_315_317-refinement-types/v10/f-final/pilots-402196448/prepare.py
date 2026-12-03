#!/usr/bin/env python3
"""保存済みC2小試行の公開コピーを新規領域へ作る。製品や別機は起動しない。"""
import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
C2 = '402196448c447c2a952fa4c4cf8ba919f45cec18'
TREE = 'd60020d86ba5ed277fd3aa3ef9fcb061fd2255a2'
D = Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types')
PUBLIC = D / 'v10/f-final/pilots-402196448'
HOSTS = ['mpgz690edgew', 'm1macmini', 'intelmacmini']
PIN_SHA = '40c2abef7671f435dbd863a567fde1e137030a80ae9d0ae67b38edafc20258d2'
fp = lambda b: dict(bytes=len(b), sha256=hashlib.sha256(b).hexdigest())
load = lambda p: json.loads(p.read_bytes())
encode = lambda o: (json.dumps(o, ensure_ascii=False, indent=2) + '\n').encode()


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open('xb') as stream:
        stream.write(data)


def redact(data):
    # パスは全体の具体値より先にrepoの基点を役割名へ置く。
    data = re.sub(rb'/(?:home|Users)/[^/\s"\x00]+/src/benitoite-m014/v10-c2-formal', b'<candidate-repo>', data)
    data = re.sub(rb'/(?:home|Users)/[^/\s"\x00]+', b'<home>', data)
    data = re.sub(rb'/user\.slice/[^"\s\x00]+', b'<scope>', data)
    data = re.sub(rb'/Volumes/[^"\s\x00]+', b'<local-volume>', data)
    data = re.sub(rb'/private/(?:tmp|var/folders)/[^"\s\x00]+', b'<temporary>', data)
    data = re.sub(rb'bocaboca[-]+', b'', data)
    return data


def summarize(raw):
    result = {}
    for host in HOSTS:
        part = load(raw / host / 'part.json')
        status = load(raw / host / 'status.json')
        wrapper = load(raw / host / 'wrapper.json')
        assert wrapper['candidate_commit'] == part['environment']['head'] == C2
        assert wrapper['candidate_tree'] == TREE and wrapper['exit'] == status['exit'] == part['exit']['code'] == 0
        assert len(part['keys']) == 40
        groups = defaultdict(lambda: dict(count=0, wall_seconds=0.0))
        extras = []
        for child in part['commandExits']:
            assert child['exit'] == dict(code=0, signal=None, timedOut=False)
            tool = Path(child['argv'][0]).name
            phase = 'production' if any(x.endswith('/production.json') for x in child['argv']) else 'queries-or-recheck'
            key = tool + '/' + phase
            groups[key]['count'] += 1
            groups[key]['wall_seconds'] += child['wallNanos'] / 1e9
            if tool == 'answer_proof_queries' or child.get('proofExchange') and child['proofExchange']['round'] > 0:
                extras.append(child)
        seconds = part['wallNanos'] / 1e9
        child_seconds = sum(x['wallNanos'] for x in part['commandExits']) / 1e9
        result[host] = dict(part=part['id'], inputs=len(part['keys']), comparison_rows=len(part['rows']), counts=part['counts'],
                            wrapper_seconds=wrapper['wall_seconds'], stage_seconds=status['wallSeconds'], part_seconds=seconds,
                            stage_minus_part_seconds=status['wallSeconds'] - seconds, child_count=len(part['commandExits']),
                            child_wall_sum_seconds=child_seconds, part_minus_child_sum_seconds=seconds - child_seconds,
                            child_groups=dict(groups), longest_child_seconds=max(x['wallNanos'] for x in part['commandExits']) / 1e9,
                            proof_answer_and_recheck_count=len(extras), proof_answer_and_recheck_seconds=sum(x['wallNanos'] for x in extras) / 1e9,
                            process_peak_bytes=status['peakRssBytes'], scope_peak_bytes=status['scopePeakBytes'],
                            scope_memory_max_bytes=status['scopeMemoryMaxBytes'], scope_swap_max_bytes=status['scopeSwapMaxBytes'],
                            part_child_peak_bytes=part['environment'].get('peakRssBytes'),
                            started=status['start'], ended=status['end'])
    return result


def build(raw, preparation, repo, output):
    pins_raw = (HERE / 'source-pins.json').read_bytes()
    assert fp(pins_raw)['sha256'] == PIN_SHA
    pins = json.loads(pins_raw)
    assert not os.path.lexists(output)
    raw, repo, output = raw.resolve(), repo.resolve(), output.resolve()
    assert not output.is_relative_to(raw) and not output.is_relative_to(repo)
    for item in pins['files']:
        path = raw / item['path']
        assert path.is_file() and not path.is_symlink() and fp(path.read_bytes()) == {k: item[k] for k in ['bytes', 'sha256']}
    for item in pins['generated']:
        path = preparation / item['path']
        assert path.is_file() and not path.is_symlink() and fp(path.read_bytes()) == {k: item[k] for k in ['bytes', 'sha256']}
    decision = load(raw / 'worker-decision.json')
    assert decision['candidateCommit'] == C2 and decision['candidateTree'] == TREE
    assert decision['approvalAuthority'] == 'designer' and decision['approvalStatus'] == 'approved'
    assert decision['retryPolicy'] == 'rss-watch-race-once'
    assert fp((raw / 'worker-decision.json').read_bytes())['sha256'] == pins['worker_decision_sha256']
    generated = {x['path']: x for x in pins['generated']}
    assert decision['scriptSha256'] == generated['scripts.tree.json']['sha256']
    assert decision['bodyLimitsSha256'] == generated['body-limits.json']['sha256']
    assert decision['planSha256'] == generated['prep/execution-plan.json']['sha256']
    assert subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', C2 + '^{tree}']).decode().strip() == TREE
    summary = summarize(raw)
    estimate = load(raw / 'pilot-estimate.json')
    assert len(estimate['excluded']) == 75 and estimate['approvalStatus'] == 'not-a-decision'
    assert estimate['plan_sha256'] == decision['planSha256']
    for host in HOSTS:
        wrapper = load(raw / host / 'wrapper.json')
        assert decision['pilotReceipts'][host] == fp((raw / host / 'wrapper.json').read_bytes())['sha256']
        assert decision['pilotMeasurements'][host]['wallSeconds'] == summary[host]['stage_seconds']
        assert wrapper['plan_sha256'] == decision['planSha256']
        assert wrapper['pilot_part']['wall_nanos'] / 1e9 == summary[host]['part_seconds']
        assert decision['partsSha256'] == fp((raw / host / 'parts.tsv').read_bytes())['sha256']
        for name, meta in load(raw / host / 'readback.json')['files'].items():
            assert fp((raw / host / name).read_bytes()) == {k: meta[k] for k in ['bytes', 'sha256']}
    dest = output / PUBLIC
    dest.mkdir(parents=True)
    entries, dedup = [], {}
    for item in pins['files']:
        original = (raw / item['path']).read_bytes()
        public = redact(original)
        # 共通票と同じparts.tsvは一度だけ保存し、三機の原指紋を別行に残す。
        key = fp(public)['sha256']
        if key not in dedup:
            name = Path(item['path'])
            if name.name in ['pilot-decision.json', 'worker-decision.json', 'pilot-estimate.json', 'stage08-receipt.json', 'parts.tsv']:
                target = Path('evidence/common') / name.name
            else:
                target = Path('evidence') / name
                target = target.with_name(target.stem + '.redacted' + target.suffix)
            assert not (dest / target).exists()
            write(dest / target, public)
            dedup[key] = target.as_posix()
        entries.append(dict(source=item['path'], original={k: item[k] for k in ['bytes', 'sha256']},
                            public=dict(path=dedup[key], **fp(public)),
                            changed=public != original, identical_original_bytes=public == original))
    for item in pins['generated']:
        original = (preparation / item['path']).read_bytes()
        public = redact(original)
        stored = gzip.compress(public, mtime=0)
        target = Path('evidence/generated') / (Path(item['path']).name + '.gz')
        write(dest / target, stored)
        entries.append(dict(source='preparation/' + item['path'], original={k: item[k] for k in ['bytes', 'sha256']},
                            public=dict(path=target.as_posix(), **fp(stored)), uncompressed_public=fp(public), compression='gzip',
                            changed=public != original, identical_original_bytes=public == original))
    write(dest / 'evidence-index.json', encode(dict(candidate=C2, entries=entries,
          original_paths_are_relative_to_received_pilot_directory=True, original_and_public_hashes_are_distinct=True)))
    write(dest / 'timing-analysis.json', encode(dict(candidate=C2, tree=TREE, machines=summary,
          historical=dict(central=dict(stage_seconds_rounded=58, part_seconds=50.367386053, part='surface-all-0014'),
                          m1=dict(stage_seconds_rounded=61, part_seconds=52.676561958, part='surface-all-0003')),
          difference_is_not_same_input_regression_measurement=True, parent_cpu_and_io_subphase_times_observed=False,
          previous_or_preflight_results_adopted_as_new_results=False, product_executions=0)))
    # 根拠の全文を重ねず、C2 Git原本の指紋と使用した行だけを保持する。
    origins = []
    for name in ['k10/k10.08/results.md', 'k10/k10.08/aggregate/stages.json', 'k10/k10.08/draft.py', 'v10/f-final/README.md', 'v10/f-final/launch.md', 'v10/f-final/run.sh', 'v10/f-final/retry.py', 'v10/detail.md']:
        path = D / name
        data = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'show', C2 + ':' + path.as_posix()])
        origins.append(dict(commit=C2, path=path.as_posix(), **fp(data)))
    path = 'scripts/check/formal_plan.py'
    data = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'show', C2 + ':' + path])
    origins.append(dict(commit=C2, path=path, **fp(data)))
    write(dest / 'source-origins.json', encode(origins))
    for name in ['results.md', 'verify.py', 'prepare.py', 'source-pins.json']:
        write(dest / name, (HERE / name).read_bytes())
    for item in pins['files']:
        assert fp((raw / item['path']).read_bytes()) == {k: item[k] for k in ['bytes', 'sha256']}
    for item in pins['generated']:
        assert fp((preparation / item['path']).read_bytes()) == {k: item[k] for k in ['bytes', 'sha256']}
    files = [dict(path=p.relative_to(dest).as_posix(), **fp(p.read_bytes())) for p in sorted(dest.rglob('*')) if p.is_file()]
    write(dest / 'manifest.json', encode(dict(candidate=C2, tree=TREE, files=files, source_files=31, original_data_changed=False, product_executions=0)))
    import importlib.util
    spec = importlib.util.spec_from_file_location('pilot_public_verify', HERE / 'verify.py')
    module = importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    print(json.dumps(module.verify(dest), ensure_ascii=False))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--raw', type=Path, required=True)
    parser.add_argument('--preparation', type=Path, required=True)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    build(args.raw, args.preparation, args.repo, args.output)
