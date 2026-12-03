#!/usr/bin/env python3
"""本体別上限の独立照合と S10 の局所採取。"""

import argparse
from collections import Counter
from copy import deepcopy
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
from time import monotonic

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
EXPECTED = HERE / "expected.json"
PREVIOUS = HERE.parent / "k10.12"
sys.path.insert(0, str(REPO / "scripts/check"))
import formal_plan as plan

# 通常の比較 CLI の子が使った文書・照会・応答を、書き換えずに保存する。
SHIM = runpy.run_path(str(PREVIOUS / "replay.py"))["SHIM"]
CAPTURE_ONLY = """#!/bin/sh
set -eu
cp "$1" "$2" "$3" "$CAPTURE"
printf 'surfaceCheck: capture only\\n' >&2
exit 2
"""
DOCUMENTS = ("corpus.json", "builtins.json", "stdlib.json")
DEFAULT = 100000


def need(condition, message):
    if not condition:
        raise ValueError(message)


def execute(argv, artifact, *, env=None, expected=0):
    start = monotonic()
    with artifact.open("wb") as out, artifact.with_suffix(".stderr").open("wb") as err:
        result = subprocess.run(argv, cwd=REPO, env=env, stdout=out, stderr=err, timeout=1200)
    plan._write(artifact.with_suffix(".command.json"), dict(
        argv=list(map(str, argv)), exit=result.returncode, seconds=monotonic() - start))
    need(result.returncode == expected, f"{artifact}: 終了 {result.returncode}、期待 {expected}")
    return plan._read(artifact)


def source_limit(source, value):
    return dict(value=value, source=source)


def check_rust(report, entry, spec):
    need(report["status"] == "ok" and report["diagnostics"] == [], "通常の Rust 検査が受理しなかった")
    proof = report["proofSteps"]
    need(proof["limit"] == source_limit("entryPackage", 17000), "通常報告の入口設定が異なる")
    package, = proof["packages"]
    need((package["alias"], package["package"], package["limit"]) ==
         ("Dep", "ProofLimitDep", spec["dependency"]), "通常報告の依存の所属または設定が異なる")
    fixed, = proof["functions"]
    location = fixed["location"]
    need(Path(location["file"]).resolve() == entry / "main.bnt"
         and location["start"] == dict(line=4, column=10, offset=51)
         and location["end"] == dict(line=4, column=15, offset=56)
         and fixed["limit"] == source_limit("function", 9000)
         and "alias" not in fixed and "package" not in fixed, "通常報告の属性の位置・値・所属が異なる")
    return {"root": proof["limit"], "package:Dep": package["limit"]}, fixed["limit"]


