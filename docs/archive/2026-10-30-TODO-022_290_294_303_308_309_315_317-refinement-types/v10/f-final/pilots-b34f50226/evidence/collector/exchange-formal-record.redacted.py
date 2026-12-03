"""三機の正式な小試行の記録を回収し、確認済みの判断票を同じ run に渡す。"""
import argparse
import base64
from collections import Counter
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
import tempfile


from pilot_gate import COMMIT, TREE, RUN, CONFIG, NODES, load
HERE = Path(__file__).resolve().parent
BINDING = None
REMOTE_ROOT = "Path.home() / 'src/benitoite-m014/v10-c3-formal/target/f-final-c3-20261202'"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, description):
    if not ok:
        raise ValueError(description)


def remote(node, script, args, data):
    command = ' '.join(shlex.quote(token) for token in ['python3', '-B', '-c', script, *args])
    return subprocess.check_output(['ssh', '-o', 'BatchMode=yes', node, command], input=data)


def save_json(path, value):
    with path.open('x') as f:
        json.dump(value, f, ensure_ascii=False, indent=2)
        f.write('\n')


READ_PILOT = '''
from pathlib import Path
import base64, hashlib, json, shutil, sys
node, part = sys.argv[1:]
root = ''' + REMOTE_ROOT + '''
names = {'wrapper.json': 'farm/' + node + '-pilot.json',
         'status.json': 'logs/' + node + '/pilot/status.json',
         'memory.json': 'logs/' + node + '/pilot/memory.json',
         'stage.log': 'logs/' + node + '/pilot/stage.log',
         'part.json': 'results-' + node + '/' + part + '/part.json',
         'pilot-decision.json': 'pilot-decision.json',
         'stage08-receipt.json': 'stage08-receipt.json', 'parts.tsv': 'parts.tsv'}
reply = {'files': {}, 'freeBytes': shutil.disk_usage(root).free}
for key, name in names.items():
    p = root / name
    if p.is_symlink() or not p.is_file():
        raise ValueError(name)
    data = p.read_bytes()
    reply['files'][key] = {'source': name, 'bytes': len(data),
        'sha256': hashlib.sha256(data).hexdigest(), 'data': base64.b64encode(data).decode()}
print(json.dumps(reply))
'''


def pilot(args):
    node = args.node
    part_id = BINDING['pilots'][node]['id']
    destination = HERE / 'observed' / node
    require(not destination.exists(), '同じ機械の小試行は回収済み')
    reply = json.loads(remote(node, READ_PILOT, [node, part_id], b''))
    destination.parent.mkdir(exist_ok=True)
    stage = Path(tempfile.mkdtemp(prefix=node + '-', dir=destination.parent))
    metadata = {}
    for name in ('wrapper.json', 'status.json', 'memory.json', 'stage.log', 'part.json', 'pilot-decision.json', 'stage08-receipt.json', 'parts.tsv'):
        item = reply['files'][name]
        data = base64.b64decode(item['data'], validate=True)
        require(sha(data) == item['sha256'] and len(data) == item['bytes'], name)
        (stage / name).write_bytes(data)
        metadata[name] = {k: item[k] for k in ('source', 'bytes', 'sha256')}
    wrapper, status, part = [json.loads((stage / name).read_bytes()) for name in ('wrapper.json', 'status.json', 'part.json')]
    require((wrapper['node'], wrapper['action'], wrapper['candidate_commit'], wrapper['candidate_tree'], wrapper['run'])
            == (node, 'pilot', COMMIT, TREE, RUN), '候補・木・小試行の同一性')
    require(wrapper['state'] == status['state'] == 'finished' and wrapper['exit'] == status['exit'] == 0, '小試行の終了')
    require(type(wrapper['exit']) is int and type(status['exit']) is int, '終了の型')
    command = status['command']
    for flag, value in (('--jobs', '1'), ('--part', part_id), ('--machine', node)):
        require(command.count(flag) == 1 and command[command.index(flag) + 1] == value, '正式pilotの引数: ' + flag)
    memory = json.loads((stage / 'memory.json').read_bytes())
    require(type(memory['code']) is int and memory['code'] == 0, '監視器の原終了')
    require(all(memory[k] == status[k] for k in ('peakRssBytes', 'cgroup', 'scopePeakBytes',
                'scopeMemoryMaxBytes', 'scopeSwapMaxBytes')), '原statusとmemoryの値')
    require(wrapper['plan_sha256'] == part['planSha256'] == BINDING['planSha256'] and wrapper['config_sha256'] == CONFIG, '準備した計画と構成')
    require((wrapper['pilot_status'], wrapper['pilot_status_sha256']) == (status, metadata['status.json']['sha256']), '原終了票')
    require(wrapper['approval_record_sha256'] == metadata['pilot-decision.json']['sha256'] == args.pilot_sha256, '担当の試行判断')
    require(wrapper['stage08_receipt_sha256'] == metadata['stage08-receipt.json']['sha256'] == args.stage08_sha256, '.08の根拠')
    require(metadata['parts.tsv']['sha256'] == BINDING['partsSha256'], '三機の固定配分')
    require((wrapper['pilot_part']['id'], wrapper['pilot_part']['sha256'], wrapper['pilot_part']['wall_nanos'])
            == (part_id, metadata['part.json']['sha256'], part['wallNanos']), '小試行の部分')
    groups = Counter(k['group'] for k in part['keys'])
    require(part['exit'] == {'code': 0, 'signal': None, 'timedOut': False}, '部分の原終了が成功していない')
    require(part['id'] == part_id and sum(groups.values()) == wrapper['pilot_part']['input_count']
            == BINDING['pilots'][node]['planned_input_count'], '小試行の入力数')
    require(sum(3 if key['group'] == 'random' else 1 for key in part['keys'])
            == wrapper['pilot_part']['input_weight'], '実入力と見積り用weight')
    if node == 'mpgz690edgew':
        require(status['scopeMemoryMaxBytes'] == 64 * 1024**3 and status['scopeSwapMaxBytes'] == 0
                and isinstance(status['scopePeakBytes'], int) and status['scopePeakBytes'] > 0, '正式 scope の実効値')
    record = {'candidate': COMMIT, 'node': node, 'part': wrapper['pilot_part'], 'groups': dict(groups),
              'stage': {k: status[k] for k in ('wallSeconds', 'peakRssBytes', 'rawRssUnit', 'scopePeakBytes',
                                                 'scopeMemoryMaxBytes', 'scopeSwapMaxBytes') if k in status},
              'freeBytes': reply['freeBytes'], 'files': metadata}
    save_json(stage / 'readback.json', record)
    stage.rename(destination)
    print(json.dumps({k: v for k, v in record.items() if k != 'files'}, ensure_ascii=False))


