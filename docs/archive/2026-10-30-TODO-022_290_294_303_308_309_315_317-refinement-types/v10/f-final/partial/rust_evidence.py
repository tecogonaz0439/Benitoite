"""C3 の Rust の差分、直接実行、三実行ファイルの指紋を照合する。"""

from collections import Counter
import hashlib
from pathlib import Path
import re

from close import (CANDIDATE, CHANGE, CLIPPY, FIXED, MPG, OK, PROOF_TEST, READ, ROOT, command_for, f,
                   git, regular, require, state_at, status_at)

SOURCE = "crates/benitoite/tests/desugar_export/proof_queries.rs"
EXAMPLE = "crates/benitoite/examples/answer_proof_queries.rs"
CYCLE = "crates/benitoite/src/cli/formal_check/cycle.rs"
WRITER = "crates/benitoite/tests/desugar_export.rs"
CHANGE_PATH = CHANGE.relative_to(ROOT).as_posix() + "/"
PARTIAL = CHANGE_PATH + "v10/f-final/partial/"
RECORDS = {CHANGE_PATH + name for name in ("README.md", "v10/v10.09/fix-clippy.md",
                                           "v10/v10.09/fix-constant-steps.md",
                                           "reviews/RV-V10.09-partial.md",
                                           "reviews/RV-V10.09-partial-handling.md")}
PARTIAL_FILES = {PARTIAL + name for name in ("README.md", "close.py", "counts.py", "rust_evidence.py",
                                             "selftest.py", "capture_state.py", "collect.sh")}
COMMIT_ENV = "BENITOITE_BUILD_COMMIT"
MARKER = "\n#[cfg(test)]\nmod tests {\n"
LINT_LINES = ((1809,), (1832,), (1833,), (1838,), (1842,), (1857, 1858),
              (1868, 1870), (1873,), (1906,), (1907,), (1920,), (1924,))
TOOLS = {
    "answer_proof_queries": ("formal-exchange/debug/examples/answer_proof_queries", "formal-exchange"),
    "benitoite": ("formal-cli/debug/benitoite", "formal-cli"),
    "product-cli": ("release/benitoite", ""),
}
BUILD = {
    "answer_proof_queries": ("build-answerer", ["--features", "formal-exchange", "--example", "answer_proof_queries"]),
    "benitoite": ("build-exchange-cli", ["--features", "formal-exchange", "--bin", "benitoite"]),
    "product-cli": ("build-product-cli", ["--bin", "benitoite"]),
}


def files_between(base, head):
    raw = git("diff", "--no-renames", "--name-only", "-z", base, head, "--")
    return set(raw.decode().split("\0")[:-1])


def check_changed(changed, python_files):
    source = {SOURCE, *python_files}

    require(source <= changed and changed <= source | RECORDS | PARTIAL_FILES,
            f"C3: 二つの Python、Rust のテスト、改造の記録以外の差分 {sorted(changed)}")


def validate_source(before, after):
    old, sep, old_tests = before.partition(MARKER)
    new, sep2, new_tests = after.partition(MARKER)
    require(sep and sep2 and old == new and MARKER not in old_tests and MARKER not in new_tests,
            "C3: #[cfg(test)] mod tests の外が変わった")
    expect = re.compile(r'\.expect(_err)?\("([^"\\\n]+)"\)')
    previous = Counter(m[0] for m in expect.finditer(old_tests))
    added = Counter(m[0] for m in expect.finditer(new_tests)) - previous
    require(sum(added.values()) == len(LINT_LINES) and
            len(re.findall(r"\.unwrap(?:_err)?\(\)", old_tests)) == len(LINT_LINES),
            "C3: unwrap/unwrap_err からの変更が 12 箇所ではない")

    def restore(m):
        if not added[m[0]]:
            return m[0]
        require(re.fullmatch(r"[A-Za-z][A-Za-z0-9 ,'-]*", m[2]) is not None and len(m[2].split()) >= 2,
                "C3: expect に短い英語の理由がない")
        added[m[0]] -= 1
        return f".unwrap{m[1] or ''}()"

    # 文字列を一つのトークンとして扱い、メソッドチェーンの折り返しだけで差が出ないようにする。
    token = re.compile(r'"(?:\\.|[^"\\])*"|\w+|[^\s]')
    restored = expect.sub(restore, new_tests)
    require(token.findall(restored) == token.findall(old_tests),
            "C3: テストの expect 以外のコードまたは期待が変わった")


