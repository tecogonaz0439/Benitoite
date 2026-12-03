"""独立した交換で引数・要素・欄の受理と拒否を照合する。"""

import argparse
from copy import deepcopy
import gzip
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "scripts/check"))
import formal_plan as plan


ROLES = ("corpus", "builtins", "stdlib")
CONFIG = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=100000),
              timeoutSeconds=plan._TIMEOUTS, proofExchange=dict(maxRounds=2, proofMultiplier=10))
NO_PROGRESS = "no progress: no new or changed pending query"
CASES = ("annotation-negative", "discard-negative", "list-negative", "pattern-negative",
         "record-negative")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def materials(root, dest, row):
    source = root / "independent" / row["name"]
    dest.mkdir()
    files = {}
    require(set(row["sha256"]) == {*ROLES, "rejected"}, "独立交換の文書が異なる")
    for role, digest in row["sha256"].items():
        data = gzip.decompress((source / f"{role}.json.gz").read_bytes())
        require(sha256(data).hexdigest() == digest, f"{row['name']}: {role} の指紋が異なる")
        files[role] = dest / f"{role}.json"
        files[role].write_bytes(data)
    positive = read(files["corpus"])
    item, = positive["inputs"]
    require((item["group"], item["name"], item["logicCertificates"]) ==
            (row["group"], row["entry"], []), "独立交換の鍵または元の証明書の表が異なる")
    definitions = [d for d in item["definitions"] if "inScope" in d["scope"]]
    (index, definition), = [(i, d) for i, d in enumerate(definitions)
                           if d["name"] == f"{row['owner']} ({row['definition']})"]
    require(row["bodyPath"] == [0, index, 1], "独立交換の本体位置が異なる")
    body = definition["scope"]["inScope"]["surface"]["body"]
    changed = deepcopy(positive)
    changed_item, = changed["inputs"]
    changed_def, = [d for d in changed_item["definitions"] if d["name"] == definition["name"]]
    parent = changed_def["scope"]["inScope"]["surface"]["body"]
    for part in row["path"][:-1]:
        parent = parent[part]
    slot = row["path"][-1]
    require(parent[slot] == row["before"], "独立交換の変える式が異なる")
    parent[slot] = row["after"]
    require(changed == read(files["rejected"]), "独立交換の対象の式以外にも差がある")
    return files, item, body


def verdict(raw, row, definition, expected):
    require((raw["group"], raw["input"], raw["definition"]) ==
            (row["group"], row["entry"], definition), "検査した入力・定義が異なる")
    require(all(raw[k] is True for k in ("constructorsOk", "recordsOk", "implNamesOk")),
            "宣言表の準備が失敗した")
    result = raw["result"]
    status = plan._strict_result_status(result)
    if expected:
        require(status == "accepted", f"受理を期待した: {result}")
    else:
        require(status == "rejected" and "error" in result
                and result["error"]["path"][:3] == row["bodyPath"],
                f"指定した本体での型検査の拒否を期待した: {result}")
    return result


def strict(lean, files, dest, row, expected):
    variant = "corpus" if expected else "rejected"
    report = dest / f"{variant}.report.json"
    with (dest / f"{variant}.stderr").open("wb") as err:
        run = subprocess.run([lean, files[variant], files["builtins"], files["stdlib"],
                              row["group"], row["entry"], report, row["definition"]],
                             stderr=err, timeout=CONFIG["timeoutSeconds"]["namedPerInput"]["value"])
    require(run.returncode == (0 if expected else 1),
            f"{row['name']}: {variant} の厳密検査の終了が異なる: {run.returncode}")
    raw = read(report)
    require("proofExchange" not in raw, "厳密検査に証明交換が混入した")
    return verdict(raw, row, row["definition"], expected)


def field_goal(goal, constructor):
    """組み立てたレコードの第 1 欄と 1 の等式を、連言から探す。"""
    pending = [goal]
    one = {"integer": {"value": 1}}
    while pending:
        pred = pending.pop()
        if "and" in pred:
            pending.extend((pred["and"]["left"], pred["and"]["right"]))
        elif "eq" in pred:
            left, right = pred["eq"]["left"], pred["eq"]["right"]
            if left == one:
                left, right = right, left
            if right == one and "field" in left:
                field = left["field"]
                value = field["receiver"].get("dataValue")
                if (field["ref"]["constructor"] == constructor and field["ref"]["position"] == 0
                        and value is not None and value["constructor"] == constructor):
                    return True
    return False


