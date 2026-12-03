#!/usr/bin/env python3
"""採取の控えの計画作成・拒否を確認する。候補 CLI は起動しない。"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

C = "5beeec48237a76ea28af6f566c295c8745fdfbb5"
V10 = "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10"


def save(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-repo", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    package = Path(__file__).resolve().parent
    report = args.report.resolve()
    if report.exists():
        raise ValueError("検証記録の出力先が既に存在する")
    report.mkdir(parents=True)
    temporary = Path(tempfile.mkdtemp(prefix="benitoite-cli-repin-plan-", dir="/private/tmp"))
    repo = temporary / "candidate"
    clones = []
    for argv in (["git", "clone", "--shared", "--no-checkout", str(args.source_repo), str(repo)],
                 ["git", "--no-optional-locks", "-C", str(repo), "checkout", "--detach", C]):
        process = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        clones.append(dict(argv=argv, exit_code=process.returncode, stdout=process.stdout.decode(), stderr=process.stderr.decode()))
        if process.returncode:
            save(report / "clone.json", clones)
            raise ValueError("固定候補の一時 clone の作成に失敗")
    save(report / "clone.json", clones)
    ast.parse((package / "capture.py").read_text())
    results = []
    def run(name, ledger=None, okay=False, candidate_override=None):
        output = temporary / (name + "-output")
        assert not output.exists()
        argv = [sys.executable, "-B", str(package / "capture.py"), "--repo", str(repo),
                "--output", str(output), "--plan-only"]
        if ledger:
            argv += ["--ledger", str(ledger)]
        if candidate_override:
            argv += ["--candidate", candidate_override]
        process = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        (report / (name + ".stdout")).write_bytes(process.stdout)
        (report / (name + ".stderr")).write_bytes(process.stderr)
        record = dict(name=name, argv=argv, exit_code=process.returncode, output=str(output),
                      expected_success=okay, accepted=(process.returncode == 0) == okay,
                      observations_exist=(output / "observations.jsonl").exists(),
                      raw_cli_output_exists=any(output.rglob("*.bin")))
        if (output / "manifest.json").exists():
            manifest = json.loads((output / "manifest.json").read_text())
            save(report / (name + ".manifest.json"), manifest)
            record["manifest"] = manifest
        results.append(record)
        assert record["accepted"] and not record["observations_exist"] and not record["raw_cli_output_exists"], record
        return output, record
    original_output, _ = run("original-ledger-rejected")
    old = json.loads((original_output / "input-verification.json").read_text())
    assert len(old) == 718 and sum(not r["ok"] for r in old) == 15
    _, strict = run("explicit-ledger-plan", package / "sha256.tsv", okay=True)
    manifest = strict["manifest"]
    assert manifest["counts"]["execute"] == 568 and manifest["counts"]["alias"] == 234
    assert manifest["inputs_verified"] == 718 and manifest["designer_decision_recorded"] is False
    assert manifest["generation_self_record_role"] == "producer_self_record_only"
    assert manifest["plan_only"] is True and manifest["complete"] is False
    for name, target in [("new-ledger-tampered", "sha256.tsv"),
                         ("original-ledger-tampered", "original-sha256.tsv"),
                         ("diagnostic-expectation-tampered", "diagnostic-expectations.json")]:
        copied = temporary / name
        shutil.copytree(package, copied, ignore=shutil.ignore_patterns("__pycache__"))
        path = copied / target
        data = path.read_bytes()
        path.write_bytes(data + b"\n")
        run(name, copied / "sha256.tsv")
    dirty_path = repo / V10 / "cli-inputs/O124/01/main.bnt"
    original = dirty_path.read_bytes()
    try:
        dirty_path.write_bytes(original + b"\n// preflight negative case\n")
        run("tracked-input-tampered", package / "sha256.tsv")
    finally:
        dirty_path.write_bytes(original)
    copied = temporary / "producer-self-claim"
    shutil.copytree(package, copied, ignore=shutil.ignore_patterns("__pycache__"))
    generation = json.loads((copied / "generation.json").read_text())
    generation.update(designer_decision_recorded=True, approved=True, status="approved-by-producer-self-claim")
    save(copied / "generation.json", generation)
    _, self_claim = run("producer-self-claim", copied / "sha256.tsv", okay=True)
    assert self_claim["manifest"]["designer_decision_recorded"] is False
    assert self_claim["manifest"]["generation_self_record_role"] == "producer_self_record_only"
    parent = subprocess.check_output(["git", "--no-optional-locks", "-C", str(repo), "rev-parse", C + "^"], text=True).strip()
    subprocess.run(["git", "--no-optional-locks", "-C", str(repo), "checkout", "--detach", parent],
                   check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    run("other-commit-with-matching-candidate-option", package / "sha256.tsv", candidate_override=parent)
    assert "候補の実HEAD/木が固定候補Cと異なる" in (report / "other-commit-with-matching-candidate-option.stderr").read_text()
    summary = dict(candidate=C, temporary_workspace=str(temporary), cases=len(results),
                   all_expected_results=all(r["accepted"] for r in results),
                   cli_execution_performed=False, original_ledger_mismatches=15,
                   strict_inputs_verified=718, execution_rows=568,
                   producer_claim_does_not_approve=True,
                   capture_sha256=hashlib.sha256((package / "capture.py").read_bytes()).hexdigest(),
                   validation_sha256=hashlib.sha256((package / "validation.py").read_bytes()).hexdigest(),
                   results=results)
    save(report / "summary.json", summary)
    print(json.dumps({k: v for k, v in summary.items() if k != "results"}, ensure_ascii=False))


if __name__ == "__main__":
    main()
