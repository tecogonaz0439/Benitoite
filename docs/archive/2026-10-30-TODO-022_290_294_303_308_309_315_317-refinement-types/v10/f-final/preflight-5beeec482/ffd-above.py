"""製品上限の超過の見込み（K10.08）の入力を含む表層部分を選び、走らせた結果から超過を数える。"""
import json, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import readback as rb
from draft import CHANGE, f
action, plan_path = sys.argv[2], Path(sys.argv[3])
plan = f._read(plan_path)
want = rb.above_expected(CHANGE / "k10/k10.08/aggregate/above-production.json")
units = [u for u in plan["units"] if u["stage"] == "surface-all"
         and want & {f._input_key(k) for k in u["keys"]}]
if action == "parts":
    print(" ".join(u["id"] for u in units))
    sys.exit(0)
out = Path(sys.argv[4])
found, seen = {}, set()
for u in units:
    d = out / u["id"]
    part = f._read(d / "part.json")
    print(u["id"], "exit", part["exit"], {k: v for k, v in part["counts"].items() if v})
    for run in part["proofRuns"]:
        key = f._input_key(run["key"])
        seen.add(key)
        ordered = rb.above(d, run)
        if ordered:
            found.setdefault(key, 0)
            found[key] += len(ordered)
print("見込みの鍵", sorted(want))
print("超過した入力（照会数）", {f"{g}:{i}": n for (g, i), n in sorted(found.items())})
print("見込みとの一致", set(found) == want, "見込みの外", sorted(set(found) - want), "見込みで超過なし", sorted(want - set(found)))
