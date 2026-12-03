#!/usr/bin/env python3
"""実入力の独立目録と小さい観測文書で S10 の判定を確かめる。"""

import argparse
from collections import Counter
from copy import deepcopy
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from s10 import (check_whole_budget, HEAD, MACHINES, check_query, identity, join_bodies, pair, population,
                 query_paths, require, sha, verify_above, verify_plan)


def method_project():
    """観測の期待を採取器の出力から組み立てない。"""
    def row(label, wire, owner, limit, attribute=None, impl=None, method=None):
        return {"name": f"{label} ({wire})", "scope": {"inScope": {"surface": {
            "package": owner, "effectiveProofSteps": limit, "header": {"proofSteps": attribute},
            "implementation": impl, "method": method,
        }}}}

    return {
        "definitions": [
            row("probe", "fn:11", "root", 17000),
            row("main", "fn:12", "root", 17000),
            row("Dep.Lib.probe", "fn:13", "package:Dep", 1000),
            row("Measure[Unit].measure", "fn:14", "root", 17000, impl="impl:1", method="method:21"),
            row("Measure[Unit].measure", "fn:15", "package:Dep", 9000, 9000, "impl:2", "method:22"),
            row("Measure[Unit] supers", "impl:1", "root", None, impl="impl:1"),
            row("Measure[Unit] supers", "impl:2", "package:Dep", None, impl="impl:2"),
        ],
        "classes": [{"name": "class:1", "methods": [{"name": "method:21"}]},
                    {"name": "class:2", "methods": [{"name": "method:22"}]}],
        "impls": [{"name": "impl:1", "cls": "class:1"}, {"name": "impl:2", "cls": "class:2"}],
    }


def audit(want, corpus):
    violations = Counter()

    def flag(kind, detail):
        require(detail, "差の記録がない")
        violations[kind] += 1

    matched, _ = join_bodies(want, corpus, flag)
    return violations, matched


