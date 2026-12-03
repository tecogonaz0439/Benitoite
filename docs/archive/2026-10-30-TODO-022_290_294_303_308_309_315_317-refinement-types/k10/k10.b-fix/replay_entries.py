#!/usr/bin/env python3
"""採取台帳が指した入力だけを再出力し、二つの表層入口の報告を保存する。"""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "k10.14"))
from summarize import acceptance_rows, acceptances, batch_entry_for, entry_evidence


DOCS = ("corpus.json", "builtins.json", "stdlib.json")
REPO = Path(__file__).resolve().parents[4]
ENTRY_CASES = Path("crates/benitoite/tests/desugar_export/entry-acceptance")
LEGACY_LOOKUP_FAILURE = "not enough values to unpack (expected 1, got 0)"
PENDING_EXIT = 3


def read(path):
    return json.loads(path.read_bytes())


def lines(paths):
    for path in paths:
        with path.open(encoding="utf-8") as stream:
            for line in stream:
                yield json.loads(line)


def digest(path):
    h = sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def write(path, value):
    pending = path.with_name("." + path.name + ".new")
    pending.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pending.replace(path)


def pair(row):
    return row["group"], row["key"]


def selected_bodies(row):
    bodies = {b["owner"]: b for b in row["bodies"]}
    owners = set()
    for body in bodies.values():
        for relation in body["relations"]:
            if relation["status"] in ("missing", "unconfirmed"):
                raise ValueError(f"{pair(row)}: {relation['status']}")
            if relation["status"] == "awaitingLeanEntry":
                subjects = relation["entryBodies"] if body.get("constant") else [body["owner"]]
                if not subjects:
                    raise ValueError(f"{pair(row)}: pending constant without an entry")
                owners.update(subjects)
    return [dict(owner=bodies[n]["name"], declaration=bodies[n]["span"], formalName=f"fn:{n}")
            for n in sorted(owners)]


def entry_rejections(source_repo):
    registered = set()
    negatives = {}
    for document in ("cases.json", "controls.json"):
        for case in read(source_repo / ENTRY_CASES / document):
            key = case["key"]
            k = key["group"], key["input"]
            if k[0] != "entry-acceptance" or key["kind"] != "program" or key["name"] is not None:
                raise ValueError(f"unexpected entry-acceptance key: {key}")
            if k in registered:
                raise ValueError(f"duplicate entry-acceptance key: {key}")
            registered.add(k)
            if case["comparison"] == "expectedRejection":
                rust, lean = case["rust"], case["lean"]
                counterpart = lean["counterpart"]
                if rust["status"] != "rejected" or lean["status"] != "rejected" or not counterpart:
                    raise ValueError(f"invalid expected rejection: {key}")
                # 対応ソースは Lean の負例を作る材料であり、Rust が拒否する入力ではない。
                negatives[k] = [
                    dict(case=k[1], code=rust["code"], reason=lean["reason"], path=lean["path"])]
            elif case["comparison"] != "matched":
                raise ValueError(f"unknown entry-acceptance expectation: {key}")
    return negatives


def prepare(args):
    exclusions = [tuple(k) for k in args.exclude_expected_rejection or []]
    negatives = entry_rejections(args.source_repo) if exclusions else {}
    if len(set(exclusions)) != len(exclusions) or set(exclusions) - negatives.keys():
        raise ValueError("duplicate or unregistered expected-rejection exclusion")
    waiting = {}
    for row in lines(args.ledger):
        if row["status"] == "unconfirmed":
            raise ValueError(f"{row['key']}: input not confirmed")
        if row["status"] == "checked":
            if row["exceptions"]:
                raise ValueError(f"{pair(row)}: unmatched relations")
            bodies = selected_bodies(row)
            if bodies:
                k = pair(row)
                if k in waiting:
                    raise ValueError(f"duplicate ledger key: {k}")
                waiting[k] = dict(sourceSha256=row["sha256"], exchangeSha256=row["exchangeSha256"],
                                  bodies=bodies)
    args.output.mkdir()
    (args.output / "sources").mkdir()
    jobs = []
    excluded = []
    for request in lines(args.requests):
        k = pair(request)
        if k in waiting:
            input_info = waiting.pop(k)
            source = Path(request["path"])
            number = f"{len(jobs):04d}"
            path = source.relative_to(args.source_repo) if source.is_relative_to(args.source_repo) else None
            if k in exclusions:
                if path != ENTRY_CASES / f"{k[1]}.bnt":
                    raise ValueError(f"expected rejection request refers to another source: {k}")
                excluded.append(dict(input_info, group=k[0], key=k[1], path=path.as_posix(),
                                     classification="expectedRejection", expectations=negatives[k]))
                continue
            # 比較 fixture の依存設定は後の試験で変える。採取時の project を別に保存する。
            frozen = request["key"] == "tests/fixtures/method-proof-steps/method-proof-steps-project"
            if path is None or frozen:
                origin = "bundle"
                path = Path("sources") / number
                if request["form"] == "project":
                    shutil.copytree(source, args.output / path)
                else:
                    path = path.with_suffix(".bnt")
                    shutil.copyfile(source, args.output / path)
            else:
                origin = "repository"
            jobs.append(dict(input_info, id=number, group=k[0], key=k[1],
                             path=path.as_posix(), origin=origin, form=request["form"],
                             requireMain=request["requireMain"]))
    if {pair(row) for row in excluded} != set(exclusions):
        raise ValueError("expected-rejection exclusion did not match a pending input")
    if waiting or not jobs:
        raise ValueError(f"missing requests for {len(waiting)} pending inputs")
    write(args.output / "plan.json", jobs)
    write(args.output / "excluded.json", excluded)
    print(f"{len(jobs)} inputs, {len(excluded)} expected rejections excluded")


