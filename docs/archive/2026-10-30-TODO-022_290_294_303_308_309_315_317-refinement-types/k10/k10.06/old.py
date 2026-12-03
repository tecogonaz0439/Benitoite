"""承認済みの全候補を旧版で採り、同条件の before だけを S10 に渡す。"""

import argparse
from collections import Counter
import csv
from math import inf
import os
from pathlib import Path
import shutil
import subprocess
import sys

from acceptance import HERE, ROOT, artifact, association, check, rust_verdict
from capture import CRATE, local_material
import formal_plan as fp
from trial import IDS, child

ROSTER = HERE / "candidates.tsv"
EXCHANGE = CRATE / "tests/desugar_export"
METHOD_ATTRIBUTES = {
    "binding-method-project", "method-proof-steps-duplicate.bnt", "method-proof-steps-owned.bnt",
    "method-proof-steps-project", "method-proof-steps-zero.bnt", "trait-proof-steps.bnt",
}
UNSUPPORTED = "指定の四版には実装メソッドの属性の構文がなく、同じ検査まで進めない"
PROBE = "k10_old_entry"


def read_rows():
    with ROSTER.open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    fp._unique(rows, candidate_key, "承認済みの候補")
    check(len(rows) == 60 and sum(row[k] != "excluded" for row in rows for k in ("n1", "efix2")) == 70,
          "承認済みの 60 件・70 対と候補表が違う")
    check(all(row[k] in {"candidate", "unknown", "excluded"} for row in rows for k in ("n1", "efix2")),
          "候補表に未知の区分がある")
    return rows


def candidate_key(row):
    return row["group"], row["input"], row["condition"]


def local_key(input_, condition):
    if condition.startswith("bounded-"):
        return "r70.24-local", "bounded", condition.removeprefix("bounded-")
    if condition.startswith("n1-attribute-"):
        return "r70.24-local", "disequality-10-attribute", condition.removeprefix("n1-attribute-")
    if condition == "efix2-default-100000":
        return "r70.24-local", "disequality-10", "100000"
    if condition.startswith("disequality-10-"):
        return "r70.24-local", "disequality-10", condition.removeprefix("disequality-10-")
    raise ValueError(f"局所対照にない条件 {input_}/{condition}")


def probe_file(directory, version):
    return directory / f"{PROBE}-{IDS[version][:9]}"


def build_probes(args):
    out = args.output.resolve()
    out.mkdir()
    for version, head in IDS.items():
        src = out / version
        src.mkdir()
        # Git の作業木を作らず、固定版の展開した写しにだけ例を置く。
        with (out / f"{version}.tar").open("w+b") as archive:
            subprocess.run(["git", "archive", head, ".cargo", "Cargo.lock", "Cargo.toml", "rust-toolchain.toml",
                            "LICENSE-MIT", "LICENSE-APACHE", "crates", "docs/design", "docs/reference"], cwd=ROOT, stdout=archive, check=True)
            archive.seek(0)
            subprocess.run(["tar", "-xf", "-", "-C", src], stdin=archive, check=True)
        shutil.copyfile(HERE / "old_probe.rs", src / f"crates/benitoite/examples/{PROBE}.rs")
        target = args.target.resolve()
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0")
        with (out / f"{version}.build.log").open("wb") as log:
            result = subprocess.run(["cargo", "build", "--offline", "--locked", "-p", "benitoite",
                                     "--example", PROBE], cwd=src, env=env, stdout=log, stderr=subprocess.STDOUT)
        check(result.returncode == 0, f"{version}: 展開した版の例をビルドできない。build.log を参照")
        shutil.copy2(target / "debug" / "examples" / PROBE, probe_file(out, version))
    return 0


def materials(row, fixtures):
    group, name, condition = candidate_key(row)
    if group == "r70.24-local":
        return fixtures[group, name, condition], "cli", True, None
    if group == "golden":
        source = CRATE / name
        mode_file = source.with_suffix(".mode") if source.is_file() else source.parent / f"{source.name}.mode"
        return source, "file" if source.is_file() else "project", mode_file.read_text().strip() != "test", None
    if group in {"entry-acceptance", "at-entry"}:
        # 両 writer はソースのバイトを読み、拡張子なしの入力名で check_text する。
        return EXCHANGE / group / f"{name}.bnt", "memory", False, name
    raise ValueError(f"承認済みの一覧に未知の入口 {group}")


