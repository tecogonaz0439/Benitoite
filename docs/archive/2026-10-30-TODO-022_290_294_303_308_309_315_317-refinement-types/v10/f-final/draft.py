#!/usr/bin/env python3
"""候補の固定資料と現行の段から分散実行計画を作る。"""

import argparse
from collections import Counter
import csv
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "scripts/check-formal.sh").is_file())
CHANGE = HERE.parent.parent
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as f

NODES = ("m1macmini", "intelmacmini", "mpgz690edgew")
MPG = NODES[-1]
EXPORT = ROOT / "crates/benitoite/tests/desugar_export"
ROSTER = EXPORT / "exchange-manifest.json"
LEDGER = ROOT / "scripts/check/fixtures/formal-surface-expectations.json"
BUDGET = ("golden", "budget-whole-inner", "program", None)
ADOPTED = ("golden", "testdata/types/function-proof-steps-accepted.bnt")
# 承認済みの入口と交換の固定目録（exchange-manifest.json・routing-manifest.json）の入力数。List の長さの
# golden 13 件を加えた V10.07 の候補の値であり、roster() が固定目録から数えた値と照合する。
TOTAL = {"golden": 951, "random": 1000}
# 重い JSON の入力は他の入力と同じ部分に入れない。
LARGE = {("golden", f"testdata/packages/{name}") for name in (
    "json-pure-depth-array", "json-pure-depth-object", "json-pure-same", "json-wasm-same")}
SERIAL = {"program-desugar", "program-builtins", "program-coverage", "interval-collect", "interval",
          "interval-manifest", "range-sources", "range-budget", "range-known-differences",
          "batch-profile-g2", "formal-check-test", "proof-rust-test", "proof-rust-clippy"}
require = f._require


def zip_equal(left, right):
    require(len(left) == len(right), "対応付ける列の長さが異なる")
    return zip(left, right)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"))


def check_state(head):
    require(f._sha(head, 40) and git("rev-parse", "HEAD").decode().strip() == head,
            "指定した候補 C と実行 HEAD が異なる")
    require(not git("status", "--porcelain", "--untracked-files=all"), "候補 C の作業木が清浄でない")


def bound_plan(plan):
    head = os.environ.get("V10_HEAD", "")
    check_state(head)
    require(plan["head"] == head and plan["profile"] == "full" and f._distributed(plan),
            "候補 C の分散全比較計画ではない")
    f._worktree_source(plan)


def canonical_sha(value):
    return hashlib.sha256(f._canonical(value).encode()).hexdigest()


def default_steps():
    path = ROOT / "crates/benitoite/src/proof/query.rs"
    [literal] = re.findall(r"^pub const DEFAULT_PROOF_STEPS: u64 = ([0-9_]+);$", path.read_text(), re.M)
    return int(literal.replace("_", ""))


def config():
    roster = f._read(ROSTER)["namedVersions"]
    versions = dict(f._DOCUMENT_VERSIONS)
    require(roster == {"corpus": versions["corpus"], "table": versions["table"],
                       "coverage": versions["coverage-program"]} and versions["corpus"] == 21,
            "候補の形式の版が固定した目録と違う")
    [memory] = re.findall(r'"-M",\s*"([0-9]+)"', (ROOT / "formal/lakefile.toml").read_text())
    return dict(cargoFeatures=["formal-exchange"], leanArgs=["-M", memory], exchangeVersions=versions,
                seed=0, proofSteps=dict(value=default_steps(), source="製品の既定値"),
                proofExchange=dict(maxRounds=2, proofMultiplier=10, source="K10.09 の引き渡しと V10 の検査計画"),
                timeoutSeconds=f._TIMEOUTS, memoryLimits=f._MEMORY_LIMITS,
                exportTestOptLevel=f._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1)


def roster():
    data = f._read(ROSTER)
    pair = lambda row: (row["group"], row["name"])
    known = f._unique(data["programs"], pair, "交換の固定目録")
    routing = f._unique(f._read(EXPORT / "routing-manifest.json"), pair, "入口の固定目録")
    require(known.keys() == routing.keys() and {row["version"] for row in routing.values()} == {21} and Counter(g for g, _ in known) == TOTAL,
            f"入口と交換の目録の鍵または {TOTAL['golden']}＋{TOTAL['random']} 入力の内訳が違う")
    require(ADOPTED in known and not known[ADOPTED].get("excluded") and
            {n for g, n in known if g == "random"} == {f"random-{i}.bnt" for i in range(TOTAL["random"])},
            "承認済みの属性付き関数または生成入力の鍵が違う")
    batch_counts = Counter()
    for (group, _), item in known.items():
        if not item.get("excluded") and not item.get("p1Outside", data["p1OutsideByGroup"].get(group, [])):
            batch_counts[group] += item["surfaceChecks"]
    require(batch_counts == {g: v["matched"] for g, v in data["programReports"]["surfaceCounts"].items()},
            "入力別の固定目録から得た表層バッチの件数が群別の固定値と違う")
    return data, known


