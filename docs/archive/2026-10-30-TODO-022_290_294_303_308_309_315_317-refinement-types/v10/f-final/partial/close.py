#!/usr/bin/env python3
"""V10.09 の元の部分と別実行を照合し、採用表を作る。"""

import argparse
import ast
import hashlib
from collections import Counter, defaultdict
from dataclasses import dataclass
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from capture_state import ENVIRONMENT
from draft import CHANGE, MPG, NODES, ROOT, assignments, build_pairs, expected_rows, f, git, require
from observe import tree, write
from readback import no_reuse
from retry import MARKER, OK, POLICY, independent

CANDIDATE = "a1daf115c75c067dacf516e6d17eaf6e847b60bb"
FIXED = "bb4d01fb7cd5f41b53bf8d4180c50a4b21ee7450"
FINAL = "named-final-0000"
CLIPPY = "proof-rust-clippy-0000"
PROOF_TEST = "proof-rust-test-0000"
RACES = frozenset(f"surface-all-{i:04d}" for i in (3, 4, 10, 35, 40, 41, 66))
RACE_DIR = f"results-{MPG}-race1"
RACE_ANSWERER_BUILD = "proof-rust-build-0000"
RACE_ANSWERER_TOOL = "answer_proof_queries"
RACE_DECISION = "race1-answerer-decision.json"
RACE_CAUSE = "走り直しの起動台本が run.sh のビルドの環境を設定しなかった"
FIXES = {
    "batch4-independent-0000": (
        "Batch4ExchangeTests", {"test_constants_reject_builders": 8, "test_integer_readers_and_aliases": 2}),
    "extensible-independent-0000": (
        "ExtensibleExchangeTests", {"test_constants_cannot_hide_source_matches_or_bindings": 8}),
}
FIX_RECORD = (CHANGE / "v10/v10.09/fix-constant-steps.md").relative_to(ROOT).as_posix()
WAVES = {(machine, "pilot"): 1 for machine in NODES} | {
    (NODES[0], "main"): 9, (NODES[1], "main"): 9, (MPG, "parallel"): 100,
    (MPG, "serial"): 17, (MPG, "final"): 1,
}
READ = f._read


@dataclass
class Run:
    root: Path
    plan_path: Path
    bundle: Path
    plan: dict
    units: dict
    tools: dict
    table: dict
    sha: str
    surface: object = None

    def ref(self, path):
        return f._reference(self.root, path)


def open_run(root):
    plan_path = root / "prep/execution-plan.json"
    bundle = root / "prep/bundle"
    plan = READ(plan_path)
    units, tools = f._plan(plan, bundle)
    require(plan["head"] == CANDIDATE and plan["profile"] == "full" and f._distributed(plan),
            "候補 C の分散全比較計画ではない")
    require(plan["source"]["changedPaths"] == plan["source"]["untracked"] == []
            and plan["source"]["diffSha256"] == hashlib.sha256(b"").hexdigest(),
            "候補 C は清浄な作業木の計画ではない")
    f._full_stages(plan)
    f._require_independent_surface_expectations(plan)
    planned = [row for unit in units.values() for row in unit["expected"]]
    require(f._unique(planned, lambda r: f._row_key(r["key"]), "計画の期待") == expected_rows(),
            "計画の期待、判定または承認が固定台帳と違う")
    table = assignments(units, root / "parts.tsv")
    require(Counter((r["machine"], r["wave"]) for r in table.values()) == WAVES,
            "非ビルド部分の機械・並び別の件数が違う")
    require(all((table[key]["machine"], table[key]["wave"]) == (MPG, "parallel")
                for key in RACES | FIXES.keys()), "初回失敗は mpgz690edgew の並行群に限る")
    require((table[CLIPPY]["machine"], table[CLIPPY]["wave"]) == (MPG, "serial"),
            "clippy の初回が mpgz690edgew の直列群にない")
    sha = f.digest(plan_path)
    check_allocation(root, plan, units, table, sha)
    files = [bundle / f"named-programs-{role}.json" for role in ("corpus", "builtins", "stdlib")]
    docs, indexes = f._exchange_inputs(files, plan["config"])
    return Run(root, plan_path, bundle, plan, units, tools, table, sha, (docs, indexes, f._scope(docs)))


def check_allocation(root, plan, units, table, sha):
    require(READ(root / "allocations.json") == dict(
        planSha256=sha, partsSha256=f.digest(root / "parts.tsv"), comparisons=table,
        builds=[dict(machine=m, id=k) for m, k in sorted(build_pairs(plan, units, table))]),
        "配分の JSON が計画と部分一覧に一致しない")


def launch_scripts():
    return tree(HERE.parent, [path.name for path in HERE.parent.iterdir() if path.name != "partial"])


def decisions(run):
    root = run.root
    linked = dict(planSha256=run.plan_path, partsSha256=root / "parts.tsv",
                  bodyLimitsSha256=root / "body-limits.json", scriptSha256=root / "scripts.tree.json")
    for phase in ("pilot", "worker"):
        path = root / f"{phase}-decision.json"
        decision = READ(path)
        if phase == "worker":
            linked["pilotDecisionSha256"] = root / "pilot-decision.json"
            require(decision["retryPolicy"] == POLICY, "本番の判断票に一回の走り直しの承認がない")
        require(all(decision[key] == f.digest(file) for key, file in linked.items())
                and all(isinstance(decision[k], str) and decision[k].strip()
                        for k in ("reviewer", "date", "scopeDecision", "timing")),
                f"{phase}: 起動判断の指紋または判断の記録が違う")
    require(READ(linked["scriptSha256"]) == launch_scripts(), "既存の起動台本の指紋が判断票の目録と違う")
    body = READ(linked["bodyLimitsSha256"])
    require(body["head"] == CANDIDATE and body["planSha256"] == run.sha
            and body["differences"] == [] and body["counts"]["matched"] > 0,
            "上限の先行照合が成功していない")
    return [run.ref(path) for path in (*linked.values(), root / "worker-decision.json", root / "allocations.json")]


