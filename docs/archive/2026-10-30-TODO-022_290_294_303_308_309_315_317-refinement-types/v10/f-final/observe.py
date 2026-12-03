#!/usr/bin/env python3
"""各段の終了、経過時間、最大常駐量と配布物の指紋を保存する。"""

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time


def read(path):
    return json.loads(path.read_bytes())


def write(path, value):
    temp = path.with_suffix(path.suffix + ".tmp")
    temp.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    temp.replace(path)


def sha(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        while block := stream.read(1024 * 1024):
            digest.update(block)
        return digest.hexdigest()


def timestamp():
    return datetime.now(timezone.utc).isoformat()


def scope_memory():
    """現在の cgroup の実測値。要求した設定値とは別に記録する。"""
    for line in Path("/proc/self/cgroup").read_text().splitlines():
        if line.startswith("0::"):
            path = Path("/sys/fs/cgroup") / line[3:].lstrip("/")
            values = {"cgroup": line[3:]}
            for filename, name in (("memory.peak", "scopePeakBytes"), ("memory.max", "scopeMemoryMaxBytes"),
                                   ("memory.swap.max", "scopeSwapMaxBytes")):
                try:
                    values[name] = int((path / filename).read_text())
                except (OSError, ValueError):
                    values[name] = None
            return values
    return {}


def sample(path, command):
    # 一つのプロセスの最大常駐量。cgroup の合計とは別欄にする。
    try:
        code = subprocess.run(command, check=False).returncode
    except OSError as error:
        print(error, file=sys.stderr)
        code = 127
    usage = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    limits = {}
    if os.environ.get("BENITOITE_FORMAL_MEMORY_SCOPE") == "1":
        try:
            limits = scope_memory()
        except (OSError, ValueError):
            pass
    write(path, dict(code=code, peakRssBytes=(usage * (1 if sys.platform == "darwin" else 1024)) or None,
                     **limits))
    return code if code >= 0 else 128 - code


def record(directory, scoped, command):
    directory.mkdir(parents=True, exist_ok=False)
    status = directory / "status.json"
    stage = dict(state="running", start=timestamp(), command=command, scopeMemoryMax="64G" if scoped else None, observerPid=os.getpid())
    write(status, stage)
    start = time.monotonic()
    metrics = directory / "memory.json"
    argv = [sys.executable, "-B", __file__, "_sample", str(metrics), "--", *command]
    if scoped:
        argv = ["nohup", "setsid", "--wait", "systemd-run", "--user", "--scope", "-p", "MemoryMax=64G", "-p", "MemorySwapMax=0",
                "--", "env", "BENITOITE_FORMAL_MEMORY_SCOPE=1", *argv]
    code = 1
    try:
        with (directory / "stage.log").open("wb") as log:
            code = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, check=False).returncode
    finally:
        extra = read(metrics) if metrics.is_file() else {}
        write(status, dict(stage, state="finished", end=timestamp(), wallSeconds=round(time.monotonic() - start, 3),
                           exit=code, childExit=extra.get("code"), peakRssBytes=extra.get("peakRssBytes"),
                           cgroup=extra.get("cgroup"), scopePeakBytes=extra.get("scopePeakBytes"),
                           scopeMemoryMaxBytes=extra.get("scopeMemoryMaxBytes"),
                           scopeSwapMaxBytes=extra.get("scopeSwapMaxBytes"),
                           rssMeter="getrusage(RUSAGE_CHILDREN).ru_maxrss",
                           rawRssUnit="bytes" if sys.platform == "darwin" else "KiB"))
    print(f"{directory.name} 終了 {code}、{directory / 'status.json'}", flush=True)
    return code if code >= 0 else 128 - code


def tree(root, members):
    root = root.resolve(strict=True)
    paths = set()
    for member in members or ["."]:
        p = root / member
        if p.resolve(strict=True) != p or not p.is_relative_to(root):
            raise ValueError(f"束の外またはリンク {member}")
        paths.update([p, *(p.rglob("*") if p.is_dir() else [])])
    if any(p.is_symlink() or not (p.is_dir() or p.is_file()) for p in paths):
        raise ValueError("指紋の範囲にリンクまたは通常でないファイルがある")
    return [dict(path=p.relative_to(root).as_posix(), bytes=p.stat().st_size, sha256=sha(p))
            for p in sorted(paths) if p.is_file()]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for action in ("stage", "_sample"):
        sub = commands.add_parser(action)
        if action == "stage":
            sub.add_argument("--scope", action="store_true")
        sub.add_argument("dest", type=Path)
        sub.add_argument("argv", nargs=argparse.REMAINDER)
    for action in ("manifest", "check"):
        sub = commands.add_parser(action)
        sub.add_argument("root", type=Path)
        sub.add_argument("manifest", type=Path)
        sub.add_argument("member", nargs="*")
    args = parser.parse_args()
    if args.action in {"stage", "_sample"}:
        argv = args.argv[1:] if args.argv and args.argv[0] == "--" else args.argv
        if not argv:
            parser.error("実行するコマンドがない")
        if args.action == "_sample":
            return sample(args.dest, argv)
        return record(args.dest, args.scope, argv)
    actual = tree(args.root, args.member)
    if not actual:
        raise ValueError("指紋の範囲にファイルがない")
    if args.action == "check":
        if actual != read(args.manifest):
            raise ValueError("ファイルの集合、大きさまたは SHA-256 が異なる")
    else:
        if args.manifest.exists():
            raise ValueError("指紋の上書きは禁止")
        write(args.manifest, actual)
    print(f"{len(actual)} ファイル、{sum(x['bytes'] for x in actual)} B、目録 SHA-256 {sha(args.manifest)}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError) as error:
        sys.exit(f"V10 記録停止: {error}")
