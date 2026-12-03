#!/usr/bin/env python3
"""C3専用の新しい運用控えだけを設置する。旧kit・旧木を変更しない。"""
import hashlib
import io
import json
from pathlib import Path
import tarfile

ops=Path.home()/'src/benitoite-m014/v10-c3-ops'
archive=ops/'farm-operators-37260a4978d90bda.tgz'
raw=archive.read_bytes()
assert hashlib.sha256(raw).hexdigest()=='37260a4978d90bda26ecdc6d02a7ab9b5aae701c6bb5eefc54e899aa6e7c0855'
kit=ops/'farm-kit-73bd316a807ce908';cfg=ops/'farm-config-a0c47687760c11f7.json'
assert not kit.exists() and not kit.is_symlink() and not cfg.exists() and not cfg.is_symlink()
with tarfile.open(fileobj=io.BytesIO(raw),mode='r:gz') as tar:
    members=tar.getmembers();assert len(members)==11 and len(set(m.name for m in members))==11
    data={}
    for member in members:
        assert member.isfile() and not member.name.startswith('/') and '..' not in Path(member.name).parts
        data[member.name]=tar.extractfile(member).read()
assert hashlib.sha256(data['farm/package-manifest.json']).hexdigest()=='73bd316a807ce90852b481a8039259bd970135d6ae18e3ec693ce1aa51c3106d'
assert hashlib.sha256(data['config.json']).hexdigest()=='a0c47687760c11f798e066a7575461d413283c3049edb2440190cc8141a8eb24'
manifest=json.loads(data['farm/package-manifest.json'])
assert set(data)=={'farm/'+r['path'] for r in manifest['operational_files']}|{'farm/package-manifest.json','config.json'}
for row in manifest['operational_files']:
    b=data['farm/'+row['path']];assert len(b)==row['bytes'] and hashlib.sha256(b).hexdigest()==row['sha256']
kit.mkdir();(kit/'farm').mkdir()
for name,b in data.items():
    target=cfg if name=='config.json' else kit/name
    with target.open('xb') as out:out.write(b)
print(json.dumps(dict(kit=kit.name,config=cfg.name,operational_files=len(manifest['operational_files']),old_files_modified=False)))
