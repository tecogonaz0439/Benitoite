"""既存の比較入口の原報告を読み、S10 の終端の欄だけを作る。"""

from pathlib import Path
import sys

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "scripts/check.sh").is_file())
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as fp


def config(production):
    val = dict(exchangeVersions=fp._DOCUMENT_VERSIONS, proofSteps=dict(value=100000),
               timeoutSeconds=fp._TIMEOUTS, proofExchange=dict(maxRounds=2, proofMultiplier=10))
    if production:
        val["productionProofMultiplier"] = 1
    return val


def require(ok, message):
    if not ok:
        raise ValueError(message)


def refpath(root, ref):
    return root / fp._artifact(root, ref)


def occurrences(directory, run, exchange):
    """発行時と終端を、ラウンド・候補・前提と結論までそろえて結ぶ。"""
    entry = run["entry"]
    seen, sent, rows = {}, {}, []
    for round_ in run["rounds"]:
        number = round_["round"]
        if round_["queries"] is not None:
            for row in fp._read(refpath(directory, round_["queries"]))["queryRows"]:
                key = (number, fp._query_identity(row), fp._query_context(row))
                require(key not in sent, "発行時の照会が重複")
                sent[key] = row
        reports = dict.fromkeys(round_[role]["path"] for role in ("issued", "recheck") if round_[role] is not None)
        for path in reports:
            raw = fp._read(directory / path)
            entries = fp._proof_reports(raw, run["key"], entry["mode"] != "program")
            if fp._canonical(entry) in entries:
                for observation in entries[fp._canonical(entry)]["observations"]:
                    if "query" in observation:
                        query = observation["query"]
                        seen[fp._canonical(query)] = query
    for observation in exchange["observations"]:
        if "query" in observation:
            query = observation["query"]
            seen[fp._canonical(query)] = query

    def limit(query, priority, used, status):
        p, c = query["productionLimit"], query["comparisonLimit"]
        return dict(entry=entry, path=query["path"], index=query["index"],
                    candidate=query["candidate"], priority=priority, productionLimit=p,
                    comparisonLimit=c, aboveProductionLimit=None if used is None else used > p,
                    usedOperations=used, responseStatus=status)

    answered = set()
    for response in exchange.get("responses", []):
        query = response["query"]
        key = (response["round"], fp._query_identity(query), fp._query_context(query))
        require(key not in answered and fp._query_identity(response) == key[1], "終端応答が重複または別候補")
        answered.add(key)
        origin = sent.pop(key, None)
        require(origin is None or query == origin, "発行時と終端の照会が違う")
        require(origin is not None or response["round"] == 0, "発行の証拠を欠く終端応答")
        rows.append(limit(query, None if origin is None else origin["priority"],
                          response["usedOperations"], response["status"]))
        seen.pop(fp._canonical(query), None)
    require(not sent, "終端がない照会が残る")
    rows.extend(limit(query, query["priority"], None, None) for query in seen.values())
    return rows