def body_index(item, spec, entry, rust_limits, artifact_root):
    expected = plan._unique(spec["bodies"], lambda row: (row["owner"], row["definition"]), "独立した本体の期待")
    impls = plan._unique(list(enumerate(item["impls"])), lambda x: x[1]["name"], "交換の実装")
    classes = plan._unique(item["classes"], lambda row: row["name"], "交換の型クラス")
    methods = [method["name"] for cls in classes.values() for method in cls["methods"]]
    need(len(set(methods)) == len(methods), "メソッド宣言の鍵が重複")
    supers, owners, bodies = {}, {}, {}
    independent = plan._reference(artifact_root.parent, artifact_root / "expected.json")
    fn_index = 0
    for definition in item["definitions"]:
        surface = definition["scope"]["inScope"]["surface"]
        owner, impl, method = (surface[field] for field in ("package", "implementation", "method"))
        value = surface["effectiveProofSteps"]
        attr = surface["header"]["proofSteps"]
        name, fn = definition["name"].rsplit(" (", 1)
        if impl is not None and method is None:
            need(impl in impls and impl not in supers and value is None and attr is None,
                 "上位辞書の単位の鍵・上限が異なる")
            supers[impl] = owner
        else:
            k = (owner, name)
            need(k in expected, f"所有者または本体が期待と異なる: {k}")
            row = expected.pop(k)
            selected = rust_limits[1] if attr is not None else rust_limits[0][owner]
            need(selected == source_limit(row["source"], row["value"])
                 and type(value) is int and value == row["value"]
                 and attr == (row["value"] if row["source"] == "function" else None),
                 f"元資料・通常報告と corpus の本体別上限が異なる: {k}")
            declaration = entry / row["file"]
            line = declaration.read_text(encoding="utf-8").splitlines()[row["line"] - 1]
            need(re.match(r"\s*(?:public )?function " + re.escape(name.rsplit(".", 1)[-1]) + r"\(", line),
                 f"宣言位置が異なる: {declaration}:{row['line']}")
            if impl is None:
                need(method is None and re.fullmatch(r"fn:[0-9]+\)", fn), f"関数の鍵が異なる: {name}")
                path = (0, fn_index, 1)
                fn_index += 1
            else:
                i, signature = impls[impl]
                decl, = classes[signature["cls"]]["methods"]
                target = signature["target"]["base"]["name"]
                need(name == f"Measure[{target}].measure" and decl["name"] == method
                     and decl["header"]["proofSteps"] is None and impl not in owners,
                     f"実装・宣言の対応が異なる: {name}")
                owners[impl] = owner
                path = (1, i, 1, methods.index(method))
            need(path not in bodies, f"本体の位置が重複: {path}")
            evidence = dict(definition=name, owner=owner, value=value, source=selected["source"],
                            expectedOwner=row["owner"], expectedValue=row["value"], expectedSource=row["source"],
                            declaration=plan._reference(artifact_root.parent, artifact_root / entry.name / row["file"]),
                            independentEvidence=independent, comparison="match")
            bodies[path] = dict(evidence=evidence, query=row["query"], declarationKey=fn[:-1])
    need(not expected, f"本体が欠落: {sorted(expected)}")
    need(owners == supers and owners.keys() == impls.keys(), "実装メソッドと上位辞書の所有者が異なる")
    return bodies, fn_index, len(impls)


def query_id(row):
    candidate = row["candidate"]
    need(isinstance(candidate, dict) and candidate.keys() == {"bindingMode", "closeValues", "operatorRelations"}
         and candidate["bindingMode"] in ("related", "ordinary") and type(candidate["closeValues"]) is bool
         and type(candidate["operatorRelations"]) is bool, "候補の形が S10 と異なる")
    need(plan._nat(row["index"]) and row["index"] <= 2**32 - 1, "照会番号が不正")
    return plan._query_identity(row)


def query_limits(row, catalog, multiplier):
    query_id(row)
    bodies, fn_count, impl_count = catalog
    path = row["path"]
    function_limits = [bodies[(0, i, 1)]["evidence"]["expectedValue"] for i in range(fn_count)]
    plan._check_query_limits([row], multiplier, (function_limits, impl_count), DEFAULT)
    prefix = tuple(path[:3 if path[0] == 0 else 4])
    p, c = row["productionLimit"], row["comparisonLimit"]
    if prefix in bodies:
        body = bodies[prefix]
        expected = body["evidence"]["expectedValue"]
        need((p, c) == (expected, expected * multiplier),
             f"元資料と照会上限が異なる: {body['evidence']['definition']} {(p, c)}")
        need(body["query"] != "none", f"照会のない本体に照会がある: {prefix}")
    else:
        bound = fn_count if path[0] == 0 else impl_count
        need(path[1] >= bound and ((p, c) == (40960, 40960)
             or (path[0] == 1 and (p, c) == (DEFAULT, DEFAULT * multiplier))),
             f"利用者本体の照会欠落または標準の上限が不正: {path}")
    return prefix


