#!/usr/bin/env python3
"""定数の宣言元と使用側の上限を変え、既存の二つの表層条件を観測する。"""

import argparse
from copy import deepcopy
import json
import os
from pathlib import Path
import subprocess
import sys
from time import monotonic_ns

HERE = Path(__file__).resolve().parent
HEAD = "c6697c78c2411bcbc8bf83ce9d9025bce51ad15d"
GROUP = "constant-proof-steps-probe"
ROLES = ("corpus", "builtins", "stdlib")
STEPS = 100_000
MULTIPLIER = 10
ROUNDS = 2


def require(ok, message):
    if not ok:
        raise ValueError(message)


def key(case):
    return dict(group=GROUP, input=case["name"])


def config(fp):
    return dict(exchangeVersions=fp._DOCUMENT_VERSIONS, proofSteps=dict(value=STEPS),
                proofExchange=dict(maxRounds=ROUNDS, proofMultiplier=MULTIPLIER),
                productionProofMultiplier=1, timeoutSeconds=fp._TIMEOUTS)


def make_project(fp, case, project):
    (project / "dep").mkdir(parents=True)
    files = {
        "main.bnt": (HERE / "main.bnt").read_bytes(),
        "dep/Values.bnt": (HERE / "Values.bnt").read_bytes(),
        "package.bnt": ('dependency Dep\n  path "dep"\nend dependency\n'
                        f'limits\n  proof-steps "{case["entry"]}"\nend limits\n').encode(),
        "dep/package.bnt": ('language "0.0.13"\npackage Dep\nend package\n'
                            f'limits\n  proof-steps "{case["dependency"]}"\nend limits\n').encode(),
    }
    for name, data in files.items():
        (project / name).write_bytes(data)
    return [fp._reference(project.parent, project / name) for name in sorted(files)]


def invoke(fp, slot, label, argv, stdin=None):
    env = {k: v for k, v in os.environ.items() if not k.startswith("BENITOITE_")}
    stdout, stderr = [slot / f"{label}.{suffix}" for suffix in ("json", "stderr")]
    start = monotonic_ns()
    with stdout.open("xb") as out, stderr.open("xb") as err:
        run = subprocess.run(argv, input=stdin, stdout=out, stderr=err, env=env, cwd=slot)
    record = dict(argv=list(map(str, argv)), exit=run.returncode, wallNanos=monotonic_ns() - start,
                  stdout=fp._reference(slot, stdout),
                  stderr=fp._reference(slot, stderr))
    fp._write(slot / f"{label}-command.json", record)
    return record, fp._read(stdout) if stdout.stat().st_size else None


def const_refs(tree):
    if isinstance(tree, dict):
        if "constName" in tree:
            yield tree["constName"]["name"]
        for child in tree.values():
            yield from const_refs(child)
    elif isinstance(tree, list):
        for child in tree:
            yield from const_refs(child)


def check_exchange(fp, case, files):
    docs, indexes = fp._exchange_inputs(files, config(fp))
    pair = fp._input_key(key(case))
    require(list(indexes[0]) == [pair] and docs[0]["version"] == 20,
            f"{pair}: 一入力の corpus 20 ではない")
    item, builtins, stdlib = (index[pair] for index in indexes)
    require(not item["excluded"] and not fp._scope(docs)(builtins, stdlib)
            and docs == fp._selected_exchange(docs, indexes, pair),
            f"{pair}: 表層で比較できる同一の三文書ではない")
    [constant] = item["constants"]
    require(set(constant) == {"name", "package", "ty", "body"} and constant["package"] == "package:Dep"
            and "refined" in constant["ty"], f"{pair}: 依存の篩付き定数が書き出されなかった")
    functions = {}
    for row in item["definitions"]:
        name = row["name"].split(" (fn:", 1)[0]
        require(name not in functions and set(row["scope"]) == {"inScope"},
                f"{pair}: 使用側に比較できない本体または重複がある")
        body = row["scope"]["inScope"]["surface"]
        require(body["package"] == "root" and body["implementation"] is None
                and body["header"]["proofSteps"] is None and body["effectiveProofSteps"] == case["entry"],
                f"{pair}: 使用側の上限または本体の種類が違う")
        functions[name] = body
    require(functions.keys() == {"value", "main"} and list(const_refs(functions["value"]["body"])) == [constant["name"]],
            f"{pair}: value の表層本体から定数を一度参照する形ではない")
    return docs, dict(name=constant["name"], package=constant["package"],
                      functionLimits={name: body["effectiveProofSteps"] for name, body in functions.items()})


