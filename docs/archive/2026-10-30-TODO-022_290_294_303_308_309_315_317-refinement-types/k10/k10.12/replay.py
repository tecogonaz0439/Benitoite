#!/usr/bin/env python3
"""正の二入力について実 CLI と Lean の二つの入口から局所の証拠を採る。"""

import argparse
from pathlib import Path
import os
import subprocess
import sys

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(REPO / "scripts/check"))
import formal_plan as plan

FIXTURES = REPO / "crates/benitoite/tests/fixtures/method-proof-steps"
DOCS = ("corpus.json", "builtins.json", "stdlib.json")
# 所属、表示名、元宣言のファイルと行、選択値と出どころ、篩の照会の有無。
OWNED = "method-proof-steps-owned.bnt"
PROJECT = "method-proof-steps-project"
EXPECTED = {
    OWNED: [
        ("root", "Measure[Unit].measure", OWNED, 6, 9000, "function", True),
        ("root", "Measure[String].measure", OWNED, 11, 100000, "default", True),
        ("root", "main", OWNED, 15, 100000, "default", True),
    ],
    PROJECT: [
        ("root", "Measure[Unit].measure", f"{PROJECT}/main.bnt", 6, 17000, "entryPackage", True),
        ("root", "main", f"{PROJECT}/main.bnt", 14, 17000, "entryPackage", False),
        ("root", "probe", f"{PROJECT}/main.bnt", 10, 17000, "entryPackage", True),
        ("package:Dep", "Measure[Unit].measure", f"{PROJECT}/dep/Lib.bnt", 6, 9000, "function", True),
        ("package:Dep", "Dep.Lib.probe", f"{PROJECT}/dep/Lib.bnt", 10, 2827, "dependencyPackage", True),
    ],
}
# 後続の再検査にも同じ三文書が渡ったことを確かめる。実行と終了は実際の Lean に委ねる。
SHIM = """#!/bin/sh
set -eu
if test -f "$CAPTURE/corpus.json"; then
    cmp "$1" "$CAPTURE/corpus.json"
    cmp "$2" "$CAPTURE/builtins.json"
    cmp "$3" "$CAPTURE/stdlib.json"
else
    cp "$1" "$2" "$3" "$CAPTURE"
fi
status=0
"$SURFACE_CHECK" "$@" || status=$?
if test -f "$6"; then
    cp "$6" "$CAPTURE/"
fi
round=${6#report-}
round=${round%.json}
for artifact in "queries-$round" "certificates-$round"; do
    if test -d "$artifact"; then
        cp -R "$artifact" "$CAPTURE/"
    fi
done
if test -f answers.json; then
    cp answers.json "$CAPTURE/answer-index-$round.json"
    cp "answers-$round.json" "$CAPTURE/"
fi
exit "$status"
"""


def require(test, message):
    if not test:
        raise ValueError(message)


def run(argv, log, *, env=None):
    with log.with_suffix(".json").open("wb") as out, log.with_suffix(".stderr").open("wb") as err:
        result = subprocess.run(argv, cwd=REPO, env=env, stdout=out, stderr=err, timeout=1200)
    require(result.returncode == 0, f"{log}: 終了 {result.returncode}")


