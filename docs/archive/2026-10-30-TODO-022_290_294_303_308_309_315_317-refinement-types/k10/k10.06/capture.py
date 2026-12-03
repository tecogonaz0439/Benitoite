"""登録で使った入口と局所の上限対照を Rust と既存の表層入口に渡す。"""

import argparse
from copy import deepcopy
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

from acceptance import ROOT, HERE, association, body_limits, check, commit_id, join, summarize
import formal_plan as fp
import surface

CHANGE = HERE.parents[1]
CRATE = ROOT / "crates/benitoite"
DEFAULT = 100000
E_BEFORE = "bffd6c7ccc6483b2fb55ab00419d892304c22d62"
N_BEFORE = "76b277cafe3fa754f9a0e694d5a067e2da75edc7"
SOURCE = CHANGE / "r70/r70.24/sources/disequality-10.bnt"
DOCUMENTS = ("corpus", "builtins", "stdlib")


def local_material(output):
    cases = []
    approved = HERE.parent / "k10.05/adoption.jsonl"
    with approved.open(encoding="utf-8") as stream:
        for line in stream:
            row = json.loads(line)
            if row["approval"] == "J-K10-4" and row["questionGroup"] in (2, 5) and row["proposed"]["rust"]["status"] == "accepted":
                name = row["key"]["input"]
                path = CRATE / name
                mode = (path.with_suffix("") if path.is_file() else path).with_suffix(".mode")
                check(mode.read_text().strip() != "test" and row["proposed"]["lean"]["status"] == "accepted",
                      f"{name}: 登録時の入口または期待が違う")
                cases.append((row["key"], "registered-default", path, None, None, row["questionGroup"]))
    check(sum(row[-1] == 2 for row in cases) == 16 and sum(row[-1] == 5 for row in cases) == 1,
          "承認した 16 件と定数 1 件が揃わない")

    def add(source, condition, limit, before):
        path = source
        if limit is not None and condition != "efix2-default-100000":
            root = output / "fixtures" / condition
            root.mkdir(parents=True)
            (root / "main.bnt").write_bytes(source.read_bytes())
            (root / "package.bnt").write_text(f'limits\n  proof-steps "{limit}"\nend limits\n')
            path = root
        key = dict(group="formal-check", input=source.relative_to(ROOT).as_posix(), kind="program", name=None)
        cases.append((key, condition, path, limit, before, None))

    for limit in (20621, 20622):
        add(ROOT / "tools/derive/examples/Bounded.bnt", f"bounded-{limit}", limit, E_BEFORE)
    for limit in (25000, 50000, 100000, 200000, 400000):
        condition = "efix2-default-100000" if limit == DEFAULT else f"disequality-10-{limit}"
        add(SOURCE, condition, limit, E_BEFORE)
    for limit in (50000, 200000):
        condition = f"n1-attribute-{limit}"
        folder = output / "fixtures" / condition
        folder.mkdir(parents=True)
        fixture = folder / "main.bnt"
        fixture.write_bytes(f"@proofSteps({limit})\n".encode() + SOURCE.read_bytes())
        key = dict(group="formal-check", input=SOURCE.relative_to(ROOT).as_posix(), kind="program", name=None)
        cases.append((key, condition, fixture, None, N_BEFORE, None))
    return cases


def logged_check(binary, requested, directory):
    argument = requested.relative_to(ROOT) if requested.is_relative_to(ROOT) else requested
    argv = [str(binary), "check", "--report=json", str(argument)]
    env = {name: value for name, value in os.environ.items() if not name.startswith("BENITOITE_")}
    run = subprocess.run(argv, capture_output=True, env=env, cwd=ROOT)
    stdout = directory / "check.json"
    stdout.write_bytes(run.stdout)
    (directory / "check.stderr").write_bytes(run.stderr)
    report = directory / "rust.json"
    fp._write(directory / "command.json", dict(argv=argv, returncode=run.returncode))
    exit_code = run.returncode if run.returncode >= 0 else 128 - run.returncode
    return stdout, report, exit_code


def source_name(path, output):
    if path.is_relative_to(ROOT):
        return path.relative_to(ROOT).as_posix()
    check(path.is_relative_to(output), "入力の根が採取資料と違う")
    return path.relative_to(output).as_posix()


def copied_path(source, folder):
    directory = folder / "sources"
    directory.mkdir(exist_ok=True)
    target = directory / f"{len(list(directory.iterdir())):04d}-{source.name}"
    shutil.copyfile(source, target)
    return target


