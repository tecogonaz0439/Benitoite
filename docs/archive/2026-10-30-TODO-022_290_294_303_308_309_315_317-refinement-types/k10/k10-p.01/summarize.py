#!/usr/bin/env python3
"""K10-P.01 の実入口の報告を、採否と問い合わせを分けて TSV にする。"""

import argparse
import csv
import json
import sys
import tempfile
from collections import defaultdict
from itertools import product
from pathlib import Path

MISSING = "欠落"
INVALID = "不正"
NA = "対象外"
SHAPES = ("bind-slot", "list", "branch")
ENTRIES = ("file", "project")
BUDGETS = ("1", "10", "9000", "default")
MANIFEST = ("shape", "entry", "budget", "input")
CASE_FIELDS = (
    "kind", *MANIFEST, "expectedBodySteps", "rust.exit", "rust.termination", "rust.seconds",
    "rust.reportStatus", "rust.verdict", "rust.diagnosticCodes", "rust.proofSteps",
    "formal.exit", "formal.termination", "formal.seconds", "formal.rust.status",
    "lean.status", "lean.reason", "lean.effectiveDefaultProofSteps", "result.ok", "result.error", "result.cover",
    "proof.multiplier", "proofExchange.stage", "proofExchange.round", "proofExchange.reason",
    "proofExchange.observations", "proofExchange.responses", "rejectedCertificates",
    "aboveProductionLimit", "comparisonLimitExceeded", "rounds", "observation", "collectionIssues",
)
QUERY_FIELDS = (
    "round", "path", "index", "candidate", "productionLimit", "comparisonLimit",
    "response.status", "response.reason", "usedOperations",
    "lean.response.status", "lean.response.reason",
    "lean.observation.obligation", "lean.observation.status", "lean.observation.reason",
)
FIELDS = (*CASE_FIELDS, *QUERY_FIELDS)
ACCEPTED = ("accepted-both", "accepted-without-exchange")


def at(obj, *keys):
    for key in keys:
        if not isinstance(obj, dict) or key not in obj:
            return INVALID if obj == INVALID else MISSING
        obj = obj[key]
    return obj


def is_nat(value):
    return type(value) is int and value >= 0


def count(value):
    if isinstance(value, list):
        return len(value)
    return MISSING if value == MISSING else INVALID


def json_record(path):
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
        return value if isinstance(value, dict) else INVALID
    except FileNotFoundError:
        return MISSING
    except (OSError, ValueError, RecursionError):
        return INVALID


def text_record(path, numeric=False):
    try:
        value = path.read_text(encoding="utf-8").strip()
    except FileNotFoundError:
        return MISSING
    except (OSError, ValueError):
        return INVALID
    if numeric:
        return int(value) if value.isascii() and value.isdecimal() else INVALID
    return value or INVALID


def command_records(directory, command):
    return {
        f"{command}.{name}": text_record(directory / f"{command}.{name}", numeric)
        for name, numeric in (("exit", True), ("termination", False), ("seconds", True))
    }


def diagnostics(rust):
    rows = at(rust, "diagnostics")
    if not isinstance(rows, list):
        return count(rows)
    return [at(row, "code") for row in rows]


def rust_verdict(row, report):
    if row["rust.termination"] != "exited":
        return "未確定"
    if at(report, "kind") != "checkReport" or at(report, "schemaVersion") != 1:
        return "未確定"
    status = row["rust.reportStatus"]
    complete = at(report, "complete")
    if row["rust.exit"] == 0 and status == "ok" and complete is True:
        return "accepted"
    if row["rust.exit"] == 2 and status == "checkError" and complete is False:
        return "rejected"
    return "未確定"


def key_for(row):
    fields = tuple(at(row, key) for key in ("path", "index", "candidate"))
    path, index, candidate = fields
    if (not isinstance(path, list) or not all(map(is_nat, path)) or not is_nat(index)
            or not isinstance(candidate, dict)
            or at(candidate, "bindingMode") not in ("related", "ordinary")
            or not all(type(at(candidate, name)) is bool
                       for name in ("closeValues", "operatorRelations"))):
        return None
    return json.dumps(fields, sort_keys=True, separators=(",", ":"))