def check_rust_report(report, entry):
    require(report["status"] == "ok" and report["diagnostics"] == [], f"{entry}: Rust の検査")
    proof = report["proofSteps"]
    rows = EXPECTED[entry]
    mains = [row for row in rows if row[:2] == ("root", "main")]
    [main] = mains
    require(proof["limit"] == dict(value=main[4], source=main[5]), f"{entry}: 入口の設定")
    packages = [{"alias": "Dep", "package": "Dep", "limit": dict(value=2827, source="dependencyPackage")}]
    actual = [{key: pkg[key] for key in ("alias", "package", "limit")} for pkg in proof["packages"]]
    require(actual == (packages if entry == PROJECT else []), f"{entry}: 依存の設定")
    [attribute] = [row for row in rows if row[5] == "function"]
    [reported] = proof["functions"]
    owner, _, file, line, value, source = attribute[:6]
    location = reported["location"]
    # 宣言名の位置で属性を引く。診断が指す整数リテラルの位置とは異なる。
    require(reported["symbol"] == "measure" and Path(location["file"]).resolve() == FIXTURES / file
            and location["start"]["line"] == location["end"]["line"] == line
            and (location["start"]["column"], location["end"]["column"]) == (12, 19)
            and reported["limit"] == dict(value=value, source=source),
            f"{entry}: 属性を持つ宣言の位置・値が異なる")
    if owner == "package:Dep":
        require(reported["alias"] == reported["package"] == "Dep", f"{entry}: 属性の所属が異なる")
    else:
        require("alias" not in reported and "package" not in reported, f"{entry}: 属性の所属が異なる")


def body_paths(item, entry):
    # 交換の順序から位置だけを求める。上限と出どころは元ソース・設定に由来する期待表と照合する。
    impls = plan._unique(list(enumerate(item["impls"])), lambda pair: pair[1]["name"], "implementations")
    classes = plan._unique(item["classes"], lambda row: row["name"], "classes")
    method_keys = [m["name"] for cls in classes.values() for m in cls["methods"]]
    require(len(method_keys) == len(set(method_keys)), "実装メソッドの宣言鍵が重複")
    expected = {(row[0], row[1]): row for row in EXPECTED[entry]}
    paths, fn_index = {}, 0
    supers = set()
    for definition in item["definitions"]:
        name, _ = definition["name"].rsplit(" (", 1)
        surface = definition["scope"]["inScope"]["surface"]
        owner, impl, method = (surface[key] for key in ("package", "implementation", "method"))
        effective, explicit = surface["effectiveProofSteps"], surface["header"]["proofSteps"]
        if impl is not None and method is None:
            require(impl in impls and impl not in supers and effective is None and explicit is None,
                    f"{entry}: 上位クラス用の単位の鍵・上限が不正")
            supers.add(impl)
        else:
            if impl is None:
                require(method is None, f"{entry}: 所有者のないメソッド")
                prefix = (0, fn_index, 1)
                fn_index += 1
            else:
                i, signature = impls[impl]
                target = signature["target"]["base"]["name"]
                [decl] = classes[signature["cls"]]["methods"]
                require(name == f"Measure[{target}].measure" and decl["name"] == method
                        and decl["header"]["proofSteps"] is None, f"{entry}: {impl}/{method} の宣言が異なる")
                prefix = (1, i, 1, method_keys.index(method))
            row = expected.pop((owner, name))
            value, source = row[4:6]
            require(type(effective) is int and effective == value
                    and explicit == (value if source == "function" else None),
                    f"{entry}: {owner} {name} の表層の属性・実効値が異なる")
            require(prefix not in paths, f"{entry}: {prefix} の本体が重複")
            paths[prefix] = row
    require(not expected and supers == impls.keys(), f"{entry}: 欠けている本体または上位クラス用の単位")
    return paths, fn_index, len(impls)


def query_prefix(path, label):
    require(isinstance(path, list) and len(path) >= 4 and all(plan._nat(i) for i in path)
            and path[0] in (0, 1) and path[2] == 1
            and (path[0] == 0 or len(path) >= 5), f"{label}: 不正な本体位置 {path}")
    return tuple(path[:3 if path[0] == 0 else 4])


def check_limits(row, bodies, label):
    paths, functions, impls = bodies
    path = row["path"]
    prefix = query_prefix(path, label)
    p, c = row["productionLimit"], row["comparisonLimit"]
    if prefix in paths:
        owner, name, file, line, expected, source, has_query = paths[prefix]
        require(has_query, f"{label}: 照会なしの本体に出現: {owner} {name}")
        require((p, c) == (expected, expected * 10), f"{label}: {owner} {name} の照会上限が異なる")
        return prefix, dict(owner=owner, name=name, file=file, line=line, source=source)
    count = functions if path[0] == 0 else impls
    require(path[1] >= count, f"{label}: 所属が不明な利用者本体 {path}")
    # 標準本体は利用者本体に数えず、固定または継承の照会として別に保持する。
    plan._check_query_limits([row], 10, ([None] * functions, impls), 100000)
    require((p, c) in ((40960, 40960), (100000, 1000000)), f"{label}: 標準本体の照会上限が異なる")
    return prefix, None


