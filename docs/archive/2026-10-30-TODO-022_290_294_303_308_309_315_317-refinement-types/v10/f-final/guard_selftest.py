#!/usr/bin/env python3
"""Bash の停止条件と、走り直し・定数の照合をビルドなしで確かめる。"""

import argparse
from collections import Counter
from copy import deepcopy
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch

import controls
import readback
import retry
from draft import f
from observe import write

HERE = Path(__file__).resolve().parent
ID = "program-desugar-0000"
MACHINE = "mpgz690edgew"


def rejects(action, message):
    try:
        action()
    except (ValueError, OSError) as error:
        assert message in str(error), (message, str(error))
    else:
        raise AssertionError(message)


def shell_guards(root, bash):
    bin_ = root / "bin"
    bin_.mkdir(parents=True)
    script = root / "docs/change/v10/f-final/run.sh"
    script.parent.mkdir(parents=True)
    shutil.copyfile(HERE/"run.sh", script)
    r = root/"target/shell-guards"
    r.mkdir(parents=True)
    (r/"parts.tsv").write_text(f"machine\twave\tid\n{MACHINE}\tparallel\t{ID}\n")
    stub = """#!/bin/sh
case "${0##*/}" in
hostname) printf '%s\\n' mock-host; exit 0 ;;
python3)
    case "$1" in
        -c)
            if [ -n "${MOCK_PYTHON_VERSION:-}" ]; then
                exec "$TEST_PYTHON" -c 'import sys; sys.version_info = (3, int(sys.argv[1]), 0); exec(sys.argv[2])' "$MOCK_PYTHON_VERSION" "$2"
            fi
            exec "$TEST_PYTHON" "$@" ;;
        -B)
            case "${2##*/}:$3" in
                draft.py:state|observe.py:check|readback.py:passed|readback.py:pilot_ready|readback.py:review) exit 0 ;;
                observe.py:stage)
                    case "$*" in
                         */received-*|*/before-collect*) exit 0 ;;
                    esac ;;
                retry.py:start)
                    printf '%s\\n' '承認の入口へ到達'
                    exit 42 ;;
            esac ;;
    esac ;;
esac
printf '%s\\n' '守りを通り抜け、許可していないコマンドに到達' >&2
exit 91
"""
    for name in ("hostname", "python3", "cargo", "lake", "ssh", "ps"):
        p = bin_/name
        p.write_text(stub)
        p.chmod(0o755)
    env = dict(os.environ, PATH=f"{bin_}:/usr/bin:/bin", V10_HEAD="1"*40, V10_HOST="mock-host",
               V10_RUN="shell-guards", V10_CARGO_TARGET=str(root/"target"), TEST_PYTHON=sys.executable,
               MOCK_PYTHON_VERSION="")
    checked = 0

    def run(args, message, **extra):
        nonlocal checked
        proc = subprocess.run([bash, str(script), *args], env=dict(env, **extra), capture_output=True, text=True)
        assert proc.returncode == 2 and message in proc.stderr, (args, proc.returncode, proc.stdout, proc.stderr)
        checked += 1

    run([MACHINE, "build"], "相対出力先名が不正", V10_RUN="../bad")
    run([MACHINE, "build"], "短いホスト名が指定と異なる", V10_HOST="other-host")
    run(["bad-node", "build"], "機械の指定が不正")
    run([MACHINE, "unknown"], "段の指定が不正")
    run(["m1macmini", "prepare"], "mpgz690edgew だけ")
    run(["m1macmini", "serial"], "mpgz690edgew だけ")
    run([MACHINE, "build"], "Cargo 出力先は絶対パス", V10_CARGO_TARGET="relative")
    run([MACHINE, "build"], "Python 3.9 以上", MOCK_PYTHON_VERSION="8")
    run([MACHINE, "retry"], "部分 ID を一つ")
    run([MACHINE, "retry", "../bad"], "部分 ID を一つ")
    run([MACHINE, "retry", ID, "extra"], "部分 ID を一つ")
    run([MACHINE, "old"], "旧合成の置き場")
    run([MACHINE, "report", "../bad"], "再読名")
    run([MACHINE, "pilot"], "割り当てが空")
    run([MACHINE, "retry", "missing-0000"], "割り当て外")
    out = r/f"results-{MACHINE}"/ID
    out.mkdir(parents=True)
    run([MACHINE, "retry", ID], "初回の部分を退避")
    out.rmdir()
    run([MACHINE, "retry", ID], "初回の原本または走り直しの承認がない")
    attempt = r/"attempts"/ID
    attempt.mkdir(parents=True)
    (attempt/"part.json").touch()
    (attempt.with_suffix(".json")).touch()
    retry_log = r/"logs"/MACHINE/f"retry-{ID}"
    retry_log.mkdir(parents=True)
    run([MACHINE, "retry", ID], "走り直しは一回だけ")
    retry_log.rmdir()
    run([MACHINE, "close", "--attempt"], "一組で指定する")
    run([MACHINE, "close", "--attempt", f"{ID}=bad", "--cause", "原因", "--fix", "直し"], "--attempt の指定が不正")
    args = ["--attempt", f"{ID}={attempt}", "--cause", "原因", "--fix", "直し"]
    run([MACHINE, "close", *args, *args], "--attempt が重複")
    proc = subprocess.run([bash, str(script), MACHINE, "retry", ID], env=dict(env, MOCK_PYTHON_VERSION="9"),
                          capture_output=True, text=True)
    assert proc.returncode == 42 and "承認の入口へ到達" in proc.stdout, proc
    print(f"Bash の守り 負例 {checked} と承認入口までの正例 1")


