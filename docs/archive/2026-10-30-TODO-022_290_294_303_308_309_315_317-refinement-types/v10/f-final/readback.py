#!/usr/bin/env python3
"""固定した部分の照合と、検証済み全比較からの報告の抽出。"""

import argparse
from collections import Counter
from pathlib import Path
import hashlib
import re
import runpy
import subprocess
import sys

from draft import (ADOPTED, CHANGE, NODES, ROOT, assignments, bound_plan, build_pairs, expected_rows,
                   default_steps, f, git, require, roster, zip_equal)
from interval_artifacts import InputDocument, input_rows
from observe import tree, write
from retry import policy


def passed(path):
    status = f._read(path)
    require(status["state"] == "finished" and type(status["exit"]) is int and status["exit"] == 0,
            "前の段が成功していない")
    return status


def final_status(path, phase, merged):
    command = passed(path)["command"]
    names = {"merge": ("--plan", "--input", "--results", "--output"), "verify": ("--plan", "--output")}[phase]
    require(len(command) == 4 + 2 * len(names) and Path(command[1]).name == "check-formal.sh"
            and command[2] == phase and tuple(command[3:-1:2]) == names
            and command[-1] == "--final" and Path(command[-2]) == merged,
            f"{phase}: 同じ出力への --final の実行記録ではない")
    return command


def old_fingerprints():
    # 四組目の保管資料は前後差の左辺にのみ使う。起動台本から値を写さない。
    decision = CHANGE / "r50/r50.20-acceptance/acceptance-results.md"
    text = decision.read_text()
    tick = chr(96)
    checksum = f"{tick}([0-9a-f]{{64}}){tick}"
    [plan_sha] = re.findall(r"^\| 計画の SHA-256[^|]*\| " + checksum, text, re.M)
    [(run_bytes, run_sha)] = re.findall(r"^\| 合成の .*?\| ([0-9,]+) バイト \| " + checksum, text, re.M)
    return plan_sha, run_bytes, run_sha


def old(root):
    plan_sha, run_bytes, run_sha = old_fingerprints()
    plan_path, result = root / "execution-plan.json", root / "results.json"
    require(f.digest(plan_path) == plan_sha, "保存した旧計画の SHA-256 が異なる")
    require(result.stat().st_size == int(run_bytes.replace(",", "")) and f.digest(result) == run_sha,
            "保存した旧合成のバイト数または SHA-256 が異なる")
    ref = f._read(result)
    require(ref["planSha256"] == plan_sha, "旧合成は旧計画を指していない")
    chosen = f._unique(ref["parts"], lambda r: (r["machine"], r["id"]), "旧合成の部分")
    for row in chosen.values():
        path = f._file(root, row["resultPath"])
        require(f.digest(path) == row["sha256"], f"旧部分の SHA-256 が異なる {row['id']}")
    print(f"旧計画 {plan_path.stat().st_size} B {plan_sha}、旧合成 {run_bytes} B {run_sha}、参照 {len(chosen)} 部分")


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
    require(config["seed"] == 0 and config["exchangeVersions"]["corpus"] == 21,
            "先行照合の生成条件が異なる")
    # Rust の仮想単一ファイルの入口と、製品の既定値を corpus の外の追跡ソースで固定する。
    writer = ROOT / "crates/benitoite/tests/desugar_export.rs"
    definition = ROOT / "crates/benitoite/src/proof/query.rs"
    default = default_steps()
    refs = {ref["path"]: ref for ref in plan["artifacts"]}

    def material(name):
        ref = refs[name]
        return f._file(bundle, f._artifact(bundle, ref)), ref

    corpus, corpus_ref = material("named-programs-corpus.json")
    keys = {f._input_key(key) for unit in units.values() if unit["stage"] == "surface-all" for key in unit["keys"]}
    require(keys == roster()[1].keys(), "準備後の表層の鍵が固定目録と異なる")
    report = audit_body_values(input_rows(corpus), material, default, keys)
    report["external"] = scan_exchanges(bundle, refs.values(), config)
    expected_external(report["external"], roster()[1])
    report.update(planSha256=f.digest(plan_path), head=plan["head"], corpus=corpus_ref,
                  expectationSources=[f._reference(ROOT, path) for path in
                                      (writer, definition, ROOT / "crates/benitoite/src/pipeline.rs")],
                  scope="生成の仮想一ファイルの既定と、観測した root の通常関数の値だけ",
                  inventoryVerified=False)
    require(not output.exists(), "先行照合の報告は上書きしない")
    write(output, report)
    require(not report["differences"], f"先行照合の上限不一致 {len(report['differences'])} 件（{output}）")
    print(f"生成の通常関数の上限を {report['counts']['matched']} 本体で照合。独立の本体目録は未照合。")