def independent(output, spec, raw, report, directory):
    proof = report["proofSteps"]
    inventory = []
    packages = fp._unique(proof["packages"], lambda row: row["alias"], "独立した Rust の依存")
    uses = set()
    fixtures = {row["name"]: row["ref"] for row in fp._read(directory / "fixtures.json")}
    for body in raw["bodies"]:
        kind = body["moduleKind"]
        if kind in {"Entry", "User", "Package"}:
            source = Path(body["source"])
            bytes_ = source.read_bytes()
            _file, start, end = body["span"]
            name, module = body["name"], body["module"]
            owner = "root" if kind != "Package" else "package:" + module[0]
            check(bytes_[start:end] == name.encode(), "採取器の宣言位置が違う")
            if body["proofLimit"] is not None and body["implementation"] is None:
                declaration = bytes_.rfind(b"\n", 0, start) + 1
                preceding = bytes_[:declaration].splitlines()
                attr = None if not preceding else re.fullmatch(rb"\s*@proofSteps\(([0-9_]+)(?:[us][0-9]+)?\)\s*",
                                                               preceding[-1])
                if attr is not None:
                    expected = dict(value=int(attr[1].replace(b"_", b"")), source="function")
                elif owner == "root":
                    expected = spec["rootLimit"]
                else:
                    alias = module[0]
                    settings = next((parent / "package.bnt" for parent in source.parents
                                     if source_name(parent, output) in spec["packageRoots"]), None)
                    check(settings is not None, f"{source.name}: 依存の設定の所有者が不明")
                    limit = re.search(rb'(?m)^\s*proof-steps\s+"([0-9]+)"\s*$', settings.read_bytes()) if settings.is_file() else None
                    expected = dict(value=DEFAULT, source="default") if limit is None else dict(
                        value=int(limit[1]), source="dependencyPackage")
                    check(packages[alias]["limit"] == expected, f"{alias}: 設定と通常の検査報告が違う")
                if attr is not None:
                    rows = [row for row in proof["functions"]
                            if (Path(row["location"]["file"]).resolve(), row["location"]["start"]["offset"],
                                row["location"]["end"]["offset"], row.get("alias")) ==
                            (source.resolve(), start, end, module[0] if kind == "Package" else None)]
                    [row] = rows
                    uses.add((owner, fp._canonical(row["location"])))
                    check(row["limit"] == expected, "属性の宣言位置と通常の検査報告が違う")
                parsed = re.fullmatch(r"StepLimit \{ value: ([0-9]+), source: ([A-Z][A-Za-z]+)(?:\(.+\))? \}", body["proofLimit"])
                check(parsed is not None, "Rust の本体別の会計が読めない")
                observed = dict(value=int(parsed[1]), source=parsed[2][0].lower() + parsed[2][1:])
                inventory.append(dict(definition=".".join([*module, name]), owner=owner, symbol=name,
                                      location=[start,end], declaration=fixtures[source_name(source,output)],
                                      value=expected["value"], source=expected["source"], checkedLimit=observed))
            elif body["proofLimit"] is not None:
                raise ValueError("この採取入口の実装メソッドには、型クラスと実装先を含む独立の宣言目録が必要")
    check(len(uses) == len(proof["functions"]), "通常の検査報告に未結合の属性がある")
    check(proof["limit"] == spec["rootLimit"], "入口の設定が通常の検査報告と違う")
    path = directory / "independent.json"
    fp._write(path, dict(key=spec["key"], condition=spec["condition"], fixtureSha256=spec["fixtureSha256"],
                         bodies=inventory))
    return fp._reference(output, path)


def cite_default(root, slot, spec, entry_file):
    old_source = subprocess.check_output(["git", "show", E_BEFORE + ":" + entry_file.relative_to(ROOT).as_posix()], cwd=ROOT)
    final_source = subprocess.check_output(["git", "show",
        "f9fa0bef60f76d29fcce05036451f22eaaeb89ff:" + entry_file.relative_to(ROOT).as_posix()], cwd=ROOT)
    check(old_source == final_source == entry_file.read_bytes(), "既定の引用と元の入力のバイト列が違う")
    source = CHANGE / "r70/r70.e-fix2/p1-interval-changed.json"
    raw = slot / "old-p1-interval-changed.json"
    shutil.copyfile(source, raw)
    [row] = fp._read(raw)
    check(row["old"]["exit"] == 2 and row["new"]["exit"] == 0, "引用した前後の判定が違う")
    evidence = slot / "old.json"
    fp._write(evidence, dict(key=spec["key"], condition=spec["condition"], entry=spec["entry"],
                             fixtureSha256=spec["fixtureSha256"], head=E_BEFORE, exit=2,
                             projection="r70.24-disequality-10-default", report=fp._reference(root, raw)))
    return fp._reference(root, evidence)


