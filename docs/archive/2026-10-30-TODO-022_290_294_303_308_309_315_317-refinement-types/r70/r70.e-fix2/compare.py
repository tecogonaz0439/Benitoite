#!/usr/bin/env python3
"""R70.E-fix2 の新旧の実 CLI を同じ入口から比較する。リポジトリの根で実行する。"""
import argparse
import csv
import hashlib
import json
import os
import subprocess
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def inputs():
    crate = Path("crates/benitoite")
    golden = crate / "testdata"
    for path in sorted(golden.rglob("*.bnt")):
        yield "golden-bnt", str(path.relative_to(crate)), crate, path.relative_to(crate), ()
    for mode in sorted(golden.rglob("*.mode")):
        entry = mode.with_suffix("")
        if entry.is_dir():
            yield "golden-dir", str(entry.relative_to(crate)), crate, entry.relative_to(crate), ()
        elif entry.with_suffix(".bnt").is_file():
            entry = entry.with_suffix(".bnt")
        else:
            raise ValueError(f"no entry for {mode}")
        opts = mode.with_suffix(".options")
        if opts.is_file():
            check_opts = tuple(
                opt for opt in opts.read_text().splitlines()
                if opt == "--deny-warnings" or opt.startswith("--max-call-stack=")
            )
            if check_opts:
                yield "golden-options", str(entry.relative_to(crate)), crate, entry.relative_to(crate), check_opts
    unit, = sorted(Path("docs").glob("2026-10-30-*/r70/r70.24"))
    for filename in ["inputs.tsv", "controls.tsv"]:
        with (unit / filename).open() as stream:
            for row in csv.DictReader(stream, delimiter="\t"):
                cwd, path = Path(row["cwd"]), Path(row["path"])
                source = path if path.is_file() else path / "main.bnt"
                expected = [(source, row["inputSha256"])]
                for dependency in filter(None, row["configPathsSha256"].split("|")):
                    path_name, digest = dependency.rsplit("@", 1)
                    expected.append((Path(path_name), digest))
                for source, digest in expected:
                    if hashlib.sha256(source.read_bytes()).hexdigest() != digest:
                        raise ValueError(f"input digest mismatch: {source}")
                yield "r70.24", row["id"], cwd, path.relative_to(cwd), ()


def capture(binary, case, proof_attempts=False, full_diagnostics=False):
    group, name, cwd, entry, opts = case
    env = {k: v for k, v in os.environ.items() if not k.startswith("BENITOITE_")}
    if proof_attempts or (group == "r70.24" and name in {"disequality-0", "disequality-10"}):
        env["BENITOITE_DEV_PROOF_ATTEMPTS"] = "1"
    result = subprocess.run(
        [binary, "check", "--report=json", *opts, str(entry)],
        cwd=cwd, env=env, capture_output=True, timeout=120,
    )
    base = dict(group=group, name=name, cwd=str(cwd), entry=str(entry), options=opts)
    if result.returncode == 2 and not result.stdout and result.stderr:
        return dict(**base, exit=2, status="no-report", cli=result.stderr.decode(), diagnostics=[])
    try:
        report = json.loads(result.stdout)
    except ValueError as error:
        raise ValueError(f"{name}: invalid report (exit {result.returncode}): {result.stderr!r}") from error
    if result.returncode not in (0, 2, 3) or report["executed"] is not False:
        raise ValueError(f"{name}: unexpected outcome: {result.returncode}, {report['executed']}")
    diagnostics = report["diagnostics"] if full_diagnostics else [
        dict(severity=d["severity"], code=d["code"],
             primary={k: d["primary"][k] for k in ("file", "start", "end")} if d["primary"] else None)
        for d in report["diagnostics"]
    ]
    row = dict(**base, exit=result.returncode, status=report["status"], diagnostics=diagnostics)
    if "BENITOITE_DEV_PROOF_ATTEMPTS" in env:
        row["proofSteps"] = report.get("proofSteps")
    return row


def arguments():
    parser = argparse.ArgumentParser()
    parser.add_argument("old_bin")
    parser.add_argument("new_bin")
    parser.add_argument("output")
    parser.add_argument("--full-diagnostics", action="store_true",
                        help="注記・本文・修正案も含め、診断の全項目を比較する")
    return vars(parser.parse_args())


def main(old_bin, new_bin, output, full_diagnostics=False):
    out = Path(output)
    out.mkdir(parents=True, exist_ok=True)
    cases = list(inputs())
    keys = [(case[0], case[1]) for case in cases]
    if len(keys) != len(set(keys)):
        raise ValueError("duplicate comparison key")
    print(dict(Counter(case[0] for case in cases)), flush=True)
    projections = []
    for label, binary in [("old", old_bin), ("new", new_bin)]:
        with ThreadPoolExecutor(max_workers=4) as pool:
            rows = list(pool.map(lambda case: capture(str(Path(binary).resolve()), case,
                                                     full_diagnostics=full_diagnostics), cases))
        (out / f"{label}.json").write_text(json.dumps(rows, indent=2, ensure_ascii=False) + "\n")
        projections.append(rows)
    changed = []
    narrower = []
    wider = []
    for old, new in zip(*projections):
        if {k: v for k, v in old.items() if k != "proofSteps"} != {k: v for k, v in new.items() if k != "proofSteps"}:
            changed.append(dict(old=old, new=new))
            if old["exit"] == 0 and new["exit"] != 0:
                narrower.append(old["name"])
            if old["exit"] != 0 and new["exit"] == 0:
                wider.append(old["name"])
    (out / "changed.json").write_text(json.dumps(changed, indent=2, ensure_ascii=False) + "\n")
    print(f"changed={len(changed)}")
    print(f"wider={wider!r}")
    print(f"narrower={narrower!r}")
    return bool(narrower)


if __name__ == "__main__":
    sys.exit(main(**arguments()))
