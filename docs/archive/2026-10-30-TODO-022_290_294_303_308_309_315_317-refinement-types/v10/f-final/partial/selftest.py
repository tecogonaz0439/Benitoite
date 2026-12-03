#!/usr/bin/env python3
"""小さい分散出力で、採用表が許す組と拒む組を確かめる。"""

import argparse
from collections import Counter
from contextlib import ExitStack
import hashlib
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
from unittest.mock import patch

import close as c
from close import READ, f, require, write
import counts as co
import rust_evidence as rust
from readback_selftest import make

C3 = "da99256d4766ffd41609a0e5744a6df6c4084f74"


def unit(stage, deps=()):
    return dict(id=f"{stage}-0000", stage=stage, first=0, last=1, keys=[f._gate_key(stage)],
                rowKeys=[], expected=[], dependsOn=list(deps))


def status(directory, command, log, code=0):
    directory.mkdir(parents=True)
    write(directory / "status.json", dict(state="finished", exit=code, childExit=code, wallSeconds=0.25,
                                          command=command))
    (directory / "stage.log").write_text(log)


def state(root, head, worktree):
    cargo = root / "shared-cargo"
    env = dict.fromkeys(c.ENVIRONMENT)
    env.update(PATH=str(root / "bin"), CARGO_TARGET_DIR=str(cargo), CARGO_INCREMENTAL="0")
    return dict(head=head, node="fixture-host", worktree=str(root / worktree),
                python=dict(path=str(root / "bin/python3"), bytes=10, sha256="b" * 64, version="Python 3.9.6"),
                environment=env)


