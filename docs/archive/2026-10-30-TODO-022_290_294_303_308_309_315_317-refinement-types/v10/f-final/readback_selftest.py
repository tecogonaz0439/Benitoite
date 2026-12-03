#!/usr/bin/env python3
"""実際に小さい合成を作り、そのファイルを候補と同じ再読に渡す。"""

import argparse
from copy import deepcopy
from collections import Counter
from pathlib import Path
from contextlib import ExitStack
from unittest.mock import patch
import runpy
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from draft import NODES, ROOT, build_pairs, canonical_sha, f
from observe import write
import readback as rb

RECORD = f._read(Path(__file__).with_name("readback-fixture.json"))
EXIT_OK = dict(code=0, signal=None, timedOut=False)


def make(root, *, external=None, keys=None, positive_external=False):
    # K10.08 の aggregate の段・行の形と named-final の入力の組を最小にする。
    # 部分と合成は現行 formal_plan の書式であり、古い集計を合成済みと見なさない。
    bundle, parts = root / "bundle", root / "parts"
    bundle.mkdir(parents=True)
    keys = RECORD["inputKeys"] if keys is None else keys
    catalog_reader = runpy.run_path(str(ROOT / "formal/tests/p1_scope.py"))
    catalog_path = catalog_reader["CATALOG"]
    catalog = f._read(catalog_path)
    standard = dict(revision=catalog["revision"], profile=catalog["profile"], digest=f.digest(catalog_path))
    corpus = [dict(group=k["group"], name=k["input"], definitions=[], constants=[], impls=[],
                   excluded=[], externals=[]) for k in keys]
    if positive_external:
        corpus[0]["externals"] = [{"type": {"id": 1, "name": "Handle"}}]
    if external:
        corpus[0]["definitions"] = [dict(name=".sample (fn:1)", annotations={},
                                         scope={"outOfScope": {"elements": [external]}})]
    cfg = dict(cargoFeatures=[], leanArgs=["-M", "12288"], exchangeVersions=f._DOCUMENT_VERSIONS,
               seed=0, proofSteps=dict(value=100000, source="対照"), timeoutSeconds=f._TIMEOUTS,
               proofExchange=dict(maxRounds=2, proofMultiplier=10, source="対照"), memoryLimits=f._MEMORY_LIMITS)
    for role, rows in (("corpus", corpus), ("builtins", []), ("stdlib", [])):
        if not rows:
            rows = [dict(group=k["group"], name=k["input"], standardRefs=[], primitives=[], functions=[], impls=[]) for k in keys]
        version = cfg["exchangeVersions"]["corpus" if role == "corpus" else "table"]
        write(bundle / f"named-programs-{role}.json", dict(version=version, standardTable=standard, inputs=rows))
    files = [f._reference(bundle, path) for path in sorted(bundle.iterdir())]
    tools = [dict(name=name, version="対照", sha256="0" * 64) for name in ("lean-toolchain", "lean", "surfaceCheck")]
    plan = dict(version=1, profile="local", base="1" * 40, head="2" * 40, units=[], config=cfg, tools=tools,
                source=dict(changedPaths=[], diffSha256="3" * 64, untracked=[]), artifacts=files)
    units = plan["units"]
    for i, key in enumerate(keys):
        row_key = dict(key, kind="program", name=None)
        units.append(dict(id=f"surface-all-{i:04d}", stage="surface-all", first=i, last=i+1,
                          keys=[key], rowKeys=[row_key, dict(key, kind="definition", name="fn:1")], expected=[], dependsOn=[]))
    plan_path = root / "execution-plan.json"
    write(plan_path, plan)
    plan_sha = f.digest(plan_path)
    diff = dict(version=1, baseSha256=canonical_sha([]), expectedSha256=canonical_sha([]),
                changes=[], unexplained=[])
    write(root / "expected-diff.json", diff)
    documents, indexes = f._exchange_inputs([bundle / f"named-programs-{r}.json" for r in ("corpus", "builtins", "stdlib")], cfg)
    for unit in units:
        part_dir = parts / unit["id"]
        part_dir.mkdir(parents=True)
        key, = unit["keys"]
        dest = part_dir / "input-0000"
        dest.mkdir()
        exchange = f._single_input(documents, indexes, f._input_key(key), dest / "exchange")
        hashes = {f"{role}Sha256": f.digest(path) for role, path in zip(("corpus", "builtins", "stdlib"), exchange)}
        wire = dict(basis=dict(key=dict(key, kind="program", name=None), entry=f._ORIGINAL,
                               proofSteps=dict(value=100000, source="--proof-steps"), proofMultiplier=10, **hashes),
                    stage="collected", reason=None, observations=[])
        program = dest / "program/report-0.json"
        program.parent.mkdir()
        write(program, dict(key, definition=None, result={"ok": True}, proofExchange=wire))
        prog_ref = f._reference(part_dir, program)
        run = dict(key=key, entry=f._ORIGINAL, final=prog_ref,
                   rounds=[dict(round=0, issued=None, queries=None, responses=None, certificates=None, recheck=prog_ref)],
                   assessment=f._proof_assessment([], [], wire, None, p1=True))
        counts = dict.fromkeys(("matched", "mismatched", "outOfScope", "lazyRestriction",
                                "tailMatchNormalized", "preparationFailure"), 0)
        counts["matched"] = 1
        batch_path = dest / "batch.json"
        check = dict(status="accepted", phase="requiredCheck", code=None, location=None, reason=None)
        def_entry = dict(mode="definition", target="fn:1", variant="normalized")
        def_wire = dict(wire, basis=dict(wire["basis"], entry=def_entry))
        write(batch_path, dict(version=2, inputKeys=[key], inputOutcomes=[dict(status="checked")],
              preparationErrors=[], tailMatchAgrees=True, counts=counts, nonTopRanges=0,
              outcomes=[dict(key, kind="definition", definition="standard", category="matched",
                             unconvertiblePrims=[], check=check, standardBody=True),
                        dict(key, kind="definition", definition="fn:1", category="matched",
                             unconvertiblePrims=[], check=check, proofExchange=def_wire)]))
        br = f._reference(part_dir, batch_path)
        def_run = dict(run, entry=def_entry, final=br,
                       rounds=[dict(round=0, issued=None, queries=None, responses=None, certificates=None, recheck=br)],
                       assessment=f._proof_assessment([], [], def_wire, None, p1=False))
        outcome = dict(key=key, outsideNames=[], rustExcluded=[], rustDiagnostic=None,
                       original=dict(reason=None, result={"ok": True}),
                       batch=dict(reason=None, report=f._reference(part_dir, batch_path),
                                  counts=counts, reused=0, additionalQueries=0))
        write(dest / "scope.json", outcome)
        child = dict(key=key, argv=["surfaceCheck"], exit=EXIT_OK, wallNanos=1,
                     artifact=prog_ref, proofExchange=None)
        report = dict(inputs=[outcome], counts=counts, proofRuns=[run, def_run], commandExits=[child])
        write(part_dir / "surface-report.json", report)
        rows = f._surface_rows(unit, report, part_dir)
        art = [f._reference(part_dir, path) for path in sorted(part_dir.rglob("*.json"))]
        write(part_dir / "part.json", dict({k: unit[k] for k in f._UNIT_FIELDS},
              version=1, planSha256=plan_sha, wallNanos=1, counts=f._counts(rows), rows=rows, artifacts=art, proofRuns=[run, def_run],
              command=["surfaceCheck"], commandExits=[child], exit=EXIT_OK, toolArtifacts=[tools[-1]],
              environment=dict(head=plan["head"], platform="対照", architecture="対照", node="対照",
                               role="part", worker=None, leanToolchain="対照", leanVersion="対照", rustcVersion=None,
                               leanArgs=cfg["leanArgs"], memoryLimitBytes=None, peakRssBytes=None)))
    return plan_path


