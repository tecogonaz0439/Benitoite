"""旧版との同一性、三つのメモリ退行の検出、カタログを倍にした場合の合格を確かめる。"""

import argparse
import ast
import hashlib
from itertools import cycle
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch


HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "scripts/check.sh").is_file())
BASE = "809e6e2aad142fb66dea58f5eedb3ae4e0000157"
NAMED = "crates/benitoite/tests/desugar_export/check_named.py"
P1 = "formal/tests/p1_scope.py"
TEST = "formal/tests/test_named_final.py"
CATALOG = "formal/Benitoite/Exchange/standard/catalog.json"
ROLES = ("corpus", "builtins", "stdlib", "coverage")
FIXTURE = HERE / "named-final-input.json"
SOURCES = (NAMED, P1, "scripts/check/formal_plan.py", "scripts/check/formal_interval.py",
           "scripts/check/interval_artifacts.py", CATALOG)


def old_source(name):
    return subprocess.check_output(["git", "show", f"{BASE}:{name}"], cwd=ROOT)


def put(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def snapshot(root, *, baseline=False):
    for name in SOURCES:
        put(root / name, old_source(name) if baseline else (ROOT / name).read_bytes())


def rejected(action, *expected):
    try:
        action()
    except expected as error:
        return type(error).__name__, str(error)
    raise AssertionError("expected comparison to fail")


def probe(root, directory):
    sys.path.insert(0, str(root / "scripts/check"))
    import formal_plan

    named = runpy.run_path(str(root / NAMED))
    p1 = named["P1_SCOPE"]
    fixture = json.loads(FIXTURE.read_bytes())
    manifest = fixture["manifest"]
    for name, data in fixture["files"].items():
        put(directory / name, data.encode("utf-8"))

    paths = [directory / f"named-programs-{role}.json" for role in ROLES]
    work = directory / "surface-check"
    scope = p1["named_scope"](directory, manifest)
    scope.write()
    with patch.object(subprocess, "run", side_effect=FileNotFoundError("desugarDiff")):
        stop = rejected(lambda: named["check_programs"](directory, manifest, scope), FileNotFoundError)
        if stop != ("FileNotFoundError", "desugarDiff"):
            raise AssertionError(stop)

    scoped = directory / "p1-scope"
    outputs = {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in
               (scope.output, scoped / "outside-inputs.json", *(scoped / path.name for path in paths))}
    routing = named["routing_entries"](directory)
    programs, batch, outside = formal_plan.read_surface_exchange(paths[:3], work)
    for key, report in programs.items():
        outputs["surface/" + "/".join(key)] = hashlib.sha256((json.dumps(report) + "\n").encode()).hexdigest()

    failures = {}
    with patch.dict(manifest["programs"][1], {"p1Outside": []}):
        failures["P1 outside"] = rejected(lambda: p1["named_scope"](directory, manifest), ValueError)

    def change(path, update, action, *expected):
        data = path.read_bytes()
        path.write_bytes(update(data))
        try:
            return rejected(action, *expected)
        finally:
            path.write_bytes(data)

    failures["scoped header"] = change(
        scoped / paths[0].name, lambda data: data.replace(b'"tailMatch":[1,0]}', b'"tailMatch":[2,0]}'),
        lambda: named["check_programs"](directory, manifest, scope, prepared=True), AssertionError)
    failures["rejected sidecar"] = change(
        paths[3], lambda data: data.replace(b'"matches": []', b'"matches": [{}]'),
        lambda: named["routing_entries"](directory), AssertionError)
    failures["surface hash"] = change(
        work / "input-0000/program/report-0.json",
        lambda data: data.replace(b'"ok": true', b'"ok": null'),
        lambda: formal_plan.read_surface_exchange(paths[:3], work), ValueError)
    print(json.dumps(dict(outputs=outputs, routing=routing, batch=batch, outside=list(outside.items()),
                          scope=list(scope.rows.values()), failures=failures), ensure_ascii=False))


def compare(directory):
    # 古いモジュールと作業木のモジュールが混ざらないよう、版ごとに別の Python で動かす
    # （設計書 07-03「結果の保存と引用」）。
    def run(label, root):
        return json.loads(subprocess.check_output(
            [sys.executable, "-B", __file__, "--probe", str(root), str(directory / label)],
            cwd=root, timeout=60))

    baseline = directory / "baseline"
    snapshot(baseline, baseline=True)
    before, after = run("base-input", baseline), run("current-input", ROOT)
    for key in before:
        if before[key] != after[key]:
            raise AssertionError(f"baseline differs: {key}: {before[key]!r} != {after[key]!r}")
    if len(after["outputs"]) != 7 or len(after["failures"]) != 4:
        raise AssertionError("incomplete comparison")
    print("baseline: 7 byte-identical outputs; same routing, batch and P1 judgment; 4 identical failures")


def function_span(source, name):
    node, = (node for node in ast.parse(source).body if isinstance(node, ast.FunctionDef) and node.name == name)
    return node.lineno - 1, node.end_lineno


def check_double_catalog(root):
    snapshot(root)
    put(root / TEST, (ROOT / TEST).read_bytes())
    path = root / CATALOG
    original_size = path.stat().st_size
    catalog = json.loads(path.read_bytes())

    def encode(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8")

    # P1 の対象外名を増やさず、展開する定義だけを増やす。
    definitions = catalog["definitions"]
    templates = [row for row in definitions if "outOfScope" not in row["scope"]]
    size = len(encode(catalog)) + 1
    for index, row in enumerate(cycle(templates)):
        if size >= 2 * original_size:
            break
        clone = dict(row, key=f"synthetic-catalog-{index}")
        definitions.append(clone)
        size += len(encode(clone)) + 1
    path.write_bytes(encode(catalog) + b"\n")
    enlarged_size = path.stat().st_size
    if enlarged_size < 2 * original_size:
        raise AssertionError(f"catalog did not double: {original_size} -> {enlarged_size} bytes")
    print(f"catalog: {original_size} -> {enlarged_size} bytes", flush=True)
    subprocess.run([sys.executable, "-B", TEST, "-v", "NamedFinalTests.test_streaming_memory"],
                   cwd=root, timeout=60, check=True)


def mutations(directory):
    for name, expected in (("retain", "check_programs/write"), ("discard", "check_programs/write"),
                           ("old-scope", "named_scope")):
        root = directory / name
        snapshot(root)
        put(root / TEST, (ROOT / TEST).read_bytes())
        if name == "old-scope":
            path = root / P1
            source = path.read_text(encoding="utf-8")
            old = old_source(P1).decode("utf-8")
            start, end = function_span(source, "named_scope")
            old_start, old_end = function_span(old, "named_scope")
            lines = source.splitlines(keepends=True)
            lines[start:end] = old.splitlines(keepends=True)[old_start:old_end]
        else:
            path = root / NAMED
            source = path.read_text(encoding="utf-8")
            start, _ = function_span(source, "check_programs")
            lines = source.splitlines(keepends=True)
            prefix = "    retained = " if name == "retain" else "    "
            lines.insert(start + 1, prefix + 'read(directory / "named-programs-corpus.json")\n')
        path.write_text("".join(lines), encoding="utf-8")
        run = subprocess.run([sys.executable, "-B", TEST, "-v"], cwd=root, timeout=60,
                             capture_output=True, text=True)
        match = re.search(re.escape(expected) + r": whole-document regression: (\d+) >= (\d+) bytes", run.stderr)
        if run.returncode != 1 or not match:
            raise AssertionError(f"{name}: unexpected exit {run.returncode}\n{run.stdout}\n{run.stderr}")
        print(f"{name}: {expected} rejected ({match[1]} >= {match[2]} bytes)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--mutations", action="store_true", help="作業木の一時写しで三つの退行を試す")
    mode.add_argument("--double-catalog", action="store_true", help="作業木の一時写しでカタログを倍にして試す")
    parser.add_argument("--probe", nargs=2, type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe:
        probe(*args.probe)
    else:
        with TemporaryDirectory() as temporary:
            action = mutations if args.mutations else check_double_catalog if args.double_catalog else compare
            action(Path(temporary))


if __name__ == "__main__":
    main()