def regular(path, directory=False):
    require(not path.is_symlink() and (path.is_dir() if directory else path.is_file()),
            f"欠落または通常の{'ディレクトリ' if directory else 'ファイル'}でない {path}")
    return path


def scan(run, root, machine, builds):
    """元の一つの置き場の部分とビルドを列挙する。"""
    regular(root, True)
    parts, built = {}, {}
    exit_log = f"worker-{machine}-exits.json"
    for path in sorted(root.iterdir()):
        if path.name == exit_log:
            regular(path)
            continue
        if path.name == "machines":
            regular(path, True)
            require({p.name for p in path.iterdir()} == {machine}, f"{path}: 別の機械のビルドまたは欠落")
            parent = regular(path / machine, True)
            for item in sorted(parent.iterdir()):
                require(item.name in builds, f"計画外のビルド {item}")
                built[item.name] = regular(regular(item, True) / "part.json")
            continue
        require(path.name in run.table, f"計画外の部分または出力 {path}")
        parts[path.name] = regular(regular(path, True) / "part.json")
    require(built.keys() == builds, f"{root.name}: ビルドの欠落 {sorted(builds - built.keys())}")
    return parts, built


def cover(sources, wanted, label):
    locations = defaultdict(list)
    for machine, parts in sources:
        for key, path in parts.items():
            locations[key].append((machine, path))
    require(locations.keys() == wanted, f"{label}: 部分の欠落 {sorted(wanted - locations.keys())}、"
            f"計画外 {sorted(locations.keys() - wanted)}")
    require(all(len(paths) == 1 for paths in locations.values()),
            f"{label}: 部分の重複 {sorted(k for k, v in locations.items() if len(v) != 1)}")
    return {key: entries[0] for key, entries in locations.items()}


def validate_place(run, path, part, machine):
    unit = run.units[path.parent.name]
    worker, node = f._part_environment(part, unit, run.plan, run.tools)
    require(worker == machine, f"{path}: 配分と記録の機械が違う")
    no_reuse(path.parent, part)
    return unit, node


def inputs_and_dependencies(run, path, part, unit, locate):
    where = path.parent
    artifacts = {row["path"]: row for row in part["artifacts"]}
    for prefix in f._gate_inputs(unit["stage"]) if unit["stage"] in f._gate_commands() else ():
        matches = [r for r in run.plan["artifacts"] if not prefix or r["path"] == prefix
                   or r["path"].startswith(prefix + "/")]
        require(matches, f"{unit['id']}: 束の資料がない {prefix}")
        for ref in matches:
            name = "data/" + f._stage_destination(ref["path"])
            require(artifacts.get(name) == dict(ref, path=name), f"{unit['id']}: 束から写した資料が違う {name}")
    deps = f._dependency_ids(unit, run.units, run.plan)
    if deps:
        found = READ(where / "dependencies.json")
        require([r["id"] for r in found] == deps, f"{unit['id']}: 依存の順序または集合が違う")
        for entry in found:
            expected = f._reference(where.parent, locate(entry["id"]))
            require(entry["failure"] is None and entry["artifact"] == expected,
                    f"{unit['id']}: 依存 {entry['id']} の指紋が違う")
    tools = {r["name"]: r["sha256"] for r in part["toolArtifacts"]}
    f._check_build_artifacts(unit, run.units, run.plan, tools, locate, environment=part["environment"])
    return tools


def passed_part(run, path, machine, locate):
    part = READ(path)
    unit, node = validate_place(run, path, part, machine)
    _, _, production = f._part(path, run.sha, unit, run.plan, run.tools, surface_sources=run.surface)
    if unit["stage"] == "surface-all":
        surface = READ(path.parent / "surface-report.json")
        require("reuseSha256" not in surface and not surface.get("reused"), f"{path}: 旧入力の再利用")
    if unit["stage"] == "budget-whole-inner":
        [row] = part["rows"]
        require(row["rust"]["detail"] == f._whole_budget_observed(run.bundle / "whole-budget/at-entry"),
                "解析上限の Rust 診断が束と違う")
    used = inputs_and_dependencies(run, path, part, unit, locate)
    return part, node, used, production


