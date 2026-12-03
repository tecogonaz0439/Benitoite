"""R50.20tf 軽-4: 打ち切りで、台本と別のセッションの子孫が全て止まり、scope が残らないことを実測する。

使い方: python3 -B probe_timeout.py <作業木の scripts/check>
台本は子を別のセッションで起動し、その子がさらに孫を別のセッションで起動する（formal_plan の _execute の子と
同じ起動の仕方）。三つのプロセスの PID を記録し、formal_plan._run_child の打ち切りの後に生き残りを数える。
上限なし・上限つき（Linux は cgroup、macOS は見張り）・見張りの三通りで走らせる。
"""
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, sys.argv[1])
import formal_plan as fp  # noqa: E402

LEVEL = '''
import subprocess, sys, time
depth, pids = int(sys.argv[1]), sys.argv[2]
open(pids, "a").write(f"{__import__('os').getpid()}\\n")
if depth > 0:
    subprocess.Popen([sys.executable, __file__, str(depth - 1), pids], start_new_session=True)
time.sleep(120)
'''


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    # 親を失って reaper を待つゾンビは止まったものとして数える。
    state = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return bool(state) and not state.startswith("Z")


with tempfile.TemporaryDirectory(prefix="r50tf-probe-") as temporary:
    root = Path(temporary)
    script = root / "level.py"
    script.write_text(LEVEL, encoding="utf-8")
    linux = sys.platform.startswith("linux")
    for number, (label, method, limit) in enumerate((("unlimited", None, None),
                                 ("cgroup" if linux else "watch", None, 512 * 1024**2),
                                 ("watch", "watch", 512 * 1024**2))):
        pids = root / f"{number}-{label}.pids"
        start = time.monotonic()
        with (root / f"{number}-{label}.log").open("wb") as stream:
            exit_, peak, stop = fp._run_child([sys.executable, script, "2", pids], None, None, stream, 3, limit,
                                              method=method)
        elapsed = time.monotonic() - start
        time.sleep(0.5)
        recorded = [int(line) for line in pids.read_text().split()]
        survivors = [pid for pid in recorded if alive(pid)]
        # scope の残りは、生き残りを止める前に数える（生き残りが scope を生かし続けるため）。
        units = ""
        if linux:
            units = subprocess.run(["systemctl", "--user", "list-units", "--all", "--no-legend", "benitoite-formal-*"],
                                   capture_output=True, text=True).stdout.strip()
        for pid in survivors:
            os.kill(pid, 9)
        print(json.dumps(dict(case=label, exit=exit_, stop=stop, seconds=round(elapsed, 2), processes=len(recorded),
                              survivors=len(survivors), leftoverUnits=units)), flush=True)
