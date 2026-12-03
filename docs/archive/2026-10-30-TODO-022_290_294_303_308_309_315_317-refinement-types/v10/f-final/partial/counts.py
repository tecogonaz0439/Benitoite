"""採用した原報告から件数を再計算する。合成の書式は作らない。"""

from collections import Counter, defaultdict
import hashlib
from pathlib import Path
import re
import runpy

from close import CANDIDATE, CHANGE, FIXES, HERE, MPG, READ, ROOT, f, git, require, status_at, write
from draft import ROSTER, roster
from interval_artifacts import input_rows
import readback as rb
from observe import tree


GOLDEN_BATCH_MATCHED = 1158
# 区間の manifest の除外の固定値は、候補 C の export_interval_manifest の試験が定める。R50.11 の
# interval-check.py は R50.12 で依存する関数型の除外を戻す前の件数（outsideDependentFunction 17 件、計 19 件）を
# 固定しており、候補 C の資料には当てはまらない。同じ構造の検査と外部の別本体の観測を、この試験の期待で行う。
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


def interval_expectation():
    """候補 C の試験のソースから除外の期待を読み、上の固定値と一致することを確かめる。"""
    source = git("show", f"{CANDIDATE}:{INTERVAL_TEST}").decode()
    [block] = re.findall(r"let expected = match name \{\n(.*?)\n\s*_ => Vec::new\(\),", source, re.S)
    chunks = re.split(r'(?m)^\s*"([^"\n]+)" => ', block)
    require(not chunks[0].strip(), "候補 C の区間の試験の期待の形が違う")
    parsed = {}
    for name, body in zip(chunks[1::2], chunks[2::2]):
        rows = re.findall(r'\("(\.\w+)", \["(\w+)"\]\)', body)
        # 理由が二つ以上の組など、読めない組を落とさない。
        require(len(rows) == body.count('("'), f"{name}: 候補 C の区間の試験の除外の組を読めない")
        parsed[f"golden:{name}"] = [(d, [r]) for d, r in rows]
    require(parsed == {k: [(d, r) for d, r, _ in v] for k, v in INTERVAL_EXCLUDED.items()}
            and 'vec![".main", ".main%body:16:0"]' in source
            and 'name.ends_with("tester-outside-refinement.bnt") && definition == ".main"' in source,
            f"候補 C の区間の試験の除外の期待が固定値と違う {parsed}")
    return dict(path=INTERVAL_TEST, commit=CANDIDATE, sha256=hashlib.sha256(source.encode()).hexdigest())


def interval_check(output):
    """R50.11 の interval-check.py と同じ構造と外部の別本体を、候補 C の除外の期待で照合する。"""
    summary = READ(output / "interval-summary.json")["inputs"]
    materials = READ(output / "interval-material.json")["inputs"]
    observations = READ(output / "interval-observations.json")["inputs"]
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
                f"{key}: 区間の除外が候補 C の試験の期待と違う")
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

def _exclusions(excluded, path, part):
    for row in part["rows"]:
        if row["comparison"] in ("excluded", "notComparable"):
            label = f"{part['id']}/{path.name}"
            rb.exclusion(excluded, row["key"], f"{label}/rust", row["rust"]["detail"])
            if part["stage"] != "surface-all" or row["key"]["kind"] != "program":
                rb.exclusion(excluded, row["key"], f"{label}/lean", row["lean"]["detail"])
            rb.exclusion(excluded, row["key"], f"{label}/reason", row["reason"])


