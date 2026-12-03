"""R50-L.15: 二つの比較の出力先（旧の実行ファイルの出力と新の実行ファイルの出力）で、名前に surface を含む JSON を
同じ相対パスどうしで比べる。時間と常駐量の欄（Nanos・Seconds で終わる欄、seconds・maxRssBytes・outerSeconds）を除く。
使い方: compare_tree.py <旧の出力先> <新の出力先>
一致・不一致・欠落の件数と、新の報告の result の種類（ok・error・cover）の件数を一行の JSON で出す。"""
import collections, json, sys
from pathlib import Path


def strip(x):
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items()
                if not (k.endswith("Nanos") or k.endswith("Seconds") or k in ("seconds", "maxRssBytes"))}
    if isinstance(x, list):
        return [strip(v) for v in x]
    return x


old, new = Path(sys.argv[1]), Path(sys.argv[2])
counts, kinds, differing = collections.Counter(), collections.Counter(), []
for f in sorted(old.rglob("*.json")):
    rel = f.relative_to(old)
    if "surface" not in rel.name.lower():
        continue
    g = new / rel
    if not g.exists():
        counts["missing"] += 1
        differing.append(str(rel))
        continue
    a, b = strip(json.loads(f.read_text())), strip(json.loads(g.read_text()))
    counts["same" if a == b else "different"] += 1
    if a != b:
        differing.append(str(rel))
    result = b.get("result") if isinstance(b, dict) else None
    if isinstance(result, dict):
        kinds["ok" if result.get("ok") else "cover" if "cover" in result else "error" if "error" in result else "other"] += 1
print(json.dumps({"counts": dict(counts), "newResults": dict(kinds), "differing": differing}))
sys.exit(1 if differing else 0)