def fixture(root, race_tool=None, race_decision=False):
    # K10.08 と同じ、三機の元の出力・競合の別出力・別実行・資料目録の形を保つ。
    # 表層の成功は V10 の既存の小さい原報告を用い、内容を実際の _part で照合する。
    root = root.resolve()
    miniature = root / "miniature"
    miniature.mkdir(parents=True)
    fake = make(miniature, keys=[{"group": "golden", "input": "one.bnt"}])
    plan = READ(fake)
    [surface] = plan["units"]
    race = surface["id"]
    stages = ["lean-build", *(f"build-{n}" for n in f._LEAN_EXECUTABLES), "build-cli", "proof-rust-build"]
    built = [unit(stage, ["lean-build-0000"] if (stage.startswith("build-") or stage == "proof-rust-build") and stage != "build-cli" else [])
             for stage in stages]
    # 小試行には CLI を使う範囲の段を置かないため、ビルドの依存でその記録を置く。
    next(u for u in built if u["stage"] == "proof-rust-build")["dependsOn"].append("build-cli-0000")
    fixes = [unit(k.removesuffix("-0000")) for k in c.FIXES]
    clippy = unit(c.CLIPPY.removesuffix("-0000"))
    proof = unit(c.PROOF_TEST.removesuffix("-0000"))
    check = unit("formal-check-test")
    final = unit("named-final", [race])
    plan.update(version=2, distributed=True, head=c.CANDIDATE, units=[*built, surface, *fixes, clippy, proof, check, final])
    plan["config"]["cargoFeatures"] = ["formal-exchange"]
    bundle = root / "prep/bundle"
    shutil.copytree(miniature / "bundle", bundle)
    (bundle / "export-logs").mkdir()
    gates = {spec.stage: spec for spec in f._stage_commands()}
    exports = bundle / "export-logs/exits.json"
    write(exports, [dict(key=dict(group="export", input=stage), argv=f._export_argv(gates[stage], plan["config"]),
                         exit=c.OK) for stage in f._EXPORT_STAGES])
    plan["artifacts"].append(f._reference(bundle, exports))
    all_names = {"lean", "lean-toolchain", "rustc"} | set().union(*(f._unit_tools(u["stage"]) for u in plan["units"]))
    tools = {k: dict(name=k, version="fixture", sha256=("a" if k in f._LEAN_EXECUTABLES else "b") * 64)
             for k in all_names}
    plan["tools"] = [tools[k] for k in sorted(tools)]
    path = root / "prep/execution-plan.json"
    write(path, plan)
    units, tools = f._plan(plan, bundle)
    table = {u["id"]: dict(machine=c.MPG, wave=("final" if u == final else "parallel"))
             for u in (surface, *fixes, clippy, proof, check, final)}
    table[c.CLIPPY]["wave"] = "serial"
    run = c.Run(root, path, bundle, plan, units, tools, table, f.digest(path))
    first = root / f"results-{c.MPG}"
    second = root / c.RACE_DIR
    for m in c.NODES:
        (root / f"results-{m}").mkdir()

    def emit(base, u, p, exit_status, command, log=None, children=None):
        key = u["id"]
        where = base / "machines" / c.MPG / key if f._is_build_stage(u["stage"]) else base / key
        where.mkdir(parents=True, exist_ok=True)
        if log is not None:
            raw = where / "command-0000.log"
            raw.write_text(log)
            children = [dict(key=u["keys"][0], argv=command, exit=exit_status, wallNanos=1,
                             artifact=f._reference(where, raw), proofExchange=None)]
        if children is None:
            children = p["commandExits"]
        deps = f._dependency_ids(u, units, plan)
        if deps:
            write(where / "dependencies.json", [
                dict(id=k, failure=None, artifact=f._reference(where.parent, base / "machines" / c.MPG / k / "part.json"))
                for k in deps])
        rows = p.get("rows", [])
        records = [f._reference(where, x) for x in where.rglob("*") if x.is_file() and x.name != "part.json"]
        env = dict(head=c.CANDIDATE, worker=c.MPG, node="fixture-host", platform="Linux", architecture="fixture",
                   role="part", leanToolchain="fixture", leanVersion="fixture", rustcVersion="fixture",
                   leanArgs=plan["config"]["leanArgs"], memoryLimitBytes=None, peakRssBytes=None)
        write(where / "part.json", dict({k: u[k] for k in f._UNIT_FIELDS}, version=1, planSha256=run.sha,
              toolArtifacts=[dict(tools[n], sha256="c" * 64) if base == second and n == race_tool else tools[n]
                             for n in sorted(f._unit_tools(u["stage"]))], environment=env,
              command=command, exit=exit_status, commandExits=children, wallNanos=1, counts=f._counts(rows),
              rows=rows, artifacts=records, proofRuns=p.get("proofRuns", [])))
        return where / "part.json"

    for base, needed in ((first, c.build_ids(run, table)), (second, c.build_ids(run, [race]))):
        for u in built:
            if u["id"] in needed:
                emit(base, u, {}, c.OK, c.command_for(u), "Build completed successfully (12 jobs).\n")
    source = miniature / "parts" / race
    shutil.copytree(source, second / race)
    emit(second, surface, READ(source / "part.json"), c.OK, ["surfaceCheck"])

    shutil.copytree(source, first / race)
    where = first / race
    surf = READ(where / "surface-report.json")
    batch_log = where / "input-0000/command-0001.log"
    batch_log.write_text("raw Lean output\n" + c.MARKER + "\n")
    failed_child = dict(surf["commandExits"][0], argv=["surfaceCheckAll"],
                        exit=dict(c.OK, code=2), artifact=f._reference(where, batch_log),
                        proofExchange=dict(round=0, phase="queries"))
    surf["inputs"][0]["batch"].update(reason="surfaceCheckAll exit; see command-0001.log", report=None)
    surf["commandExits"].append(failed_child)
    surf["proofRuns"] = surf["proofRuns"][:1]
    write(where / "input-0000/scope.json", surf["inputs"][0])
    write(where / "surface-report.json", surf)
    failed_path = emit(first, surface, dict(rows=f._surface_rows(surface, surf, where), proofRuns=surf["proofRuns"]),
                       dict(c.OK, code=2), ["surfaceCheckAll"], children=surf["commandExits"])

    fixed = root / "fixed-tests"
    status(fixed / "build", ["lake", "build"], "Build completed successfully (12 jobs).\n")
    for when in ("before", "after"):
        write(fixed / f"state-{when}.json", state(root, c.FIXED, "checkout-f"))
        write(fixed / f"tools-{when}.json", [dict(path=f"formal/.lake/build/bin/{name}",
                                                 sha256=tools[name]["sha256"], bytes=12)
                                            for name in sorted(f._LEAN_EXECUTABLES)])
        (fixed / f"tools-{when}.sha256").write_text("".join(
            f"{tools[name]['sha256']}  formal/.lake/build/bin/{name}{suffix}\n" for name in sorted(f._LEAN_EXECUTABLES)
            for suffix in ("", ".hash", ".rsp", ".trace")))
    for u in fixes:
        key = u["id"]
        classname, counts = c.FIXES[key]
        cmd = c.command_for(u)
        fail_log = "".join(f"FAIL: {method} (__main__.{classname}) (case={n})\n"
                           "AssertionError: missing exchange field: effectiveProofSteps\n"
                           for method, total in counts.items() for n in range(total))
        fail_log += f"FAILED (failures={sum(counts.values())})\n"
        emit(first, u, {}, dict(c.OK, code=1), cmd, fail_log)
        tests = c.suite_names(cmd[2], classname)
        status(fixed / key, cmd, "." * len(tests) + f"\nRan {len(tests)} tests in 1s\n\nOK\n")

    where = first / c.CLIPPY
    where.mkdir()
    write(where / "stage-failure.json", dict(reason="unexpected command exit 101"))
    diagnostics = "".join(
        f"error: used `{'unwrap_err' if n in (5, 7) else 'unwrap'}()` on a value\n"
        f"  --> {rust.SOURCE}:{lines[0]}:7\n"
        for n, lines in enumerate(rust.LINT_LINES))
    emit(first, clippy, {}, dict(c.OK, code=101), c.command_for(clippy),
         diagnostics + "error: could not compile `benitoite` due to 12 previous errors\n")
    for u in (proof, check):
        emit(first, u, {}, c.OK, c.command_for(u), "test result: ok. 15 passed; 0 failed\n")
    rust_root = root / "rust-checks"
    tool_hashes = [dict(path=rel, bytes=9, sha256=tools[name]["sha256"] if name in tools else "3" * 64)
                   for name, (rel, _) in rust.TOOLS.items()]
    write(root / "cli.tree.json", tool_hashes)
    cargo = root / "shared-cargo"
    for label, head in (("candidate", c.CANDIDATE), ("c3", C3)):
        dest = rust_root / label
        dest.mkdir(parents=True)
        for when in ("before", "after"):
            write(dest / f"state-{when}.json", state(root, head, "checkout"))
        for mode in ("raw", "pinned"):
            mode_dir = dest / mode
            mode_dir.mkdir()
            hashes = [dict(row) for row in tool_hashes]
            if mode == "pinned":
                for row in hashes:
                    row["sha256"] = "e" * 64
            elif label == "c3":
                for row in hashes:
                    if row["path"].endswith("/benitoite"):
                        row["sha256"] = "d" * 64
            write(mode_dir / "executables.json", hashes)
            env = ["env", "-u", rust.COMMIT_ENV] if mode == "raw" else ["env", f"{rust.COMMIT_ENV}={c.CANDIDATE}"]
            for name, (stage, tail) in rust.BUILD.items():
                rel = rust.TOOLS[name][1]
                cmd = [*env, "CARGO_INCREMENTAL=0", f"CARGO_TARGET_DIR={cargo / rel}",
                       "cargo", "build", *([] if rel else ["--release"]), "--locked", "-p", "benitoite", *tail]
                status(mode_dir / stage, cmd, "    Finished `dev` profile [unoptimized] target(s) in 1s\n")
    for u in (clippy, proof):
        log = ("    Finished `dev` profile [unoptimized] target(s) in 1s\n" if u == clippy
               else "test result: ok. 15 passed; 0 failed\n")
        status(rust_root / "c3" / u["id"],
               ["env", "-u", rust.COMMIT_ENV, "CARGO_INCREMENTAL=0",
                f"CARGO_TARGET_DIR={cargo / 'formal-exchange'}", *c.command_for(u)], log)

    if race_decision:
        write(root / c.RACE_DECISION, dict(planSha256=run.sha,
              firstSha256=tools[c.RACE_ANSWERER_TOOL]["sha256"], raceSha256="c" * 64,
              cause=c.RACE_CAUSE, reviewer="取りまとめ（試験）"))

    pack = root / f"pack-{c.MPG}"
    pack.mkdir()
    shutil.copy2(path, pack / "execution-plan.json")
    shutil.copytree(run.bundle, pack / "bundle")
    write(root / f"pack-{c.MPG}.tree.json", c.tree(pack, []))
    status(root / "logs" / c.MPG / "race-retry",
           ["bash", "scripts/check-formal.sh", "run-worker", "--plan", str(pack / "execution-plan.json"),
            "--input", str(pack / "bundle"),
            "--machine", c.MPG, "--jobs", "1", "--output", str(second), "--part", race], "成功\n")
    return run, first, second, failed_path


