#!/usr/bin/env python3
"""固定した部分の照合と、検証済み全比較からの報告の抽出。"""

import argparse
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from draft import CHANGE, NODES, ROOT, assignments, bound_plan, f, require
from interval_artifacts import input_rows
from observe import tree, write


def passed(path):
    status = f._read(path)
    require(status["state"] == "finished" and status["exit"] == 0, "前の段が成功していない")


def old(plan_path, root, plan_sha, results_sha):
    require(f.digest(plan_path) == plan_sha, "旧計画の SHA-256 が異なる")
    result = root / "results.json"
    require(result.stat().st_size == 33877659 and f.digest(result) == results_sha,
            "merged-4a の results.json が旧記録と異なる")
    ref = f._read(result)
    require(ref["planSha256"] == plan_sha and f.digest(root / "execution-plan.json") == plan_sha,
            "旧計画が旧合成と結び付かない")
    chosen = f._unique(ref["parts"], lambda r: (r["machine"], r["id"]), "旧合成の部分")
    for row in chosen.values():
        path = f._file(root, row["resultPath"])
        require(f.digest(path) == row["sha256"], f"旧合成の部分の SHA-256 が異なる {row['id']}")
    # 旧計画は現行形式に移さず、前後比較の左辺としてだけ使う。
    print(f"四組目一回目の旧計画、合成、{len(chosen)} 部分の指紋は記録と一致")


def audit_body_values(rows, source, default, expected_keys):
    """期待値は仮想一ファイルの既定から求める。本体の目録はまだ独立に作らない。"""
    seen = set()
    inputs, differences = [], []
    total = Counter()
    for item in rows:
        key = item["group"], item["name"]
        require(key in expected_keys and key not in seen, f"上限の先行照合に未知または重複の入力 {key}")
        seen.add(key)
        counts = Counter()
        row = dict(group=key[0], input=key[1], counts=counts)
        inputs.append(row)
        if item["excluded"]:
            counts["rustRejected"] = 1
        elif key[0] != "random":
            counts["goldenPending"] = 1
        else:
            path, ref = source(key[1])
            row["source"] = ref
            if b"proofSteps" in path.read_bytes():
                counts["sourceMayHaveAttribute"] = 1
            else:
                row["expected"] = dict(value=default, source="default")
                for definition in item["definitions"]:
                    scope = definition["scope"]
                    if "inScope" not in scope:
                        counts["notExportedAsBody"] += 1
                        continue
                    body = scope["inScope"]["surface"]
                    if body["package"] == "standard":
                        counts["standard"] += 1
                    elif body["implementation"] is not None:
                        counts["methodPending" if body["method"] is not None else "superclassUnit"] += 1
                    elif body["package"] != "root":
                        counts["ownerPending"] += 1
                    else:
                        counts["compared"] += 1
                        value, explicit = body["effectiveProofSteps"], body["header"]["proofSteps"]
                        if type(value) is not int or value != default or explicit is not None:
                            differences.append(dict(group=key[0], input=key[1], definition=definition["name"],
                                                    expected=default, actual=value, attribute=explicit))
                        else:
                            counts["matched"] += 1
        total.update(counts)
    require(seen == expected_keys, "上限の先行照合の入力に欠落がある")
    require(total["compared"] > 0, "上限を照合できた本体がない")
    return dict(counts=total, inputs=inputs, differences=differences)


def body_limits(plan_path, bundle, output):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, _ = f._plan(plan, None)
    config = plan["config"]
    require(config["seed"] == 0 and config["exchangeVersions"]["corpus"] == 20,
            "先行照合の生成条件が異なる")
    # Rust の仮想単一ファイルの入口と、製品の既定値を corpus の外の追跡ソースで固定する。
    writer = ROOT / "crates/benitoite/tests/desugar_export.rs"
    definition = ROOT / "crates/benitoite/src/proof/query.rs"
    [literal] = re.findall(r"^pub const DEFAULT_PROOF_STEPS: u64 = ([0-9_]+);$",
                           definition.read_text(), re.MULTILINE)
    default = int(literal.replace("_", ""))
    require(default > 0, "製品の既定値が不正")
    refs = {ref["path"]: ref for ref in plan["artifacts"]}

    def material(name):
        ref = refs[name]
        return f._file(bundle, f._artifact(bundle, ref)), ref

    corpus, corpus_ref = material("named-programs-corpus.json")
    keys = {f._input_key(key) for unit in units.values() if unit["stage"] == "surface-all" for key in unit["keys"]}
    require({name for group, name in keys if group == "random"} == {f"random-{seed}.bnt" for seed in range(1000)},
            "生成の鍵が固定した 1,000 seed と異なる")
    report = audit_body_values(input_rows(corpus), material, default, keys)
    report.update(planSha256=f.digest(plan_path), head=plan["head"], corpus=corpus_ref,
                  expectationSources=[f._reference(ROOT, path) for path in
                                      (writer, definition, ROOT / "crates/benitoite/src/pipeline.rs")],
                  scope="生成の仮想一ファイルの既定と、観測した root の通常関数の値だけ",
                  inventoryVerified=False)
    require(not output.exists(), "先行照合の報告は上書きしない")
    write(output, report)
    require(not report["differences"], f"先行照合の上限不一致 {len(report['differences'])} 件（{output}）")
    print(f"生成の通常関数の上限を {report['counts']['matched']} 本体で照合。独立の本体目録は未照合。")