def production_overruns(exchange, bodies, label):
    entry = exchange["basis"]["entry"]

    def occurrence(row):
        query = row["query"]
        identity = plan._query_identity(query)
        require(plan._query_identity(row) == identity, f"{label}: 応答と照会の鍵が異なる")
        return row["round"], identity, plan._query_context(query)

    over = plan._unique(exchange["aboveProductionLimit"], occurrence, "aboveProductionLimit")
    responses = plan._unique(exchange["responses"], occurrence, "responses")
    observed = {}
    for key, response in responses.items():
        q = response["query"]
        used = response["usedOperations"]
        if used is not None:
            require(plan._nat(used) and used <= q["comparisonLimit"],
                    f"{label}: 応答の操作数が比較上限の範囲外")
            if used > q["productionLimit"]:
                observed[key] = response
    require(over.keys() == observed.keys(), f"{label}: 製品上限の超過一覧が終端の応答と異なる")
    recorded = []
    for key, row in over.items():
        response = observed[key]
        q = row["query"]
        require(response["query"] == q and response["usedOperations"] == row["usedOperations"],
                f"{label}: 製品上限を超えた応答の内容が異なる")
        prefix, body = check_limits(q, bodies, label)
        if body is None:
            body = dict(owner="standard", bodyPath=prefix)
        else:
            body["bodyPath"] = prefix
        # 超過表の status は解き手の結果であり、採用の有無は終端の responses にある。
        recorded.append(dict(entry=entry, path=q["path"], index=q["index"], candidate=q["candidate"],
                             priority=q["priority"], round=row["round"], body=body,
                             productionLimit=q["productionLimit"], comparisonLimit=q["comparisonLimit"],
                             usedOperations=row["usedOperations"], answerStatus=row["status"],
                             answerReason=row["reason"], responseStatus=response["status"],
                             responseReason=response["reason"]))
    return recorded


def check_exchange(exchanges, bodies, label):
    paths = bodies[0]
    seen, witnesses, standard, without_query, above = set(), [], [], [], []
    for exchange in exchanges:
        entry = exchange["basis"]["entry"]
        require(exchange["stage"] in ("collected", "rechecked") and exchange["reason"] is None,
                f"{label}: 証明交換が停止")
        if exchange["stage"] == "rechecked":
            require(exchange["rejectedCertificates"] == [] and exchange["comparisonLimitExceeded"] == [],
                    f"{label}: 証明書の拒否または比較上限の打切り")
            above.extend(production_overruns(exchange, bodies, label))
        for observation in exchange["observations"]:
            if "query" in observation:
                row = observation["query"]
                prefix, body = check_limits(row, bodies, label)
                if body is not None:
                    if observation["obligation"] == "required":
                        seen.add(prefix)
                    witnesses.append(dict(entry=entry, **body, query=row, status=observation["status"]))
                else:
                    standard.append(dict(entry=entry, observation=observation))
            else:
                # 候補の形成エラー等は数値を持たないので、元の観測と終端を保持する。
                without_query.append(dict(entry=entry, observation=observation))
    require(seen == {prefix for prefix, row in paths.items() if row[6]},
            f"{label}: 必須の照会が欠落: {seen}")
    return dict(limits=witnesses, standard=standard, withoutQuery=without_query,
                aboveProductionLimitCount=len(above), aboveProductionLimit=above)