def indexed(rows, label, issues):
    result = defaultdict(list)
    for row in rows:
        key = key_for(row)
        if key is None:
            issues.append(f"{label}: 鍵が欠落または不正")
        result[key].append(row)
    if any(len(rows) > 1 for rows in result.values()):
        issues.append(f"{label}: 鍵が重複")
    return result


def list_rows(value, label, issues):
    if isinstance(value, list):
        return value
    issues.append(f"{label}: {count(value)}")
    return []


def query_rows(rounds, exchange, issues, require_final=False):
    # 同じ鍵が後のラウンドに再出現しても、前のラウンドの応答を流用しない。
    lean_responses = at(exchange, "responses")
    lean_by_round = defaultdict(list)
    if isinstance(lean_responses, list):
        for answer in lean_responses:
            number = at(answer, "round")
            if not is_nat(number):
                issues.append("Lean の応答: round が欠落または不正")
                continue
            lean_by_round[number].append(answer)
    elif require_final:
        issues.append(f"proofExchange.responses: {count(lean_responses)}")

    seen_rounds = set()
    rows = []
    blocks = list_rows(rounds, "proof.rounds", issues)
    if require_final and not blocks:
        issues.append("再検査の報告に交換ラウンドがない")
    for block in blocks:
        number = at(block, "round")
        if not is_nat(number) or number == 0 or number in seen_rounds:
            issues.append("proof.rounds: round が欠落・不正・重複")
        else:
            seen_rounds.add(number)
        queries = list_rows(at(block, "queries"), f"round {number}: queries", issues)
        raw_responses = at(block, "responseSummaries")
        # 反復停止などでは照会列だけが出る。responseCount の 0 は使用数の 0 ではない。
        answers = [] if raw_responses == MISSING and at(block, "responseCount") == 0 else list_rows(
            raw_responses, f"round {number}: responseSummaries", issues,
        )
        for label, items in (("query", queries), ("response", answers)):
            reported_count = at(block, label + "Count")
            if not is_nat(reported_count) or reported_count != len(items):
                issues.append(f"round {number}: {label}Count が欠落または件数不一致")
        qs = indexed(queries, f"round {number}: queries", issues)
        rs = indexed(answers, f"round {number}: responseSummaries", issues)
        ls = indexed(
            lean_by_round.get(number, []) if is_nat(number) else [],
            f"round {number}: Lean の応答", issues,
        )
        if require_final and (None in ls or set(qs) != set(ls)):
            issues.append(f"round {number}: Lean の応答と問い合わせの鍵が一致しない")
        for query in queries:
            key = key_for(query)
            raw_answer = rs.get(key, [])
            verified = ls.get(key, [])
            unique = key is not None and len(qs[key]) == 1
            answer = raw_answer[0] if unique and len(raw_answer) == 1 else MISSING
            lean = verified[0] if unique and len(verified) == 1 else MISSING
            if require_final and (lean == MISSING or at(lean, "status") == MISSING):
                issues.append(f"round {number}: Lean の応答または状態が欠落")
            if answer != MISSING and (not isinstance(at(answer, "status"), str)
                    or any(at(answer, field) == MISSING for field in ("status", "reason", "usedOperations"))
                    or (at(answer, "usedOperations") is not None
                        and not is_nat(at(answer, "usedOperations")))):
                issues.append(f"round {number}: 応答の欄が欠落または不正")
            if not all(is_nat(at(query, field)) for field in ("productionLimit", "comparisonLimit")):
                issues.append(f"round {number}: 問い合わせの上限が欠落または不正")
            rows.append({
                "kind": "query", "round": number, "observation": NA,
                **{field: at(query, field) for field in QUERY_FIELDS[1:6]},
                "response.status": at(answer, "status"), "response.reason": at(answer, "reason"),
                "usedOperations": at(answer, "usedOperations"),
                "lean.response.status": at(lean, "status"), "lean.response.reason": at(lean, "reason"),
            })
        for answer in answers:
            key = key_for(answer)
            if key is None or len(qs.get(key, [])) != 1 or len(rs[key]) != 1:
                issues.append(f"round {number}: 一意に対応しない応答")
                rows.append({
                    "kind": "orphan-response", "round": number, "observation": NA,
                    **{field: at(answer, field) for field in ("path", "index", "candidate")},
                    "productionLimit": MISSING, "comparisonLimit": MISSING,
                    "response.status": at(answer, "status"), "response.reason": at(answer, "reason"),
                    "usedOperations": at(answer, "usedOperations"),
                    "lean.response.status": MISSING, "lean.response.reason": MISSING,
                })
        if (require_final or at(block, "responseCount") != 0) and any(
            key is None or len(rs.get(key, [])) != 1 for key in qs
        ):
            issues.append(f"round {number}: 一意に対応する応答がない問い合わせ")
    if require_final and set(lean_by_round) != seen_rounds:
        issues.append("Lean の応答と交換ラウンドが一致しない")
    return rows


