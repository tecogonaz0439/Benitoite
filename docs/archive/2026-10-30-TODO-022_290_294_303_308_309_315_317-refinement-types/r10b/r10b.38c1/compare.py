#!/usr/bin/env python3
"""二つの実行ファイルの check の終了状態・先頭の符号・診断全文を照合する。"""
import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path
import re
import subprocess
import time


def check(binary, path):
    result = subprocess.run(
        [str(binary), "check", "--diagnostics=json", str(path)],
        capture_output=True, timeout=90, check=False,
    )
    output = result.stdout + result.stderr
    code = re.search(rb'"code"\s*:\s*"([EW][0-9]{4})"', output)
    return (result.returncode, code.group(1).decode() if code else "-",
            hashlib.sha256(output).hexdigest())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[4]
    change = Path(__file__).resolve().parents[1]
    probes = sorted(p for p in change.rglob("*.bnt") if any(
        part == "probes" or part.startswith("rv-") and part.endswith("-probes")
        for part in p.relative_to(change).parts))
    testdata = sorted((repo / "crates/benitoite/testdata").rglob("*.bnt"))
    paths = sorted(set(probes + testdata))
    baseline = args.baseline.resolve()
    candidate = args.candidate.resolve()

    def compare(path):
        a = check(baseline, path)
        b = check(candidate, path)
        return {"path": str(path.relative_to(repo)), "baseline": a, "candidate": b}

    started = time.monotonic()
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
        for row in executor.map(compare, paths):
            rows.append(row)
            if len(rows) % 100 == 0:
                print(f"checked={len(rows)}/{len(paths)} elapsed={time.monotonic()-started:.1f}s", flush=True)
            if time.monotonic() - started > 1180:
                raise TimeoutError("一つのコマンドの上限20分へ達する前に停止した")
    summary = {"probes": len(probes), "testdata": len(testdata), "total": len(rows),
               "status_or_first_code_differences": sum(r["baseline"][:2] != r["candidate"][:2] for r in rows),
               "full_diagnostic_differences": sum(r["baseline"][2] != r["candidate"][2] for r in rows)}
    args.output.write_text(json.dumps({"summary": summary, "rows": rows}, indent=2) + "\n")
    print(json.dumps(summary), flush=True)
    return int(bool(summary["status_or_first_code_differences"] or summary["full_diagnostic_differences"]))


if __name__ == "__main__":
    raise SystemExit(main())
