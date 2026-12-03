"""R50.17 の小束を、旧入口と新しい単機・分割実行で照合する。"""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as plan


BASE = "83c1d864a5258451e63ce126e6e9685b9ef6cce8"
CASES = {"at-open-io": ("fn:43",), "list-map-length": ("fn:43",)}
FILES = ("named-programs-corpus.json", "named-programs-builtins.json", "named-programs-stdlib.json")
BIN = ROOT / "formal/.lake/build/bin"


def version(command, *, cwd=ROOT):
    return subprocess.check_output(command, cwd=cwd, text=True).strip()


def prepare(source_dirs, directory):
    cfg = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, cargoFeatures=["formal-exchange"],
               leanArgs=["-M", "12288"], seed=0, proofSteps=dict(value=100000, source="Rust default"),
               proofExchange=dict(maxRounds=2, proofMultiplier=10, source="C15"), timeoutSeconds=plan._TIMEOUTS)
    bundle = directory / "bundle"
    bundle.mkdir()
    documents = []
    for name, root in source_dirs.items():
        files = [root / name / file for file in FILES]
        docs, indexes = plan._exchange_inputs(files, cfg)
        assert list(indexes[0]) == [("golden", name)]
        documents.append(docs)
    for index, file in enumerate(FILES):
        header = {k: v for k, v in documents[0][index].items() if k not in ("inputs", "annotations")}
        for docs in documents:
            assert header == {k: v for k, v in docs[index].items() if k not in ("inputs", "annotations")}
        if index == 0:
            header["annotations"] = {"tailMatch": [0, 0]}
        plan._write(bundle / file, dict(header, inputs=[docs[index]["inputs"][0] for docs in documents]))

    lean_version = version(["lean", "--version"], cwd=ROOT / "formal")
    lean_toolchain = ROOT / "formal/lean-toolchain"
    tools = [
        dict(name="lean-toolchain", version=lean_toolchain.read_text().strip(), sha256=plan.digest(lean_toolchain)),
        dict(name="lean", version=lean_version, sha256=plan.digest(BIN / "surfaceCheck")),
        *[dict(name=name, version=lean_version, sha256=plan.digest(BIN / name))
          for name in ("surfaceCheck", "surfaceCheckAll")],
        dict(name="answer_proof_queries", version=version(["rustc", "--version"]),
             sha256=plan.digest(plan._solver_path())),
    ]
    paths = version(["git", "diff", "--name-only", "HEAD"]).splitlines()
    diff = subprocess.check_output(["git", "diff", "--binary", "HEAD"], cwd=ROOT)
    common = dict(version=1, profile="local", base=BASE, head=version(["git", "rev-parse", "HEAD"]),
                  source=dict(changedPaths=paths, diffSha256=hashlib.sha256(diff).hexdigest(), untracked=[]),
                  tools=tools, config=cfg, artifacts=[plan._reference(bundle, bundle / file) for file in FILES])
    keys = [dict(group="golden", input=name) for name in source_dirs]
    row_keys = [[dict(key, kind="program", name=None),
                 *(dict(key, kind="definition", name=n) for n in CASES[key["input"]])]
                for key in keys]

    def unit(number, first, last, dependencies=()):
        return dict(id=f"surface-all-{number:04d}", stage="surface-all", first=first, last=last,
                    keys=keys[first:last], rowKeys=sum(row_keys[first:last], []),
                    expected=[], dependsOn=list(dependencies))

    plan._write(directory / "single.json", dict(common, units=[unit(0, 0, len(keys))]))
    plan._write(directory / "split.json", dict(common, artifacts=[], units=[
        unit(0, 0, 1), unit(1, 1, 2, ("surface-all-0000",))]))
    return bundle


def run_old(source_dirs, directory):
    rows = []
    for index, (name, root) in enumerate(source_dirs.items()):
        files = [root / name / file for file in FILES]
        original, batch = [directory / f"old-{index}-{kind}.json" for kind in ("original", "batch")]
        args = [[BIN / "surfaceCheck", *files, "golden", name, original],
                [BIN / "surfaceCheckAll", *files, batch]]
        exits = [subprocess.run([*cmd, "--proof-steps", "100000"], cwd=ROOT, check=False,
                                capture_output=True, timeout=60).returncode for cmd in args]
        assert exits == [0, 0], (name, exits)
        rows.append((name, plan._read(original)["result"]))
        for row in plan._read(batch)["outcomes"]:
            rows.append((row["group"], row["input"], row["kind"], row["definition"], row["check"]))
    return rows


