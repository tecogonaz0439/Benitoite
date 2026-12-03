"""formal/ から実行し、lake自体の終了値とwait4の資源使用量を記録する。"""
import json
import os
import subprocess
import sys
import time

started = time.monotonic()
process = subprocess.Popen(['lake', 'build'])
_, status, usage = os.wait4(process.pid, 0)
process.returncode = os.waitstatus_to_exitcode(status)
print('LMR_BUILD_MEASUREMENT ' + json.dumps({
    'lake_exit': process.returncode,
    'wall_seconds': round(time.monotonic() - started, 3),
    'ru_maxrss': usage.ru_maxrss,
    'ru_maxrss_unit': 'bytes' if sys.platform == 'darwin' else 'platform-dependent',
    'source': 'os.wait4(lake_pid)',
}), flush=True)
sys.exit(process.returncode)
