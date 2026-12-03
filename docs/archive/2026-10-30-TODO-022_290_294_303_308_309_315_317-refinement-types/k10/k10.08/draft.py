#!/usr/bin/env python3
"""四組目の計画を原本のまま読み、同じ部分 ID で K10.08 の計画を起草する。"""

import argparse
from bisect import bisect_left
from collections import Counter
import csv
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as f

BASE = "8b72a1dd1fb5e3b18eb2806cd2a793f4bc936569"
INTERVAL_RERUN_BASE = "6fe771bab2f0265226448f4c10f8b767627b0aad"
INTERVAL_RERUN_RUST = {"crates/benitoite/src/typeck/decls.rs"} | {
    "crates/benitoite/src/typeck/interval/" + name for name in (
        "input.rs", "flow/range.rs", "identity/tests.rs", "tests.rs", "tests/call_budget.rs")
}
OLD_HEAD = "e8e88b8d6462f0cf34307f69dd199d6bb4b3d150"
OLD_PLAN_SHA = "4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe"
EMPTY_SHA = hashlib.sha256(b"").hexdigest()
CHANGE = ROOT / "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types"
LEDGER = ROOT / "scripts/check/fixtures/formal-surface-expectations.json"
ROSTER = ROOT / "crates/benitoite/tests/desugar_export/exchange-manifest.json"
LARGE = {("golden", f"testdata/packages/{name}") for name in (
    "json-pure-depth-array", "json-pure-depth-object", "json-pure-same", "json-wasm-same")}
NODES = ("m1macmini", "intelmacmini", "mpgz690edgew")


def require(ok, message):
    f._require(ok, message)


def git(*args):
    return subprocess.check_output(["git", *args])


def source_matches(head):
    result = subprocess.run(["git", "diff", "--quiet", BASE, head, "--", ".", f":(exclude){rel(CHANGE)}"])
    require(result.returncode in (0, 1), "基準と実行 HEAD の差を検査できない")
    return result.returncode == 0


def check_state(head, *, clean=True, interval_rerun=False):
    require(f._sha(head, 40) and git("rev-parse", "HEAD").decode().strip() == head,
            "実行 HEAD が指定した完全 ID と異なる")
    if interval_rerun:
        require(subprocess.run(["git", "merge-base", "--is-ancestor", INTERVAL_RERUN_BASE, head])
                .returncode == 0, "区間の走り直しの基準が祖先にない")
        changed = set(git("diff", "--name-only", "--no-renames", "-z", INTERVAL_RERUN_BASE, head,
                          "--", ".", f":(exclude){rel(CHANGE)}").decode().rstrip("\0").split("\0"))
        require(changed == INTERVAL_RERUN_RUST,
                f"区間の走り直しで承認した Rust の変更範囲と異なる: {sorted(changed ^ INTERVAL_RERUN_RUST)}")
    else:
        require(source_matches(head), "改造ディレクトリの外に基準との差がある")
    if clean:
        require(not git("status", "--porcelain", "--untracked-files=all"), "実行作業木が清浄でない")


def bound_plan(plan):
    check_state(os.environ.get("K10_EXEC_HEAD", ""))
    require((plan["base"], plan["head"]) == (BASE, os.environ["K10_EXEC_HEAD"]),
            "計画と比較基準または実行 HEAD が異なる")
    f._worktree_source(plan)


def index(rows):
    return f._unique(list(rows), lambda r: f._row_key(r["key"]), "期待")


def canonical_sha(value):
    return hashlib.sha256(f._canonical(value).encode()).hexdigest()


def ordered(rows):
    return sorted(rows, key=lambda row: f._canonical(row["key"]))


def rel(path):
    return path.relative_to(ROOT).as_posix()