def capture(args):
    root = args.output.resolve()
    root.mkdir()
    sources = local_material(root)
    conditions, observations, approved_mismatches, prepared = [], [], [], []
    registered = None
    if args.registered_writer is not None:
        registered = [fp._unique(fp._read(args.registered_writer / f"named-programs-{role}.json")["inputs"],
                                 lambda row: (row["group"], row["name"]), f"登録の {role}") for role in DOCUMENTS]
    for index, (key, condition, requested, limit, before, approved) in enumerate(sources):
        slot = root / f"{index:03d}"
        slot.mkdir()
        project = requested.is_dir()
        entry_root = requested if project else requested.parent
        entry_file = requested / "main.bnt" if project else requested
        root_limit = dict(value=limit, source="entryPackage") if project and limit is not None else dict(value=DEFAULT, source="default")
        entry = dict(requested=source_name(requested, root), form="project" if project else "singleFile",
                     root=source_name(entry_root, root))
        spec = dict(key=key, condition=condition, entry=entry, afterHead=args.head, beforeHead=before,
                    oldReason="この版の旧 Rust の採取は未実施" if before else "K10.05 登録時の現行の終端照合",
                    rootLimit=root_limit, packageRoots=[])
        corpus_key = dict(group=key["group"], input=key["input"])
        paths = slot / "writer"
        cmd = [str(args.inventory.resolve())]
        request = dict(path=str(requested), form="project" if project else "file",
                       requireMain=True, verifyWriter=True, key=key["input"], group=key["group"], exchangeDir=str(paths))
        stdout, rust_file, code = logged_check(args.rust.resolve(), requested, slot)
        if approved is not None and code != 0:
            approved_mismatches.append(dict(key=key, exit=code, report=fp._reference(root, stdout)))
        inventory = subprocess.run(cmd, cwd=ROOT, input=json.dumps(request) + "\n", text=True, capture_output=True)
        (slot / "writer.stderr").write_text(inventory.stderr)
        check(inventory.returncode == 0, f"{key}: writer の終了 {inventory.returncode}")
        inventory_path = slot / "writer-index.jsonl"
        inventory_path.write_text(inventory.stdout)
        raw = json.loads(inventory.stdout)
        check(raw["key"] == key["input"] and raw["sha256"] == fp.digest(entry_file), "writer が別の元ファイルを検査した")
        agrees = (code == 0) == (raw["status"] == "checked") and raw["status"] != "unconfirmed"
        if not agrees and approved is not None:
            approved_mismatches.append(dict(key=key, exit=code, writer=raw["status"],
                                            report=fp._reference(root, stdout)))
        else:
            check(agrees, f"{key}: 通常の Rust 検査と設定済み writer の判定が違う")
        fixtures = []
        # 設定のルートは実際に検査した元のファイルの集まりから取り出す。
        paths_seen = {entry_file}
        if project:
            paths_seen.update(p for p in entry_root.rglob("package.bnt") if p.is_file())
            spec["packageRoots"] = sorted(source_name(p.parent, root) for p in paths_seen if p.name == "package.bnt")
        for material in raw["sources"]:
            if not material["source"].startswith("<benitoite>"):
                p = Path(material["source"])
                check(p.is_file() and fp.digest(p) == material["sha256"], "参照元ファイルの指紋が違う")
                paths_seen.add(p)
        for path in sorted(paths_seen):
            copy = copied_path(path, slot)
            fixtures.append(dict(name=source_name(path, root), ref=fp._reference(root, copy)))
        fp._write(slot / "fixtures.json", fixtures)
        spec["fixture"] = fp._reference(root, slot / "fixtures.json")
        spec["fixtureSha256"] = spec["fixture"]["sha256"]
        fp._write(rust_file, dict(key=key, condition=condition, fixtureSha256=spec["fixtureSha256"], entry=entry,
                                 head=args.head, report=fp._reference(root, stdout), exit=code))
        obs = dict(**{field: spec[field] for field in ("key","condition","fixtureSha256","entry","afterHead","beforeHead")},
                   after=fp._reference(root,rust_file), before=None, exchange=None, independent=None, surface=None)
        if condition == "efix2-default-100000":
            obs["before"] = cite_default(root, slot, spec, entry_file)
        if code == 0 and agrees:
            [item] = fp._read(paths / "corpus.json")["inputs"]
            obs["independent"] = independent(root, spec, raw, fp._read(stdout), slot)
            obs["exchange"] = fp._reference(root, paths / "corpus.json")
            body_limits(root, item, obs["independent"], spec)
            files = [paths / f"{role}.json" for role in DOCUMENTS]
            cfg = surface.config(True)
            docs, indexes = fp._exchange_inputs(files, cfg)
            pair = fp._input_key(corpus_key)
            if approved is not None and registered is not None:
                for role, items, reference in zip(DOCUMENTS, indexes, registered):
                    if reference.get(pair) != items[pair]:
                        approved_mismatches.append(dict(key=key, role=role, reason="登録時の writer の行と異なる"))
            normalized = fp._selected_exchange(docs, indexes, pair)
            check(normalized == docs, "一入力の writer の交換が表層入口の交換と違う")
            planned_files = fp._single_input(docs, indexes, pair, slot / "planned-exchange")
            hashes = {role: fp.digest(file) for role, file in zip(DOCUMENTS, planned_files)}
            prepared.append((slot, docs, indexes, corpus_key, cfg, obs))
            spec["surfacePlan"] = dict(surfaceKey=corpus_key, production=True, exchangeSha256=hashes)
        conditions.append(spec)
        observations.append(obs)
        print(f"{key['input']} {condition}: Rust {code}", flush=True)
    fp._write(root / "conditions.json", conditions)
    fp._write(root / "observations.json", observations)
    fp._write(root / "approved-rust-mismatches.json", approved_mismatches)
    check(not approved_mismatches, "承認済みの判定と現行 Rust の観測が違う")
    if not args.run:
        negative_cases(root, conditions, observations)
    else:
        for slot, docs, indexes, corpus_key, cfg, obs in prepared:
            lean = slot / "lean"
            lean.mkdir()
            result = fp._surface_part(lean, docs, indexes, [corpus_key], cfg)
            fp._write(lean / "surface-report.json", result)
            obs["surface"] = dict(surfaceKey=corpus_key, report=fp._reference(root, lean / "surface-report.json"))
        fp._write(root / "observations.json", observations)
        from acceptance import read_s10
        return read_s10(argparse.Namespace(root=root, conditions=root/"conditions.json", observations=root/"observations.json"))
    return 0


