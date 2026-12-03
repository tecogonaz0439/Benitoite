"""F-CONN の入力の照会に新しい応答器で答え、Lean の周回 1 の再検査を写しの置き場で走らせる。

使い方: python3 -I recheck_fconn.py <answer_proof_queries> <surfaceCheck> <fconn の merged> <出力先> <件数> [seed]
merged の program/response-0-0.json を持つ入力のうち、大きい順の 5 件と、残りから seed で選んだ件数を扱う。
元の置き場は読むだけで、交換の三文書・照会・応答の索引を出力先へ写してから応答と索引を差し替える。
行ごとの状態を元の応答と比べ（証明した行が減っていないか）、Lean の判定を元の再検査の判定と比べる。
"""
import hashlib, json, random, shutil, subprocess, sys, time
from pathlib import Path

answer, lean, merged, out, count = sys.argv[1], sys.argv[2], Path(sys.argv[3]), Path(sys.argv[4]), int(sys.argv[5])
seed = int(sys.argv[6]) if len(sys.argv) > 6 else 20261126
files = sorted(merged.glob("surface-all-*/input-*/program/response-0-0.json"), key=lambda p: -p.stat().st_size)
chosen = files[:5] + random.Random(seed).sample(files[5:], min(count, len(files) - 5))

def rows(doc):
    return {(tuple(r["path"]), r["index"], json.dumps(r["candidate"], sort_keys=True)): r for r in doc["responses"]}

def key_of(part, input_dir):
    for c in json.load(open(part))["commandExits"]:
        a = c["argv"]
        if (c.get("proofExchange") or {}).get("phase") == "recheck" and f"/{input_dir}/" in a[1]:
            return a[4], a[5]
    return None

totals = dict(lost=0, gained=0, actions_before=0, actions_after=0)
for n, response in enumerate(chosen):
    source = response.parent.parent
    part = source.parent / "part.json"
    group_input = key_of(part, source.name)
    work = out / f"i{n:03}"
    shutil.rmtree(work, ignore_errors=True)
    (work / "program" / "queries-0").mkdir(parents=True)
    shutil.copytree(source / "exchange", work / "exchange")
    shutil.copy(source / "program" / "queries-0" / "queries.json", work / "program" / "queries-0" / "queries.json")
    shutil.copy(source / "program-answers-1.json", work / "program-answers-1.json")
    new = work / "program" / "response-0-0.json"
    start = time.time()
    r = subprocess.run(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=4G", "-p", "MemorySwapMax=0", answer,
                        str(work / "exchange/corpus.json"), str(work / "exchange/builtins.json"), str(work / "exchange/stdlib.json"),
                        str(work / "program/queries-0/queries.json"), str(new)], capture_output=True)
    answer_seconds = time.time() - start
    before, after = rows(json.load(open(response))), rows(json.load(open(new)))
    lost = sum(1 for k, v in before.items() if v["status"] == "proved" and after[k]["status"] != "proved")
    gained = sum(1 for k, v in before.items() if v["status"] != "proved" and after[k]["status"] == "proved")
    acts_b = sum(len(v["actions"]) for v in before.values()); acts_a = sum(len(v["actions"]) for v in after.values())
    totals["lost"] += lost; totals["gained"] += gained; totals["actions_before"] += acts_b; totals["actions_after"] += acts_a
    index = json.load(open(work / "program-answers-1.json"))
    data = new.read_bytes()
    for run in index["runs"]:
        for rnd in run["rounds"]:
            if rnd["responses"]["path"] == "program/response-0-0.json":
                rnd["responses"]["bytes"] = len(data); rnd["responses"]["sha256"] = hashlib.sha256(data).hexdigest()
    json.dump(index, open(work / "program-answers-1.json", "w"), separators=(",", ":"))
    old_report = json.load(open(source / "program" / "report-1.json"))
    start = time.time()
    lr = subprocess.run(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=8G", "-p", "MemorySwapMax=0", "timeout", "600", lean,
                         str(work / "exchange/corpus.json"), str(work / "exchange/builtins.json"), str(work / "exchange/stdlib.json"),
                         group_input[0], group_input[1], str(work / "program/report-1.json"),
                         "--read-answers", str(work / "program-answers-1.json"),
                         "--write-queries", str(work / "program/queries-1"), "--write-certificates", str(work / "program/certificates-1"),
                         "--proof-multiplier", "10", "--proof-steps", "100000"], capture_output=True)
    lean_seconds = time.time() - start
    try:
        new_report = json.load(open(work / "program" / "report-1.json"))
        verdict = (new_report.get("result"), new_report["proofExchange"].get("stage"), len(new_report["proofExchange"].get("rejectedCertificates") or []))
    except (OSError, ValueError, KeyError) as error:
        verdict = ("no report", str(error)[:60], lr.stderr[-120:])
    old_verdict = (old_report.get("result"), old_report["proofExchange"].get("stage"))
    same_bytes = data == response.read_bytes()
    print(f"{response.relative_to(merged).parent.parent}\t{group_input[1]}\tbytes {response.stat().st_size}->{len(data)}\tsame={same_bytes}\t"
          f"actions {acts_b}->{acts_a}\tproved lost {lost} gained {gained}\tanswer {answer_seconds:.2f}s\t"
          f"lean exit={lr.returncode} {lean_seconds:.1f}s {verdict}\told {old_verdict}", flush=True)
    for name in ["exchange", "program"]:
        pass
print("totals", totals)
