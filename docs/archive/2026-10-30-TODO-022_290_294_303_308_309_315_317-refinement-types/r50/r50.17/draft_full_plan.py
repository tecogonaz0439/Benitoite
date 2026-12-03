"""採取済みの入力から full 計画の案と段の一覧を作る。比較は起動しない。"""

import argparse
from collections import Counter
import hashlib
from itertools import zip_longest
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as plan
from interval_artifacts import input_rows


LARGE = {f"testdata/packages/{name}" for name in (
    "json-pure-depth-array", "json-pure-depth-object", "json-pure-same", "json-wasm-same")}
BASE = "3f973d293267267ca1efa8ae6a9a47e9f6de312a"
FUNCTION = re.compile(r" \((fn:(?:0|[1-9][0-9]*))\)$")


def row_keys(source, key):
    yield dict(key, kind="program", name=None)
    for definition in source["definitions"]:
        [scope] = definition["scope"]
        if scope == "inScope":
            if definition["scope"][scope]["surface"]["implementation"] is None:
                binding = FUNCTION.search(definition["name"])
                plan._require(binding is not None, f"invalid function key: {definition['name']}")
                yield dict(key, kind="definition", name=binding[1])
        elif scope == "outOfScope":
            yield dict(key, kind="unconverted", name=definition["name"])
        else:
            plan._require(scope == "accessor", f"unrecognized definition scope: {scope}")
    for implementation in source["impls"]:
        yield dict(key, kind="implementation", name=implementation["name"])


def surface_parts(files):
    catalog = ROOT / "formal/Benitoite/Exchange/standard/catalog.json"
    table = plan._read(catalog)
    identity = dict(profile=table["profile"], revision=table["revision"], digest=plan.digest(catalog))
    # 読み始めの宣言と版は、巨大な inputs を展開する前に確かめる。
    for path, role in zip(files, ("corpus", "table", "table")):
        with path.open("rb") as stream:
            prefix = stream.read(4096)
        marker = re.search(rb'"inputs"\s*:\s*\[', prefix)
        plan._require(marker is not None, f"{path.name}: missing inputs array")
        # 書き出し形式では version と standardTable は inputs の後に置かれる。
        with path.open("rb") as stream:
            stream.seek(-min(4096, path.stat().st_size), 2)
            suffix = stream.read()
        end = suffix.rindex(b'],"standardTable":')
        header = json.loads(prefix[:marker.start()] + b'"inputs":[]' + suffix[end + 1:])
        plan._exchange_version(path, role, dict(exchangeVersions=plan._DOCUMENT_VERSIONS), header)
        plan._require(header["standardTable"] == identity, f"{path.name}: different standard catalog")
    outside = plan._scope([dict(standardTable=identity)])
    api = plan._read(ROOT / "crates/benitoite/tests/desugar_export/exchange-manifest.json")
    expected = {(row["group"], row["name"]): row for row in api["programs"]}
    seen = set()
    counts, heavy = Counter(), set()
    parts = []
    keys, rows, active = [], [], 0
    for corpus, builtin, stdlib in zip_longest(*(input_rows(path) for path in files)):
        plan._require(None not in (corpus, builtin, stdlib), "surface sidecar lengths differ")
        pair = (corpus["group"], corpus["name"])
        plan._require(all((row["group"], row["name"]) == pair for row in (builtin, stdlib)),
                      f"{pair}: surface sidecar order differs")
        key = dict(group=pair[0], input=pair[1])
        names = outside(builtin, stdlib)
        excluded = bool(corpus["excluded"])
        plan._require(pair in expected and pair not in seen, f"{pair}: unknown or duplicate input")
        seen.add(pair)
        fixed = expected[pair]
        plan._require(names == fixed.get("p1Outside", api["p1OutsideByGroup"].get(pair[0], []))
                      and excluded == bool(fixed.get("excluded")), f"{pair}: scope differs from fixed input roster")
        scope = "rustRejected" if excluded else "outside" if names else "inside"
        counts[pair[0], scope] += 1
        large = pair[1] in LARGE
        if large:
            if keys:
                parts.append((keys, rows, active))
                keys, rows, active = [], [], 0
            plan._require(scope == "inside", f"{pair}: large-input scope differs")
            parts.append(([key], list(row_keys(corpus, key)), 1))
            heavy.add(pair[1])
        else:
            if scope == "inside" and active == 16:
                parts.append((keys, rows, active))
                keys, rows, active = [], [], 0
            keys.append(key)
            if scope == "inside":
                rows.extend(row_keys(corpus, key))
                active += 1
            else:
                rows.append(dict(key, kind="program", name=None))
    if keys:
        parts.append((keys, rows, active))
    plan._require(seen == expected.keys() and heavy == LARGE and counts == {
        ("golden", "inside"): 390, ("golden", "outside"): 24,
        ("golden", "rustRejected"): 418, ("random", "inside"): 1000,
    }, f"full input inventory differs from the adopted golden and generator roster: {counts}")
    plan._require(all(active > 0 for _, _, active in parts), "surface part with no in-scope input")
    return parts, counts