def compose(plan_path):
    root = plan_path.parent
    # _merge_cli の出力先はリポジトリ内に限定される。許可された一時置き場で
    # 同じ _merge・三区画の writer・verify --final の関数を使う。
    plan, sha = f._read(plan_path), f.digest(plan_path)
    parts, merged = root / "parts", root / "merged"
    selections = f._attempt_selections(plan, parts, sha)
    judgment = dict(date="2026-11-30", reviewer="対照", base=plan["base"], relatedChanges=[],
                    rationale="小規模の固定対照", reused=[])
    result = f._merge(plan_path, root / "bundle", parts, selections, judgment)
    shutil.copytree(parts, merged)
    shutil.copytree(root / "bundle", merged / "bundle")
    for name in ("execution-plan.json", "expected-diff.json"):
        shutil.copyfile(root / name, merged / name)
    write(merged / "results.json", result)
    f._write_root_manifests(merged, plan, result)
    f._verify_cli(plan_path, merged, final=True)


def invoke(root, expected=None):
    cmd = [sys.executable, "-B", str(Path(__file__).with_name("readback.py")), "summarize",
           str(root / "merged"), str(root / "summary"), str(root / "merge-status.json"),
           str(root / "verify-status.json")]
    result = subprocess.run(cmd, capture_output=True, text=True)
    if expected is None:
        assert result.returncode == 0, result.stderr
        summary = f._read(root / "summary/summary.json")
        assert summary["parts"]["selected"] == 2
        assert summary["counts"]["matched"] == 4
        assert len(f._read(root / "summary/production.json")) == 2
        assert {k: summary["terminal"][k] for k in RECORD["terminal"]} == RECORD["terminal"]
        assert set(RECORD["stageFields"]) <= set(f._read(root / "summary/stages.json")[0])
        assert summary["externalReasonRows"] == {"externaltype": 0, "externalfunction": 0, "externalUnclassified": 0}
    else:
        assert result.returncode != 0 and expected in result.stderr, (expected, result.stderr)
        assert not (root / "summary/summary.json").exists()