def failure(run, path, machine, locate):
    part = READ(path)
    unit, node = validate_place(run, path, part, machine)
    f._fields(part, "version planSha256 " + " ".join(f._UNIT_FIELDS)
              + " toolArtifacts environment command exit commandExits wallNanos counts rows artifacts proofRuns", "part")
    f._version(part, "part")
    status = part["exit"]
    f._fields(status, "code signal timedOut", "exit")
    require(status["timedOut"] is False and
            ((f._nat(status["code"]) and status["code"] > 0 and status["signal"] is None)
             or (status["code"] is None and f._nat(status["signal"]) and status["signal"] > 0)),
            f"{path}: 初回の終了は走り直しの対象外")
    require(f._failed_attempt(path, run.sha, unit, run.plan, run.tools) == "failed",
            f"{path}: 初回の失敗を照合できない")
    refs = f._unique(part["artifacts"], f._artifact_path, "初回の資料")
    require(sorted(tree(path.parent, []), key=lambda r: r["path"]) == sorted(
        [f._reference(path.parent, path), *refs.values()],
                                           key=lambda r: r["path"]),
            f"{path}: 初回の資料の過不足")
    tools = f._unique(part["toolArtifacts"], f._tool, "初回の道具")
    require(tools.keys() == f._unit_tools(unit["stage"])
            and all(r["version"] == run.tools[k]["version"] for k, r in tools.items()),
            f"{path}: 初回の道具が計画と違う")
    require(f._nat(part["wallNanos"]), f"{path}: 初回の時間が不正")
    seen_logs = set()
    for child in part["commandExits"]:
        f._fields(child, "key argv exit wallNanos artifact proofExchange", "child command")
        ref = child["artifact"]
        require(refs.get(ref["path"]) == ref and ref["path"] not in seen_logs
                and f._strings(child["argv"]) and child["argv"] and f._nat(child["wallNanos"])
                and f._input_key(child["key"]) in set(map(f._input_key, unit["keys"])),
                f"{path}: 初回の子の資料または鍵が違う")
        seen_logs.add(ref["path"])
    used = inputs_and_dependencies(run, path, part, unit, locate)
    return part, unit, node, used, refs


def race_failure(path, part, unit, config, refs, surface_sources):
    """原ログの競合が説明する unknown 行に限り初回の失敗として記録する。"""
    surface = READ(path.parent / "surface-report.json")
    require("reuseSha256" not in surface and not surface.get("reused"), f"{path}: 初回で旧入力を再利用")
    require([row["key"] for row in surface["inputs"]] == unit["keys"], f"{path}: 初回の表層入力の順が違う")
    positions = {f._input_key(k): i for i, k in enumerate(unit["keys"])}
    witnesses, by_entry = [], defaultdict(set)
    for child in part["commandExits"]:
        status = child["exit"]
        production = f._production_child(unit, config, child)
        if status == OK or (production and status == dict(OK, code=1)):
            f._exit(status, expected=status["code"])
            continue
        require(status["timedOut"] is False and
                (status == dict(OK, code=2) or (status["code"] is None and f._nat(status["signal"])
                                                and status["signal"] > 0)),
                f"{path}: 初回の子に見張り以外の終了がある")
        ref = child["artifact"]
        log = f._file(path.parent, ref["path"])
        require(log.suffix == ".log" and log.read_text(errors="replace").splitlines()[-1:] == [MARKER],
                f"{path}: 初回の子の原ログに承認対象の競合がない")
        pair = f._input_key(child["key"])
        pos = positions[pair]
        require(log.parent.name == f"input-{pos:04d}", f"{path}: 競合した子の入力とログの位置が違う")
        witnesses.append(dict(key=child["key"], exit=status, artifact=ref, production=production))
        if not production:
            tool = Path(child["argv"][0]).name
            if tool == "answer_proof_queries":
                # 応答器の場合は照会文書の親から単独入口か一括入口かを判定する。
                entry = Path(child["argv"][-1]).parent.name
            else:
                entry = {"surfaceCheck": "program", "surfaceCheckAll": "batch"}.get(tool)
            require(entry in {"program", "batch"}, f"{path}: 競合した子の入口が不明")
            by_entry[pair, entry].add(log.name)
    # 本番の上限での検査（証明交換のない surfaceCheck）が競合で落ちた場合は、比較の行は変わらず、
    # 本番の結果を読めないために部分の終了だけが 1 になる（formal_plan.py の run の surface-all）。
    # そのため、競合した子が全て本番の検査なら by_entry は空でよく、mismatched の行を一つも許さない。
    production_race = any(w["production"] for w in witnesses)
    require(witnesses and (by_entry or production_race), f"{path}: 比較で競合した子がない")
    if surface_sources is not None:
        documents, indexes, scope_names = surface_sources
        for pair, pos in positions.items():
            dest = path.parent / f"input-{pos:04d}"
            out = surface["inputs"][pos]
            corpus, builtins, stdlib = [idx[pair] for idx in indexes]
            require(READ(dest / "scope.json") == out and out["rustExcluded"] == corpus["excluded"]
                    and out["outsideNames"] == scope_names(builtins, stdlib)
                    and out.get("rustDiagnostic") == corpus.get("rustDiagnostic"),
                    f"{path}: 初回の対象が束と違う {pair}")
            if not (out["rustExcluded"] or out["outsideNames"]):
                files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
                require([READ(p) for p in files] == f._selected_exchange(documents, indexes, pair),
                        f"{path}: 初回の選択資料が束と違う {pair}")
    rows = f._unique(part["rows"], lambda r: f._row_key(r["key"]), "初回の行")
    require(rows.keys() == set(map(f._row_key, unit["rowKeys"])) and not f._p1_violations(part["rows"]),
            f"{path}: 初回の行の鍵または P1 が不正")
    expected_exit = f._outcome_exit(c for c in part["commandExits"] if not f._production_child(unit, config, c))
    if production_race and expected_exit == OK:
        expected_exit = dict(OK, code=1)
    require(part["exit"] == expected_exit, f"{path}: 初回の部分と子の終了が違う")
    good, mismatches = [], []
    for key, row in rows.items():
        if row["comparison"] != "mismatched":
            good.append(row)
            continue
        entry = "program" if key[2] == "program" else "batch"
        outcome = surface["inputs"][positions[key[:2]]]
        scope = outcome["original" if entry == "program" else "batch"]
        names = by_entry.get((key[:2], entry), ())
        reason = scope["reason"] or ""
        require(f._terminal_statuses(row) == ("accepted", "unknown") and row["lean"]["status"] == "unknown"
                and any(f"see {name}" in reason for name in names)
                and all(w in refs for w in row["witnesses"]),
                f"{path}: 競合でない mismatched {key}")
        mismatches.append(row["key"])
    require(mismatches or (production_race and not by_entry), f"{path}: 競合で unknown になった比較行がない")
    good_keys = {f._row_key(r["key"]) for r in good}
    if good:
        f._rows(dict(unit, rowKeys=[r["key"] for r in good],
                     expected=[r for r in unit["expected"] if f._row_key(r["key"]) in good_keys]), good, refs)
    return dict(cause=MARKER, children=witnesses, mismatched=mismatches)


