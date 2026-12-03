"""束 1 の固定資料を使う区間・VM・分割の試行。"""

from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from time import monotonic

import child_timing
import formal_plan as plan


class IntervalRunner:
    def __init__(self, local, directory):
        self.local = local
        self.directory = directory
        directory.mkdir()

    def validate_source(self, observations, manifest):
        code = self.local.run(
            "interval-validate-source", [self.local.BIN / "intervalDiff", "validate-source", observations, manifest],
            inputs=[observations, manifest])
        assert code == 0

    def invoke(self, label, mode, corpus, expected, contains=None):
        source = self.directory / f"{label}.json"
        report = self.directory / f"{label}.report.json"
        self.local.write(source, corpus)
        code = self.local.run(label, [self.local.BIN / "intervalDiff", mode, source, report],
                              inputs=[source], outputs=[report])
        assert code == expected, (label, code, expected)
        if report.exists():
            value = plan._read(report)
            if contains:
                assert contains in json.dumps(value), (label, contains)
            return value
        assert expected == 2
        if contains:
            assert contains in (self.local.OUTPUT / f"{label}.log").read_text(), (label, contains)
        return None


def slice_interval(local, destination):
    destination.mkdir()
    sources = [(local.I / "identity", set(local.FIXED["intervalIdentity"])),
               (local.D / "manifest-interval", set(local.FIXED["intervalManifest"]))]
    for role in ("manifest", "material", "observations"):
        name = f"interval-{role}.json"
        selected = []
        for source, wanted in sources:
            document = plan._read(source / name)
            rows = [row for row in document["inputs"] if row["name"].split(":")[-1] in wanted]
            assert len(rows) == len(wanted), (name, source.name, wanted)
            selected.extend(rows)
        local.write(destination / name, dict(document, inputs=selected))


def interval_analysis(local):
    from interval_source_compare import exercise

    local.export("export-interval-identity", "export_interval_identity", local.I / "identity")
    destination = local.I / "selected"
    started = monotonic()
    slice_interval(local, destination)
    local.timing(dict(name="interval-slice", seconds=round(monotonic() - started, 3),
                      outputBytes=local.bytes_of([destination])))
    runner = IntervalRunner(local, local.I / "analysis")
    result = exercise(runner, destination)
    print("interval source:", json.dumps(result, ensure_ascii=False), flush=True)


def interval_vm(local):
    from test_interval_exchange import fixtures, selected_fuel, set_fuel

    destination = local.I / "evaluation"
    if destination.exists():
        destination = local.I / "evaluation-retry"
    runner = IntervalRunner(local, destination)
    for corpus in fixtures():
        set_fuel(corpus, selected_fuel(corpus))
        runner.invoke("independent-" + corpus["profile"], "eval", corpus, 0)
    vm_check(local)


def vm_check(local):
    from interval_vm_compare import exercise

    if not (local.I / "vm/vm-sites.json").is_file():
        local.export("export-interval-vm", "interval::vm::export_interval_vm", local.I / "vm")
    source = local.I / "returned.bnt"
    log = local.OUTPUT / "vm-cli-returned.log"
    if not log.is_file():
        original = local.ROOT / "crates/benitoite/tests/desugar_export/interval/vm-arithmetic.bnt"
        source.write_bytes(original.read_bytes() + b"\n" + (local.HERE / "returned-main.bnt").read_bytes())
        code = local.run("vm-cli-returned", [local.CLI, "run", "--allow-effects=Console.Write", source], inputs=[source])
        assert code == 0
    assert [line for line in log.read_text().splitlines() if line.startswith("VALUE:")] == ["VALUE:9"]
    sentinels = IntervalRunner(local, local.I / "vm-sentinels")
    original_popen = subprocess.Popen
    try:
        child_timing.install()
        exercise(sentinels, local.I / "vm", local.CLI)
    finally:
        subprocess.Popen = original_popen


