"""workの既定Leanビルドを指定のロックへ渡し、内側の終了値と資源を保存する。"""
import argparse
import json
import os
from pathlib import Path
import resource
import shlex
import shutil
import subprocess
import time

p = argparse.ArgumentParser()
p.add_argument('repo', type=Path)
p.add_argument('output', type=Path)
p.add_argument('lock_script', type=Path)
p.add_argument('lock_dir', type=Path)
a = p.parse_args()
a.output.mkdir(parents=True, exist_ok=True)
real_lake = shutil.which('lake')
assert real_lake
shim = a.output / 'D4f-shim'
shim.mkdir(exist_ok=True)
script = shim / 'lake'
script.write_text('#!/bin/sh\n'
                  'if [ "${D4F_IN_LOCK:-}" = 1 ]; then\n'
                  f'  exec {shlex.quote(real_lake)} "$@"\nfi\n'
                  'export D4F_IN_LOCK=1\n'
                  f'exec {shlex.quote(str(a.lock_script))} codex "$@"\n')
script.chmod(0o755)
env = dict(os.environ, PATH=str(shim) + os.pathsep + os.environ['PATH'],
           LAKE_LOCK_DIR=str(a.lock_dir))
command = ['bash', 'scripts/check.sh', '--level', 'work', '--base',
           '62a48dc7764afc35ad91398aa734639da6b36f2f', '--only', 'formal_build']
start = time.monotonic()
with (a.output / 'D4f-final-work.log').open('w') as log:
    r = subprocess.run(command, cwd=a.repo, env=env, stdout=log, stderr=subprocess.STDOUT)
u = resource.getrusage(resource.RUSAGE_CHILDREN)
result = {'command': command, 'exit': r.returncode, 'seconds': time.monotonic()-start,
          'maxrss_bytes': u.ru_maxrss, 'user_seconds': u.ru_utime, 'system_seconds': u.ru_stime,
          'real_lake': real_lake, 'shim': script.read_text()}
(a.output / 'D4f-final-resource.json').write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps(result))
raise SystemExit(r.returncode)
