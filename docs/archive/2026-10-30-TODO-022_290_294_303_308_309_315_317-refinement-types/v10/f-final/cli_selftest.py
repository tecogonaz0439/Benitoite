#!/usr/bin/env python3
"""小さい記録を渡し、実際の Python CLI の終了状態を確かめる。"""

import argparse
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from draft import BUDGET, NODES, ROOT, config, f, units_for, zip_equal
from formal_proof_compare import _fixture as proof_fixture
from readback_selftest import compose, make
from retry import MARKER, OK, POLICY

HERE = Path(__file__).resolve().parent
FORMAL = ROOT / "scripts/check"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    f._write(path, data)


def checkout(path):
    # 編集中でも別の清浄な作業木で本物の Git の照合を通す。Git の記録は書き換えない。
    def git(*args):
        return subprocess.check_output(["git", "-C", str(path), *args], text=True,
                                       env=dict(os.environ, GIT_OPTIONAL_LOCKS="0")).strip()

    assert not git("status", "--porcelain", "--untracked-files=all"), "清浄な作業木を指定する"
    head = git("rev-parse", "HEAD")
    return dict(GIT_DIR=git("rev-parse", "--absolute-git-dir"), GIT_WORK_TREE=str(path),
                V10_HEAD=head, GIT_OPTIONAL_LOCKS="0")


def cli(script, *args, env=None, status=0, message=None, quiet=False):
    proc = subprocess.run([sys.executable, "-B", str(HERE / script), *map(str, args)], cwd=ROOT,
                          env=dict(os.environ, **(env or {})), capture_output=True, text=True)
    assert proc.returncode == status, (script, args, proc.returncode, proc.stdout, proc.stderr)
    if message is not None:
        assert message in proc.stderr, (script, args, message, proc.stderr)
    if quiet:
        assert not (proc.stdout or proc.stderr), (script, args, proc.stdout, proc.stderr)
    return proc.stdout


def observation(root):
    for label, child, status in (("ok", "true", 0), ("failed", "false", 1)):
        stage = root / label
        cli("observe.py", "stage", stage, "--", child, status=status)
        saved = f._read(stage / "status.json")
        assert (saved["state"], saved["exit"], saved["childExit"], saved["command"]) == (
            "finished", status, status, [child])
    cli("readback.py", "passed", root / "ok/status.json", quiet=True)
    cli("readback.py", "passed", root / "failed/status.json", status=1, message="前の段が成功していない")

    pilot = root / "pilot.json"
    cap = 64 * 1024**3
    data = dict(state="finished", exit=0, scopeMemoryMaxBytes=cap, scopeSwapMaxBytes=0, scopePeakBytes=1)
    write(pilot, data)
    cli("readback.py", "pilot_ready", pilot, quiet=True)
    write(pilot, dict(data, scopePeakBytes=cap + 1))
    cli("readback.py", "pilot_ready", pilot, status=1, message="小試行の scope の最大値")

    source, manifest = root / "pilot.json", root / "tree.json"
    cli("observe.py", "manifest", root, manifest, source.name)
    assert f._read(manifest) == [f._reference(root, source)]
    cli("observe.py", "manifest", root, manifest, source.name, status=1, message="指紋の上書きは禁止")
    cli("observe.py", "check", root, manifest, source.name)
    write(source, data)
    cli("observe.py", "check", root, manifest, source.name, status=1, message="SHA-256 が異なる")
    print("記録・目録と前段の終了、小試行の上限の CLI を確認")


def plan_fixture(root, head):
    group, name = f._BATCH_WITHOUT_REUSE
    keys = [dict(group=group, input=name), *(dict(group="golden", input=f"fixture-{i}.bnt") for i in range(2))]
    surface = [dict(id=f"surface-all-{i:04d}", stage="surface-all", first=i, last=i+1, keys=[key],
                    rowKeys=[dict(key, kind="program", name=None)], expected=[], dependsOn=[])
               for i, key in enumerate(keys)]
    # 全段の依存を持つが、各部分の中身は起動と配分の照合に必要な欄に限る。
    units = units_for(surface, {BUDGET: None})
    next(unit for unit in units if unit["stage"] == BUDGET[1])["expected"] = []
    path = root / "execution-plan.json"
    write(path, dict(version=2, distributed=True, profile="full", head=head, base=head,
                     source=dict(changedPaths=[], diffSha256=sha256(b"").hexdigest(), untracked=[]),
                     tools=[dict(name=name, version="fixture", sha256="0"*64)
                            for name in ("lean", "lean-toolchain", "rustc")],
                     config=config(), artifacts=[], units=units))
    return path