def check_inventory(path):
    root = ("golden", "testdata/types/")
    with path.open(encoding="utf-8") as stream:
        records = dict((pair(row), row) for line in stream for row in [json.loads(line)])
    positive = records[(root[0], root[1] + "method-proof-steps-project")]
    negative = records[(root[0], root[1] + "method-proof-steps-duplicate.bnt")]
    expect = positive["bodies"]
    require(positive["rust"]["status"] == "accepted"
            and negative["rust"]["status"] == "rejected" and negative["rust"]["code"] == "E0803"
            and not negative["bodies"], "通常の実装メソッドの正負例が異なる")
    methods = {identity(b): b for b in expect if b["implementation"] is not None}
    [entry, dep] = [methods[(owner, "Measure[Unit].measure")] for owner in ("root", "package:Dep")]
    require(entry["declaration"]["start"] == 149 and dep["declaration"]["start"] == 154
            and entry["implementation"]["classDeclaration"] != dep["implementation"]["classDeclaration"]
            and entry["expected"] == {"value": 17000, "source": "entryPackage"}
            and dep["expected"] == {"value": 9000, "source": "function"}, "独立の実装メソッドの位置または上限が異なる")
    doc = method_project()
    counts, matched = audit(expect, doc)
    require(not counts and len(matched) == len(expect) == 5, "正例が一対一で一致しない")

    # それぞれ一件だけ変更し、一種類がちょうど一件となることを確かめる。
    mutations = {}
    x = deepcopy(doc)
    x["definitions"].pop(4)
    mutations["missing"] = x
    x = deepcopy(doc)
    x["definitions"].append(deepcopy(x["definitions"][4]))
    mutations["duplicate"] = x
    x = deepcopy(doc)
    x["definitions"][4]["scope"]["inScope"]["surface"]["package"] = "package:Unknown"
    mutations["unknownOwner"] = x
    x = deepcopy(doc)
    x["definitions"][4]["scope"]["inScope"]["surface"]["effectiveProofSteps"] = 100000
    mutations["valueMismatch"] = x
    for kind, changed in mutations.items():
        counts, _ = audit(expect, changed)
        require(counts == {kind: 1}, f"{kind} を一件だけ検出しなかった {counts}")
    x = deepcopy(doc)
    x["definitions"][4]["scope"]["inScope"]["surface"]["implementation"] = "impl:1"
    require(audit(expect, x)[0] == {"unknownOwner": 1}, "実装の所有先の入替を検出しない")

    counts = Counter()

    def flag(kind, _):
        counts[kind] += 1

    paths, sizes = query_paths(doc, {"standardRefs": [], "impls": []},
                               {"classes": [], "implementations": []}, matched, flag)
    query = {"path": [1, 1, 1, 1, 0], "productionLimit": 9000, "comparisonLimit": 90000}
    require(check_query(query, paths, sizes, 10, flag) == "user" and not counts, "実装メソッドへの照会を結べない")
    for field in ("productionLimit", "comparisonLimit"):
        counts.clear()
        check_query(dict(query, **{field: 100000}), paths, sizes, 10, flag)
        require(counts == {"valueMismatch": 1}, f"照会の {field} の不一致を検出しない")
    print("正負の通常検査、5 本体の正例、欠落・重複・所有者不明・値の不一致各 1 件、実装先の入替、照会の両上限を確認")


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def no_merge(f, root):
    repo, run, summary = root / "repo", root / "run", root / "aggregate"
    workers = {name: run / name for name in MACHINES}
    for directory in workers.values():
        directory.mkdir(parents=True)
    success = dict(code=0, signal=None, timedOut=False)
    surface, budget = "surface-all-0000", "budget-whole-inner-0000"
    assignments = {surface: "m1macmini", budget: "mpgz690edgew"}
    key = dict(group="golden", input="one.bnt")
    builds = f._required_builds("surface-all") | f._required_builds("budget-whole-inner")
    units = [dict(id=f"{stage}-0000", stage=stage, first=0, last=1, keys=[f._gate_key(stage)],
                  rowKeys=[], expected=[], dependsOn=[]) for stage in sorted(builds)]
    for identifier, input_key in ((surface, key), (budget, dict(group="golden", input="budget-whole-inner"))):
        units.append(dict(id=identifier, stage=identifier.removesuffix("-0000"), first=0, last=1,
                          keys=[input_key], rowKeys=[dict(input_key, kind="program", name=None)],
                          expected=[], dependsOn=[]))
    config = dict(cargoFeatures=["formal-exchange"], leanArgs=["-M", "12288"],
                  exchangeVersions=f._DOCUMENT_VERSIONS, seed=0, proofSteps=dict(value=100000, source="test"),
                  timeoutSeconds=f._TIMEOUTS, memoryLimits=f._MEMORY_LIMITS,
                  proofExchange=dict(maxRounds=2, proofMultiplier=10, source="test"),
                  exportTestOptLevel=f._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1)
    plan_path = run / "prep/execution-plan.json"
    write(plan_path, dict(version=2, distributed=True, profile="full", head=HEAD, base="1" * 40,
                          source=dict(changedPaths=[], diffSha256="0" * 64, untracked=[]),
                          tools=[dict(name=name, version="test", sha256="0" * 64)
                                 for name in ("lean", "lean-toolchain", "rustc")],
                          config=config, artifacts=[], units=units))
    plan_sha = sha(plan_path)
    assignment_path = run / "parts.tsv"
    assignment_path.parent.mkdir(parents=True, exist_ok=True)
    assignment_path.write_text("machine\twave\tid\n" + "".join(
        f"{node}\tmain\t{identifier}\n" for identifier, node in assignments.items()), encoding="utf-8")
    registered = repo / "crates/benitoite/tests/desugar_export"
    record = dict(group="golden", name="one.bnt")
    write(registered / "routing-manifest.json", [record])
    write(registered / "exchange-manifest.json", dict(programs=[record], p1OutsideByGroup={}))
    stages = []
    for unit in units:
        identifier = unit["id"]
        if identifier not in assignments:
            continue
        node = assignments[identifier]
        path = workers[node] / identifier / "part.json"
        environment = dict(head=HEAD, worker=node, node=node, platform="test", architecture="test",
                           role="test", leanToolchain="test", leanVersion="test", rustcVersion="test",
                           leanArgs=config["leanArgs"], memoryLimitBytes=None, peakRssBytes=None)
        write(path, dict({field: unit[field] for field in f._UNIT_FIELDS},
                         version=1, planSha256=plan_sha, environment=environment, exit=success))
        stages.append(dict(id=identifier, machine=node, planSha256=plan_sha, sha256=sha(path)))
    # 非表層の失敗は S10 の部分の検査に含めない。
    write(workers["intelmacmini"] / "interval-0000/part.json", dict(exit=dict(success, code=1)))
    write(summary / "summary.json", dict(planSha256=plan_sha))
    write(summary / "stages.json", stages)
    write(summary / "above-production.json", [dict(key=key, proofs=[dict(count=2), dict(count=1)])])
    return repo, run, workers, summary, workers[assignments[surface]] / surface / "part.json", budget