def exchange_limits(exchange, issued, observed_reports, catalog, multiplier):
    entry = exchange["basis"]["entry"]
    need(exchange["basis"]["proofMultiplier"] == multiplier, "報告の比較倍率が異なる")
    limits, replies, reason_notes = [], {}, []
    seen, without_query, observed, represented = set(), [], {}, set()
    for report in observed_reports:
        need(report["basis"] == exchange["basis"], "ラウンドの比較条件が異なる")
        for observation in report["observations"]:
            if "query" in observation:
                q = observation["query"]
                prefix = query_limits(q, catalog, multiplier)
                need(plan._nat(q["priority"]), "観測した照会の priority が不正")
                # 同じ照会が初回と終端の双方で観測される。内容が異なる行はまとめない。
                observed[plan._canonical(q)] = q
                if observation["obligation"] == "required":
                    seen.add(prefix)
            else:
                without_query.append(observation)
    for round_, query, response in issued:
        query_limits(query, catalog, multiplier)
        need(plan._nat(query["priority"]), "照会の priority が欠落または不正")
        k = (round_, query_id(query), plan._query_context(query))
        need(k not in replies, "発行した照会が重複")
        if response is not None:
            need(query_id(response) == query_id(query), "応答器の応答の候補が異なる")
        replies[k] = query, response

    def occurrence(row):
        q = row["query"]
        need(query_id(row) == query_id(q), "応答と照会の候補が異なる")
        return row["round"], query_id(q), plan._query_context(q)

    if exchange["stage"] == "collected" and "responses" not in exchange:
        # 外部応答を要さずに終了した単独入口には応答の三つの表自体がない。
        need(not replies, "照会だけを発行した比較を完了とは扱わない")
        above, responses = {}, {}
    else:
        above = plan._unique(exchange["aboveProductionLimit"], occurrence, "製品上限を超えた応答")
        responses = plan._unique(exchange["responses"], occurrence, "終端応答")
    actual_above = set()
    for k, answer in responses.items():
        q = answer["query"]
        represented.add(plan._canonical(q))
        query_limits(q, catalog, multiplier)
        used = answer["usedOperations"]
        need(used is None or (plan._nat(used) and used <= q["comparisonLimit"]), "終端の使用数が比較上限外")
        over = None if used is None else used > q["productionLimit"]
        if over:
            actual_above.add(k)
            need(k in above and above[k]["query"] == q and above[k]["usedOperations"] == used,
                 "製品上限の超過一覧が終端応答と異なる")
        if k in replies:
            query, response = replies.pop(k)
            need(q == query, "発行と終端の照会が異なる")
            need(response is not None and response["usedOperations"] == used, "応答器と Lean の操作数が異なる")
            status = answer["status"]
            expected_statuses = ({"used", "unused", "undetermined", "rejectedCertificate"}
                                 if response["status"] == "proved" else {response["status"]})
            need(status in expected_statuses, "応答器と Lean の応答の状態が対応しない")
            priority = query["priority"]
        else:
            priority = None
            reason_notes.append(dict(round=k[0], path=q["path"], index=q["index"], candidate=q["candidate"],
                                     reason="終端応答に対応する発行時の照会なし"))
        limits.append(dict(entry=entry, path=q["path"], index=q["index"], candidate=q["candidate"],
                           priority=priority, productionLimit=q["productionLimit"],
                           comparisonLimit=q["comparisonLimit"], aboveProductionLimit=over, usedOperations=used,
                           responseStatus=answer["status"]))
    need(above.keys() == actual_above, "終端応答に対応しない超過行がある")
    need(not replies, "発行した照会に対応する終端応答がない")
    for k, q in observed.items():
        if k not in represented:
            # 内部判定等で応答器へ送らない観測には操作数・採用状態を補わない。
            limits.append(dict(entry=entry, path=q["path"], index=q["index"], candidate=q["candidate"],
                               priority=q["priority"], productionLimit=q["productionLimit"],
                               comparisonLimit=q["comparisonLimit"], aboveProductionLimit=None,
                               usedOperations=None, responseStatus=None))
    counts = Counter(row["responseStatus"] for row in limits if row["aboveProductionLimit"] is True)
    return limits, seen, dict(terminalOnly=reason_notes, withoutQuery=without_query,
                              aboveProductionLimitCount=len(actual_above), aboveProductionLimitByStatus=counts)


def original_rounds(report):
    for row in report["proof"]["rounds"]:
        queries = row["queries"]
        answers = plan._unique(row["responseSummaries"], query_id, "応答器の応答")
        need(row["queryCount"] == row["responseCount"] == len(queries) == len(answers),
             "CLI の照会と応答の件数が異なる")
        for q in queries:
            yield row["round"], q, answers.pop(query_id(q))
        need(not answers, "応答器の余分な応答")


def batch_rounds(root, run):
    for row in run["rounds"]:
        if row["queries"] is None:
            need(row["round"] == 0 and row["responses"] is None, "一括のラウンドの参照が欠落")
        else:
            qdoc = plan._read(root / row["queries"]["path"])
            response = plan._read(root / row["responses"]["path"])
            answers = plan._unique(response["responses"], query_id, "一括の応答")
            for q in qdoc["queryRows"]:
                yield row["round"], q, answers.pop(query_id(q))
            need(not answers, "一括の余分な応答")