def change_race(run, path, non_race):
    where = path.parent
    report = READ(where / "surface-report.json")
    part = READ(path)
    if non_race == "exit":
        report["commandExits"][-1]["exit"] = dict(c.OK, code=3)
        part["exit"] = dict(c.OK, code=3)
    elif non_race == "marker":
        child = report["commandExits"][-1]
        log = where / child["artifact"]["path"]
        log.write_text("別の失敗\n")
        child["artifact"] = f._reference(where, log)
    else:
        # 同じ入力の batch が競合しても、program の別の不一致は許さない。
        out = report["inputs"][0]["original"]
        out.update(reason="競合と無関係な失敗")
        write(where / "input-0000/scope.json", report["inputs"][0])
    write(where / "surface-report.json", report)
    rows = f._surface_rows(run.units[part["id"]], report, where)
    part.update(rows=rows, counts=f._counts(rows), commandExits=report["commandExits"],
                artifacts=[f._reference(where, where / r["path"]) for r in part["artifacts"]])
    write(path, part)


def edit_child(path, change):
    part = READ(path)
    [child] = part["commandExits"]
    old = child["artifact"]
    log = path.parent / old["path"]
    log.write_text(change(log.read_text()))
    child["artifact"] = f._reference(path.parent, log)
    part["artifacts"] = [child["artifact"] if r == old else r for r in part["artifacts"]]
    write(path, part)


def rejects(action, text):
    try:
        action()
    except ValueError as error:
        require(text in str(error), f"想定と違う拒否 {error}")
    else:
        raise ValueError(f"拒むべき例を採用した {text}")


def plan_checks(run):
    # 小試行各一つを足す。全件の期待台帳だけを置き換え、計画・配分・判断票は入口で照合する。
    plan = READ(run.plan_path)
    plan["profile"] = "full"
    plan["source"]["diffSha256"] = hashlib.sha256(b"").hexdigest()
    plan["config"].update(exportTestOptLevel=f._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1)
    placement = {key: (v["machine"], v["wave"]) for key, v in run.table.items()}
    for i, node in enumerate(c.NODES, 1):
        key = {"group": "golden", "input": f"pilot-{i}.bnt"}
        id_ = f"surface-all-{i:04d}"
        plan["units"].append(dict(id=id_, stage="surface-all", first=i, last=i+1, keys=[key],
                                  rowKeys=[dict(key, kind="program", name=None)], expected=[], dependsOn=[]))
        placement[id_] = node, "pilot"
    write(run.plan_path, plan)
    root = run.root
    parts = root / "parts.tsv"
    parts.write_text("machine\twave\tid\n" + "".join(f"{m}\t{w}\t{k}\n" for k, (m, w) in placement.items()))
    units, _ = f._plan(plan, run.bundle)
    table = c.assignments(units, parts)
    sha = f.digest(run.plan_path)
    allocations = root / "allocations.json"
    write(allocations, dict(planSha256=sha, partsSha256=f.digest(parts), comparisons=table,
                            builds=[dict(machine=m, id=k) for m, k in sorted(c.build_pairs(plan, units, table))]))
    body = root / "body-limits.json"
    scripts = root / "scripts.tree.json"
    write(body, dict(head=c.CANDIDATE, planSha256=sha, differences=[], counts={"matched": 1}))
    write(scripts, c.launch_scripts())
    decision = dict(planSha256=sha, bodyLimitsSha256=f.digest(body), partsSha256=f.digest(parts),
                    scriptSha256=f.digest(scripts), reviewer="小試行", date="2026-11-30",
                    scopeDecision="小試行", timing="小試行")
    pilot = root / "pilot-decision.json"
    worker = root / "worker-decision.json"
    write(pilot, decision)
    write(worker, dict(decision, pilotDecisionSha256=f.digest(pilot), retryPolicy=c.POLICY))
    waves = Counter(placement.values())

    def changed(path, update, action, message):
        original = path.read_bytes()
        try:
            update(path)
            rejects(action, message)
        finally:
            path.write_bytes(original)

    with ExitStack() as stack:
        stack.enter_context(patch.object(f, "_full_stages"))
        stack.enter_context(patch.object(f, "_require_independent_surface_expectations"))
        stack.enter_context(patch.object(c, "expected_rows", return_value={}))
        stack.enter_context(patch.object(c, "WAVES", waves))
        opened = c.open_run(root)
        c.decisions(opened)
        changed(run.plan_path, lambda p: write(p, dict(plan, head="1"*40)), lambda: c.open_run(root), "候補 C の")
        changed(parts, lambda p: p.write_text(p.read_text().replace("serial", "parallel", 1)),
                lambda: c.open_run(root), "機械・並び別の件数")
        changed(allocations, lambda p: write(p, dict(READ(p), partsSha256="0"*64)),
                lambda: c.open_run(root), "配分の JSON")
        changed(worker, lambda p: write(p, dict(READ(p), pilotDecisionSha256="0"*64)),
                lambda: c.decisions(opened), "起動判断の指紋")
        original_scripts = scripts.read_bytes()
        original_pilot, original_worker = pilot.read_bytes(), worker.read_bytes()
        try:
            write(scripts, [])
            write(pilot, dict(decision, scriptSha256=f.digest(scripts)))
            write(worker, dict(READ(pilot), pilotDecisionSha256=f.digest(pilot), retryPolicy=c.POLICY))
            rejects(lambda: c.decisions(opened), "既存の起動台本の指紋")
        finally:
            for path, data in ((scripts, original_scripts), (pilot, original_pilot), (worker, original_worker)):
                path.write_bytes(data)
    print("計画・配分・判断票の小規模正例と負例 5")


