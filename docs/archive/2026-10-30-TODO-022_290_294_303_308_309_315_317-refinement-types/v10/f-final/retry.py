#!/usr/bin/env python3
"""見張りの競合で失敗した部分だけを、一度の走り直しと集約へ結ぶ。"""

import argparse
from collections import defaultdict
from datetime import date
from pathlib import Path
import sys

from draft import NODES, assignments, bound_plan, f, require
from observe import tree, write

POLICY = "rss-watch-race-once"
MARKER = "formal plan: process-tree RSS watch failed: child is missing from the ps process list"
OK = dict(code=0, signal=None, timedOut=False)


def policy(decision):
    require(decision.get("retryPolicy") in ("none", POLICY), "本番の走り直し方針がないか不正")


def race_rows(directory, part, unit, config, refs):
    """表層の部分で、原ログの競合が説明する mismatched の行の鍵を返す。

    V10.09 の部分の締め（partial/close.py の race_failure）と同じ条件で受け入れる。比較の子が競合で
    止まると、その入力と入口の行だけが Lean の unknown で mismatched になる。本番の上限の検査
    （証明交換のない surfaceCheck）が競合で止まると、比較の行は一致のまま部分の終了だけが 1 になる。
    競合で説明できない mismatched は拒む。
    """
    identifier = unit["id"]
    surface = f._read(directory / "surface-report.json")
    require("reuseSha256" not in surface and not surface.get("reused"), f"{identifier}: 初回で旧入力を再利用")
    require([row["key"] for row in surface["inputs"]] == unit["keys"]
            and surface["commandExits"] == part["commandExits"],
            f"{identifier}: 初回の表層報告と部分の入力・子が違う")
    positions = {f._input_key(k): i for i, k in enumerate(unit["keys"])}
    by_entry, production_race = defaultdict(set), False
    for child in part["commandExits"]:
        status = child["exit"]
        production = f._production_child(unit, config, child)
        if status == OK or (production and status == dict(OK, code=1)):
            continue
        log = f._file(directory, child["artifact"]["path"])
        pair = f._input_key(child["key"])
        require(pair in positions and log.parent.name == f"input-{positions[pair]:04d}",
                f"{identifier}: 競合した子の入力とログの位置が違う")
        if production:
            production_race = True
            continue
        tool = Path(child["argv"][0]).name
        if tool == "answer_proof_queries":
            # 応答器の場合は照会文書の親から単独入口か一括入口かを判定する。
            entry = Path(child["argv"][-1]).parent.name
        else:
            entry = {"surfaceCheck": "program", "surfaceCheckAll": "batch"}.get(tool)
        require(entry in {"program", "batch"}, f"{identifier}: 競合した子の入口が不明")
        by_entry[pair, entry].add(log.name)
    require(by_entry or production_race, f"{identifier}: 比較で競合した子がない")
    # 本番の検査の結果を読めない部分は、他の子が成功でも終了 1 になる（formal_plan.py の surface-all）。
    expected_exit = f._outcome_exit(c for c in part["commandExits"] if not f._production_child(unit, config, c))
    if production_race and expected_exit == OK:
        expected_exit = dict(OK, code=1)
    require(part["exit"] == expected_exit, f"{identifier}: 初回の部分と子の終了が違う")
    explained = set()
    for row in part["rows"]:
        if row["comparison"] != "mismatched":
            continue
        key = f._row_key(row["key"])
        entry = "program" if key[2] == "program" else "batch"
        outcome = surface["inputs"][positions[key[:2]]]
        scope = outcome["original" if entry == "program" else "batch"] or {}
        names = by_entry.get((key[:2], entry), ())
        reason = scope.get("reason") or ""
        require(f._terminal_statuses(row) == ("accepted", "unknown") and row["lean"]["status"] == "unknown"
                and any(f"see {name}" in reason for name in names)
                and all(w in refs for w in row["witnesses"]),
                f"{identifier}: 競合でない mismatched {key}")
        explained.add(key)
    require(explained or (production_race and not by_entry),
            f"{identifier}: 競合で unknown になった比較行がない")
    return explained