def command_for(unit):
    return list(f._gate_commands()[unit["stage"]].argv)


def fix_scope(run):
    tests = {command_for(run.units[k])[2]: k for k in FIXES}
    require(len(tests) == len(FIXES) and set(tests) == {
        "formal/tests/test_batch4_exchange.py", "formal/tests/test_extensible_exchange.py"},
        "固定したテストの起動が違う")
    raw = git("diff", "--name-only", "-z", CANDIDATE, FIXED, "--")
    changed = set(raw.decode().split("\0")[:-1])
    check_diff(changed, set(tests))
    # 直接起動に加え、道具の台本の参照を調べる規則と同じ内部入口・Python 読み込みをたどる。
    readers = defaultdict(list)
    for key, unit in run.units.items():
        spec = f._gate_commands().get(unit["stage"])
        if spec is None:
            continue
        seen = set()
        for pos, arg in enumerate(spec.argv):
            if not arg.endswith(".py"):
                continue
            names = f._SCRIPT_INTERNAL[spec.argv[pos + 1]] if arg.endswith("/formal_plan.py") else (arg,)
            for name in names:
                candidate = ROOT / spec.cwd / name
                path = candidate if candidate.is_file() else ROOT / name
                f._script_references(path.resolve(), seen)
        for name in tests:
            if ROOT / name in seen:
                readers[name].append(key)
    require(dict(readers) == {name: [key] for name, key in tests.items()},
            f"変更したテストを読む部分が二つと異なる {dict(readers)}")
    # Rust・Lean・シェルおよび台本からの別の直接参照を候補の Git オブジェクトでも確認する。
    refs = git("grep", "-l", "-e", "test_batch4_exchange", "-e", "test_extensible_exchange",
               CANDIDATE, "--", "formal", "crates", "scripts", ":!*.md").decode().splitlines()
    require(refs == [f"{CANDIDATE}:scripts/check/formal_plan.py"],
            f"比較の道具に変更したテストへの別の参照がある {refs}")
    return dict(base=CANDIDATE, head=FIXED, changedPaths=sorted(changed), readers=dict(readers),
                sources=[dict(path=name, sha256=hashlib.sha256(git("show", f"{FIXED}:{name}")).hexdigest())
                         for name in sorted(tests)], references=refs,
                diffSha256=hashlib.sha256(git("diff", "--binary", CANDIDATE, FIXED, "--")).hexdigest())


def check_diff(changed, tests):
    require(changed == tests | {FIX_RECORD}, f"候補との差分が二つのテストと修正記録ではない {sorted(changed)}")


def status_at(run, directory, command=None):
    path = regular(directory / "status.json")
    status = READ(path)
    elapsed = status["wallSeconds"]
    require(status["state"] == "finished" and type(status["exit"]) is int and status["exit"] == 0
            and status["childExit"] == 0 and type(status["childExit"]) is int
            and type(elapsed) in (float, int) and math.isfinite(elapsed) and elapsed >= 0,
            f"{directory}: 記録した終了が 0 でないか経過秒が不正")
    if command is not None:
        require(status["command"] == command, f"{directory}: 起動コマンドが違う")
    return status, dict(status=run.ref(path), log=run.ref(regular(directory / "stage.log")),
                        exit=0, wallSeconds=elapsed)


def sha_list(path):
    entries = []
    for line in regular(path).read_text().splitlines():
        m = re.fullmatch(r"([0-9a-f]{64}) [ *]formal/\.lake/build/bin/([A-Za-z]+)(\.(?:trace|hash|rsp))?", line)
        require(m is not None and m[2] in f._LEAN_EXECUTABLES, f"{path}: sha256sum の行が不正")
        entries.append((m[2] + (m[3] or ""), m[1]))
    found = f._unique(entries, lambda item: item[0], "Lean の道具の指紋")
    # 同じディレクトリにある Lake の付随ファイルと実行ファイルを区別する。
    hashes = {name: row[1] for name, row in found.items() if "." not in name}
    require(hashes.keys() == set(f._LEAN_EXECUTABLES), f"{path}: Lean の七つの道具に過不足")
    return hashes


def state_at(path, head, node):
    value = READ(regular(path))
    f._fields(value, "head node worktree python environment", "採取した状態")
    require(value["head"] == head and value["node"] == node and Path(value["worktree"]).is_absolute(),
            f"{path}: 採取した HEAD・node・作業木が違う")
    python = value["python"]
    f._fields(python, "path bytes sha256 version", "Python の指紋")
    require(Path(python["path"]).is_absolute() and f._nat(python["bytes"]) and python["bytes"] > 0
            and f._sha(python["sha256"]) and re.fullmatch(r"Python [0-9]+\.[0-9]+\.[0-9]+[^\n]*", python["version"]),
            f"{path}: Python の版または指紋が不正")
    require(value["environment"].keys() == set(ENVIRONMENT)
            and all(v is None or isinstance(v, str) for v in value["environment"].values()),
            f"{path}: 起動環境の記録が不正")
    return value