def surface_part(run, path, part, report, batch_keys, excluded):
    directory = path.parent
    key = part["id"]
    program = f._unique([r for r in part["rows"] if r["key"]["kind"] == "program"],
                        lambda r: rb.projected(r["key"]), "入力別 program 行")
    indexed = {f._row_key(r["key"]): r for r in part["rows"]}
    surface = READ(directory / "surface-report.json")
    runs = defaultdict(list)
    for proof in surface["proofRuns"]:
        runs[f._input_key(proof["key"])].append(proof)
    children = f._unique([c for c in part["commandExits"] if f._production_child(part, run.plan["config"], c)],
                         lambda c: f._input_key(c["key"]), "製品上限の子")
    non_top = 0
    for pos, outcome in enumerate(surface["inputs"]):
        pair = f._input_key(outcome["key"])
        row = program[pair]
        dest = directory / f"input-{pos:04d}"
        rb.exclusion(excluded, row["key"], f"{key}/scope.json", outcome["rustExcluded"])
        if outcome["outsideNames"]:
            require(row["lean"]["status"] == "outOfScope" and row["lean"]["detail"] == outcome["outsideNames"],
                    f"{pair}: P1 の対象外の名前が原報告と違う")
            report["outside"].append(dict(key=outcome["key"], names=outcome["outsideNames"]))
        elif row["comparison"] in ("excluded", "notComparable"):
            rb.exclusion(excluded, row["key"], f"{key}/lean", row["lean"]["detail"])
        rec = dict(key=outcome["key"], part=key, production=None)
        report["production"].append(rec)
        if outcome["rustExcluded"] or outcome["outsideNames"]:
            rec["reason"] = row["reason"]
            continue
        require(row["rust"]["status"] == "accepted", f"{pair}: 比較対象が Rust の受理でない")
        files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
        original = dest / "program/report-0.json"
        final = outcome["original"]["result"] == {"ok": True}
        prod = f._production_result(directory, dest, outcome["key"], files, run.plan["config"], children.pop(pair))
        require(f._strict_result_status(READ(dest / "production.json")["result"]) != "unknown",
                f"{pair}: 製品上限の終端が unknown")
        rec.update(initial=READ(original)["result"] == {"ok": True}, rechecked=final, production=prod,
                   productionReport=run.ref(dest / "production.json"))
        over = []
        these_runs = runs.pop(pair)
        for proof in these_runs:
            ordered = rb.above(directory, proof)
            if ordered:
                over.append(dict(entry=proof["entry"], count=len(ordered), queries=ordered))
        if over:
            report["above-production"].append(dict(rec, proofs=over))
        batch_path = directory / f._artifact(directory, outcome["batch"]["report"])
        batch = READ(batch_path)
        require(f._nat(batch["nonTopRanges"]), f"{pair}: 表層バッチの非 Top の値が不正")
        rec.update(batchNonTopRanges=batch["nonTopRanges"], batchReport=run.ref(batch_path))
        non_top += batch["nonTopRanges"]
        got = Counter()
        for raw in batch["outcomes"]:
            raw_key = dict(group=raw["group"], input=raw["input"], kind=raw["kind"], name=raw["definition"])
            require(rb.projected(raw_key) == pair, f"{pair}: バッチの別入力の行")
            if raw.get("standardBody") is True:
                continue
            wire = f._row_key(raw_key)
            category = raw["category"]
            require(wire in indexed and wire not in batch_keys and indexed[wire]["batch"]["category"] == category,
                    f"{wire}: バッチ行の過不足・重複または分類差")
            batch_keys[wire] = category
            got["outOfScope" if category == "unconverted" else category] += 1
            rb.exclusion(excluded, raw_key, f"{key}/surfaceCheckAll", raw.get("reasons"))
        require(dict.fromkeys(batch["counts"], 0) | dict(got) == batch["counts"], f"{pair}: バッチの件数差")
        [item] = READ(files[0])["inputs"]
        rb.exchange_exclusions(item, run.ref(files[0])["path"], excluded)
        if item["externals"]:
            report["positive"].append(dict(key=outcome["key"], externals=item["externals"],
                accepted=row["comparison"] == "matched" and row["lean"]["status"] == "accepted" and final,
                exchange=run.ref(files[0]), original=run.ref(original), batch=run.ref(batch_path),
                variants=[dict(p["entry"], report=run.ref(directory / p["final"]["path"])) for p in these_runs]))
    require(not children and not runs, f"{key}: 予定外の子または交換")
    return non_top