def validate_failure(plan_path, plan, unit, tools, machine, path, approval):
    part = f._read(path)
    identifier = unit["id"]
    require(path.parent.name == identifier and part["planSha256"] == f.digest(plan_path)
            and all(part[k] == unit[k] for k in f._UNIT_FIELDS)
            and f._part_environment(part, unit, plan, tools)[0] == machine,
            f"{identifier}: 初回は同一機械・候補・計画の部分ではない")
    require(part["exit"] != OK and not part["exit"]["timedOut"], f"{identifier}: 初回の終了が対象外")
    surface = unit["stage"] == "surface-all"
    # 表層の部分に限り、競合が説明する mismatched の行を後で照合する。他の段の mismatched は拒む。
    allowed = {"matched", "expectedRejection", "notReached", *(("mismatched",) if surface else ())}
    require(part["counts"] == f._counts(part["rows"]) and not f._p1_violations(part["rows"])
            and all(row["comparison"] in allowed for row in part["rows"])
            and part["counts"]["preparationFailed"] == 0
            and (surface or part["counts"]["mismatched"] == 0),
            f"{identifier}: 初回に判定の不一致・準備失敗・P1 違反、または走り直し対象外の行がある")
    refs = f._unique(part["artifacts"], f._artifact_path, "初回の資料")
    for ref in refs.values():
        f._artifact(path.parent, ref)
    rows = f._unique(part["rows"], lambda row: f._row_key(row["key"]), "初回の比較行")
    require(rows.keys() == set(map(f._row_key, unit["rowKeys"])), f"{identifier}: 初回の行の鍵が計画と異なる")
    require("reuse-adoption.json" not in refs and not (path.parent / "reuse-adoption.json").exists(),
            f"{identifier}: 初回に再利用がある")
    failures = [child for child in part["commandExits"] if child["exit"] != OK
                and not (f._production_child(unit, plan["config"], child)
                         and child["exit"] == dict(OK, code=1))]
    require(failures, f"{identifier}: 見張りで失敗した子がない")
    witnesses = []
    for child in failures:
        ref = child["artifact"]
        require(not child["exit"]["timedOut"] and (child["exit"]["code"] == 2 or child["exit"]["signal"] is not None)
                and refs.get(ref["path"]) == ref, f"{identifier}: 初回に見張り以外の失敗がある")
        log = f._file(path.parent, f._artifact(path.parent, ref))
        require(log.suffix == ".log" and log.read_text(errors="replace").splitlines()[-1:] == [MARKER],
                f"{identifier}: 子の原ログに承認対象の見張りの競合がない")
        witnesses.append(ref["path"])
    explained = race_rows(path.parent, part, unit, plan["config"], refs) if surface else set()
    reached = {key: row for key, row in rows.items() if row["comparison"] != "notReached" and key not in explained}
    if reached:
        f._rows(dict(unit, rowKeys=[row["key"] for row in reached.values()],
                     expected=[row for row in unit["expected"] if f._row_key(row["key"]) in reached]),
                list(reached.values()), refs)
    require(all(f._terminal_statuses(row) == ("notRun", "notRun") for key, row in rows.items()
                if row["comparison"] == "notReached"),
            f"{identifier}: 未到達の行に判定がある")
    f._fields(approval, "id machine head planSha256 partSha256 witnesses cause fix reviewer date", "走り直しの判断")
    for field, value in dict(id=identifier, machine=machine, head=plan["head"], planSha256=f.digest(plan_path),
                             partSha256=f.digest(path), witnesses=witnesses).items():
        require(approval[field] == value, f"{identifier}: 走り直しの判断の {field} が初回と異なる")
    require(all(isinstance(approval[k], str) and approval[k].strip() for k in ("cause", "fix", "reviewer")),
            f"{identifier}: 走り直しの原因・直し・判断者がない")
    date.fromisoformat(approval["date"])
    return part


def independent(units, identifier):
    # 非ビルドの依存先と、named-final を除く依存元は同時に再開しない。
    require(not units[identifier]["dependsOn"] and not any(
        identifier in other["dependsOn"] for key, other in units.items() if key != "named-final-0000"),
        f"{identifier}: 依存のある失敗部分は走り直さない")


def context(root, plan_path):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, tools = f._plan(plan, None)
    table = assignments(units, root / "parts.tsv")
    decision = f._read(root / "worker-decision.json")
    policy(decision)
    return plan, units, tools, table, decision


def start(root, plan_path, machine, identifier):
    plan, units, tools, table, decision = context(root, plan_path)
    require(decision["retryPolicy"] == POLICY, "走り直しは承認されていない")
    row = table[identifier]
    require(row["machine"] == machine and row["wave"] not in ("pilot", "final"),
            f"{identifier}: 本番の走り直し対象ではない")
    independent(units, identifier)
    prefix = root / "attempts" / identifier
    approval = f._read(prefix.with_suffix(".json"))
    validate_failure(plan_path, plan, units[identifier], tools, machine, prefix / "part.json", approval)
    # 起動前に一度だけ作る。起動に失敗しても二回目を許さない。
    with prefix.with_suffix(".started.json").open("x", encoding="utf-8") as stream:
        stream.write(f._canonical(dict(approval=approval, policy=POLICY,
                                       decisionSha256=f.digest(root / "worker-decision.json"))) + "\n")
    write(prefix.with_suffix(".tree.json"), tree(prefix, []))


