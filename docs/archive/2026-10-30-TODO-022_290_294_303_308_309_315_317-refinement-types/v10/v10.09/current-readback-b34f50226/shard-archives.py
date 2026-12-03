#!/usr/bin/env python3
"""gzipの原バイトと論理名を保ち、目標サイズの決定的tarへ組み替える。"""
import argparse
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tarfile


def info(name, size):
    item = tarfile.TarInfo(name)
    item.size, item.mode, item.mtime = size, 0o644, 0
    item.uid = item.gid = 0
    item.uname = item.gname = ''
    return item


class HashWriter:
    def __init__(self):
        self.digest, self.bytes = hashlib.sha256(), 0
    def write(self, data):
        self.digest.update(data)
        self.bytes += len(data)
        return len(data)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--public', type=Path, required=True)
    p.add_argument('--history', type=Path, required=True)
    p.add_argument('--target-mib', type=int, default=56)
    p.add_argument('--maximum-mib', type=int, default=80)
    a = p.parse_args()
    root = a.public.absolute()
    if a.history.exists() or not (48 <= a.target_mib <= 64 and a.maximum_mib == 80):
        raise ValueError('history exists or unintended shard sizes')
    original_index = (root / 'source-index.json').read_bytes()
    index = json.loads(original_index)
    spec = importlib.util.spec_from_file_location('access', root / 'artifact_access.py')
    access = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(access)
    objects = access.Objects(root, index)
    groups, group, size = [], [], 0
    target = a.target_mib * 1024**2
    maximum = a.maximum_mib * 1024**2
    def total(value):
        return ((value + 1024 + 10239)//10240)*10240
    for row in sorted(index['files'], key=lambda x: x['path']):
        n = row['compressed']['bytes']
        weight = len(info(row['path'], n).tobuf(format=tarfile.PAX_FORMAT)) + ((n+511)//512)*512
        if total(weight) > maximum:
            raise ValueError('one compressed member exceeds maximum shard')
        if group and total(size + weight) > target:
            groups.append(group)
            group, size = [], 0
        group.append(row)
        size += weight
    if group:
        groups.append(group)
    receipts = []
    new_containers = {}
    for number, rows in enumerate(groups, 1):
        path = root / 'archives' / ('current-' + str(number).zfill(4) + '.tar')
        if path.exists():
            raise ValueError('shard already exists')
        with path.open('xb') as output, tarfile.open(fileobj=output, mode='w|', format=tarfile.PAX_FORMAT) as archive:
            for row in rows:
                packed = objects.packed(row['path'])
                archive.addfile(info(row['path'], len(packed)), io.BytesIO(packed))
                new_containers[row['path']] = path.relative_to(root).as_posix()
        h = hashlib.sha256()
        with path.open('rb') as source:
            for block in iter(lambda: source.read(1024*1024), b''):
                h.update(block)
        reproduce = HashWriter()
        with tarfile.open(path, 'r:') as source, tarfile.open(fileobj=reproduce, mode='w|', format=tarfile.PAX_FORMAT) as destination:
            members = source.getmembers()
            if [x.name for x in members] != [x['path'] for x in rows]:
                raise ValueError('shard member order/set differs')
            for member, row in zip(members, rows):
                packed = source.extractfile(member).read()
                if hashlib.sha256(packed).hexdigest() != row['compressed']['sha256']:
                    raise ValueError('member gzip fingerprint differs')
                destination.addfile(info(member.name, len(packed)), io.BytesIO(packed))
        if reproduce.digest.hexdigest() != h.hexdigest() or reproduce.bytes != path.stat().st_size or path.stat().st_size > maximum:
            raise ValueError('shard reproduction/size differs')
        receipts.append(dict(path=path.relative_to(root).as_posix(), bytes=path.stat().st_size, sha256=h.hexdigest(),
            members=len(rows), member_order='lexicographic', format='PAX', mtime=0, uid=0, gid=0, mode='0644',
            gzip_member_bytes_unchanged=True, byte_identical_reproduction_verified=True))
    objects.close()
    a.history.mkdir(parents=True)
    (a.history / 'source-index.before.json').write_bytes(original_index)
    old_containers = index.get('containers', [])
    unpacked = [x['path'] for x in index['files'] if 'container' not in x]
    for row in index['files']:
        row['container'] = new_containers[row['path']]
        row['member'] = row['path']
    index['containers'] = receipts
    index['container_policy'] = dict(target_bytes=target, maximum_bytes=maximum,
                                    final_remainder_may_be_smaller=True, original_and_normalized_member_fingerprints_unchanged=True)
    next_path = root / 'source-index.next.json'
    next_path.write_text(json.dumps(index, ensure_ascii=False, indent=2) + '\n')
    next_path.replace(root / 'source-index.json')
    for row in old_containers:
        source = root / row['path']
        saved = a.history / row['path']
        saved.parent.mkdir(parents=True, exist_ok=True)
        source.rename(saved)
    for name in unpacked:
        saved = a.history / 'objects' / name
        saved.parent.mkdir(parents=True, exist_ok=True)
        (root / name).rename(saved)
    result = dict(shards=receipts, count=len(receipts), total_bytes=sum(x['bytes'] for x in receipts),
                  members=len(index['files']), original_logical_paths_unchanged=True,
                  original_normalized_gzip_fingerprints_unchanged=True)
    (a.history / 'sharding.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(result, ensure_ascii=False))


if __name__ == '__main__':
    main()