def result_part(plan, unit, node, **extra):
    environment = dict(head=plan["head"], worker=node, node=node, platform="fixture", architecture="fixture",
                       role="part", leanToolchain="fixture", leanVersion="fixture", rustcVersion="fixture",
                       leanArgs=plan["config"]["leanArgs"], memoryLimitBytes=None, peakRssBytes=None)
    return dict({name: unit[name] for name in f._UNIT_FIELDS}, environment=environment, **extra)


def distributed(root, env):
    root.mkdir()
    cli("draft.py", "state", env=env, quiet=True)
    cli("draft.py", "state", env=dict(env, V10_HEAD=""), status=1, message="実行 HEAD が異なる")
    cli("draft.py", "inventory")
    path = plan_fixture(root, env["V10_HEAD"])
    parts, allocations = root / "parts.tsv", root / "allocations.json"
    cli("draft.py", "allocate", path, parts, env=env)
    allocation = f._read(allocations)
    assert allocation["partsSha256"] == f.digest(parts)
    cli("draft.py", "allocate", path, parts, env=env, status=1, message=parts.name)
    cli("draft.py", "record-allocation", path, parts, env=env, quiet=True)
    assert f._read(allocations) == allocation

    body, scripts = root / "body-limits.json", root / "scripts.tree.json"
    plan_sha = f.digest(path)
    write(body, dict(head=env["V10_HEAD"], planSha256=plan_sha, differences=[], counts=dict(matched=1)))
    write(scripts, [])
    pilot = root / "pilot-decision.json"
    worker = root / "worker-decision.json"
    decision = dict(planSha256=plan_sha, bodyLimitsSha256=f.digest(body), partsSha256=f.digest(parts),
                    scriptSha256=f.digest(scripts), reviewer="対照", date="2026-11-30",
                    scopeDecision="小試行", timing="対照")
    write(pilot, decision)
    active = dict(decision, pilotDecisionSha256=f.digest(pilot), retryPolicy=POLICY)
    write(worker, active)
    for phase, ballot in (("pilot", pilot), ("worker", worker)):
        cli("readback.py", "review", root, path, phase, env=env, quiet=True)
        data = f._read(ballot)
        write(ballot, dict(data, scriptSha256="0"*64))
        cli("readback.py", "review", root, path, phase, env=env, status=1,
            message="起動判断は同じ計画・台本・部分配分を指していない")
        write(ballot, data)

    plan = f._read(path)
    units = {u["id"]: u for u in plan["units"]}
    roots = {node: (root if node == NODES[-1] else root / "incoming") / f"results-{node}" for node in NODES}
    for row in allocation["builds"] + [r for r in allocation["comparisons"].values() if r["wave"] != "final"]:
        node, identifier = row["machine"], row["id"]
        prefix = Path("machines") / node if "wave" not in row else Path()
        dest = roots[node] / prefix / identifier / "part.json"
        write(dest, result_part(plan, units[identifier], node, planSha256=plan_sha, exit=OK, artifacts=[]))
    cli("readback.py", "sources", path, parts, *roots.values(), env=env)
    (roots[NODES[0]] / "surface-all-0000/part.json").unlink()
    cli("readback.py", "sources", path, parts, *roots.values(), env=env, status=1, message="受信結果に部分")
    assert list(zip_equal([1, 2], [3, 4])) == [(1, 3), (2, 4)]
    for left, right in (([1], []), ([], [1])):
        try:
            zip_equal(left, right)
        except ValueError as error:
            assert "列の長さが異なる" in str(error)
        else:
            raise AssertionError("長さが異なる列を拒否しなかった")

    saved_parts = parts.read_bytes()
    parts.write_text("machine\twave\tid\n", encoding="utf-8")
    cli("draft.py", "record-allocation", path, parts, env=env, status=1, message="部分の欠落")
    parts.write_bytes(saved_parts)
    retries(root, path, plan, units, env)
    print("候補の照合、配分、起動判断、受信と走り直しの CLI を確認")