WRITE = '''
from pathlib import Path
import hashlib, os, sys, tempfile
root = ''' + REMOTE_ROOT + '''
name, expected = sys.argv[1:]
data = sys.stdin.buffer.read()
if hashlib.sha256(data).hexdigest() != expected:
    raise ValueError('送信と受信の指紋')
dest = root / name
if dest.parent != root:
    dest.parent.mkdir(exist_ok=True)
if dest.parent.resolve() != dest.parent or dest.is_symlink():
    raise ValueError('判断票の置き場')
if not dest.exists():
    with tempfile.NamedTemporaryFile(dir=dest.parent, prefix='.incoming-', delete=False) as f:
        f.write(data)
        staged = Path(f.name)
    try:
        try:
            os.link(staged, dest)
        except FileExistsError:
            pass
    finally:
        staged.unlink()
if dest.is_symlink() or dest.read_bytes() != data:
    raise ValueError('同名の異なる記録がある')
print(str(len(data)) + ' ' + hashlib.sha256(dest.read_bytes()).hexdigest())
'''


def send(args):
    raw = args.file.read_bytes()
    require(sha(raw) == args.sha256, '送信する原本の指紋')
    document = json.loads(raw)
    if args.name.startswith('farm-pilots/'):
        node = Path(args.name).stem
        require((document['candidate_commit'], document['candidate_tree'], document['node'], document['run'],
                 document['action'], document['state'], document['exit'], document['config_sha256'], document['plan_sha256'])
                == (COMMIT, TREE, node, RUN, 'pilot', 'finished', 0, CONFIG, BINDING['planSha256']), '成功した当該機の小試行')
    elif args.name == 'stage08-receipt.json':
        require(args.node == NODES[-1] and (document['candidateCommit'], document['candidateTree']) == (COMMIT, TREE)
                and document['complete'] is True and document['evidence'], '.08局所完了の根拠')
    else:
        phase = args.name.split('-')[0]
        require(phase == 'pilot', '本番・retryの判断票は扱わない')
        require((document['candidateCommit'], document['candidateTree'], document['run'], document['planSha256'],
                 document['approvalStatus']) == (COMMIT, TREE, RUN, BINDING['planSha256'], 'approved'), '確認済みの起動票')
        require(document['approvalAuthority'] == ('operator' if phase == 'pilot' else 'designer'), '承認者')
    require(args.node == NODES[-1], '前提票と試行票の受渡し先は中央だけ')
    confirmation = remote(args.node, WRITE, [args.name, args.sha256], raw).decode().strip()
    require(confirmation == str(len(raw)) + ' ' + args.sha256, '受け手で確定した指紋')
    print(args.node, args.name, confirmation)


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='action', required=True)
    get = sub.add_parser('pilot')
    get.add_argument('node', choices=NODES)
    get.add_argument('pilot_sha256')
    get.add_argument('stage08_sha256')
    put = sub.add_parser('send')
    put.add_argument('node', choices=NODES)
    put.add_argument('name', choices=['stage08-receipt.json', 'pilot-decision.json',
                                     *['farm-pilots/' + n + '.json' for n in NODES]])
    put.add_argument('file', type=Path)
    put.add_argument('sha256')
    args = cli.parse_args()
    BINDING = load()
    (pilot if args.action == 'pilot' else send)(args)
