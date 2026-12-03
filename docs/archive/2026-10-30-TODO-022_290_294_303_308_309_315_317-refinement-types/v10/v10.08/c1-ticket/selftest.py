#!/usr/bin/env python3
"""Exercise the preparation tool with copied source bytes, never a product CLI."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
D = Path("docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types")
FIXTURE = Path("cli-inputs/DET-L14/refinement-syntax-s8-range-parameter-accepted/refinement-syntax-s8-range-parameter-accepted.bnt")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, required=True, help="基準Cの718件が読み取れる木")
    p.add_argument("--out", type=Path, required=True)
    args = p.parse_args()
    checks = []

    def check(name, value):
        if not value:
            raise AssertionError(name)
        checks.append({"name": name, "passed": True})

    def fingerprint(data):
        return {"sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}

    rows = list(csv.DictReader((HERE / "evidence/base-ledger.tsv").open(), delimiter="\t"))
    overlay_v10 = HERE.parent.parent
    check("基準718パス一意", len(rows) == len({r["path"] for r in rows}) == 718)
    with tempfile.TemporaryDirectory(prefix="benitoite-c1-ticket-") as temp:
        t = Path(temp)
        tree = t / "tree"
        tree.mkdir()
        for row in rows:
            rel = D / "v10" / row["path"] if row["path"].startswith("cli-inputs/") else Path(row["path"])
            data = (args.repo / rel).read_bytes()
            check("基準原本: " + row["path"], fingerprint(data) == {"sha256": row["sha256"], "bytes": int(row["bytes"])})
            dest = tree / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        for rel in [Path("cli-expectations.md"), FIXTURE]:
            dest = tree / D / "v10" / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(overlay_v10 / rel, dest)

        def run(*values):
            return subprocess.run([sys.executable, "-B", str(HERE / "complete-ledger.py"), "--repo", str(tree), *map(str, values)], capture_output=True)

        proc = run("--out", t / "scan")
        check("台帳差分の読取り成功", proc.returncode == 0)
        scan = json.loads((t / "scan/inventory.json").read_text())
        check("既知差分はDET-L14一件", len(scan["changes"]) == 1 and scan["changes"][0]["path"] == str(FIXTURE))
        approved = scan["changes"]
        approved[0]["reason"] = "承認されたCLI専用入力のimport追加"
        approval = t / "approval.json"
        approval.write_text(json.dumps(approved))
        proc = run("--approved", approval, "--out", t / "prepared")
        check("旧新指紋を承認した台帳作成", proc.returncode == 0)
        check("予備台帳の全バイト再現", (t / "prepared/sha256.tsv").read_bytes() == (HERE / "evidence/preliminary-ledger.tsv").read_bytes())
        proc = run("--approved", approval, "--out", t / "prepared")
        check("既存出力の上書きを拒否", proc.returncode != 0)
        approval.write_text("[]")
        proc = run("--approved", approval, "--out", t / "negative-empty")
        check("変更の承認漏れを拒否", proc.returncode != 0 and not (t / "negative-empty").exists())
        approved[0]["after"]["sha256"] = "0" * 64
        approval.write_text(json.dumps(approved))
        proc = run("--approved", approval, "--out", t / "negative-hash")
        check("旧新指紋の虚偽を拒否", proc.returncode != 0 and not (t / "negative-hash").exists())
        original = (args.repo / D / "v10" / FIXTURE).read_bytes()
        new = (overlay_v10 / FIXTURE).read_bytes()
        check("二import以外の全バイト不変", new.replace(b"import Benitoite.Unofficial.Scope\n", b"", 1).replace(b"import Benitoite.Unofficial.IO.File\n", b"", 1) == original)
    baseline = (HERE / "evidence/base-cli-expectations.md.txt").read_text().splitlines()
    proposed = (overlay_v10 / "cli-expectations.md").read_text().splitlines()
    table = lambda lines: [line for line in lines if line.startswith("|")]
    a, b = table(baseline), table(proposed)
    changes = [(old, new) for old, new in zip(a, b) if old != new]
    check("表の行数不変", len(a) == len(b))
    check("表内はO101の主位置一セルだけ", len(changes) == 1 and changes[0][0].replace("主位置は `Docs.bnt` の `dependency`（[27,37) と [144,154)）。", "主位置は `Docs.bnt` の依存名 `Words`（[38,43) と [155,160)）。") == changes[0][1])
    result = {"schemaVersion": 1, "scope": "静的点検と台帳準備道具。製品CLI・ビルド・実機コマンドは実行していない。", "passed": len(checks), "failed": 0, "checks": checks, "candidateC1": None, "candidateAccepted": False}
    # A caller chooses a new file; never overwrite a previous observation.
    with args.out.open("x") as stream:
        stream.write(json.dumps(result, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    main()