def named_checks(run, selected, builds, adoption):
    output = run.root / "partial-result"
    output.mkdir()
    c.stage(run, output, selected, builds)
    store = output / "named-store"
    u = run.units[c.FINAL]
    [race] = u["dependsOn"]
    copied = store / race / "part.json"
    s10_copy = output / f"s10-{c.MPG}" / race / "part.json"
    require(all(f.digest(p) == f.digest(selected[race]) for p in (copied, s10_copy)),
            "named-final と S10 が採用部分を写していない")
    write(output / "adoption-before-named.json", adoption)
    fixed, _ = co.roster()
    write(output / "summary.json", dict(planSha256=run.sha, surfaceBatchCounts=fixed["programReports"]["surfaceCounts"]))

    directory = store / c.FINAL
    directory.mkdir()
    for ref in run.plan["artifacts"]:
        target = directory / "data" / f._stage_destination(ref["path"])
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(run.bundle / ref["path"], target)
    rejections = directory / "data/desugar/surface-preparation-rejections.json"
    write(rejections, [])
    log = directory / "command-0000.log"
    original = ("match all six entries\n"
                "named programs: 1938 inputs, 74092 definitions, 22535 coverage entries agree\n"
                "program surface counts: golden 1158 matched, random 50778 matched agree with the fixed counts\n")
    first = READ(selected[race])
    deps = f._dependency_ids(u, run.units, run.plan)
    write(directory / "dependencies.json", [dict(id=d, failure=None, artifact=f._reference(
        store, copied if d == race else store / "machines" / c.MPG / d / "part.json")) for d in deps])

    def report(text):
        log.write_text(text)
        path = directory / "part.json"
        child = dict(key=u["keys"][0], argv=c.command_for(u), exit=c.OK, wallNanos=1,
                     artifact=f._reference(directory, log), proofExchange=None)
        tools = [run.tools[n] for n in sorted(f._unit_tools(u["stage"]))]
        artifacts = [f._reference(directory, p) for p in directory.rglob("*") if p.is_file() and p != path]
        write(path, dict({k: u[k] for k in f._UNIT_FIELDS}, version=1, planSha256=run.sha, rows=[],
                         counts=f._counts([]), proofRuns=[], environment=first["environment"], command=c.command_for(u),
                         exit=c.OK, commandExits=[child], toolArtifacts=tools, artifacts=artifacts, wallNanos=1))

    report(original)
    status(run.root / "logs" / c.MPG / "named-final-partial",
           ["bash", "scripts/check-formal.sh", "run-worker", "--plan", str(run.plan_path), "--input", str(run.bundle),
            "--machine", c.MPG, "--jobs", "1", "--output", str(store), "--part", c.FINAL], "成功\n")
    displaced = output / "surface.tmp"
    copied.parent.rename(displaced)
    rejects(lambda: c.named(run), "named-final の置き場に依存の欠落")
    displaced.rename(copied.parent)
    extra = store / c.PROOF_TEST
    shutil.copytree(copied.parent, extra)
    rejects(lambda: c.named(run), "named-final の置き場に依存の欠落または余分")
    shutil.rmtree(extra)
    saved = copied.read_bytes()
    # 作業用の写しへの追記を拒否する。元の採用部分には触れない。
    with copied.open("ab") as stream:
        stream.write(b"\n")
    rejects(lambda: c.named(run), "named-final が使う部分の指紋")
    copied.write_bytes(saved)
    report(original.replace("22535", "22534"))
    rejects(lambda: c.named(run), "named-final の元報告の件数")
    report(original)
    c.named(run)
    require(len(READ(output / "adoption.json")["parts"]) == len(run.table), "named-final の採用表が全件でない")
    print("named の小規模正例と負例 4")