def interval_evidence(run, path, excluded):
    for source in sorted((run.bundle / "interval").rglob("interval-manifest.json")):
        for item in input_rows(source):
            if isinstance(item.get("excluded"), list):
                for entry in item["excluded"]:
                    wire = dict(group=item["group"], input=item.get("input", item.get("name")),
                                kind="definition", name=entry["definition"])
                    require(wire["input"], "区間の除外理由の入力名がない")
                    rb.exclusion(excluded, wire, run.ref(source)["path"],
                                 dict(reasons=entry["reasons"], bodies=entry["bodies"]))
    interval = path.parent / "data/interval/manifest/manifest-interval"
    expectation = interval_expectation()
    lines = interval_check(interval)
    require(any(" typed observed " in line and "%body:" in line for line in lines), "区間の外部の別本体の観測がない")
    return dict(sources=[run.ref(interval / p) for p in
                         ("interval-summary.json", "interval-material.json", "interval-observations.json")],
                report=lines, exclusionExpectation=expectation)


def summarize(run, selected, bins):
    fixed, known = roster()
    report = {k: [] for k in ("outside", "production", "above-production", "positive")}
    excluded, batch_keys, c16, c16_rows, stages, independent = [], {}, [], [], [], []
    totals = Counter(dict.fromkeys(f._COUNTS, 0))
    surface_counts = Counter(dict.fromkeys(f._COMPARISONS, 0))
    terminal = Counter(dict.fromkeys(("unknown", "exchangeIncomplete", "p1Violations", "productionUnknown",
                                      "notReached", "preparationFailed", "mismatched"), 0))
    non_top, above_rounds = {}, set()
    programs = Counter()
    production = {tag: Counter(dict.fromkeys(f._PRODUCTION_BUCKETS.values(), 0)) for tag in ("initial", "rechecked")}
    for key, path in sorted(selected.items()):
        part = READ(path)
        rows = part["rows"]
        counts = f._counts(rows)
        require(counts == part["counts"], f"{key}: 採用した行の件数差")
        totals.update(counts)
        stages.append(dict(id=key, machine=part["environment"]["worker"], planSha256=run.sha, **run.ref(path)))
        _exclusions(excluded, path, part)
        terminal["unknown"] += sum("unknown" in f._terminal_statuses(r) for r in rows)
        terminal["p1Violations"] += len(f._p1_violations(rows))
        terminal["exchangeIncomplete"] += sum(p["assessment"]["status"] != "complete" for p in part["proofRuns"])
        stage = part["stage"]
        if stage in {"surface-all", "budget-whole-inner"}:
            c16.append(path)
            c16_rows.extend(dict(r, part=key) for r in rows if r["rust"]["status"] == "rejected")
        if stage in f._NAMED_STAGES:
            stem = f._NAMED_STAGES[stage]
            for tool in ("desugarDiff", "surfaceCheckAll"):
                # 非 Top は先行段の受理の印ではなく、脱糖とバッチが出す報告に記録される。
                source = path.parent / "data/desugar" / f"{stem}-{tool}-report.json"
                value = READ(source)["nonTopRanges"]
                require(f._nat(value), f"{source}: 独立入口の非 Top の値が不正")
                if stem == "named-declarations":
                    require(value == 17, f"{source}: 範囲付き宣言の非 Top の固定件数が違う")
                independent.append(dict(entry=stage, tool=tool, value=value, report=run.ref(source)))
        if stage == "surface-all":
            surface_counts.update(r["comparison"] for r in rows)
            for row in rows:
                if row["key"]["kind"] == "program":
                    rust, lean = f._terminal_statuses(row)
                    programs.update(("inputs", f"rust-{rust}", f"lean-{lean}"))
            non_top[key] = surface_part(run, path, part, report, batch_keys, excluded)
            above_rounds.update(f._external_round_entries(part["proofRuns"]))
            for tag, values in bins[key].items():
                production[tag].update(values)
    require(independent, "独立入口の非 Top の記録がない")
    f._require_external_rounds(above_rounds)
    terminal.update({k: totals[k] for k in ("notReached", "preparationFailed", "mismatched")})
    require(not any(terminal.values()), f"採用した比較の終端に未完または不一致がある {dict(terminal)}")
    require(f._unique(report["production"], lambda r: f._input_key(r["key"]), "表層の入力").keys() == known.keys(),
            "表層の入力の鍵が固定目録と違う")
    observed_outside = f._unique(report["outside"], lambda r: f._input_key(r["key"]), "P1 の対象外")
    require({k: v["names"] for k, v in observed_outside.items()} ==
            {k: names for k, item in known.items()
             if (names := item.get("p1Outside", fixed["p1OutsideByGroup"].get(k[0], [])))},
            "P1 の対象外の入力と名前が固定目録と違う")
    planned = {f._row_key(r) for u in run.units.values() if u["stage"] == "surface-all"
               for r in u["rowKeys"] if r["kind"] != "program"}
    require(batch_keys.keys() == planned, "表層バッチの鍵に欠落または余分がある")
    surface_batch = batch_counts(batch_keys, fixed["programReports"]["surfaceCounts"])
    expected_above = CHANGE / "k10/k10.08/aggregate/above-production.json"
    require({f._input_key(r["key"]) for r in report["above-production"]} == rb.above_expected(expected_above),
            "製品上限を超えた入力の鍵が固定した見込みと違う")
    exchange = rb.scan_exchanges(run.bundle, run.plan["artifacts"], run.plan["config"])
    rb.external_programs(exchange, known, report["positive"])
    interval = interval_evidence(run, selected["interval-manifest-0000"], excluded)
    external = rb.checked_exclusions(excluded)
    desugar = selected["program-desugar-0000"].parent / "data/desugar/report.json"
    value = READ(desugar)["nonTopRanges"]
    require(f._nat(value), "脱糖の非 Top の値が不正")
    api = runpy.run_path(str(CHANGE / "k10/k10.05/verify_adoption.py"))
    api["r60"].verify_c16(c16, api["c16_links"](list(rb.expected_rows().values()), budget=True), {}, exact=True)
    return {
        "summary": dict(planSha256=run.sha, counts=dict(totals), surfaceComparison=dict(surface_counts), surfacePrograms=dict(programs),
                        selectedPlanParts=len(selected), fixedDirectTests=len(FIXES), fixedDirectClippy=1,
                        terminal=dict(terminal), production=production, aboveProductionInputs=len(report["above-production"]),
                        aboveProductionExpectation=f._reference(ROOT, expected_above),
                        surfaceBatchCounts=surface_batch, outsidePrograms=report["outside"],
                        externalReasonRows=external["counts"], c16=dict(rows=len(c16_rows)),
                        nonTopRanges=dict(desugar=value, desugarReport=run.ref(desugar),
                                          surfaceBatchByPart=non_top, surfaceBatchTotal=sum(non_top.values()),
                                          namedIndependent=independent)),
        "stages": stages, "production": report["production"], "above-production": report["above-production"],
        "c16": c16_rows, "external": dict(exchange=exchange, exclusions=external,
                                        positive=report["positive"], intervalPositive=interval),
    }