def review(root, plan_path, phase):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, _ = f._plan(plan, None)
    assignments(units, root / "parts.tsv")
    decision = f._read(root / f"{phase}-decision.json")
    linked = {"planSha256": plan_path, "bodyLimitsSha256": root / "body-limits.json",
              "partsSha256": root / "parts.tsv", "scriptSha256": root / "scripts.tree.json"}
    allocation = f._read(root / "allocations.json")
    require(allocation["planSha256"] == f.digest(plan_path)
            and allocation["partsSha256"] == f.digest(root / "parts.tsv"), "配分の出力が計画または一覧と異なる")
    if phase == "worker":
        policy(decision)
        linked["pilotDecisionSha256"] = root / "pilot-decision.json"
    require(all(decision[key] == f.digest(path) for key, path in linked.items()),
            "起動判断は同じ計画・台本・部分配分を指していない")
    partial = f._read(root / "body-limits.json")
    require(partial["head"] == plan["head"] and partial["planSha256"] == f.digest(plan_path)
            and partial["differences"] == [] and partial["counts"]["matched"] > 0,
            "上限の先行照合が成功していないか計画が異なる")
    require(all(isinstance(decision[k], str) and decision[k].strip()
                for k in ("reviewer", "date", "scopeDecision", "timing")),
            "実行範囲と時間の起動判断がそろっていない")


def pilot_ready(path):
    passed(path)
    status = f._read(path)
    cap = 64 * 1024**3
    require(status["scopeMemoryMaxBytes"] == cap and status["scopeSwapMaxBytes"] == 0,
            "小試行の外側の実効上限が 64 GiB、swap 0 でない")
    peak = status["scopePeakBytes"]
    require(type(peak) is int and 0 < peak <= cap, "小試行の scope の最大値がないか上限を超えた")


def no_reuse(directory, part):
    forbidden = {f._ADOPTION, "reuse.json", "reuse-manifest.json"}
    require(not any((directory / name).exists() or (directory / name).is_symlink() for name in forbidden)
            and all(Path(ref["path"]).name not in forbidden for ref in part["artifacts"]),
            f"旧結果・旧入力の再利用 {part['id']}")


def sources(plan_path, parts_path, roots):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, tools = f._plan(plan, None)
    table = assignments(units, parts_path)
    expected = {(row["machine"], key) for key, row in table.items() if row["wave"] != "final"}
    builds = build_pairs(plan, units, {k: row for k, row in table.items() if row["wave"] != "final"})
    counts = Counter()
    sha = f.digest(plan_path)
    for node, root in zip_equal(NODES, roots):
        require(not any((root / name).exists() for name in ("run-worker.lock", "reuse", "failed")),
                f"{node}: 未終了、または受信先に別の試行・再利用がある")
        for path in root.rglob("part.json"):
            key = path.parent.name
            unit = units[key]
            build = f._is_build_stage(unit["stage"])
            relative = f"machines/{node}/{key}/part.json" if build else f"{key}/part.json"
            part = f._read(f._file(root, relative))
            require(path == root / relative and part["planSha256"] == sha
                    and all(part[k] == unit[k] for k in f._UNIT_FIELDS),
                    f"{node}: 配置、段または計画が違う {key}")
            require(f._part_environment(part, unit, plan, tools)[0] == node, f"{node}: 機械が違う {key}")
            f._exit(part["exit"])
            no_reuse(path.parent, part)
            counts[node, key] += 1
    require(counts == dict.fromkeys(expected | builds, 1), "受信結果に部分・ビルドの欠落、余分または重複")
    print(f"非ビルド {len(expected)} 部分、実行時ビルド {len(builds)} 組を確認")


def projected(row_key):
    # 四欄のキーは行の識別に使う。入力を引くときだけ二欄を取り出す。
    return f._input_key({name: row_key[name] for name in ("group", "input")})


EXTERNAL_REASONS = {
    "externaltype": re.compile(r"external[\s_-]*type", re.I),
    "externalfunction": re.compile(r"external[\s_-]*(?:function|fn)", re.I),
}


def reason_values(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, list):
        for item in value:
            yield from reason_values(item)
    elif isinstance(value, dict):
        for key, item in value.items():
            yield key
            yield from reason_values(item)


def exclusion(found, key, source, detail):
    if not detail:
        return
    values = list(reason_values(detail))
    labels = sorted(label for label, pattern in EXTERNAL_REASONS.items()
                    if any(pattern.search(value) for value in values))
    if any("external" in value.lower() and not any(pattern.search(value) for pattern in EXTERNAL_REASONS.values())
           for value in values):
        labels.append("externalUnclassified")
    found.append(dict(key=key, source=source, detail=detail, external=labels))


def exchange_exclusions(item, source, found):
    key = dict(group=item["group"], input=item["name"], kind="program", name=None)
    exclusion(found, key, source, item["excluded"])
    for definition in item["definitions"]:
        if "outOfScope" in definition["scope"]:
            elements = definition["scope"]["outOfScope"]["elements"]
            require(isinstance(elements, list) and elements and all(isinstance(e, str) for e in elements),
                    f"{key}: 交換の outOfScope.elements が不正")
            exclusion(found, dict(key, kind="unconverted", name=definition["name"]), source, elements)


