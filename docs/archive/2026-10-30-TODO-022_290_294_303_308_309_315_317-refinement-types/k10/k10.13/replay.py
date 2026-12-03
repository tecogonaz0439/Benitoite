#!/usr/bin/env python3
"""旧入力と照合し、本体ごとの上限と実入口の報告を採取する。"""

import argparse
import difflib
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import signal
import subprocess
import sys
from time import monotonic

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OLD = HERE.parent / "k10-p.01"
ARCHIVE = OLD / "evidence/run1"
SHIM = HERE / "capture.sh"
DOCS = ("corpus.json", "builtins.json", "stdlib.json")
LIMITS = {"1": (1, 10), "10": (10, 100), "9000": (9000, 90000),
          "default": (100000, 1000000)}
COMMAND_DEADLINE = monotonic() + 1190


def require(test, message):
    if not test:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def digest(data):
    return dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())


def case_id(case):
    return "/".join(case[key] for key in ("shape", "entry", "budget"))


def source_for(case):
    entry = REPO / case["input"]
    return entry if case["entry"] == "file" else entry / "main.bnt"


def audit_inputs():
    hashes = {}
    for line in (ARCHIVE / "trial.sha256").read_text().splitlines():
        sha, name = line.split("  ", 1)
        require(name not in hashes, f"元の指紋一覧に重複: {name}")
        hashes[name] = sha
    old_inputs = OLD / "inputs"
    cases, ledger, patches, seen = [], [], [], set()
    for shape in ("bind-slot", "list", "branch"):
        for entry in ("file", "project"):
            for budget, pair in LIMITS.items():
                rel = Path(shape, entry, budget)
                old = old_inputs / rel
                names = {"main.bnt"} if entry == "file" else {"main.bnt", "package.bnt"}
                require({p.name for p in old.iterdir()} == names, f"元入力のファイル構成: {rel}")
                old_main = old / "main.bnt"
                new_main = HERE / "inputs" / rel / "main.bnt" if shape == "list" else old_main
                if entry == "project" and shape == "list":
                    new_package = new_main.with_name("package.bnt")
                    require(new_package.read_bytes() == (old / "package.bnt").read_bytes(), f"設定が変化: {rel}")
                    seen.add(new_package)
                for name in sorted(names):
                    src = old / name
                    selected = new_main.with_name(name)
                    key = str(src.relative_to(REPO))
                    a, b = src.read_bytes(), selected.read_bytes()
                    require(digest(a)["sha256"] == hashes[key], f"元の指紋と違う: {key}")
                    if shape == "list" and name == "main.bnt":
                        original = b"function one() -> Integer{v | v = 1}\n  1\n"
                        fixed = b"function one() -> Integer{v | v = 1}\n  return 1\n"
                        require(a.count(original) == 1 and b == a.replace(original, fixed),
                                f"one の return 以外が変化: {rel}")
                        seen.add(selected)
                        patches.extend(difflib.unified_diff(
                            a.decode().splitlines(keepends=True), b.decode().splitlines(keepends=True),
                            key, str(selected.relative_to(REPO))))
                    else:
                        require(a == b, f"元の入力と異なる: {key}")
                    ledger.append(dict(case=str(rel), old=key, new=str(selected.relative_to(REPO)),
                                       before=digest(a), after=digest(b)))
                requested = new_main if entry == "file" else new_main.parent
                cases.append(dict(shape=shape, entry=entry, budget=budget, input=str(requested.relative_to(REPO))))
                bodies(source_for(cases[-1]), pair[0], entry == "project")
    require({p for p in (HERE / "inputs").rglob("*") if p.is_file()} == seen,
            "リストの写しに過不足がある")
    return cases, ledger, "".join(patches)


