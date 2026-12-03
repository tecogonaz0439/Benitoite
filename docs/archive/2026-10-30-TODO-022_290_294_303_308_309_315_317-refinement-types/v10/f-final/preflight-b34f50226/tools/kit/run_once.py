#!/usr/bin/env python3
"""C1の既存f-final/run.shへ、候補の木・一回の起動・.08/三pilotの関門を添える。"""
import argparse
import csv
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time
import recovery

HERE = Path(__file__).resolve().parent
CHANGE = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
NODES = ('m1macmini', 'intelmacmini', 'mpgz690edgew')
MPG = NODES[-1]
ACTIONS = ('build', 'prepare', 'preflight17', 'pack', 'pilot', 'worker', 'retry', 'serial', 'seal-results',
           'close', 'local-controls', 'report', 's10-capture', 's10-audit', 'old')


def sha(path):
    checksum = hashlib.sha256()
    with path.open('rb') as stream:
        while block := stream.read(1024 * 1024):
            checksum.update(block)
    return checksum.hexdigest()


def read(path):
    return json.loads(path.read_text())


def require(condition, message):
    if not condition:
        raise ValueError(message)


def timestamp():
    return datetime.now(timezone.utc).isoformat()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('node', choices=NODES)
    parser.add_argument('action', choices=ACTIONS)
    parser.add_argument('extra', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    cfg = read(args.config)
    extra, suffix = recovery.invocation(args.action, args.extra, cfg['old_merged'])
    head, tree, name = cfg['candidate_commit'], cfg['candidate_tree'], cfg['run']
    require(bool(re.fullmatch('[a-f0-9]{40}', head)) and bool(re.fullmatch('[a-f0-9]{40}', tree)), 'C1の完全commit/treeが未記入')
    require(head != '5beeec48237a76ea28af6f566c295c8745fdfbb5', '旧候補CはC1として実行しない')
    require(bool(re.fullmatch('[A-Za-z0-9][A-Za-z0-9_.-]*', name)), '新規run名が不正')
    require(set(cfg['nodes']) == set(NODES), '三機の設定が揃っていない')
    machine = cfg['nodes'][args.node]
    given = machine['worktree']
    repo = Path(given).expanduser().absolute()
    require(repo.resolve() == repo and repo.is_dir(), 'C1専用の通常ディレクトリの作業木が必要')
    require(subprocess.check_output(['hostname', '-s'], text=True).strip() == machine['hostname_short'], '実機hostnameが割当と異なる')
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0')
    identity = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', 'HEAD', 'HEAD^{tree}'], env=env, text=True).splitlines()
    require(identity == [head, tree], 'C1のcommit/treeと実行作業木が異なる')
    require(not subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'status', '--porcelain=v1', '--untracked-files=all'], env=env), 'C1の作業木が清浄でない')
    reviewed = read(HERE / 'reviewed-sources.json')
    for item in reviewed['files']:
        require(sha(repo / item['path']) == item['sha256'], '机上点検後に運用の原本が変わった: ' + item['path'])
    if args.action not in ('build', 'pilot', 'worker', 'retry', 'seal-results'):
        require(args.node == MPG, 'この段は集約先だけで実行する')
    run = repo / 'target' / name
    final = repo / CHANGE / 'v10/f-final'
    control = run / 'farm'
    target = repo / 'target'

    def receipt(node, action, success=True):
        paths = recovery.wrapper_receipts(control, node, action)
        if action.startswith('retry--'):
            selected = [(p, read(p)) for p in paths]
            selected = [(p, d) for p, d in selected if d.get('state') == 'finished'
                        and type(d.get('exit')) is int and d['exit'] == 0]
            require(len(selected) == 1, '正式retryの成功した包み記録が一件でない')
            path, data = selected[0]
        else:
            path = paths[0]
            data = read(path)
        base_action, separator, label = action.partition('--')
        require(data['candidate_commit'] == head and data['candidate_tree'] == tree and data['run'] == name
                and data['config_sha256'] == sha(args.config) and data['state'] == 'finished'
                and data['node'] == node and data['action'] == base_action
                and data.get('invocation_suffix', '') == ('--' + label if separator else '')
                and type(data['exit']) is int and (data['exit'] == 0 if success else True),
                '先行段が同じC1/設定で成功していない: ' + action)
        return data

    def stage08():
        path = run / 'stage08-receipt.json'
        data = read(path)
        require(data['candidateCommit'] == head and data['candidateTree'] == tree and data['complete'] is True
                and data['noCandidateCEvidenceAdopted'] is True and data['reviewer'] and data['date'] and data['evidence'],
                'C1の.08の新規照合・再読が完了していない')
        return sha(path)

    def decision(phase):
        path = run / (phase + '-decision.json')
        data = read(path)
        require(data.get('approvalStatus') == 'approved' and data.get('candidateCommit') == head
                and data.get('candidateTree') == tree and data.get('run') == name,
                phase + 'の同じC1への明示承認がない')
        require(data.get('stage08ReceiptSha256') == stage08(), '.08の判断票が起動票と異なる')
        if phase == 'worker':
            require(data.get('approvalAuthority') == 'designer'
                    and data.get('retryPolicy') in ('none', recovery.POLICY),
                    '本番は設計者がnoneまたはrss-watch-race-onceを明示して承認する')
            for node in NODES:
                source = run / 'farm-pilots' / (node + '.json')
                pilot = read(source)
                require(pilot['candidate_commit'] == head and pilot['candidate_tree'] == tree and pilot['run'] == name
                        and pilot['node'] == node and pilot['action'] == 'pilot' and pilot['exit'] == 0
                        and pilot['state'] == 'finished' and pilot['config_sha256'] == sha(args.config), '正式pilotの三件が同じC1で揃っていない')
                require(data['pilotReceipts'][node] == sha(source), '本番判断が参照するpilotの原記録が異なる')
        return data

    previous = {'prepare': 'build', 'preflight17': 'prepare', 'pack': 'preflight17',
        'pilot': 'build', 'worker': 'pilot', 'close': 'seal-results',
        'local-controls': 'close', 'report': 'local-controls', 's10-capture': 'report',
        's10-audit': 's10-capture', 'old': 's10-audit'}
    if args.action in previous:
        preceding = previous[args.action]
        if args.action == 'old' and args.extra:
            preceding += '--' + args.extra[0]
        receipt(args.node, preceding)
    if args.action in ('s10-audit', 'old') and args.extra:
        receipt(MPG, 'report--' + args.extra[0])
    if args.action == 'build':
        require(not run.exists(), '新しい作業木とrunの出力先が必要')
        require(not any((target / part).exists() for part in ('debug', 'release', 'formal-cli', 'formal-exchange')), 'CのRust成果物をC1用targetへ複写しない')
        require(shutil.disk_usage(repo).free >= machine['minimum_free_bytes'], '計画した空き容量の余裕を下回る')
    if args.action in ('pack', 'pilot'):
        decision('pilot')
    worker_decision = None
    if args.action in ('worker', 'retry', 'serial', 'seal-results', 'close'):
        worker_decision = decision('worker')
    if args.action in ('retry', 'serial', 'seal-results'):
        worker = receipt(args.node, 'worker', success=False)
        if args.action == 'retry':
            recovery.retry_ready(run, args.node, args.extra[0], worker, worker_decision)
        elif args.action == 'serial':
            recovery.parallel_complete(run, args.node, worker, worker_decision, receipt)
        elif worker['exit'] != 0:
            recovery.sealed_recovery(run, args.node, worker, worker_decision, receipt)
    for key in ('PYTHONOPTIMIZE', 'BENITOITE_BUILD_COMMIT', 'BENITOITE_BUILD_DIRTY',
                'BENITOITE_FORMAL_MEMORY_SCOPE', 'BENITOITE_FORMAL_LAKE_WRAPPER', 'BENITOITE_FORMAL_PLAN',
                'CARGO_BUILD_TARGET', 'RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER',
                'RUSTUP_TOOLCHAIN', 'ELAN_TOOLCHAIN'):
        env.pop(key, None)
    env.update(V10_HEAD=head, V10_HOST=machine['hostname_short'], V10_RUN=name,
               V10_CARGO_TARGET=str(target), CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL='0')
    if args.action == 'build':
        env['CARGO_BUILD_JOBS'] = str(cfg['cargo_build_jobs'])
    command = ['bash', str(final / 'run.sh'), args.node, args.action]
    command.extend(extra)
    if args.action == 'preflight17':
        command = [sys.executable, '-B', str(HERE / 'preflight17.py'), '--repo', str(repo), '--run', name,
                   '--head', head, '--tree', tree]
    control.mkdir(parents=True, exist_ok=True)
    stamp = control / (args.node + '-' + args.action + suffix + '.json')
    if args.action == 'retry':
        stamp = recovery.retry_stamp(run, control, args.node, args.extra[0])
    data = dict(version=2, node=args.node, action=args.action, invocation_suffix=suffix, candidate_commit=head, candidate_tree=tree,
        run=name, config_sha256=sha(args.config), state='running', start=timestamp(), command=command,
        inherited_cargo_build_jobs=os.environ.get('CARGO_BUILD_JOBS'), effective_cargo_build_jobs=env.get('CARGO_BUILD_JOBS'))
    if args.action in ('pack', 'pilot', 'worker', 'retry', 'serial', 'seal-results', 'close'):
        phase = 'pilot' if args.action in ('pack', 'pilot') else 'worker'
        data.update(approval_record_sha256=sha(run / (phase + '-decision.json')),
                    stage08_receipt_sha256=sha(run / 'stage08-receipt.json'))
    if args.action in ('retry', 'serial') or (args.action == 'seal-results' and worker['exit'] != 0):
        data['recovery_initial_worker_sha256'] = sha(control / (args.node + '-worker.json'))
        data['recovery_policy'] = worker_decision['retryPolicy']
    if args.action == 'retry':
        data['prestart_previous_receipts_sha256'] = {p.name: sha(p)
            for p in recovery.wrapper_receipts(control, args.node, args.action + suffix) if p.exists()}
    with stamp.open('x') as stream:
        json.dump(data, stream, ensure_ascii=False, indent=2)
        stream.write('\n')
    start = time.monotonic()
    code = 127
    returned = False
    try:
        code = subprocess.run(command, cwd=repo, env=env).returncode
        returned = True
    finally:
        if returned and code == 0:
            try:
                after = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', 'HEAD', 'HEAD^{tree}'], env=env, text=True).splitlines()
                require(after == identity and not subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'status', '--porcelain=v1', '--untracked-files=all'], env=env), '実行後の候補の木または清浄性が変わった')
                if args.action == 'pilot':
                    status_path = run / 'logs' / args.node / 'pilot/status.json'
                    status = read(status_path)
                    require(status['exit'] == 0 and status['state'] == 'finished', 'pilotの原終了記録が成功していない')
                    data['pilot_status'] = status
                    data['pilot_status_sha256'] = sha(status_path)
                    data['plan_sha256'] = sha(run / ('pack-' + args.node) / 'execution-plan.json')
                    with (run / 'parts.tsv').open() as stream:
                        identifiers = [row['id'] for row in csv.DictReader(stream, delimiter='\t') if row['machine'] == args.node and row['wave'] == 'pilot']
                    require(len(identifiers) == 1, '正式pilotは各機一部分が必要')
                    path = run / ('results-' + args.node) / identifiers[0] / 'part.json'
                    part = read(path)
                    require(part['planSha256'] == data['plan_sha256'] and part['id'] == identifiers[0], '正式pilotのpartが同じ計画の割当を指していない')
                    data['pilot_part'] = dict(id=part['id'], sha256=sha(path), wall_nanos=part['wallNanos'],
                        input_count=len(part['keys']), input_weight=sum(3 if key['group'] == 'random' else 1 for key in part['keys']))
            except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
                code = 2
                data['post_readback_error'] = str(error)
        data.update(state='finished' if returned else 'interrupted', end=timestamp(),
                    exit=code if returned else None, wall_seconds=time.monotonic() - start)
        stamp.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')
    return code


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        raise SystemExit('C1の起動前提を満たさない: ' + str(error))
