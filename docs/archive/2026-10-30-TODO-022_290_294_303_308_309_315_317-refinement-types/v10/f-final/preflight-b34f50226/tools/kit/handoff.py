#!/usr/bin/env python3
"""親が配布する既存pack/結果を、新規アーカイブと新規受信先だけで渡す。製品は起動しない。"""
import argparse
import hashlib
import json
import re
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import sys
import tarfile

CHANGE = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
NODES = ('m1macmini', 'intelmacmini', 'mpgz690edgew')


def sha(path):
    checksum = hashlib.sha256()
    with path.open('rb') as stream:
        while block := stream.read(1024 * 1024):
            checksum.update(block)
    return checksum.hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def names(kind, node, retries=None):
    if kind == 'pack':
        return ['pack-' + node, 'pack-' + node + '.tree.json', 'parts.tsv',
                'allocations.json', 'scripts.tree.json', 'body-limits.json',
                'pilot-decision.json', 'stage08-receipt.json']
    selected = ['results-' + node, 'results-' + node + '.tree.json', 'results-' + node + '.retries.json']
    for identifier, digest in sorted((retries or {}).items()):
        require(re.fullmatch('[A-Za-z0-9][A-Za-z0-9_.-]*', identifier) is not None
                and re.fullmatch('[a-f0-9]{64}', digest) is not None, '走り直しのID/指紋が不正')
        selected += ['attempts/' + identifier + ending for ending in ('', '.json', '.started.json', '.tree.json', '.receipt.json')]
    require(len(set(selected)) == len(selected), '走り直しの配布ルートが衝突する')
    return selected


def verify_attempts(root, node, retries, scripts, repo):
    """受け渡し時も初回の全バイトと正式終了票の目録を検査する。原因の再判定はclose。"""
    for identifier, digest in retries.items():
        prefix = root / 'attempts' / identifier
        receipt_path = prefix.with_suffix('.receipt.json')
        require(sha(receipt_path) == digest, '走り直しの正式終了票のSHAが異なる')
        record = json.loads(receipt_path.read_text())
        require(record['approval']['id'] == identifier and record['approval']['machine'] == node,
                '走り直しの機械またはIDが異なる')
        subprocess.check_call([sys.executable, '-B', str(scripts / 'observe.py'), 'check',
                               str(prefix), str(prefix.with_suffix('.tree.json'))], cwd=repo)