def normalize_control(docs):
    """入力名と使用側の上限以外に差がないかを調べる。実際の交換は変更しない。"""
    normalized = deepcopy(docs)
    for document in normalized:
        [item] = document["inputs"]
        item["name"] = ""
    for row in normalized[0]["inputs"][0]["definitions"]:
        row["scope"]["inScope"]["surface"]["effectiveProofSteps"] = None
    return normalized


def capture(fp, args, cases):
    args.output.mkdir()
    rows = []
    normalized = {}
    for case in cases:
        slot = args.output / case["name"]
        project = slot / "project"
        sources = make_project(fp, case, project)
        command, report = invoke(fp, slot, "rust", [args.rust, "check", "--report=json", project])
        require(report is not None and report["executed"] is False,
                f"{case['name']}: Rust の通常検査の報告がない")
        exit_ = command["exit"]
        error = [row for row in report["diagnostics"] if row["severity"] == "error"]
        if case["rust"] == "accepted":
            require(exit_ == 0 and report["status"] == "ok" and not error,
                    f"{case['name']}: Rust が受理しなかった")
        else:
            require(exit_ == 2 and report["status"] == "checkError" and len(error) == 1
                    and error[0]["code"] == "E0475"
                    and Path(error[0]["primary"]["file"]).resolve() == project / "dep/Values.bnt",
                    f"{case['name']}: Rust の拒否が依存の定数の E0475 ではない")
        proof = report["proofSteps"]
        require(proof["limit"] == dict(value=case["entry"], source="entryPackage")
                and proof["functions"] == [], f"{case['name']}: 入口または属性の上限が違う")
        [dep] = proof["packages"]
        require(dep["alias"] == "Dep" and dep["limit"] == dict(value=case["dependency"], source="dependencyPackage"),
                f"{case['name']}: 依存の上限が違う")
        exchange = slot / "exchange"
        request = dict(path=str(project), form="project", requireMain=True, verifyWriter=True,
                       group=GROUP, key=case["name"], exchangeDir=str(exchange))
        fp._write(slot / "writer-request.json", request)
        writer_cmd, writer = invoke(fp, slot, "writer", [args.writer],
                                    (slot / "writer-request.json").read_bytes())
        require(writer_cmd["exit"] == 0 and writer is not None
                and (writer["group"], writer["key"]) == (GROUP, case["name"]),
                f"{case['name']}: writer が別入力を返したか終了に失敗した")
        read_sources = {row["source"]: row["sha256"] for row in writer["sources"]}
        require(all(read_sources.get(str(slot / r["path"])) == r["sha256"] for r in sources)
                and writer["sha256"] == fp.digest(project / "main.bnt"),
                f"{case['name']}: writer の入力の指紋が違う")
        exported, shapes = [], None
        if case["rust"] == "accepted":
            require(writer["status"] == "checked", f"{case['name']}: writer は {writer.get('reason')}")
            files = [exchange / f"{role}.json" for role in ROLES]
            docs, shapes = check_exchange(fp, case, files)
            normalized[case["name"]] = normalize_control(docs)
            exported = [fp._reference(slot, f) for f in files]
        else:
            require(writer["status"] == "rust-rejected" and "E0475" in " ".join(writer["diagnostics"])
                    and not exchange.exists(), f"{case['name']}: 依存の拒否と writer の判定が異なる")
        rows.append(dict(case=case, sources=sources, rust=command, code=error[0]["code"] if error else None,
                         maxUsed=proof["maxUsed"], writer=writer_cmd, writerStatus=writer["status"],
                         exchange=exported, shape=shapes))
        print(f"{case['name']}: Rust {exit_}、writer {writer['status']}、Lean 未実施", flush=True)
    require(normalized["dependency-high"] == normalized["equal-high"],
            "依存上限を大きくした二条件の交換に、入力名と使用側上限以外の差がある")
    fp._write(args.output / "capture.json", dict(head=HEAD, cases=rows, onlyConsumerLimitDiffers=True,
             flags=dict(inheritedProofSteps=STEPS, productionMultiplier=1,
                        comparisonMultiplier=MULTIPLIER, maxRounds=ROUNDS)))