def lean_observation_rows(exchange):
    observations = at(exchange, "observations")
    if not isinstance(observations, list):
        return []
    # observations は検査段の記録であり、外部の応答ではない。round は検査段の番号である。
    return [
        {
            "kind": "lean-observation", "observation": NA, "round": at(exchange, "round"),
            **{field: at(at(item, "query"), field) for field in QUERY_FIELDS[1:6]},
            "usedOperations": at(item, "usedOperations"),
            **{f"lean.observation.{field}": at(item, field) for field in ("obligation", "status", "reason")},
        }
        for item in observations
    ]


def observation(row):
    terminations = (row["rust.termination"], row["formal.termination"])
    if "timeout" in terminations:
        return "timeout"
    if "interrupted" in terminations:
        return "interrupted"
    if terminations != ("exited", "exited") or row["rust.verdict"] == "未確定":
        return "incomplete"
    rust, in_formal, lean = (row[key] for key in ("rust.verdict", "formal.rust.status", "lean.status"))
    if rust != in_formal:
        return "incomplete" if in_formal in (MISSING, INVALID) else "rust-verdict-differs"
    if rust == "rejected":
        return "rust-rejected" if row["formal.exit"] == 2 and lean == "notRun" else "inconsistent"
    if lean == "stopped" or at(row["result.error"], "kind") == "unknown":
        return "stopped"
    if lean == "exchangeFailed":
        return "exchange-failed"
    if lean == "accepted":
        if (row["formal.exit"] != 0 or row["result.ok"] is not True
                or row["proofExchange.reason"] is not None or row["proof.multiplier"] != 10
                or not is_nat(row["proofExchange.observations"])):
            return "inconsistent"
        if row["proofExchange.stage"] == "rechecked":
            if (is_nat(row["rounds"]) and row["rounds"] > 0
                    and row["proofExchange.round"] == row["rounds"]
                    and row["rejectedCertificates"] == 0 and all(is_nat(row[key]) for key in (
                        "proofExchange.responses", "aboveProductionLimit", "comparisonLimitExceeded",
                    ))):
                return "accepted-both"
        elif (row["proofExchange.stage"] == "collected" and row["proofExchange.round"] == 1
                and row["rounds"] == 0 and all(row[field] == MISSING for field in (
                    "proofExchange.responses", "rejectedCertificates", "aboveProductionLimit",
                    "comparisonLimitExceeded",
                ))):
            # cycle::compare は初回の外部照会が空で厳密検査が成功したとき、再検査なしで受理する。
            return "accepted-without-exchange"
        return "inconsistent"
    if (lean == "rejected" and row["formal.exit"] == 1
            and row["result.ok"] is False and row["proofExchange.stage"] == "failed"):
        return "lean-rejected"
    return "incomplete"


