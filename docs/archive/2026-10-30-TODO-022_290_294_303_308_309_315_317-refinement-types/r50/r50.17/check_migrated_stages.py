"""公開の部分入口で、指定した局所の段と三 manifest を確かめる。"""

import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
from time import monotonic

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as plan


def output(argv, cwd=ROOT):
    return subprocess.check_output(argv, cwd=cwd, text=True).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("stages", nargs="+")
    args = parser.parse_args()
    root = args.output.resolve()
    root.mkdir()
    bundle = args.bundle.resolve()
    known = plan._gate_commands()
    units, names = [], set()
    for stage in args.stages:
        key = plan._gate_key(stage)
        stage_tools = plan._command_tools(stage, known[stage])
        names.update(stage_tools)
        dependencies = plan._needs_reports(stage)
        dependencies |= {producer for producer in plan._BUILD_OUTPUTS
                         if producer != stage and plan._build_name(producer) in stage_tools}
        if stage in plan._BUILD_OUTPUTS and stage.startswith("build-") and stage != "build-cli":
            dependencies.add("lean-build")
        units.append(dict(id=f"{stage}-0000", stage=stage, first=0, last=1, keys=[key],
                          rowKeys=[], expected=[], dependsOn=[u["id"] for u in units if u["stage"] in dependencies]))
    lean_toolchain = ROOT / "formal/lean-toolchain"
    lean_version = output(["lean", "--version"], cwd=lean_toolchain.parent)
    tools = [dict(name="lean-toolchain", version=lean_toolchain.read_text().strip(),
                  sha256=plan.digest(lean_toolchain))]
    for name in sorted(names | {"lean"}):
        executable = plan._tool_file(name)
        tools.append(dict(name=name, version=lean_version, sha256=plan.digest(executable)))
    diff = subprocess.check_output(["git", "diff", "--binary", "HEAD"], cwd=ROOT)
    doc = dict(version=1, profile="local", base="258ce7569b688d6e2ad41a97672c650fe9242289",
               head=output(["git", "rev-parse", "HEAD"]), tools=tools,
               source=dict(changedPaths=output(["git", "diff", "--name-only", "HEAD"]).splitlines(),
                           diffSha256=hashlib.sha256(diff).hexdigest(), untracked=[]),
               config=dict(exchangeVersions=plan._DOCUMENT_VERSIONS, cargoFeatures=["formal-exchange"],
                           leanArgs=["-M", "12288"], seed=0,
                           proofSteps=dict(value=100000, source="Rust default"),
                           proofExchange=dict(maxRounds=2, proofMultiplier=10, source="C15"),
                           timeoutSeconds=plan._TIMEOUTS),
               artifacts=[plan._reference(bundle, p) for p in sorted(bundle.rglob("*")) if p.is_file()],
               units=units)
    command = ["bash", "scripts/check-formal.sh"]
    draft = root / "draft.json"
    plan._write(draft, doc)
    # PLAN locates its immutable source bundle beside itself.
    shutil.copytree(bundle, root / "bundle")
    prepared = root / "prepared"
    subprocess.run([*command, "prepare", "--plan", draft, "--output", prepared], cwd=ROOT,
                   timeout=60, check=True)
    frozen = prepared / "execution-plan.json"
    attempts = root / "attempts"
    attempts.mkdir()
    failed = []
    for unit in units:
        identifier = unit["id"]
        started = monotonic()
        result = subprocess.run([*command, "run", "--plan", frozen, "--input", prepared / "bundle",
                                 "--part", identifier, "--output", attempts / identifier],
                                cwd=ROOT, timeout=1195, check=False)
        print(f"{identifier}: exit {result.returncode}; {monotonic()-started:.3f}s", flush=True)
        if result.returncode:
            failed.append(identifier)
    if failed:
        print(f"failed: {', '.join(failed)}", flush=True)
        return 1
    merged = root / "merged"
    subprocess.run([*command, "merge", "--plan", frozen, "--input", prepared / "bundle",
                    "--results", attempts, "--output", merged], cwd=ROOT, timeout=180, check=True)
    subprocess.run([*command, "verify", "--plan", frozen, "--output", merged],
                   cwd=ROOT, timeout=180, check=True)
    assert {p.name for p in (merged / "manifests").iterdir()} == {"desugar.json", "coverage.json", "interval.json"}
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