def checked_exclusions(found):
    by_reason = {label: sorted({f._row_key(row["key"]) for row in found if label in row["external"]},
                               key=repr) for label in (*EXTERNAL_REASONS, "externalUnclassified")}
    require(not any(by_reason.values()),
            f"旧来の外部の除外 {by_reason}、具体の理由 {[row for row in found if row['external']]}")
    return dict(counts={k: len(v) for k, v in by_reason.items()}, reasons=found)


def scan_exchanges(bundle, artifacts, config):
    excluded, positives = [], []
    for ref in artifacts:
        relative = ref["path"]
        name = Path(relative).name
        if name not in {"named-programs-corpus.json", *(f"{stem}-corpus.json" for stem in f._NAMED_INPUTS)}:
            continue
        source = f._file(bundle, f._artifact(bundle, ref))
        f._exchange_version(source, "corpus", config, InputDocument(source).header)
        for item in input_rows(source):
            exchange_exclusions(item, relative, excluded)
            if item.get("externals"):
                positives.append(dict(key=dict(group=item["group"], input=item["name"]), source=relative,
                                      externals=item["externals"],
                                      definitions=[r["name"] for r in item["definitions"]]))
    report = checked_exclusions(excluded)
    report["externalDeclarations"] = positives
    return report


def expected_external(exchange, known):
    # 承認済みの入口の固定目録に載る、準備済みの束の宣言を起点にする。
    rows = f._unique([r for r in exchange["externalDeclarations"] if r["source"] == "named-programs-corpus.json"],
                     lambda row: f._input_key(row["key"]), "準備済み外部宣言の入力")
    require(rows and rows.keys() <= known.keys(), "準備済みの束に外部宣言の入力がないか固定目録の外にある")
    return {key: row["externals"] for key, row in rows.items()}


def external_programs(exchange, known, positives):
    expected = expected_external(exchange, known)
    found = f._unique(positives, lambda row: f._input_key(row["key"]), "外部宣言の表層の正例")
    require(expected.keys() == found.keys(), f"外部宣言の受理に欠落・余分 {sorted(expected.keys() ^ found.keys())}")
    for key, row in found.items():
        require(row["externals"] == expected[key] and row["accepted"], f"{key}: 外部宣言または元の program の受理が違う")


def hand_written_external(root):
    rel = "formal/Benitoite/Exchange/FormatExamples.lean"
    path = ROOT / rel
    document = path.read_text().splitlines()
    guards = ["#guard checked nestedHeader 0 (rows nestedHeader nestedUses)",
              "#guard checked pureHeader 1 (rows nestedHeader nestedUses)"]
    require(all(guard in document for guard in guards), "手書き交換の外部の正例がない")
    manifest = root / "hand-written-external.tree.json"
    require(f._read(manifest) == tree(ROOT, [rel]), "手書き交換の原本が局所対照の指紋と違う")
    status_path = root / "logs/mpgz690edgew/hand-written-external/status.json"
    status = passed(status_path)
    plan = f._read(root / "merged/execution-plan.json")
    require(status["command"] == ["python3", "-B", str(Path(__file__).with_name("controls.py")),
                                  "hand-written", str(root / "prep/execution-plan.json")],
            "候補の手書き交換を検査したコマンドではない")
    require(f.digest(root / "prep/execution-plan.json") == f.digest(root / "merged/execution-plan.json"),
            "手書き交換の計画は合成と異なる")
    return dict(source=f._reference(ROOT, path), guards=guards, status=f._reference(root, status_path),
                report=f._reference(root, status_path.with_name("stage.log")), head=plan["head"])


# 区間の manifest の除外は、候補の試験 export_interval_manifest の期待で照合する。R50.11 の
# interval-check.py は R50.12 で依存する関数型の除外を戻す前の件数（outsideDependentFunction 17 件、
# 計 19 件）を固定しており、V10 の候補の資料には当てはまらない（V10.09 の部分の締めの 6 回目の停止）。
# 同じ構造の検査と外部の別本体の観測を、計画の HEAD の試験のソースから読んだ期待で行う。
INTERVAL_TEST = "crates/benitoite/tests/desugar_export/interval.rs"
INTERVAL_EXCLUDED = {
    "golden:testdata/eval/range-selection-waits.bnt": [
        (".main", ["outsideRangeVariable"], [".main"])],
    "golden:testdata/eval/tester-outside-refinement.bnt": [
        (".show", ["outsideGeneratedTester"], [".show"]),
        (".main", ["outsideGeneratedTester"], [".main", ".main%body:16:0"])],
}
INTERVAL_EXTERNAL = {
    "testdata/external/resource": {".createMany": 1, ".main": 1},
    "testdata/external/wit-docs-declarations": {".main": 1},
    "testdata/packages/json-wasm-same": {".compare": 2, ".pointers": 3},
    "testdata/packages/wasm-regex-same": {
        f"WasmRegex.Pattern.{m}": 1 for m in ("compile", "isMatch", "find", "findAll", "replaceAll", "count")},
}