def at_pair(local):
    output = local.D / "at-entry-split"
    local.export("export-at", "scope_tables::at_entry::exports_at_entry_comparison", output)
    emit = output / "at-entry"
    check_at = local.ROOT / "crates/benitoite/tests/desugar_export/check_at.py"
    local.run("at-self-test", [sys.executable, "-B", check_at, emit, "--self-test"], inputs=[emit])
    compare = local.R50.parent / "r30/r30.33/compare.py"
    for case in ("based-widen", "different-base"):
        report = local.I / f"at-{case}"
        local.run(f"at-{case}", [sys.executable, "-B", compare, emit, report, "--case", case],
                  inputs=[emit / case, emit / "rust-observed.json"], outputs=[report])
    range_budget = local.D / "short-range-budget"
    local.export("export-short-range-budget", "range_budget::export_range_budget_sources", range_budget)
    local.run("short-range-budget", [
        sys.executable, "-B", local.FORMAL / "tests/test_range_budget_sources.py",
        "--rust-dir", range_budget / "range-budget", "--output-dir", local.I / "short-range-budget"],
        inputs=[range_budget / "range-budget"], outputs=[local.I / "short-range-budget"])


def output(command, cwd):
    return subprocess.check_output(command, cwd=cwd, text=True).strip()


def split_plan(local, directory):
    directory.mkdir()
    bundle = directory / "bundle"
    bundle.mkdir()
    specs = local.FIXED["split"]
    keys = [dict(group=spec["group"], input=spec["name"]) for spec in specs]
    definitions = (("fn:43", "fn:44"), ("fn:43",))
    started = monotonic()
    for role, path in zip(local.ROLES, local.documents(specs[0]["stem"])):
        document = plan._read(path)
        index = {(row["group"], row["name"]): row for row in document["inputs"]}
        rows = [index[key["group"], key["input"]] for key in keys]
        if role == "corpus":
            document["annotations"] = {"tailMatch": [0, 0]}
        local.write(bundle / f"named-programs-{role}.json", dict(document, inputs=rows))
    local.timing(dict(name="split-bundle-assembly", seconds=round(monotonic() - started, 3),
                      inputBytes=local.bytes_of(local.documents(specs[0]["stem"])),
                      outputBytes=local.bytes_of([bundle])))
    lean_version = output(["lean", "--version"], local.FORMAL)
    rust_version = output(["rustc", "--version"], local.ROOT)
    toolchain = local.FORMAL / "lean-toolchain"
    tools = [
        dict(name="lean-toolchain", version=toolchain.read_text().strip(), sha256=plan.digest(toolchain)),
        *[dict(name=name, version=lean_version, sha256=plan.digest(local.BIN / binary))
          for name, binary in (("lean", "surfaceCheck"), ("surfaceCheck", "surfaceCheck"),
                               ("surfaceCheckAll", "surfaceCheckAll"))],
        dict(name="answer_proof_queries", version=rust_version, sha256=plan.digest(local.SOLVER)),
    ]
    changed = output(["git", "diff", "--name-only", "HEAD"], local.ROOT).splitlines()
    diff = subprocess.check_output(["git", "diff", "--binary", "HEAD"], cwd=local.ROOT)
    common = dict(version=1, profile="local", base=local.FIXED["head"], head=local.FIXED["head"],
                  source=dict(changedPaths=changed, diffSha256=hashlib.sha256(diff).hexdigest(), untracked=[]),
                  tools=tools, config=dict(local.CONFIG, cargoFeatures=["formal-exchange"], leanArgs=["-M", "12288"],
                  seed=0, proofSteps={"value": local.FIXED["proofSteps"], "source": "Rust default"},
                  proofExchange=dict(local.CONFIG["proofExchange"], source="C15")),
                  artifacts=[plan._reference(bundle, path) for path in sorted(bundle.iterdir())])
    row_keys = [[dict(key, kind="program", name=None),
                 *(dict(key, kind="definition", name=name) for name in names)]
                for key, names in zip(keys, definitions)]

    def unit(number, first, last):
        return dict(id=f"surface-all-{number:04d}", stage="surface-all", first=first, last=last,
                    dependsOn=[], keys=keys[first:last], rowKeys=sum(row_keys[first:last], []), expected=[])

    local.write(directory / "single.json", dict(common, units=[unit(0, 0, 2)]))
    local.write(directory / "split.json", dict(common, units=[unit(0, 0, 1), unit(1, 1, 2)]))
    return bundle