def retry_status(status, machine, identifier, part_path, plan_sha):
    require(status["state"] == "finished" and type(status["exit"]) is int and status["exit"] == 0,
            f"{identifier}: 走り直しが終了 0 ではない")
    argv = status["command"]
    require(len(argv) == 15 and Path(argv[1]).name == "check-formal.sh"
            and argv[2:3] == ["run-worker"] and argv[3::2] == ["--plan", "--input", "--machine", "--jobs", "--output", "--part"]
            and argv[6] == str(Path(argv[4]).with_name("bundle"))
            and argv[8] == machine and argv[10] == "1" and argv[12].endswith("/results-" + machine)
            and argv[14] == identifier, f"{identifier}: 走り直しの起動記録が異なる")
    part = f._read(part_path)
    require(part["id"] == identifier and part["planSha256"] == plan_sha
            and part["environment"]["worker"] == machine and part["exit"] == OK,
            f"{identifier}: 走り直しの採用部分が機械・計画または終了記録と異なる")


def finish(root, plan_path, machine, identifier):
    prefix = root / "attempts" / identifier
    record = f._read(prefix.with_suffix(".started.json"))
    status = f._read(root / "logs" / machine / f"retry-{identifier}/status.json")
    accepted = root / f"results-{machine}" / identifier / "part.json"
    retry_status(status, machine, identifier, accepted, f.digest(plan_path))
    write(prefix.with_suffix(".receipt.json"), dict(record, status=status, adoptedSha256=f.digest(accepted)))


def seal(root, machine):
    receipts = {}
    for path in sorted((root / "attempts").glob("*.started.json")):
        identifier = path.name.removesuffix(".started.json")
        receipt = path.with_name(identifier + ".receipt.json")
        require(receipt.is_file(), f"{identifier}: 走り直しの終了記録がない")
        require(f._read(receipt)["approval"]["machine"] == machine, f"{identifier}: 走り直しの機械が異なる")
        receipts[identifier] = f.digest(receipt)
    output = root / f"results-{machine}.retries.json"
    require(not output.exists(), f"{machine}: 走り直しの受け渡し記録は上書きしない")
    write(output, receipts)


def collect(root, plan_path, raw):
    plan, units, tools, table, decision = context(root, plan_path)
    roots = {node: (root if node == NODES[-1] else root / "incoming") / f"results-{node}" for node in NODES}
    listed = {}
    for machine, dest in roots.items():
        for identifier, digest in f._read(dest.with_suffix(".retries.json")).items():
            require(identifier not in listed, f"{identifier}: 走り直しの一覧に重複")
            listed[identifier] = (machine, digest)
    checked = {}
    for pos in range(0, len(raw), 3):
        attempt, cause, fix = raw[pos:pos+3]
        identifier, _, directory = attempt.partition("=")
        require(identifier not in checked and identifier in listed, f"{identifier}: --attempt に重複または終了記録なし")
        machine, digest = listed[identifier]
        require(decision["retryPolicy"] == POLICY and table[identifier]["machine"] == machine
                and table[identifier]["wave"] not in ("pilot", "final"), f"{identifier}: 承認した本番部分ではない")
        independent(units, identifier)
        path = Path(directory)
        receipt = f._read(path.with_suffix(".receipt.json"))
        require(f.digest(path.with_suffix(".receipt.json")) == digest
                and receipt["decisionSha256"] == f.digest(root / "worker-decision.json") and receipt["policy"] == POLICY,
                f"{identifier}: 走り直しの判断と受信した終了記録が異なる")
        require(tree(path, []) == f._read(path.with_suffix(".tree.json")), f"{identifier}: 初回の資料が変わった")
        approval = receipt["approval"]
        require((approval["cause"], approval["fix"]) == (cause, fix), f"{identifier}: --cause・--fix が承認と異なる")
        validate_failure(plan_path, plan, units[identifier], tools, machine, path / "part.json", approval)
        adopted = roots[machine] / identifier / "part.json"
        retry_status(receipt["status"], machine, identifier, adopted, f.digest(plan_path))
        require(receipt["adoptedSha256"] == f.digest(adopted), f"{identifier}: 採用した走り直しの指紋が違う")
        checked[identifier] = receipt
    require(checked.keys() == listed.keys(), "--attempt に走り直しの記録の欠落がある")
    write(root / "retry-ledger.json", checked)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("start", "finish", "seal", "collect"))
    parser.add_argument("root", type=Path)
    parser.add_argument("args", nargs="*")
    a = parser.parse_args()
    if a.action == "seal":
        seal(a.root, *a.args)
    elif a.action == "collect":
        collect(a.root, Path(a.args[0]), a.args[1:])
    else:
        globals()[a.action](a.root, Path(a.args[0]), *a.args[1:])
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, KeyError, TypeError, ValueError) as error:
        sys.exit(f"V10 走り直し停止: {error}")
