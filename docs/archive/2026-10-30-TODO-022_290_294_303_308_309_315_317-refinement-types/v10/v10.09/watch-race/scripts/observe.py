"""独立した作業木で実行器の公開記録を読み、同じ実プロセスの修正前後を照合する。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import sys
import time
from unittest.mock import patch


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("tree", type=Path)
    parser.add_argument("result", type=Path)
    parser.add_argument("version", choices=["old", "fixed"])
    args = parser.parse_args()
    sys.path.insert(0, str(args.tree.resolve() / "scripts/check"))
    import formal_plan as plan

    root = args.result.resolve()
    root.mkdir()
    delayed_outputs = []
    child = (
        "import os,signal,sys,time\n"
        "time.sleep(0.03)\n"
        "print('{\"proof\":true}', flush=True)\n"
        "if sys.argv[1] == 'signal': os.kill(os.getpid(),signal.SIGTERM)\n"
        "sys.exit(int(sys.argv[1]))\n"
    )
    environment = dict(os.environ)
    environment[plan._SCOPE_ENV] = "1"
    environment.pop("BENITOITE_FORMAL_LAKE_WRAPPER", None)
    for value, expected_code, expected_signal in (("0", 0, None), ("7", 7, None), ("signal", None, 15)):
        directory = root / value
        directory.mkdir()
        waited, late_kills, attempts = {}, [], []
        underlying_wait4, underlying_kill = os.wait4, plan._kill_tree

        def observed_wait(pid, flags):
            result = underlying_wait4(pid, flags)
            if result[0] == pid:
                waited[pid] = os.waitstatus_to_exitcode(result[1])
                time.sleep(0.7)
            return result

        def observed_kill(pid):
            attempts.append(pid)
            if pid in waited:
                late_kills.append(pid)
                return
            underlying_kill(pid)

        children = []
        with patch("os.wait4", observed_wait), patch.object(plan, "_kill_tree", observed_kill):
            result = plan._execute(directory, {"group": "monitor", "input": value},
                                   [sys.executable, "-c", child, value], 5, children,
                                   env=environment, memory="script")
        log = directory / children[0]["artifact"]["path"]
        outcome_log = log.with_name(log.stem + ".outcome.log")
        outcome = json.loads(outcome_log.read_text()) if outcome_log.exists() else None
        raw = {"code": expected_code, "signal": expected_signal}
        expected = dict(raw, timedOut=False)
        marker = b"formal plan: process-tree RSS watch failed: child is missing from the ps process list"
        raw_log = log.read_bytes()
        assert list(waited.values()) == [expected_code if expected_signal is None else -expected_signal]
        assert children[0]["artifact"]["sha256"] == digest(log)
        assert set(children[0]["exit"]) == {"code", "signal", "timedOut"}
        if args.version == "old":
            assert len(late_kills) == 1 and attempts == late_kills
            assert raw_log.rstrip().endswith(marker)
            assert result == {"code": 2 if expected_signal is None else None,
                              "signal": expected_signal, "timedOut": False}
            assert outcome is None
        else:
            assert not attempts and result == expected and result.memory_stop is None
            assert raw_log == b'{"proof":true}\n'
            assert outcome == {"version": 1, "osExit": raw, "monitorExit": expected, "reason": None}
        delayed_outputs.append({"input": value, "os_wait4_returncode": list(waited.values())[0],
                                "monitor": dict(result), "reason": result.memory_stop,
                                "kill_after_wait4": len(late_kills), "log_sha256": digest(log),
                                "outcome": outcome})
    print(json.dumps({"version": args.version, "driver_sha256": digest(Path(plan.__file__)),
                      "platform": sys.platform, "python": sys.version, "cases": delayed_outputs},
                     ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
