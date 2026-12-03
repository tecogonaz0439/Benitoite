"""既存の検査台本から起動した比較器を wait4 で計時する。"""

import json
import os
from pathlib import Path
import subprocess
from time import monotonic

TOOLS = {"lean", "surfaceCheck", "surfaceCheckAll", "answer_proof_queries", "intervalDiff",
         "coverageDiff", "coverageProgramDiff", "desugarDiff", "builtinCheck", "benitoite"}


def file_sizes(args, cwd):
    sizes = {}
    for argument in args:
        path = Path(cwd, os.fsdecode(argument)).absolute()
        if path.is_file():
            sizes[str(path)] = path.stat().st_size
        elif path.is_dir():
            for child in path.rglob("*"):
                if child.is_file():
                    sizes[str(child)] = child.stat().st_size
    return sizes


def install():
    destination = os.environ.get("FLOCAL_CHILD_TIMING")
    if not destination:
        return
    original = subprocess.Popen

    class Measured(original):
        def __init__(self, args, *other, **kwargs):
            self.measurement = None
            self.during_communicate = False
            self.timing_row = None
            if isinstance(args, (list, tuple)) and Path(os.fsdecode(args[0])).name in TOOLS:
                cwd = kwargs.get("cwd") or os.getcwd()
                self.measurement = (args, cwd, file_sizes(args[1:], cwd), monotonic())
            super().__init__(args, *other, **kwargs)

        def _try_wait(self, wait_flags):
            if self.measurement is None:
                return super()._try_wait(wait_flags)
            try:
                pid, status, usage = os.wait4(self.pid, wait_flags)
            except ChildProcessError:
                return self.pid, 0
            if pid:
                args, cwd, before, started = self.measurement
                after = file_sizes(args[1:], cwd)
                markers = [Path(os.fsdecode(arg)).name for arg in args[1:]
                           if any(os.fsdecode(arg).endswith(ext) for ext in (".json", ".bnt", ".lean"))]
                row = dict(tool=Path(os.fsdecode(args[0])).name, files=markers,
                           seconds=round(monotonic() - started, 3), inputBytes=sum(before.values()),
                           outputBytes=sum(size for path, size in after.items() if before.get(path) != size),
                           peakRssBytes=usage.ru_maxrss, code=os.waitstatus_to_exitcode(status))
                self.timing_row = row
                self.measurement = None
                if not self.during_communicate:
                    self.flush_measurement()
            return pid, status

        def communicate(self, *args, **kwargs):
            self.during_communicate = True
            try:
                streams = super().communicate(*args, **kwargs)
                if self.timing_row is not None:
                    self.timing_row["streamBytes"] = sum(
                        len(stream.encode() if isinstance(stream, str) else stream)
                        for stream in streams if stream is not None
                    )
                return streams
            finally:
                self.during_communicate = False
                self.flush_measurement()

        def flush_measurement(self):
            if self.timing_row is None:
                return
            fd = os.open(destination, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
            try:
                os.write(fd, (json.dumps(self.timing_row, ensure_ascii=False) + "\n").encode())
            finally:
                os.close(fd)
            self.timing_row = None

    subprocess.Popen = Measured


if __name__ == "sitecustomize":
    install()