def comparison_status(fp, raw, failure, assessment, child):
    if child is None or child["exit"]["timedOut"] or child["exit"]["signal"] is not None:
        return "unknown"
    code = child["exit"]["code"]
    if raw is None and code == 2:
        return "preparationFailed"
    if raw is None or failure is not None or assessment["status"] != "complete":
        return "unknown"
    verdict = fp._strict_result_status(raw["result"])
    if (verdict == "accepted" and code == 0) or (verdict == "rejected" and code == 1):
        return verdict
    return "unknown"


def production(fp, slot, case, files, binary, cfg, commands):
    path = slot / "production.json"
    pair = key(case)
    first = len(commands)
    status = fp._execute(slot, pair, [binary, *files, *fp._input_key(pair), path,
                                     "--proof-steps", str(STEPS)],
                         cfg["timeoutSeconds"]["namedPerInput"]["value"], commands)
    children = commands[first:]
    [child] = children
    terminal, reason, raw = None, None, None
    if path.is_file():
        terminal = fp._reference(slot, path)
    if status["code"] in (0, 1) and terminal is not None:
        try:
            fp._production_result(slot, slot, pair, files, cfg, child)
            raw = fp._read(path)
            verdict = fp._strict_result_status(raw["result"])
        except (OSError, ValueError, KeyError) as error:
            verdict, reason = "unknown", str(error)
    else:
        verdict = "preparationFailed" if status["code"] == 2 else "unknown"
        reason = f"倍率 1 の終端がない（{status}）"
    return dict(status=verdict, reason=reason, result=None if raw is None else raw["result"],
                terminal=terminal, commands=children)


def compare(fp, slot, case, files, binary, solver, cfg, commands):
    pair = key(case)
    first = len(commands)
    runs, _, raw, failure = fp._proof_cycle(slot / "program", pair, files, cfg, binary, solver, commands)
    children = commands[first:]
    [run] = runs
    last = next((child for child in reversed(children) if Path(child["argv"][0]) == binary), None)
    assessment = run["assessment"]
    status = comparison_status(fp, raw, failure, assessment, last)
    if run["final"] is not None:
        fp._artifact(slot, run["final"])
    return dict(status=status, reason=failure, result=None if raw is None else raw.get("result"),
                terminal=run["final"], run=run, commands=children)


