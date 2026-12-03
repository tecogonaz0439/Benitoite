#!/usr/bin/env python3
"""C3準備のディスク/cache/同時負荷だけを読む。作成・削除・buildなし。"""
from datetime import datetime,timezone
import json
from pathlib import Path
import shutil
import subprocess
import sys

node=sys.argv[1]
assert node in ('m1macmini','intelmacmini','mpgz690edgew')
base=Path.home()/'src/benitoite-m014'
def command(argv):
    p=subprocess.run(argv,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    return dict(argv=argv,exit=p.returncode,stdout=p.stdout,stderr=p.stderr)
facts=dict(node=node,utc=datetime.now(timezone.utc).isoformat(),base_free_bytes=shutil.disk_usage(base).free,
           c3_worktree_exists=(base/'v10-c3-formal').exists(),c2_cache=[],volumes=[],commands=[])
for rel in ['v10-c2-formal/formal/.lake','v10-c2-formal/target','v10-c2-change/formal/.lake','v10-c2-change/target',
            'v10-c2-release/formal/.lake','v10-c2-release/target']:
    path=base/rel
    if path.exists():facts['c2_cache'].append(dict(path=rel,du=command(['du','-sk',str(path)])))
for p in [Path('/'),Path('/mnt'),Path('/media'),Path('/srv'),Path('/scratch'),Path('/data'),Path('/home'),Path('/var/tmp')]:
    if p.exists():
        candidates=[p]+([x for x in p.iterdir() if x.is_dir()] if str(p) in ('/mnt','/media','/srv','/data','/scratch') else [])
        for q in candidates:
            try:
                usage=shutil.disk_usage(q);facts['volumes'].append(dict(path=str(q),total=usage.total,used=usage.used,free=usage.free))
            except OSError as error:facts['volumes'].append(dict(path=str(q),error=str(error)))
facts['commands']+=[command(['df','-k',str(base)]),command(['df','-i',str(base)]),command(['hostname','-s']),command(['uname','-a'])]
if sys.platform.startswith('linux'):
    facts['commands']+=[command(['lsblk','-b','-o','NAME,SIZE,FSTYPE,MOUNTPOINTS']),command(['findmnt','-rn','-o','SOURCE,TARGET,FSTYPE']),
                       command(['free','-b']),command(['ps','-eo','pid,ppid,pcpu,pmem,comm'])]
else:
    facts['commands']+=[command(['sysctl','hw.memsize','vm.swapusage']),command(['ps','-axo','pid,ppid,pcpu,pmem,comm'])]
print(json.dumps(facts,ensure_ascii=False))