def file_under(root, rel):
    path = (root / rel).resolve(strict=True)
    if not path.is_relative_to(root.resolve()):
        raise ValueError(f"path outside the declared root: {rel}")
    return path


def run_child(directory, name, argv, seconds, request=None):
    started = time.monotonic()
    with (directory / (name + ".stdout")).open("xb") as out, \
         (directory / (name + ".stderr")).open("xb") as err:
        proc = subprocess.Popen(argv, cwd=REPO, stdout=out, stderr=err,
                                stdin=subprocess.PIPE if request is not None else subprocess.DEVNULL,
                                start_new_session=True)
        expired = False
        try:
            proc.communicate(request, timeout=seconds)
        except subprocess.TimeoutExpired:
            expired = True
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                # 子が制限の境目で終了しても、制限内に終端を読めなかった事実を残す。
                pass
            proc.communicate()
    status = dict(argv=[str(a) for a in argv], code=proc.returncode,
                  timedOut=expired, seconds=time.monotonic() - started)
    write(directory / (name + ".exit.json"), status)
    return status


def completed(status):
    return status["code"] == 0 and status["timedOut"] is False


def reference(root, path):
    return dict(path=path.relative_to(root).as_posix(), sha256=digest(path))


def evidence(root, directory, job):
    path = directory / "surface/proof-report.json"
    summary = read(path)
    prepared = directory / "surface/input-0000/exchange"
    prepared_sha = [digest(prepared / doc) for doc in DOCS]
    corpus = read(prepared / DOCS[0])
    pair = dict(group=job["group"], input=job["key"])
    if not job["bodies"]:
        raise ValueError(f"no planned bodies: {pair}")
    rows = []
    hashes = {}

    def proof_run(entry):
        runs = [r for r in summary["proofRuns"] if r["entry"] == entry and r["key"] == pair]
        if len(runs) != 1:
            raise ValueError(f"expected one proof run: {pair} {entry}")
        run, = runs
        return run

    program = proof_run(dict(mode="program", target=None, variant="original"))
    header = reference(root, path)
    prepared_ref = dict(path=(prepared / DOCS[0]).relative_to(root).as_posix(), sha256=prepared_sha[0])
    for body in job["bodies"]:
        entry = batch_entry_for(corpus, pair, body["formalName"])
        batch = proof_run(entry)
        reports = dict(summary=header, preparedCorpus=prepared_ref)
        for label, run in (("program", program), ("batch", batch)):
            report = file_under(path.parent, run["final"]["path"])
            if report not in hashes:
                hashes[report] = reference(root, report)
            if hashes[report]["sha256"] != run["final"]["sha256"]:
                raise ValueError(f"final {label} report SHA-256 differs: {pair}")
            reports[label] = hashes[report]
        rows.append(dict(body, group=job["group"], key=job["key"],
                         sourceSha256=job["sourceSha256"], exchangeSha256=job["exchangeSha256"],
                         preparedExchangeSha256=prepared_sha, reports=reports,
                         entry="surfaceCheck+surfaceCheckAll"))
    return rows


