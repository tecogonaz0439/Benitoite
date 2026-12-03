#!/usr/bin/env python3
"""初回失敗後の入口を検査する。RSSの原因判定は正式retry.pyが行う。"""
import csv
import hashlib
import json
from pathlib import Path
import re

MPG = 'mpgz690edgew'
POLICY = 'rss-watch-race-once'
OK = dict(code=0, signal=None, timedOut=False)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def successful_part(part, node, identifier, plan_sha):
    status = part.get('exit', {})
    return (part.get('id') == identifier and part.get('planSha256') == plan_sha
            and part.get('environment', {}).get('worker') == node
            and set(status) == set(OK) and type(status.get('code')) is int and status['code'] == 0
            and status.get('signal') is None and status.get('timedOut') is False)


def safe(value):
    return isinstance(value, str) and re.fullmatch('[A-Za-z0-9][A-Za-z0-9_.-]*', value) is not None


def wrapper_receipts(control, node, action):
    first = control / (node + '-' + action + '.json')
    paths = [first]
    if action.startswith('retry--'):
        paths += sorted(control.glob(node + '-' + action + '.prestart-*.json'))
    return paths


def retry_stamp(root, control, node, identifier):
    """正式start前の拒否を保存して、製品retryの一回を消費しない。"""
    action = 'retry--' + identifier
    paths = wrapper_receipts(control, node, action)
    first = paths[0]
    if not first.exists() and not first.is_symlink():
        require(len(paths) == 1, '先頭を欠いたretry包み記録を拒否する')
        return first
    for marker in (root / 'attempts' / (identifier + '.started.json'), root / 'logs' / node / ('retry-' + identifier)):
        require(not marker.exists() and not marker.is_symlink(), '正式retryの開始後は再起動しない')
    for path in paths:
        data = read(path)
        require(not path.is_symlink() and data.get('state') == 'finished'
                and type(data.get('exit')) is int and data['exit'] != 0,
                '前提検査の終了拒否以外は包みの再呼出しを認めない')
    return control / (node + '-' + action + '.prestart-' + format(len(paths) + 1, '04d') + '.json')


def invocation(action, extra, old_root):
    """追加argvと一回印の識別子。解釈した文字列をshellとして実行しない。"""
    extra = list(extra)
    suffix = ''
    if action == 'retry':
        require(len(extra) == 1 and safe(extra[0]), 'retry は部分IDを一つ指定する')
        suffix = '--' + extra[0]
    elif action in ('report', 's10-audit', 'old'):
        require(len(extra) <= 1 and all(safe(x) for x in extra), '読解名は安全な一語を指定する')
        suffix = '--' + extra[0] if extra else ''
        if action == 'old':
            extra = [str(Path(old_root).expanduser().resolve()), *extra]
    elif action == 'close':
        require(len(extra) % 6 == 0, 'close は --attempt/--cause/--fix の組を指定する')
        seen = set()
        for i in range(0, len(extra), 6):
            flag, attempt, cause_flag, cause, fix_flag, fix = extra[i:i + 6]
            identifier, equal, directory = attempt.partition('=')
            require((flag, cause_flag, fix_flag) == ('--attempt', '--cause', '--fix')
                    and equal and safe(identifier) and directory.rsplit('/', 1)[-1] == identifier
                    and cause.strip() and fix.strip() and identifier not in seen,
                    'close のattempt/原因/処置が不正または重複')
            seen.add(identifier)
    else:
        require(not extra, 'この段は追加引数を取らない')
    return extra, suffix


def parts(root, node, wave=None):
    with (root / 'parts.tsv').open() as stream:
        reader = csv.DictReader(stream, delimiter='\t')
        require(reader.fieldnames == ['machine', 'wave', 'id'], 'parts.tsvの列が異なる')
        rows = list(reader)
    require(all(set(row) == {'machine', 'wave', 'id'} and all(row.values()) for row in rows), 'parts.tsvの列数が異なる')
    return [row['id'] for row in rows if row['machine'] == node and row['wave'] != 'final'
            and (wave is None or wave == row['wave'])]


def initial(root, node, worker, decision):
    require(decision.get('retryPolicy') == POLICY,
            '回復入口は承認されたRSS見張り競合方針だけに限る')
    require(worker.get('state') == 'finished' and type(worker.get('exit')) is int and worker['exit'] == 1,
            'workerの初回終了1を保存した記録が必要')