def retry_guards(root):
    prep = root/"prep"
    prep.mkdir(parents=True)
    plan_path = prep/"execution-plan.json"
    key = f._gate_key("program-desugar")
    unit = dict(id=ID, stage=ID.removesuffix("-0000"), first=0, last=1, keys=[key],
                rowKeys=[], expected=[], dependsOn=[])
    plan = dict(head="1"*40, version=2, distributed=True, config=dict(leanArgs=["-M", "12288"],
                                                                               memoryLimits=f._MEMORY_LIMITS))
    write(plan_path, plan)
    sha = f.digest(plan_path)
    tools = {k: {"version": "test"} for k in ("lean-toolchain", "lean", "rustc")}
    env = dict(head=plan["head"], worker=MACHINE, node=MACHINE, platform="Linux", architecture="fixture",
               role="part", leanToolchain="test", leanVersion="test", rustcVersion="test",
               leanArgs=plan["config"]["leanArgs"], memoryLimitBytes=None, peakRssBytes=None)
    prefix = root/"attempts"/ID
    prefix.mkdir(parents=True)
    log = prefix/"command-0000.log"
    part_path = prefix/"part.json"
    approval_path = prefix.with_suffix(".json")
    failed = dict(code=2, signal=None, timedOut=False)

    def setup(marker=retry.MARKER, rows=(), child_exit=failed, head=plan["head"], extra_child=False):
        log.write_text(marker+"\n")
        ref = f._reference(prefix, log)
        child = dict(key=key, argv=["surfaceCheck"], exit=child_exit, proofExchange=None, artifact=ref)
        part = dict({k: unit[k] for k in f._UNIT_FIELDS}, planSha256=sha, rows=list(rows),
                    counts=f._counts(rows), environment=dict(env, head=head),
                    artifacts=[ref], commandExits=[child], exit=failed)
        if extra_child:
            part["commandExits"].append(dict(child, exit=dict(failed, code=1)))
        write(part_path, part)
        approval = dict(id=ID, machine=MACHINE, head=plan["head"], planSha256=sha, partSha256=f.digest(part_path),
                        witnesses=[log.name], cause="子が一覧から消えた", fix="一並びにする", reviewer="対照", date="2026-11-30")
        write(approval_path, approval)
        return approval

    def check(**kw):
        return retry.validate_failure(plan_path, plan, unit, tools, MACHINE, part_path, setup(**kw))

    check()
    rejects(lambda: check(marker="process-tree RSS watch failed: invalid ps process row"), "原ログ")
    rejects(lambda: check(marker="stopped at the memory limit"), "原ログ")
    rejects(lambda: check(child_exit=dict(code=None, signal=None, timedOut=True)), "見張り以外")
    rejects(lambda: check(extra_child=True), "見張り以外")
    rejects(lambda: check(head="2"*40), "part HEAD differs")

    def row(comparison, rust, lean):
        return dict(key=dict(group="golden", input="small", kind="program", name=None), comparison=comparison,
                    rust=dict(status=rust), lean=dict(status=lean), proof=None)
    for item in (row("mismatched", "rejected", "accepted"), row("matched", "preparationFailed", "preparationFailed"),
                 row("matched", "accepted", "rejected")):
        rejects(lambda: check(rows=[item]), "判定の不一致・準備失敗・P1")
    approval = setup()
    rejects(lambda: retry.validate_failure(plan_path, plan, unit, tools, MACHINE, part_path,
                                            dict(approval, reviewer="")), "原因・直し・判断者")
    rejects(lambda: retry.independent({ID: unit, "other": dict(dependsOn=[ID])}, ID), "依存のある失敗部分")

    decision = {"retryPolicy": retry.POLICY}
    write(root/"worker-decision.json", decision)
    table = {ID: {"machine": MACHINE, "wave": "parallel"}}
    with patch.object(retry, "context", return_value=(plan, {ID: unit}, tools, table, decision)):
        retry.start(root, plan_path, MACHINE, ID)
        rejects(lambda: retry.start(root, plan_path, MACHINE, ID), "File exists")
        target = root/f"results-{MACHINE}"/ID/"part.json"
        target.parent.mkdir(parents=True)
        write(target, dict(id=ID, planSha256=sha, exit=retry.OK, environment=env))
        status = root/"logs"/MACHINE/f"retry-{ID}"/"status.json"
        status.parent.mkdir(parents=True)
        argv = ["bash", "scripts/check-formal.sh", "run-worker", "--plan", str(plan_path), "--input", str(prep/"bundle"),
                "--machine", MACHINE, "--jobs", "1", "--output", str(target.parent.parent), "--part", ID]
        write(status, dict(state="finished", exit=1, command=argv))
        rejects(lambda: retry.finish(root, plan_path, MACHINE, ID), "終了 0 ではない")
        write(status, dict(state="finished", exit=0, command=argv))
        retry.finish(root, plan_path, MACHINE, ID)
        retry.seal(root, MACHINE)
        (root/"incoming").mkdir()
        for machine in ("m1macmini", "intelmacmini"):
            write(root/"incoming"/f"results-{machine}.retries.json", {})
        args = [f"{ID}={prefix}", approval["cause"], approval["fix"]]
        rejects(lambda: retry.collect(root, plan_path, []), "記録の欠落")
        rejects(lambda: retry.collect(root, plan_path, args+args), "重複または終了記録なし")
        rejects(lambda: retry.collect(root, plan_path, [args[0], "異なる原因", args[-1]]), "--cause・--fix")
        retry.collect(root, plan_path, args)

        # 採用した部分と初回が要約に残る。三試行なら再読も拒む。
        published = root/"merged"
        initial = published/"failed"/ID/"0000"/"part.json"
        initial.parent.mkdir(parents=True)
        shutil.copyfile(part_path, initial)
        adopted = published/ID/"part.json"
        adopted.parent.mkdir()
        shutil.copyfile(target, adopted)
        a, b = (f._reference(published, p) for p in (initial, adopted))
        selection = dict(id=ID, machine=MACHINE, resultPath=b["path"], sha256=b["sha256"], attempts=[
             dict(a, outcome="failed", cause=approval["cause"], fix=approval["fix"], rerunOf=None),
             dict(b, outcome="passed", cause=None, fix=None, rerunOf=a["sha256"])])
        ledger = f._read(root/"retry-ledger.json")
        history = readback.attempt_history(published, selection, ledger)
        assert history["attempts"] == 2 and history["reviewer"] == "対照" and history["exit"] == failed
        rejects(lambda: readback.attempt_history(published, dict(selection, attempts=selection["attempts"]+[a]), ledger),
                "走り直しは一回だけ")
    print("走り直し 2 正例（開始・受領と履歴）、16 負例")