def surface_count_basis():
    manifest = plan._read(ROOT / "crates/benitoite/tests/desugar_export/exchange-manifest.json")
    totals = Counter()
    for row in manifest["programs"]:
        if row.get("excluded") or row.get("p1Outside", manifest["p1OutsideByGroup"].get(row["group"], [])):
            continue
        totals[row["group"]] += row["surfaceChecks"] + row["scopes"].get("outOfScope", 0)
    return dict(totals)


def choose_units(parts):
    gates = plan._gate_commands()
    producers = {plan._build_name(stage): stage for stage in plan._BUILD_OUTPUTS}
    stages = [*gates, "surface-all", "budget-whole-inner"]
    requirements, names = {}, {}
    for stage in stages:
        if stage == "surface-all":
            tools = {"surfaceCheck", "surfaceCheckAll", "answer_proof_queries"}
        elif stage == "budget-whole-inner":
            tools = {"surfaceCheck"}
        else:
            tools = plan._command_tools(stage, gates[stage])
        names[stage] = tools
        executable_builds = {producers[t] for t in tools if t in producers} - {stage}
        dependencies = plan._needs_reports(stage) | executable_builds
        if stage in gates and gates[stage].argv[0] == "lake" and stage != "lean-build":
            dependencies.add("lean-build")
        if stage == "named-final":
            dependencies.add("surface-all")
        requirements[stage] = dependencies

    collected, units = {}, []
    while len(collected) < len(stages):
        ready = [stage for stage in stages if stage not in collected and requirements[stage] <= collected.keys()]
        plan._require(ready, "stage dependencies contain a cycle")
        for stage in ready:
            dependencies = [unit["id"] for unit in units if unit["stage"] in requirements[stage]]
            if stage == "surface-all":
                inputs = parts
            elif stage == "budget-whole-inner":
                key = dict(group="golden", input=stage)
                inputs = [([key], [dict(key, kind="program", name=None)], 1)]
            else:
                inputs = [([plan._gate_key(stage)], [], 1)]
            first = 0
            collected[stage] = []
            for number, (keys, rows, _) in enumerate(inputs):
                identifier = f"{stage}-{number:04d}"
                units.append(dict(id=identifier, stage=stage, first=first, last=first + len(keys), keys=keys,
                                  rowKeys=rows, expected=[], dependsOn=dependencies))
                collected[stage].append(identifier)
                first += len(keys)
    return units, set().union(*names.values(), {"lean"})


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    files = [args.exports / f"named-programs-{role}.json" for role in ("corpus", "builtins", "stdlib")]
    parts, counts = surface_parts(files)
    units, names = choose_units(parts)
    head = git("rev-parse", "HEAD").decode().strip()
    toolchain = ROOT / "formal/lean-toolchain"
    lean_version = subprocess.check_output(["lean", "--version"], cwd=toolchain.parent, text=True).strip()
    tool_rows = [dict(name="lean-toolchain", version=toolchain.read_text().strip(), sha256=plan.digest(toolchain))]
    for name in sorted(names):
        tool_rows.append(dict(name=name, version=lean_version if name == "lean" else f"draft {head[:9]}",
                              sha256=plan.digest(plan._tool_file(name))))
    doc = dict(version=1, profile="full", base=BASE, head=head, tools=tool_rows, artifacts=[], units=units,
               source=dict(changedPaths=git("diff", "--name-only", "HEAD").decode().splitlines(),
                           diffSha256=hashlib.sha256(git("diff", "--binary", "HEAD")).hexdigest(), untracked=[]),
               config=dict(exchangeVersions=plan._DOCUMENT_VERSIONS, cargoFeatures=["formal-exchange"],
                           leanArgs=["-M", "12288"], seed=0,
                           proofSteps=dict(value=100000, source="Rust default"),
                           proofExchange=dict(maxRounds=2, proofMultiplier=10, source="C15"),
                           timeoutSeconds=plan._TIMEOUTS, memoryLimits=plan._MEMORY_LIMITS,
                           exportTestOptLevel=plan._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1))
    plan._plan(doc, args.exports)
    plan._full_stages(doc)
    # 審査用の案を単独では実行できないよう、承認済みの expected-diff は生成しない。
    output = plan._fresh_output(args.output)
    plan._write(output / "execution-plan.json", doc)
    plan._write(output / "expected-diff.draft.json", plan._draft_surface_expectations())
    selection = dict(prepare=list(plan._EXPORT_STAGES),
                     run=[dict(id=unit["id"], first=unit["first"], last=unit["last"], dependsOn=unit["dependsOn"])
                          for unit in units], merge=True, verify=True,
                     scope=[dict(group=g, scope=s, count=n) for (g, s), n in sorted(counts.items())],
                     surface=[dict(first=keys[0], last=keys[-1], inputs=len(keys), inside=inside, rows=len(rows))
                              for keys, rows, inside in parts],
                     exchangeVersions=plan._DOCUMENT_VERSIONS, timeouts=plan._TIMEOUTS,
                     exportTestOptLevel=plan._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1,
                     surfaceCountBasis=surface_count_basis(),
                     largeInputPolicy="JSON の四入力は単独の部分に置き、各子の上限は 60 秒とする。")
    plan._write(output / "selection.json", selection)
    print(f"prepare={len(selection['prepare'])} run={len(units)} surface-all={len(parts)} "
          f"inputs={sum(counts.values())} rows={sum(len(rows) for _, rows, _ in parts)} merge=1 verify=1")


if __name__ == "__main__":
    main()
