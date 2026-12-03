"""製品の check JSON と、同じ子プロセスの時間・最大常駐量を採取する。"""

import argparse
import csv
import hashlib
import json
import os
import platform
import re
import signal
import subprocess
import time
from collections import Counter
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "crates/benitoite/Cargo.toml").is_file())
POINTS = ("25000", "50000", "100000", "200000", "400000")
LAYERS = ("real", "boundary", "settings")
SOURCES = ("commandLine", "default", "entryPackage", "dependencyPackage", "function")
OUTCOMES = ("proved", "refuted", "unproved", "stepsExceeded", "representation")
MEASURES = ("inputNodes", "generatedConstraints", "appendedFacts", "branches", "certificateNodes")


def digest(path):
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def repo_path(value):
    path = Path(value)
    require(not path.is_absolute() and (ROOT / path).resolve().is_relative_to(ROOT),
            f"リポジトリ相対でないパス: {value}")
    return ROOT / path


def inventory():
    rows = {}
    for table in ("inputs.tsv", "controls.tsv"):
        with (HERE / table).open(encoding="utf-8", newline="") as stream:
            for row in csv.DictReader(stream, delimiter="\t"):
                name = row["id"]
                require(re.fullmatch(r"[a-z0-9-]+", name) and name not in rows, f"入力 ID: {name}")
                require(row["layer"] in (*LAYERS, "doc") and row["mode"] in ("file", "project"),
                        f"入力分類: {name}")
                rows[name] = row
    return rows


def pins(row):
    entry = Path(row["path"])
    main = entry / "main.bnt" if row["mode"] == "project" else entry
    expected = {str(main): row["inputSha256"]}
    for item in row["configPathsSha256"].split("|"):
        if item:
            path, sha = item.rsplit("@", 1)
            require(path not in expected, f"固定ファイルが重複: {path}")
            expected[path] = sha
    for path, sha in expected.items():
        require(digest(repo_path(path)) == sha, f"入力が目録と不一致: {path}")
    return expected