def field_answers(directory, run, exchange, field_path, constructor):
    # 発行、Rust の応答、Lean の再検査を同じ照会とラウンドで結ぶ。
    answered = {}
    for round_ in run["rounds"]:
        n = round_["round"]
        query, response, issued, certs = (
            directory / plan._artifact(directory, round_[role])
            for role in ("queries", "responses", "issued", "certificates"))
        plan._validate_response(response, CONFIG, query, exchange["basis"], n, verify_stops=True)
        rows = plan._unique(read(query)["queryRows"], plan._query_identity, "欄の照会")
        observations = {plan._canonical(o["query"])
                        for o in read(issued)["proofExchange"]["observations"]
                        if "query" in o and o["obligation"] == "required"}
        require(isinstance(read(certs)["logicCertificates"], list), "証明書の表がない")
        for answer in read(response)["responses"]:
            identity = plan._query_identity(answer)
            q = rows[identity]
            used = answer["usedOperations"]
            require(answer["status"] != "stopped" and (used is None or used <= q["comparisonLimit"]),
                    f"応答が停止したか比較上限を超えた: {identity}")
            required_field = (q["path"] == field_path and q["index"] == 0
                              and field_goal(q["goal"], constructor)
                              and plan._canonical(q) in observations)
            require(not required_field or type(used) is int, "欄の照会の操作数がない")
            answered[n, identity] = q, answer, required_field

    fields, reported = [], set()
    for disposition in exchange["responses"]:
        key = disposition["round"], plan._query_identity(disposition)
        require(key in answered and key not in reported, "再検査の応答が未知または重複している")
        reported.add(key)
        q, answer, required_field = answered[key]
        status = answer["status"]
        allowed = {"used", "unused", "undetermined"} if status == "proved" else {status}
        require(disposition["query"] == q and disposition["usedOperations"] == answer["usedOperations"]
                and disposition["status"] in allowed, "再検査の応答が発行時の内容と異なる")
        if required_field:
            fields.append(dict(round=key[0], query=q, answer=status, reason=answer["reason"],
                               usedOperations=answer["usedOperations"], adoption=disposition["status"]))
    require(reported == answered.keys() and fields, "再検査の応答または欄の必須の照会がない")
    return fields


def with_proof(lean, solver, files, dest, row, item, constructor, expected):
    variant = "corpus" if expected else "rejected"
    directory = dest / variant
    directory.mkdir()
    key = dict(group=row["group"], input=row["entry"])
    children = []
    try:
        runs, _, raw, failure = plan._proof_cycle(
            directory / "proof", key, [files[variant], files["builtins"], files["stdlib"]],
            CONFIG, lean, solver, children)
    finally:
        write(directory / "commands.json", children)
    require(failure is None, f"{variant}: 証明交換が完了しない: {failure}")
    run, = runs
    n = len(run["rounds"])
    require(1 <= n <= CONFIG["proofExchange"]["maxRounds"]
            and [r["round"] for r in run["rounds"]] == list(range(1, n + 1)),
            "照会・応答の往復の回数が異なる")
    expected_exit = 0 if expected else 1
    require([c["exit"] for c in children] ==
            [{"code": code, "signal": None, "timedOut": False}
             for code in [0] * (2 * n) + [expected_exit]]
            and children[-1]["proofExchange"] == {"phase": "recheck", "round": n},
            "途中停止または再検査以外の終了")
    result = verdict(raw, row, None, expected)
    exchange = raw["proofExchange"]
    require(exchange["round"] == n and exchange["nextRound"] is None
            and not exchange["rejectedCertificates"] and not exchange["comparisonLimitExceeded"],
            "証明書の拒否、比較上限での停止、または再検査が未完了")
    functions, implementations = plan._corpus_body_limits(item)
    require(raw["effectiveDefaultProofSteps"] == CONFIG["proofSteps"]["value"]
            and functions == [CONFIG["proofSteps"]["value"]] and implementations == 0,
            "欄の対照の上限が異なる")
    # B_Bind の後続と B_LastDiscard の式を辿る。
    field_path = [*row["bodyPath"], 1, 0]
    fields = field_answers(directory, run, exchange, field_path, constructor)
    if expected:
        require(exchange["stage"] == "rechecked" and exchange["reason"] is None
                and any(f["answer"] == "proved" and f["adoption"] == "used" for f in fields),
                "欄の証明済みの応答を採らずに終わった")
    else:
        require(result["error"]["path"] == row["bodyPath"]
                and exchange["stage"] == "failed" and exchange["reason"] == NO_PROGRESS
                and all(f["answer"] == "unproved" for f in fields),
                "欄の未証明の応答による終端拒否ではない")
    return dict(result=result, round=n, stage=exchange["stage"], reason=exchange["reason"], field=fields)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--surface", required=True, type=Path)
    parser.add_argument("--solver", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    lean, solver = args.surface.resolve(strict=True), args.solver.resolve(strict=True)
    out = args.output.resolve()
    out.mkdir()
    root = HERE / "controls"
    cases = plan._unique(read(root / "independent.json"), lambda row: row["name"], "独立対照")
    require(set(cases) == set(CASES), "独立対照の一覧が異なる")
    results = []
    for name in CASES:
        row = cases[name]
        dest = out / name
        files, item, body = materials(root, dest, row)
        if name == "record-negative":
            record = body["bind"]["rest"]["lastDiscard"]["expr"]["record"]
            require(row["path"] == ["bind", "rest", "lastDiscard", "expr", "record", "args", 0]
                    and record["positions"] == [0], "欄の対照の構文が異なる")
            positive = with_proof(lean, solver, files, dest, row, item, record["name"], True)
            negative = with_proof(lean, solver, files, dest, row, item, record["name"], False)
        else:
            positive = strict(lean, files, dest, row, True)
            negative = strict(lean, files, dest, row, False)
        results.append(dict(name=name, positive=positive, negative=negative))
    write(out / "results.json", results)
    print(f"{len(results)} 組の独立対照を確認した")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.TimeoutExpired) as error:
        sys.exit(str(error))
