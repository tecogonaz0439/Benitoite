# -*- coding: utf-8 -*-
# F-CONN 5 の生の資料の差 54 件を、時刻の欄を広く除いた形で比べ直し、残る差を一覧にする。
import json, sys
from pathlib import Path
L, R = Path(sys.argv[1]), Path(sys.argv[2])
cmp = json.load(open(sys.argv[3]))
import re
TIME = ("Nanos", "Seconds", "seconds", "_seconds", "Millis", "millis", "RssBytes", "RssBytesAuxiliary", "rss")
ROOT = re.compile(r"/(?:Users|home)/tecogonaz/src/[^ ]*?/target/fconn[0-9a-z]*/[a-z-]+/")
def norm(v):
    if isinstance(v, dict):
        if v.keys() == {"path", "bytes", "sha256"}:
            return v["path"]
        return {k: norm(x) for k, x in v.items() if not k.endswith(TIME)}
    if isinstance(v, list):
        return [norm(x) for x in v]
    if isinstance(v, str) and "/target/fconn" in v:
        v = ROOT.sub("<root>/", v)
    if isinstance(v, str) and v[:1] in "{[":
        try:
            return ("<json>", norm(json.loads(v)))
        except ValueError:
            pass
    if isinstance(v, str) and "\n" in v and v.lstrip()[:1] in "{[":
        out = []
        for line in v.splitlines():
            try: out.append(norm(json.loads(line)))
            except ValueError: out.append(line)
        return ("<lines>", out)
    return v
def diffs(a, b, path=""):
    if type(a) != type(b):
        yield path, a, b; return
    if isinstance(a, dict):
        for k in sorted(a.keys() | b.keys()):
            if k not in a or k not in b: yield f"{path}/{k}", a.get(k, "<none>"), b.get(k, "<none>")
            else: yield from diffs(a[k], b[k], f"{path}/{k}")
    elif isinstance(a, (list, tuple)):
        if len(a) != len(b): yield f"{path}[len]", len(a), len(b)
        for i, (x, y) in enumerate(zip(a, b)): yield from diffs(x, y, f"{path}[{i}]")
    elif a != b:
        yield path, a, b
res = json.load(open(L / "results.json")), json.load(open(R / "results.json"))
where = [{p["id"]: Path(p["resultPath"]).parent for p in r["parts"]} for r in res]
left_over = 0
for row in cmp["raw"]:
    a = json.load(open(L / where[0][row["part"]] / row["path"]))
    b = json.load(open(R / where[1][row["part"]] / row["path"]))
    d = list(diffs(norm(a), norm(b)))
    if d:
        left_over += 1
        import collections
        kinds = collections.Counter(re.sub(r"\[[0-9]+\]", "[]", p) for p, _, _ in d)
        print("RAW", row["part"], row["path"], len(d), dict(kinds.most_common(6)))
        for p, x, y in d[:3]:
            print("   ", p, str(x)[:120], "|", str(y)[:120])
print("remaining", left_over, "of", len(cmp["raw"]))