def rejects(action, message):
    try:
        action()
    except ValueError as error:
        require(message in str(error), f"拒否の理由が異なる {error}")
    else:
        raise ValueError(f"拒否しなかった {message}")


def check_no_merge(f, temporary_directory):
    with TemporaryDirectory(dir=temporary_directory, prefix="s10-selftest-") as tmp:
        root = Path(tmp).resolve()
        repo, run, workers, summary, path, budget = no_merge(f, root / "ok")
        _, _, parts, placed, _, _, whole = verify_plan(f, repo, run, workers, summary)
        key = ("golden", "one.bnt")
        require(set(parts) == {path.parent.name} and parts[path.parent.name][0] == path.parent
                and placed == {key: path.parent.name} and whole[1]["id"] == budget,
                "合成なしで表層の部分と解析上限の部分がそろわない")
        verify_above(f, summary, {key: 3})
        rejects(lambda: verify_above(f, summary, {key: 2}), "入力鍵・照会数が異なる")
        rejects(lambda: verify_above(f, summary, {("golden", "other.bnt"): 3}), "入力鍵・照会数が異なる")

        for case, message in (
            ("missing", "欠落または重複"),
            ("duplicate", "欠落または重複"),
            ("extra", "計画にない表層または解析上限の部分"),
            ("plan", "別の計画・段・入力"),
            ("stage", "別の計画・段・入力"),
            ("keys", "別の計画・段・入力"),
            ("head", "part HEAD differs"),
            ("exit", "unexpected command exit 1"),
            ("worker", "部分に記録した機械が異なる"),
            ("assignment", "割り当てと異なる機械"),
            ("reuse", "旧結果を再利用"),
            ("digest", "指紋が集計と異なる"),
            ("summary", "集計が別の計画"),
        ):
            repo, run, workers, summary, path, _ = no_merge(f, root / case)
            part = f._read(path)
            other = workers["intelmacmini"] / path.parent.name / path.name
            if case in {"missing", "assignment"}:
                path.unlink()
            if case in {"duplicate", "assignment"}:
                write(other, part)
            if case == "extra":
                write(other.parent.with_name("surface-all-9999") / "part.json", part)
            if case == "reuse":
                write(path.with_name("reuse-adoption.json"), {})
            if case == "summary":
                write(summary / "summary.json", dict(planSha256="0" * 64))
            if case in {"plan", "stage", "keys", "head", "exit", "worker", "digest"}:
                if case == "plan":
                    part["planSha256"] = "0" * 64
                elif case == "stage":
                    part["stage"] = "interval"
                elif case == "keys":
                    part["keys"][0]["input"] = "other.bnt"
                elif case == "head":
                    part["environment"]["head"] = "0" * 40
                elif case == "exit":
                    part["exit"]["code"] = 1
                elif case == "worker":
                    part["environment"]["worker"] = "intelmacmini"
                else:
                    part["wallNanos"] = 1
                write(path, part)
            rejects(lambda: verify_plan(f, repo, run, workers, summary), message)
    print("合成なしの正例（非表層の失敗あり）、部分の欠落・重複・計画外・計画・段・鍵・HEAD・終了・機械・再利用・指紋、集計の計画と超過の負例を確認")


