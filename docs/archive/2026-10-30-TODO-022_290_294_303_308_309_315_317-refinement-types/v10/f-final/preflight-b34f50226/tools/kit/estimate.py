#!/usr/bin/env python3
"""正式pilot三件から通常surfaceの参考時間だけを計算する。全量の上限や承認にはしない。"""
import argparse
import csv
import hashlib
import json
from pathlib import Path

NODES = ('m1macmini', 'intelmacmini', 'mpgz690edgew')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    cfg = json.loads(args.config.read_text())
    root = Path(cfg['nodes'][NODES[-1]]['worktree']).expanduser() / 'target' / cfg['run']
    plan_path = root / 'prep/execution-plan.json'
    plan = json.loads(plan_path.read_text())
    units = {unit['id']: unit for unit in plan['units']}
    with (root / 'parts.tsv').open() as stream:
        allocation = list(csv.DictReader(stream, delimiter='\t'))
    report = dict(version=1, candidate_commit=cfg['candidate_commit'], candidate_tree=cfg['candidate_tree'],
        plan_sha256=sha(plan_path), approvalStatus='not-a-decision', nodes={}, excluded={})
    for node in NODES:
        path = root / 'farm-pilots' / (node + '.json')
        pilot = json.loads(path.read_text())
        assert pilot['state'] == 'finished' and pilot['exit'] == 0 and pilot['candidate_commit'] == cfg['candidate_commit']
        assert pilot['candidate_tree'] == cfg['candidate_tree'] and pilot['config_sha256'] == sha(args.config)
        assert pilot['plan_sha256'] == sha(plan_path)
        measurement = pilot['pilot_part']
        assert measurement['wall_nanos'] > 0 and measurement['input_weight'] > 0
        rate = measurement['wall_nanos'] / 1e9 / measurement['input_weight']
        wave = 'parallel' if node == NODES[-1] else 'main'
        ordinary = [units[row['id']] for row in allocation if row['machine'] == node
                    and row['wave'] == wave and units[row['id']]['stage'] == 'surface-all']
        weight = sum(sum(3 if key['group'] == 'random' else 1 for key in unit['keys']) for unit in ordinary)
        report['nodes'][node] = dict(pilot_receipt_sha256=sha(path), pilot_part=measurement,
            seconds_per_weight=rate, remaining_ordinary_surface_parts=len(ordinary), remaining_weight=weight,
            sequential_work_seconds=weight * rate,
            ideal_parallel_floor_seconds=weight * rate / (5 if node == NODES[-1] else 1))
    for row in allocation:
        unit = units[row['id']]
        if row['wave'] != 'pilot' and (row['wave'] in ('serial', 'final') or unit['stage'] != 'surface-all'):
            report['excluded'][unit['id']] = dict(machine=row['machine'], wave=row['wave'], stage=unit['stage'])
    report['limitations'] = [
        '通常surface一部分ずつの比率である。golden/random、機械間競合、large JSON、非surfaceを代表しない。',
        'mpgの5分割値は完全並列という理想下限。wall時間の予測値として採用しない。',
        '全量見込みは既存の2.5〜4時間幅とC1の事前17段を併記し、設計者が本番票へ記入する。',
        'stage全体時間には依存buildが入り得るため、part.wallNanosと区別する。']
    with args.output.open('x') as stream:
        json.dump(report, stream, ensure_ascii=False, indent=2)
        stream.write('\n')


if __name__ == '__main__':
    main()
