"""再開後の検査の終了値・所要・出力を記録する。単一コマンドは20分で止める。"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    repo = next(p for p in Path(__file__).resolve().parents if (p / "Cargo.toml").is_file())
    output = repo / "target/r30.33/continued-checks"
    output.mkdir(parents=True, exist_ok=True)
    log = output / f"{args.label}.log"
    start = time.monotonic()
    with log.open("wb") as stream:
        try:
            result = subprocess.run(args.command, cwd=repo, stdout=stream,
                                    stderr=subprocess.STDOUT, timeout=1200)
            status = result.returncode
        except subprocess.TimeoutExpired:
            status = 124
    raw = log.read_bytes()
    lines = raw.decode(errors="replace").splitlines()
    selected = [line for line in lines if line.startswith(("test result:", "error:", "    Finished", "failures:"))]
    record = {"command": args.command, "exit": status,
              "seconds": round(time.monotonic() - start, 3), "bytes": len(raw),
              "sha256": hashlib.sha256(raw).hexdigest(), "lines": selected,
              "tail": lines[-12:]}
    (output / f"{args.label}.json").write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(record, ensure_ascii=False))
    return status


if __name__ == "__main__":
    raise SystemExit(main())