def fixed_environment(run, node):
    root = regular(run.root / "fixed-tests", True)
    require({p.name for p in root.iterdir()} == {"state-before.json", "state-after.json", "build",
                                               "tools-before.sha256", "tools-after.sha256",
                                               "tools-before.json", "tools-after.json", *FIXES},
            "直したテストの置き場に欠落または余分がある")
    states = [root / f"state-{when}.json" for when in ("before", "after")]
    before_state, after_state = [state_at(p, FIXED, node) for p in states]
    require(before_state == after_state, "F の実行前後で作業木または環境が違う")
    before, after = (root / f"tools-{when}.sha256" for when in ("before", "after"))
    hashes = sha_list(before)
    require(sha_list(after) == hashes, "別実行の前後で Lean の道具の SHA-256 が違う")
    manifests = [root / f"tools-{when}.json" for when in ("before", "after")]
    first_tools, last_tools = [f._unique(READ(regular(p)), f._artifact_path, "F の Lean の道具の目録")
                               for p in manifests]
    require(first_tools == last_tools and
            {path: ref["sha256"] for path, ref in first_tools.items()} ==
            {f"formal/.lake/build/bin/{name}": sha for name, sha in hashes.items()}
            and all(r["bytes"] > 0 for r in first_tools.values()),
            "F の Lean の道具の大きさ・パスまたは指紋が sha256sum と違う")
    _, build = status_at(run, root / "build", ["lake", "build"])
    f._check_gate("lean-build", root / "build", dict(exit=OK, artifact=dict(path="stage.log")))
    return hashes, dict(head=FIXED, node=node, state=[run.ref(path) for path in states],
                        python=before_state["python"], build=build,
                        toolLists=[run.ref(p) for p in (before, after)], toolManifests=[run.ref(p) for p in manifests],
                        toolSha256=hashes)


def raw_failures(log, classname, expected):
    blocks = re.split(r"(?m)^FAIL: (.+)$", log)
    require(not re.search(r"(?m)^ERROR:", log) and len(blocks) > 1, "初回に FAIL の副テストがないか ERROR がある")
    counts, names = Counter(), []
    for heading, body in zip(blocks[1::2], blocks[2::2]):
        m = re.fullmatch(r"(test_\w+) \(__main__\." + classname + r"(?:\.\1)?\) \(.+\)", heading)
        require(m is not None and "missing exchange field: effectiveProofSteps" in body,
                f"初回に定数の欄の欠落でない FAIL がある {heading}")
        counts[m[1]] += 1
        names.append(heading)
    require(counts == expected and len(set(names)) == len(names)
            and re.findall(r"(?m)^FAILED \(failures=(\d+)\)$", log) == [str(len(names))],
            "初回の FAIL の件数、内訳または要約が違う")
    return names


def suite_names(script, cls):
    [suite] = [n for n in ast.parse(git("show", f"{FIXED}:{script}")).body
               if isinstance(n, ast.ClassDef) and n.name == cls]
    names = [n.name for n in suite.body if isinstance(n, ast.FunctionDef) and n.name.startswith("test_")]
    require(len(names) == len(set(names)) and names, f"{script}: 固定版のテスト名が重複または空")
    return set(names)


def success_log(log, cls, tests):
    require(re.findall(r"(?m)^Ran (\d+) tests? in ", log) == [str(len(tests))]
            and re.findall(r"(?m)^OK(?: .*)?$", log) == ["OK"]
            and not re.search(r"(?m)^(?:FAIL(?:ED)?|ERROR)(?:[ :]|$)", log),
            "別実行が全テストの成功を報告していない")
    verbose = re.findall(r"(?m)^(test_\w+) \(__main__\." + cls + r"(?:\.\1)?\) \.\.\. ok$", log)
    if verbose:
        require(len(verbose) == len(tests) and set(verbose) == tests, "別実行の成功したテスト名が違う")
    else:
        require(re.findall(r"(?m)^(\.+)$", log) == ["." * len(tests)],
                "別実行で全テストの成功印を確認できない")


def fixed_part(run, path, part, unit, hashes, evidence):
    key = unit["id"]
    classname, expected = FIXES[key]
    [child] = part["commandExits"]
    command = command_for(unit)
    require(not part["rows"] and not part["proofRuns"] and part["exit"] == child["exit"] == dict(OK, code=1)
            and child["argv"] == command and child["key"] == unit["keys"][0] and child["proofExchange"] is None,
            f"{key}: 初回が固定した独立テストの失敗ではない")
    failed_log = f._file(path.parent, child["artifact"]["path"])
    failed = raw_failures(failed_log.read_text(), classname, expected)
    first_tools = {row["name"]: row["sha256"] for row in part["toolArtifacts"]
                   if row["name"] in f._LEAN_EXECUTABLES}
    require(first_tools == hashes, f"{key}: 初回と別実行の Lean の道具の SHA-256 が違う")
    [python] = [row for row in part["toolArtifacts"] if row["name"] == "python3"]
    require(python["sha256"] == evidence["python"]["sha256"]
            and part["environment"]["node"] == evidence["node"],
            f"{key}: 初回と別実行の Python の指紋または node が違う")
    directory = run.root / "fixed-tests" / key
    _, status = status_at(run, directory, command)
    tests = suite_names(command[2], classname)
    require(tests >= expected.keys(), f"{key}: 初回の失敗したテストが修正版にない")
    success_log((directory / "stage.log").read_text(), classname, tests)
    return dict(cause="missing exchange field: effectiveProofSteps", failedSubtests=failed,
                log=run.ref(failed_log), confirmed=dict(status, command=command, tests=sorted(tests), head=FIXED))


