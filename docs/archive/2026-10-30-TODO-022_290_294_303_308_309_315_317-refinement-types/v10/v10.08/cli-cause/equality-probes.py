"""同じ入力から得た AtDetail をパターン照合と等号で比較する対照。"""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver", type=Path)
    parser.add_argument("capture", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location("at_detail_driver", args.driver)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    capture = args.capture.resolve()
    binary = capture / "bin/benitoite"
    root = capture / "cases/O097/detail/before"
    source = (root / "main.bnt").read_text()
    original = "b2c3911d5a8b9529695476c7b013b6e5f64bd300cca9b49dbe8389b0bf7046ee"
    fixed = "dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46"
    if mod.sha(source.encode()) != original or mod.sha(binary.read_bytes()) != fixed:
        raise ValueError("候補または元入力の指紋の違い")
    line, = [row for row in source.splitlines() if row.lstrip().startswith("if Scope.AtDetail.originalPattern")]
    failure = "Scope.AtDetail.failure(detail)"
    dynamic = "Scope.AtFailure.DynamicCondition"
    static = "Scope.AtFailure.StaticIndex"
    base = "Scope.AtDetail.patternBase(detail)"
    root_base = "Option.Some(Scope.PathBase.Root)"
    cwd_base = "Option.Some(Scope.PathBase.Cwd)"
    matches = {
        "match-failure-dynamic": (failure, dynamic), "match-failure-static": (failure, static),
        "match-pattern-base-root": (base, root_base), "match-pattern-base-cwd": (base, cwd_base),
    }
    conditions = {
        name: f"match {value} with\n    case {pattern} -> true\n    case _ -> false\n  end match"
        for name, (value, pattern) in matches.items()
    }
    conditions.update({
        "failure-source-eq-self": f"{dynamic} = {dynamic}", "failure-source-eq-other": f"{dynamic} = {static}",
        "failure-result-eq-itself": f"{failure} = {failure}", "failure-result-eq-source": f"{failure} = {dynamic}",
        "base-source-eq-self": f"{root_base} = {root_base}", "base-source-eq-other": f"{root_base} = {cwd_base}",
        "base-result-eq-itself": f"{base} = {base}", "base-result-eq-source": f"{base} = {root_base}",
    })
    out = args.out.resolve()
    out.mkdir()
    results = {}
    for name, expr in conditions.items():
        program = source.replace(line, f"  bind agrees <- {expr}\n  if agrees then")
        results[name] = mod.run_probe(root, out / name, "main.bnt", program,
                                      ["run", "--preflight=json", "main.bnt"], binary)
    if mod.sha(binary.read_bytes()) != fixed:
        raise ValueError("実行ファイルの指紋が変化した")
    receipt = {"binary_sha256": fixed, "original_sha256": original, "probes": results}
    (out / "equality.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({k: v["exit"] for k, v in results.items()}))


if __name__ == "__main__":
    main()
