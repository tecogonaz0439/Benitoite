"""同じ版の作業木と CLI から、結び付けの独立資料を採取する。"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from verify_rejections import CRATE, NEW_GOLDENS, ROUTING, VERSIONS, expected_refs, primary, require


def write(path, rows):
    path.write_text("".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n" for x in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", choices=VERSIONS)
    parser.add_argument("tree", type=Path)
    parser.add_argument("cli", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    tree, cli, output = (x.resolve() for x in (args.tree, args.cli, args.output))
    output.mkdir(exist_ok=True, parents=True)
    crate = tree / CRATE

    def check(name, *, entry=False, cwd=crate):
        path = cwd / name
        stem = path.with_suffix("") if path.suffix == ".bnt" else path
        mode = stem.with_name(stem.name + ".mode")
        if not entry and (cwd != crate or (mode.exists() and mode.read_text().strip() == "test")):
            flags = ["test", "--check"]
        else:
            flags = ["check"]
        flags += ["--report=json"] if entry else ["--diagnostics=json"]
        result = subprocess.run([cli, *flags, name], cwd=cwd, capture_output=True, timeout=180)
        require(result.returncode in (0, 2), f"{name}: CLI の終了 {result.returncode}")
        if entry:
            return dict(exit=result.returncode, report=json.loads(result.stdout))
        return dict(exit=result.returncode, diagnostics=[json.loads(line) for line in result.stderr.splitlines()])

    fixed = json.loads(VERSIONS[args.version][1].read_bytes())
    rejected = [x for x in fixed if x["rust"]["status"] == "rejected"]
    recorded = []
    hidden_cases = []

    def look_for_hidden(name, seen):
        hidden = "the types have different refinements that are omitted from this type display"
        if any(hidden in d["notes"] for d in seen.get("diagnostics", ())):
            hidden_cases.append(name)

    with TemporaryDirectory() as temp, ThreadPoolExecutor(max_workers=6) as pool:
        subprocess.run([sys.executable, "-B", tree / "scripts/check/generate-budget.py", temp],
                       cwd=tree, check=True, timeout=30)
        budget_dir = Path(temp)
        sha = hashlib.sha256((budget_dir / "budget-whole-inner.bnt").read_bytes()).hexdigest()
        print(f"budget-whole-inner.bnt: SHA-256 {sha}")

        def approved(row):
            key, reason = row["key"], row["reason"]
            name = key["input"]
            if reason == "noMainFile":
                return dict(key=key, **check(name, entry=True))
            if reason == "budgetExceeded":
                return dict(key=key, **check(name + ".bnt", cwd=budget_dir))
            capture = check(name)
            errors = [x for x in capture["diagnostics"] if x["severity"] == "error"]
            require(capture["exit"] == 2 and errors and errors[0]["code"] == row["rust"]["code"]
                    and primary(errors[0]) == row["rust"]["location"],
                    f"{name}: CLI の符号または一次位置が承認済みの期待と不一致")
            return dict(key=key, **capture)

        for row, seen in zip(rejected, pool.map(approved, rejected)):
            look_for_hidden(row["key"]["input"], seen)
            if not expected_refs(row):
                recorded.append(seen)
        write(output / f"cli-{args.version}.jsonl", recorded)

        def new(row):
            name = row["input"]
            options = (crate / name).with_suffix(".options")
            deny = options.exists() and "--deny-warnings" in options.read_text().split()
            return dict(input=name, **check(name), goldenDenyWarnings=deny)

        covered = set(x["key"]["input"] for x in rejected)
        if args.version == "end":
            with NEW_GOLDENS.open() as src:
                roster = list(csv.DictReader(src, delimiter="\t"))
            rows = list(pool.map(new, roster))
            write(output / "new-corpus.jsonl", rows)
            covered.update(row["input"] for row in rows)
            for row in rows:
                look_for_hidden(row["input"], row)
        routing = json.loads((tree / ROUTING).read_bytes())
        remaining = sorted({x["name"] for x in routing if x["group"] == "golden"} - covered)
        for name, seen in zip(remaining, pool.map(check, remaining)):
            look_for_hidden(name, seen)
        print(f"固定の正例など {len(remaining)} 件。全検査で隠れた層の注記 {len(hidden_cases)} 件 {hidden_cases}")
    print(f"承認済みの拒否の CLI 照合 {len(rejected)} 件。保存した CLI 資料 {len(recorded)} 件")


if __name__ == "__main__":
    main()