def worker_status(run, kind, ids, store_name, source="prep"):
    """run-worker の起動記録を照合する。source は計画と束の置き場（prep か配布束 pack-<機械>）。

    競合の走り直しは、本実行と同じく mpgz690edgew の配布束の計画と束で起動し、ログを race-retry に
    置いた。配布束は、計画の SHA-256 が正式な計画と同じことと、束の全ファイルが pack-<機械>.tree.json の
    目録と一致することを確かめてから受け入れる。
    """
    directory = run.root / "logs" / MPG / kind
    status, evidence = status_at(run, directory)
    if source == "prep":
        plan_path, bundle = run.plan_path, run.bundle
    else:
        require(source == f"pack-{MPG}", f"{kind}: 計画と束の置き場が不正 {source}")
        pack = run.root / source
        plan_path, bundle = pack / "execution-plan.json", pack / "bundle"
        require(f.digest(plan_path) == run.sha, f"{kind}: 配布束の計画が正式な計画と違う")
        manifest = regular(run.root / f"{source}.tree.json")
        require(tree(pack, []) == READ(manifest), f"{kind}: 配布束が目録と違う")
        evidence = dict(evidence, plan=run.ref(plan_path), packManifest=run.ref(manifest))
    args = status["command"]
    prefix = ["bash", "scripts/check-formal.sh", "run-worker"]
    require(args[:3] == prefix and len(args[3:]) % 2 == 0, f"{kind}: run-worker の記録ではない")
    opts = defaultdict(list)
    for flag, val in zip(args[3::2], args[4::2]):
        opts[flag].append(val)
    require(opts.keys() == {"--plan", "--input", "--machine", "--jobs", "--output", "--part"}
            and all(len(opts[k]) == 1 for k in opts if k != "--part")
            and opts["--jobs"] == ["1"] and opts["--machine"] == [MPG] and Counter(opts["--part"]) == dict.fromkeys(ids, 1)
            and Path(opts["--plan"][0]).parts[-2:] == (source, "execution-plan.json")
            and Path(opts["--input"][0]).parts[-2:] == (source, "bundle")
            and Path(opts["--output"][0]).parts[-len(store_name):] == store_name,
            f"{kind}: 配分、並び、出力先または部分が違う")
    require(all(Path(opts[flag][0]).is_absolute() and Path(opts[flag][0]).resolve() == expected.resolve()
                for flag, expected in {"--plan": plan_path, "--input": bundle,
                                       "--output": run.root.joinpath(*store_name)}.items()),
            f"{kind}: 計画・束・出力先がこの実行の置き場を指さない")
    return evidence


def part_record(run, path, part):
    return dict(result=run.ref(path), planSha256=part["planSha256"], head=part["environment"]["head"], exit=part["exit"],
                worker=part["environment"]["worker"], node=part["environment"]["node"],
                wallSeconds=part["wallNanos"] / 1e9, counts=part["counts"],
                memoryLimitBytes=part["environment"]["memoryLimitBytes"],
                peakRssBytes=part["environment"]["peakRssBytes"],
                toolArtifacts=part["toolArtifacts"])


def build_ids(run, ids):
    pending, seen = list(ids), set()
    while pending:
        unit = run.units[pending.pop()]
        for dep in f._build_dependencies(unit, run.units, run.plan):
            if dep not in seen:
                seen.add(dep)
                pending.append(dep)
    return seen


def race_build_comparison(run, initial, retry):
    """照合済みのビルドを一つずつ比較し、応答器のずれだけを別の判断票に結び付ける。"""
    comparisons, changes = [], []
    for identifier, retried in sorted(retry.items()):
        first = initial[identifier]
        require(all(record["worker"] == MPG and record["head"] == CANDIDATE
                    and record["planSha256"] == run.sha and record["exit"] == OK
                    for record in (first, retried)) and first["node"] == retried["node"],
                f"{identifier}: 初回と走り直しのビルドの候補・計画・機械・終了が違う")
        left, right = [{r["name"]: r["sha256"] for r in record["toolArtifacts"]}
                       for record in (first, retried)]
        require(left.keys() == right.keys(), f"{identifier}: 走り直しのビルドの道具の集合が違う")
        for name in sorted(left):
            row = dict(id=identifier, tool=name, firstSha256=left[name], raceSha256=right[name],
                       match=left[name] == right[name])
            comparisons.append(row)
            if row["match"]:
                continue
            require((identifier, name) == (RACE_ANSWERER_BUILD, RACE_ANSWERER_TOOL),
                    f"{identifier}: 走り直しで応答器以外の道具 {name} の SHA-256 が違う")
            changes.append(row)

    path = run.root / RACE_DECISION
    if not changes:
        require(not path.exists() and not path.is_symlink(), "応答器のずれがないのに判断票がある")
        return comparisons, []
    [change] = changes
    initial_ref = initial[RACE_ANSWERER_BUILD]["result"]
    retry_ref = retry[RACE_ANSWERER_BUILD]["result"]
    expected = dict(planSha256=run.sha, firstSha256=change["firstSha256"], raceSha256=change["raceSha256"],
                    cause=RACE_CAUSE)
    require(path.is_file() and not path.is_symlink(),
            f"応答器のずれの判断票 {RACE_DECISION} がない {expected}")
    decision = READ(path)
    f._fields(decision, "planSha256 firstSha256 raceSha256 cause reviewer", "応答器のずれの判断票")
    require(all(decision[field] == value for field, value in expected.items())
            and isinstance(decision["reviewer"], str) and decision["reviewer"].strip(),
            "応答器のずれの判断票に指紋・原因・判断者の欠落または差がある")
    return comparisons, [dict(change, kind="planDeviation", **{k: decision[k] for k in ("cause", "reviewer")},
                              firstBuild=initial_ref, raceBuild=retry_ref, decision=run.ref(path))]


