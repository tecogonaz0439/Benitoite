"""R50-L.15: 旧（基の実行ファイル）と新（索引の版）の surfaceCheck・surfaceCheckAll を同じ入力で走らせ、
報告（時間の欄を除く）・終了状態・書き出したファイルを比べる。
使い方: compare.py <出力先> at-entry <at-entry の書き出しの置き場>
        compare.py <出力先> exports <書き出しの置き場>   （at-entry と同じ。加えて各定義を fn: で選ぶ経路も走らせる）
        compare.py <出力先> replay <part.json>   （F-CONN の部分の argv を、出力先だけ替えて再生する）
        compare.py <出力先> calls <呼び出しの記録の置き場>   （call-*-surfaceCheck* の各入力を、全プログラムの経路と、
            記録の報告が関数を選んでいれば同じ fn: の経路で走らせる）"""
import hashlib, json, os, re, subprocess, sys, time
from pathlib import Path

# 旧と新の実行ファイルの置き場（formal/.lake/build/bin）。
OLD = Path(os.environ["OLD_BIN"])
NEW = Path(os.environ["NEW_BIN"])


def strip(x):
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items() if not k.endswith("Nanos")}
    if isinstance(x, list):
        return [strip(v) for v in x]
    return x


def tree_hashes(d):
    if not d.exists():
        return None
    if d.is_file():
        return hashlib.sha256(d.read_bytes()).hexdigest()
    return {str(p.relative_to(d)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(d.rglob("*")) if p.is_file()}


def run(argv, timing):
    t0 = time.monotonic()
    r = subprocess.run(["/usr/bin/time", "-v", "-o", str(timing), *map(str, argv)], capture_output=True, text=True)
    secs = round(time.monotonic() - t0, 3)
    m = re.search(r"Maximum resident set size \(kbytes\): (\d+)", timing.read_text())
    return r.returncode, secs, int(m.group(1)) if m else None, r.stdout + r.stderr


def compare(out, label, make_argv, outputs):
    """make_argv(bin, side_dir) は argv を、outputs(side_dir) は比べる出力の (報告, [その他の出力]) を返す。"""
    row = {"label": label}
    seen = {}
    for side, b in (("old", OLD), ("new", NEW)):
        d = out / label.replace("/", "_") / side
        d.mkdir(parents=True, exist_ok=True)
        code, secs, rss, log = run(make_argv(b, d), d / "time.txt")
        (d / "log.txt").write_text(log)
        report, others = outputs(d)
        data = json.loads(report.read_text()) if report.is_file() else None
        seen[side] = (code, strip(data), [tree_hashes(o) for o in others])
        row[side] = {"exit": code, "seconds": secs, "maxRssKiB": rss,
                     "result": None if data is None else data.get("result", data.get("counts"))}
    row["same"] = seen["old"] == seen["new"]
    if not row["same"]:
        row["diff"] = {k: [seen["old"][i], seen["new"][i]] for i, k in enumerate(("exit", "report", "outputs"))
                       if seen["old"][i] != seen["new"][i]}
    with (out / "rows.jsonl").open("a") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(json.dumps({k: row[k] for k in ("label", "same")} | {"old": row["old"]["exit"], "new": row["new"]["exit"],
                     "result": row["new"]["result"]}, ensure_ascii=False), flush=True)
    return row["same"]


def at_entry(out, base, with_definitions=False):
    """書き出しの置き場の各入力を、全プログラムの経路で走らせる。with_definitions なら、各定義を fn: で選ぶ経路も走らせる。"""
    ok = True
    for folder in sorted(p for p in base.iterdir() if (p / "named-programs-corpus.json").is_file()):
        files = [folder / f"named-programs-{k}.json" for k in ("corpus", "builtins", "stdlib")]
        item, = json.loads(files[0].read_text())["inputs"]
        group, name = item["group"], item["name"]
        label = f"{base.name}/{folder.name}"
        ok &= compare(out, f"{label}/surfaceCheck",
                      lambda b, d: [b / "surfaceCheck", *files, group, name, d / "report.json"],
                      lambda d: (d / "report.json", []))
        ok &= compare(out, f"{label}/surfaceCheckAll",
                      lambda b, d: [b / "surfaceCheckAll", *files, d / "report.json"],
                      lambda d: (d / "report.json", []))
        if with_definitions:
            # 定義の名前は "need (fn:43)" の形なので、括弧の中の fn: の番号を選ぶ。
            for definition in [m for d in item["definitions"] for m in re.findall(r"fn:\d+", d["name"])]:
                ok &= compare(out, f"{label}/surfaceCheck-{definition}",
                              lambda b, d, x=definition: [b / "surfaceCheck", *files, group, name, d / "report.json", x],
                              lambda d: (d / "report.json", []))
    return ok


def replay(out, part_file):
    part = json.loads(part_file.read_text())
    ok = True
    for i, c in enumerate(part["commandExits"]):
        argv = c["argv"]
        exe = Path(argv[0]).name
        if exe not in ("surfaceCheck", "surfaceCheckAll"):
            continue
        rpos = 6 if exe == "surfaceCheck" else 4
        def make(b, d, argv=argv, exe=exe, rpos=rpos):
            a = [str(b / exe), *argv[1:]]
            a[rpos] = str(d / "report.json")
            for flag, name in (("--write-queries", "queries"), ("--write-certificates", "certificates.json")):
                if flag in a:
                    a[a.index(flag) + 1] = str(d / name)
            return a
        def outs(d):
            return d / "report.json", [d / "queries", d / "certificates.json"]
        ok &= compare(out, f"{part['id']}/{i:04d}-{exe}", make, outs)
    return ok


def calls(out, base):
    ok = True
    for d in sorted(p for p in base.iterdir() if p.is_dir() and "-surfaceCheck" in p.name):
        files = [d / f"{k}.json" for k in ("corpus", "builtins", "stdlib")]
        if d.name.endswith("-surfaceCheckAll"):
            ok &= compare(out, f"{d.name}/surfaceCheckAll",
                          lambda b, x: [b / "surfaceCheckAll", *files, x / "report.json"],
                          lambda x: (x / "report.json", []))
            continue
        recorded = json.loads((d / "report.json").read_text()) if (d / "report.json").is_file() else None
        if not recorded or "input" not in recorded:
            # 準備で断る入力は報告の group と input を持たないので、corpus の最初の入力を使う。
            item = json.loads(files[0].read_text())["inputs"][0]
            recorded = {"group": item["group"], "input": item["name"], "definition": None}
        group, name, definition = recorded["group"], recorded["input"], recorded.get("definition")
        ok &= compare(out, f"{d.name}/program",
                      lambda b, x: [b / "surfaceCheck", *files, group, name, x / "report.json"],
                      lambda x: (x / "report.json", []))
        if definition:
            ok &= compare(out, f"{d.name}/{definition}",
                          lambda b, x: [b / "surfaceCheck", *files, group, name, x / "report.json", definition],
                          lambda x: (x / "report.json", []))
    return ok


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    mode, arg = sys.argv[2], Path(sys.argv[3])
    ok = {"at-entry": at_entry, "exports": lambda o, a: at_entry(o, a, True), "replay": replay, "calls": calls}[mode](out, arg)
    print("ALL SAME" if ok else "DIFFERENCES FOUND")
    sys.exit(0 if ok else 1)
