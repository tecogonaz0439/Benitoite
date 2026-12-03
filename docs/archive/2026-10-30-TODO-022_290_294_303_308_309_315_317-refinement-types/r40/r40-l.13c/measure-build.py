#!/usr/bin/env python3
"""指定の time -l と、sandbox 内でも読める子プロセスの資源量を記録する。"""
import json
from pathlib import Path
import resource
import subprocess
import sys
import time

out = Path(__file__).resolve().parent
started = time.monotonic()
with (out / "build.log").open("w") as stdout, (out / "build-time.log").open("w") as stderr:
    run = subprocess.run(["/usr/bin/time", "-l", *sys.argv[1:]], stdout=stdout, stderr=stderr)
usage = resource.getrusage(resource.RUSAGE_CHILDREN)
metrics = {
    "time_command_exit": run.returncode,
    "elapsed_seconds": time.monotonic() - started,
    "maximum_resident_bytes": usage.ru_maxrss,
    "platform": sys.platform,
    "rss_source": "getrusage(RUSAGE_CHILDREN).ru_maxrss (bytes on Darwin)",
}
(out / "build-metrics.json").write_text(json.dumps(metrics, indent=2) + "\n")
print(json.dumps(metrics))
raise SystemExit(run.returncode)
