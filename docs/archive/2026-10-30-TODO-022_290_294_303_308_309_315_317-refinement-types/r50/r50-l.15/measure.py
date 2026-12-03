"""R50-L.15: R50.20k と同じ corpus（mutate 済みの runs の corpus）と全体の入力で、新しい surfaceCheck の所要・最大常駐量・
判定を測り、前の行（runs の rows.jsonl と全体の入力の前の記録）と並べる。
使い方: measure.py <出力先> <名前,...（全体の入力は budget-whole-inner）> [上限秒]"""
import hashlib, json, os, re, subprocess, sys, time
from pathlib import Path

# 新しい surfaceCheck、R50.20k の採取先（runs・runs2・export・export2）、全体の入力の corpus と束、
# 全体の入力の前の記録（surface.json・time.log）の置き場。
NEW = Path(os.environ["NEW_SURFACE"])
K = Path(os.environ["R50_20K"])
FULL_CORPUS = Path(os.environ["FULL_CORPUS"])
FULL_PACK = Path(os.environ["FULL_PACK"])
FULL_PREV = Path(os.environ["FULL_PREV"])


def previous():
    rows = {}
    for f in (K / "runs/rows.jsonl", K / "runs2/rows.jsonl"):
        for line in f.read_text().splitlines():
            r = json.loads(line)
            rows[r["name"]] = r
    t = (FULL_PREV / "time.log").read_text()
    data = json.loads((FULL_PREV / "surface.json").read_text())
    rows["budget-whole-inner"] = {
        "name": "budget-whole-inner", "seconds": t and re.search(r"Elapsed.*: (\S+)", t).group(1),
        "maxRssKiB": int(re.search(r"Maximum resident set size \(kbytes\): (\d+)", t).group(1)),
        "result": data["result"], "checkNanos": data["checkNanos"], "preparationNanos": data["preparationNanos"]}
    return rows


def inputs(name):
    if name == "budget-whole-inner":
        return [FULL_CORPUS, FULL_PACK / "named-programs-builtins.json", FULL_PACK / "named-programs-stdlib.json"]
    for runs, export in (("runs", "export"), ("runs2", "export2")):
        corpus = K / runs / f"{name}-corpus.json"
        if corpus.is_file():
            d = K / export / "at-entry" / name
            return [corpus, d / "named-programs-builtins.json", d / "named-programs-stdlib.json"]
    raise SystemExit(f"unknown input {name}")


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    names = sys.argv[2].split(",")
    limit = int(sys.argv[3]) if len(sys.argv) > 3 else 3600
    prev = previous()
    for name in names:
        files = inputs(name)
        report, timing = out / f"{name}-surface.json", out / f"{name}-time.txt"
        t0 = time.monotonic()
        try:
            r = subprocess.run(["/usr/bin/time", "-v", "-o", str(timing), str(NEW), *map(str, files), "golden", name,
                                str(report)], capture_output=True, text=True, timeout=limit)
            code = r.returncode
            (out / f"{name}-surface.log").write_text(r.stdout + r.stderr)
        except subprocess.TimeoutExpired:
            code = 124
        secs = round(time.monotonic() - t0, 3)
        m = re.search(r"Maximum resident set size \(kbytes\): (\d+)", timing.read_text()) if timing.is_file() else None
        data = json.loads(report.read_text()) if report.is_file() else None
        p = prev.get(name, {})
        row = {"name": name, "corpusSha256": hashlib.sha256(files[0].read_bytes()).hexdigest(),
               "corpusBytes": files[0].stat().st_size,
               "exit": code, "seconds": secs, "maxRssKiB": int(m.group(1)) if m else None,
               "result": None if data is None else data.get("result"),
               "preparationNanos": None if data is None else data.get("preparationNanos"),
               "checkNanos": None if data is None else data.get("checkNanos"),
               "previous": {k: p.get(k) for k in ("corpusSha256", "exit", "seconds", "maxRssKiB", "result", "checkNanos")},
               "sameResult": None if data is None else data.get("result") == p.get("result")}
        with (out / "rows.jsonl").open("a") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
        print(json.dumps(row, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