def select(run, c3):
    from rust_evidence import direct, identity, initial_clippy

    roots = {p.name for p in run.root.glob("results-*") if p.is_dir() or p.is_symlink()}
    require(roots == {RACE_DIR, *(f"results-{machine}" for machine in NODES)},
            f"元の三機または競合の一回の出力に欠落・余分がある {sorted(roots)}")
    first, builds = [], {}
    pairs = build_pairs(run.plan, run.units, run.table)
    nodes = {}
    hashes, retry_hashes = {}, {}

    def same_machine(machine, node, tools, fingerprints):
        require(nodes.setdefault(machine, node) == node, f"{machine}: node が試行で違う")
        for name, sha in tools.items():
            require(fingerprints.setdefault((machine, name), sha) == sha,
                    f"{machine}: 試行間で {name} の SHA-256 が違う")

    for machine in NODES:
        parts, built = scan(run, run.root / f"results-{machine}", machine, set(k for m, k in pairs if m == machine))
        first.append((machine, parts))
        builds[machine] = built
    original = cover(first, set(run.table) - {FINAL}, "初回")
    for key, (machine, _) in original.items():
        require(run.table[key]["machine"] == machine, f"{key}: 配分と置き場が違う")
    rerun, race_builds = scan(run, run.root / RACE_DIR, MPG, build_ids(run, RACES))
    cover([(MPG, rerun)], RACES, "走り直し")
    race_status = worker_status(run, "race-retry", RACES, (RACE_DIR,), source=f"pack-{MPG}")
    selected, production, rows, build_rows = {}, {}, [], []
    first_mpg, race_records = {}, {}
    for machine, source in [*builds.items(), (MPG, race_builds)]:
        for key, path in source.items():
            part, node, used, _ = passed_part(run, path, machine, source.__getitem__)
            same_machine(machine, node, used, retry_hashes if source is race_builds else hashes)
            record = part_record(run, path, part)
            if source is race_builds:
                entry = next(r for r in build_rows if r["id"] == key and r["machine"] == machine)
                # 走り直しが実際に使ったビルドは初回の記録で置き換えない。
                entry["raceBuild"] = record
                race_records[key] = record
            else:
                build_rows.append(dict(id=key, machine=machine, adopted=record))
                if machine == MPG:
                    first_mpg[key] = record
    comparisons, deviations = race_build_comparison(run, first_mpg, race_records)
    race_status.update(buildToolComparisons=comparisons, planDeviations=deviations)
    fixed_sha, fixed_evidence = fixed_environment(run, nodes[MPG])
    rust_checks, cargo_root = identity(run, c3, nodes[MPG], first_mpg)
    confirmations = {key: direct(run, c3, key, cargo_root) for key in (CLIPPY, PROOF_TEST)}
    for key, (machine, initial_path) in original.items():
        locate = lambda k: builds[machine][k] if k in builds[machine] else original[k][1]
        entry = dict(id=key, machine=machine, wave=run.table[key]["wave"])
        if key in FIXES or key in RACES or key == CLIPPY:
            part, unit, node, used, refs = failure(run, initial_path, machine, locate)
            same_machine(machine, node, used, hashes)
            initial_used = used
            entry["firstFailure"] = part_record(run, initial_path, part)
            if key == CLIPPY:
                result = initial_clippy(run, initial_path, part, unit)
                entry.update(evidence=result, adopted=confirmations[key], kind="fixed-clippy")
                rows.append(entry)
                continue
            if key in FIXES:
                result = fixed_part(run, initial_path, part, unit, fixed_sha, fixed_evidence)
                entry.update(evidence=result, adopted=result["confirmed"], kind="fixed-test")
                rows.append(entry)
                continue
            independent(run.units, key)
            entry.update(evidence=race_failure(initial_path, part, unit, run.plan["config"], refs, run.surface),
                         kind="rss-race-retry")
            adopted_path = rerun[key]
            locate = race_builds.__getitem__
        else:
            adopted_path = initial_path
            entry["kind"] = "first"
        part, node, used, bins = passed_part(run, adopted_path, machine, locate)
        same_machine(machine, node, used, retry_hashes if key in RACES else hashes)
        if key in RACES:
            require(initial_used.keys() == used.keys(), f"{key}: 初回と走り直しの道具の集合が違う")
            changed = {name: (initial_used[name], sha) for name, sha in used.items() if initial_used[name] != sha}
            approved = {d["tool"]: (d["firstSha256"], d["raceSha256"]) for d in deviations if d["tool"] in used}
            require(changed == approved, f"{key}: 走り直しの道具の差がビルドと判断票に一致しない")
            entry["evidence"]["buildToolDeviations"] = sorted(changed)
        entry["adopted"] = part_record(run, adopted_path, part)
        if key == PROOF_TEST:
            entry["referenceRun"] = confirmations[key]
        selected[key] = adopted_path
        production[key] = bins
        rows.append(entry)
    return selected, builds, production, dict(
        planSha256=run.sha, candidate=CANDIDATE, fixedHead=FIXED, namedFinalPending=FINAL,
        parts=sorted(rows, key=lambda r: r["id"]), builds=build_rows, raceRun=race_status,
        fixedTests=fixed_evidence, rustChecks=rust_checks)


