# -*- coding: utf-8 -*-
# F-CONN 5 の二つの合成で、左右で SHA-256 の違う JSON の資料を開き、
# 旧の正規化（_COMPARE_RESULT_ROOT）が書き換える文字列が、どの欄に、どの置き場の形で出るかを数える。
import collections
import json
import os
import re
import sys
from pathlib import Path

OLD = re.compile(r"^[^\s]*?/(?=[a-z][a-z0-9-]*-[0-9]{4}(?:/|$))")
IGN = ("surface-report.json", "dependencies.json", "reuse-adoption.json", "stage-failure.json")


def ignored(path):
    name = os.path.basename(path)
    return name.endswith(".log") or path.startswith("reuse/") or name in IGN


L, R = Path(sys.argv[1]), Path(sys.argv[2])
res = [json.load(open(x / "results.json")) for x in (L, R)]
fields = collections.Counter()
forms = collections.Counter()
examples = {}
refs = collections.Counter()
ref_examples = {}


def classify(s, roots):
    m = OLD.match(s)
    if not m:
        return None
    prefix = m.group(0).rstrip("/")
    for root in roots:
        if prefix == root:
            return "abs-root"
        if root.endswith("/" + prefix):
            return "suffix-root:" + str(prefix.count("/") + 1)
    return "other:" + prefix


def walk(v, key, roots, where, ctx):
    if isinstance(v, dict):
        if {"path", "bytes", "sha256"} <= v.keys():
            ctx["refs"].append(v)
        for k, x in v.items():
            if k == "stdout" and isinstance(x, str):
                try:
                    walk(json.loads(x), "stdout>", roots, where + "/stdout>", ctx)
                except ValueError:
                    for line in x.splitlines():
                        try:
                            walk(json.loads(line), "stdout>", roots, where + "/stdout>lines", ctx)
                        except ValueError:
                            if OLD.search(line):
                                fields[(where + "/stdout>rawline", "?")] += 1
                continue
            walk(x, k, roots, where + "/" + k, ctx)
    elif isinstance(v, list):
        for x in v:
            walk(x, key, roots, where + "[]", ctx)
    elif isinstance(v, str) and "/" in v:
        c = classify(v, roots)
        if c is not None:
            field = re.sub(r"\[\]", "", where)
            fields[(field, c.split(":")[0] if c.startswith("suffix") else c[:6])] += 1
            forms[c if not c.startswith("other") else c] += 1
            examples.setdefault((field, c[:12]), (where, v[:200]))


parts = [{p["id"]: p for p in r["parts"]} for r in res]
checked = 0
for ident, sel in parts[0].items():
    other = parts[1].get(ident)
    if other is None:
        continue
    docs = []
    for root, row in ((L, sel), (R, other)):
        part = json.load(open(root / row["resultPath"]))
        c = part["command"]
        out = c[c.index("--output") + 1]
        docs.append((root / os.path.dirname(row["resultPath"]), part, [os.path.dirname(out)]))
    files = [{a["path"]: (a["bytes"], a["sha256"]) for a in d[1]["artifacts"] if not ignored(a["path"])}
             for d in docs]
    allfiles = [{a["path"]: (a["bytes"], a["sha256"]) for a in d[1]["artifacts"]} for d in docs]
    for path in sorted(files[0].keys() & files[1].keys()):
        if files[0][path] == files[1][path] or not path.endswith(".json"):
            continue
        checked += 1
        for side, (directory, part, roots) in enumerate(docs):
            try:
                value = json.load(open(directory / path))
            except ValueError:
                fields[("<unreadable json> " + path, "?")] += 1
                continue
            ctx = dict(refs=[])
            # 欄の場所は、資料の名前の末尾と欄のパスで集計する
            walk(value, "", roots, os.path.basename(path), ctx)
            if side == 0:
                for ref in ctx["refs"]:
                    # 参照先の候補: 部分の置き場からの相対、data/<root>/、資料の場所からの相対
                    cands = [ref["path"]]
                    if "root" in ref:
                        cands += [f"data/{ref['root']}/{ref['path']}", f"data/interval/{ref['root']}/{ref['path']}"]
                    base = os.path.dirname(path)
                    cands.append(os.path.normpath(os.path.join(base, ref["path"])))
                    hit = next((x for x in cands if x in allfiles[0]), None)
                    kind = ("missing" if hit is None else "ignored" if ignored(hit) else
                            "json" if hit.endswith(".json") else "digest")
                    refs[(os.path.basename(path), kind, os.path.splitext(ref["path"])[1])] += 1
                    ref_examples.setdefault((os.path.basename(path), kind), (ident, path, ref, hit))

print("checked differing json files:", checked)
print("== fields (field, form) count")
for (f, c), n in sorted(fields.items()):
    print(n, c, f)
print("== forms")
for k, n in forms.most_common():
    print(n, k)
print("== examples")
for k, v in sorted(examples.items()):
    print(k, v)
print("== references in differing files (file, referent kind, ext)")
for k, n in sorted(refs.items()):
    print(n, k)
for k, v in sorted(ref_examples.items()):
    print(k, json.dumps(v)[:400])