def run_new(directory, bundle, mode, parts):
    rows, exits = [], []
    prepared, attempts, merged = (directory / f"{mode}-{name}" for name in ("prepared", "attempts", "merged"))
    plan_path = prepared / "execution-plan.json"
    subprocess.run(["bash", "scripts/check-formal.sh", "prepare", "--plan", directory / f"{mode}.json",
                    "--output", prepared], cwd=ROOT, check=True, timeout=30)
    assert [plan.digest(bundle / file) for file in FILES] == [
        plan.digest(prepared / "bundle" / file) for file in FILES]
    attempts.mkdir()
    def run_part(part, output):
        return subprocess.run(["bash", "scripts/check-formal.sh", "run", "--plan", plan_path,
                               "--part", part, "--input", prepared / "bundle", "--output", output],
                              cwd=ROOT, check=False, timeout=180)

    if parts == 2:
        blocked = attempts / "blocked" / "part.json"
        result = run_part("surface-all-0001", blocked.parent)
        assert result.returncode == 1
        rejected = plan._read(blocked)
        assert rejected["counts"]["notReached"] == 2 and rejected["commandExits"] == []
    for i in range(parts):
        part = f"surface-all-{i:04d}"
        output = attempts / part
        run_part(part, output).check_returncode()
        result = plan._read(output / "part.json")
        exits.extend(child["exit"]["code"] for child in result["commandExits"])
        for row in result["rows"]:
            key = row["key"]
            assert row["comparison"] == "matched" and row["lean"]["status"] == "accepted"
            if key["kind"] == "program":
                rows.append((key["input"], {"ok": True}))
            else:
                rows.append((key["group"], key["input"], key["kind"], key["name"], row["batch"]["check"]))
    assert exits == [0, 0, 0, 0], exits
    if parts == 2:
        selections = []
        for number in range(parts):
            identifier = f"surface-all-{number:04d}"
            selected = plan._reference(attempts, attempts / identifier / "part.json")
            history = []
            rerun = None
            if number == 1:
                prior = plan._reference(attempts, blocked)
                history.append(dict(prior, outcome="notReached", cause="先行部分が未実行",
                                    fix="先行部分を実行", rerunOf=None, record="results.md"))
                rerun = prior["sha256"]
            history.append(dict(selected, outcome="passed", cause=None, fix=None,
                                rerunOf=rerun, record="results.md"))
            selections.append(dict(id=identifier, resultPath=selected["path"],
                                   sha256=selected["sha256"], attempts=history))
        judgment = dict(date="2026-11-24", reviewer="local fixture", base=BASE, relatedChanges=[],
                        rationale="小束の再試行の対照", reused=[])
        plan._write(attempts / "results.json", dict(parts=selections, judgment=judgment))
    subprocess.run(["bash", "scripts/check-formal.sh", "merge", "--plan", plan_path,
                    "--input", prepared / "bundle", "--results", attempts, "--output", merged],
                   cwd=ROOT, check=True, timeout=30)
    subprocess.run(["bash", "scripts/check-formal.sh", "verify", "--plan", plan_path, "--output", merged],
                   cwd=ROOT, check=True, timeout=30)
    assert plan._read(merged / "results.json")["counts"]["matched"] == 4
    if parts == 2:
        assert plan._read(merged / "blocked/dependencies.json") == plan._read(blocked.parent / "dependencies.json")
        print("part dependency: 2 notReached; dependency checked before retry; raw failure retained")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("at-entry-16b", "at-entry-16c", "output"):
        parser.add_argument(name, type=Path)
    args = vars(parser.parse_args())
    source_dirs = {"at-open-io": args["at-entry-16c"].resolve(),
                   "list-map-length": args["at-entry-16b"].resolve()}
    directory = args["output"].resolve()
    directory.mkdir()
    bundle = prepare(source_dirs, directory)
    old = run_old(source_dirs, directory)
    single = run_new(directory, bundle, "single", 1)
    split = run_new(directory, bundle, "split", 2)
    assert old == single == split and len(old) == 4
    print("local: old = single = split; 2 input keys, 4 result rows, 4 exit codes each")


if __name__ == "__main__":
    main()
