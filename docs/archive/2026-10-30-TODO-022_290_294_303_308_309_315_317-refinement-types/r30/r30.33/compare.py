"""停止箇所の再現。受理の不一致は終了1とし、期待の成功へ読み替えない。"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time
from mutations import mutate


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("exports", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--case")
    args = parser.parse_args()
    repo = next(p for p in Path(__file__).resolve().parents if (p / "Cargo.toml").is_file())
    observed = json.loads((args.exports / "rust-observed.json").read_text())
    args.output.mkdir(parents=True, exist_ok=True)
    rows = []
    for case in observed:
        if args.case and case["name"] != args.case:
            continue
        name = case["name"]
        directory = args.exports / name
        files = [directory / f"named-programs-{kind}.json" for kind in ("corpus", "builtins", "stdlib")]
        corpus = json.loads(files[0].read_text())
        item, = corpus["inputs"]
        assert not item["excluded"]
        assert all("inScope" in d["scope"] or "accessor" in d["scope"] for d in item["definitions"])
        mutate(corpus, case.get("mutation"))
        if case.get("limits") is not None:
            corpus["inputs"][0]["scopeAcceptance"]["limits"] = case["limits"]
        else:
            assert item["scopeAcceptance"]["limits"] == {
                "body":{"operations":16384,"items":512},
                "whole":{"operations":65536,"items":2048}}
        actual = args.output / (name + "-corpus.json")
        actual.write_text(json.dumps(corpus, ensure_ascii=False) + "\n")
        files[0] = actual
        report = args.output / f"{name}-surface.json"
        start = time.monotonic()
        try:
            result = subprocess.run(
                [str(repo / "formal/.lake/build/bin/surfaceCheck"), *map(str, files),
                 "golden", name, str(report)], capture_output=True, text=True, timeout=600,
            )
        except subprocess.TimeoutExpired as error:
            raw = (error.stdout or b"") + (error.stderr or b"")
            (args.output / f"{name}-surface.log").write_bytes(raw)
            row = {**case, "classification":"timeout", "leanAccepted":None, "matches":False,
                   "exit":124, "seconds":round(time.monotonic()-start,3), "result":None}
            rows.append(row)
            (args.output / "comparison.json").write_text(json.dumps(rows, indent=2)+"\n")
            print(json.dumps(row, ensure_ascii=False))
            return 124
        raw = result.stdout + result.stderr
        (args.output / f"{name}-surface.log").write_text(raw)
        data = json.loads(report.read_text()) if report.is_file() else None
        comparable = (data is not None and isinstance(data.get("result"), dict)
                      and data["result"].get("ok") is (result.returncode == 0)
                      and result.returncode in (0, 1))
        lean = data["result"]["ok"] if comparable else None
        row = {**case, "sourceAccepted": case["accepted"], "accepted": case["accepted"] if case.get("limits") is None else None, "leanAccepted": lean, "matches": case["accepted"] == lean if comparable and case.get("limits") is None else None,
               "classification": ("preparation" if result.returncode == 2 else
                 "unavailable" if not comparable else
                 "budget-unconnected" if case.get("limits") is not None else
                 "match" if case["accepted"] == lean else "P1" if case["accepted"] else "Lean-more"),
               "exit": result.returncode, "seconds": round(time.monotonic() - start, 3),
               "result": None if data is None else data["result"],
               "inputs": [{"file": file.name, "bytes": file.stat().st_size,
                           "sha256": hashlib.sha256(file.read_bytes()).hexdigest()} for file in files]}
        rows.append(row)
        print(json.dumps({k:row[k] for k in ("name","classification","accepted","leanAccepted","exit","seconds","result")}, ensure_ascii=False))
    (args.output / "comparison.json").write_text(json.dumps(rows, indent=2) + "\n")
    return 0 if rows and all(row["matches"] for row in rows) else 1


if __name__ == "__main__":
    raise SystemExit(main())