def inspect_plan(run, head, python_files):
    require(f._sha(head, 40) and head not in {CANDIDATE, FIXED}, "C3 の完全なコミット ID を指定する")
    git("merge-base", "--is-ancestor", FIXED, head)
    changed = files_between(CANDIDATE, head)
    check_changed(changed, python_files)
    require(not (files_between(FIXED, head) & python_files), "C3: F の Python テストを再び変えた")
    original, revised = [git("show", f"{rev}:{SOURCE}") for rev in (CANDIDATE, head)]
    validate_source(original.decode(), revised.decode())

    # 直接読み込むモジュールを Cargo の対象と突き合わせる。道具として呼ぶ部分はソースの読取りと分ける。
    hooks = git("grep", "-l", "-e", "proof_queries.rs", "-e", "mod proof_queries;",
                CANDIDATE, "--", "*.rs").decode().splitlines()
    require(set(hooks) == {f"{CANDIDATE}:{name}" for name in (EXAMPLE, CYCLE)},
            "proof_queries.rs の Rust の読取り元が二つと異なる")
    require(b'#[cfg(all(feature = "formal-exchange", not(test)))]' in git("show", f"{CANDIDATE}:crates/benitoite/src/lib.rs")
            and b'#[path = "desugar_export/exchange.rs"]' in git("show", f"{CANDIDATE}:{WRITER}"),
            "交換付き lib または writer の入口が想定と異なる")
    compile_parts, consumers = {}, {}
    for key, unit in run.units.items():
        spec = f._gate_commands().get(unit["stage"])
        if spec is not None and spec.argv[0] == "cargo":
            target = spec.argv
            if "--features" in target and ("--example" in target or "--all-targets" in target
                                            or "--bin" in target or "--test" in target):
                compile_parts[key] = command_for(unit)
        tools = f._unit_tools(unit["stage"]) & {"answer_proof_queries", "benitoite"}
        if tools:
            consumers[key] = sorted(tools)
    require({CLIPPY, PROOF_TEST, "proof-rust-build-0000", "build-cli-0000", "formal-check-test-0000"}
            <= compile_parts.keys(), "C3: Rust をビルドする計画の入口が欠けている")
    export_log = run.bundle / "export-logs/exits.json"
    inventory = {r["path"]: r for r in run.plan["artifacts"]}
    f._artifact(run.bundle, inventory["export-logs/exits.json"])
    f._verify_export_commands(run.plan["config"], export_log)
    exports = {r["key"]["input"]: r["argv"] for r in READ(export_log)
               if r["argv"][:2] == ["cargo", "test"] and "--features" in r["argv"] and "--test" in r["argv"]}
    require({"desugar-export", "desugar-export-programs"} <= exports.keys(),
            "C3: writer の準備時の起動が欠けている")
    return dict(base=CANDIDATE, head=head, changedPaths=sorted(changed), source=SOURCE,
                sourceSha256={rev: hashlib.sha256(data).hexdigest()
                              for rev, data in zip((CANDIDATE, head), (original, revised))},
                diffSha256=hashlib.sha256(git("diff", "--no-renames", "--binary", CANDIDATE, head, "--")).hexdigest(),
                rustSourceReaders=hooks, rustBuildParts=compile_parts, executableConsumers=consumers,
                preparationBuilds=exports, preparationCommands=run.ref(export_log),
                writer=dict(source=WRITER, directSourceReader=False, formalExchangeLibrary=True))


def manifest(path):
    rows = f._unique(READ(regular(path)), f._artifact_path, "Rust の道具の指紋")
    require(rows.keys() == {r[0] for r in TOOLS.values()}, f"{path}: Rust の三つの実行ファイルの過不足")
    return {name: rows[rel] for name, (rel, _) in TOOLS.items()}


