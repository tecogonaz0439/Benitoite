#!/usr/bin/env python3
"""fresh計画の指紋と正式pilot実測から、未承認の既存起動票を作る。承認は代行しない。"""
import argparse
import hashlib
import json
from pathlib import Path
import re

NODES = ('m1macmini', 'intelmacmini', 'mpgz690edgew')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('phase', choices=('pilot', 'worker'))
    parser.add_argument('--retry-policy', choices=('none', 'rss-watch-race-once'))
    args = parser.parse_args()
    if not __debug__:
        parser.error('票の検査を省略しないためPythonの最適化を無効にして起動する')
    if args.phase == 'worker' and args.retry_policy is None:
        parser.error('workerは設計者が選ぶ--retry-policyを明示する（この出力自体は未承認）')
    if args.phase == 'pilot' and args.retry_policy is not None:
        parser.error('retry-policyは本番workerの判断だけに指定する')
    cfg = json.loads(args.config.read_text())
    assert re.fullmatch('[a-f0-9]{40}', cfg['candidate_commit']) and re.fullmatch('[a-f0-9]{40}', cfg['candidate_tree'])
    repo = Path(cfg['nodes']['mpgz690edgew']['worktree']).expanduser().resolve()
    run = repo / 'target' / cfg['run']
    plan = run / 'prep/execution-plan.json'
    plan_data = json.loads(plan.read_text())
    assert plan_data['head'] == cfg['candidate_commit']
    stage08 = json.loads((run / 'stage08-receipt.json').read_text())
    assert stage08['complete'] is True and stage08['candidateCommit'] == cfg['candidate_commit']
    assert stage08['candidateTree'] == cfg['candidate_tree'] and stage08['noCandidateCEvidenceAdopted'] is True
    output = dict(planSha256=sha(plan), bodyLimitsSha256=sha(run / 'body-limits.json'),
        partsSha256=sha(run / 'parts.tsv'), scriptSha256=sha(run / 'scripts.tree.json'),
        candidateCommit=cfg['candidate_commit'], candidateTree=cfg['candidate_tree'], run=cfg['run'],
        stage08ReceiptSha256=sha(run / 'stage08-receipt.json'), approvalStatus='pending',
        approvalAuthority='operator' if args.phase == 'pilot' else 'designer',
        reviewer='', date='', scopeDecision='C1のfresh計画だけ。旧C/旧合成/事前17段の結果を本番部分に採用しない。', timing='',
        retryPolicy=args.retry_policy if args.phase == 'worker' else 'none')
    if args.phase == 'worker':
        output['pilotDecisionSha256'] = sha(run / 'pilot-decision.json')
        output['pilotReceipts'], output['pilotMeasurements'] = {}, {}
        for node in NODES:
            path = run / 'farm-pilots' / (node + '.json')
            data = json.loads(path.read_text())
            assert data['candidate_commit'] == cfg['candidate_commit'] and data['candidate_tree'] == cfg['candidate_tree']
            assert data['run'] == cfg['run'] and data['node'] == node and data['action'] == 'pilot'
            assert data['state'] == 'finished' and data['exit'] == 0 and data['plan_sha256'] == sha(plan)
            assert data['config_sha256'] == sha(args.config)
            status = data['pilot_status']
            assert status['state'] == 'finished' and status['exit'] == 0 and status['wallSeconds'] > 0
            if node == 'mpgz690edgew':
                assert status['scopeMemoryMaxBytes'] == 64 * 1024**3 and status['scopeSwapMaxBytes'] == 0
                assert type(status['scopePeakBytes']) is int and status['scopePeakBytes'] > 0
            output['pilotReceipts'][node] = sha(path)
            output['pilotMeasurements'][node] = {key: status.get(key) for key in (
                'wallSeconds', 'peakRssBytes', 'rawRssUnit', 'scopePeakBytes', 'scopeMemoryMaxBytes', 'scopeSwapMaxBytes')}
            output['pilotMeasurements'][node]['part'] = data['pilot_part']
        output['scopeDecision'] += ' 三機の正式pilot各一件だけを採用し、main/parallel/serialでは繰り返さない。'
    path = run / (args.phase + '-decision.draft.json')
    with path.open('x') as stream:
        json.dump(output, stream, ensure_ascii=False, indent=2)
        stream.write('\n')
    print(str(path) + ' を未承認で作成した。scopeDecision/timing/reviewer/dateと設計者判断を確認後、正式票へ写す。')


if __name__ == '__main__':
    main()
