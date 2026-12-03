"""中断と時間上限で子を終了し、計時の末尾を残すことを実プロセスで検査する。"""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--raw-dir',required=True,type=Path)
a=p.parse_args()
a.raw_dir.mkdir(parents=True,exist_ok=True)
runner=Path(__file__).with_name('run-command.py')
def result(path):
    match=re.search(r'^A1_MEASUREMENT (.+)$',path.read_text(),re.M)
    assert match,path
    return json.loads(match[1])
log=a.raw_dir/'B5-command-interrupt-child.log'
log.unlink(missing_ok=True)
proc=subprocess.Popen([sys.executable,str(runner),'--log',str(log),'--',sys.executable,'-c','import time; time.sleep(2)'],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
deadline=time.monotonic()+5
while not log.exists() or 'COMMAND_PID' not in log.read_text():
    assert time.monotonic()<deadline,'child did not start'
    time.sleep(0.01)
os.kill(proc.pid,signal.SIGINT)
out,err=proc.communicate(timeout=6)
assert proc.returncode==130,(proc.returncode,out,err)
r=result(log)
assert r['interrupted'] and not r['timeout'] and r['exit']==-signal.SIGTERM,r
print('SIGINTで子をSIGTERMにより終了・回収し、計時を保存、親の終了130: OK')
log=a.raw_dir/'B5-command-timeout-child.log'
proc=subprocess.run([sys.executable,str(runner),'--timeout','1','--log',str(log),'--',sys.executable,'-c','import time; time.sleep(2)'],capture_output=True,text=True,timeout=6)
assert proc.returncode==124,(proc.returncode,proc.stdout,proc.stderr)
r=result(log)
assert r['timeout'] and not r['interrupted'] and r['exit']==-signal.SIGTERM,r
print('1秒の上限で子をSIGTERMにより終了・回収し、計時を保存、親の終了124: OK')
