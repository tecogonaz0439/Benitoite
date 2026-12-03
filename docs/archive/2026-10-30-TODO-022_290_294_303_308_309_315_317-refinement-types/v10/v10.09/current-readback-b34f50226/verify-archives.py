#!/usr/bin/env python3
"""保存束を展開せず、同じPAX規則で全バイトを再生成して指紋を確認する。"""
import hashlib
import io
import json
from pathlib import Path
import tarfile
from artifact_access import Objects


class Sink:
    def __init__(self):
        self.digest, self.bytes = hashlib.sha256(), 0
    def write(self, value):
        self.digest.update(value)
        self.bytes += len(value)
        return len(value)


def main():
    root = Path(__file__).resolve().parent
    index = json.loads((root / 'source-index.json').read_bytes())
    objects = Objects(root, index)
    receipts = []
    for row in index['containers']:
        sink = Sink()
        members = sorted((x for x in index['files'] if x['container'] == row['path']), key=lambda x: x['path'])
        with tarfile.open(fileobj=sink, mode='w|', format=tarfile.PAX_FORMAT) as output:
            for member in members:
                raw = objects.packed(member['path'])
                info = tarfile.TarInfo(member['path'])
                info.size, info.mode, info.mtime = len(raw), 0o644, 0
                info.uid = info.gid = 0
                info.uname = info.gname = ''
                output.addfile(info, io.BytesIO(raw))
        if sink.bytes != row['bytes'] or sink.digest.hexdigest() != row['sha256']:
            raise ValueError('byte-identical reproduction differs: ' + row['path'])
        receipts.append(dict(path=row['path'], bytes=sink.bytes, sha256=sink.digest.hexdigest(), members=len(members)))
    objects.close()
    print(json.dumps(dict(archives=receipts, byte_identical_reproduction=True), ensure_ascii=False))


if __name__ == '__main__':
    main()