def batch_counts(keys, fixed):
    require(set(k[0] for k in keys) == fixed.keys() and fixed["golden"]["matched"] == GOLDEN_BATCH_MATCHED,
            "表層バッチの群または golden の固定件数が違う")
    result = {group: dict.fromkeys(prescribed, 0) | dict(Counter(
        "outOfScope" if value == "unconverted" else value for k, value in keys.items() if k[0] == group))
              for group, prescribed in fixed.items()}
    require(result == fixed, f"表層バッチの分類の件数が固定目録と違う {result}")
    return result


def named_counts(run, path, part):
    fixed, known = roster()
    # named-final 自身が出す件数と同じ母集団を、実行結果とは独立した目録から数える。
    want = (len(known), sum(r["definitions"] for r in known.values()),
            sum(sum((r["coverage"] or {}).values()) for r in known.values()))
    require(want == (1938, 74092, 22535), f"named-final の固定目録の件数が V10.09 と違う {want}")
    [child] = part["commandExits"]
    log = path.parent / f._artifact(path.parent, child["artifact"])
    source = log.read_text()
    lines = re.findall(r"(?m)^named programs: (\d+) inputs, (\d+) definitions, (\d+) coverage entries agree$", source)
    require(lines == [tuple(map(str, want))], f"named-final の元報告の件数が固定目録と違う {lines} != {want}")
    [line] = re.findall(r"(?m)^program surface counts: (.+) agree with the fixed counts$", source)
    observed = f._unique([field.split() for field in line.split(", ")], lambda fields: fields[0], "named-final の群")
    fixed_counts = fixed["programReports"]["surfaceCounts"]
    require(observed == {g: [g, str(c["matched"]), "matched"] for g, c in fixed_counts.items()},
            "named-final の表層バッチの件数が固定目録と違う")
    batch = READ(run.root / "partial-result/summary.json")
    require(batch["planSha256"] == run.sha and batch["surfaceBatchCounts"] == fixed_counts,
            "部分から再計算した表層バッチの分類が named-final の期待と違う")
    return dict(zip(("inputs", "definitions", "coverage"), want), surfaceBatchCounts=fixed_counts,
                expectation=f._reference(ROOT, ROSTER), log=run.ref(log))