def interval_expectation(head):
    """計画の HEAD の試験のソースから除外の期待を読み、上の固定値と一致することを確かめる。"""
    require(f._sha(head, 40), "区間の試験を読む HEAD が不正")
    source = git("show", f"{head}:{INTERVAL_TEST}").decode()
    found = re.findall(r"let expected = match name \{\n(.*?)\n\s*_ => Vec::new\(\),", source, re.S)
    require(len(found) == 1, "候補の区間の試験の期待の形が違う")
    chunks = re.split(r'(?m)^\s*"([^"\n]+)" => ', found[0])
    require(not chunks[0].strip(), "候補の区間の試験の期待の形が違う")
    parsed = {}
    for name, body in zip(chunks[1::2], chunks[2::2]):
        rows = re.findall(r'\("(\.\w+)", \["(\w+)"\]\)', body)
        # 理由が二つ以上の組など、読めない組を落とさない。
        require(len(rows) == body.count('("'), f"{name}: 候補の区間の試験の除外の組を読めない")
        parsed[f"golden:{name}"] = [(d, [r]) for d, r in rows]
    require(parsed == {k: [(d, r) for d, r, _ in v] for k, v in INTERVAL_EXCLUDED.items()}
            and 'vec![".main", ".main%body:16:0"]' in source
            and 'name.ends_with("tester-outside-refinement.bnt") && definition == ".main"' in source,
            f"候補の区間の試験の除外の期待が固定値と違う {parsed}")
    return dict(path=INTERVAL_TEST, commit=head, sha256=hashlib.sha256(source.encode()).hexdigest())


def interval_check(output):
    """R50.11 の interval-check.py と同じ構造と外部の別本体を、候補の試験の除外の期待で照合する。"""
    summary = f._read(output / "interval-summary.json")["inputs"]
    materials = f._read(output / "interval-material.json")["inputs"]
    observations = f._read(output / "interval-observations.json")["inputs"]
    checked = [i for i in summary if i["checker"] == "succeeded"]
    failed = [i for i in summary if i["checker"] != "succeeded"]
    require(len(summary) == 18 and len(checked) == len(materials) == len(observations) == 17
            and [(i["name"], i["checker"], i["excluded"]) for i in failed] == [("invalid", "failed", [])],
            "区間の manifest の入力数または検査器の成否が違う")
    keys = {f"{i['group']}:{i['name']}" for i in checked}
    material = {i["name"]: i for i in materials}
    observed = {i["name"]: i for i in observations}
    require(len(keys) == 17 and keys == material.keys() == observed.keys(), "区間の資料と観測の入力が違う")
    for item in checked:
        key = f"{item['group']}:{item['name']}"
        want = INTERVAL_EXCLUDED.get(key, [])
        require(item["enumerationComplete"] is True
                and item["excluded"] == [dict(definition=d, reasons=r, bodies=b) for d, r, b in want]
                and item["counts"]["excludedDefinitions"] == str(len(want))
                and item["counts"]["excludedBodies"] == str(sum(len(b) for _, _, b in want)),
                f"{key}: 区間の除外が候補の試験の期待と違う")
    lines = []
    for src, roots in INTERVAL_EXTERNAL.items():
        key = f"golden:{src}"
        definitions = {d["name"]: d for m in material[key]["modules"] for d in m["definitions"]}
        for root, count in roots.items():
            typed = definitions[root]
            require(isinstance(typed["params"], list) and typed["type"] and typed["types"] and typed["body"],
                    f"{src} {root}: 区間の資料に型付きの本体がない")
            names = [b["definition"] for b in observed[key]["bodies"]
                     if b["definition"] == root or b["definition"].startswith(root + "%body:")]
            require(len(names) == count and root in names, f"{src} {root}: 区間の別本体の観測数が違う")
            lines.append(f"{src} {root} typed observed {','.join(names)}")
    excluded = sum(len(v) for v in INTERVAL_EXCLUDED.values())
    lines.append(f"inputs={len(summary)} checkerSucceeded={len(checked)} excludedDefinitions={excluded}")
    return lines


def interval_positive(merged, interval, head):
    expectation = interval_expectation(head)
    lines = interval_check(interval)
    require(any(" typed observed " in line and "%body:" in line for line in lines),
            "外部を含む定義の別本体の観測がない")
    return dict(source=interval.relative_to(merged).as_posix(),
                sources=[f._reference(merged, interval / name) for name in
                         ("interval-summary.json", "interval-material.json", "interval-observations.json")],
                report=lines, exclusionExpectation=expectation)


NAMED_LINE = re.compile(r"^named programs: (\d+) inputs, (\d+) definitions, (\d+) coverage entries agree$", re.M)
SURFACE_LINE = re.compile(r"^program surface counts: (.+) agree with the fixed counts$", re.M)