def run_lean(fp, args, cases):
    manifest = fp._read(args.capture / "capture.json")
    require(manifest["head"] == HEAD and [r["case"] for r in manifest["cases"]] == cases
            and manifest["onlyConsumerLimitDiffers"], "採取の版、条件または対照が違う")
    cfg = config(fp)
    require(manifest["flags"] == dict(inheritedProofSteps=STEPS, productionMultiplier=1,
                                      comparisonMultiplier=MULTIPLIER, maxRounds=ROUNDS),
            "採取した上限の条件が違う")
    args.output.mkdir()
    rows = []
    for spec in manifest["cases"]:
        case = spec["case"]
        captured = args.capture / case["name"]
        slot = args.output / case["name"]
        slot.mkdir()
        for r in [*spec["sources"], spec["rust"]["stdout"], spec["writer"]["stdout"]]:
            fp._artifact(captured, r)
        if case["rust"] == "rejected":
            require(spec["writerStatus"] == "rust-rejected" and spec["exchange"] == [],
                    f"{case['name']}: Rust の拒否と交換の採取が一致しない")
            not_run = dict(status="notRun", reason="Rust が依存の定数を E0475 で拒否")
            one, ten, p1 = not_run, not_run, "対象外"
        else:
            files = [captured / fp._artifact(captured, art) for art in spec["exchange"]]
            require([path.name for path in files] == [f"{role}.json" for role in ROLES], "三文書の順が違う")
            check_exchange(fp, case, files)
            # 製品の走行は writer の交換をそのまま読む。応答・証明書を使わない。
            # 既存の読み戻しが要求する exchange/ と production.json の配置を保つ。
            (slot / "exchange").mkdir()
            for f in files:
                (slot / "exchange" / f.name).write_bytes(f.read_bytes())
            files = [slot / "exchange" / f.name for f in files]
            commands = []
            one = production(fp, slot, case, files, args.surface, cfg, commands)
            ten = compare(fp, slot, case, files, args.surface, args.solver, cfg, commands)
            for child in commands:
                fp._artifact(slot, child["artifact"])
            p1 = {"accepted": "なし", "rejected": "あり"}.get(ten["status"], "未確定")
        row = dict(case=case, rustExit=spec["rust"]["exit"], production=one, comparison=ten, p1=p1)
        fp._write(slot / "verdict.json", row)
        rows.append(row)
        print(f"{case['name']}: Rust {row['rustExit']}、倍率 1 {one['status']}、倍率 10 {ten['status']}、P1 {p1}",
              flush=True)
    statuses = {row["p1"] for row in rows}
    result = "あり" if "あり" in statuses else "未確定" if "未確定" in statuses else "なし"
    by_case = {row["case"]["name"]: row for row in rows}
    contrasts = {}
    for name in ("production", "comparison"):
        small = by_case["dependency-high"][name]["status"]
        control = by_case["equal-high"][name]["status"]
        contrasts[name] = dict(small=small, control=control,
                               acceptanceDiffers=(small == "rejected") if control == "accepted"
                               and small in ("accepted", "rejected") else None)
    terminals_ready = all(contrasts[name]["acceptanceDiffers"] is not None for name in contrasts)
    fp._write(args.output / "summary.json", dict(
        head=HEAD, capture=fp._reference(args.capture, args.capture / "capture.json"),
        surfaceSha256=fp.digest(args.surface), solverSha256=fp.digest(args.solver),
        p1=result, contrasts=contrasts, terminalsReady=terminals_ready, cases=rows))
    print(f"P1 違反 {result}（倍率 10 の終端。倍率 1 の結果は別）", flush=True)
    return 1 if result == "あり" else 0 if result == "なし" and terminals_ready else 2


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    stages = parser.add_subparsers(dest="stage", required=True)
    for name, parameters in (("capture", ("rust", "writer")), ("lean", ("capture", "surface", "solver"))):
        stage = stages.add_parser(name)
        for arg in ("repo", "output", *parameters):
            stage.add_argument("--" + arg, type=Path, required=True)
    args = parser.parse_args()
    for field, val in vars(args).copy().items():
        if isinstance(val, Path):
            setattr(args, field, val.resolve(strict=field != "output"))
    require(not args.output.is_relative_to(args.repo), "出力は作業木の外に置く")
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    actual = subprocess.check_output(["git", "-C", args.repo, "rev-parse", "HEAD"], env=env, text=True).strip()
    require(actual == HEAD, "実行 HEAD が異なる")
    require(not os.environ.get("BENITOITE_FORMAL_LAKE_WRAPPER"), "lake のラッパーは使わない")
    sys.path.insert(0, str(args.repo / "scripts/check"))
    import formal_plan as fp
    cases = fp._read(HERE / "cases.json")
    if args.stage == "capture":
        capture(fp, args, cases)
        return 0
    os.chdir(args.repo)
    return run_lean(fp, args, cases)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"定数の探りを完了できなかった: {error}")