def race_guards(root):
    """表層の初回失敗で、競合が説明する mismatched と本番の上限の検査の競合だけを受け入れる。"""
    from readback_selftest import make

    root.mkdir(parents=True)
    mini = make(root/"mini", keys=[dict(group="golden", input="one.bnt")])
    base = f._read(mini)
    [unit] = base["units"]
    identifier = unit["id"]
    tools = {k: {"version": "対照"} for k in ("lean-toolchain", "lean", "rustc")}
    failed = dict(retry.OK, code=2)
    checked = Counter()

    def attempt(label, kind, change=None):
        """kind は batch（比較の一括入口の競合）か production（本番の上限の検査の競合）。"""
        case = root/label
        plan = deepcopy(base)
        plan.update(version=2, distributed=True, head="1"*40)
        if kind == "production":
            plan["config"]["productionProofMultiplier"] = 1
        plan_path = case/"prep/execution-plan.json"
        plan_path.parent.mkdir(parents=True)
        write(plan_path, plan)
        where = case/"attempts"/identifier
        shutil.copytree(root/"mini/parts"/identifier, where)
        surf = f._read(where/"surface-report.json")
        log = where/"input-0000"/("command-0001.log" if kind == "batch" else "command-0002.log")
        log.write_text("raw Lean output\n" + retry.MARKER + "\n")
        original = surf["commandExits"][0]
        if kind == "batch":
            child = dict(original, argv=["surfaceCheckAll"], exit=failed, artifact=f._reference(where, log),
                         proofExchange=dict(round=0, phase="queries"))
            surf["inputs"][0]["batch"].update(reason="surfaceCheckAll exit; see command-0001.log", report=None)
            surf["proofRuns"] = surf["proofRuns"][:1]
            part_exit = failed
        else:
            original["proofExchange"] = dict(round=0, phase="queries")
            child = dict(original, argv=["surfaceCheck", "production"], exit=failed,
                         artifact=f._reference(where, log), proofExchange=None)
            part_exit = dict(retry.OK, code=1)
        surf["commandExits"].append(child)
        if change is not None:
            part_exit = change(surf, where) or part_exit
        write(where/"input-0000/scope.json", surf["inputs"][0])
        write(where/"surface-report.json", surf)
        part = f._read(where/"part.json")
        rows = f._surface_rows(unit, surf, where)
        part.update(planSha256=f.digest(plan_path), rows=rows, counts=f._counts(rows), exit=part_exit,
                    commandExits=surf["commandExits"], proofRuns=surf["proofRuns"],
                    environment=dict(part["environment"], head=plan["head"], worker=MACHINE, node=MACHINE,
                                     rustcVersion="対照"),
                    artifacts=[f._reference(where, path) for path in sorted(where.rglob("*"))
                               if path.is_file() and path.name != "part.json"])
        write(where/"part.json", part)
        witnesses = [c["artifact"]["path"] for c in part["commandExits"] if c["exit"] != retry.OK
                     and not (f._production_child(unit, plan["config"], c) and c["exit"] == dict(retry.OK, code=1))]
        approval = dict(id=identifier, machine=MACHINE, head=plan["head"], planSha256=f.digest(plan_path),
                        partSha256=f.digest(where/"part.json"), witnesses=witnesses, cause=retry.MARKER,
                        fix="一並びで走り直す", reviewer="対照", date="2026-12-01")
        return lambda: retry.validate_failure(plan_path, plan, unit, tools, MACHINE, where/"part.json", approval)

    batch = attempt("batch", "batch")
    part = batch()
    assert [r["comparison"] for r in part["rows"]].count("mismatched") == 1, part["rows"]
    checked["positive"] += 1
    part = attempt("production", "production")()
    assert part["counts"]["mismatched"] == 0 and part["exit"]["code"] == 1, part
    checked["positive"] += 1

    def unrelated(surf, where):
        surf["inputs"][0]["batch"]["reason"] = "競合と無関係な失敗"

    def other_exit(surf, where):
        return dict(failed, code=3)

    def outside_input(surf, where):
        log = where/"command-0001.log"
        (where/"input-0000/command-0001.log").rename(log)
        surf["commandExits"][-1]["artifact"] = f._reference(where, log)

    def unknown_entry(surf, where):
        surf["commandExits"][-1]["argv"] = ["otherTool"]

    def production_mismatch(surf, where):
        # 本番の検査だけが競合したのに、比較の一括入口の行が unknown になっている。
        surf["inputs"][0]["batch"].update(reason="surfaceCheckAll exit; see command-0002.log", report=None)
        surf["proofRuns"] = surf["proofRuns"][:1]

    for label, kind, change, message in (
        ("unrelated", "batch", unrelated, "競合でない mismatched"),
        ("other-exit", "batch", other_exit, "初回の部分と子の終了が違う"),
        ("outside-input", "batch", outside_input, "入力とログの位置が違う"),
        ("unknown-entry", "batch", unknown_entry, "入口が不明"),
        ("production-mismatch", "production", production_mismatch, "競合でない mismatched"),
    ):
        rejects(attempt(label, kind, change), message)
        checked["negative"] += 1
    print(f"表層の競合の走り直し 正例 {checked['positive']}（一括入口・本番の検査）、負例 {checked['negative']}")


