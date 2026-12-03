#!/usr/bin/env python3
"""元の集約欄を保ち、宣言の位置・本体別の上限・旧新の対応を加える。"""

import argparse
from collections import defaultdict
import csv
import json
import runpy
import sys
from pathlib import Path

from replay import (ARCHIVE, DOCS, HERE, LIMITS, OLD, REPO, audit_inputs, bodies, case_id, check_rust,
                    index_bodies, read, require, source_for, write)

OLD_READER = runpy.run_path(str(OLD / "summarize.py"))
collect, cell, at = (OLD_READER[k] for k in ("collect", "cell", "at"))
NA, MISSING, ACCEPTED = (OLD_READER[k] for k in ("NA", "MISSING", "ACCEPTED"))
FIELDS = (*OLD_READER["FIELDS"], "body", "expectedProductionLimit", "expectedComparisonLimit")


def diagnostic_keys(report, source):
    result = []
    for diag in report["diagnostics"]:
        location = diag["primary"]
        require((REPO / location["file"]).resolve() == source, "診断のファイルが元資料と違う")
        result.append((diag["code"], location["start"], location["end"]))
    return result


def query_body(query, catalog):
    path = query["path"]
    require(isinstance(path, list) and len(path) >= 4
            and all(type(n) is int and 0 <= n <= 2**32 - 1 for n in path), f"照会のパスが不正: {path}")
    body = catalog[tuple(path[:3])]
    require((query["productionLimit"], query["comparisonLimit"]) == (body["value"], body["value"] * 10),
            f"照会の本体別上限が異なる: {body['symbol']} {path}: "
            f"{(query['productionLimit'], query['comparisonLimit'])} / {(body['value'], body['value'] * 10)}")
    return body


def observe_queries(formal, catalog=None):
    rounds = formal["proof"]["rounds"]
    exchange = formal["lean"]["detail"]["proofExchange"]
    require(formal["proof"]["multiplier"] == 10, "比較倍率が異なる")
    records = []
    for block in rounds:
        records.extend(("issued", block["round"], q) for q in block["queries"])
    for row in exchange["observations"]:
        if "query" in row:
            records.append(("observation", exchange["round"], row["query"]))
    if exchange["stage"] in ("rechecked", "failed"):
        for label in ("responses", "aboveProductionLimit", "comparisonLimitExceeded"):
            for row in exchange[label]:
                records.append((label, row["round"], row["query"]))
    for label, number, q in records:
        if catalog is not None:
            query_body(q, catalog)
        require(OLD_READER["key_for"](q) is not None, f"照会の鍵が不正: {label} {number}")
    return records


def query_contexts(records):
    keys = defaultdict(list)
    for kind, number, q in records:
        if kind in ("issued", "observation"):
            tag = "query" if kind == "issued" else "lean-observation"
            key = (tag, number, OLD_READER["key_for"](q))
            keys[key].append({f: q[f] for f in ("premises", "goal", "sorts", "dependsOn", "priority")})
    return keys


def old_new_queries(old_rows, rows, old_bodies, catalog, old_records, records):
    """入力・元宣言・ラウンド・候補を結び、片側だけの行も残す。"""
    def combine(items, symbols):
        result = defaultdict(list)
        for q in items:
            path = q["path"]
            if isinstance(path, list) and tuple(path[:3]) in symbols:
                owner = symbols[tuple(path[:3])]
                key = (owner["symbol"], q["kind"], q["round"], tuple(path[3:]),
                       q["index"], json.dumps(q["candidate"], sort_keys=True))
            elif q["kind"] == "lean-observation" and path == MISSING:
                key = ("照会なしの内部観測",)
            else:
                key = ("対応不能",)
            result[key].append(q)
        return result

    before, after = combine(old_rows, old_bodies), combine(rows, catalog)
    prior_ctx, current_ctx = query_contexts(old_records), query_contexts(records)
    fields = ("productionLimit", "comparisonLimit", "usedOperations", "response.status", "response.reason",
              "lean.response.status", "lean.response.reason", "lean.observation.status", "lean.observation.reason")
    result = []
    for key in sorted(before.keys() | after.keys(), key=repr):
        a, b = before[key], after[key]
        if key == ("照会なしの内部観測",):
            status = "observation-without-query"
        elif key == ("対応不能",) or len(a) > 1 or len(b) > 1:
            status = "unresolved"
        elif not a:
            status = "added"
        elif not b:
            status = "removed"
        else:
            a_key = (a[0]["kind"], a[0]["round"], OLD_READER["key_for"](a[0]))
            b_key = (b[0]["kind"], b[0]["round"], OLD_READER["key_for"](b[0]))
            identical = (prior_ctx[a_key] == current_ctx[b_key]
                         and all(at(a[0], f) == at(b[0], f) for f in fields))
            status = "same" if identical else "changed"
        owner = {"before": None, "after": None}
        for kind, candidates, symbols in (("before", a, old_bodies), ("after", b, catalog)):
            if len(candidates) == 1 and isinstance(candidates[0]["path"], list):
                owner[kind] = symbols.get(tuple(candidates[0]["path"][:3]))
        result.append(dict(key=key, status=status, declarations=owner, before=a, after=b))
    return result


