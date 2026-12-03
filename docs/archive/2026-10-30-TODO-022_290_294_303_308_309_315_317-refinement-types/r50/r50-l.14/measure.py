"""R50.17p の束を同じ上限で測り、JSON の証明書を一巡だけ交換する。"""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
from time import monotonic


def read(path):
    return json.loads(path.read_bytes())


def artifact(root, path):
    data = path.read_bytes()
    return dict(path=str(path.relative_to(root)), bytes=len(data),
                sha256=hashlib.sha256(data).hexdigest())


def run(folder, stage, args, timeout):
    started = monotonic()
    with (folder / (stage + ".log")).open("wb") as log:
        try:
            code = subprocess.run(args, stdout=log, stderr=subprocess.STDOUT,
                                  timeout=timeout).returncode
        except subprocess.TimeoutExpired:
            code = None
    result = dict(code=code, seconds=round(monotonic() - started, 3))
    print(folder.name, stage, json.dumps(result), flush=True)
    return result


def outcome(path):
    if not path.is_file():
        return None
    report = read(path)
    exchange = report["proofExchange"]
    strict = report["result"]
    return dict(ok=strict["ok"], error=strict.get("error"), cover=strict.get("cover"),
                stage=exchange["stage"], reason=exchange.get("reason"),
                observations=dict(Counter(row.get("status", row.get("stage"))
                                          for row in exchange["observations"])))


def package(args, dst, docs, key):
    limit = ["--proof-steps", "100000"]
    initial = dst / "initial.json"
    queries = dst / "queries"
    result = {"initial": run(dst, "collect", [
        args.bin / "surfaceCheck", *docs, *key, initial, "--write-queries", queries,
        "--proof-multiplier", "10", *limit], args.seconds)}
    result["initial"]["report"] = outcome(initial)
    if not (queries / "queries.json").is_file():
        return result
    question = queries / "queries.json"
    document = read(question)
    count = len(document["queryRows"])
    result["initial"]["queries"] = count
    if not count or result["initial"]["code"] != 0:
        return result

    answers = dst / "answers.json"
    result["answers"] = run(dst, "answer", [args.solver, *docs, question, answers], args.seconds)
    if result["answers"]["code"] != 0:
        return result
    response = read(answers)
    qref = artifact(dst, question)
    assert response["basis"] == document["basis"]
    assert response["queriesSha256"] == qref["sha256"]
    assert response["round"] == document["round"] == 1
    assert len(response["responses"]) == count
    result["answers"]["outcomes"] = {f"{status}/{reason}": number for (status, reason), number in
        Counter((row["status"], row["reason"]) for row in response["responses"]).items()}
    index = dst / "answer-index.json"
    index.write_text(json.dumps(dict(version=1, runs=[dict(
        basis=document["basis"], rounds=[dict(round=1, queries=qref,
                                             responses=artifact(dst, answers))])])) + "\n")

    final = dst / "final.json"
    followup = dst / "next"
    result["final"] = run(dst, "recheck", [
        args.bin / "surfaceCheck", *docs, *key, final, "--read-answers", index,
        "--write-queries", followup, "--write-certificates", dst / "certificates.json",
        "--proof-multiplier", "10", *limit], args.seconds)
    result["final"]["report"] = outcome(final)
    if (followup / "index.json").is_file():
        [entry] = read(followup / "index.json")["runs"]
        result["final"]["additionalRounds"] = len(entry["rounds"])
    return result


def batch(args, dst, docs):
    report = dst / "report.json"
    result = run(dst, "strict", [args.bin / "surfaceCheckAll", *docs, report,
                                 "--proof-steps", "100000"], args.seconds)
    if report.is_file():
        data = read(report)
        result["inputs"] = len(data["inputOutcomes"])
        assert result["inputs"] == 81
        result["categories"] = dict(Counter(row["category"] for row in data["outcomes"]))
        result["mismatches"] = [row for row in data["outcomes"] if row["category"] == "mismatched"]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bin", type=Path)
    parser.add_argument("solver", type=Path)
    parser.add_argument("bundles", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("names", nargs="+")
    parser.add_argument("--seconds", type=int, default=60)
    args = parser.parse_args()
    for name in ("bin", "solver", "bundles", "out"):
        setattr(args, name, getattr(args, name).resolve())
    manifest = read(args.bundles / "manifest.json")
    finished = True
    for name in args.names:
        dst = args.out / name
        dst.mkdir(parents=True)
        docs = [args.bundles / name / (role + ".json") for role in ("corpus", "builtins", "stdlib")]
        if name == "batch-81":
            result = batch(args, dst, docs)
            complete = result["code"] in (0, 1) and result.get("inputs") == 81
        else:
            [key] = manifest[name]["keys"]
            result = package(args, dst, docs, key)
            final = result.get("final")
            complete = (final is not None and final["code"] == 0 and final.get("report") is not None
                        and final["report"]["ok"] and final["report"]["stage"] == "rechecked"
                        and final.get("additionalRounds") == 0)
        result["complete"] = complete
        finished = finished and complete
        (dst / "summary.json").write_text(json.dumps(result, indent=2) + "\n")
        print(name, json.dumps(result, ensure_ascii=False), flush=True)
    return 0 if finished else 1


if __name__ == "__main__":
    raise SystemExit(main())