def statuses(root, code=0):
    merged = str(root / "merged")
    plan = str(root / "execution-plan.json")
    front = ["bash", "scripts/check-formal.sh"]
    for label, args in (("merge", ["--input", str(root/"bundle"), "--results", str(root/"parts")]), ("verify", [])):
        write(root / f"{label}-status.json", dict(state="finished", exit=code,
              command=[*front, label, "--plan", plan, *args, "--output", merged, "--final"]))


def replace_part(merged, identifier, update):
    result_path = merged / "results.json"
    result = f._read(result_path)
    selection, = [row for row in result["parts"] if row["id"] == identifier]
    path = merged / selection["resultPath"]
    part = f._read(path)
    old = {r["path"]: r for r in part["artifacts"]}
    update(part, path.parent)
    new = {r["path"]: r for r in part["artifacts"]}
    prefix = path.parent.relative_to(merged).as_posix() + "/"
    result["artifacts"] = [new.pop(row["path"][len(prefix):]) | {"path": row["path"]}
                           if row["path"].startswith(prefix) and row["path"][len(prefix):] in old
                           else row for row in result["artifacts"]]
    result["artifacts"].extend(dict(ref, path=prefix+rel) for rel, ref in new.items())
    write(path, part)
    ref = f._reference(merged, path)
    selection["sha256"] = ref["sha256"]
    selection["attempts"][-1].update(ref)
    write(result_path, result)
    for name, body in f._root_manifests(merged, f._read(merged/"execution-plan.json"), result).items():
        write(merged/"manifests"/name, body)


def change_batch(part, directory, change):
    # 原報告への参照も更新し、再読が指紋の違いだけで止まらない対照にする。
    surface_path = directory / "surface-report.json"
    surface = f._read(surface_path)
    outcome, = surface["inputs"]
    path = directory / outcome["batch"]["report"]["path"]
    data = f._read(path)
    change(data["outcomes"])
    write(path, data)
    report = f._reference(directory, path)
    outcome["batch"]["report"] = report
    for run in surface["proofRuns"]:
        if run["final"]["path"] == report["path"]:
            run["final"] = report
            run["rounds"][-1]["recheck"] = report
    part["proofRuns"] = surface["proofRuns"]
    write(surface_path, surface)
    write(directory / "input-0000/scope.json", outcome)
    part["artifacts"] = [f._reference(directory, directory / row["path"]) for row in part["artifacts"]]