def expected_changes():
    old = index(f._read(CHANGE / "r50/r50.20c/expected.json"))
    r60_dir = CHANGE / "r60/r60.23"
    intermediate = index(f._read(r60_dir / "expected.json"))
    spec = importlib.util.spec_from_file_location(
        "verify_adoption", CHANGE / "k10/k10.05/verify_adoption.py")
    adoption = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(adoption)
    registered = adoption.registration_rows()
    base_roster = json.loads(git("show", f"{adoption.REGISTRATION_BASE}:{rel(ROSTER)}"))
    keys = lambda roster: {(row["group"], row["name"]) for row in roster["programs"]}
    original, live = keys(base_roster), keys(f._read(ROSTER))
    allowed = {key[:2] for key in registered if key[0] == "golden"}
    require(original <= live and live - original == allowed, "入力の追加・消失が K10.05 の承認と違う")
    print(f"入力の固定目録: 旧 {len(original)}、現行 {len(live)}、承認済み追加 {len(allowed)}")
    rows, _ = adoption.registered_ledger(registered)
    require(rows == f._read(LEDGER), "承認済みの登録と現行期待が異なる")
    current = index(rows)
    require(old.keys() == intermediate.keys() <= current.keys(),
            "旧期待の消失または R60 の予期しない鍵")
    r60_keys = {key for key in old if old[key] != intermediate[key]}
    k10_keys = {key for key in intermediate if intermediate[key] != current[key]}
    changes = []
    for key, after in current.items():
        before = old.get(key)
        if before == after:
            continue
        if before is not None:
            require(dict(before, evidence=after["evidence"]) == after,
                    f"{key}: 証拠以外の既存期待の差")
        if before is None or key in k10_keys:
            approval = current[key]["approval"] if before is None else dict(
                date="2026-11-29", reviewer="設計者", decision=rel(CHANGE / "k10/k10.05/j-k10-4.md"))
            evidence = [CHANGE / "k10/k10.05/adoption.jsonl" if before is None else
                        CHANGE / "k10/k10.05/evidence-only.json"]
            if key in r60_keys:
                evidence.append(r60_dir / "results.md")
        else:
            require(key in r60_keys, f"{key}: 承認のない証拠差")
            approval = dict(date="2026-11-26", reviewer="設計者（J-R60-11）",
                            decision=rel(CHANGE / "r60/detail.md"))
            evidence = [r60_dir / "results.md"]
        changes.append(dict(key=after["key"], before=before, draft=after, after=after,
                            reason="承認済みの登録" if before is None else "判定を変えない証拠の再固定",
                            evidence=[f._reference(ROOT, path) for path in evidence],
                            approval=approval, corrections=[]))
    decision = CHANGE / "k10/detail.md"
    changes.append(dict(key=dict(group="manifest", input="corpus", kind="version", name=None),
                        before=19, draft=20, after=20, reason="J-K10-1 の本体別上限",
                        evidence=[f._reference(ROOT, CHANGE / "k10/signatures.md")],
                        approval=dict(date="2026-11-28", reviewer="設計者", decision=rel(decision)),
                        corrections=[]))
    return old, current, changes


def assignments(units=None):
    with (HERE / "parts.tsv").open() as stream:
        table = f._unique(list(csv.DictReader(stream, delimiter="\t")), lambda row: row["id"], "割り当て")
    known = {stage + "-0000" for stage in f._gate_commands() if not f._is_build_stage(stage)}
    known |= {"budget-whole-inner-0000"} | {f"surface-all-{n:04d}" for n in range(56)}
    require(table.keys() == known, "固定 ID と現行の段が異なる")
    for node, pilot in zip(NODES, ("0003", "0017", "0014")):
        require([key for key, row in table.items() if (row["machine"], row["wave"]) == (node, "pilot")]
                == ["surface-all-" + pilot], f"{node}: 小試行が異なる")
    require(table["named-final-0000"]["wave"] == "final", "named-final の割り当てが異なる")
    if units is not None:
        live = {key for key, unit in units.items() if not f._is_build_stage(unit["stage"])}
        require(table.keys() == live, "計画と固定 ID の集合が異なる")
        order = {"pilot": 0, "main": 1, "parallel": 1, "serial": 2, "final": 3}
        for key in live - {"named-final-0000"}:
            row = table[key]
            for dep in units[key]["dependsOn"]:
                other = table[dep]
                require(other["machine"] == row["machine"] and order[other["wave"]] <= order[row["wave"]],
                        f"{key}: 同じ機械の先行段に {dep} がない")
    return table


def split(old_surface, order):
    """既存キーの順・所属を不変とし、新キーだけを隣接部分へ足す。"""
    old_order = [f._input_key(key) for unit in old_surface for key in unit["keys"]]
    owner = {f._input_key(key): i for i, unit in enumerate(old_surface) for key in unit["keys"]}
    require([key for key in order if key in owner] == old_order, "旧入力の欠落・重複・順の変更")
    positions = [i for i, key in enumerate(order) if key in owner]
    result = [[] for _ in old_surface]
    for pos, key in enumerate(order):
        if key in owner:
            i = owner[key]
        else:
            j = bisect_left(positions, pos)
            adjacent = ([order[positions[j]]] if j < len(positions) else []) + (
                [order[positions[j - 1]]] if j else [])
            options = [owner[pair] for pair in adjacent
                       if pair not in LARGE and pair[0] == key[0]]
            require(options, f"{key}: 新キーを置く既存部分がない")
            i = options[0]
        result[i].append(key)
    require([key for part in result for key in part] == list(order), "区切りが準備順を変えた")
    for part in result:
        require(not LARGE.intersection(part) or len(part) == 1, "単独の重い JSON 入力が混ざった")
    return result


