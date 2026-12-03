#!/usr/bin/env python3
"""既存の書き出しから同じ束縛と match を選び、各読者の入力を揃える。"""

import argparse
from copy import deepcopy
from pathlib import Path
import subprocess
import sys

from controls import change, desugar, subject
from replay import DOCS, REPO, execute, provenance, read, require, write

sys.path.insert(0, str(REPO / "formal/tests"))
import interval_source_compare as interval

GROUP = "manifest"
NAME = "nonintegerMatch"
CONNECTION = f"{GROUP}:{NAME}"
I = {"base": {"name": "Integer"}}
TY = {"refined": {"base": I, "predicate": {
    "eq": {"left": {"var": {"index": 0}}, "right": {"integer": {"value": 0}}}}}}


def choose(doc, **fields):
    row, = [i for i in doc["inputs"] if all(i[key] == val for key, val in fields.items())]
    return row


def reader_inputs(source, out, *, stage2=False):
    for label in ("desugar-base", "desugar-related", "coverage", "interval"):
        (out / label).mkdir()
    raw_corpus = read(source / "manifest-corpus.json")
    material = choose(raw_corpus, group=GROUP, name=NAME)
    surface, key = subject(material, "opaque")
    require(surface["body"]["bind"]["ty"] == (TY if stage2 else I)
            and "matchE" in surface["body"]["bind"]["rest"]["last"]["expr"]["returnE"]["inner"],
            "束縛と後続の match が元の交換にない")
    annotations = {"tailMatch": [0, 0]}
    for definition in material["definitions"]:
        for name, counts in definition["annotations"].items():
            a, b = counts
            total, different = annotations.get(name, (0, 0))
            annotations[name] = [total + a, different + b]
    for target, stem in zip(DOCS, ("corpus", "builtins", "stdlib")):
        doc = raw_corpus if stem == "corpus" else read(source / f"manifest-{stem}.json")
        row = deepcopy(choose(doc, group=GROUP, name=NAME))
        row["group"] = "golden"
        base = dict(doc, inputs=[row])
        if stem == "corpus":
            base["annotations"] = annotations
        related = deepcopy(base)
        if stem == "corpus":
            target_doc = base if stage2 else related
            body, _ = subject(target_doc["inputs"][0], "opaque")
            change(body["body"], dict(path=["bind", "ty"], before=I, after=TY), reverse=stage2)
            base_surface = body if stage2 else surface
        write(out / "desugar-base" / target, base)
        write(out / "desugar-related" / target, related)

    # 通常名の束縛を網羅性の束縛件数に足さない。パターン束縛は既存の別の実書き出しから採る。
    selected = [dict(group=GROUP, name=NAME), dict(group="random", name="random-0.bnt")]
    for stem in ("builtins", "coverage"):
        doc = read(source / f"manifest-{stem}.json")
        write(out / "coverage" / f"{stem}.json", dict(doc, inputs=[choose(doc, **k) for k in selected]))
    coverage = read(out / "coverage/coverage.json")
    require([(len(row["matches"]), len(row["bindings"])) for row in coverage["inputs"]] == [(1, 0), (17, 6)],
            "網羅性の実書き出しの件数が変化")
    named = (source / "coverage/named-corpus.json").read_bytes()
    require(len(read(source / "coverage/named-corpus.json")["cases"]) == 10, "独立網羅性の既存入力が変化")
    (out / "coverage/named-corpus.json").write_bytes(named)

    # 区間は独立した writer から読む。表層 corpus の差し替え結果を入力へ流用しない。
    area = source / "manifest-interval"
    directory = out / "interval"
    material = choose(read(area / "interval-material.json"), name=CONNECTION)
    manifest_doc = read(area / "interval-manifest.json")
    manifest = choose(manifest_doc, group=GROUP, name=NAME, input=CONNECTION)
    observed_doc = read(area / "interval-observations.json")
    observed = choose(observed_doc, name=CONNECTION)
    write(directory / "source-manifest.json", dict(manifest_doc, inputs=[manifest]))
    write(directory / "source-observations.json", dict(observed_doc, inputs=[observed]))
    module, = material["modules"]
    definition, = module["definitions"]
    require(definition["name"] == ".opaque" and definition["body"]["bind"]["ty"] == I
            and definition["body"] == base_surface["body"], "独立区間の基の束縛型・本文が異なる")
    require(manifest["checker"] == "succeeded" and manifest["enumerationComplete"] is True
            and manifest["excluded"] == [] and manifest["manifest"] == [".opaque"]
            and manifest["counts"]["informativeBodies"] == "1", "区間の元資料に比較対象がない")
    obs = interval.observed_bodies(observed)
    entries = interval.correspondence(manifest)
    interval.validate_coverage(manifest, obs)
    require(material["apiAt"] == [], "区間の固定対照に標準 API の位置がある")
    normal = deepcopy(material)
    normal["modules"][0]["definitions"][0]["expected"] = interval.expectation(obs[".opaque"], entries[".opaque"], {})
    normal["expectedBodies"] = []
    normal["expected"] = dict(after=dict(body=material["initial"]["body"], whole=manifest["whole"]["after"]),
                              counts={k: manifest["counts"][k] for k in interval.COUNT_FIELDS})
    write(directory / "material.json", material)
    write(directory / "analysis.json", dict(kind="interval-corpus", version=2, surfaceVersion=18,
                                           traversalVersion=1, profile="domain", inputs=[normal]))
    return manifest, observed, obs, entries