def expected_rows():
    fixed = f._read(LEDGER)
    surface = [row for row in fixed if f._row_key(row["key"]) != BUDGET]
    f._require_independent_surface_expectations(dict(units=[dict(stage="surface-all", expected=surface)]))
    # 台帳の承認・証拠も候補の実行とは独立に読む。
    for row in fixed:
        for ref in row["evidence"]:
            f._artifact(ROOT, ref)
        f._file(ROOT, row["approval"]["decision"])
    return f._unique(fixed, lambda row: f._row_key(row["key"]), "承認済みの期待")


def chunks(keys):
    block = []
    for pair in keys:
        if block and (pair in LARGE or pair[0] != block[-1][0] or len(block) >= (25 if pair[0] == "random" else 40)):
            yield block
            block = []
        if pair in LARGE:
            yield [pair]
        else:
            block.append(pair)
    if block:
        yield block


def comparable_blocks(keys, data, known):
    def comparable(block):
        return any(not known[pair].get("excluded")
                   and not known[pair].get("p1Outside", data["p1OutsideByGroup"].get(pair[0], []))
                   for pair in block)

    blocks = []
    for block in chunks(keys):
        if (blocks and block[0][0] == blocks[-1][0][0] and block[0] not in LARGE and blocks[-1][0] not in LARGE) and (
                not comparable(block) or not comparable(blocks[-1])):
            blocks[-1].extend(block)
        else:
            blocks.append(list(block))
    for block in blocks:
        require(comparable(block), f"{block[0]}: 比較対象がない部分。分割を見直す")
    return blocks


def surface_units(exports, cfg, expected):
    paths = [exports / f"named-programs-{role}.json" for role in ("corpus", "builtins", "stdlib")]
    docs, indexes = f._exchange_inputs(paths, cfg)
    scope = f._scope(docs)
    data, known = roster()
    require(indexes[0].keys() == known.keys(), "writer と固定目録の入力の鍵が異なる")
    coverage = f._exchange_version(exports / "named-programs-coverage.json", "coverage-program", cfg)
    require([(r["group"], r["name"]) for r in coverage["inputs"]] == list(indexes[0]),
            "writer と網羅性の入力順が違う")
    first, used = 0, set()
    for number, block in enumerate(comparable_blocks(indexes[0], data, known)):
        keys, rows = [], []
        for pair in block:
            corpus, builtins, stdlib = (idx[pair] for idx in indexes)
            names, item = scope(builtins, stdlib), known[pair]
            require(names == item.get("p1Outside", data["p1OutsideByGroup"].get(pair[0], []))
                    and corpus["excluded"] == item.get("excluded", []), f"{pair}: 除外・対象外の固定値と違う")
            key = dict(zip_equal(("group", "input"), pair))
            keys.append(key)
            rows.append(dict(key, kind="program", name=None))
            if not names and not corpus["excluded"]:
                for definition in corpus["definitions"]:
                    [kind] = definition["scope"]
                    if kind == "inScope" and definition["scope"][kind]["surface"]["implementation"] is None:
                        binding = re.search(r" \((fn:[0-9]+)\)$", definition["name"])
                        require(binding is not None, f"{pair}: 定義の鍵が不正 {definition['name']}")
                        rows.append(dict(key, kind="definition", name=binding[1]))
                    elif kind == "outOfScope":
                        rows.append(dict(key, kind="unconverted", name=definition["name"]))
                rows.extend(dict(key, kind="implementation", name=row["name"]) for row in corpus["impls"])
        selected = [expected[key] for key in map(f._row_key, rows) if key in expected]
        used.update(f._row_key(row["key"]) for row in selected)
        unit = dict(id=f"surface-all-{number:04d}", stage="surface-all", first=first, last=first + len(keys),
                    keys=keys, rowKeys=rows, expected=selected, dependsOn=[])
        f._prepared_surface_keys(unit, indexes, scope, full=True)
        yield unit
        first = unit["last"]
    require(first == sum(TOTAL.values()) and expected.keys() - used == {BUDGET},
            f"期待の割り当てに欠落 {sorted(expected.keys() - used - {BUDGET})}")