def present_bodies(report, exchanges, catalog):
    # 問い合わせとは独立に、全利用者本体が検査対象であることを確認する。
    if report is not None:
        keys = [row["key"]["definition"] for row in report["scopeRuns"]]
        for prefix, body in catalog[0].items():
            need(keys.count(body["declarationKey"]) == 1, f"Lean の本体が欠落または重複: {prefix}")
    seen = [tuple(row["path"]) for e in exchanges if "selectedBodies" in e for row in e["selectedBodies"]]
    if report is None or any(e["stage"] == "rechecked" for e in exchanges):
        for prefix in catalog[0]:
            need(seen.count(prefix) == 1, f"Lean の選択した本体が欠落または重複: {prefix}")


def required_queries(seen, catalog):
    wanted = {prefix for prefix, body in catalog[0].items() if body["query"] == "required"}
    need(wanted <= seen, f"必須の照会が欠落: {sorted(wanted - seen)}")


def verify_case_inputs(args, spec, shim):
    entry = (HERE / spec["path"]).resolve()
    directory = args.output / spec["name"]
    directory.mkdir()
    capture = directory / "exchange"
    capture.mkdir()
    original = entry.relative_to(REPO)
    rust = execute([args.rust, "check", "--report=json", original], directory / "check.json")
    rust_limits = check_rust(rust, entry, spec)
    sources = sorted(entry.rglob("*.bnt"))
    for source in sources:
        destination = directory / entry.name / source.relative_to(entry)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(source.read_bytes())
    plan._write(directory / "fixtures.json", [
        plan._reference(directory, directory / entry.name / source.relative_to(entry)) for source in sources])
    (directory / "expected.json").write_bytes(EXPECTED.read_bytes())
    env = dict(os.environ, CAPTURE=str(capture))
    if not args.rust_only:
        env["SURFACE_CHECK"] = str(args.lean / "surfaceCheck")
    cli = execute([args.rust, "formal-check", original, "--lean-bin", shim], directory / "formal-check.json",
                  env=env, expected=1 if args.rust_only else 0)
    files = [capture / name for name in DOCUMENTS]
    corpus = plan._read(files[0])
    need(corpus["version"] == 20, "corpus の版が異なる")
    item, = corpus["inputs"]
    need(item["name"] == (original / "main.bnt").as_posix() and item["group"] == "formal-check"
         and item["excluded"] == [], "ディレクトリ指定の交換鍵または対象が異なる")
    catalog = body_index(item, spec, entry, rust_limits, directory)
    return directory, entry, files, catalog, cli, item, rust_limits


def positive_result(report, catalog, capture):
    need(report["rust"]["status"] == report["lean"]["status"] == "accepted", "実 CLI の比較が受理しなかった")
    need(report["proof"]["steps"] == DEFAULT and report["proof"]["multiplier"] == 10,
         "比較 CLI の全体の補助値が異なる")
    raw = report["lean"]["detail"]
    round_ = len(report["proof"]["rounds"])
    ordered = [plan._read(capture / f"report-{i}.json") for i in range(round_ + 1)]
    need(raw == ordered[-1] and raw["result"] == {"ok": True}, "CLI と Lean の終端の受理が異なる")
    exchange = raw["proofExchange"]
    need(exchange["stage"] == ("rechecked" if round_ else "collected") and exchange["reason"] is None,
         "比較 CLI の交換が完了しなかった")
    need(no_rejections(exchange) == 0, "比較 CLI が上限で停止または証明書を拒否した")
    limits, seen, notes = exchange_limits(exchange, original_rounds(report),
                                          [r["proofExchange"] for r in ordered], catalog, 10)
    required_queries(seen, catalog)
    present_bodies(raw, [exchange], catalog)
    return limits, notes


def no_rejections(exchange):
    if exchange["stage"] == "collected" and "responses" not in exchange:
        need("rejectedCertificates" not in exchange and "comparisonLimitExceeded" not in exchange,
             "収集だけの報告に再検査の欄がある")
        return 0
    return len(exchange["rejectedCertificates"]) + len(exchange["comparisonLimitExceeded"])


