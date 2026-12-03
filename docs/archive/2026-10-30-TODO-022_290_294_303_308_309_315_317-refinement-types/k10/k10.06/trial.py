"""旧 Rust の少数試行を測り、未採取分の見込みを出す。"""

import argparse
from collections import defaultdict
import hashlib
import json
import math
import os
from pathlib import Path
import signal
from statistics import median
import subprocess
from tempfile import TemporaryFile
from time import monotonic, sleep

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "scripts/check.sh").is_file())
HERE = Path(__file__).resolve().parent
CHANGE = HERE.parents[1]
IDS = {
    "n1-before": "76b277cafe3fa754f9a0e694d5a067e2da75edc7",
    "n1-after": "1a3e403a0617b0da8c179ebc895f73f8846d656f",
    "efix2-before": "bffd6c7ccc6483b2fb55ab00419d892304c22d62",
    "efix2-after": "f9fa0bef60f76d29fcce05036451f22eaaeb89ff",
}
PHASES = ("prepare", "transfer", "join")


def rows(path):
    return json.loads(path.read_bytes())


def save(path, data):
    buf = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    path.write_text(buf, encoding="utf-8")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sample(fixtures):
    golden = ROOT / "crates/benitoite/testdata/types"
    setting = CHANGE / "r70/r70.24/sources/settings-entry"
    local = CHANGE / "r70/r70.24/sources"
    cases = [
        ("n1", "既定・元の入口", "golden", "light", "steps-function", golden / "refinement-e0475-steps-exhausted.bnt"),
        ("n1", "既定・元の入口", "golden", "slow", "coefficient", golden / "refinement-e0481-coefficient-representation.bnt"),
        ("n1", "既定", "project", "light", "settings-entry", setting),
        ("n1", "50000", "r70.24-local", "slow", "attribute-50000", fixtures / "n1-attribute-50000/main.bnt"),
        ("n1", "200000", "r70.24-local", "slow", "attribute-200000", fixtures / "n1-attribute-200000/main.bnt"),
        ("efix2", "既定・元の入口", "golden", "light", "binding-constructor", golden / "binding-constructor-record.bnt"),
        ("efix2", "既定", "r70.24", "light", "disequality-0", local / "disequality-0.bnt"),
        ("efix2", "100000", "r70.24-local", "slow", "disequality-10", local / "disequality-10.bnt"),
        ("efix2", "20621", "r70.24-local", "slow", "bounded-20621", fixtures / "bounded-20621"),
        ("efix2", "20622", "r70.24-local", "slow", "bounded-20622", fixtures / "bounded-20622"),
        ("efix2", "25000", "r70.24-local", "slow", "disequality-10-25000", fixtures / "disequality-10-25000"),
        ("efix2", "50000", "r70.24-local", "slow", "disequality-10-50000", fixtures / "disequality-10-50000"),
        ("efix2", "200000", "r70.24-local", "slow", "disequality-10-200000", fixtures / "disequality-10-200000"),
        ("efix2", "400000", "r70.24-local", "slow", "disequality-10-400000", fixtures / "disequality-10-400000"),
    ]
    return cases