def leaf_keys(records):
    return {json.dumps([q[f] for f in ("path", "index", "premises", "goal", "sorts")], sort_keys=True)
            for kind, _, q in records if kind == "issued"}


def zero_or_unissued(row, field):
    if row[field] == 0:
        return True
    return row[field] == MISSING and (
        row["proofExchange.stage"] == "collected" or row["rust.verdict"] == "rejected"
    )


def stage2_review(dest, case, row, formal, catalog):
    from binding_proof import acceptance, plan, reported_answers

    prior = HERE / "evidence/remote/retry" / case_id(case)
    before, _ = collect(prior.parents[2], case)
    old = read(prior / "report.json")
    source = source_for(case)
    require(diagnostic_keys(read(dest / "rust.json"), source) == diagnostic_keys(read(prior / "rust.json"), source)
            and all(row[k] == before[k] for k in ("rust.exit", "rust.termination", "rust.verdict",
                                                 "formal.termination", "formal.rust.status")),
            "第1段と Rust の採否・診断・主位置または起動状態が異なる")
    require(list(catalog.values()) == read(prior / "body-limits.json")["bodies"],
            "第1段と利用者本体の上限または位置が異なる")
    require(formal["proof"]["multiplier"] == old["proof"]["multiplier"], "比較倍率が変化")

    if case["shape"] == "bind-slot" and case["budget"] in ("9000", "default"):
        require(before["proofExchange.reason"] == "no progress: no new or changed pending query"
                and (row["formal.exit"], row["lean.status"]) == (0, "accepted"),
                "既知の no progress が解消していない")
        raw = formal["lean"]["detail"]
        exchange = raw["proofExchange"]
        require(exchange["comparisonLimitExceeded"] == exchange["rejectedCertificates"] == [],
                "比較上限での停止または証明書の拒否")
        path, = [path for path, body in catalog.items() if body["symbol"] == "probe"]
        answered = {}
        for block in formal["proof"]["rounds"]:
            number = block["round"]
            issued = read(dest / f"report-{number - 1}.json")["proofExchange"]["observations"]
            answers = plan._unique(block["responseSummaries"], plan._query_identity, "応答")
            for query in block["queries"]:
                key = plan._query_identity(query)
                observations = [o for o in issued if o.get("query") == query]
                require(observations and (number, key) not in answered, "照会の観測の欠落または重複")
                answered[(number, key)] = (query, answers.pop(key),
                                           any(o["obligation"] == "required" for o in observations))
            require(not answers, "照会と結べない応答")
        leaves = reported_answers(exchange, answered, list(path))
        write(dest / "leaf-observations.json", leaves)
        acceptance(raw, exchange, leaves, row["formal.exit"], len(formal["proof"]["rounds"]), list(path), True)
        return "必須の葉に y = 1 があり、証明書を採用して受理"

    require(all(row[k] == before[k] for k in ("formal.exit", "lean.status", "lean.reason", "result.ok",
                                             "result.error", "proofExchange.stage", "proofExchange.reason",
                                             "comparisonLimitExceeded", "aboveProductionLimit"))
            and zero_or_unissued(row, "rejectedCertificates"),
            "第1段と採否・主位置・終了・上限での停止のいずれかが異なる")
    if case["shape"] == "list" and case["budget"] in ("1", "10"):
        require(row["comparisonLimitExceeded"] == 2 and row["aboveProductionLimit"] == 2
                and row["lean.status"] == "accepted" and row["formal.exit"] == 0,
                "リストの比較上限による停止の件数が異なる")
        row["observation"] = "comparison-stopped"
        return "比較上限での停止（一致に数えない）"
    require(zero_or_unissued(row, "comparisonLimitExceeded")
            and row["observation"] in (*ACCEPTED, "rust-rejected"), "想定しない停止")
    return "第1段と採否・診断・主位置・本体上限が同じ"