def lean_readers(out, lean, interval_data):
    def run(exe, folder, label, arguments):
        path = folder / f"{label}.report.json"
        cmd = [lean / exe, *arguments, path] if exe != "intervalDiff" else [lean / exe, "analyze", *arguments, path]
        require(execute(cmd, folder / label, folder / f"{label}.stdout") == (0, "exited"),
                f"{exe}: 比較または読込みに失敗")
        return read(path)

    for name in ("desugar-base", "desugar-related"):
        desugar(lean, out / name, 1)
    coverage = out / "coverage"
    program = run("coverageProgramDiff", coverage, "program", [coverage / name for name in ("coverage.json", "builtins.json")])
    require(program["inputs"] == 2 and program["cases"] == program["matched"] == 24
            and program["matches"]["cases"] == 18 and program["bindings"]["cases"] == 6
            and program["outOfScope"] == program["fuelExhausted"] == 0
            and program["mismatches"] == [], "プログラムの網羅性の判定・件数が異なる")
    standalone = run("coverageDiff", coverage, "standalone", [coverage / "named-corpus.json"])
    require(standalone["cases"] == standalone["matched"] == 10 and standalone["fuelExhausted"] == 0
            and standalone["mismatches"] == [], "独立した網羅性の判定・件数が異なる")
    directory = out / "interval"
    args = [lean / "intervalDiff", "validate-source", directory / "source-observations.json",
            directory / "source-manifest.json"]
    require(execute(args, directory / "source-validation", directory / "source-validation.stdout") == (0, "exited"),
            "区間の独立交換の元資料を読めない")
    report = run("intervalDiff", directory, "analysis", [directory / "analysis.json"])
    require(report["matched"] is True and report["accepted"] is True
            and report["comparedCount"] == report["informativeCount"] == "1"
            and report["excludedCount"] == report["phaseDepthCount"] == "0", "独立区間の判定・件数が異なる")
    manifest, observed, obs, entries = interval_data
    row, = report["inputs"]
    interval.compare_structure(row, manifest, obs, entries)
    require(interval.compare_warnings(row, observed, manifest, entries) == [], "独立区間の警告が変わった")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--lean-dir", type=Path)
    parser.add_argument("--stage2", action="store_true", help="修正後の書き出しを原本とする")
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True)
    execs = {}
    if args.lean_dir is not None:
        lean = args.lean_dir.resolve(strict=True)
        execs = {name: lean / name for name in ("desugarDiff", "coverageDiff", "coverageProgramDiff", "intervalDiff")}
    provenance(out, args.head, execs)
    data = reader_inputs(args.source.resolve(strict=True), out, stage2=args.stage2)
    if execs:
        lean_readers(out, lean, data)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, AssertionError, subprocess.SubprocessError) as error:
        sys.exit(f"読者の確認を完了できない: {error}")
