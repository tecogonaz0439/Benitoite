"""候補 C の事前検査について、終了した段の原記録と集計を採取する。"""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import socket
import subprocess
import sys


def read(path):
    return json.loads(path.read_bytes())


def fingerprint(path):
    digest = sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest()}


repo = Path.cwd()
base = repo.parent.parent
out = repo / "target/release-c-preflight"
plan_path = out / "prep/execution-plan.json"
change = "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types"
tools = repo / change / "v10/f-final"
head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
tree = subprocess.check_output(["git", "rev-parse", "HEAD^{tree}"], text=True).strip()
if head != "5beeec48237a76ea28af6f566c295c8745fdfbb5" or tree != "bad2d429426c76af67f4235f1d95b2afaded61d4":
    raise RuntimeError((head, tree))
if fingerprint(plan_path)["sha256"] != "cb8970d3ba8d21170cec4f79c57a77b49b3e2138d9c819a7fb8a63969d42e9a2":
    raise RuntimeError("単独で準備した実行計画と異なる")
status_file = out / "status"
status = status_file.read_text().splitlines()
starts = {}
stages = {}
for line in status:
    fields = line.split()
    if len(fields) == 3 and fields[1] == "start":
        starts[fields[0]] = fields[2]
    elif len(fields) == 3 and fields[1].isdigit() and fields[2].isdigit():
        label, rc, seconds = fields
        log = out / (label + ".log")
        stages[label] = {"started": starts[label], "exit": int(rc), "wallSeconds": int(seconds), "log": fingerprint(log)}
        log_text = log.read_text(errors="replace").replace(str(repo), "<repo>").replace(str(Path.home()), "<home>")
        stages[label]["summary"] = [s[:420] for s in log_text.splitlines()
                                    if re.search(r"^(Ran [0-9]+ tests? in |OK$|test result: |.* comparison passed|.* probes? passed|見込みの鍵|超過した入力|見込みとの一致)", s)][-9:]
        obs = out / "logs/mpgz690edgew" / label / "status.json"
        if obs.is_file():
            record = read(obs)
            stages[label]["observer"] = {k: record.get(k) for k in (
                "start", "end", "state", "exit", "childExit", "wallSeconds", "peakRssBytes",
                "rawRssUnit", "scopePeakBytes", "scopeMemoryMaxBytes", "scopeSwapMaxBytes")}

files = ("prep/execution-plan.json", "prep/expected-diff.json", "prep.tree.json", "scripts.tree.json",
         "parts.tsv", "allocations.json", "body-limits.json", "s10-expected/capture.json",
         "s10-expected/budget.json", "s10-expected/expected.jsonl", "above-parts.txt", "status")
result = {"candidate": head, "tree": tree, "host": socket.gethostname().split(".")[0],
          "gitStatus": subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all"], text=True),
          "status": status, "stages": stages,
          "raw": {f: fingerprint(out/f) for f in files if (out/f).is_file()},
          "preflightLauncher": fingerprint(base/"v10-release-ops/preflight.sh"),
          "selectionScript": fingerprint(base/"ffd-above.py")}
for label, path in [("release", "target/release/benitoite"), ("formalCli", "target/formal-cli/debug/benitoite"),
                    ("responder", "target/formal-exchange/debug/examples/answer_proof_queries")]:
    result.setdefault("binaries", {})[label] = fingerprint(repo/path)
if "body-limits" in stages:
    result["bodyLimits"] = read(out/"body-limits.json")["counts"]
if "s10-capture" in stages:
    groups = Counter()
    keys = set()
    with (out/"s10-expected/expected.jsonl").open() as f:
        for line in f:
            row = json.loads(line)
            key = (row["group"], row["input"] if "input" in row else row["name"])
            if key in keys:
                raise ValueError(key)
            keys.add(key)
            groups[key[0]] += 1
    result["s10"] = {"groups": dict(groups), "uniqueInputs": len(keys), "capture": read(out/"s10-expected/capture.json")}
if "interval" in stages and stages["interval"]["exit"] == 0:
    result["interval"] = (out/"interval.log").read_text().splitlines()[1:]
if "above-count" in stages:
    sys.path.insert(0, str(tools))
    import readback
    expected = readback.above_expected(repo/change/"k10/k10.08/aggregate/above-production.json")
    selected_ids = (out/"above-parts.txt").read_text().split()
    seen = set()
    queries = Counter()
    by_part = {}
    plan = read(plan_path)
    for unit in plan["units"]:
        if unit["id"] not in selected_ids:
            continue
        directory = out/"above-probe"/unit["id"]
        part = read(directory/"part.json")
        planned = {(k["group"], k["input"]) for k in unit["keys"]}
        seen.update(planned)
        by_part[unit["id"]] = {"plannedInputs": len(planned), "exit": part["exit"],
                               "counts": part["counts"], "partJson": fingerprint(directory/"part.json")}
        for run in part["proofRuns"]:
            k = (run["key"]["group"], run["key"]["input"])
            assessment = run["assessment"]
            if assessment["status"] != "complete":
                raise ValueError(k)
            number = assessment["aboveProductionLimit"]
            if number:
                queries[k] += number
    result["above"] = {"plannedInputs": len(seen), "parts": by_part, "expected": sorted(expected),
                       "found": [{"group": g, "input": n, "queries": value} for (g,n),value in sorted(queries.items())],
                       "matchesExpected": set(queries) == expected}
print(json.dumps(result, ensure_ascii=False, indent=2))