def child(argv, deadline, prefix):
    env = {k: v for k, v in os.environ.items() if not k.startswith("BENITOITE_")}
    if monotonic() >= deadline:
        return dict(status="notRun", seconds=None, saveSeconds=None, exit=None)
    with TemporaryFile(dir=prefix.parent) as out, TemporaryFile(dir=prefix.parent) as err:
        start = monotonic()
        with subprocess.Popen(argv, cwd=ROOT, env=env, stdout=out, stderr=err, start_new_session=True) as proc:
            cut = False
            while proc.poll() is None:
                left = deadline - monotonic()
                if left <= 0:
                    cut = True
                    try:
                        os.killpg(proc.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        if proc.poll() is None:
                            raise
                    proc.wait()
                else:
                    sleep(min(0.01, left))
            end = monotonic()
        for buffer, ext in ((out, "stdout"), (err, "stderr")):
            buffer.seek(0)
            prefix.with_suffix("." + ext).write_bytes(buffer.read())
        return dict(status="cut" if cut else "finished", seconds=end-start, saveSeconds=monotonic()-end,
                    exit=proc.returncode)


def trial(args):
    start = monotonic()
    args.output.mkdir()
    binaries = {}
    for version, file in zip(IDS, args.binary):
        binary = file.resolve(strict=True)
        require(binary.is_file() and os.access(binary, os.X_OK), f"{version}: 実行ファイルがない")
        binaries[version] = binary
    selected = sample(args.fixtures.resolve(strict=True))
    require(all(path.exists() for *_, path in selected), "試行の入力または設定がない")
    preparation = monotonic()-start
    # 保存と外側の台本の停止に 5 秒残す。ビルドと配置はここで行わない。
    cutoff = start+595
    records, startup = [], {}
    for version, bin_ in binaries.items():
        startup[version] = child([bin_, "--version"], cutoff, args.output / version)
    for series, condition, group, weight, name, entry in selected:
        for side in ("before", "after"):
            version = f"{series}-{side}"
            path = entry.relative_to(ROOT) if entry.is_relative_to(ROOT) else entry
            dest = args.output / f"{version}-{name}"
            argv = [binaries[version], "check", "--report=json", path]
            if startup[version]["status"] == "finished" and startup[version]["exit"] == 0:
                outcome = child(argv, cutoff, dest)
            else:
                outcome = dict(status="notRun", seconds=None, saveSeconds=None, exit=None)
            row = dict(version=version, head=IDS[version], condition=condition, group=group, weight=weight,
                       name=name, entry=str(path), command=[str(arg) for arg in argv], **outcome)
            if row["status"] == "finished":
                data = dest.with_suffix(".stdout").read_bytes()
                row["sha256"] = hashlib.sha256(data).hexdigest()
                if row["exit"] not in (0, 2) or not data:
                    row["status"] = "notMeasured"
                else:
                    try:
                        report = json.loads(data)
                    except (json.JSONDecodeError, UnicodeDecodeError) as error:
                        row.update(status="notMeasured", reason=str(error))
                    else:
                        if not isinstance(report, dict) or report.get("status") != {0:"ok", 2:"checkError"}[row["exit"]]:
                            row.update(status="notMeasured", reason="通常の検査報告と終了が一致しない")
            records.append(row)
    save(args.output / "timing.json", dict(heads=IDS, startup=startup, samples=records,
                                          preparationSeconds=preparation, totalSeconds=monotonic()-start))
    return 0


def duration(value):
    return type(value) in (float, int) and value >= 0 and math.isfinite(value)


def estimate(args):
    measurement, plan = rows(args.timing), rows(args.plan)
    require(measurement["heads"] == IDS, "試行の版が違う")
    by_group = defaultdict(list)
    for row in measurement["samples"]:
        require(row["head"] == IDS[row["version"]], "測定した版が違う")
        by_group[(row["version"], row["condition"], row["group"])].append(row)
    estimates, seen = [], set()
    for row in plan["remaining"]:
        key = (row["version"], row["condition"], row["group"])
        require(key not in seen and key[0] in IDS and type(row["count"]) is int and row["count"] >= 0,
                f"残り件数の鍵または値が違う: {key}")
        seen.add(key)
        samples = by_group[key]
        good = [r for r in samples if r["status"] == "finished" and duration(r["seconds"]) and duration(r["saveSeconds"])]
        values = [r["seconds"] + r["saveSeconds"] for r in good]
        complete = bool(samples and good == samples and row["representative"]
                        and ({r["weight"] for r in good} == {"light", "slow"} or (len(good) == row["count"] == 1)))
        estimates.append(dict(**row, samples=len(good), medianSeconds=median(values) if values else None,
                              slowSeconds=max(values) if complete else None,
                              medianTotal=0 if row["count"] == 0 else row["count"]*median(values) if values else None,
                              slowTotal=0 if row["count"] == 0 else row["count"]*max(values) if complete else None))
    overhead = [plan["overheadSeconds"][name] for name in PHASES]
    used = {r["version"] for r in estimates if r["count"]}
    for version in sorted(used):
        observed = measurement["startup"][version]
        overhead.append(observed["seconds"] + observed["saveSeconds"] if
                        observed["status"] == "finished" and duration(observed["seconds"])
                        and duration(observed["saveSeconds"]) else None)

    def subtotal(field):
        measured = [row[field] for row in estimates if row["count"] and duration(row[field])]
        missing = [dict(version=row["version"], condition=row["condition"], group=row["group"], count=row["count"])
                   for row in estimates if row["count"] and not duration(row[field])]
        return dict(seconds=sum(measured) if measured or not missing else None,
                    complete=not missing, unestimated=missing)

    def total(part):
        if part["complete"] and all(map(duration, overhead)):
            return sum(overhead) + part["seconds"]
        return None

    median_work, slow_work = subtotal("medianTotal"), subtotal("slowTotal")
    save(args.output, dict(groups=estimates, overheadSeconds=overhead,
                          missingOverhead=[name for name, value in zip((*PHASES, *sorted(used)), overhead)
                                           if not duration(value)],
                          checkAndSave=dict(median=median_work, slow=slow_work),
                          medianTotal=total(median_work), slowTotal=total(slow_work),
                          buildAndPlacement=plan["buildAndPlacement"]))
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    measure = commands.add_parser("measure")
    for name in ("fixtures", "output"):
        measure.add_argument(name, type=Path)
    measure.add_argument("binary", type=Path, nargs=4, metavar="BIN")
    other = commands.add_parser("estimate")
    for name in ("timing", "plan", "output"):
        other.add_argument(name, type=Path)
    args = parser.parse_args()
    return trial(args) if args.command == "measure" else estimate(args)


if __name__ == "__main__":
    raise SystemExit(main())