def collect(root, case):
    directory = root.joinpath(*(case[key] for key in MANIFEST[:3]))
    rust = json_record(directory / "rust.json")
    formal = json_record(directory / "report.json")
    # report は formal-check の内部の包みであり、公開 JSON の detail は Lean の原報告そのもの。
    report = at(formal, "lean", "detail")
    result = at(report, "result")
    exchange = at(report, "proofExchange")
    rounds = at(formal, "proof", "rounds")
    issues = []
    row = {
        "kind": "case", **case,
        "expectedBodySteps": 100000 if case["budget"] == "default" else int(case["budget"]),
        **command_records(directory, "rust"), **command_records(directory, "formal"),
        "rust.reportStatus": at(rust, "status"), "rust.diagnosticCodes": diagnostics(rust),
        "rust.proofSteps": at(rust, "proofSteps"), "formal.rust.status": at(formal, "rust", "status"),
        "lean.status": at(formal, "lean", "status"), "lean.reason": at(formal, "lean", "reason"),
        "lean.effectiveDefaultProofSteps": at(report, "effectiveDefaultProofSteps"),
        "result.ok": at(result, "ok"), "result.error": at(result, "error"),
        "result.cover": at(result, "cover"), "proof.multiplier": at(formal, "proof", "multiplier"),
        **{f"proofExchange.{field}": at(exchange, field) for field in ("stage", "reason", "round")},
        "proofExchange.observations": count(at(exchange, "observations")),
        "proofExchange.responses": count(at(exchange, "responses")),
        **{field: count(at(exchange, field)) for field in (
            "rejectedCertificates", "aboveProductionLimit", "comparisonLimitExceeded",
        )},
        "rounds": count(rounds),
    }
    row["rust.verdict"] = rust_verdict(row, rust)
    for field, value in (("rust.json", rust), ("report.json", formal)):
        if value in (MISSING, INVALID):
            issues.append(f"{field}: {value}")
    for label in ("rust", "formal"):
        for field in ("exit", "termination", "seconds"):
            key = f"{label}.{field}"
            if row[key] in (MISSING, INVALID):
                issues.append(f"{key}: {row[key]}")
    observed = observation(row)
    rows = query_rows(rounds, exchange, issues, require_final=observed == "accepted-both")
    rows.extend(lean_observation_rows(exchange))
    if observed in (*ACCEPTED, "lean-rejected") and not isinstance(row["rust.proofSteps"], dict):
        issues.append("Rust の proofSteps が欠落または不正")
    if observed in ACCEPTED and (
        not isinstance(row["rust.diagnosticCodes"], list)
        or any(code in (MISSING, INVALID) for code in row["rust.diagnosticCodes"])
    ):
        issues.append("Rust の診断の符号が欠落または不正")
    row["observation"] = "incomplete" if issues and observed in ACCEPTED else observed
    row["collectionIssues"] = issues
    return row, rows


def read_cases(path):
    with path.open(encoding="utf-8", newline="") as source:
        reader = csv.DictReader(source, delimiter="\t")
        cases = list(reader)
        if reader.fieldnames != list(MANIFEST) or any(
            None in row or not row["input"] for row in cases
        ):
            raise ValueError("cases.tsv の欄が欠落または不正")
    actual = [tuple(row[key] for key in MANIFEST[:3]) for row in cases]
    if sorted(actual) != sorted(product(SHAPES, ENTRIES, BUDGETS)):
        raise ValueError("cases.tsv は 24 入力を一度ずつ指定する必要がある")
    return cases


def cell(value):
    if isinstance(value, str):
        return value.replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n")
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def summarize(root, cases, output_path=None):
    incomplete = []
    if output_path is None:
        output_path = root / "summary.tsv"
    with output_path.open("w", encoding="utf-8", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, quotechar=None)
        writer.writerow(FIELDS)
        for case in cases:
            row, queries = collect(root, case)
            writer.writerow([cell(row.get(key, NA)) for key in FIELDS])
            for query in queries:
                combined = {**row, **query, "rust.proofSteps": NA}
                writer.writerow([cell(combined.get(key, NA)) for key in FIELDS])
            if row["observation"] not in (*ACCEPTED, "rust-rejected", "lean-rejected") or row[
                "collectionIssues"
            ]:
                incomplete.append((case["input"], row["observation"]))
    for name, outcome in incomplete:
        print(f"集約を完了扱いにできない ({outcome}): {name} ({output_path})", file=sys.stderr)
    return int(bool(incomplete))