def production_terminal(directory, key, files, config, child):
    # 比較の応答表を渡さない。採否とは別に、同一入力の正常な終端が得られたかを検査する。
    plan._production_result(directory, directory, key, files, config, child)
    result = plan._read(directory / "production.json")["result"]
    return dict(exit=child["exit"], status=plan._strict_result_status(result), result=result)


def replay(args, entry, directory, shim):
    directory.mkdir()
    capture = directory / "exchange"
    capture.mkdir()
    files = [capture / name for name in DOCS]
    env = dict(os.environ, CAPTURE=str(capture), SURFACE_CHECK=str(args.lean / "surfaceCheck"))
    source = FIXTURES / entry
    run([args.rust, "check", "--report=json", source], directory / "check",
        env=dict(os.environ, BENITOITE_DEV_PROOF_ATTEMPTS="1"))
    check_rust_report(plan._read(directory / "check.json"), entry)
    run([args.rust, "formal-check", source, "--lean-bin", shim], directory / "formal-check", env=env)
    cli = plan._read(directory / "formal-check.json")
    [item] = plan._read(files[0])["inputs"]
    bodies = body_paths(item, entry)
    key = dict(group=item["group"], input=item["name"])
    original = cli["lean"]["detail"]
    require(cli["rust"]["status"] == "accepted" and cli["lean"]["status"] == "accepted"
            and original["result"] == {"ok": True}, f"{entry}: 比較 CLI の終端が受理でない")
    require(original == plan._read(capture / f"report-{len(cli['proof']['rounds'])}.json"),
            f"{entry}: 比較 CLI と Lean の終端が異なる")
    initial_exchange = plan._read(capture / "report-0.json")["proofExchange"]
    if initial_exchange != original["proofExchange"]:
        check_exchange([initial_exchange], bodies, f"{entry}: original initial")
    original_evidence = check_exchange([original["proofExchange"]], bodies, f"{entry}: original terminal")

    config = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=100000),
                  timeoutSeconds=plan._TIMEOUTS, proofExchange=dict(maxRounds=2, proofMultiplier=10))
    commands = []
    runs, _, batch, reason = plan._proof_cycle(directory / "batch", key, files, config,
                                              args.lean / "surfaceCheckAll", args.solver,
                                              commands, batch=True)
    plan._write(directory / "batch-commands.json", commands)
    plan._write(directory / "batch-runs.json", runs)
    require(reason is None and batch["fullyCheckedInputs"] == 1 and len(runs) > 0
            and all(run["assessment"]["status"] == "complete" and run["assessment"]["rejectedCertificates"] == 0
                    and run["assessment"]["comparisonLimitExceeded"] == 0 for run in runs),
            f"{entry}: 一括入口の終端が受理でない: {reason}")
    batch_evidence = check_exchange(plan._proof_reports(batch, key, True).values(), bodies, f"{entry}: batch")

    production_commands = []
    plan._execute(directory, key,
                  [args.lean / "surfaceCheck", *files, key["group"], key["input"],
                   directory / "production.json", "--proof-steps", "100000"],
                  config["timeoutSeconds"]["namedPerInput"]["value"], production_commands)
    plan._write(directory / "production-commands.json", production_commands)
    [child] = production_commands
    production = production_terminal(directory, key, files, config, child)
    plan._write(directory / "limits.json", dict(
        bodies=[dict(path=path, owner=owner, name=name, file=file, line=line, value=value, source=source,
                     hasQuery=has_query)
                for path, (owner, name, file, line, value, source, has_query) in bodies[0].items()],
        original=original_evidence, batch=batch_evidence, production=production,
    ))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("rust", "solver", "lean", "output"):
        parser.add_argument(f"--{flag}", type=Path, required=True)
    args = parser.parse_args()
    for name, value in vars(args).items():
        setattr(args, name, value.resolve())
    args.output.mkdir()
    shim = args.output / "capture-surface-check"
    shim.write_text(SHIM, encoding="utf-8")
    shim.chmod(0o700)
    for entry in EXPECTED:
        replay(args, entry, args.output / Path(entry).stem, shim)


if __name__ == "__main__":
    main()