def surface_units(exports, previous, config, expected):
    paths = [exports / f"named-programs-{name}.json" for name in ("corpus", "builtins", "stdlib")]
    docs, indexes = f._exchange_inputs(paths, config)
    scope = f._scope(docs)
    roster = f._read(ROSTER)
    known = f._unique(roster["programs"], lambda row: (row["group"], row["name"]), "登録した入力")
    require(indexes[0].keys() == known.keys(), "現行の入力に登録外の鍵または欠落がある")
    coverage = f._exchange_version(exports / "named-programs-coverage.json", "coverage-program", config)
    require([(r["group"], r["name"]) for r in coverage["inputs"]] == list(indexes[0]),
            "網羅性 sidecar の入力順が異なる")
    first = 0
    tally = Counter()
    assigned = set()
    for unit, part in zip(previous, split(previous, list(indexes[0])), strict=True):
        keys, row_keys = [], []
        for pair in part:
            corpus, builtins, stdlib = [idx[pair] for idx in indexes]
            names = scope(builtins, stdlib)
            fixed = known[pair]
            require(names == fixed.get("p1Outside", roster["p1OutsideByGroup"].get(pair[0], []))
                    and corpus["excluded"] == fixed.get("excluded", []), f"{pair}: 除外・対象外の登録と異なる")
            key = dict(group=pair[0], input=pair[1])
            keys.append(key)
            row_keys.append(dict(key, kind="program", name=None))
            tally[pair[0], "excluded" if corpus["excluded"] else "outside" if names else "inScope"] += 1
            if not names and not corpus["excluded"]:
                for definition in corpus["definitions"]:
                    [kind] = definition["scope"]
                    if kind == "inScope" and definition["scope"][kind]["surface"]["implementation"] is None:
                        name = definition["name"].rsplit(" (", 1)[-1].removesuffix(")")
                        row_keys.append(dict(key, kind="definition", name=name))
                    elif kind == "outOfScope":
                        row_keys.append(dict(key, kind="unconverted", name=definition["name"]))
                row_keys.extend(dict(key, kind="implementation", name=row["name"]) for row in corpus["impls"])
        fixed = [expected[key] for key in map(f._row_key, row_keys) if key in expected]
        assigned.update(map(lambda r: f._row_key(r["key"]), fixed))
        updated = dict(unit, first=first, last=first + len(keys), keys=keys, rowKeys=row_keys, expected=fixed)
        f._prepared_surface_keys(updated, indexes, scope, full=True)
        yield updated
        first = updated["last"]
    budget = ("golden", "budget-whole-inner", "program", None)
    require(set(expected) - assigned == {budget}, "固定期待が部分に一意に割り当たらない")
    print("writer の母集団", sorted(tally.items()))


