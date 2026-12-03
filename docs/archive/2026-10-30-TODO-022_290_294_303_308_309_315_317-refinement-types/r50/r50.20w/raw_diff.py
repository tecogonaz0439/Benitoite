# -*- coding: utf-8 -*-
# 直した比較（formal_plan.py）の正規化で、一つの部分の一つの資料の左右の違いを欄ごとに列挙する。
# 使い方: raw_diff.py <scripts/check> <left> <right> <part> <path>
import collections
import re
import sys
from pathlib import Path, PurePosixPath

sys.path.insert(0, sys.argv[1])
import formal_plan as fp  # noqa: E402

left, right, part, path = Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], sys.argv[5]
docs, contexts, values = [], [], []
for root in (left, right):
    result = fp._read(root / "results.json")
    parts = {row["id"]: fp._read(root / row["resultPath"]) for row in result["parts"]}
    where = {row["id"]: PurePosixPath(row["resultPath"]).parent for row in result["parts"]}
    side = fp._compare_side(parts)
    contexts.append(side)
    values.append(fp._without_timing(fp._read(root / where[part] / path), side, part))


def diffs(a, b, at=""):
    if type(a) != type(b):
        yield at, a, b
        return
    if isinstance(a, dict):
        for k in sorted(a.keys() | b.keys()):
            if k not in a or k not in b:
                yield f"{at}/{k}", a.get(k, "<none>"), b.get(k, "<none>")
            else:
                yield from diffs(a[k], b[k], f"{at}/{k}")
    elif isinstance(a, list):
        if len(a) != len(b):
            yield f"{at}[len]", len(a), len(b)
        for i, (x, y) in enumerate(zip(a, b)):
            yield from diffs(x, y, f"{at}[{i}]")
    elif a != b:
        yield at, a, b


found = list(diffs(*values))
kinds = collections.Counter(re.sub(r"\[[0-9]+\]", "[]", p) for p, _, _ in found)
print("differences:", len(found))
for kind, count in kinds.most_common(20):
    print(count, kind)
for p, a, b in found[:12]:
    print("  ", p, "|", str(a)[:300], "|", str(b)[:300])