def unstarted_serial(root, node, worker, decision):
    initial(root, node, worker, decision)
    require(node == MPG, '後続serialは中央だけで実行する')
    parallel = read(root / 'logs' / node / 'parallel/status.json')
    require(parallel.get('state') == 'finished' and type(parallel.get('exit')) is int
            and parallel['exit'] == 1, '中央parallelの初回終了1が必要')
    require(not (root / 'logs' / node / 'serial').exists()
            and not (root / 'logs' / node / 'serial').is_symlink(),
            '回復serialは初回workerで未着手の場合だけ行う')


def retry_ready(root, node, identifier, worker, decision):
    initial(root, node, worker, decision)
    allowed = set(parts(root, node)) - set(parts(root, node, 'pilot'))
    require(identifier in allowed, '同じnodeの本番割当の部分だけを走り直す')
    # 初回の原本、具体的承認、競合ログ、P1、依存、timeout/OOMの禁止と一回印は
    # f-final/run.sh -> retry.py start が、製品を再起動する前に再検査する。


def adopted(root, node, identifier, decision_path):
    prefix = root / 'attempts' / identifier
    path = prefix.with_suffix('.receipt.json')
    receipt = read(path)
    part = root / ('results-' + node) / identifier / 'part.json'
    require(receipt.get('policy') == POLICY and receipt.get('decisionSha256') == sha(decision_path)
            and receipt.get('approval', {}).get('machine') == node
            and receipt['approval'].get('id') == identifier
            and receipt.get('adoptedSha256') == sha(part)
            and receipt.get('status', {}).get('state') == 'finished'
            and type(receipt['status'].get('exit')) is int and receipt['status']['exit'] == 0,
            '走り直しの正式終了票と採用部分が一致しない: ' + identifier)
    return path


def parallel_complete(root, node, worker, decision, receipt):
    unstarted_serial(root, node, worker, decision)
    identifiers = parts(root, node, 'parallel')
    require(identifiers, '中央parallel割当がない')
    plan_sha = sha(root / ('pack-' + node) / 'execution-plan.json')
    started = {p.name.removesuffix('.started.json') for p in (root / 'attempts').glob('*.started.json')}
    require(started and started <= set(identifiers), '承認されたparallel走り直しがないか割当外')
    for identifier in started:
        adopted(root, node, identifier, root / 'worker-decision.json')
        receipt(node, 'retry--' + identifier)
    for identifier in identifiers:
        data = read(root / ('results-' + node) / identifier / 'part.json')
        require(successful_part(data, node, identifier, plan_sha),
                'parallel未成功の部分がある。serialを始めない: ' + identifier)


def sealed_recovery(root, node, worker, decision, receipt):
    """serial後は初回未着手条件を別に保存し、全割当の終了を確認する。"""
    initial(root, node, worker, decision)
    if node == MPG:
        serial_status = read(root / 'logs' / node / 'serial/status.json')
        require(serial_status.get('state') == 'finished' and type(serial_status.get('exit')) is int
                and serial_status['exit'] in (0, 1), '中央serialが未終了または別の失敗')
        # 初回parallelが止まったなら後続serialは包みの一回印を必要とする。
        parallel = read(root / 'logs' / node / 'parallel/status.json')
        if parallel.get('exit') != 0:
            serial = receipt(node, 'serial')
            require(serial.get('recovery_initial_worker_sha256') == sha(root / 'farm' / (node + '-worker.json')),
                    'serialが初回失敗の原記録を参照していない')
    started = {p.name.removesuffix('.started.json') for p in (root / 'attempts').glob('*.started.json')}
    allowed = set(parts(root, node)) - set(parts(root, node, 'pilot'))
    require(started and started <= allowed, '走り直しが空または本番割当外')
    for identifier in started:
        adopted(root, node, identifier, root / 'worker-decision.json')
        receipt(node, 'retry--' + identifier)
    plan_sha = sha(root / ('pack-' + node) / 'execution-plan.json')
    for identifier in parts(root, node):
        part = read(root / ('results-' + node) / identifier / 'part.json')
        require(successful_part(part, node, identifier, plan_sha),
                '締める前に未成功の割当がある: ' + identifier)
    # 初回原ログ/木/receiptの再検証と、失敗を残した集約の受入れ判定は正式closeへ渡す。