def report_of(root, prefix, exit_code):
    raw = prefix.with_suffix(".stdout")
    if exit_code not in (0, 2, 3) or not raw.stat().st_size:
        return dict(status="failed", exit=exit_code, report=fp._reference(root, raw))
    try:
        doc = fp._read(raw)
    except ValueError as error:
        return dict(status="failed", exit=exit_code, report=fp._reference(root, raw), reason=str(error))
    shape = (isinstance(doc, dict) and doc.get("executed") is False and isinstance(doc.get("diagnostics"), list))
    code = "failed"
    if shape:
        errors = [r for r in doc["diagnostics"] if r["severity"] == "error"]
        if exit_code == 0 and doc["status"] == "ok" and not errors:
            code = "accepted"
        elif exit_code == 2 and doc["status"] == "checkError" and errors:
            code = "rejected"
        elif exit_code == 2 and doc["status"] == "entryError" and not errors:
            code = "entryRejected"
        elif exit_code == 3:
            code = "internal"
    return dict(status=code, exit=exit_code, report=fp._reference(root, raw))


def source_index(root, source):
    paths = (sorted(source.rglob("*.bnt")) if source.is_dir() else [source])
    return [{"name": p.relative_to(root if p.is_relative_to(root) else ROOT).as_posix(),
             "sha256": fp.digest(p)} for p in paths if p.is_file()]


def loaded_sources(root, result, pair):
    doc = fp._read(artifact(root, result["report"]))
    found = {}
    for src in doc["sources"]:
        if src["kind"] == "User":
            path = Path(src["name"])
            if pair["form"] == "memory":
                check(src["name"] == pair["displayName"], "仮入力の表示名が違う")
                [file] = pair["files"]
                name = file["name"]
            else:
                check(path.is_relative_to(ROOT), "利用者の読み込み先が現行の作業木から外れている")
                name = path.relative_to(ROOT).as_posix()
            check(name not in found, "読み込んだ利用者ソースが重複")
            found[name] = src["sha256"]
    return found


def selected_limit(root, result, pair):
    report = fp._read(artifact(root, result["report"]))
    proof = report.get("proofSteps")
    if not isinstance(proof, dict):
        return False
    value = int(pair["condition"])
    if pair["input"] == "disequality-10-attribute":
        attributes = proof["functions"]
        return (proof["limit"] == dict(source="default", value=100000) and len(attributes) == 1
                and attributes[0]["symbol"] == "narrow"
                and attributes[0]["limit"] == dict(source="function", value=value))
    return proof["limit"] == dict(source="entryPackage", value=value) and not proof["functions"]


def difference(root, pair):
    before, after = (pair[side] for side in ("before", "after"))
    if before["status"] != after["status"]:
        return "newAccepted" if after["status"] == "accepted" else "newRejected"
    old, new = (fp._read(artifact(root, row["report"])) for row in (before, after))
    return "unchanged" if old["diagnostics"] == new["diagnostics"] else "diagnosticsChanged"


