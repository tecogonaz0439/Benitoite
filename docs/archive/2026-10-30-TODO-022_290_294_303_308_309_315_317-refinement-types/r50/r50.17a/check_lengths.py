"""R50.16b の長さの二入力を Lean の未変換入口とバッチ入口で再検査する。"""
import argparse
from collections import Counter
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import sys

R50 = Path(__file__).resolve().parents[1]
SPEC = spec_from_file_location("r50_16b_compare", R50 / "r50.16b" / "compare.py")
comparison = module_from_spec(SPEC)
SPEC.loader.exec_module(comparison)
shared = comparison.shared

sys.path.insert(0, str(shared.REPO / "scripts/check"))
import formal_plan as plan

PATHS = {
    "list-literal-length": [0, 0, 1, 0],
    "bytes-element-boundaries": [0, 0, 1, 0, 0, 19],
}


def measure(operation, argument):
    return dict(measure=dict(operation=operation, argument=argument))


def list_length(*elements):
    return measure("listLength", dict(listValue=dict(elements=list(elements))))


def integer(value):
    return dict(integer=dict(value=value))


def sources(directory):
    directory.mkdir()
    for name in PATHS:
        (directory / f"{name}.bnt").write_text(comparison.CONTROLS[name], encoding="utf-8")
    shared.write(directory / "cases.json", [dict(name=name, accepted=True) for name in PATHS])


def check(args):
    args.directory.mkdir()
    shared.BIN = args.lean_bin
    observed = shared.read(args.export / "rust-observed.json")
    assert [(row["name"], row["accepted"]) for row in observed] == [(name, True) for name in PATHS]
    config = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, timeoutSeconds=plan._TIMEOUTS,
                  proofSteps=dict(value=comparison.PROOF_STEPS),
                  proofExchange=dict(maxRounds=2, proofMultiplier=10))
    bytes_length = measure("bytesLength", comparison.var(0))
    lengths = {"list-literal-length": list_length(comparison.var(1), comparison.var(0)),
               "bytes-element-boundaries": bytes_length}
    bridge = comparison.relation("eq", bytes_length, list_length(integer(0), integer(255)))
    for name, path in PATHS.items():
        directory = args.directory / name
        directory.mkdir()
        files = shared.documents(args.export, directory, name, name)
        assert comparison.check_acceptance(files, directory, name, args.solver) == "matched", name
        query = directory / "queries-1" / "queries.json"
        answer = directory / "answers.json"
        data = shared.read(query)
        rows = data["queryRows"]
        goal = comparison.relation("eq", lengths[name], integer(2))
        assert len(rows) == 6 and all(row["path"] == path and row["index"] == 0
                                      and row["goal"] == goal for row in rows)
        if name == "bytes-element-boundaries":
            assert all(bridge in row["premises"] for row in rows)
        responses = shared.read(answer)["responses"]
        assert Counter(row["status"] for row in responses) == Counter(proved=6)
        assert all(row["certificate"] is not None and
                   0 < row["usedOperations"] == len(row["actions"]) <= comparison.PROOF_STEPS
                   for row in responses)
        original = [dict(basis=data["basis"], rounds=[dict(round=1, queries=query, responses=answer)])]
        children = []
        runs, _, report, reason = plan._proof_cycle(
            directory / "batch", dict(group="refinements", input=name),
            [files[role] for role in ("corpus", "builtins", "stdlib")], config,
            args.lean_bin / "surfaceCheckAll", args.solver, children, batch=True, original=original)
        assert reason is None, (name, reason)
        assert report["counts"]["matched"] > 0 and report["counts"]["mismatched"] == 0, report
        assert sum(run["assessment"]["used"] for run in runs) > 0, runs
        assert all(run["assessment"]["rejectedCertificates"] == 0 for run in runs), runs
        print(f"{name}: proved={len(responses)}; "
              f"usedOperations={[row['usedOperations'] for row in responses]}", flush=True)
        print(f"{name}: batch={report['counts']}; exit={children[-1]['exit']['code']}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("sources").add_argument("directory", type=Path)
    check_mode = modes.add_parser("compare")
    for name in ("export", "directory", "solver", "lean_bin"):
        check_mode.add_argument(name, type=lambda value: Path(value).resolve())
    args = parser.parse_args()
    if args.mode == "sources":
        sources(args.directory)
    else:
        check(args)


if __name__ == "__main__":
    main()