def constant_guards():
    spec = controls.expected(100000)["single.bnt"]
    rust = dict(kind="checkReport", status="ok", complete=True, executed=False,
                proofSteps=dict(limit=spec[0], packages=[], functions=[dict(symbol="value", limit=controls.limit(1, "function"))]))
    lean = dict(rust=dict(status="accepted"), lean=dict(status="accepted", reason=None, detail=dict(result={"ok": True})))
    item = dict(constants=[dict(name="const:1", package="root", effectiveProofSteps=100000, body="unit"),
                          dict(name="const:2", package="root", effectiveProofSteps=100000,
                               body={"constName": {"name":"const:1"}})],
                definitions=[dict(name=".value (fn:3)", scope=dict(inScope=dict(surface=dict(
                    package="root", implementation=None, effectiveProofSteps=1, header=dict(proofSteps=1),
                    body={"constName": {"name":"const:2"}}))))])
    controls.check_cli(rust, lean, spec)
    controls.check_exchange(item, spec, 100000)
    bad = deepcopy(rust)
    bad["proofSteps"]["functions"][0]["limit"]["source"] = "default"
    rejects(lambda: controls.check_cli(bad, lean, spec), "関数の証明上限")
    bad = deepcopy(lean)
    bad["lean"]["detail"]["result"]["ok"] = False
    rejects(lambda: controls.check_cli(rust, bad, spec), "両側の受理がない")
    bad = deepcopy(item)
    bad["constants"][1]["effectiveProofSteps"] = 1
    rejects(lambda: controls.check_exchange(bad, spec, 100000), "宣言元の上限")
    print("定数の再読の正例 1、出どころ・Lean 終端・宣言元の上限の負例 3")