def full_fixture(root):
    source = rb.CHANGE / "k10/k10.08/aggregate/above-production.json"
    # 実際の固定した五鍵を小さい報告に置く。ほかの候補入力・OS・外部の実行は不要。
    keys = [dict(group=g, input=i) for g, i in sorted(rb.above_expected(source))]
    plan_path = make(root, keys=keys, positive_external=True)
    compose(plan_path)
    merged = root / "merged"
    result_path = merged / "results.json"
    result = f._read(result_path)
    plan = f._read(plan_path)
    plan.update(version=2, profile="full", distributed=True)
    plan["config"].update(exportTestOptLevel=f._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1)
    plan["tools"].append(dict(name="rustc", version="対照", sha256="0"*64))
    gates = ("program-desugar", "interval-manifest", "named-input-named-declarations", "named-final")
    names = set().union(*(f._required_builds(stage) for stage in ("surface-all", *gates)))
    builds = [dict(id=stage+"-0000", stage=stage, first=0, last=1, keys=[f._gate_key(stage)],
                   rowKeys=[], expected=[], dependsOn=[]) for stage in sorted(names)]
    surface = list(plan["units"])
    others = [dict(id=stage+"-0000", stage=stage, first=0, last=1, keys=[f._gate_key(stage)],
                   rowKeys=[], expected=[], dependsOn=[]) for stage in gates]
    plan["units"] = [*builds, *surface, *others]
    units = {u["id"]: u for u in plan["units"]}
    for path in ("interval/fixture.json", "coverage-source/fixture.json"):
        file = merged / "bundle" / path
        file.parent.mkdir(exist_ok=True)
        write(file, {})
        plan["artifacts"].append(f._reference(merged/"bundle", file))
    for path in (plan_path, merged / "execution-plan.json"):
        write(path, plan)
    sha = f.digest(plan_path)
    result["planSha256"] = sha
    table = {u["id"]: dict(id=u["id"], machine=NODES[min(i, 2)],
                          wave="pilot" if i < 3 else "parallel") for i, u in enumerate(surface)}
    table.update({u["id"]: dict(id=u["id"], machine=NODES[-1],
                                wave="final" if u["stage"] == "named-final" else "serial") for u in others})
    lines = ["machine\twave\tid", *("\t".join(row[k] for k in ("machine", "wave", "id")) for row in table.values())]
    (root/"parts.tsv").write_text("\n".join(lines)+"\n")
    write(root/"retry-ledger.json", {})

    def set_identity(part, machine):
        part["planSha256"] = sha
        part["environment"].update(worker=machine, rustcVersion="対照")

    def select(path, part, machine):
        write(path, part)
        ref = f._reference(merged, path)
        return dict(id=part["id"], machine=machine, resultPath=ref["path"], sha256=ref["sha256"],
                    attempts=[dict(ref, outcome="passed", cause=None, fix=None, rerunOf=None, record="results.md")])

    prior_selections = result["parts"]
    result["parts"] = []
    result["artifacts"] = []
    for selection in prior_selections:
        identifier = selection["id"]
        machine = table[identifier]["machine"]
        path = merged / selection["resultPath"]
        directory = path.parent
        part = f._read(path)
        set_identity(part, machine)
        sf = directory / "surface-report.json"
        raw = f._read(sf)
        key, = part["keys"]
        slot = directory/"input-0000"
        production = slot/"production.json"
        write(production, dict(key, definition=None, effectiveDefaultProofSteps=100000, result={"ok": True}))
        argv = ["surfaceCheck", *(str(slot/"exchange"/(role+".json")) for role in ("corpus", "builtins", "stdlib")),
                key["group"], key["input"], str(production), "--proof-steps", "100000"]
        child = dict(key=key, argv=argv, exit=EXIT_OK, wallNanos=10, artifact=f._reference(directory, production), proofExchange=None)
        raw["commandExits"][0]["proofExchange"] = dict(round=0, phase="queries")
        raw["commandExits"].append(child)
        primary = raw["proofRuns"][0]
        report = directory / primary["final"]["path"]
        wire = f._read(report)
        query = dict(path=[], index=0, candidate=None, premises=[], goal={}, sorts=[], productionLimit=1, comparisonLimit=10)
        wire["proofExchange"]["aboveProductionLimit"] = [dict(query=query, usedOperations=2, round=1, status="proved")]
        write(report, wire)
        primary["final"] = f._reference(directory, report)
        primary["assessment"]["aboveProductionLimit"] = 1
        write(sf, raw)
        part.update(commandExits=raw["commandExits"], proofRuns=raw["proofRuns"],
                    artifacts=[f._reference(directory, p) for p in sorted(directory.rglob("*.json")) if p != path])
        result["parts"].append(select(path, part, machine))
        result["artifacts"].extend(dict(ref, path=identifier+"/"+ref["path"]) for ref in part["artifacts"])

    example = f._read(merged/result["parts"][0]["resultPath"])
    for machine, identifier in build_pairs(plan, units, table):
        directory = merged/"machines"/machine/identifier
        directory.mkdir(parents=True)
        part = dict(example, **{key: units[identifier][key] for key in f._UNIT_FIELDS})
        part.update(rows=[], counts=f._counts([]), artifacts=[], commandExits=[], proofRuns=[])
        set_identity(part, machine)
        result["parts"].append(select(directory/"part.json", part, machine))
    for unit in others:
        directory = merged/unit["id"]
        directory.mkdir()
        part = dict(example, **{key: unit[key] for key in f._UNIT_FIELDS})
        part.update(rows=[], counts=f._counts([]), artifacts=[], commandExits=[], proofRuns=[])
        set_identity(part, NODES[-1])
        if unit["stage"] == "program-desugar":
            report = directory/"data/desugar/report.json"
            report.parent.mkdir(parents=True)
            write(report, dict(nonTopRanges=1))
            part["artifacts"].append(f._reference(directory, report))
        if unit["stage"] in f._NAMED_STAGES:
            # 独立入口の非 Top は脱糖とバッチの報告から読む（受理の印の surfaceCheck の報告には置かない）。
            stem = f._NAMED_STAGES[unit["stage"]]
            for tool, value in (("desugarDiff", 17), ("surfaceCheckAll", 17), ("surfaceCheck", None)):
                report = directory/"data/desugar"/f"{stem}-{tool}-report.json"
                report.parent.mkdir(parents=True, exist_ok=True)
                write(report, {"result": {"ok": True}} if value is None else dict(nonTopRanges=value))
                part["artifacts"].append(f._reference(directory, report))
        if unit["stage"] == "named-final":
            report = directory/"command-0000.log"
            report.write_text("program surface counts: golden 5 matched agree with the fixed counts\n"
                              "named programs: 5 inputs, 5 definitions, 2 coverage entries agree\n")
            ref = f._reference(directory, report)
            part["commandExits"].append(dict(artifact=ref))
            part["artifacts"].append(ref)
        result["parts"].append(select(directory/"part.json", part, NODES[-1]))
        result["artifacts"].extend(dict(ref, path=unit["id"]+"/"+ref["path"]) for ref in part["artifacts"])

    buckets = dict.fromkeys(f._PRODUCTION_BUCKETS.values(), 0) | {"acceptedAtBoth": 5}
    result["productionLimit"] = dict(initial=buckets, rechecked=buckets)
    write(result_path, result)
    with patch.object(f, "_verify_interval_data"):
        for name, body in f._root_manifests(merged, plan, result).items():
            write(merged/"manifests"/name, body)
    statuses(root)
    hand = root/"logs/mpgz690edgew/hand-written-external"
    hand.mkdir(parents=True)
    prep = root/"prep"
    prep.mkdir()
    shutil.copyfile(plan_path, prep/"execution-plan.json")
    from observe import tree
    write(root/"hand-written-external.tree.json", tree(ROOT, ["formal/Benitoite/Exchange/FormatExamples.lean"]))
    write(hand/"status.json", dict(state="finished", exit=0, command=["python3", "-B",
          str(Path(rb.__file__).with_name("controls.py")), "hand-written", str(prep/"execution-plan.json")]))
    (hand/"stage.log").write_text("")
    # named-final の件数は固定目録の definitions と coverage の和から数える。
    known = {f._input_key(key): dict(definitions=1, coverage=({"case": 1} if i < 2 else None))
             for i, key in enumerate(keys)}
    roster = dict(p1OutsideByGroup={}, programReports=dict(surfaceCounts={g: {"matched": sum(1 for k in known if k[0] == g)}
                                                                         for g, _ in known}))
    return roster, known


