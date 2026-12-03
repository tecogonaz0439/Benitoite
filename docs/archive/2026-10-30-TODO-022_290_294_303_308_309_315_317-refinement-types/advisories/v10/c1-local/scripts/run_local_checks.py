#!/usr/bin/env python3
"""cargo-denyがある端末用。C1のchange又はreleaseの規定分だけを一度実行する。"""
import argparse
import json
from pathlib import Path
import re
import shutil
import sys
from common import Recorder, environment, fp, fresh_out, gate, inputs, require, stamp, versions, write


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--candidate", required=True)
    p.add_argument("--tree", required=True)
    p.add_argument("--base", required=True)
    p.add_argument("--level", choices=["change", "release"], required=True)
    p.add_argument("--db-path", type=Path, help="書き込み可能なRustSec DB。追跡設定は変更しない")
    p.add_argument("--timeout", type=int, default=1800)
    args = p.parse_args()
    require(args.base == "80e8127a4f7edff946529153b2002666cc35edc1" and args.timeout > 0, "計画のB0とtimeout")
    repo = args.repo.resolve()
    identity = gate(repo, args.candidate, args.tree)
    out = fresh_out(repo, args.out)
    rec = Recorder(out, repo)
    env = environment()
    if args.db_path:
        env["BENITOITE_ADVISORY_DB_PATH"] = str(args.db_path.resolve())
    result = dict(schemaVersion=1, started=stamp(), level=args.level, status="failed", **identity)
    try:
        result["inputsBefore"] = inputs(repo, args.candidate)
        result["tools"] = versions(rec, repo, env)
        selected = ["licenses", "advisories"] if args.level == "change" else ["advisories"]
        command = ["scripts/check.sh", "--level", args.level, "--base", args.base, "--only", ",".join(selected)]
        row, stdout, stderr = rec.call("dry-run", command + ["--dry-run"], repo, 60, env)
        require(row["returncode"] == 0 and re.findall(r"^   \[([a-z_]+)\] because", (stdout + stderr).decode("utf-8", "replace"), re.M) == selected, "規定した検査だけのdry-run")
        parent = repo / "target/check-advisories"
        before = {p.name for p in parent.iterdir()} if parent.exists() else set()
        row, stdout, stderr = rec.call("check/" + args.level, command, repo, args.timeout, env)
        created = [p for p in parent.iterdir() if p.name not in before] if parent.exists() else []
        require(len(created) == 1 and created[0].is_dir(), "同じ水準の勧告実行は一回、証拠ディレクトリ一個")
        shutil.copytree(created[0], out / "advisories")
        report = json.loads((out / "advisories/report.json").read_text())
        require([t["name"] for t in report["targets"]] == ["workspace", "fuzz"], "二lock別の結果")
        require(all(t["lock_sha256"] == t["lock_sha256_after"] for t in report["targets"]), "勧告実行中の二lock不変")
        result["advisories"] = {"report": "advisories/report.json", "unitExit": report["exit"], "targets": [{k: t[k] for k in ["name", "state", "count", "ids", "raw", "databases"]} for t in report["targets"]]}
        result["inputsAfter"] = inputs(repo, args.candidate)
        require(result["inputsBefore"] == result["inputsAfter"], "実入力の前後不変")
        result["after"] = gate(repo, args.candidate, args.tree)
        require(row["returncode"] == 0 and report["exit"] == 0, "規定した表示単位の終了。検出あり/未取得は別に残す")
        require((stdout + stderr).decode("utf-8", "replace").splitlines().count("selected checks passed") == 1, "規定分の完走")
        result["status"] = "completed"
    except Exception as exc:
        result["error"] = str(exc)
    finally:
        result.update(finished=stamp(), commands=rec.commands, candidateAccepted=False, advisoryAssessment="二対象のstateを別々に読む。単位終了0を検出0件や四ツール照合済みへ読み替えない。", licensesScope="changeの既存licenses単位はworkspaceの許諾照合。fuzzの二lock照合はadvisories単位。")
        write(out / "summary.json", result)
    return 0 if result["status"] == "completed" else 1


if __name__ == "__main__":
    sys.exit(main())