def units_for(surface, expected):
    gates = f._gate_commands()
    units = {}
    pending = set(gates)
    pending.remove("named-final")

    def gate(stage, deps):
        return dict(id=f"{stage}-0000", stage=stage, first=0, last=1, keys=[f._gate_key(stage)],
                    rowKeys=[], expected=[], dependsOn=[f"{dep}-0000" for dep in sorted(deps)])

    while pending:
        ready = []
        for stage in sorted(pending):
            deps = f._needs_reports(stage)
            if f._is_build_stage(stage) and stage not in ("lean-build", "build-cli"):
                deps = deps | {"lean-build"}
            if deps <= units.keys():
                units[stage] = gate(stage, deps)
                ready.append(stage)
        require(ready, f"段の依存を解決できない {sorted(pending)}")
        pending.difference_update(ready)
    [group, name, kind, target] = BUDGET
    budget_key = dict(group=group, input=name)
    budget = dict(id=f"{name}-0000", stage=name, first=0, last=1, keys=[budget_key],
                  rowKeys=[dict(budget_key, kind=kind, name=target)], expected=[expected[BUDGET]], dependsOn=[])
    final = gate("named-final", f._needs_reports("named-final"))
    final["dependsOn"].extend(unit["id"] for unit in surface)
    return [*units.values(), budget, *surface, final]


def tool_rows():
    names = {"lean-toolchain", "lean", "rustc", "surfaceCheck", "surfaceCheckAll", "answer_proof_queries"}
    for stage, spec in f._gate_commands().items():
        names.update(f._command_tools(stage, spec))
    for name in sorted(names):
        path = ROOT / "formal/lean-toolchain" if name == "lean-toolchain" else f._tool_file(name)
        version = (path.read_text().strip() if name == "lean-toolchain" else
                   subprocess.check_output([name, "--version"], text=True,
                                           cwd=ROOT / ("formal" if name == "lean" else ".")).strip()
                   if name in {"lean", "rustc"} else path.name)
        yield dict(name=name, version=version, sha256=f.digest(path))


def draft(head, exports, output):
    cfg, expected = config(), expected_rows()
    surface = list(surface_units(exports, cfg, expected))
    check_state(head)
    plan = dict(version=2, distributed=True, profile="full", base=head, head=head,
                source=dict(changedPaths=[], diffSha256=hashlib.sha256(b"").hexdigest(), untracked=[]),
                config=cfg, tools=list(tool_rows()), artifacts=[], units=units_for(surface, expected))
    # 承認済みの現行台帳を基準とする。この段で判定・期待・承認の変更はない。
    ordered = [row for unit in plan["units"] for row in unit["expected"]]
    require(f._unique(ordered, lambda row: f._row_key(row["key"]), "割り当てた期待") == expected,
            "候補の期待台帳と部分の期待が違う")
    difference = dict(version=1, baseSha256=canonical_sha(sorted(ordered, key=lambda r: f._canonical(r["key"]))),
                      expectedSha256=canonical_sha(ordered), changes=[], unexplained=[])
    inventory = f._generation_evidence(plan, difference)
    f._worktree_source(plan)
    f._full_stages(plan)
    f._plan(dict(plan, artifacts=list(inventory.values())), ROOT)
    f._require_independent_surface_expectations(plan)
    out = f._fresh_output(output)
    f._write(out / "expected-diff.json", difference)
    path = out / "execution-plan.json"
    f._preparation_diff(path, plan, ROOT, inventory)
    f._write(path, plan)
    print(f"候補 {head}、入力 {TOTAL}、交換 {cfg['exchangeVersions']}、計画 {len(plan['units'])} 部分")