def write_json(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def measure(argv, cwd, env, report, stderr, deadline, rss_unit):
    start = time.monotonic()
    with report.open("wb") as stdout, stderr.open("wb") as errors:
        child = subprocess.Popen(argv, cwd=cwd, env=env, stdout=stdout, stderr=errors,
                                 stdin=subprocess.DEVNULL)
        # 採取器自身の最大値と混ぜないため、直接の子を wait4 で回収する。
        expired = False
        try:
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    break
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    os.kill(child.pid, signal.SIGKILL)
                    _, status, usage = os.wait4(child.pid, 0)
                    expired = True
                    break
                time.sleep(min(0.005, remaining))
        except KeyboardInterrupt:
            os.kill(child.pid, signal.SIGKILL)
            _, status, _ = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            raise
        child.returncode = os.waitstatus_to_exitcode(status)
    return {
        "exit": child.returncode, "timeout": expired,
        "wallSeconds": time.monotonic() - start,
        "peakRss": usage.ru_maxrss if usage.ru_maxrss > 0 else None,
        "rssUnit": rss_unit,
    }


def natural(value):
    require(type(value) is int and value >= 0, f"非負の整数でない計数: {value!r}")
    return value


def distribution(values):
    ordered = sorted(values)
    n = len(ordered)
    return dict(count=n, **{f"p{p}": ordered[(p * n + 99) // 100 - 1] if n else None
                            for p in (50, 90, 95, 99, 100)})


def position(location):
    require(isinstance(location["file"], str) and bool(location["file"]), "位置にファイルがない")
    start, end = (natural(location[key]["offset"]) for key in ("start", "end"))
    require(start <= end, "位置の範囲が逆順")
    return location


def limit(value):
    require(natural(value["value"]) > 0 and value["source"] in SOURCES, "上限の形式が不正")
    return value


def proof_metrics(proof, point):
    work = proof["work"]
    details = work["conditionDetails"]
    require(isinstance(details, list), "計測時の義務の内訳がない")
    entry = limit(proof["limit"])
    if point != "default":
        require(entry == {"value": int(point), "source": "commandLine"}, "CLI 指定と入口の上限が不一致")
    package_limits = {p["alias"]: limit(p["limit"]) for p in proof["packages"]}
    functions = proof["functions"]
    for fn in functions:
        require(limit(fn["limit"])["source"] == "function", "関数属性の出どころが不正")
        position(fn["location"])
    used = []
    max_query = []
    outcomes = Counter()
    query_limits = Counter()
    obligation_limits = Counter()
    hit_queries = []
    with_proved_leaf_after_exhaustion = set()
    certificate_nodes = 0
    for index, row in enumerate(details):
        pos = position(row["location"])
        owner = row["alias"]
        base = package_limits[owner] if owner is not None else entry
        attempts = row["attempts"]
        require(isinstance(attempts, list), "問い合わせの列がない")
        used.append(natural(row["totalUsed"]))
        usages, sources = [], set()
        hit = False
        for number, attempt in enumerate(attempts):
            cap = limit(attempt["limit"])
            steps = natural(attempt["used"])
            require(steps <= cap["value"], "問い合わせの使用数が上限を超えた")
            require(cap["source"] == "function" or cap == base, "所有者の上限と不一致")
            outcome = attempt["outcome"]
            require(outcome in OUTCOMES, "未知の問い合わせの結果")
            usages.append(steps)
            sources.add(cap["source"])
            query_limits[cap["source"]] += 1
            outcomes[outcome] += 1
            certificate_nodes += natural(attempt["certificateNodes"])
            if hit and outcome == "proved":
                with_proved_leaf_after_exhaustion.add(index)
            if steps == cap["value"] or outcome == "stepsExceeded":
                hit_queries.append(dict(obligation=index, query=number, location=pos, **attempt))
            hit |= outcome == "stepsExceeded"
        require(used[-1] == sum(usages), "条件の使用数と問い合わせの合計が不一致")
        if usages:
            max_query.append(max(usages))
        obligation_limits.update(sources)
    require(sum(outcomes.values()) == natural(work["queries"])
            and sum(used) == natural(work["totalUsed"])
            and max(used, default=0) == natural(work["maxPerCondition"]), "work の集計と内訳が不一致")
    measures = {name: proof["measures"][name] for name in MEASURES}
    for measure_row in measures.values():
        natural(measure_row["total"])
        natural(measure_row["maxPerQuery"])
    return {
        "counting": proof["counting"], "entryLimit": entry, "packageLimits": proof["packages"],
        "functionLimits": functions,
        "queriesBySource": {s: query_limits[s] for s in SOURCES},
        "obligationsWithQueriesBySource": {s: obligation_limits[s] for s in SOURCES},
        "attemptOutcomes": {s: outcomes[s] for s in OUTCOMES},
        "queries": work["queries"], "obligations": len(used),
        "obligationsWithoutQueries": len(used) - len(max_query),
        "workSteps": work["totalUsed"], "selectedSteps": natural(proof["totalUsed"]),
        "selectedMeasures": measures, "certificateNodesAllAttempts": certificate_nodes,
        "usedPerObligation": distribution(used),
        "maxQueryPerObligation": distribution(max_query),
        "hitQueries": hit_queries,
        "obligationIdsWithProvedLeafAfterExhaustion": sorted(with_proved_leaf_after_exhaustion),
    }, used, max_query


def inspect(report, result, row, point, expected, cwd):
    proc = result["process"]
    if proc["timeout"]:
        raise ValueError("時間上限で中止")
    doc = json.loads(report.read_bytes())
    require(doc["kind"] == "checkReport" and doc["schemaVersion"] == 1
            and doc["executed"] is False, "check の JSON 報告ではない")
    require((proc["exit"], doc["status"]) in ((0, "ok"), (2, "checkError")),
            f"検査の終了を判定に使えない: exit={proc['exit']}, status={doc['status']}")
    targets = doc["targets"]
    form = "project" if row["mode"] == "project" else "singleFile"
    require(len(targets) == 1 and targets[0]["entryForm"] == form, "入口の形が不一致")
    sources = []
    for source in doc["sources"]:
        path = source["displayPath"]
        sha = source["contentHash"]
        if source["kind"] == "user":
            path = (cwd / path).resolve().relative_to(ROOT).as_posix()
            require(sha == {"algorithm": "sha256", "value": expected.get(path)},
                    f"報告が未固定または異なる入力を読んだ: {path}")
        sources.append([source["kind"], path, sha])
    diagnostics = doc["diagnostics"]
    verdict = "accepted" if proc["exit"] == 0 else "rejected"
    stop_locations = [position(diag["primary"]) for diag in diagnostics if diag["code"] == "E0475"]
    result.update(verdict=verdict, status=doc["status"], producer=doc["producer"],
                  diagnostics=[diag["code"] for diag in diagnostics], e0475=stop_locations)
    proof = doc["proofSteps"]
    if proof is None:
        require(verdict == "rejected", "受理したが証明の会計がない")
        result.update(proof=None, measurementGap="型検査の会計を取得できない")
        return sources, [], []
    result["proof"], used, max_query = proof_metrics(proof, point)
    reference_count = row["obligationsAt100000"]
    if point == "100000" and reference_count != "NA":
        result["inventoryCountMatch"] = result["proof"]["obligations"] == int(reference_count)
    return sources, used, max_query


def summarize(runs, rows, points):
    groups = []
    for point in points:
        for layer, cohort in (("real", "refined"), ("real", "no-query"),
                              ("boundary", None), ("settings", None)):
            names = [name for name, row in rows.items()
                     if row["layer"] == layer and (cohort is None or row["cohort"] == cohort)]
            if not names:
                continue
            cells = [runs[point, name] for name in names]
            counts = Counter(cell["verdict"] for cell in cells)
            good = [cell for cell in cells if cell["verdict"] in ("accepted", "rejected")]
            proofs = [cell["proof"] for cell in good if cell["proof"] is not None]
            pairs = [(name, runs["100000", name]["verdict"], runs[point, name]["verdict"])
                     for name in names if "100000" in points]
            groups.append({
                "layer": layer, "cohort": cohort, "point": point,
                "verdicts": {v: counts[v] for v in ("accepted", "rejected", "failed", "unrun")},
                "pairedWith100000": sum(a in ("accepted", "rejected") and b in ("accepted", "rejected")
                                       for _, a, b in pairs) if "100000" in points else None,
                "lostFrom100000": [n for n, a, b in pairs if (a, b) == ("accepted", "rejected")]
                if "100000" in points else None,
                "gainedFrom100000": [n for n, a, b in pairs if (a, b) == ("rejected", "accepted")]
                if "100000" in points else None,
                "proofMissing": len(good) - len(proofs),
                "zeroObligations": sum(p["obligations"] == 0 for p in proofs) if proofs else None,
                "withoutProofQueries": sum(p["queries"] == 0 for p in proofs) if proofs else None,
                "e0475Diagnostics": sum(len(cell["e0475"]) for cell in good) if good else None,
                "queries": sum(p["queries"] for p in proofs) if proofs else None,
                "queriesBySource": {s: sum(p["queriesBySource"][s] for p in proofs) for s in SOURCES}
                if proofs else None,
                "obligationsWithQueriesBySource": {
                    s: sum(p["obligationsWithQueriesBySource"][s] for p in proofs) for s in SOURCES
                } if proofs else None,
                "conditionUsed": distribution(v for cell in good for v in cell["_used"]),
                "conditionMaxQuery": distribution(v for cell in good for v in cell["_maxQuery"]),
                "certificateNodesAllAttempts": sum(p["certificateNodesAllAttempts"] for p in proofs)
                if proofs else None,
                "selectedCertificateNodes": sum(p["selectedMeasures"]["certificateNodes"]["total"]
                                                for p in proofs) if proofs else None,
                "hitQueries": sum(len(p["hitQueries"]) for p in proofs) if proofs else None,
                "obligationsWithProvedLeafAfterExhaustion": sum(
                    len(p["obligationIdsWithProvedLeafAfterExhaustion"]) for p in proofs)
                if proofs else None,
                "acceptedRunObligationsWithProvedLeafAfterExhaustion": sum(
                    len(cell["proof"]["obligationIdsWithProvedLeafAfterExhaustion"]) for cell in good
                    if cell["verdict"] == "accepted" and cell["proof"] is not None)
                if any(c["verdict"] == "accepted" and c["proof"] is not None for c in good) else None,
                "measuredRss": sum(cell["process"]["peakRss"] is not None for cell in good),
                "maxRss": max((cell["process"]["peakRss"] for cell in good
                               if cell["process"]["peakRss"] is not None), default=None),
                "wallSeconds": sum(cell["process"]["wallSeconds"] for cell in good) if good else None,
            })
    return groups


def main():
    started = time.monotonic()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--steps", nargs="+", choices=(*POINTS, "default"), default=POINTS)
    parser.add_argument("--layer", action="append", choices=LAYERS)
    parser.add_argument("--id", action="append", help="選ぶ入力 ID。複数指定できる")
    parser.add_argument("--limit-seconds", type=int, default=1200, choices=range(1, 1201),
                        metavar="1..1200", help="採取全体の時間上限（既定 1200 秒）")
    args = parser.parse_args()
    deadline = started + args.limit_seconds
    rss_unit = {"Darwin": "byte", "Linux": "KiB"}.get(platform.system())
    if rss_unit is None or not hasattr(os, "wait4"):
        parser.error("最大常駐量の採取には macOS または Linux の wait4 が必要")
    try:
        rows = inventory()
        chosen = {name: row for name, row in rows.items()
                  if row["layer"] in (args.layer or LAYERS) and (not args.id or name in args.id)}
        require(chosen and (not args.id or set(args.id) == set(chosen)), "測定対象の ID を確認する")
        require(len(args.steps) == len(set(args.steps)), "上限の指定が重複")
        expected = {name: pins(row) for name, row in chosen.items()}
        binary = args.bin.resolve(strict=True)
        binary_sha = digest(binary)
        out = args.out.resolve()
        out.mkdir(parents=True, exist_ok=False)
    except (ValueError, OSError) as error:
        parser.error(str(error))
    env = {key: value for key, value in os.environ.items() if not key.startswith("BENITOITE_DEV_")}
    env["BENITOITE_DEV_PROOF_ATTEMPTS"] = "1"
    metadata = {
        "host": {"system": platform.system(), "release": platform.release(), "machine": platform.machine()},
        "binarySha256": binary_sha, "rssMethod": "wait4.ru_maxrss", "rssUnit": rss_unit,
        "collectorSha256": digest(Path(__file__)),
        "proofAttempts": 1, "points": args.steps, "timeoutSeconds": args.limit_seconds,
        "inputs": chosen,
        "untimedDocInputs": [row for row in rows.values() if row["layer"] == "doc"],
    }
    write_json(out / "manifest.json", metadata)
    runs = {}
    source_orders = {}
    bail = False
    for point in args.steps:
        for name, row in chosen.items():
            result = dict(id=name, point=point, layer=row["layer"], verdict="unrun",
                          process=None, proof=None, _used=[], _maxQuery=[])
            runs[point, name] = result
            if bail or time.monotonic() >= deadline:
                result["error"] = "時間上限のため未実行"
                continue
            cwd = repo_path(row["cwd"])
            entry = os.path.relpath(repo_path(row["path"]), cwd)
            argv = [str(binary), "check", "--report=json"]
            if point != "default":
                argv.append(f"--proof-steps={point}")
            argv.append(entry)
            dest = out / point / name
            dest.mkdir(parents=True)
            report, stderr = dest / "report.json", dest / "stderr.txt"
            try:
                result["process"] = measure(argv, cwd, env, report, stderr, deadline, rss_unit)
                bail = result["process"]["timeout"]
                order, result["_used"], result["_maxQuery"] = inspect(
                    report, result, row, point, expected[name], cwd)
                if result["proof"] is not None:
                    require(source_orders.setdefault(name, order) == order, "入力の読込み順か内容が変化")
                pins(row)
            except (OSError, ValueError, TypeError, KeyError) as error:
                result.update(verdict="failed", proof=None, error=str(error))
            result["evidence"] = {
                p.name: {"bytes": p.stat().st_size, "sha256": digest(p)}
                for p in (report, stderr) if p.exists()
            }
            write_json(dest / "result.json", {k: v for k, v in result.items() if not k.startswith("_")})
            print(f"{point}\t{name}\t{result['verdict']}", flush=True)
    groups = summarize(runs, chosen, args.steps)
    binary_unchanged = digest(binary) == binary_sha
    complete = binary_unchanged and all(r["verdict"] in ("accepted", "rejected")
                                       for r in runs.values())
    write_json(out / "summary.json", {
        "collectionExit": 0 if complete else 1, "binaryUnchanged": binary_unchanged,
        "wallSeconds": time.monotonic() - started, "groups": groups,
        "runs": [{k: v for k, v in r.items() if not k.startswith("_")} for r in runs.values()],
    })
    return 0 if complete else 1


if __name__ == "__main__":
    raise SystemExit(main())