def retries(root, path, plan, units, env):
    identifier, node = "program-desugar-0000", NODES[-1]
    attempt = root / "attempts" / identifier
    attempt.mkdir(parents=True)
    log = attempt / "child.log"
    log.write_text(MARKER + "\n", encoding="utf-8")
    ref = f._reference(attempt, log)
    sha = f.digest(path)
    unit = units[identifier]
    failed = dict(OK, code=2)
    part = attempt / "part.json"
    write(part, result_part(plan, unit, node, planSha256=sha, exit=failed, rows=[], counts=f._counts([]),
                            artifacts=[ref], commandExits=[dict(key=unit["keys"][0], argv=["surfaceCheck"],
                                                               exit=failed, artifact=ref, proofExchange=None)]))
    approval = dict(id=identifier, machine=node, head=plan["head"], planSha256=sha, partSha256=f.digest(part),
                    witnesses=[log.name], cause="対照の原因", fix="対照の直し", reviewer="対照", date="2026-11-30")
    write(attempt.with_suffix(".json"), approval)
    args = (root, path, node, identifier)
    cli("retry.py", "start", *args, env=env, quiet=True)
    cli("retry.py", "start", *args, env=env, status=1, message=".started.json")

    results = root / f"results-{node}"
    write(results / identifier / "part.json", result_part(plan, unit, node, planSha256=sha, exit=OK))
    status = root / "logs" / node / f"retry-{identifier}" / "status.json"
    bundle = path.with_name("bundle")
    command = ["bash", "scripts/check-formal.sh", "run-worker", "--plan", str(path), "--input", str(bundle),
               "--machine", node, "--jobs", "1", "--output", str(results), "--part", identifier]
    write(status, dict(state="finished", exit=1, command=command))
    cli("retry.py", "finish", *args, status=1, message="終了 0 ではない")
    cli("retry.py", "seal", root, node, status=1, message="走り直しの終了記録がない")
    write(status, dict(state="finished", exit=0, command=command))
    cli("retry.py", "finish", *args, quiet=True)
    cli("retry.py", "seal", root, node, quiet=True)
    for machine in NODES[:-1]:
        write(root / "incoming" / f"results-{machine}.retries.json", {})
    cli("retry.py", "collect", root, path, env=env, status=1, message="記録の欠落")
    cli("retry.py", "collect", root, path, f"{identifier}={attempt}", approval["cause"], approval["fix"],
        env=env, quiet=True)
    assert f._read(root / "retry-ledger.json")[identifier]["approval"] == approval


def comparisons(root):
    path = make(root / "result")
    compose(path)
    merged = path.parent / "merged"
    verify = ("verify", "--plan", path, "--output", merged, "--final")
    cli(FORMAL / "formal_plan.py", *verify)
    different = root / "other"
    report = root / "diff.json"
    args = ("compare-results", "--left", merged, "--right", different, "--output", report)
    write(different / "results.json", dict(parts=[]))
    cli(FORMAL / "formal_plan.py", *args, status=1, message="part")
    cli(FORMAL / "formal_plan.py", "compare-results", "--left", merged, "--right", merged, "--output", report)
    assert f._read(report)["differences"] == []
    write(path, {})
    cli(FORMAL / "formal_plan.py", *verify, status=2, message="published plan SHA-256 differs")

    left, same = (proof_fixture(root / name) for name in ("proof-left", "proof-same"))
    lost = proof_fixture(root / "proof-lost", proved=False, used=0)
    args = ("--left", left, "--output", report, "--right")
    cli(FORMAL / "formal_proof_compare.py", *args, same)
    assert f._read(report)["failures"] == []
    cli(FORMAL / "formal_proof_compare.py", *args, lost, status=1, message="lost:")
    assert "provedLost" in {row["condition"] for row in f._read(report)["failures"]}
    print("最終の検証と二つの前後差の CLI を確認")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("temporary_directory", type=Path)
    parser.add_argument("--clean-tree", type=Path, default=ROOT)
    args = parser.parse_args()
    env = checkout(args.clean_tree.resolve(strict=True))
    with TemporaryDirectory(dir=args.temporary_directory, prefix="v10-cli-") as temporary:
        root = Path(temporary).resolve()
        observation(root / "observe")
        distributed(root / "distributed", env)
        comparisons(root / "compare")


if __name__ == "__main__":
    main()