def batch_result(args, directory, key, files, catalog, config):
    children = []
    runs, _, batch, failure = plan._proof_cycle(directory / "batch", key, files, config,
                                                args.lean / "surfaceCheckAll", args.solver, children, batch=True)
    plan._write(directory / "batch-commands.json", children)
    plan._write(directory / "batch-runs.json", runs)
    need(failure is None and batch["fullyCheckedInputs"] == 1 and batch["counts"]["mismatched"] == 0,
         f"一括入口が受理しなかった: {failure}")
    terminal_ref, = {run["final"]["path"] for run in runs}
    final = directory / terminal_ref
    reports = [plan._proof_reports(plan._read(directory / "batch" / f"report-{i}.json"), key, True)
               for i in range(int(final.stem.removeprefix("report-")) + 1)]
    exchanges = plan._proof_reports(batch, key, True)
    need(reports and reports[-1] == exchanges, "一括入口の終端報告が一致しない")
    indexed = plan._unique(runs, lambda run: plan._canonical(run["entry"]), "一括の入口")
    need(indexed.keys() == exchanges.keys(), "一括のラウンドと終端の入口が異なる")
    all_limits, all_seen, notes = [], set(), []
    for tag, exchange in exchanges.items():
        run = indexed[tag]
        need(run["assessment"]["status"] == "complete" and no_rejections(exchange) == 0
             and run["assessment"]["rejectedCertificates"] == run["assessment"]["comparisonLimitExceeded"] == 0,
             f"一括入口で上限停止または証明書を拒否: {tag}")
        limits, seen, detail = exchange_limits(exchange, batch_rounds(directory, run),
                                               [r[tag] for r in reports], catalog, 10)
        all_limits.extend(limits)
        all_seen.update(seen)
        notes.append(dict(entry=run["entry"], **detail))
    required_queries(all_seen, catalog)
    present_bodies(None, exchanges.values(), catalog)
    return all_limits, notes, final


def production_result(args, directory, key, files, catalog, config):
    children = []
    plan._execute(directory, key, [args.lean / "surfaceCheck", *files, key["group"], key["input"],
                                  directory / "production.json", "--proof-steps", str(DEFAULT)], 60, children)
    plan._write(directory / "production-commands.json", children)
    child, = children
    accepted = plan._production_result(directory, directory, key, files, config, child)
    present_bodies(plan._read(directory / "production.json"), [], catalog)
    return accepted


def s10(args, directory, entry, key, catalog, condition, terminal, limits, status, ok, production,
        count, *, complete=True, notes=()):
    reason = "旧版の採否は採取対象外"
    if notes:
        reason += "。 " + "。 ".join(notes)
    return dict(key=dict(key, kind="program", name=None), condition=condition,
                fixtureSha256=plan.digest(directory / "fixtures.json"),
                entry=dict(requested=entry.relative_to(REPO).as_posix(), form="project",
                           root=entry.relative_to(REPO).as_posix()),
                bodyLimits=[body["evidence"] for body in catalog[0].values()],
                beforeHead=None, afterHead=args.head, before=None,
                after=dict(exit=0, status="accepted", code=None, location=None,
                           artifact=plan._reference(args.output, directory / "check.json")),
                lean=dict(status=status, resultOk=ok, productionResultOk=production,
                          proofStatus="complete" if complete else "incomplete", rejectedCertificates=count,
                          terminalArtifact=plan._reference(args.output, terminal), limits=limits),
                classification="currentOnly" if complete else "notComparable", reason=reason)