def check_full(root):
    roster = full_fixture(root)
    merged = root/"merged"
    def run(label):
        with ExitStack() as stack:
            # 機械の同一性と、重い区間・現在の全入力の固定資料だけを代える。
            stack.enter_context(patch.object(rb, "bound_plan"))
            stack.enter_context(patch.object(rb, "roster", return_value=roster))
            stack.enter_context(patch.object(rb, "expected_rows", return_value={}))
            stack.enter_context(patch.object(f, "_verify_interval_data"))
            # 区間の資料の照合は interval_checks が別に検査する。
            stack.enter_context(patch.object(rb, "interval_positive", return_value=dict(
                report=["golden/sample .f typed observed .f,.f%body:1"])))
            rb.summarize(merged, root/label, root/"merge-status.json", root/"verify-status.json", root/"parts.tsv")
    run("full-ok")
    summary = f._read(root/"full-ok/summary.json")
    assert summary["aboveProductionInputs"] == 5 and summary["namedFinal"] == dict(inputs=5, definitions=5, coverage=2)
    assert [(r["tool"], r["value"]) for r in summary["nonTopRanges"]["namedIndependent"]] == [
        ("desugarDiff", 17), ("surfaceCheckAll", 17)]
    assert summary["parts"]["buildPairs"] > 0 and summary["production"]["initial"]["acceptedAtBoth"] == 5
    assert len(f._read(root/"full-ok/external.json")["positive"]) == 1
    for name, path, mutate, message in (
        ("full-buckets", merged/"results.json",
         lambda r: r["productionLimit"]["initial"].update(acceptedAtBoth=99), "倍率 1 の四分類"),
        ("full-hand-written", root/"logs/mpgz690edgew/hand-written-external/status.json",
         lambda r: r.update(exit=1), "前の段が成功していない"),
        ("full-retry-chain", root/"retry-ledger.json",
         lambda r: r.update({"surface-all-0000": {}}), "走り直しの欠落または余分"),
    ):
        original = path.read_bytes()
        data = f._read(path)
        mutate(data)
        write(path, data)
        try:
            run(name)
        except ValueError as error:
            assert message in str(error), (name, str(error))
            assert not (root/name).exists()
        else:
            raise AssertionError(name)
        finally:
            path.write_bytes(original)
    log = merged/"named-final-0000/command-0000.log"
    non_top = merged/"named-input-named-declarations-0000/data/desugar/named-declarations-desugarDiff-report.json"
    for name, identifier, path, text, message in (
        ("full-named-counts", "named-final-0000", log,
         "program surface counts: golden 5 matched agree with the fixed counts\n"
         "named programs: 5 inputs, 6 definitions, 2 coverage entries agree\n", "named-final の元報告の件数が固定目録と違う"),
        ("full-named-surface", "named-final-0000", log,
         "program surface counts: golden 4 matched agree with the fixed counts\n"
         "named programs: 5 inputs, 5 definitions, 2 coverage entries agree\n", "named-final の表層バッチの件数が固定目録と違う"),
        ("full-non-top", "named-input-named-declarations-0000", non_top, '{"nonTopRanges": -1}\n',
         "独立入口の非 Top の値が不正"),
    ):
        # 部分の指紋の照合で止まらないよう、合成の指紋も書き換えて件数の照合まで届かせる。
        part_path = merged/identifier/"part.json"
        saved = {p: p.read_bytes() for p in (path, part_path, merged/"results.json",
                                             *sorted((merged/"manifests").iterdir()))}

        def refresh(part, folder):
            part["artifacts"] = [f._reference(folder, folder/r["path"]) for r in part["artifacts"]]
            if path == log:
                part["commandExits"] = [dict(artifact=f._reference(folder, log))]
        try:
            path.write_text(text)
            with patch.object(f, "_verify_interval_data"):
                replace_part(merged, identifier, refresh)
            run(name)
        except ValueError as error:
            assert message in str(error), (name, str(error))
            assert not (root/name).exists()
        else:
            raise AssertionError(name)
        finally:
            for p, data in saved.items():
                p.write_bytes(data)
    exchange = {"externalDeclarations": [dict(key=dict(group="golden", input="external"), externals=[1],
                                               source="named-programs-corpus.json")]}
    for observed, message in (([], "受理に欠落"), ([dict(key=dict(group="golden", input="external"),
                                                        externals=[1], accepted=False)], "受理が違う")):
        try:
            rb.external_programs(exchange, {("golden", "external"): {}}, observed)
        except ValueError as error:
            assert message in str(error), str(error)
        else:
            raise AssertionError("外部の正例を要求しなかった")
    print("分散 full の再読の正例 1、倍率 1・手書き交換・走り直し・独立入口の非 Top・named-final の件数 2・外部正例の負例 8")