def check_budget_position(f, temporary_directory):
    with TemporaryDirectory(dir=temporary_directory, prefix="s10-budget-") as tmp:
        root = Path(tmp).resolve()
        inventory, bundle, part_dir = root / "capture", root / "prep/bundle", root / "budget-whole-inner-0000"
        source_dir = bundle / "whole-budget/source"
        source_dir.mkdir(parents=True)
        inventory.mkdir()
        part_dir.mkdir()
        name = "budget-whole-inner"
        key = dict(group="golden", input=name)
        counterpart = name + "-counterpart.bnt"
        source = "あ value".encode()
        original_path = source_dir / (name + ".bnt")
        original_path.write_bytes(source)
        (source_dir / counterpart).write_bytes(b"counterpart")
        spec = dict(key, bodies=[dict(definition="sample", owner="root", implementation=None, attribute=None,
                                                expected=dict(value=100000, source="default"))],
                    entry={}, rust=dict(status="accepted"),
                    originalPosition=dict(definition=".sample", surfacePreorder=17),
                    original=dict(sources=[dict(f._reference(source_dir, original_path), path=name)],
                                  entry={}, rust=dict(status="rejected", code="E0519",
                                                      location=dict(source=name, start=4, end=9))),
                    sources=[f._reference(source_dir, source_dir / counterpart)])
        write(inventory / "budget.json", spec)
        note = dict(scope="whole", resource="operations")
        runs = dict(legacy=dict(wholeOperations=9, stopped=None), at=dict(wholeOperations=10, stopped=note))
        lean = dict(group="golden", input=name, definition=None,
                    scopeRuns=[dict(runs, key=dict(definition="fn:43", surfacePreorder=0))],
                    result=dict(ok=False, cover=dict(reason="budgetExceeded",
                                                     key=dict(definition="fn:43", surfacePreorder=17))))
        rust = dict(accepted=False, limits=None,
                    diagnostics=[dict(code="Some(E0519)", data=dict(scope=dict(budget=[note])))],
                    budget=[dict(defaultLimits=True, scopeRuns=[runs])])
        corpus = dict(version=21, inputs=[dict(group="golden", name=name, excluded=[], impls=[], classes=[],
                      definitions=[dict(name="sample (fn:43)", scope=dict(inScope=dict(surface=dict(
                          package="root", header=dict(proofSteps=None), implementation=None, method=None, effectiveProofSteps=100000))))])])
        relative = "whole-budget/at-entry/budget-whole-inner/named-programs-corpus.json"
        write(bundle / relative, corpus)
        write(part_dir / "corpus.json", corpus)
        materials = {r["path"]: r for r in (f._reference(bundle, p) for p in bundle.rglob("*.json"))}
        materials.update({r["path"]: r for r in (f._reference(bundle, p) for p in source_dir.iterdir())})

        def run(doc, exit_code=1):
            write(part_dir / "surface.json", doc)
            part = dict(id=part_dir.name, keys=[key], artifacts=[f._reference(part_dir, part_dir / file)
                        for file in ("corpus.json", "surface.json")],
                        commandExits=[dict(key=key, exit=dict(code=exit_code, signal=None, timedOut=False))],
                        rows=[dict(key=dict(key, kind="program", name=None), comparison="expectedRejection",
                                   rust=dict(code="E0519", detail=rust), lean=dict(status="rejected"),
                                   reason="budgetExceeded")])
            def flag(kind, detail):
                raise AssertionError((kind, detail))
            return check_whole_budget(f, root, dict(budget=f._reference(inventory, inventory / "budget.json")),
                                      inventory, materials, (part_dir, part), flag, Counter())

        good = run(lean)
        require(good["copies"]["position"]["lean"] == dict(definition="fn:43", surfacePreorder=17),
                "E0519 の定義と位置を報告に残さなかった")
        for field, val, message in (("surfacePreorder", 18, "定義または先行順番号"),
                                  ("definition", "fn:44", "定義または先行順番号")):
            bad = deepcopy(lean)
            bad["result"]["cover"]["key"][field] = val
            rejects(lambda: run(bad), message)
        bad = deepcopy(lean)
        bad["result"]["cover"]["reason"] = "notCovered"
        rejects(lambda: run(bad), "解析上限の理由")
        bad = deepcopy(lean)
        bad["scopeRuns"][0]["at"]["wholeOperations"] += 1
        rejects(lambda: run(bad), "scopeRuns が異なる")
        rejects(lambda: run(lean, 0), "unexpected command exit 0")
    print("E0519 の主位置・束縛キーの正例 1 と、番号・定義・理由・scopeRuns・終了の負例 5 を確認")


def check_population(repo):
    """独立目録の群別の件数を、決め打ちでなく交換の固定目録から数えて照合する。"""
    registered = json.loads((repo / "crates/benitoite/tests/desugar_export/exchange-manifest.json").read_bytes())
    keys = {(row["group"], row["name"]): {} for row in registered["programs"]}
    counts = population(repo, keys)
    require(counts == dict(Counter(g for g, _ in keys)) and counts.get("golden", 0) > 0, "固定目録の件数を返さない")
    for label, changed in (("golden の欠落", dict(list(keys.items())[1:])),
                           ("余分な群", {**keys, ("budget", "extra"): {}})):
        try:
            population(repo, changed)
        except ValueError as error:
            require("独立した入力目録の件数が固定目録と異なる" in str(error), str(error))
        else:
            raise AssertionError(label)
    print(f"独立目録の件数 {counts} の正例 1 と、欠落・余分な群の負例 2 を確認")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inventory", type=Path, nargs="?")
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--temp", type=Path, required=True)
    args = parser.parse_args()
    sys.path.insert(0, str(args.repo.resolve() / "scripts/check"))
    import formal_plan

    check_no_merge(formal_plan, args.temp)
    check_budget_position(formal_plan, args.temp)
    check_population(args.repo.resolve())
    if args.inventory is not None:
        check_inventory(args.inventory)


if __name__ == "__main__":
    main()