def review(root, plan_path):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, _ = f._plan(plan, None)
    assignments(units)
    decision = f._read(root / "launch-review.json")
    partial_path = root / "body-limits.json"
    partial = f._read(partial_path)
    plan_sha = f.digest(plan_path)
    require(partial["head"] == plan["head"] and partial["planSha256"] == plan_sha
            and partial["differences"] == [] and partial["counts"]["matched"] > 0
            and decision["planSha256"] == plan_sha and decision["bodyLimitsSha256"] == f.digest(partial_path)
            and decision["partsSha256"] == f.digest(Path(__file__).with_name("parts.tsv")),
            "起動判断または上限の先行照合がこの計画と一致しない")
    require(all(isinstance(decision[k], str) and decision[k].strip()
                for k in ("reviewer", "date", "scopeDecision", "timing")),
            "実行範囲と時間の起動判断がそろっていない")


def gate(root, plan_path, pack, node):
    review(root, plan_path)
    manifest = root / f"pack-{node}.tree.json"
    require(tree(pack, []) == f._read(manifest), "配布用の束の指紋が異なる")


def pilot_ready(path):
    passed(path)
    status = f._read(path)
    cap = 24 * 1024**3
    require(status["scopeMemoryMaxBytes"] == cap and status["scopeSwapMaxBytes"] == 0,
            "小試行の外側の scope の設定を計測できないか、設定と違う")
    peak = status["scopePeakBytes"]
    require(type(peak) is int and 0 < peak <= cap, "小試行の scope の最大値がないか上限を超えた")
    print(f"小試行の scope 最大 {peak} B、上限 {cap} B。並行群は 5 並び。")


def sources(plan_path, roots):
    plan = f._read(plan_path)
    units, _ = f._plan(plan, None)
    table = assignments(units)
    expected = {key: row["machine"] for key, row in table.items() if row["wave"] != "final"}
    counts = Counter()
    sha = f.digest(plan_path)
    for node, root in zip(NODES, roots, strict=True):
        require(not (root / "run-worker.lock").exists(), f"{node}: 未終了か錠が残る")
        for folder in root.iterdir():
            if not folder.is_dir() or folder.name == "machines":
                continue
            part = f._read(folder / "part.json")
            key = part["id"]
            require(folder.name == key and expected.get(key) == node and part["planSha256"] == sha
                    and part["environment"]["worker"] == node, f"{node}: 割り当てまたは証拠が違う {key}")
            require(part["exit"] == dict(code=0, signal=None, timedOut=False), f"{node}: 失敗 {key}")
            counts[key] += 1
    require(counts == dict.fromkeys(expected, 1), "転送結果に部分の欠落または重複")
    print(f"{len(expected)} 部分が各機の出力に一度ずつある（ビルドと named-final を除く）")


def above(directory, run):
    require(run["assessment"]["status"] == "complete", f"交換未完 {run['key']}")
    original = run["entry"] == f._ORIGINAL
    final = f._file(directory, f._artifact(directory, run["final"]))
    exchange = f._proof_reports(f._read(final), run["key"], not original)[f._canonical(run["entry"])]
    selected = {}
    for row in [*exchange.get("aboveProductionLimit", []), *exchange.get("responses", [])]:
        used = row["usedOperations"]
        query = row["query"]
        if used is not None and used > query["productionLimit"]:
            identity = f._query_identity(query), f._query_context(query)
            selected.setdefault(identity, {})[row["round"]] = dict(
                round=row["round"], status=row["status"], usedOperations=used, query=query)
    require(len(selected) == run["assessment"]["aboveProductionLimit"],
            f"上限超えの生報告と評価の件数が異なる {run['key']} {run['entry']}")
    return [list(rounds.values()) for rounds in selected.values()]