def summary_checks(run, selection):
    # 実機で採る C16 と区間の肯定例は別検査とし、ここでは表層・件数の原報告を読む。
    work = run.root / "summary-fixture"
    work.mkdir()
    [race] = [key for key in selection if key.startswith("surface-all")]
    where = work / race
    shutil.copytree(selection[race].parent, where)
    path = where / "part.json"
    part = READ(path)
    surface = READ(where / "surface-report.json")
    [out] = surface["inputs"]
    key = out["key"]
    dest = where / "input-0000"
    files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
    document = READ(files[0])
    externals = [{"type": {"id": 1, "name": "Handle"}}]
    document["inputs"][0]["externals"] = externals
    write(files[0], document)
    production = dest / "production.json"
    write(production, dict(key, definition=None, result={"ok": True}, effectiveDefaultProofSteps=100000))
    part["commandExits"][0]["proofExchange"] = dict(phase="queries", round=0)
    part["commandExits"].append(dict(key=key, argv=["surfaceCheck", *map(str, files), *f._input_key(key),
                                                  str(production), "--proof-steps", "100000"],
                                      artifact=f._reference(where, production), proofExchange=None, exit=c.OK))
    for proof in surface["proofRuns"]:
        proof["rounds"].append(dict(round=1, responses=proof["final"]))
    part["proofRuns"] = surface["proofRuns"]
    write(where / "surface-report.json", surface)
    write(path, part)
    selected = {race: path}
    for stage in ("program-desugar", "interval-manifest", "named-input-named-declarations"):
        p = work / stage / "part.json"
        p.parent.mkdir()
        write(p, dict(part, id=stage+"-0000", stage=stage, rows=[], counts=f._counts([]), proofRuns=[]))
        selected[stage+"-0000"] = p
        data = p.parent / "data/desugar"
        data.mkdir(parents=True)
        if stage == "program-desugar":
            write(data / "report.json", dict(nonTopRanges=127))
        if stage == "named-input-named-declarations":
            for tool in ("desugarDiff", "surfaceCheckAll"):
                write(data / f"named-declarations-{tool}-report.json", dict(nonTopRanges=17))
    cfg = dict(run.plan["config"], productionProofMultiplier=1)
    mini = c.Run(run.root, run.plan_path, run.bundle, dict(run.plan, config=cfg), run.units, run.tools, run.table, run.sha)
    bins = {race: {phase: {"acceptedAtBoth": 1} for phase in ("initial", "rechecked")}}
    pair = f._input_key(key)
    fixed = dict(p1OutsideByGroup={}, programReports=dict(surfaceCounts={"golden": {"matched": 1}}))
    exchange = dict(externalDeclarations=[dict(source="named-programs-corpus.json", key=key, externals=externals)])
    with ExitStack() as stack:
        stack.enter_context(patch.object(co, "roster", return_value=(fixed, {pair: {}})))
        stack.enter_context(patch.object(co, "GOLDEN_BATCH_MATCHED", 1))
        stack.enter_context(patch.object(co.rb, "above_expected", return_value=set()))
        stack.enter_context(patch.object(co.rb, "scan_exchanges", return_value=exchange))
        stack.enter_context(patch.object(co, "interval_evidence", return_value={}))
        stack.enter_context(patch.object(co.runpy, "run_path", return_value=dict(
            r60=type("Audit", (), {"verify_c16": staticmethod(lambda *args, **kw: None)}),
            c16_links=lambda *_a, **_k: {})))
        stack.enter_context(patch.object(co.rb, "expected_rows", return_value={}))
        data = co.summarize(mini, selected, bins)["summary"]
        require(data["surfaceComparison"]["matched"] == 2 and data["surfaceBatchCounts"]["golden"]["matched"] == 1
                and data["nonTopRanges"]["desugar"] == 127 and data["aboveProductionInputs"] == 0,
                "原報告からの件数の再計算が違う")
        write(path, dict(part, counts=dict(part["counts"], matched=3)))
        rejects(lambda: co.summarize(mini, selected, bins), "採用した行の件数差")
        write(path, part)
        fixed["programReports"]["surfaceCounts"]["golden"]["matched"] = 2
        rejects(lambda: co.summarize(mini, selected, bins), "表層バッチの群または golden の固定件数")
    print("counts.summarize の小規模正例と負例 2")