def named_counts(log_text, data, known):
    """named-final の元報告の件数を、実行結果とは独立した交換の固定目録から数えた母集団と照合する。"""
    want = (len(known), sum(row["definitions"] for row in known.values()),
            sum(sum((row["coverage"] or {}).values()) for row in known.values()))
    observed = [tuple(map(int, row)) for row in NAMED_LINE.findall(log_text)]
    require(observed == [want], f"named-final の元報告の件数が固定目録と違う {observed} != {want}")
    lines = SURFACE_LINE.findall(log_text)
    require(len(lines) == 1, "named-final の表層バッチの件数の行がない")
    groups = f._unique([field.split() for field in lines[0].split(", ")], lambda fields: fields[0],
                       "named-final の群")
    fixed = data["programReports"]["surfaceCounts"]
    require(groups == {g: [g, str(c["matched"]), "matched"] for g, c in fixed.items()},
            "named-final の表層バッチの件数が固定目録と違う")
    return dict(zip(("inputs", "definitions", "coverage"), want))


def attempt_history(merged, selection, ledger):
    identifier = selection["id"]
    attempts = selection["attempts"]
    require(1 <= len(attempts) <= 2, f"{identifier}: 走り直しは一回だけ")
    for attempt in attempts:
        f._artifact(merged, {k: attempt[k] for k in ("path", "bytes", "sha256")})
    adopted = attempts[-1]
    require(adopted["path"] == selection["resultPath"] and adopted["sha256"] == selection["sha256"]
            and adopted["outcome"] == "passed", f"{identifier}: 採用側と試行の連鎖が異なる")
    if len(attempts) == 1:
        require(adopted["rerunOf"] is None, f"{identifier}: 初回の試行がない")
        return None
    first = attempts[0]
    require(identifier in ledger and first["outcome"] == "failed" and first["rerunOf"] is None
            and adopted["rerunOf"] == first["sha256"], f"{identifier}: 初回失敗の承認または試行の連鎖が異なる")
    receipt = ledger[identifier]
    approval = receipt["approval"]
    require((approval["partSha256"], approval["cause"], approval["fix"], receipt["adoptedSha256"]) ==
            (first["sha256"], first["cause"], first["fix"], adopted["sha256"]),
            f"{identifier}: 合成の試行と承認・採用の指紋が違う")
    part = f._read(merged / first["path"])
    return dict(id=identifier, machine=selection["machine"], attempts=len(attempts), outcome=first["outcome"],
                cause=first["cause"], fix=first["fix"], reviewer=approval["reviewer"], date=approval["date"],
                counts=f._counts(part["rows"]), exit=part["exit"], initial=first["path"], adopted=adopted["path"])


def above_expected(path):
    legacy = f._read(path)
    keys = {f._input_key(row["key"]) for row in legacy}
    require(len(legacy) == len(keys) == 4 and ADOPTED not in keys, "旧の上限超過四入力の鍵が違う")
    return keys | {ADOPTED}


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