def self_test():
    case = dict(zip(MANIFEST, ("branch", "file", "9000", "inputs/branch/file/9000/main.bnt")))
    candidate = {"bindingMode": "related", "closeValues": True, "operatorRelations": True}
    query = dict(path=[0, 3, 1], index=0, candidate=candidate, productionLimit=9000, comparisonLimit=90000)
    other = dict(query, candidate=dict(candidate, operatorRelations=False))
    answer = dict(path=query["path"], index=0, candidate=candidate,
                  status="proved", reason=None, usedOperations=89999)
    other_answer = dict(answer, candidate=other["candidate"], usedOperations=None, status="unknown")
    final_answer = dict(answer, round=1, status="used", query=query)
    final_other = dict(other_answer, round=1, query=other)
    round1 = dict(round=1, queries=[query, other], queryCount=2, responseCount=2,
                  responseSummaries=[other_answer, answer])
    round2 = dict(round=2, queries=[query], queryCount=1, responseCount=0)
    exchange = dict(stage="rechecked", round=1, reason=None, observations=[], rejectedCertificates=[],
                    aboveProductionLimit=[answer], comparisonLimitExceeded=[], responses=[final_answer, final_other])
    detail = dict(result=dict(ok=True), proofExchange=exchange, effectiveDefaultProofSteps=100000)
    formal = dict(rust=dict(status="accepted"), lean=dict(status="accepted", reason=None, detail=detail),
                  proof=dict(rounds=[round1], multiplier=10))
    rust = dict(kind="checkReport", schemaVersion=1, status="ok", complete=True,
                diagnostics=[dict(code="W0001")], proofSteps=dict(limit=dict(value=100000, source="default")))
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        directory = root / "branch/file/9000"
        directory.mkdir(parents=True)

        def write(name, value):
            (directory / name).write_text(value if isinstance(value, str) else json.dumps(value), encoding="utf-8")

        for command in ("rust", "formal"):
            write(command + ".exit", "0\n")
            write(command + ".termination", "exited\n")
            write(command + ".seconds", "1\n")
        write("rust.json", rust)
        write("report.json", formal)
        row, queries = collect(root, case)
        assert row["observation"] == "accepted-both" and row["collectionIssues"] == []
        assert row["aboveProductionLimit"] == 1 and row["comparisonLimitExceeded"] == 0
        assert row["rust.diagnosticCodes"] == ["W0001"]
        assert queries[0]["usedOperations"] == 89999 and queries[0]["lean.response.status"] == "used"
        assert queries[1]["usedOperations"] is None and queries[1]["lean.response.status"] == "unknown"
        assert summarize(root, [case]) == 0
        with (root / "summary.tsv").open(encoding="utf-8", newline="") as stream:
            persisted = list(csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE))
        assert [item["kind"] for item in persisted] == ["case", "query", "query"]
        assert persisted[1]["productionLimit"] == "9000" and persisted[2]["usedOperations"] == "null"

        # 生の formal-check と同じ包み、初回で受理して外部照会を出さなかった例。
        internal = dict(stage="collected", round=1, reason=None, observations=[
            dict(query=query, status="internal", obligation="branchFact", reason=None),
        ])
        no_exchange = dict(formal, proof=dict(rounds=[], multiplier=10))
        no_exchange["lean"] = dict(formal["lean"], detail=dict(detail, proofExchange=internal))
        write("report.json", no_exchange)
        row, observations = collect(root, case)
        assert row["observation"] == "accepted-without-exchange" and row["collectionIssues"] == []
        assert row["rejectedCertificates"] == MISSING and row["rounds"] == 0
        assert len(observations) == 1 and observations[0]["kind"] == "lean-observation"
        assert observations[0]["productionLimit"] == 9000 and observations[0]["usedOperations"] == MISSING
        original = (root / "summary.tsv").read_bytes()
        replay = root / "replay.tsv"
        assert summarize(root, [case], replay) == 0 and replay.is_file()
        assert (root / "summary.tsv").read_bytes() == original
        internal.pop("observations")
        write("report.json", no_exchange)
        assert collect(root, case)[0]["observation"] == "inconsistent"
        internal["observations"] = []
        internal["responses"] = [final_answer]
        write("report.json", no_exchange)
        assert collect(root, case)[0]["observation"] == "inconsistent"

        (directory / "report.json").unlink()
        assert collect(root, case)[0]["observation"] == "incomplete"
        exchange["responses"] = [final_answer]
        write("report.json", formal)
        assert collect(root, case)[0]["observation"] == "incomplete"
        exchange["responses"] = [final_answer, final_other]
        write("report.json", formal)
        (directory / "rust.json").unlink()
        assert collect(root, case)[0]["observation"] == "incomplete"
        write("rust.json", rust)
        write("formal.termination", "timeout\n")
        assert collect(root, case)[0]["observation"] == "timeout"
        write("formal.termination", "exited\n")

        formal["proof"]["rounds"].append(round2)
        formal["lean"]["status"] = "stopped"
        write("formal.exit", "1\n")
        write("report.json", formal)
        row, queries = collect(root, case)
        assert row["observation"] == "stopped"
        assert queries[-1]["round"] == 2 and queries[-1]["usedOperations"] == MISSING
        assert queries[-1]["lean.response.status"] == MISSING

        exchange.pop("rejectedCertificates")
        formal["lean"]["status"] = "rejected"
        exchange["stage"] = "failed"
        detail["result"]["ok"] = False
        write("report.json", formal)
        row, _ = collect(root, case)
        assert row["observation"] == "lean-rejected" and row["rejectedCertificates"] == MISSING

        detail["result"]["error"] = dict(kind="unknown")
        write("report.json", formal)
        assert collect(root, case)[0]["observation"] == "stopped"

        write("formal.termination", "timeout\n")
        write("formal.exit", "137\n")
        write("report.json", "{")
        row, _ = collect(root, case)
        assert row["observation"] == "timeout" and row["lean.status"] == INVALID

        (directory / "report.json").unlink()
        row, _ = collect(root, case)
        assert row["observation"] == "timeout" and row["lean.status"] == MISSING
        assert row["comparisonLimitExceeded"] == MISSING

        write("formal.termination", "exited\n")
        write("formal.exit", "2\n")
        write("rust.exit", "2\n")
        write("rust.json", dict(rust, status="checkError", complete=False, diagnostics=[dict(code="E0475")]))
        write("report.json", dict(formal, rust=dict(status="rejected"), lean=dict(status="notRun"), proof=dict(rounds=[])))
        row, queries = collect(root, case)
        assert row["observation"] == "rust-rejected" and row["result.ok"] == MISSING and queries == []

        issues = []
        malformed = dict(round1, responseSummaries=[answer, answer, dict(answer, index=9)], responseCount=3)
        queries = query_rows([malformed], {}, issues)
        assert issues and queries[0]["usedOperations"] == MISSING
        assert queries[-1]["kind"] == "orphan-response" and queries[-1]["index"] == 9
    print("自己検査成功")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?", type=Path)
    parser.add_argument("--summary", type=Path, help="集約 TSV の出力先（未指定時は入力の下の summary.tsv）")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test and args.output is None and args.summary is None:
        self_test()
        return 0
    if args.output is None or args.self_test:
        parser.error("出力ディレクトリか --self-test の一方を指定する")
    try:
        return summarize(args.output, read_cases(args.output / "cases.tsv"), args.summary)
    except (OSError, ValueError, csv.Error) as error:
        print(f"集約できない: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
