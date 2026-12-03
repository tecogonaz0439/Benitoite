"""固定済みの捕捉を読み、別の空ディレクトリ内だけで原因を切り分ける。"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess


def sha(data):
    return hashlib.sha256(data).hexdigest()


def run_probe(source_root, destination, filename, source, argv, binary):
    shutil.copytree(source_root, destination)
    (destination / filename).write_text(source)
    (destination / "home").mkdir(exist_ok=True)
    env = {"LC_ALL": "C", "TZ": "UTC", "HOME": str(destination / "home")}
    run = subprocess.run([str(binary), *argv], cwd=destination, env=env, capture_output=True)
    result = {"argv": argv, "fixture_sha256": sha(source.encode()), "exit": run.returncode}
    for stream, data in (("stdout", run.stdout), ("stderr", run.stderr)):
        (destination.parent / (destination.name + "." + stream)).write_bytes(data)
        result[stream + "_bytes"] = len(data)
        result[stream + "_sha256"] = sha(data)
    if argv[0] == "run":
        result["value"] = run.stdout.decode()
        lines = run.stderr.decode().splitlines()
        result["preflight"] = bool(lines and json.loads(lines[0])["kind"] == "runPreflight")
        result["diagnostics_after_preflight"] = lines[1:]
    else:
        report = json.loads(run.stdout)
        result["report"] = report["kind"]
        result["diagnostics"] = [entry["code"] for entry in report["diagnostics"]]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    capture = args.capture.resolve()
    binary = capture / "bin/benitoite"
    binary_sha = sha(binary.read_bytes())
    if binary_sha != "dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46":
        raise ValueError("候補の実行ファイルの指紋が異なる")
    dest = args.out.resolve()
    dest.mkdir()
    source_root = capture / "cases/O097/detail/before"
    program = (source_root / "main.bnt").read_text()
    if sha(program.encode()) != "b2c3911d5a8b9529695476c7b013b6e5f64bd300cca9b49dbe8389b0bf7046ee":
        raise ValueError("O097 の入力の指紋が異なる")
    line, = [row for row in program.splitlines() if row.lstrip().startswith("if Scope.AtDetail.originalPattern")]
    condition = line.strip().removeprefix("if ").removesuffix(" then")
    terms = condition.split(" and ")
    ids = ["original-pattern", "original-target", "failure", "pattern-base", "resolved-patterns", "resolved-target"]
    if len(terms) != len(ids):
        raise ValueError("O097 の比較項目数が異なる")
    receipt = {"binary_sha256": binary_sha, "inputs": {}, "probes": {}}
    receipt["inputs"]["O097/detail"] = sha(program.encode())
    variants = {"original": condition, "print-failure": "true", **dict(zip(ids, terms))}
    run_argv = ["run", "--preflight=json", "main.bnt"]
    for name, term in variants.items():
        fixture = program.replace(line, "  if " + term + " then")
        receipt["probes"][name] = run_probe(source_root, dest / name, "main.bnt", fixture, run_argv, binary)
    source_root = capture / "cases/DET-L14/refinement-syntax-s8-range-parameter-accepted/before"
    filename = "refinement-syntax-s8-range-parameter-accepted.bnt"
    source = (source_root / filename).read_text()
    receipt["inputs"]["DET-L14/refinement-syntax-s8-range-parameter-accepted"] = sha(source.encode())
    preamble = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\n"
    for name, program in (("grammar-original", source), ("grammar-with-imports", preamble + source)):
        receipt["probes"][name] = run_probe(source_root, dest / name, filename, program, ["check", "--report=json", filename], binary)
    if binary_sha != sha(binary.read_bytes()):
        raise ValueError("実行中に候補が変わった")
    (dest / "results.json").write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({k: [v["exit"], v.get("value", v.get("diagnostics"))] for k, v in receipt["probes"].items()}, ensure_ascii=False))


if __name__ == "__main__":
    main()