def summarize(out, cases, *, rust_only, stage2=False):
    old_cases = OLD_READER["read_cases"](ARCHIVE / "entry/cases.tsv")
    original = {case_id(c): c for c in old_cases}
    all_ok = True
    deltas = []
    with (out / ("rust-summary.tsv" if rust_only else "summary.tsv")).open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, quotechar=None)
        writer.writerow(FIELDS)
        for case in cases:
            cid = case_id(case)
            dest = out / cid
            old_case = original[cid]
            old_dir = ARCHIVE / "entry" / cid
            old_row, old_queries = collect(ARCHIVE / "entry", old_case)
            row, queries = collect(out, case)
            p, c = LIMITS[case["budget"]]
            row.update(expectedProductionLimit=p, expectedComparisonLimit=c)
            issues = []
            catalog = {}
            details = []
            records = []
            old_exp, old_bodies = {}, {}
            formal = None
            try:
                source = source_for(case)
                is_project = case["entry"] == "project"
                entry_limit, exp = bodies(source, p, is_project)
                shape = case["shape"]
                expected_names = ("one", "needOnes", "probe", "main") if shape == "list" else ("need", "probe", "main")
                require(tuple(exp) == expected_names, f"元資料の関数宣言と違う: {tuple(exp)}")
                old_source = source_for(old_case)
                _, old_exp = bodies(old_source, p, is_project)
                old_bodies = {(0, i, 1): val for i, val in enumerate(old_exp.values())}
                rust = read(dest / "rust.json")
                old_rust = read(old_dir / "rust.json")
                formal = read(dest / "report.json")
                check_rust(rust, entry_limit, exp)
                verdict = row["rust.verdict"]
                require(verdict in ("accepted", "rejected") and row["formal.rust.status"] == verdict,
                        "二入口の Rust の採否を確定できない")
                diag = diagnostic_keys(rust, source)
                old_diag = diagnostic_keys(old_rust, old_source)
                if shape == "list":
                    require([d[0] for d in old_diag] == ["E0416"] and verdict == "accepted" and diag == [],
                            "修正したリストの Rust の採否・診断が期待と違う")
                else:
                    require(verdict == old_row["rust.verdict"] and diag == old_diag, "旧入力の Rust の採否・符号・主位置が変化")
                row["body"] = exp["probe"]
                if verdict == "accepted":
                    require(all((dest / name).is_file() for name in DOCS), "Rust が受理したが corpus 三文書が欠落")
                    _, catalog, extras = index_bodies(dest, exp, case["input"])
                    require(not extras, "再試行には生成アクセサを含めない")
                    require(tuple(b["symbol"] for b in catalog.values()) == expected_names, "本体の順が旧入口と違う")
                    if rust_only:
                        require(row["formal.exit"] == 1 and row["formal.termination"] == "exited"
                                and formal["lean"]["status"] == "toolFailure"
                                and "Rust の書き出しだけを採取した。" in formal["lean"]["reason"],
                                "Rust 限定採取が所定の終端に達しなかった")
                        row["observation"] = "rust-corpus-only"
                    else:
                        records = observe_queries(formal, catalog)
                        for prefix, b in catalog.items():
                            hits = [label for label, _, q in records if tuple(q["path"][:3]) == prefix]
                            details.append(dict(body=b, issued=hits.count("issued"), observations=hits.count("observation"),
                                                operations="照会・応答がなければ対象外。内部観測は未出力"))
                else:
                    require(all(not (dest / name).exists() for name in DOCS) and
                            row["observation"] == "rust-rejected", "Rust の拒否に corpus または Lean の実行がある")
                    row["body"] = dict(exp["probe"], corpus="Rust 拒否のため未生成")
                for q in queries:
                    if isinstance(q["path"], list):
                        b = query_body(q, catalog)
                        q.update(body=b, expectedProductionLimit=b["value"], expectedComparisonLimit=b["value"] * 10)
            except (OSError, ValueError, TypeError, KeyError, IndexError) as exc:
                issues.append(str(exc))
            row["collectionIssues"].extend(issues)
            if not rust_only:
                old_formal = read(old_dir / "report.json")
                old_records = observe_queries(old_formal) if old_row["rust.verdict"] == "accepted" else []
                if stage2:
                    try:
                        require(formal is not None, "修正後の実入口の報告がない")
                        review = stage2_review(dest, case, row, formal, catalog)
                    except (OSError, ValueError, TypeError, KeyError, IndexError) as exc:
                        row["collectionIssues"].append(str(exc))
                        review = "設計者へ報告"
                else:
                    observed = row["observation"]
                    if not all(zero_or_unissued(row, field)
                               for field in ("comparisonLimitExceeded", "rejectedCertificates")):
                        row["collectionIssues"].append("比較上限の停止または拒否証明書がある")
                    if case["shape"] == "bind-slot" and old_row["observation"] == "lean-rejected":
                        if (observed == "lean-rejected" and row["result.error"] == old_row["result.error"]
                                and row["proofExchange.reason"] == old_row["proofExchange.reason"]
                                and leaf_keys(records) == leaf_keys(old_records) and leaf_keys(records)):
                            review = "既知の束縛型欠落と同じ結論・前提・葉の位置。上限・操作数の差を要確認"
                        else:
                            row["collectionIssues"].append("既知の束縛型欠落と異なる結果または必須の葉")
                            review = "設計者へ報告"
                    elif observed in (*ACCEPTED, "rust-rejected"):
                        review = "採否・照会・手数の差を要確認"
                    else:
                        row["collectionIssues"].append(f"停止または新しい不一致: {observed}")
                        review = "設計者へ報告"
                changes = old_new_queries(old_queries, queries, old_bodies, catalog, old_records, records)
                if any(c["status"] == "unresolved" for c in changes):
                    row["collectionIssues"].append("対応不能の照会または観測がある")
                deltas.append(dict(case=cid, old=old_row["observation"], new=row["observation"], review=review,
                                   oldBodyPositions=old_exp,
                                   newBodies=details, rustBefore=old_row["rust.proofSteps"],
                                   rustAfter=row["rust.proofSteps"], correspondence=changes,
                                   rawQueriesBefore=old_records, rawQueriesAfter=records))
            if row["collectionIssues"]:
                all_ok = False
                print(cid, row["collectionIssues"], file=sys.stderr)
            write_to = [row, *({**row, **q, "rust.proofSteps": NA} for q in queries)]
            for item in write_to:
                writer.writerow([cell(item.get(f, NA)) for f in FIELDS])
            if dest.is_dir():
                write(dest / "body-limits.json", dict(probe=row.get("body"),
                                                      corpus="照合済み" if catalog else "本体別値を採取できない",
                                                      bodies=list(catalog.values()), queryBodies=details))
    if not rust_only:
        write(out / "old-new.json", deltas)
    return int(not all_ok)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--rust-only", action="store_true")
    parser.add_argument("--stage2", action="store_true")
    args = parser.parse_args()
    cases, _, _ = audit_inputs()
    held = OLD_READER["read_cases"](args.output / "cases.tsv")
    require(held == cases, "出力の入力一覧と今回の元資料が異なる")
    return summarize(args.output, cases, rust_only=args.rust_only, stage2=args.stage2)


if __name__ == "__main__":
    sys.exit(main())