def summarize(merged, output):
    plan_path = merged / "execution-plan.json"
    plan, result = f._read(plan_path), f._read(merged / "results.json")
    units, _ = f._plan(plan, None)
    table = assignments(units)
    sha = f.digest(plan_path)
    bound_plan(plan)
    require(result["planSha256"] == sha and result["head"] == plan["head"]
            and result["judgment"]["reused"] == [] and "reuse" not in result, "最終状態が異なるか引用がある")
    counts, production, term, outside, external = Counter(), [], Counter(), [], Counter()
    build_counts, used_builds = Counter(), set()
    f._unique(result["parts"], lambda row: f._selection_key(units, row, True), "最終の部分")
    above_rows, part_rows, c16, by_part, non_top, c16_rows = [], [], [], {}, {}, []
    bins = dict(initial=Counter(), rechecked=Counter())
    for selection in result["parts"]:
        key = selection["id"]
        path = f._file(merged, selection["resultPath"])
        by_part[key] = path
        require(f.digest(path) == selection["sha256"], f"部分の SHA-256 が異なる {key}")
        part = f._read(path)
        f._exit(part["exit"])
        env = part["environment"]
        part_rows.append(dict(id=key, machine=env["worker"], wallSeconds=part["wallNanos"]/1e9,
                              exit=part["exit"], memoryLimitBytes=env["memoryLimitBytes"],
                              peakRssBytes=env["peakRssBytes"], artifact=selection["resultPath"]))
        require(env["worker"] == selection["machine"], f"部分の機械が合成と異なる {key}")
        if f._is_build_stage(units[key]["stage"]):
            build_counts[env["worker"], key] += 1
            continue
        used_builds.update((env["worker"], build) for build in f._build_dependencies(units[key], units, plan))
        require(env["worker"] == table[key]["machine"], f"実際の割り当てが異なる {key}")
        counts[key] += 1
        rows = part["rows"]
        for row in rows:
            term["unknown"] += "unknown" in f._terminal_statuses(row)
            term["p1Violations"] += f._is_p1_violation(row)
            # 全ての比較区分のうち、旧来の外部型・外部関数による除外を個別に数える。
            if row["comparison"] in ("excluded", "notComparable"):
                reason = re.sub("[^a-z]", "", (row["reason"] or "").lower())
                for label in ("externaltype", "externalfunction"):
                    external[label] += label in reason
        if key == "budget-whole-inner-0000" or units[key]["stage"] == "surface-all":
            c16.append(path)
            c16_rows.extend(dict(row, part=key) for row in rows if row["rust"]["status"] == "rejected")
        if part["stage"] != "surface-all":
            continue
        directory = path.parent
        surface = f._read(directory / "surface-report.json")
        program = {f._input_key(row["key"]): row for row in rows if row["key"]["kind"] == "program"}
        children = f._unique([child for child in surface["commandExits"]
                              if f._production_child(part, plan["config"], child)],
                             lambda child: f._input_key(child["key"]), "倍率 1 の子")
        runs = {}
        for run in surface["proofRuns"]:
            runs.setdefault(f._input_key(run["key"]), []).append(run)
        for pos, outcome in enumerate(surface["inputs"]):
            pair = f._input_key(outcome["key"])
            row = program[pair]
            dest = directory / f"input-{pos:04d}"
            require(f._read(dest / "scope.json") == outcome, f"対象の記録が異なる {pair}")
            if outcome["outsideNames"]:
                outside.append(dict(key=outcome["key"], names=outcome["outsideNames"]))
            if outcome["rustExcluded"] or outcome["outsideNames"]:
                require(pair not in children and pair not in runs, f"対象外に判定がある {pair}")
                production.append(dict(key=outcome["key"], part=key, reason=row["reason"], production=None))
                continue
            require(row["rust"]["status"] == "accepted", f"比較対象が Rust の受理でない {pair}")
            files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
            prod = f._production_result(directory, dest, outcome["key"], files, plan["config"], children.pop(pair))
            original = f._read(dest / "program/report-0.json")
            initial = original["result"] == {"ok": True}
            final = outcome["original"]["result"] == {"ok": True}
            term["productionUnknown"] += f._strict_result_status(f._read(dest / "production.json")["result"]) == "unknown"
            bins["initial"][f._PRODUCTION_BUCKETS[initial, prod]] += 1
            bins["rechecked"][f._PRODUCTION_BUCKETS[final, prod]] += 1
            proof = []
            for run in runs.pop(pair):
                term["exchangeIncomplete"] += run["assessment"]["status"] != "complete"
                ordered = above(directory, run)
                if ordered:
                    proof.append(dict(entry=run["entry"], count=len(ordered), queries=ordered))
            artifact = lambda p: f._reference(merged, p)
            rec = dict(key=outcome["key"], part=key, initial=initial, rechecked=final, production=prod,
                       productionReport=artifact(dest / "production.json"),
                       productionExit=0 if prod else 1, exchange=[artifact(item) for item in files])
            production.append(rec)
            if proof:
                above_rows.append(dict(rec, proofs=proof))
            batch = f._read(f._file(directory, f._artifact(directory, outcome["batch"]["report"])))
            non_top[key] = non_top.get(key, 0) + batch["nonTopRanges"]
        require(not children and not runs, f"予定外の子または交換 {key}")
    require(counts == dict.fromkeys(table, 1), "最終の部分に欠落または重複")
    needed = set(used_builds)
    for machine, build in needed.copy():
        pending = list(f._build_dependencies(units[build], units, plan))
        while pending:
            dep = pending.pop()
            if (machine, dep) not in needed:
                needed.add((machine, dep))
                pending.extend(f._build_dependencies(units[dep], units, plan))
    require(all(build_counts[key] == 1 for key in needed) and all(n == 1 for n in build_counts.values()),
            "使用ビルドに欠落または重複")
    require({key: dict(values) for key, values in bins.items()} == result["productionLimit"],
            "倍率 1 の四分類が合成結果と異なる")
    for field in ("notReached", "preparationFailed", "mismatched"):
        term[field] = result["counts"][field]
    require(not result["failed"] and not result["notReached"], "失敗・未到達の部分がある")
    out = f._fresh_output(output)
    c16_result = subprocess.run([sys.executable, "-B", str(CHANGE / "k10/k10.05/verify_adoption.py"),
                                 str(out), "--registered", "--c16", *map(str, c16)], check=True)
    de = by_part["program-desugar-0000"].parent / "data/desugar/report.json"
    de_report = f._read(de)
    named = by_part["named-final-0000"]
    named_log = f._file(named.parent, f._read(named)["commandExits"][0]["artifact"]["path"])
    [observed] = re.findall(r"^named programs: (\d+) inputs, (\d+) definitions, (\d+) coverage entries agree$",
                            named_log.read_text(), re.MULTILINE)
    manifests = tree(merged, ["manifests"])
    require({row["path"] for row in manifests} == {f"manifests/{name}.json" for name in
            ("desugar", "coverage", "interval")}, "三区画の manifest が異なる")
    for manifest in manifests:
        require(f._read(merged / manifest["path"])["planSha256"] == sha, "manifest の計画が異なる")
    write(out / "stages.json", part_rows)
    write(out / "c16.json", c16_rows)
    write(out / "production.json", production)
    write(out / "above-production.json", above_rows)
    write(out / "summary.json", dict(
        planSha256=sha, parts=dict(planned=len(table), selected=len(counts), withBuilds=len(part_rows),
                    buildPairs=len(build_counts), usedBuildPairs=len(needed)),
        counts=result["counts"], terminal=dict(dict.fromkeys(("unknown", "exchangeIncomplete", "p1Violations",
                                                              "productionUnknown"), 0), **term),
        p1History=result["attemptP1Violations"], production=result["productionLimit"],
        aboveProductionInputs=len(above_rows), outsidePrograms=outside,
        externalReasonRows=dict(dict.fromkeys(("externaltype", "externalfunction"), 0), **external),
        c16=dict(exit=c16_result.returncode, rows=len(c16_rows)), manifests=manifests,
        nonTopRanges=dict(desugar=de_report["nonTopRanges"], surfaceBatchByPart=non_top),
        namedFinal=dict(zip(("inputs", "definitions", "coverage"), map(int, observed), strict=True)),
        s10Independent=dict(status="未照合")))
    require(not any(term[key] for key in ("unknown", "exchangeIncomplete", "p1Violations",
                                         "notReached", "preparationFailed", "mismatched")),
            f"全比較の終端に未完または不一致がある {dict(term)}")
    print("C16 と倍率 1 の再読を完了。S10 の独立な本体照合、超過の結合、O086 の根拠は別に埋める。")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="action", required=True)
    actions = ((passed, ("status",)), (pilot_ready, ("status",)),
               (old, ("plan", "result", "plan_sha", "results_sha")),
               (body_limits, ("plan", "bundle", "output")), (review, ("root", "plan")),
               (gate, ("root", "plan", "pack", "node")), (sources, ("plan", "m1", "intel", "mpg")),
               (summarize, ("merged", "output")))
    for fn, fields in actions:
        sub = subparsers.add_parser(fn.__name__)
        for field in fields:
            sub.add_argument(field, type=str if field in {"plan_sha", "results_sha", "node"} else Path)
        sub.set_defaults(run=fn, fields=fields)
    args = parser.parse_args()
    params = [getattr(args, field) for field in args.fields]
    return args.run(params[0], params[1:]) if args.action == "sources" else args.run(*params)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, KeyError, ValueError, TypeError, AssertionError) as error:
        sys.exit(f"K10.08 再読停止: {error}")
