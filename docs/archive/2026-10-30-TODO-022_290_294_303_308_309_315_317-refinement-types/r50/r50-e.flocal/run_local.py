"""群 E の F-LOCAL。固定入力を読み、10 分で試行束を打ち切る。"""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import shutil
import subprocess
import sys
from time import monotonic, sleep

import child_timing

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
R50 = HERE.parent
FORMAL = ROOT / "formal"
BIN = FORMAL / ".lake/build/bin"
TARGET = ROOT / "target"
OUTPUT = TARGET / "r50-e-flocal"
D = TARGET / "desugar-diff/r50-e-flocal"
C = TARGET / "coverage-diff/r50-e-flocal"
I = TARGET / "interval-diff/r50-e-flocal"
CARGO = Path(os.environ["CARGO_TARGET_DIR"])
SOLVER = CARGO / "debug/examples/answer_proof_queries"
CLI = CARGO / "debug/benitoite"
FIXED = json.loads((HERE / "inputs.json").read_bytes())
sys.path[:0] = [str(ROOT / "scripts/check"), str(FORMAL / "tests")]
import formal_plan as plan

CONFIG = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=FIXED["proofSteps"]),
              timeoutSeconds=plan._TIMEOUTS,
              proofExchange=dict(maxRounds=2, proofMultiplier=FIXED["proofMultiplier"]))
ROLES = ("corpus", "builtins", "stdlib")
DEADLINE = 0
METRICS = None
TIMEOUT = False


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def files(paths):
    inventory = set()
    for path in map(Path, paths):
        if path.is_file():
            inventory.add(path)
        elif path.is_dir():
            inventory.update(child for child in path.rglob("*") if child.is_file())
    return inventory


def bytes_of(paths):
    return sum(path.stat().st_size for path in files(paths))


def timing(row):
    with METRICS.open("a", encoding="utf-8") as stream:
        stream.write(json.dumps(row, ensure_ascii=False) + "\n")


def run(label, argv, *, inputs=(), outputs=(), cwd=ROOT, env=None, timeout=60):
    global TIMEOUT
    remaining = DEADLINE - monotonic()
    if remaining <= 0:
        raise TimeoutError("束の 600 秒に到達")
    log = OUTPUT / f"{label}.log"
    input_bytes = bytes_of(inputs)
    started = monotonic()
    code = None
    rss = None
    with log.open("wb") as stream:
        with subprocess.Popen(list(map(str, argv)), cwd=cwd, env=env,
                              stdout=stream, stderr=subprocess.STDOUT, start_new_session=True) as child:
            limit = min(started + timeout, DEADLINE)
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    child.returncode = os.waitstatus_to_exitcode(status)
                    code = child.returncode
                    rss = usage.ru_maxrss
                    break
                if monotonic() >= limit:
                    os.killpg(child.pid, signal.SIGKILL)
                    _, status, _ = os.wait4(child.pid, 0)
                    child.returncode = os.waitstatus_to_exitcode(status)
                    TIMEOUT |= DEADLINE <= started + timeout
                    break
                sleep(0.01)
    elapsed = monotonic() - started
    timing(dict(name=label, seconds=round(elapsed, 3), inputBytes=input_bytes,
                outputBytes=bytes_of(outputs), logBytes=log.stat().st_size,
                peakRssBytes=rss, code=code, timedOut=code is None))
    print(f"{label}: {code}, {elapsed:.3f}s", flush=True)
    return code


def export(label, name, destination, ignored=False):
    destination.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, BENITOITE_DESUGAR_DIFF_DIR=str(destination))
    return run(label, ["cargo", "test", "--offline", "-p", "benitoite", "--features",
                       "formal-exchange", "--test", "desugar_export", name, "--", "--exact", "--nocapture",
                       *(["--ignored"] if ignored else [])], outputs=[destination], env=env, timeout=90)


def documents(stem):
    return [D / f"{stem}-{role}.json" for role in ROLES]


def proof_instrumentation(case):
    def execute(directory, key, argv, timeout, children, *, phase=None, round_=None, cwd=None, env=None):
        label = f"{case}-{directory.name}-{len(children):02d}-{phase}"
        log = directory / f"command-{len(children):04d}.log"
        started = monotonic()
        inputs = [Path(arg) for arg in argv[1:] if str(arg).startswith(str(TARGET)) and Path(arg).is_file()]
        for path in list(inputs):
            if path.name.endswith(".json") and "-answers-" in path.name:
                for basis in plan._read(path)["runs"]:
                    for entry in basis["rounds"]:
                        inputs.extend(path.parent / entry[role]["path"] for role in ("queries", "responses"))
        if phase == "answer":
            outputs = [Path(argv[-1])]
        else:
            outputs = [Path(arg) for i, arg in enumerate(argv) if i > 0
                       and (str(argv[i - 1]) in ("--write-queries", "--write-certificates")
                            or Path(arg).name.startswith("report-"))]
        code = run(label, argv, inputs=inputs, outputs=outputs, cwd=cwd or ROOT, env=env, timeout=timeout)
        log.write_bytes((OUTPUT / f"{label}.log").read_bytes())
        status = dict(code=code if code is None or code >= 0 else None,
                      signal=-code if code is not None and code < 0 else None, timedOut=code is None)
        children.append(dict(key=key, argv=list(map(str, argv)), exit=status,
                             wallNanos=int((monotonic() - started) * 1e9), artifact=plan._reference(directory, log),
                             proofExchange=None if phase is None else dict(round=round_, phase=phase)))
        return status
    return execute


