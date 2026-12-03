#!/usr/bin/env python3
"""Read a candidate source tree and propose a ledger only after explicit approval.

This tool never runs Benitoite or changes the source tree. Its output is a
preparation artifact. The separate C1 capture gate must seal the final commit.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
D = "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types"
BASE_SHA = "a259f0296a24c3a9f75ddf7e398a2ad019c7c4079d104375faa555f7feb98e82"
DOC_SHA = "a1a91e41234fe84d434aa4aae684a96eecb2f89946b802117e8b3d8210151fbf"


def fingerprint(data):
    return {"sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}


def source(repo, name):
    path = Path(name)
    if path.is_absolute() or ".." in path.parts:
        raise ValueError("相対パスの制約: " + name)
    full = repo / ((D + "/v10/") if name.startswith("cli-inputs/") else "") / path
    if full.is_symlink() or not full.resolve().is_relative_to(repo):
        raise ValueError("候補外の入力: " + name)
    return full


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--approved", type=Path,
                        help="承認した全変更の配列。未指定なら差分を読むだけで台帳を出さない")
    args = parser.parse_args()
    repo = args.repo.resolve()
    baseline = (HERE / "evidence/base-ledger.tsv").read_bytes()
    if fingerprint(baseline)["sha256"] != BASE_SHA:
        raise ValueError("基準台帳の指紋")
    rows = list(csv.DictReader(io.StringIO(baseline.decode()), delimiter="\t"))
    if len(rows) != 718 or len({r["path"] for r in rows}) != 718:
        raise ValueError("基準718件と一意性")
    before = {r["path"]: {"sha256": r["sha256"], "bytes": int(r["bytes"])} for r in rows}
    now = {r["path"]: fingerprint(source(repo, r["path"]).read_bytes()) for r in rows}
    changes = [{"path": r["path"], "before": before[r["path"]], "after": now[r["path"]]}
               for r in rows if before[r["path"]] != now[r["path"]]]
    document = fingerprint((repo / D / "v10/cli-expectations.md").read_bytes())
    report = {"schemaVersion": 1, "provisional": True, "candidateC1": None,
              "baseLedger": fingerprint(baseline), "document": document,
              "ledgerCount": 718, "changes": changes,
              "candidateExecution": "未実施。最終C1のGit blobと清浄性は別の共通ゲートで照合する。"}
    ledger_output = None
    if args.approved:
        approved = json.loads(args.approved.read_text())
        if not isinstance(approved, list) or len({r["path"] for r in approved}) != len(approved):
            raise ValueError("承認配列の形式または重複")
        if {r["path"] for r in approved} != {r["path"] for r in changes}:
            raise ValueError("承認した変更パスと実際の718件内の変更が不一致")
        for item in approved:
            if not item.get("reason") or item["before"] != before[item["path"]] or item["after"] != now[item["path"]]:
                raise ValueError("旧新指紋と理由の承認が不一致: " + item["path"])
        if document["sha256"] != DOC_SHA:
            raise ValueError("事前固定したC1票と不一致")
        stream = io.StringIO(newline="")
        writer = csv.DictWriter(stream, fieldnames=["sha256", "bytes", "path"],
                                delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(dict(path=r["path"], **now[r["path"]]) for r in rows)
        ledger_output = stream.getvalue().encode()
        report["proposedLedger"] = fingerprint(ledger_output)
        report["approvedChanges"] = approved
    # Do not create partial output on validation failure, and never replace an output.
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "inventory.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    if ledger_output is not None:
        (args.out / "sha256.tsv").write_bytes(ledger_output)


if __name__ == "__main__":
    main()