def files(root, selected):
    result = []
    for name in selected:
        path = root / name
        require(path.exists() and not path.is_symlink(), '通常の新規資料だけを送る: ' + name)
        candidates = [path] if path.is_file() else sorted(path.rglob('*'))
        for item in candidates:
            require(not item.is_symlink(), 'symlinkは配布しない: ' + str(item))
            if item.is_file():
                result.append(dict(path=item.relative_to(root).as_posix(), bytes=item.stat().st_size, sha256=sha(item)))
            else:
                require(item.is_dir(), '通常ファイルまたはディレクトリが必要')
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('action', choices=('create', 'receive'))
    parser.add_argument('kind', choices=('pack', 'results'))
    parser.add_argument('node', choices=NODES)
    parser.add_argument('--archive', type=Path, required=True)
    parser.add_argument('--sha256', help='受信時は送信側で確定したアーカイブSHAを必ず指定する')
    args = parser.parse_args()
    cfg = json.loads(args.config.read_text())
    owner = ('mpgz690edgew' if args.action == 'create' else args.node) if args.kind == 'pack' else (
        args.node if args.action == 'create' else 'mpgz690edgew')
    repo = Path(cfg['nodes'][owner]['worktree']).expanduser().resolve()
    root = repo / 'target' / cfg['run']
    scripts = repo / CHANGE / 'v10/f-final'
    retries = {}
    if args.action == 'create' and args.kind == 'results':
        retries = json.loads((root / ('results-' + args.node + '.retries.json')).read_text())
        require(isinstance(retries, dict), '走り直しの目録がobjectでない')
    selected = names(args.kind, args.node, retries)
    archive = args.archive.expanduser().absolute()
    envelope = dict(version=1, kind=args.kind, node=args.node, candidate_commit=cfg['candidate_commit'],
                    candidate_tree=cfg['candidate_tree'], run=cfg['run'], config_sha256=sha(args.config))
    if args.action == 'create':
        verify_attempts(root, args.node, retries, scripts, repo)
        envelope['roots'] = selected
        envelope['files'] = files(root, selected)
        # tarfile自体のxモードと追加台帳のxモードの両方で上書きを拒否する。
        inventory = root / ('handoff-' + args.kind + '-' + args.node + '.json')
        with inventory.open('x') as stream:
            json.dump(envelope, stream, ensure_ascii=False, indent=2)
            stream.write('\n')
        with tarfile.open(archive, 'x') as target:
            target.add(inventory, arcname='handoff.json', recursive=False)
            for name in selected:
                target.add(root / name, arcname=name)
        print(json.dumps(dict(archive=str(archive), bytes=archive.stat().st_size, sha256=sha(archive)), ensure_ascii=False))
        return
    require(args.sha256 is not None and sha(archive) == args.sha256, '送信側のアーカイブSHAが一致しない')
    stage = root / ('receive-' + args.kind + '-' + args.node)
    stage.mkdir(exist_ok=False)
    with tarfile.open(archive, 'r:') as source:
        members = source.getmembers()
        descriptions = [m for m in members if m.name == 'handoff.json']
        require(len(descriptions) == 1 and descriptions[0].isfile(), '配布台帳が一つでない')
        observed = json.load(source.extractfile(descriptions[0]))
        require(all(observed[key] == value for key, value in envelope.items()), 'C1/設定/配布先/資料の種類が異なる')
        if args.kind == 'results':
            manifests = [m for m in members if m.name == 'results-' + args.node + '.retries.json']
            require(len(manifests) == 1 and manifests[0].isfile(), '走り直し目録が一つでない')
            retries = json.load(source.extractfile(manifests[0]))
            require(isinstance(retries, dict), '走り直しの目録がobjectでない')
        selected = names(args.kind, args.node, retries)
        require(observed['roots'] == selected, '配布ルートが正式走り直しの目録と異なる')
        seen = set()
        for member in members:
            path = PurePosixPath(member.name)
            require(not path.is_absolute() and '..' not in path.parts and member.name not in seen,
                    '絶対パス/上位パス/重複のアーカイブを拒否する')
            require(str(path) == member.name.rstrip('/'), '同じ受信パスを別表記で重ねない')
            require(member.isfile() or member.isdir(), 'symlink/hardlink/特殊ファイルを受信しない')
            require(member.name == 'handoff.json' or any(member.name == name or member.name.startswith(name + '/') for name in selected),
                    '想定外の配布ルート')
            seen.add(member.name)
        # 上で全memberを検査済み。Python 3.9にも同じ規則を適用する。
        source.extractall(stage, members=members)
    require(files(stage, selected) == observed['files'], '受信した全ファイルのbytes/SHA/順序が一致しない')
    verify_attempts(stage, args.node, retries, scripts, repo)
    prefix = ('pack-' if args.kind == 'pack' else 'results-') + args.node
    subprocess.check_call([sys.executable, '-B', str(scripts / 'observe.py'), 'check',
                           str(stage / prefix), str(stage / (prefix + '.tree.json'))], cwd=repo)
    dest = root if args.kind == 'pack' else root / 'incoming'
    dest.mkdir(exist_ok=True)
    require(all(not (dest / name).exists() and not (dest / name).is_symlink() for name in selected),
            '同じ配布物/結果を上書きしない。全体を点検して停止する')
    for name in selected:
        (dest / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(stage / name), str(dest / name))
    with (stage / 'received.json').open('x') as stream:
        json.dump(dict(envelope, archive_sha256=args.sha256, installed=str(dest), state='finished'), stream, ensure_ascii=False, indent=2)
        stream.write('\n')
    print(str(stage / 'received.json'))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, tarfile.TarError, subprocess.CalledProcessError) as error:
        raise SystemExit('C1の受け渡しを停止した: ' + str(error))
