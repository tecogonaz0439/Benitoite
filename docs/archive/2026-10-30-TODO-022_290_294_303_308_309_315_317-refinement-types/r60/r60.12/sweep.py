"""基準と新しい CLI を全ての .bnt に掛け、符号・重さ・主位置・終了状態の一致と文の変化を数える。

使い方: python3 sweep.py <crates/benitoite の場所> <基準の CLI> <新しい CLI>
"""
import json, subprocess, sys, os, concurrent.futures as cf
root, OLD, NEW = sys.argv[1:4]
files = []
for d in ("tests", "testdata", "examples"):
    for dp, _, fs in os.walk(os.path.join(root, d)):
        files += [os.path.join(dp, f) for f in fs if f.endswith(".bnt")]
files.sort()
def run(binary, f):
    p = subprocess.run([binary, "check", "--diagnostics=json", f], capture_output=True, text=True, cwd=root, timeout=120)
    ds = []
    for l in (p.stdout + p.stderr).splitlines():
        l = l.strip()
        if l.startswith("{"):
            try: d = json.loads(l)
            except Exception: continue
            if "code" in d:
                pr = d.get("primary") or {}
                ds.append(d)
    return p.returncode, ds
def key(d):
    pr = d.get("primary") or {}
    return (d.get("code"), d.get("severity"), pr.get("file"), pr.get("start",{}).get("offset"), pr.get("end",{}).get("offset"))
def one(f):
    try:
        a = run(OLD, f)
        b = run(NEW, f)
    except subprocess.TimeoutExpired:
        return f, "timeout", []
    if a[0] != b[0] or [key(d) for d in a[1]] != [key(d) for d in b[1]]:
        return f, "codediff", [a[0], b[0], [key(d) for d in a[1]], [key(d) for d in b[1]]]
    changed = [d2.get("code") for d1, d2 in zip(a[1], b[1]) if d1 != d2]
    return f, "textdiff" if changed else "same", changed
res = list(cf.ThreadPoolExecutor(4).map(one, files))
summary = {}
for f, k, extra in res:
    summary[k] = summary.get(k, 0) + 1
print(json.dumps(summary))
for f, k, extra in res:
    if k != "same": print(k, os.path.relpath(f, root), extra)