def verify_inventory(directory, job):
    if not completed(read(directory / "rust.exit.json")):
        raise ValueError("inventory failed or did not finish")
    raw = read(directory / "rust.stdout")
    actual = directory / "exchange"
    if (raw["status"] != "checked" or pair(raw) != pair(job)
        or raw["sha256"] != job["sourceSha256"]
        or [digest(actual / doc) for doc in DOCS] != job["exchangeSha256"]
        or raw["exchangeSha256"] != job["exchangeSha256"]):
        raise ValueError("the source or the three exported documents differ from the ledger")


def cli_required(job):
    return job["requireMain"] and job["form"] in ("file", "project")


def saved_evidence(root, directory, job):
    verify_inventory(directory, job)
    if cli_required(job):
        report = read(directory / "cli.stdout")
        if (not completed(read(directory / "cli.exit.json"))
            or report["rust"]["status"] != "accepted" or report["lean"]["status"] != "accepted"):
            raise ValueError("failed, stopped or outside at the CLI entry point")
    if not completed(read(directory / "surface.exit.json")):
        raise ValueError("failed, stopped or outside at the surface entry point")
    return evidence(root, directory, job)


def replayable(status):
    # 旧台本が最後の本体の検索だけで止まった試行は、原報告から照合し直す。
    # 起動・書き出し・比較の失敗は、この経路では受理しない。
    return status["ok"] or status["reason"] == LEGACY_LOOKUP_FAILURE


def run_case(args, job, stamp):
    home = args.output / job["id"]
    home.mkdir(exist_ok=True)
    runs = sorted(home.glob("attempt-*"))
    if runs:
        previous = runs[-1] / "status.json"
        if previous.exists():
            status = read(previous)
            if status["stamp"] != stamp:
                raise ValueError(f"{home.name}: saved run used different input or tools")
            if replayable(status):
                rows = saved_evidence(runs[-1], runs[-1], job)
                acceptance_rows(runs[-1], rows)
                return dict(status, ok=True)
            if not args.retry_failed:
                return status
    directory = home / f"attempt-{len(runs):04d}"
    directory.mkdir()
    status = dict(stamp=stamp, attempt=directory.name, ok=False)
    try:
        source = file_under(REPO if job["origin"] == "repository" else args.plan.parent, job["path"])
        actual_dir = directory / "exchange"
        req = dict(group=job["group"], key=job["key"], path=str(source), form=job["form"],
                   requireMain=job["requireMain"], verifyWriter=True, exchangeDir=str(actual_dir))
        run_child(directory, "rust", [args.inventory], args.rust_limit,
                  (json.dumps(req) + "\n").encode())
        verify_inventory(directory, job)
        if cli_required(job):
            run_child(directory, "cli", [args.cli, "formal-check", source, "--lean-bin",
                                        args.lean], args.entry_limit)
        run_child(directory, "surface", [sys.executable, "-B",
                            REPO / "scripts/check/formal_plan.py", "_surface", actual_dir,
                            directory / "surface", ""], args.entry_limit)
        rows = saved_evidence(directory, directory, job)
        acceptance_rows(directory, rows)
        write(directory / "acceptance.json", rows)
        status["ok"] = True
    except (OSError, ValueError, KeyError, TypeError) as error:
        status["reason"] = str(error)
    write(directory / "status.json", status)
    return status


def collect(args, plan):
    rows = []
    waiting = []
    fingerprint = digest(args.plan)
    common_stamp = None
    for job in plan:
        home = args.output / job["id"]
        runs = sorted(home.glob("attempt-*"))
        status = None
        for run in runs:
            path = run / "status.json"
            status = read(path) if path.is_file() else None
            if status is not None:
                stamp = status["stamp"]
                if stamp["plan"] != fingerprint:
                    raise ValueError(f"{pair(job)} {run.name}: saved run from another plan")
                if common_stamp is None:
                    common_stamp = stamp
                elif stamp != common_stamp:
                    raise ValueError(f"{pair(job)} {run.name}: saved run used different tools")
        if status is not None:
            if replayable(status):
                rows.extend(saved_evidence(args.output, runs[-1], job))
            else:
                waiting.append(dict(id=job["id"], reason=status["reason"]))
        else:
            waiting.append(dict(id=job["id"], reason="no finished run"))
    result = args.output / "acceptance.json"
    acceptance_rows(args.output, rows)
    write(result, rows)
    write(args.output / "pending.json", waiting)
    print(f"{len(plan) - len(waiting)}/{len(plan)} inputs, {len(rows)} accepted bodies")
    return PENDING_EXIT if waiting else 0