def assignments(units, path):
    with path.open(encoding="utf-8", newline="") as stream:
        table = f._unique(list(csv.DictReader(stream, delimiter="\t")), lambda row: row["id"], "割り当て")
    ids = {key for key, unit in units.items() if not f._is_build_stage(unit["stage"])}
    require(table.keys() == ids, "割り当てに部分の欠落または余分がある")
    order = {"pilot": 0, "main": 1, "parallel": 1, "serial": 2, "final": 3}
    valid = {node: {"pilot", "main"} for node in NODES[:-1]} | {MPG: {"pilot", "parallel", "serial", "final"}}
    for key, row in table.items():
        node, wave = row["machine"], row["wave"]
        require(node in valid and wave in valid[node] and (wave == "final") == (key == "named-final-0000"),
                f"{key}: 機械または並びが不正")
        if wave == "final":
            continue
        for dep in units[key]["dependsOn"]:
            other = table[dep]
            require(other["machine"] == node and order[other["wave"]] <= order[wave],
                    f"{key}: 依存 {dep} が同じ機械の先行段にない")
        if wave == "pilot":
            require(units[key]["stage"] == "surface-all" and not units[key]["dependsOn"], f"{key}: 小試行に不適")
    require(Counter(row["machine"] for row in table.values() if row["wave"] == "pilot") == dict.fromkeys(NODES, 1),
            "三機の小試行は各一部分が必要")
    return table


def build_pairs(plan, units, table):
    pairs = set()

    def add(node, unit):
        for identifier in f._build_dependencies(unit, units, plan):
            if (node, identifier) not in pairs:
                pairs.add((node, identifier))
                add(node, units[identifier])

    for key, row in table.items():
        add(row["machine"], units[key])
    return pairs


def allocate(plan_path, output):
    plan = f._read(plan_path)
    bound_plan(plan)
    units, _ = f._plan(plan, None)
    f._full_stages(plan)
    table, loads = {}, Counter()
    # 重い入力を別に置き、表層は入力数と種別を基に 1・1・5 並びへ配る。計測後に見積もりを直す。
    surface = [unit for unit in units.values() if unit["stage"] == "surface-all"]
    speed = dict(zip(NODES, (1, 1, 5)))
    for unit in units.values():
        stage = unit["stage"]
        if f._is_build_stage(stage) or stage == "surface-all":
            continue
        wave = "final" if stage == "named-final" else "serial" if stage in SERIAL else "parallel"
        table[unit["id"]] = (MPG, wave)
    ordinary = [u for u in surface if not LARGE.intersection(map(f._input_key, u["keys"]))]
    require(len(ordinary) >= len(NODES), "三機に配る小試行の部分がない")
    pilots = dict(zip((u["id"] for u in ordinary[:len(NODES)]), NODES))
    for unit in surface:
        identifier, keys = unit["id"], unit["keys"]
        weight = len(keys) * (3 if keys[0]["group"] == "random" else 1)
        if identifier in pilots:
            node, wave = pilots[identifier], "pilot"
        elif LARGE.intersection(map(f._input_key, keys)):
            node, wave = MPG, "serial"
        else:
            node = min(NODES, key=lambda n: loads[n] / speed[n])
            wave = "parallel" if node == MPG else "main"
        table[identifier] = node, wave
        if wave != "serial":
            loads[node] += weight
    with output.open("x", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(("machine", "wave", "id"))
        writer.writerows((*table[key], key) for key in units if key in table)
    record_allocation(plan_path, output)
    print("機械・並び別の非ビルド部分", sorted(Counter(table.values()).items()))


def record_allocation(plan_path, parts_path):
    plan = f._read(plan_path)
    units, _ = f._plan(plan, None)
    table = assignments(units, parts_path)
    f._write(parts_path.with_name("allocations.json"), dict(planSha256=f.digest(plan_path),
             partsSha256=f.digest(parts_path), comparisons=table,
             builds=[dict(machine=n, id=k) for n, k in sorted(build_pairs(plan, units, table))]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("state", "inventory", "draft", "allocate", "record-allocation"))
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args()
    if args.action == "inventory":
        data, known = roster()
        fixed = expected_rows()
        blocks = comparable_blocks(known, data, known)
        stages = units_for([], fixed)
        print(f"{Counter(g for g, _ in known)}、期待 {len(fixed)} 行、交換 {config()['exchangeVersions']}、"
              f"固定目録順での表層の試算 {len(blocks)} 部分、他の段 {len(stages)} 部分")
        return 0
    head = os.environ.get("V10_HEAD", "")
    check_state(head)
    if args.action == "draft":
        draft(head, *args.paths)
    elif args.action == "allocate":
        allocate(*args.paths)
    elif args.action == "record-allocation":
        record_allocation(*args.paths)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, KeyError, ValueError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"V10 計画停止: {error}")