def public(local, label, action, args, **options):
    return local.run(label, ["bash", "scripts/check-formal.sh", action, *args], **options)


def split_compare(local):
    directory = local.I / "split"
    bundle = split_plan(local, directory)
    outcomes = {}
    for mode, parts in (("single", 1), ("split", 2)):
        draft = directory / f"{mode}.json"
        prepared = directory / f"{mode}-prepared"
        attempts = directory / f"{mode}-attempts"
        merged = directory / f"{mode}-merged"
        assert public(local, f"{mode}-prepare", "prepare", ["--plan", draft, "--output", prepared],
                      inputs=[draft, bundle], outputs=[prepared]) == 0
        frozen = prepared / "execution-plan.json"
        data = prepared / "bundle"
        attempts.mkdir()
        rows, exits, counts = [], [], Counter()
        for number in range(parts):
            part = f"surface-all-{number:04d}"
            destination = attempts / part
            code = public(local, f"{mode}-run-{number}", "run",
                          ["--plan", frozen, "--input", data, "--part", part, "--output", destination],
                          inputs=[frozen, data], outputs=[destination], timeout=55)
            result = plan._read(destination / "part.json")
            exits.extend((child["key"], child["exit"]) for child in result["commandExits"])
            rows.extend((row["key"], row["comparison"], row["rust"], row["lean"], row["batch"], row["reason"])
                        for row in result["rows"])
            counts.update(result["counts"])
            assert code == 0, (part, result["exit"], result["counts"])
        assert public(local, f"{mode}-merge", "merge", ["--plan", frozen, "--input", data, "--results",
                      attempts, "--output", merged], inputs=[frozen, data, attempts], outputs=[merged]) == 0
        assert public(local, f"{mode}-verify", "verify", ["--plan", frozen, "--output", merged],
                      inputs=[frozen, merged]) == 0
        assert plan._read(merged / "results.json")["counts"] == dict(counts)
        outcomes[mode] = dict(rows=rows, exits=exits, counts=dict(counts))
    assert outcomes["single"] == outcomes["split"]
    assert outcomes["split"]["counts"]["matched"] == 5 and len(outcomes["split"]["exits"]) == 4
    local.write(directory / "comparison.json", outcomes["split"])
    print("single = split: 2 input keys, 5 rows, 4 child exits", flush=True)
    original = directory / "split.json"
    changed = plan._read(original)
    changed["head"] = "0" * 40
    wrong = directory / "wrong-head.json"
    local.write(wrong, changed)
    exit_ = public(local, "split-wrong-head", "run", ["--plan", wrong, "--input", bundle,
                   "--part", "surface-all-0000", "--output", directory / "invalid"], inputs=[wrong, bundle])
    assert exit_ == 2 and "worktree HEAD differs from plan" in (local.OUTPUT / "split-wrong-head.log").read_text()


def run_bundle(local):
    failures = []
    for action in (interval_analysis, interval_vm, at_pair, split_compare):
        try:
            action(local)
        except (AssertionError, KeyError, OSError, ValueError) as error:
            failures.append(action.__name__)
            print(f"{action.__name__}: {type(error).__name__} {error}", flush=True)
    local.run("split-negative-fixtures", [sys.executable, "-B", local.ROOT / "scripts/check/formal_plan.py", "--self-test"],
              inputs=[local.ROOT / "scripts/check/formal_plan.py"])
    if failures:
        print("failed actions:", ", ".join(failures), flush=True)