def collect(args):
    rows = read_rows()
    out = args.output.resolve()
    out.mkdir()
    fixtures = {local_key(key["input"], cond): path
                for key, cond, path, _, _, registered in local_material(out) if registered is None}
    bins = {version: args.bins.resolve() / f"benitoite-{head[:9]}" for version, head in IDS.items()}
    probes = {version: probe_file(args.probes.resolve(), version) for version in IDS} if args.probes else {}
    tools = {}
    for version, binary in bins.items():
        check(binary.is_file() and os.access(binary, os.X_OK), f"{version}: 旧版の実行ファイルがない")
        probe = probes.get(version)
        tools[version] = dict(head=IDS[version], cliSha256=fp.digest(binary),
                              probeSha256=fp.digest(probe) if probe is not None and probe.is_file() else None)
    pairs = []
    for row in rows:
        source, form, require_main, display = materials(row, fixtures)
        for series in ("n1", "efix2"):
            if row[series] != "excluded":
                index = len(pairs)
                directory = out / f"{index:03d}"
                directory.mkdir()
                pair = dict(group=row["group"], input=row["input"], condition=row["condition"], series=series,
                            beforeHead=IDS[f"{series}-before"], afterHead=IDS[f"{series}-after"],
                            form=form, requireMain=require_main, displayName=display,
                            files=source_index(out, source), before=None, after=None, reason=None)
                if row["reuse"]:
                    check(series == "efix2" and candidate_key(row) == ("r70.24-local", "disequality-10", "100000"),
                          "固定した引用と異なる候補")
                    ref_file = directory / "saved.json"
                    shutil.copyfile(HERE.parents[1] / "r70/r70.e-fix2/p1-interval-changed.json", ref_file)
                    pair.update(state="cited", citation=fp._reference(out, ref_file), comparison="newAccepted", reason=row["reuse"])
                elif row["group"] == "golden" and source.name in METHOD_ATTRIBUTES:
                    pair.update(state="uncompared", reason=UNSUPPORTED)
                elif not source.exists():
                    pair.update(state="uncompared", reason="同じ入口の元のソースを確認できない")
                elif form != "cli" and any(tools[f"{series}-{side}"]["probeSha256"] is None for side in ("before", "after")):
                    pair.update(state="uncompared", reason="同じ入口を呼ぶ旧版の採取用 example が揃わない")
                else:
                    run_pair(out, directory, pair, source, bins, probes)
                pairs.append(pair)
                print(f"{row['group']}/{row['input']} {row['condition']} {series}: {pair['state']}", flush=True)
    fp._write(out / "pairs.json", dict(heads=IDS, tools=tools, pairs=pairs,
                                      counts=dict(Counter(pair["state"] for pair in pairs)),
                                      differences=dict(Counter(pair["comparison"] for pair in pairs
                                                               if pair["state"] in {"collected", "cited"}))))
    return int(any(pair["state"] == "failed" for pair in pairs))


def run_pair(out, directory, pair, source, bins, probes):
    for side in ("before", "after"):
        version = f"{pair['series']}-{side}"
        prefix = directory / side
        if pair["form"] == "cli":
            path = source.relative_to(ROOT) if source.is_relative_to(ROOT) else source
            argv = [bins[version], "check", "--report=json", path]
        else:
            argv = [probes[version], pair["form"], str(pair["requireMain"]).lower(),
                    pair["displayName"] if pair["displayName"] is not None else "", source]
        status = child(argv, inf, prefix)
        fp._write(directory / f"{side}.command.json", dict(argv=list(map(str,argv)), **status))
        pair[side] = report_of(out, prefix, status["exit"])
    ordinary = {"accepted", "rejected", "entryRejected"}
    if all(pair[side]["status"] in ordinary for side in ("before", "after")):
        if pair["form"] != "cli":
            pair["loadedUser"] = {side: loaded_sources(out, pair[side], pair) for side in ("before", "after")}
        if any(pair[side]["status"] == "entryRejected" for side in ("before", "after")):
            pair.update(state="uncompared", reason="入口に main.bnt がなく型検査に未到達")
        elif pair["form"] == "cli" and not all(selected_limit(out, pair[side], pair) for side in ("before", "after")):
            pair.update(state="uncompared", reason="通常の検査報告から指定の上限と出どころを照合できない")
        elif pair["form"] != "cli" and pair["loadedUser"]["before"] != pair["loadedUser"]["after"]:
            pair.update(state="uncompared", reason="前後で読み取った利用者ソースの集合または指紋が違う")
        else:
            pair.update(state="collected", comparison=difference(out, pair))
    else:
        pair.update(state="failed", reason="実行の失敗または内部診断。前後の通常の採否差に含めない")


def bind(args):
    old, root = args.collection.resolve(), args.capture.resolve()
    table = fp._read(old / "pairs.json")
    check(table["heads"] == IDS and len(table["pairs"]) == 70, "採取した版または対数が違う")
    pairs = fp._unique(table["pairs"], lambda r: (*candidate_key(r), r["beforeHead"]), "採取した前後の対")
    wanted = {(*candidate_key(row), IDS[f"{series}-before"]) for row in read_rows()
              for series in ("n1", "efix2") if row[series] != "excluded"}
    check(pairs.keys() == wanted, "採取した鍵が承認済みの対と違う")
    conditions = fp._read(root / "conditions.json")
    observations = fp._unique(fp._read(root / "observations.json"), association, "現行の観測")
    for spec in conditions:
        key = spec["key"]
        if key["group"] == "formal-check" and spec["beforeHead"] in {IDS["n1-before"], IDS["efix2-before"]}:
            target = (*local_key(key["input"], spec["condition"]), spec["beforeHead"])
        elif spec["beforeHead"] in {IDS["n1-before"], IDS["efix2-before"]}:
            target = (key["group"], key["input"], spec["condition"], spec["beforeHead"])
        else:
            target = None
        if target is not None:
            pair = pairs[target]
            obs = observations[association(spec)]
            if pair["state"] == "cited":
                artifact(old, pair["citation"])
                check(obs["before"] is not None, "既存資料が現行の観測に結合されていない")
                rust_verdict(root, obs["before"], spec, spec["beforeHead"])
            elif pair["state"] != "collected":
                spec["oldReason"] = pair["reason"]
                check(obs["before"] is None, "未比較の条件に before がある")
            else:
                attach(root, old, spec, obs, pair)
    fp._write(root / "conditions-with-old.json", conditions)
    fp._write(root / "observations-with-old.json", list(observations.values()))
    return 0