def summarize(merged, output, merge_status, verify_status, parts_path=None):
    merge_command = final_status(merge_status, "merge", merged)
    verify_command = final_status(verify_status, "verify", merged)
    require(merge_command[4] == verify_command[4], "merge と verify の計画が異なる")
    require(f.digest(Path(verify_command[4])) == f.digest(merged / "execution-plan.json"),
            "merge と verify の計画が公開した計画と異なる")
    plan_path = merged / "execution-plan.json"
    plan, result = f._read(plan_path), f._read(merged / "results.json")
    units, _ = f._plan(plan, None)
    full = plan["profile"] == "full"
    if full:
        bound_plan(plan)
        require(parts_path is not None, "候補の部分配分が必要")
        table = assignments(units, parts_path)
    else:
        require(parts_path is None and not f._distributed(plan), "小規模の単機計画だけを対照に使う")
        table = {key: {"machine": None} for key in units}
    sha = f.digest(plan_path)
    require(result["planSha256"] == sha and result["head"] == plan["head"]
            and result["judgment"]["reused"] == [] and "reuse" not in result
            and not (merged / "reuse").exists(), "最終状態が異なるか引用がある")
    ledger = f._read(merged.parent / "retry-ledger.json") if full else {}
    histories = []
    totals = Counter(dict.fromkeys(f._COUNTS, 0))
    counts, production, term, outside, excluded = Counter(), [], Counter(), [], []
    batch_counts = {}
    external_positive = []
    independent_non_top = []
    bundle = merged / "bundle"
    materials = f._unique(plan["artifacts"], f._artifact_path, "束の資料")
    exchange = scan_exchanges(bundle, materials.values(), plan["config"])
    planned_totals = f._root_manifests(merged, plan, result)
    manifests = tree(merged, ["manifests"])
    require({r["path"] for r in manifests} == {f"manifests/{name}" for name in planned_totals},
            "三区画の manifest が異なる")
    for name, report in planned_totals.items():
        require(f._read(merged / "manifests" / name) == report, f"manifest の内容が異なる {name}")
        for ref in report["artifacts"]:
            f._artifact(merged, ref)
    build_counts = Counter()
    f._unique(result["parts"], lambda row: f._selection_key(units, row, f._distributed(plan)), "最終の部分")
    above_rows, part_rows, c16, by_part, non_top, c16_rows = [], [], [], {}, {}, []
    bins = dict(initial=Counter(), rechecked=Counter())
    for selection in result["parts"]:
        key = selection["id"]
        path = f._file(merged, selection["resultPath"])
        by_part[key] = path
        require(f.digest(path) == selection["sha256"], f"部分の SHA-256 が異なる {key}")
        part = f._read(path)
        f._exit(part["exit"])
        no_reuse(path.parent, part)
        require(part["planSha256"] == sha and all(part[k] == units[key][k] for k in f._UNIT_FIELDS),
                f"部分の計画・鍵が異なる {key}")
        history = attempt_history(merged, selection, ledger)
        if history is not None:
            histories.append(history)
        observed_counts = f._counts(part["rows"])
        require(observed_counts == part["counts"], f"{key}: 行から求めた部分の件数が違う")
        totals.update(observed_counts)
        env = part["environment"]
        part_rows.append(dict(id=key, machine=env["worker"], wallSeconds=part["wallNanos"]/1e9,
                              exit=part["exit"], attemptCount=len(selection["attempts"]), initialFailure=history, memoryLimitBytes=env["memoryLimitBytes"],
                              peakRssBytes=env["peakRssBytes"], artifact=selection["resultPath"], sha256=selection["sha256"], planSha256=sha))
        require(env["worker"] == selection.get("machine"), f"部分の機械が合成と異なる {key}")
        if f._is_build_stage(units[key]["stage"]):
            build_counts[env["worker"], key] += 1
            continue
        require(env["worker"] == table[key]["machine"], f"実際の割り当てが異なる {key}")
        counts[key] += 1
        rows = part["rows"]
        indexed = f._unique(rows, lambda row: f._row_key(row["key"]), f"{key} の行")
        require(indexed.keys() == set(map(f._row_key, units[key]["rowKeys"])), f"{key}: 行の鍵に欠落または余分")
        for row in rows:
            term["unknown"] += "unknown" in f._terminal_statuses(row)
            term["p1Violations"] += f._is_p1_violation(row)
            if row["comparison"] in ("excluded", "notComparable"):
                exclusion(excluded, row["key"], f"{key}/rust", row["rust"]["detail"])
                # program の Lean 側は対象外のカタログ名と照合した後で数える。
                if part["stage"] != "surface-all" or row["key"]["kind"] != "program":
                    exclusion(excluded, row["key"], f"{key}/lean", row["lean"]["detail"])
                exclusion(excluded, row["key"], f"{key}/reason", row["reason"])
        if key == "budget-whole-inner-0000" or units[key]["stage"] == "surface-all":
            c16.append(path)
            c16_rows.extend(dict(row, part=key) for row in rows if row["rust"]["status"] == "rejected")
        if part["stage"] in f._NAMED_STAGES:
            stem = f._NAMED_STAGES[part["stage"]]
            for tool in ("desugarDiff", "surfaceCheckAll"):
                # 非 Top は先行段の受理の印（_REPORTS の surfaceCheck の報告）ではなく、脱糖とバッチが出す報告に
                # 記録される（V10.09 の部分の締めの counts.py と同じ）。固定の件数との一致は段の
                # check_named.py が確かめ、ここでは値を原報告から読んで残す。
                source = path.parent / "data/desugar" / f"{stem}-{tool}-report.json"
                value = f._read(source)["nonTopRanges"]
                require(f._nat(value), f"{source}: 独立入口の非 Top の値が不正")
                independent_non_top.append(dict(entry=part["stage"], tool=tool, value=value,
                                                report=f._reference(merged, source)))
        if part["stage"] != "surface-all":
            continue
        directory = path.parent
        surface = f._read(directory / "surface-report.json")
        require("reuseSha256" not in surface and not surface.get("reused"), f"旧入力を再利用した部分 {key}")
        require([row["key"] for row in surface["inputs"]] == units[key]["keys"], f"{key}: 表層入力の順が違う")
        program = f._unique([row for row in rows if row["key"]["kind"] == "program"],
                            lambda row: projected(row["key"]), f"{key} の入力別 program 行")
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
            exclusion(excluded, row["key"], f"{key}/scope.json", outcome["rustExcluded"])
            if outcome["outsideNames"]:
                require(row["lean"]["status"] == "outOfScope" and row["lean"]["detail"] == outcome["outsideNames"],
                        f"{pair}: カタログでの対象外と表層の詳細が一致しない")
                outside.append(dict(key=outcome["key"], names=outcome["outsideNames"]))
            elif row["comparison"] in ("excluded", "notComparable"):
                exclusion(excluded, row["key"], f"{key}/lean", row["lean"]["detail"])
            if outcome["rustExcluded"] or outcome["outsideNames"]:
                require(pair not in children and pair not in runs, f"対象外に判定がある {pair}")
                production.append(dict(key=outcome["key"], part=key, reason=row["reason"], production=None))
                continue
            require(row["rust"]["status"] == "accepted", f"比較対象が Rust の受理でない {pair}")
            files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
            original = f._read(dest / "program/report-0.json")
            initial = original["result"] == {"ok": True}
            final = outcome["original"]["result"] == {"ok": True}
            prod = None
            if full:
                prod = f._production_result(directory, dest, outcome["key"], files, plan["config"], children.pop(pair))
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
                       productionReport=artifact(dest / "production.json") if full else None,
                       productionExit=(0 if prod else 1) if full else None, exchange=[artifact(item) for item in files])
            production.append(rec)
            if proof:
                above_rows.append(dict(rec, proofs=proof))
            batch = f._read(f._file(directory, f._artifact(directory, outcome["batch"]["report"])))
            rec["batchNonTopRanges"] = batch["nonTopRanges"]
            rec["batchReport"] = artifact(directory / outcome["batch"]["report"]["path"])
            non_top[key] = non_top.get(key, 0) + rec["batchNonTopRanges"]
            observed = Counter()
            for raw in batch["outcomes"]:
                row_key = dict(group=raw["group"], input=raw["input"], kind=raw["kind"], name=raw["definition"])
                require(projected(row_key) == pair, f"{row_key}: 別入力のバッチ行")
                if raw.get("standardBody") is not True:
                    wire = f._row_key(row_key)
                    require(wire in indexed and wire not in batch_counts, f"{wire}: 未登録または重複のバッチ行")
                    category = raw["category"]
                    require(indexed[wire]["batch"]["category"] == category, f"{wire}: バッチの分類が異なる")
                    batch_counts[wire] = category
                    observed["outOfScope" if category == "unconverted" else category] += 1
                    exclusion(excluded, row_key, f"{key}/surfaceCheckAll", raw.get("reasons"))
            require(dict.fromkeys(batch["counts"], 0) | dict(observed) == batch["counts"], f"{pair}: バッチの件数が異なる")
            [item] = f._read(files[0])["inputs"]
            exchange_exclusions(item, files[0].relative_to(merged).as_posix(), excluded)
            if item["externals"]:
                external_positive.append(dict(key=outcome["key"], externals=item["externals"],
                                              accepted=row["comparison"] == "matched" and row["lean"]["status"] == "accepted" and final,
                                              exchange=artifact(files[0]),
                                              original=artifact(dest / "program/report-0.json"),
                                              variants=[dict(r["entry"], report=f._reference(merged, directory / r["final"]["path"]))
                                                        for r in surface["proofRuns"] if f._input_key(r["key"]) == pair],
                                              batch=artifact(directory / outcome["batch"]["report"]["path"])))
        require(not children and not runs, f"予定外の子または交換 {key}")
    require(counts == dict.fromkeys(table, 1), "最終の部分に欠落または重複")
    needed = build_pairs(plan, units, table) if full else set()
    require(build_counts == dict.fromkeys(needed, 1), "ビルドの欠落・余分・重複")
    if full:
        raw_counts = {key: dict(values) for key, values in bins.items()}
        require({phase: dict.fromkeys(f._PRODUCTION_BUCKETS.values(), 0) | raw_counts[phase]
                 for phase in bins} == result["productionLimit"], "倍率 1 の四分類が合成結果と異なる")
    require({row["id"] for row in histories} == ledger.keys(), "合成の試行に承認済みの走り直しの欠落または余分")
    require(dict(totals) == result["counts"], "行から求めた合成の件数が違う")
    for field in ("notReached", "preparationFailed", "mismatched"):
        term[field] = totals[field]
    require(not result["failed"] and not result["notReached"], "失敗・未到達の部分がある")
    require(not full or independent_non_top, "独立入口の非 Top の記録がない")
    require(not any(term[k] for k in ("unknown", "exchangeIncomplete", "p1Violations", "productionUnknown",
                                     "notReached", "preparationFailed", "mismatched")),
            f"全比較の終端に未完または不一致がある {dict(term)}")
    interval_report = hand_written = above_source = None
    if full:
        interval = by_part["interval-manifest-0000"].parent / "data/interval/manifest/manifest-interval"
        for path in sorted((merged / "bundle/interval").rglob("interval-manifest.json")):
            for item in input_rows(path):
                if not isinstance(item.get("excluded"), list):
                    continue
                for entry in item["excluded"]:
                    wire = dict(group=item["group"], input=item.get("input", item.get("name")),
                                kind="definition", name=entry["definition"])
                    require(wire["input"], "区間の除外理由の入力名がない")
                    exclusion(excluded, wire, path.relative_to(merged).as_posix(),
                              dict(reasons=entry["reasons"], bodies=entry["bodies"]))
        interval_report = interval_positive(merged, interval, plan["head"])
        hand_written = hand_written_external(merged.parent)
    external = checked_exclusions(excluded)
    named, de, expected_batches = None, None, {}
    if full:
        data, known = roster()
        external_programs(exchange, known, external_positive)
        approved_outside = {pair: names for pair, item in known.items()
                            if (names := item.get("p1Outside", data["p1OutsideByGroup"].get(pair[0], [])))}
        require(f._unique(outside, lambda row: f._input_key(row["key"]), "P1 の対象外").keys()
                == approved_outside.keys()
                and all(row["names"] == approved_outside[f._input_key(row["key"])] for row in outside),
                "P1 の対象外の実際の名前が固定目録と違う")
        live = {projected(row["key"]) for row in production}
        require(live == known.keys() and len(live) == len(production), "再読した表層の入力の鍵が固定目録と違う")
        planned = {f._row_key(r) for unit in units.values() if unit["stage"] == "surface-all"
                   for r in unit["rowKeys"] if r["kind"] != "program"}
        require(planned == batch_counts.keys(), "表層バッチの鍵に欠落または余分")
        expected_batches = data["programReports"]["surfaceCounts"]
        for group, fixed in expected_batches.items():
            got = Counter("outOfScope" if category == "unconverted" else category
                          for key, category in batch_counts.items() if key[0] == group)
            require(dict.fromkeys(fixed, 0) | dict(got) == fixed, f"{group}: 表層バッチの分類の件数が固定目録と違う {got}")
        expect_path = CHANGE / "k10/k10.08/aggregate/above-production.json"
        want = above_expected(expect_path)
        above_source = f._reference(ROOT, expect_path)
        require({f._input_key(row["key"]) for row in above_rows} == want,
                "製品上限を超えた入力の鍵が固定した見込みと違う")
        de = f._read(by_part["program-desugar-0000"].parent / "data/desugar/report.json")["nonTopRanges"]
        named_part = by_part["named-final-0000"]
        named_log = f._file(named_part.parent, f._read(named_part)["commandExits"][0]["artifact"]["path"])
        named = named_counts(named_log.read_text(), data, known)
    if full:
        api = runpy.run_path(str(CHANGE / "k10/k10.05/verify_adoption.py"))
        fixed = expected_rows()
        api["r60"].verify_c16(c16, api["c16_links"](list(fixed.values()), budget=True), {}, exact=True)
    require(not output.exists(), "再読の出力は上書きしない")
    out = output
    out.mkdir()
    write(out / "external.json", dict(exchange=exchange, exclusions=external, positive=external_positive,
                                         intervalPositive=interval_report, handWritten=hand_written))
    write(out / "stages.json", part_rows)
    write(out / "c16.json", c16_rows)
    write(out / "production.json", production)
    write(out / "above-production.json", above_rows)
    write(out / "summary.json", dict(
        planSha256=sha, parts=dict(planned=len(table), selected=len(counts), withBuilds=len(part_rows),
                    buildPairs=len(build_counts), usedBuildPairs=len(needed)),
        counts=dict(totals), failedAttempts=histories, terminal=dict(dict.fromkeys(("unknown", "exchangeIncomplete", "p1Violations",
                                                              "productionUnknown"), 0), **term),
        p1History=result["attemptP1Violations"], production=result.get("productionLimit"),
        aboveProductionInputs=len(above_rows), aboveProductionExpectation=above_source, outsidePrograms=outside,
        externalReasonRows=external["counts"], surfaceBatchCounts=expected_batches,
        c16=dict(exit=0 if full else None, rows=len(c16_rows)), manifests=manifests,
        nonTopRanges=dict(desugar=de, surfaceBatchByPart=non_top, namedIndependent=independent_non_top), namedFinal=named,
        s10Independent=dict(status="未照合" if full else "対照では対象外")))
    print("合成の再読を完了。独立 S10 は別に照合する。")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="action", required=True)
    actions = ((passed, ("status",)), (pilot_ready, ("status",)),
               (old, ("old_root",)), (body_limits, ("plan", "bundle", "output")),
               (review, ("root", "plan", "phase")),
               (sources, ("plan", "parts", "m1", "intel", "mpg")),
               (summarize, ("merged", "output", "merge_status", "verify_status", "parts_path")))
    for fn, fields in actions:
        sub = subparsers.add_parser(fn.__name__)
        for field in fields:
            sub.add_argument(field, type=str if field in {"phase", "node"} else Path, **({"nargs": "?"} if field == "parts_path" else {}))
        sub.set_defaults(run=fn, fields=fields)
    args = parser.parse_args()
    params = [getattr(args, field) for field in args.fields]
    if args.action == "sources":
        args.run(params[0], params[1], params[2:])
    else:
        args.run(*params)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, KeyError, ValueError, TypeError, AssertionError, subprocess.CalledProcessError) as error:
        sys.exit(f"V10 再読停止: {error}")
