"""コマンドの40分上限、終了値、資源使用量を記録する（cwdは呼出元）。"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--log", required=True)
parser.add_argument("--timeout", type=int, default=2400)
parser.add_argument("command", nargs=argparse.REMAINDER)
args = parser.parse_args()
command = args.command[1:] if args.command[:1] == ["--"] else args.command
start = time.monotonic()
with open(args.log, "w") as log:
    process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT,
                               start_new_session=True)
    timed_out = False
    interrupted_at = None
    def interrupt(signum, frame):
        global interrupted_at
        interrupted_at = time.monotonic()
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    signal.signal(signal.SIGINT, interrupt)
    signal.signal(signal.SIGTERM, interrupt)
    log.write("COMMAND_PID " + str(process.pid) + "\n")
    log.flush()
    while True:
        pid, status, usage = os.wait4(process.pid, os.WNOHANG)
        if pid:
            break
        if not timed_out and time.monotonic() - start >= args.timeout:
            timed_out = True
            os.killpg(process.pid, signal.SIGTERM)
        if ((timed_out and time.monotonic() - start >= args.timeout + 5) or
                (interrupted_at is not None and time.monotonic() >= interrupted_at + 5)):
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        time.sleep(0.5)
    code = os.waitstatus_to_exitcode(status)
    process.returncode = code
    result = {"argv": command, "exit": code, "timeout": timed_out,
              "wall_seconds": round(time.monotonic() - start, 3),
              "interrupted": interrupted_at is not None,
              "ru_maxrss": usage.ru_maxrss,
              "ru_maxrss_unit": "bytes" if sys.platform == "darwin" else "KiB",
              "source": "os.wait4(command_pid)"}
    log.write("\nA1_MEASUREMENT " + json.dumps(result) + "\n")
print("A1_MEASUREMENT " + json.dumps(result), flush=True)
sys.exit(124 if timed_out else 130 if interrupted_at is not None else code)