def negative(args, directory, key, files, cli, catalog, witness, condition):
    """成功時の実文書と照会を保ったまま、応答の一部だけを差し替える。"""
    capture = directory / "exchange"
    output = directory / condition
    output.mkdir()
    last_round = len(cli["proof"]["rounds"])
    index = plan._read(capture / f"answer-index-{last_round}.json")
    run, = index["runs"]
    overwritten = set()
    issued = []
    for row in run["rounds"]:
        round_ = row["round"]
        query_path = capture / row["queries"]["path"]
        response_path = capture / row["responses"]["path"]
        plan._artifact(capture, row["queries"])
        plan._artifact(capture, row["responses"])
        qdoc = plan._read(query_path)
        answer = plan._read(response_path)
        queries = plan._unique(qdoc["queryRows"], query_id, "負例の照会")
        changed = []
        for r in answer["responses"]:
            ident = query_id(r)
            q = queries.pop(ident)
            if ((r["path"], r["index"]) == (witness["path"], witness["index"])
                    and (condition == "comparison-stop" or ident == query_id(witness))):
                if condition == "comparison-stop":
                    r.update(status="stopped", reason="comparisonStepsExhausted",
                             usedOperations=q["comparisonLimit"], certificate=None, actions=[])
                else:
                    need(r["status"] == "proved" and r["usedOperations"] > 0 and r["actions"],
                         "操作数を壊す対象に有効な証明書がない")
                    r["usedOperations"] -= 1
                overwritten.add((round_, ident))
                changed.append(ident)
            issued.append((round_, q, r))
        need(not queries, "負例の応答が一部欠落")
        # 索引とハッシュの照合は通し、証明書と比較上限の検査で失敗することを確かめる。
        for kind, src in (("queries", query_path), ("responses", response_path)):
            dest = output / row[kind]["path"]
            dest.parent.mkdir(parents=True, exist_ok=True)
            if kind == "responses" and changed:
                plan._write(dest, answer)
            else:
                dest.write_bytes(src.read_bytes())
            row[kind] = plan._reference(output, dest)
    need(overwritten, "負例の応答を差し替えられなかった")
    if condition == "certificate-rejected":
        need(len(overwritten) == 1, "証明書の負例の対象は一件でなければならない")
    answer_index = output / "answers.json"
    plan._write(answer_index, index)
    terminal = output / "report.json"
    raw = execute([args.lean / "surfaceCheck", *files, key["group"], key["input"], terminal,
                   "--read-answers", answer_index, "--write-queries", output / "pending",
                   "--write-certificates", output / "certificates", "--proof-multiplier", "10",
                   "--proof-steps", str(DEFAULT)], output / "stdout.json", expected=1)
    need(raw == plan._read(terminal) and (raw["group"], raw["input"]) == (key["group"], key["input"]),
         "負例の元報告または照合対象が異なる")
    exchange = raw["proofExchange"]
    need(exchange["basis"] == run["basis"] and exchange["stage"] == "failed"
         and exchange["nextRound"] is None, "負例が準備拒否になったか、再検査で停止しなかった")
    rejected = exchange["rejectedCertificates"]
    exceeded = exchange["comparisonLimitExceeded"]
    if condition == "comparison-stop":
        need(exchange["reason"] == "comparisonStepsExhausted" and rejected == [] and raw["result"]["ok"] is False
             and {(r["round"], query_id(r)) for r in exceeded} == overwritten,
             "比較上限の正規の停止と一致しない")
        need(all(r["status"] == "stopped" and r["usedOperations"] == r["query"]["comparisonLimit"]
                 for r in exceeded), "比較上限の停止でない応答がある")
        status = "unknown"
    else:
        need(exchange["reason"] == "rejectedCertificates" and exceeded == []
             and {(r["round"], query_id(r)) for r in rejected} == overwritten
             and len(rejected) == 1 and rejected[0]["reason"] == "usedOperations does not match the action count",
             "指定した証明書の再検査以外で拒否された")
        status = plan._strict_result_status(raw["result"])
        if status == "accepted":
            # 型の判定自体が真でも証明交換が不完了なので S10 の比較受理にはしない。
            status = "unknown"
    limits, _, notes = exchange_limits(exchange, issued, [exchange], catalog, 10)
    plan._write(output / "limits-summary.json", dict(notes, resultOk=raw["result"]["ok"],
                rejectedCertificates=len(rejected), comparisonLimitExceeded=len(exceeded)))
    return s10(args, directory, (REPO / key["input"]).parent, key, catalog, condition, terminal, limits, status,
               raw["result"]["ok"], None, len(rejected), complete=False, notes=(exchange["reason"], *missing_priorities(notes["terminalOnly"])))


def rejects(message, check):
    try:
        check()
    except ValueError as error:
        need(message in str(error), f"意図と異なる理由で失敗: {error}")
    else:
        raise ValueError(f"変異を見逃した: {message}")