def bodies(path, probe_steps, project=False):
    data = path.read_bytes()
    source = str(path.relative_to(REPO))
    inherited, inherited_from = 100000, "default"
    if project:
        config = path.with_name("package.bnt").read_text()
        expected = '  proof-steps "17000"\n' if probe_steps != 100000 else ""
        require(config == f'limits\n{expected}  max-call-stack "2MiB"\nend limits\n', f"設定内容: {source}")
        if expected:
            inherited, inherited_from = 17000, "entryPackage"

    def pos(offset):
        return dict(line=data[:offset].count(b"\n") + 1, offset=offset,
                    column=len(data[data.rfind(b"\n", 0, offset) + 1:offset].decode()) + 1)

    rows = {}
    for match in re.finditer(rb"(?m)^(?:@proofSteps\((\d+)\)\n)?function (\w+)(?:\[|\()", data):
        attr, name = match.groups()
        symbol = name.decode()
        n = None if attr is None else int(attr)
        require(symbol not in rows, f"宣言が重複: {source}/{symbol}")
        rows[symbol] = dict(symbol=symbol, owner="root", file=source,
                            start=pos(match.start(2)), end=pos(match.end(2)), attribute=n,
                            value=inherited if n is None else n, source=inherited_from if n is None else "function")
    if "probe" in rows:
        require(rows["probe"]["value"] == probe_steps, f"元資料と独立期待の値が違う: {source}")
    return dict(value=inherited, source=inherited_from), rows


def check_rust(report, entry_limit, expected):
    require(report["kind"] == "checkReport" and report["schemaVersion"] == 1, "通常報告の形式")
    # 既存の計数名を記録する。未報告を 0 としては扱わない。
    proof = report["proofSteps"]
    require(proof["limit"] == entry_limit and proof["packages"] == [], "通常報告の入口・依存の上限")
    attrs = {name for name, row in expected.items() if row["attribute"] is not None}
    for row in proof["functions"]:
        name, location = row["symbol"], row["location"]
        require(name in attrs, f"属性の報告に重複または想定外の宣言: {name}")
        attrs.remove(name)
        exp = expected[name]
        require(row["limit"] == dict(value=exp["value"], source="function")
                and "package" not in row and "alias" not in row
                and (REPO / location["file"]).resolve() == REPO / exp["file"]
                and location["start"] == exp["start"] and location["end"] == exp["end"], f"属性の報告値または位置: {name}")
    require(not attrs, f"属性の報告がない: {attrs}")
    require(proof["counting"] == "proof-steps-v1"
            and all(type(proof[key]) is int and proof[key] >= 0 for key in ("maxUsed", "totalUsed"))
            and all(type(proof["work"][key]) is int and proof["work"][key] >= 0
                    for key in ("maxPerCondition", "queries", "totalUsed")), "Rust の手数が未報告または不正")


def index_bodies(directory, expected, entry):
    doc = read(directory / DOCS[0])
    item, = doc["inputs"]
    require(doc["version"] == 20 and item["group"] == "formal-check"
            and item["name"] == (str(Path(entry) / "main.bnt") if (REPO / entry).is_dir() else entry)
            and item["excluded"] == [] and item["impls"] == [], "corpus の版・入力・実装")
    indexed, seen, extras = {}, set(), []
    for definition in item["definitions"]:
        scope = definition["scope"]
        name, key = definition["name"].rsplit(" (", 1)
        key = key.removesuffix(")")
        if "accessor" in scope:
            # record の生成アクセサはソースの関数宣言と別の種類の定義である。
            extras.append(dict(name=name, key=key, kind="accessor"))
        else:
            surface = scope["inScope"]["surface"]
            symbol = name.rsplit(".", 1)[-1]
            require(symbol not in seen and symbol in expected and re.fullmatch(r"fn:[0-9]+", key),
                    f"交換に過剰・重複した本体または未知の鍵: {name}/{key}")
            exp = expected[symbol]
            require((surface["package"], surface["implementation"], surface["method"]) == ("root", None, None)
                    and surface["header"]["proofSteps"] == exp["attribute"]
                    and type(surface["effectiveProofSteps"]) is int and surface["effectiveProofSteps"] == exp["value"],
                    f"宣言の位置と結んだ本体の上限が異なる: {exp} / {surface['effectiveProofSteps']}")
            seen.add(symbol)
            indexed[(0, len(indexed), 1)] = dict(exp, definition=name, key=key)
    require(seen == expected.keys(), f"交換に本体の欠落: {expected.keys() - seen}")
    return item, indexed, extras


