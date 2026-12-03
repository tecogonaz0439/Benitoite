"""R50.20x: 同じ周回 1 の置き場で、変更の前（base）と後（new）の surfaceCheck を走らせて報告を比べる。

使い方:
  python3 -I compare_recheck.py <base の surfaceCheck> <new の surfaceCheck> <出力先> <台本> [timeout 秒]
台本は JSON の行の並びで、各行は次のどちらかである。
  {"name": ..., "place": <formal-check が残した周回 1 の置き場>, "decline": true/false, "base": true/false}
  {"name": ..., "merged": <F-CONN の merged の input の置き場>, "part": <part.json>, "decline": true/false,
   "responses": <差し替える応答の文書。省略可>, "base": true/false}
元の置き場は読むだけにし、出力先へ写してから走らせる。decline は全ての応答を未証明に替える。
"""
import hashlib
import json
import shutil
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

base_bin, new_bin, out = sys.argv[1], sys.argv[2], Path(sys.argv[3])
plan = [json.loads(line) for line in open(sys.argv[4]) if line.strip()]
limit = int(sys.argv[5]) if len(sys.argv) > 5 else 1800


def prepare_place(case, work):
    shutil.copytree(case["place"], work)
    args = (work / "args").read_text().split("\n")
    args = [a for a in args if a]
    args = ["answers.json" if a.startswith("/tmp/benitoite-formal-") and a.endswith("/answers.json") else a
            for a in args]
    for name in ("certificates-1", "queries-1", "report-1.json"):
        target = work / name
        if target.is_dir():
            shutil.rmtree(target)
        elif target.exists():
            target.unlink()
    report = args[5]
    if case.get("decline"):
        decline_place(work)
    return args, report


def decline_place(work):
    """周回 1 の応答を全て未証明に替え、応答の索引の大きさと SHA-256 を直す。"""
    answers = work / "answers-1.json"
    doc = json.load(open(answers))
    for row in doc["responses"]:
        row.update(status="unproved", reason="declined by R50.20x comparison", certificate=None,
                   actions=[], usedOperations=0)
    answers.write_text(json.dumps(doc, separators=(",", ":")))
    data = answers.read_bytes()
    index = json.load(open(work / "answers.json"))
    for run in index["runs"]:
        for rnd in run["rounds"]:
            if rnd["responses"]["path"] == "answers-1.json":
                rnd["responses"]["bytes"] = len(data)
                rnd["responses"]["sha256"] = hashlib.sha256(data).hexdigest()
    (work / "answers.json").write_text(json.dumps(index, separators=(",", ":")))


def group_input(part, input_dir):
    for c in json.load(open(part))["commandExits"]:
        a = c["argv"]
        if (c.get("proofExchange") or {}).get("phase") == "recheck" and f"/{input_dir}/" in a[1]:
            return a[4], a[5]
    raise SystemExit(f"no recheck command for {input_dir}")


def prepare_merged(case, work):
    source = Path(case["merged"])
    (work / "program").mkdir(parents=True)
    shutil.copytree(source / "exchange", work / "exchange")
    index = json.load(open(source / "program-answers-1.json"))
    for run in index["runs"]:
        for rnd in run["rounds"]:
            for role in ("queries", "responses"):
                rel = rnd[role]["path"]
                (work / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(source / rel, work / rel)
            rel = rnd["responses"]["path"]
            if "responses" in case and case["responses"]:
                shutil.copy(case["responses"], work / rel)
            if case.get("decline"):
                doc = json.load(open(work / rel))
                for row in doc["responses"]:
                    row.update(status="unproved", reason="declined by R50.20x comparison", certificate=None,
                               actions=[], usedOperations=0)
                (work / rel).write_text(json.dumps(doc, separators=(",", ":")))
            data = (work / rel).read_bytes()
            rnd["responses"]["bytes"] = len(data)
            rnd["responses"]["sha256"] = hashlib.sha256(data).hexdigest()
    (work / "program-answers-1.json").write_text(json.dumps(index, separators=(",", ":")))
    group, name = group_input(case["part"], source.name)
    args = [str(work / "exchange/corpus.json"), str(work / "exchange/builtins.json"), str(work / "exchange/stdlib.json"),
            group, name, str(work / "program/report-1.json"), "--read-answers", str(work / "program-answers-1.json"),
            "--write-queries", str(work / "program/queries-1"), "--write-certificates",
            str(work / "program/certificates-1"), "--proof-multiplier", "10", "--proof-steps", "100000"]
    return args, args[5]


def summary(report_path):
    try:
        d = json.load(open(report_path))
    except (OSError, ValueError) as error:
        return dict(error=str(error)[:80])
    e = d.get("proofExchange", {})
    statuses = Counter(r["status"] for r in e.get("responses", []))
    trials = [(t["accepted"], t.get("tried", True)) for t in e.get("tableTrials", [])]
    return dict(result=d.get("result", {}).get("ok"), stage=e.get("stage"), reason=e.get("reason"),
                rejected=len(e.get("rejectedCertificates") or []), exceeded=len(e.get("comparisonLimitExceeded") or []),
                used=statuses["used"], unused=statuses["unused"], undetermined=statuses["undetermined"],
                trials=trials, checkNanos=d.get("checkNanos"))


def run(binary, case, tag):
    work = out / case["name"] / tag
    if work.exists():
        shutil.rmtree(work)
    work.parent.mkdir(parents=True, exist_ok=True)
    if "place" in case:
        args, report = prepare_place(case, work)
        cwd = work
        report = work / report
    else:
        args, report = prepare_merged(case, work)
        cwd = work
    start = time.time()
    p = subprocess.run(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=16G", "-p", "MemorySwapMax=0",
                        "timeout", str(limit), binary, *args], cwd=cwd, capture_output=True)
    seconds = time.time() - start
    s = summary(report)
    s.update(exit=p.returncode, seconds=round(seconds, 1))
    return s


for case in plan:
    row = dict(name=case["name"])
    if case.get("base", True):
        row["base"] = run(base_bin, case, "base")
    row["new"] = run(new_bin, case, "new")
    if "base" in row:
        b, n = row["base"], row["new"]
        row["sameVerdict"] = b.get("result") == n.get("result")
    print(json.dumps(row, ensure_ascii=False), flush=True)