def controls(run):
    from controls import HAND_WRITTEN, expected

    dest = run.root / "partial-result/local-controls.json"
    require(dest.parent.is_dir() and not dest.exists() and not dest.is_symlink(), "局所対照の記録を上書きしない")
    # 実行は既存の run.sh に委ねる。ここでは成功の資料と P1 の母集団を再読する。
    log_root = run.root / "logs" / MPG
    # 候補 C の作業木（実行の置き場の二つ上）の観測器の置き場。
    observers = run.root.parent.parent / CHANGE.relative_to(ROOT) / "v10/f-final"
    evidence = {}
    for label in ("constant-controls", "p1-sample-writer", "p1-sample-surface", "hand-written-external"):
        status, evidence[label] = status_at(run, log_root / label)
        argv = status["command"]
        if label == "constant-controls":
            # 直した controls.py を台本の作業木から、候補 C の draft・observe を PYTHONPATH から読む。
            launcher = ["env", f"PYTHONPATH={observers}", "python3", "-B", "-P", str(HERE.parent / "controls.py")]
            require(argv[:6] == launcher and argv[6] == "constants"
                    and Path(argv[7]).parts[-2:] == ("prep", "execution-plan.json") and len(argv) == 11,
                    f"{label}: 起動が違う")
            evidence[label]["controls"] = dict(path=argv[5], sha256=hashlib.sha256(Path(argv[5]).read_bytes()).hexdigest())
        elif label == "hand-written-external":
            require(argv[:2] == ["python3", "-B"] and Path(argv[2]).name == "controls.py"
                    and argv[3] == "hand-written" and Path(argv[4]).parts[-2:] == ("prep", "execution-plan.json")
                    and len(argv) == 5, f"{label}: 起動が違う")
        elif label == "p1-sample-writer":
            require(argv[:1] == ["env"] and argv[1].startswith("BENITOITE_DESUGAR_DIFF_DIR=")
                    and Path(argv[1].split("=", 1)[1]).name == "p1-sample-writer"
                    and argv[2:] == ["CARGO_PROFILE_TEST_OPT_LEVEL=1", "cargo", "test", "--locked", "--features",
                                     "formal-exchange", "--test", "desugar_export",
                                     "export_desugar_corpus_p1_sample", "--", "--exact", "--ignored", "--nocapture"],
                    "P1 標本の writer の起動が違う")
        else:
            require(len(argv) == 6 and argv[:3] == ["bash", "scripts/check-formal.sh", "_surface"]
                    and Path(argv[3]).name == "p1-sample-writer" and Path(argv[4]).name == "p1-sample-surface"
                    and argv[-1] == "named-programs-", "P1 標本の表層の起動が違う")
    const = run.root / "constant-controls/report.json"
    ct = READ(const)
    require(ct["head"] == CANDIDATE and ct["planSha256"] == run.sha
            and ct["cases"].keys() == expected(run.plan["config"]["proofSteps"]["value"]).keys(),
            "定数の対照の計画または事例が違う")
    for case, info in ct["cases"].items():
        require(info["files"] == tree(run.root / "constant-controls" / case.removesuffix(".bnt"), []),
                f"{case}: 定数の対照の資料の指紋が違う")
    hand = run.root / "hand-written-external.tree.json"
    raw_hand = ROOT / HAND_WRITTEN
    guards = ("#guard checked nestedHeader 0 (rows nestedHeader nestedUses)",
              "#guard checked pureHeader 1 (rows nestedHeader nestedUses)")
    require(READ(hand) == tree(ROOT, [HAND_WRITTEN]) and all(g in raw_hand.read_text().splitlines() for g in guards),
            "手書き交換の原本の指紋または外部の肯定例が違う")
    expected_names = [("random", f"random-{seed}.bnt") for seed in (*range(16), *range(984, 1000))]
    roles = ("corpus", "builtins", "stdlib")
    source = run.root / "p1-sample-writer"
    reports = run.root / "p1-sample-surface"
    files = [source / f"named-programs-{role}.json" for role in roles]
    doc, idx = f._exchange_inputs(files, run.plan["config"])
    whole_docs, whole_idx, scope = run.surface
    require(all(list(i) == expected_names for i in idx), "P1 標本の 32 鍵または順が違う")
    raw = READ(reports / "proof-report.json")
    require(raw["sourceArtifacts"] == [f._reference(source, p) for p in files]
            and [f._input_key(r["key"]) for r in raw["inputs"]] == expected_names,
            "P1 標本の原報告と書き出しが違う")
    runs = defaultdict(dict)
    for proof in raw["proofRuns"]:
        tag = f._canonical(proof["entry"])
        pair = f._input_key(proof["key"])
        require(tag not in runs[pair], "P1 標本の交換が重複")
        runs[pair][tag] = proof
    for child in raw["commandExits"]:
        f._exit(child["exit"])
        f._artifact(reports, child["artifact"])
        require(f._input_key(child["key"]) in expected_names, "P1 標本の計画外の子")
    config = dict(run.plan["config"])
    config.pop("productionProofMultiplier")
    # _surface は製品用の起動をせず、既定 100000、比較倍率 10、2 回で照会する。
    require(config["proofSteps"]["value"] == 100000 and config["proofExchange"]["proofMultiplier"] == 10,
            "P1 標本の上限と比較の上限が違う")
    observed = []
    for i, (key, out) in enumerate(zip(expected_names, raw["inputs"])):
        require(f._selected_exchange(doc, idx, key) == f._selected_exchange(whole_docs, whole_idx, key),
                f"{key}: P1 標本の入力が候補の束と違う")
        require(not out["rustExcluded"] and not out["outsideNames"] and not scope(idx[1][key], idx[2][key]),
                f"{key}: P1 標本が比較対象外")
        position = reports / f"input-{i:04d}"
        single = [position / "exchange" / f"{role}.json" for role in roles]
        require(READ(position / "scope.json") == out
                and [READ(p) for p in single] == f._selected_exchange(doc, idx, key), f"{key}: P1 標本の選択資料が違う")
        prog, _ = f._verify_surface_input(reports, out, runs.pop(key), single, config)
        require(prog["result"] == {"ok": True}, f"{key}: P1 標本が受理されていない")
        observed.append(dict(key=out["key"], scope=run.ref(position / "scope.json")))
    require(not runs, "P1 標本に計画外の交換")
    write(dest, dict(head=CANDIDATE, planSha256=run.sha, controls=evidence, constants=run.ref(const),
                     handWritten=dict(source=f._reference(ROOT, raw_hand), guards=guards, manifest=run.ref(hand)),
                     p1Sample=dict(accepted=len(observed), inputs=observed, batchCounts=raw["counts"],
                                   report=run.ref(reports / "proof-report.json"), sources=[run.ref(p) for p in files])))
    print(f"P1 標本 {len(observed)} 受理、定数の対照 {len(ct['cases'])} 件、手書き交換を照合")