def check_old(path):
    require(f.digest(path) == OLD_PLAN_SHA, "四組目一回目の旧計画の SHA-256 が異なる")
    old = f._read(path)
    require((old["version"], old["distributed"], old["profile"], old["head"], len(old["units"]))
            == (2, True, "full", OLD_HEAD, 137), "旧計画の形式または HEAD が異なる")
    require(old["source"] == dict(changedPaths=[], diffSha256=EMPTY_SHA, untracked=[]),
            "旧計画の関係状態が異なる")
    return old


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--audit", type=Path, metavar="OUTPUT", help="計画の作成前に固定期待と割り当てだけを照合")
    parser.add_argument("--head", default=os.environ.get("K10_EXEC_HEAD", ""),
                        help="実行作業木の完全なコミット ID")
    parser.add_argument("--check-state", action="store_true", help="実行 HEAD と関係状態の照合だけを行う")
    parser.add_argument("--interval-rerun", action="store_true",
                        help="区間の走り直しに承認した範囲を照合する")
    parser.add_argument("--old-plan", type=Path)
    parser.add_argument("--exports", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    check_state(args.head, clean=not args.audit or args.check_state, interval_rerun=args.interval_rerun)
    print(f"比較基準 {BASE}、実行 HEAD {args.head}")
    if args.check_state:
        return
    old_expected, expected, changes = expected_changes()
    table = assignments()
    print("部分の割り当て", sorted(Counter((r["machine"], r["wave"]) for r in table.values()).items()))
    print(f"期待は旧 {len(old_expected)}、現行 {len(expected)}、変更記録 {len(changes)}")
    if args.audit:
        if args.old_plan:
            check_old(args.old_plan)
        a, c, b, d = (("golden", name) for name in ("a", "c", "b", "d"))
        sample = [dict(keys=[dict(group=g, input=n)]) for g, n in (a, c)]
        require(split(sample, [a, b, c, d]) == [[a], [b, c, d]], "区切りの自己検査")
        try:
            split(sample, [c, a])
        except ValueError:
            pass
        else:
            raise ValueError("旧入力の順の変更を拒否しなかった")
        # 実行用計画とは別の形で期待の変更票を照合する。
        flat = list(expected.values())
        audit = dict(version=1, baseSha256=canonical_sha(ordered(old_expected.values())),
                     expectedSha256=canonical_sha(flat), changes=changes, unexplained=[])
        stub = dict(source=dict(untracked=[]), units=[dict(stage="surface-all", expected=flat)],
                    config=dict(exchangeVersions=f._DOCUMENT_VERSIONS), profile="full")
        evidence = f._generation_evidence(stub, audit)
        with tempfile.TemporaryDirectory(dir=args.audit.parent) as sandbox:
            path = Path(sandbox) / "execution-plan.json"
            f._write(path.parent / "expected-diff.json", audit)
            f._preparation_diff(path, stub, ROOT, evidence)
        f._require_independent_surface_expectations(stub)
        f._test_distributed_plan()
        f._write(args.audit, audit)
        return
    require(args.old_plan and args.exports and args.output, "--old-plan、--exports、--output が必要")
    old = check_old(args.old_plan)
    require(index(row for unit in old["units"] for row in unit["expected"]) == old_expected,
            "旧計画の期待が保存した原本と違う")
    require({k: v for k, v in old["config"]["exchangeVersions"].items() if k != "corpus"} ==
            {k: v for k, v in f._DOCUMENT_VERSIONS.items() if k != "corpus"}
            and (old["config"]["exchangeVersions"]["corpus"], f._DOCUMENT_VERSIONS["corpus"]) == (19, 20),
            "承認外の交換版の差")
    config = dict(old["config"], exchangeVersions=f._DOCUMENT_VERSIONS, timeoutSeconds=f._TIMEOUTS,
                  memoryLimits=f._MEMORY_LIMITS, exportTestOptLevel=f._EXPORT_TEST_OPT_LEVEL,
                  productionProofMultiplier=1)
    require(config["cargoFeatures"] == ["formal-exchange"] and config["seed"] == 0
            and config["proofSteps"]["value"] == 100000 and config["proofExchange"]["proofMultiplier"] == 10,
            "旧構成と想定が異なる")
    surface = {u["id"]: u for u in surface_units(args.exports,
               [u for u in old["units"] if u["stage"] == "surface-all"], config, expected)}
    units = [surface.get(u["id"], u) for u in old["units"]]
    for u in units:
        if u["stage"] == "budget-whole-inner":
            u["expected"] = [expected[("golden", "budget-whole-inner", "program", None)]]
        elif u["stage"] not in f._gate_commands():
            require(u["stage"] == "surface-all", f"旧計画に未知の比較段 {u['stage']} がある")
    require(index(row for u in units for row in u["expected"]) == expected, "期待の配分が異なる")
    tools = []
    for old_tool in old["tools"]:
        name = old_tool["name"]
        path = ROOT / "formal/lean-toolchain" if name == "lean-toolchain" else f._tool_file(name)
        version = (path.read_text().strip() if name == "lean-toolchain" else
                   subprocess.check_output([name, "--version"],
                                           cwd=ROOT / "formal" if name == "lean" else ROOT,
                                           text=True).strip() if name in {"lean", "rustc"} else path.name)
        tools.append(dict(name=name, version=version, sha256=f.digest(path)))
    plan = dict(old, base=BASE, head=args.head, config=config, units=units, tools=tools, artifacts=[])
    f._worktree_source(plan)
    f._full_stages(plan)
    difference = dict(version=1, baseSha256=canonical_sha(ordered(old_expected.values())),
                      expectedSha256=canonical_sha([row for u in units for row in u["expected"]]),
                      changes=changes, unexplained=[])
    inventory = f._generation_evidence(plan, difference)
    validated, _ = f._plan(dict(plan, artifacts=list(inventory.values())), ROOT)
    f._require_independent_surface_expectations(plan)
    assignments(validated)
    out = f._fresh_output(args.output)
    f._write(out / "expected-diff.json", difference)
    path = out / "execution-plan.json"
    f._preparation_diff(path, plan, ROOT, inventory)
    f._write(path, plan)
    print(f"full 版 2、部分 {len(units)}、倍率 1/{config['proofExchange']['proofMultiplier']}")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, OSError, ValueError) as error:
        sys.exit(f"K10.08 計画停止: {error}")