def with_cargo_root(status, cargo, relative, commit):
    argv = status["command"]
    prefix = (["env", "-u", COMMIT_ENV] if commit is None else ["env", f"{COMMIT_ENV}={commit}"])
    prefix.append("CARGO_INCREMENTAL=0")
    n = len(prefix)
    require(len(argv) > n and argv[:n] == prefix and argv[n].startswith("CARGO_TARGET_DIR=")
            and argv[n + 1:] == cargo, "Rust の Cargo 引数または埋め込みコミットが違う")
    destination = Path(argv[n].split("=", 1)[1])
    require(destination.is_absolute() and ".." not in destination.parts and
            (not relative or destination.name == relative), "Rust の Cargo 出力先が違う")
    return destination.parent if relative else destination


def log_text(path):
    return re.sub(r"\x1b\[[0-9;]*m", "", path.read_text(encoding="utf-8"))


def build_status(run, directory, name, commit):
    label, tail = BUILD[name]
    relative = TOOLS[name][1]
    cargo = ["cargo", "build", *([] if relative else ["--release"]), "--locked", "-p", "benitoite", *tail]
    status, evidence = status_at(run, directory / label)
    root = with_cargo_root(status, cargo, relative, commit)
    require(re.search(r"(?m)^\s*Finished .*profile", log_text(directory / label / "stage.log")),
            f"{label}: Cargo の成功の報告がない")
    return root, dict(evidence, command=status["command"])


def identity(run, c3, node, initial_builds):
    root = regular(run.root / "rust-checks", True)
    observed, states, cargo_roots, evidence = {}, [], set(), {}
    for label, head in (("candidate", CANDIDATE), ("c3", c3)):
        directory = regular(root / label, True)
        before, after = [directory / f"state-{when}.json" for when in ("before", "after")]
        for path in (before, after):
            value = state_at(path, head, node)
            env = value["environment"]
            require(env[COMMIT_ENV] is None and env["CARGO_INCREMENTAL"] == "0" and Path(env["CARGO_TARGET_DIR"]).is_absolute(),
                    f"{path}: Rust の起動環境が違う")
            cargo_roots.add(Path(env["CARGO_TARGET_DIR"]))
            states.append({k: v for k, v in value.items() if k != "head"})
        groups = {}
        for mode, commit in (("raw", None), ("pinned", CANDIDATE)):
            location = regular(directory / mode, True)
            tool_list = location / "executables.json"
            observed[label, mode] = manifest(tool_list)
            builds = {}
            for name in TOOLS:
                cargo_root, builds[name] = build_status(run, location, name, commit)
                cargo_roots.add(cargo_root)
            groups[mode] = dict(buildCommit=commit, manifest=run.ref(tool_list), builds=builds,
                                executables=observed[label, mode])
        evidence[label] = dict(head=head, node=node, state=[run.ref(p) for p in (before, after)], modes=groups)
    require(all(value == states[0] for value in states) and len(cargo_roots) == 1,
            "C と C3 のビルドで作業木・環境または Cargo 出力先が違う")
    require(observed["candidate", "pinned"] == observed["c3", "pinned"],
            "同じ埋め込みコミットの C と C3 で Rust 実行ファイルの SHA-256 または大きさが違う")
    c = observed["candidate", "raw"]
    anchors = {}
    # 初回に実際に使った道具は照合済みの初回ビルドと計画から引く。作り直した道具で置き換えない。
    for name, identifier in (("answer_proof_queries", "proof-rust-build-0000"), ("benitoite", "build-cli-0000")):
        build = initial_builds[identifier]
        [actual] = [r["sha256"] for r in build["toolArtifacts"] if r["name"] == name]
        require(actual == run.tools[name]["sha256"],
                f"{name}: 初回のビルドの指紋が計画と違う")
        matches = c[name]["sha256"] == actual
        if name != "answer_proof_queries":
            require(matches, f"{name}: C の通常ビルドの指紋が計画または mpgz690edgew のビルドの記録と違う")
        anchors[name] = dict(plan=run.tools[name], workerSha256=actual, initialBuild=build["result"],
                             candidateRaw=c[name], candidateRawMatchesInitial=matches)
    startup = run.root / "cli.tree.json"
    if startup.exists() or startup.is_symlink():
        initial = manifest(startup)
        require(initial["answer_proof_queries"]["sha256"] == anchors["answer_proof_queries"]["workerSha256"],
                "起動時の応答器の指紋が初回のビルドの記録と違う")
        require(initial["benitoite"] == c["benitoite"], "C の通常ビルドの交換の CLI の指紋が起動時の記録と違う")
        # 通常の CLI（最適化したビルド）は全比較のどの部分も使わない。空の出力先から作り直すと起動時の
        # 記録（増分の出力先で作ったもの）と一致しないことが実機で分かったので、止めずに両方の値を残す。
        # C と C3 の同一性は、同じ環境で作った pinned 同士の完全一致で別に確かめている。
        anchors["product-cli"] = dict(startup=initial["product-cli"], candidateRaw=c["product-cli"],
                                      candidateRawMatchesStartup=initial["product-cli"] == c["product-cli"])
    return dict(sides=evidence, identityBuildCommit=CANDIDATE, toolAnchors=anchors,
                startupManifest=run.ref(startup) if startup.is_file() else None), next(iter(cargo_roots))