def self_test(directory, entry, item, spec, catalog, rust_limits):
    old = PREVIOUS / "evidence" / "project"
    report = plan._read(old / "formal-check.json")
    old_fields = runpy.run_path(str(PREVIOUS / "replay.py"))
    limits = plan._read(old / "limits.json")
    project = old_fields["PROJECT"]
    old_bodies = {
        tuple(row["path"]): dict(query="required" if row["hasQuery"] else "none",
                                evidence=dict(expectedValue=row["value"], value=row["value"], definition=row["name"]))
        for row in limits["bodies"]
    }
    need(len(old_bodies) == len(old_fields["EXPECTED"][project]), "再生に使う既存の本体数が異なる")
    exchange = report["lean"]["detail"]["proofExchange"]
    local, _, notes = exchange_limits(exchange, original_rounds(report), [exchange], (old_bodies, 3, 2), 10)
    need(notes["aboveProductionLimitCount"] == 8 and
         {"used", "unused"} <= {row["responseStatus"] for row in local if row["aboveProductionLimit"] is True},
         "先行報告で採用・未使用の超過と符号を再生できない")
    terminal_only, _, notes = exchange_limits(exchange, [], [exchange], (old_bodies, 3, 2), 10)
    need(len(notes["terminalOnly"]) == len(exchange["responses"])
         and sum(row["priority"] is None for row in terminal_only) == len(notes["terminalOnly"]),
         "発行時の照会がない候補の記録を確認できない")

    # 三者が同じ誤値を申告する資料を作り、元資料と通常報告だけを正のままにして照合する。
    bad = deepcopy(item)
    fixed, = [d for d in bad["definitions"] if d["name"].startswith("fixed (")]
    surface = fixed["scope"]["inScope"]["surface"]
    surface["effectiveProofSteps"] = surface["header"]["proofSteps"] = DEFAULT
    q = deepcopy(report["proof"]["rounds"][0]["queries"][0])
    fixed_prefix, = [path for path, b in catalog[0].items() if b["evidence"]["definition"] == "fixed"]
    q.update(path=[*fixed_prefix, 0], productionLimit=DEFAULT, comparisonLimit=DEFAULT * 10)
    occurrence = {field: q[field] for field in ("path", "index", "candidate")}
    reply = dict(occurrence, status="proved", usedOperations=1, reason=None)
    terminal = dict(basis=exchange["basis"], observations=[dict(query=q, obligation="required")],
                    stage="rechecked", aboveProductionLimit=[],
                    responses=[dict(occurrence, round=1, query=q, status="used", usedOperations=1)])
    plan._write(directory / "mutations-common-limit.json", dict(corpus=bad, query=q, answer=reply, lean=terminal))
    rejects("元資料・通常報告と corpus の本体別上限が異なる",
            lambda: body_index(bad, spec, entry, rust_limits, directory))
    rejects("query production limit differs from selected function",
            lambda: exchange_limits(terminal, [(1, q, reply)], [terminal], catalog, 10))

    if spec["name"] == "settings-methods":
        swapped = deepcopy(item)
        surfaces = [d["scope"]["inScope"]["surface"] for d in swapped["definitions"]
                    if d["scope"]["inScope"]["surface"]["method"] is not None]
        root, dep = surfaces
        root["package"], dep["package"] = dep["package"], root["package"]
        plan._write(directory / "mutation-owner.json", swapped)
        rejects("所有者または本体が期待と異なる",
                lambda: body_index(swapped, spec, entry, rust_limits, directory))
        missing = dict(item, definitions=[d for d in item["definitions"] if not d["name"].startswith("noQuery (")])
        need(len(missing["definitions"]) == len(item["definitions"]) - 1, "欠落の変異が一件でない")
        plan._write(directory / "mutation-no-query-body.json", missing)
        rejects("本体が欠落: [('root', 'noQuery')]",
                lambda: body_index(missing, spec, entry, rust_limits, directory))


def missing_priorities(rows):
    return (f"発行時の照会がない終端応答 {len(rows)} 件の priority は null",) if rows else ()


