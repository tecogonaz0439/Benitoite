import os, subprocess, sys, time
alloc = "import sys,time; n=int(sys.argv[1]); b=bytearray(n); b[::4096]=b'x'*len(b[::4096]); time.sleep(float(sys.argv[2]))"
# 親（小さい）が子（200 MiB）を起動して待つ。親を wait4 したときの ru_maxrss を見る。
parent = f"import subprocess,sys; subprocess.run([sys.executable,'-c',{alloc!r},str(200*1024*1024),'0'])"
p = subprocess.Popen([sys.executable, "-c", parent], start_new_session=True)
_, st, ru = os.wait4(p.pid, 0); p.returncode = 0
print("descendant 200MiB: ru_maxrss", ru.ru_maxrss)
# ps -g でグループの常駐量を読む
p = subprocess.Popen([sys.executable, "-c", f"import subprocess,sys; subprocess.run([sys.executable,'-c',{alloc!r},str(150*1024*1024),'3'])"], start_new_session=True)
time.sleep(1.5)
r = subprocess.run(["ps", "-o", "pid=,pgid=,rss=", "-g", str(p.pid)], capture_output=True, text=True)
print("ps -g:", r.returncode, r.stdout.strip().replace("\n", " | "))
_, st, ru = os.wait4(p.pid, 0); p.returncode = 0
r = subprocess.run(["ps", "-o", "rss=", "-g", str(p.pid)], capture_output=True, text=True)
print("ps -g after exit:", r.returncode, repr(r.stdout), sys.platform)
