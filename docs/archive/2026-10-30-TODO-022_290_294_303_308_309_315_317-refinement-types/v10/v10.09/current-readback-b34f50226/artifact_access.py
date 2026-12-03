"""個別 gzip または決定的 tar の member を、公開索引の指紋で読む。"""
import gzip
import hashlib
from pathlib import Path
import tarfile


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


class Objects:
    def __init__(self, root, index):
        self.root = Path(root)
        self.by_path = {x['path']: x for x in index['files']}
        self.tars = {}
        for item in index.get('containers', []):
            path = self.root / item['path']
            h = hashlib.sha256()
            with path.open('rb') as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b''):
                    h.update(block)
            if path.stat().st_size != item['bytes'] or h.hexdigest() != item['sha256']:
                raise ValueError('container fingerprint differs')
            tar = tarfile.open(path, 'r:')
            expected = {x['member'] for x in index['files'] if x.get('container') == item['path']}
            members = tar.getmembers()
            if len(members) != item['members'] or {x.name for x in members} != expected or any(not x.isfile() for x in members):
                raise ValueError('container member set differs')
            self.tars[item['path']] = tar

    def packed(self, logical_name):
        item = self.by_path[logical_name]
        if 'container' in item:
            packed = self.tars[item['container']].extractfile(item['member']).read()
        else:
            path = self.root / logical_name
            if path.resolve() != path or not path.is_file():
                raise ValueError('public object path')
            packed = path.read_bytes()
        if dict(bytes=len(packed), sha256=sha(packed)) != item['compressed']:
            raise ValueError('compressed member fingerprint differs')
        return packed

    def get(self, logical_name):
        item = self.by_path[logical_name]
        packed = self.packed(logical_name)
        raw = gzip.decompress(packed)
        if dict(bytes=len(raw), sha256=sha(raw)) != item['normalized']:
            raise ValueError('normalized content fingerprint differs')
        return raw

    def close(self):
        for archive in self.tars.values():
            archive.close()