def apply_evidence(args):
    accepted = acceptances(args.acceptance)
    waiting = moved = 0
    with args.output.open("x", encoding="utf-8") as out:
        for row in lines(args.ledger):
            if row["status"] == "unconfirmed":
                raise ValueError(f"{row['key']}: input not confirmed")
            if row["status"] == "checked":
                if row["exceptions"]:
                    raise ValueError(f"{pair(row)}: unmatched relations")
                owners = {b["owner"]: b for b in row["bodies"]}
                for body in owners.values():
                    for relation in body["relations"]:
                        if relation["status"] in ("missing", "unconfirmed"):
                            raise ValueError(f"{pair(row)}: {relation['status']}")
                        if relation["status"] == "awaitingLeanEntry":
                            subjects = relation["entryBodies"] if body.get("constant") else [body["owner"]]
                            found = entry_evidence(row, owners, subjects, accepted)
                            if found is None:
                                waiting += 1
                            else:
                                relation.update(status="notRebuiltLeanAccepted", leanEvidence=found)
                                moved += 1
            print(json.dumps(row, ensure_ascii=False), file=out)
    print(f"accepted relations: {moved}, waiting relations: {waiting}")
    return PENDING_EXIT if waiting else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("prepare")
    for key in ("ledger", "requests"):
        make.add_argument("--" + key, type=Path, nargs="+", required=True)
    make.add_argument("--source-repo", type=Path, required=True)
    make.add_argument("--output", type=Path, required=True)
    make.add_argument("--exclude-expected-rejection", action="append", nargs=2,
                      metavar=("GROUP", "INPUT"))
    update = commands.add_parser("apply")
    update.add_argument("--ledger", type=Path, nargs="+", required=True)
    update.add_argument("--acceptance", type=Path, required=True)
    update.add_argument("--output", type=Path, required=True)
    for command in ("run", "collect"):
        run = commands.add_parser(command)
        run.add_argument("plan", type=Path)
        run.add_argument("output", type=Path)
        if command == "run":
            for key in ("inventory", "cli", "lean", "solver"):
                run.add_argument("--" + key, type=Path, required=True)
            run.add_argument("--jobs", type=int, default=1)
            run.add_argument("--first", type=int, default=0)
            run.add_argument("--last", type=int)
            run.add_argument("--rust-limit", type=int, default=120)
            run.add_argument("--entry-limit", type=int, default=600)
            run.add_argument("--retry-failed", action="store_true")
    args = parser.parse_args()
    if args.command == "prepare":
        prepare(args)
        return 0
    if args.command == "apply":
        return apply_evidence(args)
    args.plan = args.plan.resolve(strict=True)
    args.output = args.output.resolve()
    plan = read(args.plan)
    if not plan or [job["id"] for job in plan] != [f"{i:04d}" for i in range(len(plan))]:
        raise ValueError("invalid job IDs")
    if args.command == "run":
        if min(args.jobs, args.rust_limit, args.entry_limit) < 1:
            raise ValueError("jobs and limits must be positive")
        last = len(plan) if args.last is None else args.last
        if not 0 <= args.first < last <= len(plan):
            raise ValueError("invalid half-open input range")
        args.output.mkdir(exist_ok=True)
        tools = {}
        for key in ("inventory", "cli", "lean", "solver"):
            path = getattr(args, key).resolve(strict=True)
            setattr(args, key, path)
            tools[key] = digest(path)
        if args.lean != (REPO / "formal/.lake/build/bin/surfaceCheck").resolve(strict=True):
            raise ValueError("the single and batch readers must use the same Lean build")
        target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
        if args.solver != (target / "formal-exchange/debug/examples/answer_proof_queries").resolve(strict=True):
            raise ValueError("solver differs from the one used by _surface")
        stamp = dict(plan=digest(args.plan), tools=tools,
                     batch=digest(args.lean.with_name("surfaceCheckAll")),
                     reader=digest(REPO / "scripts/check/formal_plan.py"))
        selection = plan[args.first:last]
        with ThreadPoolExecutor(max_workers=args.jobs) as workers:
            for job, status in zip(selection, workers.map(lambda job: run_case(args, job, stamp), selection)):
                print(job["id"], "accepted" if status["ok"] else status["reason"], flush=True)
    return collect(args, plan)


if __name__ == "__main__":
    raise SystemExit(main())