def proof_case(number, spec):
    files_ = documents(spec["stem"])
    key = dict(group=spec["group"], input=spec["name"])
    dest = D / f"proof-{number:02d}"
    dest.mkdir()
    started = monotonic()
    docs, indexes = plan._exchange_inputs(files_, CONFIG)
    original = plan._execute
    try:
        plan._execute = proof_instrumentation(f"proof-{number:02d}")
        result = plan._surface_part(dest, docs, indexes, [key], CONFIG)
    finally:
        plan._execute = original
    write(dest / "report.json", result)
    timing(dict(name=f"proof-{number:02d}-cycle", seconds=round(monotonic() - started, 3),
                inputBytes=bytes_of(files_), outputBytes=bytes_of([dest])))
    row, = result["inputs"]
    print(f"{key['input']}: {row['original']} / {row['batch']}", flush=True)


def rust_resources():
    paths = [json.loads(line) for line in (OUTPUT / "build-lib.json").read_text().splitlines()]
    executable, = [row["executable"] for row in paths if row.get("executable") and
                   row["target"]["kind"] == ["lib"] and row["target"]["name"] == "benitoite"]
    res = D / "resource-trace"
    res.mkdir(exist_ok=True)
    env = dict(os.environ, BENITOITE_RESOURCE_TRACE_DIR=str(res))
    run("resource-file-export", [executable, "resource_trace_file_", "--nocapture"],
        outputs=[res], env=env)
    run("resource-http-export", [executable,
        "runtime::io::http::tests::exchange_respond_twice_and_releasing_checks_precede_socket_access",
        "--exact", "--nocapture"], outputs=[res / "http-exchange.json"], env=env)
    run("resource-with-contrast", [executable, "with_failed_writer_reports_release_failure_unless_explicitly_closed",
                                   "--nocapture"], env=env)
    report = res / "report.json"
    run("resource-compare", [sys.executable, "-B", FORMAL / "tests/test_resource_trace.py",
        "--traces", res, "--report", report, "--",
        "lean", "-M", "12288", "--run", "tests/resource_trace.lean"],
        cwd=FORMAL, inputs=[res], outputs=[report])


def bundle_one():
    if len(sys.argv) > 2:
        capture_standard(OUTPUT / "first/export-standard.log")
    else:
        first_exports()
    bundle_one_remaining()


def first_exports():
    export("export-named", "named::export_named_calls_smoke", D)
    export("export-connection", "export_connection_examples", D / "connection-examples")
    export("export-property", "named::export_generated_record_property", D)
    export("export-manifest", "export_interval_manifest", D)
    export("export-standard", "exchange::export_standard_bodies", D / "standard", ignored=True)
    capture_standard(OUTPUT / "export-standard.log")


def capture_standard(log):
    capture, = re.findall(r"(?m)^standard-bodies output: (target/standard-bodies/export-\d+)$",
                          log.read_text())
    source = ROOT / capture
    destination = D / "standard"
    destination.mkdir(exist_ok=True)
    for file in source.iterdir():
        shutil.copyfile(file, destination / file.name)
    write(OUTPUT / "standard-capture-path.json", dict(prepared=capture))


def bundle_one_remaining():
    rust_resources()
    std_docs = [D / "standard" / f"standard-bodies-{role}.json" for role in ("input", "builtins", "operators")]
    for number in range(1, 9):
        run(f"standard-{number}", ["lean", "-M", "12288", "--run", "tests/StandardBundleCertificates.lean",
            "check", number, *std_docs], cwd=FORMAL, inputs=std_docs)
    for number, spec in enumerate(FIXED["proofCycle"]):
        try:
            proof_case(number, spec)
        except (ValueError, OSError) as error:
            print(f"{spec['name']}: {error}", flush=True)
    fixtures = [
        ("proof-independent", FORMAL / "tests/test_proof_recheck.py", [BIN / "surfaceCheck"]),
        ("proof-record-projection", FORMAL / "tests/test_record_projection.py", [BIN / "surfaceCheck", SOLVER]),
        ("proof-c17-entries", R50 / "r50-l.11/check_entries.py", [BIN / "surfaceCheck", BIN / "surfaceCheckAll", SOLVER]),
    ]
    for name, script, args in fixtures:
        run(name, [sys.executable, "-B", script, *args], inputs=[script], timeout=100)
    run("proof-search-steps", ["lean", "-M", "12288", "tests/CertificateScan.lean"], cwd=FORMAL,
        inputs=[FORMAL / "tests/CertificateScan.lean"])
    for stem in ("named-calls", "connection-examples/connection"):
        label = Path(stem).name
        corpus = documents(stem)
        for tool in ("desugarDiff", "builtinCheck", "coverageProgramDiff"):
            dest = C / f"{label}-{tool}.json"
            inputs = corpus if tool != "coverageProgramDiff" else [D / f"{stem}-coverage.json", corpus[1]]
            run(f"{label}-{tool}", [BIN / tool, *inputs, dest], inputs=inputs, outputs=[dest])
    coverage = FORMAL / "tests/named-exchange/coverage.json"
    run("coverageDiff-independent", [BIN / "coverageDiff", coverage, C / "coverage.json"],
        inputs=[coverage], outputs=[C / "coverage.json"])


