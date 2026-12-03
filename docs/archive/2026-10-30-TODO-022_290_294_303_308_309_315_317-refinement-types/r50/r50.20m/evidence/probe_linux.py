import os, subprocess, sys, time
def run(argv):
    p = subprocess.Popen(argv, start_new_session=True)
    _, status, ru = os.wait4(p.pid, 0)
    p.returncode = 0
    return os.waitstatus_to_exitcode(status), ru.ru_maxrss
alloc = "import sys; n=int(sys.argv[1]); b=bytearray(n); b[::4096]=b'x'*len(b[::4096]); print('ok', n)"
for mb in (32, 100, 200):
    for label, pre in (("bare", []), ("scope", ["systemd-run","--user","--scope","-q","--unit=r50m-probe-%d"%mb,"-p","MemoryMax=64M","-p","MemorySwapMax=0"])):
        code, rss = run([*pre, sys.executable, "-c", alloc, str(mb*1024*1024)])
        print(label, mb, "exit", code, "ru_maxrss KiB", rss, flush=True)
        if label == "scope":
            r = subprocess.run(["systemctl","--user","show","-p","Result,ActiveState,LoadState","r50m-probe-%d.scope"%mb], capture_output=True, text=True)
            print("  unit:", r.stdout.replace("\n"," "), r.stderr.strip())
            subprocess.run(["systemctl","--user","reset-failed","r50m-probe-%d.scope"%mb], capture_output=True)