def read(root, spec, observation):
    empty = dict(resultOk=None, productionResultOk=None, proofStatus="notRun",
                 rejectedCertificates=None, terminalArtifact=None, limits=[])
    descriptor = observation["surface"]
    if descriptor is None:
        return dict(empty, status="notRun")
    material = spec["surfacePlan"]
    require(material["surfaceKey"] == descriptor["surfaceKey"], "Lean の観測が別条件を指す")
    report_file = refpath(root, descriptor["report"])
    directory = report_file.parent
    report = fp._read(report_file)
    key = material["surfaceKey"]
    unit = dict(keys=[outcome["key"] for outcome in report["inputs"]], stage="surface-all")
    outcome_index = fp._unique(report["inputs"], lambda row: fp._input_key(row["key"]), "Lean の観測入力")
    pair = fp._input_key(key)
    outcome = outcome_index[pair]
    position = unit["keys"].index(key)
    input_dir = directory / f"input-{position:04d}"
    scope = fp._read(input_dir / "scope.json")
    require(scope == outcome, "実行時の対象の記録が違う")
    if scope["rustExcluded"]:
        raise ValueError("受理の交換に Rust の除外がある")
    if scope["outsideNames"]:
        return dict(empty, status="outOfScope")
    files = [input_dir / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
    require({file.stem: fp.digest(file) for file in files} == material["exchangeSha256"],
            "Lean の三文書の指紋が違う")
    children = [child for child in report["commandExits"] if child["key"] == key]
    runs = fp._unique([run for run in report["proofRuns"] if run["key"] == key],
                      lambda run: fp._canonical(run["entry"]), "交換の実入口と一括")
    original = runs.get(fp._canonical(fp._ORIGINAL))
    final = None if original is None else original["final"]
    final_file = None if final is None else refpath(directory, final)
    terminal = None if final_file is None else fp._read(final_file)
    result = None if terminal is None else terminal.get("result")
    reference = None if final_file is None else fp._reference(root, final_file)
    if terminal is not None:
        require((terminal["group"], terminal["input"], terminal["definition"]) == (*pair, None),
                "実入口の終端が別入力を指す")
    config_ = config(material["production"])
    production = None
    production_failed = False
    if material["production"]:
        assigned = [c for c in children if fp._production_child(unit, config_, c)]
        require(len(assigned) <= 1, "倍率 1 の子が重複する")
        child = assigned[0] if assigned else None
        production_failed = (child is None or child["exit"]["timedOut"] or child["exit"]["signal"] is not None
                             or child["exit"]["code"] not in (0, 1) or not (input_dir / "production.json").is_file())
        if not production_failed:
            production = fp._production_result(directory, input_dir, key, files, config_, child)
    if result is not None and outcome["original"]["reason"] is None and original["assessment"]["status"] == "complete":
        if fp._strict_result_status(result) == "rejected":
            programs = [c for c in children if Path(c["argv"][0]).name == "surfaceCheck"
                        and c["proofExchange"] is not None]
            fp._exit(programs[-1]["exit"], expected=1)
            exchange = fp._proof_reports(terminal, key, False)[fp._canonical(fp._ORIGINAL)]
            rejected = original["assessment"]["rejectedCertificates"]
            if rejected == 0:
                return dict(status="rejected", resultOk=False, productionResultOk=production,
                            proofStatus="complete", rejectedCertificates=0, terminalArtifact=reference,
                            limits=occurrences(directory, original, exchange))
    if (production_failed or result is None or result.get("ok") is not True
            or outcome["original"]["reason"] is not None or outcome["batch"]["reason"] is not None):
        prepared = any(c["exit"]["code"] == 2 and Path(c["argv"][0]).name in {"surfaceCheck", "surfaceCheckAll"}
                       for c in children)
        return dict(empty, status="preparationFailed" if prepared else "unknown",
                    proofStatus="incomplete", terminalArtifact=reference,
                    resultOk=None if result is None else result["ok"], productionResultOk=production)
    for child in children:
        fp._artifact(directory, child["artifact"])
        if not fp._production_child(unit, config_, child):
            fp._exit(child["exit"])
    program, batch = fp._verify_surface_input(directory, outcome, runs, files, config_)
    require(batch["counts"]["mismatched"] == batch["counts"]["preparationFailure"] == 0,
            "一括の必須処理が正常に終わらなかった")
    limits, rejected, count = [], 0, 0
    for raw, is_batch in ((program, False), (batch, True)):
        for tag, exchange in fp._proof_reports(raw, key, is_batch).items():
            run = runs[tag]
            limits.extend(occurrences(directory, run, exchange))
            rejected += run["assessment"]["rejectedCertificates"]
            count += run["assessment"]["needed"]
    require(count == 0 or bool(limits), "実際の照会の行がない")
    require(rejected == 0, "証明書の拒否が残る")
    return dict(status="accepted", resultOk=True, productionResultOk=production,
                proofStatus="complete", rejectedCertificates=rejected, terminalArtifact=reference, limits=limits)