def attach(root, old, spec, obs, pair):
    check(obs["before"] is None and pair["beforeHead"] == spec["beforeHead"]
          and pair["afterHead"] == IDS[f"{pair['series']}-after"], "別の旧版か既存の before")
    artifact(old, pair["after"]["report"])
    files = fp._read(artifact(root, spec["fixture"]))
    for row in files:
        artifact(root, row["ref"])
    if pair["form"] == "cli":
        src = {Path(row["name"]).name: row["ref"]["sha256"] for row in files}
        previous = {Path(row["name"]).name: row["sha256"] for row in pair["files"]}
        check(spec["key"]["group"] == "formal-check" and len(src) == len(files)
              and len(previous) == len(pair["files"]) and src == previous,
              "現行と旧版の元バイト・設定・入口の資料が一致しない")
    else:
        src = {row["name"]: row["ref"]["sha256"] for row in files}
        previous = dict(pair["loadedUser"]["before"])
        for row in pair["files"]:
            check(row["name"] not in previous or previous[row["name"]] == row["sha256"],
                  "旧版が読んだ元バイトと元資料の指紋が違う")
            previous[row["name"]] = row["sha256"]
        # 全比較の計画が固定した元の入口を照合する。物理ファイルに置き換えない。
        expected_form = {"memory": "singleFile", "file": "singleFile", "project": "project"}[pair["form"]]
        check(spec["entry"]["form"] == expected_form and spec["historicalEntry"] ==
              dict(form=pair["form"], requireMain=pair["requireMain"], displayName=pair["displayName"])
              and len(src) == len(files) and src == previous, "現行と旧版の同一の元資料を確定できない")
    record = pair["before"]
    source = artifact(old, record["report"])
    slot = root / Path(obs["after"]["path"]).parent / "old-collection"
    slot.mkdir()
    raw = slot / "check.json"
    shutil.copyfile(source, raw)
    from_command = source.with_name("before.command.json")
    command = fp._read(from_command)["argv"]
    requested = Path(spec["entry"]["requested"])
    current = str(requested if requested.is_absolute() or not (root / requested).exists() else root / requested)
    if pair["form"] != "cli":
        remap = {}
    elif spec["entry"]["form"] == "project":
        check(Path(command[-1]).name == requested.name, "旧版と現行のプロジェクト指定が違う")
        remap = {str(Path(command[-1]) / "main.bnt"): str(Path(current) / "main.bnt")}
    else:
        check(Path(command[-1]).name == requested.name, "旧版と現行のファイル指定が違う")
        remap = {str(Path(command[-1])): current}
    evidence = slot / "rust.json"
    fp._write(evidence, dict(key=spec["key"], condition=spec["condition"], entry=spec["entry"],
                             fixtureSha256=spec["fixtureSha256"], head=spec["beforeHead"], exit=record["exit"],
                             report=fp._reference(root, raw), sourceRemap=remap))
    obs["before"] = fp._reference(root, evidence)
    rust_verdict(root, obs["before"], spec, spec["beforeHead"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="command", required=True)
    build = subs.add_parser("build-probes")
    build.add_argument("output", type=Path)
    build.add_argument("--target", type=Path, required=True)
    take = subs.add_parser("collect")
    take.add_argument("bins", type=Path)
    take.add_argument("output", type=Path)
    take.add_argument("--probes", type=Path)
    join = subs.add_parser("bind")
    join.add_argument("collection", type=Path)
    join.add_argument("capture", type=Path)
    args = parser.parse_args()
    return {"build-probes": build_probes, "collect": collect, "bind": bind}[args.command](args)


if __name__ == "__main__":
    sys.exit(main())