def replay(args, spec, shim, config):
    directory, entry, files, catalog, cli, item, rust_limits = verify_case_inputs(args, spec, shim)
    if args.rust_only:
        need(cli["rust"]["status"] == "accepted" and cli["lean"]["status"] == "preparationFailed"
             and "capture only" in cli["lean"]["reason"], "採取だけをする子の終了が異なる")
        self_test(directory, entry, item, spec, catalog, rust_limits)
        return []
    key = dict(group=item["group"], input=item["name"])
    limits, notes = positive_result(cli, catalog, files[0].parent)
    batch_limits, batch_notes, batch_terminal = batch_result(args, directory, key, files, catalog, config)
    production = production_result(args, directory, key, files, catalog, config)
    plan._write(directory / "limits-summary.json", dict(original=dict(notes, resultOk=True, rejectedCertificates=0),
                batch=dict(entries=batch_notes, resultOk=True, rejectedCertificates=0), productionResultOk=production))
    rows = []
    for condition, terminal, observed, terminal_only in (
        ("original-multiplier-10", directory / "formal-check.json", limits, notes["terminalOnly"]),
        ("batch-multiplier-10", batch_terminal, batch_limits,
         [missing for detail in batch_notes for missing in detail["terminalOnly"]]),
    ):
        rows.append(s10(args, directory, entry, key, catalog, condition, terminal, observed,
                        "accepted", True, production, 0, notes=missing_priorities(terminal_only)))
    if spec["name"] == "settings-methods":
        over = [row for row in limits if row["aboveProductionLimit"] is True]
        for observed, label in ((over, "単独"), ([row for row in batch_limits if row["aboveProductionLimit"] is True], "一括")):
            need({"used", "unused"} <= {row["responseStatus"] for row in observed}, f"{label}で超過応答の採用・未使用が揃わない")
        used_method = [row for row in over if row["responseStatus"] == "used" and row["path"][0] == 1
                       and tuple(row["path"][:4]) in catalog[0]]
        need(used_method, "実装メソッドの採用された超過応答がない")
        for condition in ("comparison-stop", "certificate-rejected"):
            rows.append(negative(args, directory, key, files, cli, catalog, used_method[0], condition))
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-only", action="store_true")
    for flag in ("rust", "lean", "solver", "output"):
        parser.add_argument(f"--{flag}", type=Path, required=flag in ("rust", "output"))
    parser.add_argument("--head")
    args = parser.parse_args()
    args.output = args.output.resolve()
    args.rust = args.rust.resolve(strict=True)
    tools = {"rust": args.rust}
    if not args.rust_only:
        need(args.lean is not None and args.solver is not None and isinstance(args.head, str)
             and re.fullmatch(r"[0-9a-f]{40}", args.head), "実入口には --lean、--solver、完全な --head が必要")
        args.lean = args.lean.resolve(strict=True)
        args.solver = args.solver.resolve(strict=True)
        tools.update(solver=args.solver, single=args.lean / "surfaceCheck", batch=args.lean / "surfaceCheckAll")
    args.output.mkdir()
    versions = {name: dict(file=path.name, bytes=path.stat().st_size, sha256=plan.digest(path))
                for name, path in tools.items()}
    plan._write(args.output / "executables.json", dict(head=args.head, tools=versions))
    execute([args.rust, "--version=json"], args.output / "rust-version.json")
    shim = args.output / "capture-surface-check"
    shim.write_text(CAPTURE_ONLY if args.rust_only else SHIM, encoding="utf-8")
    shim.chmod(0o700)
    config = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=DEFAULT),
                  timeoutSeconds=plan._TIMEOUTS, proofExchange=dict(maxRounds=2, proofMultiplier=10))
    cases = plan._read(EXPECTED)
    need([spec["name"] for spec in cases] == ["settings-entry", "settings-methods"], "設定対照の一覧が異なる")
    result = []
    for spec in cases:
        result.extend(replay(args, spec, shim, config))
    if not args.rust_only:
        keys = plan._unique(result, lambda row: (plan._canonical(row["key"]), row["condition"]), "S10")
        need(len(keys) == 6, "S10 の実入口の行が欠落")
        (args.output / "p1-acceptance.jsonl").write_text(
            "".join(json.dumps(row, ensure_ascii=False) + "\n" for row in result), encoding="utf-8")


if __name__ == "__main__":
    main()