def bundle_one_extra():
    if not (OUTPUT / "standard-1.log").read_bytes():
        std_docs = [D / "standard" / f"standard-bodies-{role}.json"
                    for role in ("input", "builtins", "operators")]
        run("standard-1-retry", ["lean", "-M", "12288", "--run", "tests/StandardBundleCertificates.lean",
            "check", 1, *std_docs], cwd=FORMAL, inputs=std_docs, timeout=120)
    c17 = R50 / "r50-l.11/check_entries.py"
    code = (
        "import runpy,sys; from pathlib import Path; "
        "scope=runpy.run_path(sys.argv[1]); "
        "scope['proof_chain'](*(Path(p) for p in sys.argv[2:]))"
    )
    directory = D / "c17-changed"
    directory.mkdir()
    run("proof-c17-changed", [sys.executable, "-B", "-c", code, c17, BIN / "surfaceCheck",
        BIN / "surfaceCheckAll", SOLVER, directory], inputs=[c17], outputs=[directory])
    result = D / "resource-trace" / "report-extra.json"
    resource = D / "resource-trace"
    run("resource-compare-reader", [sys.executable, "-B", FORMAL / "tests/test_resource_trace.py",
        "--traces", resource, "--report", result, "--",
        "lean", "-M", "12288", "--run", "tests/resource_trace.lean"],
        cwd=FORMAL, inputs=[resource], outputs=[result])


def bundle_one_measure_fixtures():
    fixtures = [
        ("proof-independent-metered", FORMAL / "tests/test_proof_recheck.py", [BIN / "surfaceCheck"]),
        ("proof-record-projection-metered", FORMAL / "tests/test_record_projection.py",
         [BIN / "surfaceCheck", SOLVER]),
        ("proof-c17-entries-metered", R50 / "r50-l.11/check_entries.py",
         [BIN / "surfaceCheck", BIN / "surfaceCheckAll", SOLVER]),
    ]
    results = [run(name, [sys.executable, "-B", script, *args], inputs=[script], timeout=100)
               for name, script, args in fixtures]
    resource = D / "resource-trace"
    traces = [resource / f"{case}.json" for case in ("file-reader", "file-writer", "http-exchange")]
    result = resource / "report-metered.json"
    results.append(run("resource-compare-metered", [sys.executable, "-B", FORMAL / "tests/test_resource_trace.py",
        "--traces", resource, "--report", result, "--",
        "lean", "-M", "12288", "--run", "tests/resource_trace.lean"],
        cwd=FORMAL, inputs=traces, outputs=[result]))
    assert results == [0, 0, 0, 0]


def main():
    global DEADLINE, METRICS
    bundle = sys.argv[1]
    assert bundle in ("1", "2", "1-extra", "1-meters", "2-extra", "2-vm")
    assert subprocess.check_output(["git", "log", "-1", "--format=%H"], cwd=ROOT,
                                   text=True).strip() == FIXED["head"]
    for directory in (D, C, I, OUTPUT / "tmp"):
        directory.mkdir(parents=True, exist_ok=True)
    os.environ["TMPDIR"] = str(OUTPUT / "tmp")
    measuring = OUTPUT / "measurement-python"
    measuring.mkdir(exist_ok=True)
    shutil.copyfile(HERE / "child_timing.py", measuring / "sitecustomize.py")
    os.environ["PYTHONPATH"] = str(measuring)
    os.environ["FLOCAL_CHILD_TIMING"] = str(OUTPUT / f"bundle-{bundle}-children.jsonl")
    METRICS = OUTPUT / f"bundle-{bundle}-timing.jsonl"
    assert not METRICS.exists()
    started = monotonic()
    DEADLINE = started + 600 - (float(sys.argv[2]) if len(sys.argv) > 2 else 0)
    try:
        if bundle in ("2", "2-extra", "2-vm"):
            from bundle_two import interval_vm, run_bundle, vm_check
            {"2": run_bundle, "2-extra": interval_vm, "2-vm": vm_check}[bundle](sys.modules[__name__])
        else:
            {"1": bundle_one, "1-extra": bundle_one_extra, "1-meters": bundle_one_measure_fixtures}[bundle]()
    except TimeoutError as error:
        print(error, flush=True)
        return 124
    finally:
        timing(dict(name=f"bundle-{bundle}", seconds=round(monotonic() - started, 3),
                    timedOut=TIMEOUT or monotonic() >= DEADLINE))
    return int(TIMEOUT)


if __name__ == "__main__":
    sys.exit(main())