def stage(run, output, selected, builds):
    """named-final の依存と S10 が読む mpgz690edgew の部分だけを別の置き場へ写す。"""
    final = run.units[FINAL]
    deps = set(final["dependsOn"])
    require(deps <= selected.keys(), f"named-final の依存に成功した計画上の部分がない {sorted(deps - selected.keys())}")
    store = output / "named-store"
    for key in sorted(deps):
        shutil.copytree(selected[key].parent, store / key)
    for key in sorted(build_ids(run, [FINAL])):
        shutil.copytree(builds[MPG][key].parent, store / "machines" / MPG / key)
    s10 = output / f"s10-{MPG}"
    s10.mkdir()
    for key, path in selected.items():
        if (run.table[key]["machine"] == MPG
                and run.units[key]["stage"] in {"surface-all", "budget-whole-inner"}):
            if key in deps:
                # S10 と named-final の作業用コピーだけでファイルを共有する。元の結果は共有しない。
                shutil.copytree(store / key, s10 / key, copy_function=os.link)
            else:
                shutil.copytree(path.parent, s10 / key)


def prepare(run, c3):
    from counts import summarize
    from rust_evidence import inspect_plan

    evidence = decisions(run)
    diff = fix_scope(run)
    rust_diff = inspect_plan(run, c3, set(diff["readers"]))
    selected, builds, bins, adoption = select(run, c3)
    summary = summarize(run, selected, bins)
    output = run.root / "partial-result"
    require(not output.exists() and not output.is_symlink(), f"{output}: 上書きしない")
    output.mkdir()
    stage(run, output, selected, builds)
    adoption.update(materials=evidence, fixedDiff=diff, rustDiff=rust_diff, bundleArtifacts=run.plan["artifacts"])
    write(output / "adoption-before-named.json", adoption)
    for name, value in summary.items():
        write(output / f"{name}.json", value)
    print(f"計画上の部分 {len(selected)}、別実行 {len(FIXES) + 1}、named-final 未実行")


def named(run):
    from counts import named_counts

    output = run.root / "partial-result"
    store = output / "named-store"
    end = output / "adoption.json"
    require(not end.exists() and not end.is_symlink(), "採用表は上書きしない")
    record = READ(output / "adoption-before-named.json")
    require(record["planSha256"] == run.sha and record["namedFinalPending"] == FINAL,
            "先に作った採用表が別の計画を指す")
    unit = run.units[FINAL]
    built_ids = build_ids(run, [FINAL])
    parts, builds = scan(run, store, MPG, built_ids)
    require(parts.keys() == {FINAL, *unit["dependsOn"]}, "named-final の置き場に依存の欠落または余分")
    expected = {row["id"]: row["adopted"]["result"] for row in record["parts"] if row["id"] in unit["dependsOn"]}
    for key in unit["dependsOn"]:
        ref = expected[key]
        f._artifact(run.root, ref)
        require(run.ref(parts[key]) == dict(ref, path=run.ref(parts[key])["path"]),
                f"named-final が使う部分の指紋が違う {key}")
    for row in record["builds"]:
        if row["machine"] == MPG and row["id"] in built_ids:
            ref = row["adopted"]["result"]
            f._artifact(run.root, ref)
            here = run.ref(builds[row["id"]])
            require(here == dict(ref, path=here["path"]), f"named-final のビルドの指紋が違う {row['id']}")
    path = parts[FINAL]
    part, _, _, _ = passed_part(run, path, MPG, lambda k: builds[k] if k in builds else parts[k])
    observed = named_counts(run, path, part)
    status = worker_status(run, "named-final-partial", {FINAL}, ("partial-result", "named-store"))
    record.pop("namedFinalPending")
    record["parts"].append(dict(id=FINAL, machine=MPG, wave="final", kind="named-final",
                                adopted=part_record(run, path, part), evidence=dict(status, counts=observed)))
    record["parts"].sort(key=lambda r: r["id"])
    require(Counter(r["id"] for r in record["parts"]) == dict.fromkeys(run.table, 1),
            "最終の採用表に部分の欠落・重複・計画外がある")
    write(end, record)
    print(f"{len(record['parts'])} 非ビルド部分の採用表、named-final {observed}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("prepare", "named", "controls"))
    parser.add_argument("run_root", type=Path)
    parser.add_argument("--c3", help="prepare に渡す、Rust のテストを直した完全なコミット ID")
    args = parser.parse_args()
    if (args.c3 is not None) != (args.action == "prepare"):
        parser.error("prepare にだけ --c3 が必要")
    require(__debug__, "Python の assert を無効にせずに実行する")
    run = open_run(args.run_root.resolve(strict=True))
    if args.action == "controls":
        from counts import controls
        controls(run)
    elif args.action == "prepare":
        prepare(run, args.c3)
    else:
        named(run)
    return 0


if __name__ == "__main__":
    sys.modules["close"] = sys.modules[__name__]
    try:
        sys.exit(main())
    except (AssertionError, KeyError, OSError, TypeError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"V10.09 部分の照合を停止: {error}")
