"""開始版の E0519 の注記から読んだ値と、新しい版の data の値を同じ入力で比べる。

使い方: python3 compare.py <旧 CLI> <新 CLI> <出力 JSON> <入力 .bnt ...>
"""
import json
import re
import subprocess
import sys

OLD, NEW, OUT, *FILES = sys.argv[1:]
WORDS = ["requiredUpperBound", "knownUpperBound", "uncoveredAtom", "surface preorder"]
SOURCES = {
    "the scope comes from literal check conditions": None,
    "literal check conditions": "literalConditions",
    "the check conditions are not statically known at this call": "unknownConditions",
    "no local provenance for the same successful checked value at this call": "noProvenance",
    "numbering stopped; every Scope rule in this definition requires Top": "numberingStopped",
    "the final pass of local Scope analysis remains over budget; checked-value provenance was forgotten": "analysisBudget",
    "the effect flowing from this call or expression": "effectFlow",
}
BUDGET = re.compile(r"the (checkPathIn/checkRequestIn|At) analysis of this definition exceeded the (body|whole) (operations|items) limit \(([0-9,]+)\)")
NUMBERING = re.compile(r"Scope numbering for this definition exceeded the limit of ([0-9]+) events")


def run(cli, path):
    r = subprocess.run([cli, "check", "--diagnostics=json", path], capture_output=True, text=True, timeout=300)
    rows = []
    for line in (r.stdout + "\n" + r.stderr).splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if isinstance(d, dict) and "code" in d:
            rows.append(d)
    return r.returncode, rows


def old_values(d):
    """開始版の注記から機械の値を読む（R60.11b が直す前の読者と同じ読み方）。"""
    v = {"reason": None, "required": None, "known": None, "uncoveredAtom": None,
         "definition": None, "surfacePreorder": None, "source": None, "budget": []}
    m = re.search(r"\((notCovered|atomicCoverOnly|unknownSource|budgetExceeded)\)$", d["message"])
    v["messageReason"] = m.group(1) if m else None
    sources = []
    for n in d["notes"]:
        if n.startswith("reason: "):
            v["reason"] = n.removeprefix("reason: ")
        elif n.startswith("requiredUpperBound: "):
            v["required"] = n.removeprefix("requiredUpperBound: ")
        elif n.startswith("knownUpperBound: "):
            v["known"] = n.removeprefix("knownUpperBound: ")
        elif n.startswith("uncoveredAtom: "):
            v["uncoveredAtom"] = n.removeprefix("uncoveredAtom: ")
        elif n.startswith("source: "):
            s = n.removeprefix("source: ")
            sources.append("successfulCheck" if s.startswith("successful check in ") else SOURCES.get(s, "?" + s))
        elif n.startswith("scope call: "):
            m = re.fullmatch(r"scope call: (.*) at surface preorder ([0-9]+)", n)
            if m:
                v["definition"], v["surfacePreorder"] = m.group(1), int(m.group(2))
            else:
                m = re.fullmatch(r"scope call: (.*); budget exceeded; surface preorder unavailable", n)
                v["definition"] = m.group(1)
        else:
            m = BUDGET.search(n)
            if m:
                v["budget"].append({"analysis": "legacy" if m.group(1).startswith("check") else "at",
                                    "resource": m.group(3), "scope": m.group(2),
                                    "limit": int(m.group(4).replace(",", ""))})
            m = NUMBERING.search(n)
            if m:
                v["budget"].append({"analysis": "numbering", "resource": "events", "scope": "whole",
                                    "limit": int(m.group(1))})
    v["source"] = sorted(set(sources)) or None
    return v


def shown(r):
    return "Top (all targets)" if r is None else r


def new_values(d):
    s = d["data"]["scope"]
    v = {"reason": s["reason"], "uncoveredAtom": s["uncoveredAtom"], "surfacePreorder": s["surfacePreorder"],
         "budget": s["budget"] or [], "source": [s["source"]] if s["source"] else None,
         "messageReason": s["reason"]}
    v["definition"] = None if s["definition"] is None else (s["definition"] if s["definition"].startswith("%impl") else "." + s["definition"])
    if s["role"] == "effect":
        base = re.sub(r"\[.*$", "", s["uncoveredAtom"])
        atom = lambda r: base if r is None else base + r
        v["required"] = ", ".join(atom(r) for r in s["required"])
        v["known"] = ", ".join(atom(r) for r in s["known"])
    else:
        req = s["required"]
        if req is None:
            v["required"] = None
        elif s["role"] == "widen" and len(req) == 2:
            v["required"] = f"source {shown(req[0])}; destination {shown(req[1])}"
        else:
            v["required"] = ", ".join(shown(r) for r in req)
        v["known"] = None if s["known"] is None else ", ".join(shown(r) for r in s["known"])
    return v


def human(d):
    texts = [d["message"], *(d["notes"]), *(h["message"] for h in d["helps"])]
    texts += [l["label"] for l in [d.get("primary") or {"label": ""}, *d["secondary"]]]
    return [w for w in WORDS if any(w in t for t in texts)] + (["`.name"] if any(re.search(r"`\.\w", t) for t in texts) else [])


report = []
for f in FILES:
    old_exit, old = run(OLD, f)
    new_exit, new = run(NEW, f)
    oe = [d for d in old if d["code"] == "E0519"]
    ne = [d for d in new if d["code"] == "E0519"]
    row = {"file": f, "exit": [old_exit, new_exit], "e0519": [len(oe), len(ne)],
           "codes": [[d["code"] for d in old], [d["code"] for d in new]], "pairs": []}
    row["sameCodes"] = row["codes"][0] == row["codes"][1]
    for a, b in zip(oe, ne):
        ov, nv = old_values(a), new_values(b)
        # 開始版に注記の無い値（範囲の許容の誤りなど）は、比べずに記録する。
        diffs = {k: [ov[k], nv[k]] for k in ov if ov[k] not in (None, []) and ov[k] != nv[k]}
        row["pairs"].append({"role": b["data"]["scope"]["role"], "samePrimary": a["primary"] == {**b["primary"], "label": a["primary"]["label"]},
                             "sameSecondarySpans": [ (s["start"], s["end"]) for s in a["secondary"]] == [(s["start"], s["end"]) for s in b["secondary"]],
                             "old": ov, "new": nv, "diffs": diffs, "internalWordsInNew": human(b),
                             "notes": [a["notes"], b["notes"]], "label": [a["primary"]["label"], b["primary"]["label"]],
                             "message": [a["message"], b["message"]]})
    report.append(row)
json.dump(report, open(OUT, "w"), indent=1, ensure_ascii=False)
bad = [(r["file"], p["diffs"], p["internalWordsInNew"]) for r in report for p in r["pairs"] if p["diffs"] or p["internalWordsInNew"] or not p["samePrimary"] or not p["sameSecondarySpans"]]
bad += [(r["file"], "codes/exit", r["codes"]) for r in report if not r["sameCodes"] or r["exit"][0] != r["exit"][1]]
print("inputs", len(FILES), "e0519", sum(r["e0519"][0] for r in report), sum(r["e0519"][1] for r in report), "bad", len(bad))
for b in bad:
    print(json.dumps(b, ensure_ascii=False)[:600])