def rejects(action, message):
    try:
        action()
    except ValueError as error:
        assert message in str(error), (message, str(error))
    else:
        raise AssertionError(message)


def interval_checks(root):
    """区間の manifest を実機の資料と同じ形で作り、候補の試験の除外の期待で照合する。"""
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
        want = rb.INTERVAL_EXCLUDED.get(key, [])
        excluded = [dict(bodies=b, definition=d, reasons=r) for d, r, b in want]
        summary.append(dict(group=group, name=name, checker="failed" if name == "invalid" else "succeeded",
                            enumerationComplete=name != "invalid", excluded=excluded,
                            counts=dict(excludedBodies=str(sum(len(b) for _, _, b in want)),
                                        excludedDefinitions=str(len(want)))))
        if name == "invalid":
            continue
        roots = rb.INTERVAL_EXTERNAL.get(name, {})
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
    head = rb.git("rev-parse", "HEAD").decode().strip()
    report = rb.interval_positive(root.parent, root, head)
    assert report["report"][-1] == "inputs=18 checkerSucceeded=17 excludedDefinitions=3", report
    assert report["exclusionExpectation"]["commit"] == head and report["exclusionExpectation"]["path"] == rb.INTERVAL_TEST
    assert [r["path"] for r in report["sources"]] == [f"{root.name}/interval-{n}.json"
                                                     for n in ("summary", "material", "observations")]
    negatives = 0
    # R50.11 の固定値（依存する関数型の除外）が残った資料は、候補の期待と違うので拒む。
    stale = [dict(row) for row in summary]
    target = next(row for row in stale if row["name"] == "testdata/packages/json-wasm-same")
    target.update(excluded=[dict(bodies=[".length"], definition=".length", reasons=["outsideDependentFunction"])],
                  counts=dict(excludedBodies="1", excludedDefinitions="1"))
    emit(stale, observations)
    rejects(lambda: rb.interval_check(root), "区間の除外が候補の試験の期待と違う")
    negatives += 1
    # 除外の件数の欄だけを変えても拒む。
    miscounted = [dict(row) for row in summary]
    target = next(row for row in miscounted if row["name"] == "testdata/eval/tester-outside-refinement.bnt")
    target["counts"] = dict(excludedBodies="2", excludedDefinitions="2")
    emit(miscounted, observations)
    rejects(lambda: rb.interval_check(root), "区間の除外が候補の試験の期待と違う")
    negatives += 1
    # 外部の別本体の観測が欠けた資料は拒む。
    missing = [dict(row, bodies=[b for b in row["bodies"] if b["definition"] != ".pointers%body:2:0"])
               for row in observations]
    emit(summary, missing)
    rejects(lambda: rb.interval_check(root), "区間の別本体の観測数が違う")
    negatives += 1
    # 候補の試験の期待が固定値と食い違えば拒む。理由が二つの組を読み落とさない。
    source = rb.git("show", f"{head}:{rb.INTERVAL_TEST}")
    for old, new in (('(".show", ["outsideGeneratedTester"]),', ""),
                     ('(".show", ["outsideGeneratedTester"])',
                      '(".show", ["outsideGeneratedTester", "outsideRefinement"])')):
        changed = source.replace(old.encode(), new.encode(), 1)
        assert changed != source, "区間の試験の書き換えが当たらない"
        with patch.object(rb, "git", return_value=changed):
            rejects(lambda: rb.interval_expectation(head), "区間の試験の")
        negatives += 1
    rejects(lambda: rb.interval_expectation("HEAD"), "HEAD が不正")
    negatives += 1
    print(f"区間の除外の正例 1 と負例 {negatives}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("temporary_directory", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory(dir=args.temporary_directory, prefix="v10-readback-") as tmp:
        temp = Path(tmp).resolve()
        prepare = temp / "prepared"
        plan_path = make(prepare)
        result = subprocess.run([sys.executable, "-B", __file__, "_compose", str(plan_path)], capture_output=True, text=True)
        assert result.returncode == 0, result.stderr
        statuses(prepare, result.returncode)
        ok = temp / "positive"
        shutil.copytree(prepare, ok)
        statuses(ok)
        invoke(ok)
        negatives = Counter()

        def damaged(label, file, change, reason):
            case = temp / label
            shutil.copytree(prepare, case)
            statuses(case)
            path = case / file
            data = f._read(path)
            change(data)
            write(path, data)
            invoke(case, reason)
            negatives[label] += 1

        result = "merged/results.json"
        damaged("missing", result, lambda r: r["parts"].pop(), "最終の部分に欠落")
        damaged("duplicate", result, lambda r: r["parts"].append(r["parts"][0]), "duplicate")
        damaged("tampered", "merged/surface-all-0000/part.json", lambda r: r.update(wallNanos=99), "部分の SHA-256")
        damaged("reuse", result, lambda r: r["judgment"]["reused"].append("surface-all-0000"), "引用がある")
        damaged("manifest", "merged/manifests/desugar.json", lambda r: r["artifacts"].pop(), "manifest の内容")
        damaged("failed", "merge-status.json", lambda r: r.update(exit=1), "前の段が成功していない")
        damaged("counts", result, lambda r: r["counts"].update(matched=99), "行から求めた合成の件数")
        damaged("non-final", "verify-status.json", lambda r: r["command"].pop(), "--final の実行記録ではない")
        damaged("wrong-output", "verify-status.json",
                lambda r: r["command"].__setitem__(-2, str(temp/"elsewhere")), "--final の実行記録ではない")
        for name, change, message in (
            ("foreign-batch", lambda rows: rows[-1].update(input="other.bnt"), "別入力のバッチ行"),
            ("duplicate-batch", lambda rows: rows.append({k: v for k, v in rows[-1].items() if k != "proofExchange"}), "未登録または重複のバッチ行"),
        ):
            case = temp / name
            shutil.copytree(prepare, case)
            statuses(case)
            replace_part(case/"merged", "surface-all-0000", lambda part, folder: change_batch(part, folder, change))
            invoke(case, message)
            negatives[name] += 1
        for reason in ("external type", "external function", "external call"):
            case = temp / reason
            plan = make(case, external=reason)
            compose(plan)
            statuses(case)
            pair = f._input_key(RECORD["inputKeys"][0])
            key = (*pair, "unconverted", ".sample (fn:1)")
            label = "externalUnclassified" if reason == "external call" else "external" + reason.split()[1]
            invoke(case, f"{label!r}: [{key!r}]")
            negatives[reason] += 1
        check_full(temp/"full")
        interval_checks(temp/"interval")
        print(f"終了 0 の合成と再読 1 件、正しい理由で拒否 {sum(negatives.values())} 件 {list(negatives)}")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "_compose":
        compose(Path(sys.argv[2]))
    else:
        main()