def direct(run, c3, key, cargo_root):
    directory = run.root / "rust-checks/c3" / key
    status, evidence = status_at(run, directory)
    require(with_cargo_root(status, command_for(run.units[key]), "formal-exchange", None) == cargo_root,
            f"{key}: 直接実行の Cargo 出力先がビルドと違う")
    if key == PROOF_TEST:
        f._check_gate("proof-rust-test", directory, dict(exit=OK, artifact=dict(path="stage.log")))
    else:
        log = log_text(directory / "stage.log")
        require(re.search(r"(?m)^\s*Finished .*profile", log), f"{key}: clippy の成功の報告がない")
    return dict(evidence, command=status["command"], head=c3, worker=MPG)


def initial_clippy(run, path, part, unit):
    [child] = part["commandExits"]
    require(not part["rows"] and not part["proofRuns"] and part["exit"] == child["exit"] == dict(OK, code=101)
            and child["argv"] == command_for(unit) and child["key"] == unit["keys"][0]
            and child["proofExchange"] is None, "clippy の初回の起動または終了が違う")
    stage = path.parent / "stage-failure.json"
    require(READ(stage) == {"reason": "unexpected command exit 101"}, "clippy の失敗の要約が違う")
    log = f._file(path.parent, child["artifact"]["path"])
    raw = log_text(log)
    errors = re.split(r"(?m)^error(?:\[[^\n\]]+\])?: ", raw)[1:]
    found = {}
    for error in errors:
        head = error.splitlines()[0]
        if re.fullmatch(r"could not compile .+ due to 12 previous errors(?:;.*)?", head):
            continue
        lint = re.match(r"used `(unwrap(?:_err)?)\(\)`", head)
        src = re.search(r"(?m)^\s*--> .*tests/desugar_export/proof_queries\.rs:(\d+):\d+\s*$", error)
        require(lint is not None and src is not None, f"clippy に別の失敗がある {head}")
        line = int(src[1])
        require(line not in found, f"clippy の診断の位置が重複 {line}")
        found[line] = lint[1]
    require(len(found) == len(LINT_LINES) and all(len(set(lines) & found.keys()) == 1 for lines in LINT_LINES),
            "clippy の初回に指定の 12 診断がない")
    require({line for line, kind in found.items() if kind == "unwrap_err"} ==
            ({1873} | (set(LINT_LINES[5]) & found.keys())), "clippy の unwrap_err の位置が違う")
    return dict(cause="clippy::unwrap_used", diagnostics=found, log=run.ref(log), stageFailure=run.ref(stage))