def rejects(call, text):
    try:
        call()
    except ValueError as error:
        check(text in str(error), f"意図しない箇所で負例を検出: {error}")
    else:
        raise ValueError(f"負例を検出しなかった: {text}")


def negative_cases(root, conditions, observations):
    rows = join(root, conditions, observations)
    check(len(rows) == 26 and sum(row["after"]["status"] == "accepted" for row in rows) == 25,
          "実入力の Rust 側の結合件数が違う")
    rejects(lambda: join(root, conditions, observations[1:]), "欠落")
    rejects(lambda: join(root, conditions, [*observations, observations[0]]), "duplicate")
    mixed = deepcopy(observations)
    mixed[0]["after"] = observations[1]["after"]
    rejects(lambda: join(root, conditions, mixed), "別の版または入力条件")
    index = next(i for i,row in enumerate(conditions) if row["condition"] == "bounded-20621")
    mixed = deepcopy(observations)
    mixed[index]["independent"] = observations[index+1]["independent"]
    rejects(lambda: join(root, conditions, mixed), "別の入力条件")
    row = observations[index]
    spec = conditions[index]
    item, = fp._read(root / row["exchange"]["path"])["inputs"]
    changed = deepcopy(item)
    changed["definitions"].pop()
    rejects(lambda: body_limits(root, changed, row["independent"], spec), "欠落")
    changed = deepcopy(item)
    changed["definitions"].append(changed["definitions"][-1])
    rejects(lambda: body_limits(root, changed, row["independent"], spec), "duplicate")
    summary = summarize(rows)
    check(summary["p1"] == len(summary["p1Unresolved"]) == 25 and summary["compared"] == 0,
          "Lean の未実行を一致にした")
    print("実入力 26 行。結合の欠落・重複・別入力・別条件と、本体の欠落・重複を拒み、Lean 未実行を別集計した。")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rust","inventory","output"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--registered-writer", type=Path, help="登録に使った三文書があれば一入力ずつ照合する")
    parser.add_argument("--run", action="store_true", help="別機で Lean の実入口と一括を起動する")
    args = parser.parse_args()
    check(commit_id(args.head) and subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip() == args.head,
          "現行の完全 ID が違う")
    return capture(args)


if __name__ == "__main__":
    sys.exit(main())
