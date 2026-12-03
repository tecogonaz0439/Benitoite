# -*- coding: utf-8 -*-
# interval の manifest.json の SHA-256 の違う資料を、時刻・絶対パス・メモリの欄を除いて比べ直す。
import json, sys, importlib.util, collections
from pathlib import Path
spec = importlib.util.spec_from_file_location("rc", sys.argv[3]); rc = importlib.util.module_from_spec(spec)
sys.argv_saved = sys.argv
L, R = Path(sys.argv[1]), Path(sys.argv[2])
src = Path(sys.argv[3]).read_text(encoding="utf-8").split("res = json.load")[0]
src = src.replace("L, R = Path(sys.argv[1]), Path(sys.argv[2])\ncmp = json.load(open(sys.argv[3]))", "")
ns = {}; exec(src, ns)
res = [json.load(open(r / "results.json")) for r in (L, R)]
where = [{p["id"]: Path(p["resultPath"]).parent for p in r["parts"]} for r in res]
data = [root / w["interval-manifest-0000"] / "data" for root, w in zip((L, R), where)]
m = [json.load(open(d / "interval" / "manifest.json")) for d in data]
rows = [{(a["root"], a["path"]): a for a in mm["artifacts"]} for mm in m]
print("keys equal:", rows[0].keys() == rows[1].keys(), len(rows[0]))
bad = collections.Counter(); kinds = collections.Counter(); checked = 0
for key in rows[0]:
    a, b = rows[0][key], rows[1].get(key)
    if b is None or a["sha256"] == b["sha256"]: continue
    checked += 1
    fa, fb = data[0] / key[0] / key[1], data[1] / key[0] / key[1]
    if fa.suffix != ".json":
        def lines(f):
            out = []
            for l in open(f, encoding="utf-8", errors="replace"):
                try: out.append(ns["norm"](json.loads(l)))
                except ValueError: out.append(ns["ROOT"].sub("<root>/", l))
            return out
        d = list(ns["diffs"](lines(fa), lines(fb)))
        kinds["(log) " + fa.suffix] += 1
        if d:
            bad[key] += 1; print("RAWLOG", key, len(d), str(d[:2])[:300])
        continue
    try:
        da, db = json.load(open(fa)), json.load(open(fb))
    except ValueError:
        da = [json.loads(l) for l in open(fa)]; db = [json.loads(l) for l in open(fb)]
    d = list(ns["diffs"](ns["norm"](da), ns["norm"](db)))
    kinds[Path(key[1]).name] += 1
    if d:
        bad[key] += 1; print("RAW", key, len(d), d[:2])
print("differing artifacts checked:", checked, "remaining:", sum(bad.values()))
print(dict(kinds.most_common(10)))