def interval_checks(root):
    """区間の manifest を実機の資料と同じ形で作り、候補 C の試験の除外の期待で照合する。"""
    root.mkdir()
    names = [("manifest", n) for n in ("empty", "top", "otherTop", "boolean", "nonintegerMatch", "invalid",
                                       "modules")]
    names += [("random", "random-0.bnt"), ("random", "random-965.bnt"),
              ("interval-budget", "bodyBudget"), ("interval-budget", "wholeBudget")]
    names += [("golden", f"testdata/{n}") for n in (
        "external/resource", "external/wit-docs-declarations", "packages/json-wasm-same",
        "packages/wasm-regex-same", "warnings/local-width-intervals.bnt", "eval/range-selection-waits.bnt",
        "eval/tester-outside-refinement.bnt")]
    summary, materials, observations = [], [], []
    for group, name in names:
        key = f"{group}:{name}"
        want = co.INTERVAL_EXCLUDED.get(key, [])
        excluded = [dict(bodies=b, definition=d, reasons=r) for d, r, b in want]
        summary.append(dict(group=group, name=name, checker="failed" if name == "invalid" else "succeeded",
                            enumerationComplete=name != "invalid", excluded=excluded,
                            counts=dict(excludedBodies=str(sum(len(b) for _, _, b in want)),
                                        excludedDefinitions=str(len(want)))))
        if name == "invalid":
            continue
        roots = co.INTERVAL_EXTERNAL.get(name, {})
        definitions = [dict(name=r, params=[], type="Integer", types=["Integer"], body={"lit": 1}) for r in roots]
        bodies = [dict(definition=r if i == 0 else f"{r}%body:{i}:0")
                  for r, count in roots.items() for i in range(count)]
        materials.append(dict(name=key, modules=[dict(definitions=definitions)]))
        observations.append(dict(name=key, bodies=bodies))

    def emit(summary_rows, observed_rows):
        write(root / "interval-summary.json", dict(inputs=summary_rows))
        write(root / "interval-material.json", dict(inputs=materials))
        write(root / "interval-observations.json", dict(inputs=observed_rows))

    emit(summary, observations)
    lines = co.interval_check(root)
    require(any(" typed observed " in line and "%body:" in line for line in lines)
            and lines[-1] == "inputs=18 checkerSucceeded=17 excludedDefinitions=3", "区間の正例の報告が違う")
    expectation = co.interval_expectation()
    require(expectation["commit"] == c.CANDIDATE and expectation["path"] == co.INTERVAL_TEST,
            "区間の除外の期待の出どころが違う")
    # R50.11 の固定値（依存する関数型の除外）が残った資料は、候補 C の期待と違うので拒む。
    stale = [dict(row) for row in summary]
    target = next(row for row in stale if row["name"] == "testdata/packages/json-wasm-same")
    target.update(excluded=[dict(bodies=[".length"], definition=".length", reasons=["outsideDependentFunction"])],
                  counts=dict(excludedBodies="1", excludedDefinitions="1"))
    emit(stale, observations)
    rejects(lambda: co.interval_check(root), "区間の除外が候補 C の試験の期待と違う")
    # 除外の件数の欄だけを変えても拒む。
    miscounted = [dict(row) for row in summary]
    target = next(row for row in miscounted if row["name"] == "testdata/eval/tester-outside-refinement.bnt")
    target["counts"] = dict(excludedBodies="2", excludedDefinitions="2")
    emit(miscounted, observations)
    rejects(lambda: co.interval_check(root), "区間の除外が候補 C の試験の期待と違う")
    # 外部の別本体の観測が欠けた資料は拒む。
    missing = [dict(row, bodies=[b for b in row["bodies"] if b["definition"] != ".pointers%body:2:0"])
               for row in observations]
    emit(summary, missing)
    rejects(lambda: co.interval_check(root), "区間の別本体の観測数が違う")
    # 候補 C の試験の期待が固定値と食い違えば拒む。理由が二つの組を読み落とさない。
    source = c.git("show", f"{c.CANDIDATE}:{co.INTERVAL_TEST}")
    for old, new in (('(".show", ["outsideGeneratedTester"]),', ""),
                     ('(".show", ["outsideGeneratedTester"])',
                      '(".show", ["outsideGeneratedTester", "outsideRefinement"])')):
        changed = source.replace(old.encode(), new.encode(), 1)
        require(changed != source, "区間の試験の書き換えが当たらない")
        with patch.object(co, "git", return_value=changed):
            rejects(co.interval_expectation, "区間の試験の")
    print("区間の除外の正例と負例 5")


