"""R50-L.16: 旧（基の実行ファイル）と新（理由を揃えた版）の surfaceCheck・surfaceCheckAll を同じ入力で走らせ、
判定（終了状態と、拒否の理由の名前を伏せた報告）が同じことと、理由が変わった行を記録する。
R50-L.15 の compare.py を写し、比べ方だけを変えた。新の報告の欄 scopeRuns は比べる前に除く。
使い方: compare.py <出力先> at-entry <at-entry の書き出しの置き場>
        compare.py <出力先> calls <呼び出しの記録の置き場>   （call-*-surfaceCheck* の各入力）
        compare.py <出力先> budget <range-budget の置き場> <range-budget-comparison の置き場>"""
import json, os, re, subprocess, sys, time
from pathlib import Path

OLD = Path(os.environ["OLD_BIN"])
NEW = Path(os.environ["NEW_BIN"])
REASONS = re.compile(r"notCovered|atomicCoverOnly|unknownSource|budgetExceeded")


def strip(x):
    """時間の欄と、新の報告だけにある scopeRuns を除く。"""
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items() if not k.endswith("Nanos") and k != "scopeRuns"}
    if isinstance(x, list):
        return [strip(v) for v in x]
    return x


def mask(x):
    """拒否の理由の名前を伏せる。判定（受理・拒否と拒否の位置）だけを比べるため。"""
    if isinstance(x, dict):
        return {k: mask(v) for k, v in x.items()}
    if isinstance(x, list):
        return [mask(v) for v in x]
    if isinstance(x, str):
        return REASONS.sub("<reason>", x)
    return x


def diffs(a, b, path=""):
    """二つの値の食い違う葉を (位置, 旧, 新) で返す。"""
    if isinstance(a, dict) and isinstance(b, dict):
        out = []
        for k in sorted(a.keys() | b.keys()):
            out += diffs(a.get(k), b.get(k), f"{path}/{k}")
        return out
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        out = []
        for i, (x, y) in enumerate(zip(a, b)):
            out += diffs(x, y, f"{path}/{i}")
        return out
    return [] if a == b else [(path, a, b)]


def run(argv, timing):
    t0 = time.monotonic()
    r = subprocess.run(["/usr/bin/time", "-v", "-o", str(timing), *map(str, argv)], capture_output=True, text=True)
    secs = round(time.monotonic() - t0, 3)
    m = re.search(r"Maximum resident set size \(kbytes\): (\d+)", timing.read_text())
    return r.returncode, secs, int(m.group(1)) if m else None, r.stdout + r.stderr


def compare(out, label, make_argv):
    row = {"label": label}
    seen = {}
    for side, b in (("old", OLD), ("new", NEW)):
        d = out / label.replace("/", "_") / side
        d.mkdir(parents=True, exist_ok=True)
        code, secs, rss, log = run(make_argv(b, d), d / "time.txt")
        (d / "log.txt").write_text(log)
        report = d / "report.json"
        data = json.loads(report.read_text()) if report.is_file() else None
        seen[side] = (code, strip(data))
        row[side] = {"exit": code, "seconds": secs, "maxRssKiB": rss,
                     "result": None if data is None else data.get("result", data.get("counts"))}
        if side == "new" and isinstance(data, dict) and "scopeRuns" in data:
            row["scopeRuns"] = data["scopeRuns"]
    row["sameVerdict"] = seen["old"][0] == seen["new"][0] and mask(seen["old"][1]) == mask(seen["new"][1])
    row["sameReport"] = seen["old"] == seen["new"]
    if not row["sameReport"]:
        row["diff"] = diffs(seen["old"][1], seen["new"][1])
    with (out / "rows.jsonl").open("a") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(json.dumps({k: row[k] for k in ("label", "sameVerdict", "sameReport")} |
                     {"old": row["old"]["exit"], "new": row["new"]["exit"], "diff": row.get("diff")},
                     ensure_ascii=False), flush=True)
    return row["sameVerdict"]


def at_entry(out, base):
    ok = True
    for folder in sorted(p for p in base.iterdir() if (p / "named-programs-corpus.json").is_file()):
        files = [folder / f"named-programs-{k}.json" for k in ("corpus", "builtins", "stdlib")]
        item, = json.loads(files[0].read_text())["inputs"]
        group, name = item["group"], item["name"]
        label = f"{base.name}/{folder.name}"
        ok &= compare(out, f"{label}/surfaceCheck",
                      lambda b, d: [b / "surfaceCheck", *files, group, name, d / "report.json"])
        ok &= compare(out, f"{label}/surfaceCheckAll",
                      lambda b, d: [b / "surfaceCheckAll", *files, d / "report.json"])
    return ok


def calls(out, base):
    ok = True
    for d in sorted(p for p in base.iterdir() if p.is_dir() and "-surfaceCheck" in p.name):
        files = [d / f"{k}.json" for k in ("corpus", "builtins", "stdlib")]
        if d.name.endswith("-surfaceCheckAll"):
            ok &= compare(out, f"{d.name}/surfaceCheckAll",
                          lambda b, x: [b / "surfaceCheckAll", *files, x / "report.json"])
            continue
        recorded = json.loads((d / "report.json").read_text()) if (d / "report.json").is_file() else None
        if not recorded or "input" not in recorded:
            item = json.loads(files[0].read_text())["inputs"][0]
            recorded = {"group": item["group"], "input": item["name"], "definition": None}
        group, name, definition = recorded["group"], recorded["input"], recorded.get("definition")
        ok &= compare(out, f"{d.name}/program",
                      lambda b, x: [b / "surfaceCheck", *files, group, name, x / "report.json"])
        if definition:
            ok &= compare(out, f"{d.name}/{definition}",
                          lambda b, x: [b / "surfaceCheck", *files, group, name, x / "report.json", definition])
    return ok


def budget(out, source, comparison):
    """range-budget の行ごとに、比較の段が作った候補なしの corpus と、書き出しの builtins・stdlib を使う。"""
    ok = True
    for d in sorted(p for p in comparison.iterdir() if (p / "corpus-without-candidates.json").is_file()):
        files = [d / "corpus-without-candidates.json", source / d.name / "builtins.json", source / d.name / "stdlib.json"]
        item = json.loads(files[0].read_text())["inputs"][0]
        group, name = item["group"], item["name"]
        ok &= compare(out, f"range-budget/{d.name}/surfaceCheck",
                      lambda b, x: [b / "surfaceCheck", *files, group, name, x / "report.json"])
        ok &= compare(out, f"range-budget/{d.name}/surfaceCheckAll",
                      lambda b, x: [b / "surfaceCheckAll", *files, x / "report.json"])
    return ok


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    mode = sys.argv[2]
    args = [Path(a) for a in sys.argv[3:]]
    ok = {"at-entry": at_entry, "calls": calls, "budget": budget}[mode](out, *args)
    print("SAME VERDICTS" if ok else "VERDICT DIFFERENCES FOUND")
    sys.exit(0 if ok else 1)
