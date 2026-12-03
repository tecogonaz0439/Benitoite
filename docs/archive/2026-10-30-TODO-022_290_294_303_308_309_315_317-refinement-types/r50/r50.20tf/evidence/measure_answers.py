"""R50.20tf: 同じ照会に二つの応答器で答え、行ごとの状態・証明の数・操作の数・使った手数を比べる。

使い方: python3 -I measure_answers.py <基準の応答器> <直した応答器> <出力先> <名前=置き場> ...
置き場は corpus.json・builtins.json・stdlib.json と queries-0/queries.json を持つ（読むだけにする）。
F-CONN 6 の入力の置き場は exchange/ と program/queries-0/ の形でもよい。
"""
import hashlib
import json
import os
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

base_bin, new_bin, out = sys.argv[1], sys.argv[2], Path(sys.argv[3])
cases = [arg.split("=", 1) for arg in sys.argv[4:]]
out.mkdir(parents=True, exist_ok=True)


def files(place):
    place = Path(place)
    if (place / "exchange").is_dir():
        return [place / "exchange" / f"{n}.json" for n in ("corpus", "builtins", "stdlib")], \
            place / "program" / "queries-0" / "queries.json"
    return [place / f"{n}.json" for n in ("corpus", "builtins", "stdlib")], place / "queries-0" / "queries.json"


def run(binary, inputs, query, response):
    start = time.monotonic()
    process = subprocess.Popen(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=8G",
                                "-p", "MemorySwapMax=0", binary, *map(str, inputs), str(query), str(response)],
                               stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    return dict(exit=process.returncode, seconds=round(time.monotonic() - start, 2),
                rssBytes=usage.ru_maxrss * 1024, stderr=process.stderr.read().decode()[-300:])


def rows(path):
    doc = json.loads(path.read_bytes())
    return {(tuple(r["path"]), r["index"], json.dumps(r["candidate"], sort_keys=True)):
            (r["status"], r["usedOperations"] or 0, len(r["actions"])) for r in doc["responses"]}


for name, place in cases:
    inputs, query = files(place)
    row = dict(name=name)
    answers = {}
    for tag, binary in (("base", base_bin), ("new", new_bin)):
        response = out / f"{name}.{tag}.json"
        row[tag] = run(binary, inputs, query, response)
        if row[tag]["exit"] == 0:
            answers[tag] = rows(response)
            data = response.read_bytes()
            row[tag].update(bytes=len(data), sha256=hashlib.sha256(data).hexdigest(),
                            statuses=dict(Counter(v[0] for v in answers[tag].values())),
                            actions=sum(v[2] for v in answers[tag].values()),
                            used=sum(v[1] for v in answers[tag].values()))
    if len(answers) == 2:
        before, after = answers["base"], answers["new"]
        row["sameKeys"] = before.keys() == after.keys()
        row["provedLost"] = sum(before[k][0] == "proved" and after.get(k, ("",))[0] != "proved" for k in before)
        row["provedGained"] = sum(before.get(k, ("",))[0] != "proved" and after[k][0] == "proved" for k in after)
        row["sameBytes"] = row["base"]["sha256"] == row["new"]["sha256"]
        if row["sameBytes"]:
            for tag in ("base", "new"):
                (out / f"{name}.{tag}.json").unlink()
    print(json.dumps(row, ensure_ascii=False), flush=True)