def race_answerer_success(root):
    run, _, _, failed_path = fixture(root, race_tool=c.RACE_ANSWERER_TOOL, race_decision=True)
    race = failed_path.parent.name
    # 初回・走り直し・通常の再ビルドの三つをすべて別の値にして、参照先の取り違えを捕まえる。
    raw_path = run.root / "rust-checks/candidate/raw/executables.json"
    raw = READ(raw_path)
    next(r for r in raw if r["path"] == rust.TOOLS[c.RACE_ANSWERER_TOOL][0])["sha256"] = "f" * 64
    write(raw_path, raw)
    with patch.object(c, "RACES", frozenset({race})):
        _, builds, _, adoption = c.select(run, C3)
        race_run = adoption["raceRun"]
        [change] = race_run["planDeviations"]
        diffs = [r for r in race_run["buildToolComparisons"] if not r["match"]]
        require(diffs == [{k: change[k] for k in ("id", "tool", "firstSha256", "raceSha256", "match")}]
                and change["kind"] == "planDeviation" and change["tool"] == c.RACE_ANSWERER_TOOL
                and change["cause"] == c.RACE_CAUSE and change["reviewer"] == "取りまとめ（試験）"
                and change["firstSha256"] == "b"*64 and change["raceSha256"] == "c"*64
                and change["firstBuild"] == run.ref(builds[c.MPG][c.RACE_ANSWERER_BUILD])
                and f._artifact(run.root, change["decision"]) == c.RACE_DECISION,
                "応答器のずれを照合した記録が違う")
        [part] = [r for r in adoption["parts"] if r["id"] == race]
        require(part["evidence"]["buildToolDeviations"] == [c.RACE_ANSWERER_TOOL],
                "採用した部分が応答器のずれを参照していない")
        anchor = adoption["rustChecks"]["toolAnchors"][c.RACE_ANSWERER_TOOL]
        require(anchor["initialBuild"] == change["firstBuild"] and anchor["workerSha256"] == "b"*64
                and anchor["candidateRaw"]["sha256"] == "f"*64 and anchor["candidateRawMatchesInitial"] is False,
                "再ビルドの応答器を初回の道具と取り違えた")
    print("応答器だけが違う正例と、初回を再現しなかった通常ビルドの区別を確認")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--temp", type=Path, required=True)
    temp = parser.parse_args().temp
    with TemporaryDirectory(dir=temp, prefix="v10-09-partial-") as store:
        root = Path(store)
        race_answerer_success(root / "race-answerer-positive")
        interval_checks(root / "interval")
        run, _, _, failed_path = fixture(root / "positive")
        race = failed_path.parent.name
        with patch.object(c, "RACES", frozenset({race})):
            diff = c.fix_scope(run)
            selected, builds, _, adoption = c.select(run, C3)
            python_files = set(diff["readers"])
            before = c.git("show", f"{c.CANDIDATE}:{rust.SOURCE}")
            after = c.git("show", f"{C3}:{rust.SOURCE}")
            evidence = rust.inspect_plan(run, C3, python_files)

            def removed_python_stage(path, seen):
                if path.name != "test_batch4_exchange.py":
                    return original_reader(path, seen)

            original_reader = f._script_references
            with patch.object(f, "_script_references", side_effect=removed_python_stage):
                rejects(lambda: c.fix_scope(run), "変更したテストを読む部分")
            require(c.CLIPPY in evidence["rustBuildParts"] and
                    "desugar-export-programs" in evidence["preparationBuilds"]
                    and race in evidence["executableConsumers"]
                    and adoption["rustChecks"]["sides"]["c3"]["head"] == C3
                    and set(adoption["rustChecks"]["sides"]["c3"]["modes"]["raw"]["executables"]) == set(rust.TOOLS)
                    and adoption["rustChecks"]["sides"]["candidate"]["modes"]["raw"]["executables"]
                    != adoption["rustChecks"]["sides"]["c3"]["modes"]["raw"]["executables"]
                    and {"answer_proof_queries", "benitoite"} <= set(adoption["rustChecks"]["toolAnchors"])
                    <= {"answer_proof_queries", "benitoite", "product-cli"}
                    and all(row["candidateRawMatchesStartup"] == (row["startup"] == row["candidateRaw"])
                            for name, row in adoption["rustChecks"]["toolAnchors"].items() if name == "product-cli"),
                    "C3 の読取り部分または三実行ファイルの照合が違う")
            print("統合正例で C3 の差分、通常ビルドの差、埋め込みをそろえたビルドの一致を確認")
            named_checks(run, selected, builds, adoption)
            summary_checks(run, selected)
            output = run.root / "partial-result"
            adopted = {r["id"]: r for r in adoption["parts"]}
            require(set(adopted) == {race, *c.FIXES, c.CLIPPY, c.PROOF_TEST, "formal-check-test-0000"}
                    and adopted[c.CLIPPY]["kind"] == "fixed-clippy"
                    and adopted[c.CLIPPY]["adopted"]["head"] == C3 and c.CLIPPY not in selected
                    and adopted[c.PROOF_TEST]["adopted"]["head"] == c.CANDIDATE
                    and adopted[c.PROOF_TEST]["referenceRun"]["head"] == C3
                    and adopted[race]["kind"] == "rss-race-retry"
                    and len(adopted[race]["evidence"]["mismatched"]) == 1
                    and all(adopted[k]["kind"] == "fixed-test" for k in c.FIXES)
                    and {x["path"] for x in diff["sources"]} == diff["readers"].keys(),
                    "正例の試行・除外・差分が違う")

            plan_checks(run)

            cases = {
                "missing": "初回: 部分の欠落",
                "duplicate": "初回: 部分の重複",
                "extra": "計画外の部分",
                "marker": "原ログに承認対象の競合がない",
                "mismatched": "競合でない mismatched",
                "diff": "候補との差分が二つのテストと修正記録ではない",
                "tool": "初回と別実行の Lean の道具の SHA-256 が違う",
                "exit": "記録した終了が 0 でない",
                "rust-diff": "C3: 二つの Python",
                "rust-source": "mod tests の外が変わった",
                "rust-sha": "Rust 実行ファイルの SHA-256",
                "rust-anchor": "通常ビルドの指紋が計画または mpgz690edgew のビルドの記録と違う",
                "rust-historical-anchor": "初回のビルドの指紋が計画と違う",
                "race-tool-lean": "走り直しで応答器以外の道具 surfaceCheck の SHA-256 が違う",
                "race-tool-other-rust": "走り直しで応答器以外の道具 benitoite の SHA-256 が違う",
                "race-tool-missing-decision": "応答器のずれの判断票",
                "race-tool-invalid-decision": "応答器のずれの判断票に指紋・原因・判断者",
                "rust-commit": "埋め込みコミットが違う",
                "fixed-head": "採取した HEAD・node",
                "rust-node": "採取した HEAD・node",
                "fixed-python": "Python の指紋または node が違う",
                "fixed-count": "全テストの成功を報告していない",
                "fixed-extra-fail": "全テストの成功を報告していない",
                "fixed-cause": "定数の欄の欠落でない FAIL",
                "fixed-first-count": "FAIL の件数",
                "clippy-extra": "指定の 12 診断がない",
                "clippy-other-lint": "clippy に別の失敗",
                "worker-jobs": "配分、並び、出力先または部分が違う",
                "worker-machine": "配分、並び、出力先または部分が違う",
                "worker-plan": "この実行の置き場を指さない",
                "worker-input": "この実行の置き場を指さない",
                "worker-output": "この実行の置き場を指さない",
                "worker-parts": "配分、並び、出力先または部分が違う",
                "pack-plan": "配布束の計画が正式な計画と違う",
                "pack-bundle": "配布束が目録と違う",
                "race-missing": "走り直し: 部分の欠落",
                "race-exit": "unexpected command exit 2",
                "first-exit": "unexpected command exit 2",
                "race-child-exit": "初回の子に見張り以外の終了",
                "clippy-exit": "記録した終了が 0 でない",
            }
            for case, message in cases.items():
                race_tool = {
                    "race-tool-lean": "surfaceCheck", "race-tool-other-rust": "benitoite",
                    "race-tool-missing-decision": c.RACE_ANSWERER_TOOL, "race-tool-invalid-decision": c.RACE_ANSWERER_TOOL,
                }.get(case)
                run, first, second, failed_path = fixture(root / case, race_tool=race_tool,
                                                          race_decision=case == "race-tool-invalid-decision")
                action = lambda: c.select(run, C3)
                if case == "missing":
                    shutil.rmtree(failed_path.parent)
                elif case in {"duplicate", "extra"}:
                    mini = run.root / f"results-{c.NODES[0]}"
                    shutil.copytree(failed_path.parent, mini / (race if case == "duplicate" else "surface-all-9999"))
                elif case in {"marker", "mismatched"}:
                    change_race(run, failed_path, case)
                elif case == "diff":
                    tests = {c.command_for(run.units[k])[2] for k in c.FIXES}
                    action = lambda: c.check_diff({*tests, c.FIX_RECORD, "formal/Other.lean"}, tests)
                elif case == "rust-diff":
                    action = lambda: rust.check_changed({*python_files, rust.SOURCE, "crates/benitoite/src/lib.rs"}, python_files)
                elif case == "rust-source":
                    action = lambda: rust.validate_source(before.decode(), "// テスト外の変更\n" + after.decode())
                elif case == "rust-sha":
                    p = run.root / "rust-checks/c3/pinned/executables.json"
                    data = READ(p)
                    data[0]["sha256"] = "f" * 64
                    write(p, data)
                elif case == "rust-anchor":
                    p = run.root / "rust-checks/candidate/raw/executables.json"
                    rows = READ(p)
                    next(r for r in rows
                         if r["path"] == rust.TOOLS["benitoite"][0])["sha256"] = "f" * 64
                    write(p, rows)
                elif case == "rust-historical-anchor":
                    run.tools[c.RACE_ANSWERER_TOOL] = dict(run.tools[c.RACE_ANSWERER_TOOL], sha256="f"*64)
                elif case == "race-tool-invalid-decision":
                    p = run.root / c.RACE_DECISION
                    value = READ(p)
                    value["reviewer"] = ""
                    write(p, value)
                elif case == "rust-commit":
                    p = run.root / "rust-checks/c3/pinned/build-answerer/status.json"
                    value = READ(p)
                    value["command"][1] = f"{rust.COMMIT_ENV}={C3}"
                    write(p, value)
                elif case in {"fixed-head", "rust-node", "fixed-python"}:
                    base = run.root / ("rust-checks/c3" if case == "rust-node" else "fixed-tests")
                    for when in ("before", "after"):
                        p = base / f"state-{when}.json"
                        value = READ(p)
                        if case == "fixed-python":
                            value["python"]["sha256"] = "f" * 64
                        else:
                            value["head" if case == "fixed-head" else "node"] = "other"
                        write(p, value)
                elif case in {"fixed-count", "fixed-extra-fail", "fixed-cause", "fixed-first-count"}:
                    key = next(iter(c.FIXES))
                    if case in {"fixed-count", "fixed-extra-fail"}:
                        log = run.root / "fixed-tests" / key / "stage.log"
                        message_text = log.read_text()
                        log.write_text(message_text.replace("Ran ", "Ran 9", 1) if case == "fixed-count"
                                       else message_text + "FAIL: other\n")
                    else:
                        path = first / key / "part.json"
                        edit_child(path, lambda old: old.replace("missing exchange field: effectiveProofSteps",
                                   "another reason", 1) if case == "fixed-cause"
                                   else old.replace("FAILED (failures=10)", "FAILED (failures=9)"))
                elif case in {"clippy-extra", "clippy-other-lint"}:
                    path = first / c.CLIPPY / "part.json"
                    edit_child(path, lambda old: old + (f"error: used `unwrap()` on a value\n  --> {rust.SOURCE}:1925:7\n"
                                                       if case == "clippy-extra" else "error: another lint\n"))
                elif case.startswith("worker-"):
                    p = run.root / "logs" / c.MPG / "race-retry/status.json"
                    value = READ(p)
                    arg = case.removeprefix("worker-")
                    if arg == "parts":
                        value["command"].extend(["--part", "surface-all-9999"])
                    else:
                        argv = value["command"]
                        idx = argv.index("--" + arg) + 1
                        other = run.root / "other-root"
                        paths = dict(plan=other / f"pack-{c.MPG}/execution-plan.json",
                                     input=other / f"pack-{c.MPG}/bundle",
                                     output=other / c.RACE_DIR)
                        argv[idx] = {"machine": "intelmacmini", "jobs": "2"}.get(arg, str(paths.get(arg)))
                    write(p, value)
                elif case == "pack-plan":
                    q = run.root / f"pack-{c.MPG}/execution-plan.json"
                    q.write_bytes(q.read_bytes() + b"\n")
                elif case == "pack-bundle":
                    victim = next(x for x in sorted((run.root / f"pack-{c.MPG}/bundle").rglob("*")) if x.is_file())
                    victim.write_bytes(victim.read_bytes() + b"x")
                elif case == "race-missing":
                    shutil.rmtree(second / race)
                elif case in {"race-exit", "first-exit"}:
                    p = (second / race if case == "race-exit" else first / c.PROOF_TEST) / "part.json"
                    write(p, dict(READ(p), exit=dict(c.OK, code=2)))
                elif case == "race-child-exit":
                    change_race(run, failed_path, "exit")
                elif case == "clippy-exit":
                    p = run.root / "rust-checks/c3" / c.CLIPPY / "status.json"
                    write(p, dict(READ(p), exit=101, childExit=101))
                elif case == "tool":
                    for when in ("before", "after"):
                        filename = run.root / "fixed-tests" / f"tools-{when}.sha256"
                        filename.write_text(filename.read_text().replace("a" * 64, "c" * 64, 1))
                        p = run.root / "fixed-tests" / f"tools-{when}.json"
                        refs = READ(p)
                        refs[0]["sha256"] = "c" * 64
                        write(p, refs)
                elif case == "exit":
                    p = run.root / "fixed-tests" / next(iter(c.FIXES)) / "status.json"
                    write(p, dict(READ(p), exit=1, childExit=1))
                rejects(action, message)
                print(f"負例を拒否 {case}")
    print(f"V10.09 自己検査 統合正例 2 組、小規模正例 4 組、負例 {len(cases) + 17} 件")


if __name__ == "__main__":
    main()