def writer_lines(data):
    """binding_relation_inventory と同じく、標準入力を 1 行に 1 件の JSON として読む。"""
    import json

    rows = []
    for line in data.decode().splitlines():
        try:
            rows.append(json.loads(line))
        except json.JSONDecodeError as error:
            raise ValueError(f"writer が読めない行 {error}") from None
    return rows


def writer_request_guards(root):
    root.mkdir()
    # 実機の定数の対照と同じ形の依頼。パスは空白と非 ASCII を含めて、1 行に収まることも確かめる。
    request = dict(key="single.bnt", group=controls.GROUP, path=str(root / "定数 single.bnt"), form="file",
                   requireMain=True, verifyWriter=True, exchangeDir=str(root / "exchange"))
    path = root / "writer-request.json"
    data = controls.writer_request(path, request)
    assert path.read_bytes() == data and data.count(b"\n") == 1 and data.endswith(b"\n")
    assert writer_lines(data) == [request]
    rejects(lambda: controls.writer_request(path, request), "")
    # 直す前の渡し方（字下げ付きの JSON）は writer の読み方で 1 行目から読めない。
    write(root / "indented.json", request)
    rejects(lambda: writer_lines((root / "indented.json").read_bytes()), "writer が読めない行")
    print("writer の依頼の 1 行の正例 1、上書きと字下げ付きの負例 2")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("temporary_directory", type=Path)
    parser.add_argument("--bash", default="/bin/bash")
    args = parser.parse_args()
    with TemporaryDirectory(dir=args.temporary_directory, prefix="v10-guards-") as tmp:
        root = Path(tmp).resolve()
        shell_guards(root/"shell", args.bash)
        retry_guards(root/"retry")
        race_guards(root/"race")
        constant_guards()
        writer_request_guards(root/"writer")


if __name__ == "__main__":
    main()