def execute(argv, prefix, stdout, env=None, cwd=REPO):
    start = monotonic()
    termination = "exited"
    with stdout.open("wb") as out, prefix.with_suffix(".stderr").open("wb") as err:
        with subprocess.Popen(argv, cwd=cwd, env=env, stdout=out, stderr=err,
                              stdin=subprocess.DEVNULL, start_new_session=True) as proc:
            try:
                rc = proc.wait(timeout=max(0, min(300, COMMAND_DEADLINE - start)))
            except (subprocess.TimeoutExpired, KeyboardInterrupt) as exc:
                termination = "timeout" if isinstance(exc, subprocess.TimeoutExpired) else "interrupted"
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                rc = proc.wait()
    seconds = monotonic() - start
    for suffix, val in (("exit", rc), ("seconds", int(seconds)), ("termination", termination)):
        prefix.with_suffix("." + suffix).write_text(f"{val}\n")
    write(prefix.with_suffix(".command.json"), dict(argv=list(map(str, argv)), exit=rc,
                                                    seconds=seconds, termination=termination))
    return rc, termination


def provenance(out, head, executables):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=REPO, timeout=15)
    require(git("rev-parse", "HEAD").decode().strip() == head, "HEAD が指定と違う")
    require(re.fullmatch(r"[0-9a-f]{40}", head), "完全 ID で指定する")
    require(git("diff", "--name-only", head, "--", "crates", "formal", "Cargo.toml", "Cargo.lock",
                "rust-toolchain.toml") == b"", "製品またはツールチェーンに未コミットの差がある")
    (out / "source.diff").write_bytes(git("diff", "--binary", head))
    tracked = {}
    for name in git("ls-files", "--others", "--exclude-standard", "-z").decode().split("\0"):
        if name:
            tracked[name] = digest((REPO / name).read_bytes())
    versions = {}
    for name in ("rustc", "cargo"):
        versions[name] = subprocess.check_output([name, "--version"], cwd=REPO, timeout=15).decode().strip()
    if "benitoite" in executables:
        versions["benitoite"] = subprocess.check_output(
            [executables["benitoite"], "--version"], cwd=REPO, timeout=15).decode().strip()
    write(out / "basis.json", dict(head=head, untracked=tracked, versions=versions,
                                 platform=platform.platform(), architecture=platform.machine(),
                                 executables={key: dict(path=str(path), **digest(path.read_bytes()))
                                              for key, path in executables.items()}))


def acquire(rust, lean, entry, out):
    env = dict(os.environ, CAPTURE=str(out), SURFACE_CHECK="" if lean is None else str(lean))
    check = execute([rust, "check", "--report=json", entry], out / "rust", out / "rust.json")
    formal = execute([rust, "formal-check", entry, "--lean-bin", SHIM],
                     out / "formal", out / "report.json", env)
    return check, formal


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--lean", type=Path)
    mode.add_argument("--rust-only", action="store_true")
    parser.add_argument("--head", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--stage2", action="store_true", help="第1段の原報告と修正後の実入口を照合する")
    args = parser.parse_args()
    from summarize import summarize
    cases, ledger, patch = audit_inputs()
    rust = args.rust.resolve(strict=True)
    lean = None if args.rust_only else args.lean.resolve(strict=True)
    out = args.output.resolve()
    out.mkdir(parents=True)
    executable = dict(benitoite=rust)
    if lean is not None:
        executable["surfaceCheck"] = lean
    provenance(out, args.head, executable)
    write(out / "input-audit.json", ledger)
    (out / "list-inputs.diff").write_text(patch)
    (out / "cases.tsv").write_text("shape\tentry\tbudget\tinput\n" +
                                   "".join("\t".join(case.values()) + "\n" for case in cases))
    for case in cases:
        if monotonic() >= COMMAND_DEADLINE:
            break
        dest = out / case_id(case)
        dest.mkdir(parents=True)
        print(case_id(case), *acquire(rust, lean, case["input"], dest), flush=True)
    return summarize(out, cases, rust_only=args.rust_only, stage2=args.stage2)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"採取できない: {error}")
