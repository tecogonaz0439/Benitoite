"""C17 の両入口、C2 の対象の照合、C16 の失敗伝播の対照。"""

from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(REPO / "formal/tests"))
from certificate_scan_inputs import (
    GROUP, escape, finish, fn, header, last, local, nonneg, pos, row, tag,
    unit_expr, var, write_inputs,
)
from test_proof_recheck import artifact, read, write

ADDITIONAL = [0, 0, 1, 0, 1, 0, 0, 20]
RETURN = [0, 0, 1, 0, 1, 0, 0, 1, 0, 0]
LEGACY = [0, 0, 1, 0, 20]
BUDGET = ["--proof-multiplier", "10", "--proof-steps", "6000"]


def invoke(exe, args, expected):
    process = subprocess.run([exe, *args], text=True, capture_output=True, timeout=60)
    assert process.returncode == expected, (expected, process.returncode, process.stderr, process.stdout)
    return process


def documents(root, names):
    root.mkdir()
    write_inputs(root)
    paths = [root / f"{name}.json" for name in ("corpus", "builtins", "stdlib")]
    corpus, builtins, stdlib = map(read, paths)
    # with の内側は非末尾なので return の注釈の型が残る。match の補正は
    # 関数末尾の部分型の義務を腕の中へ移し、照合値が加わって前提の添字も変わる。
    file = tag("opaqueApp", name="File.Reader", args=[], ix={"fixed": "top"})
    h = header(["file", "x"], [file, pos], nonneg)
    h["eff"] = [tag("name", value="State", ix={"fixed": "top"})]
    body = last(tag("withE", o="File.Reader", bound=local(1), body=finish(pos, local(1))))
    arm = tag("mk", alts=[dict(pat="wild", slots=[])], guard=None, body=body)
    term = last(tag("matchE", ret=pos, scrutinee=unit_expr, arms=[arm]))
    changed = row("changed", [fn("probe (fn:0)", h, term, escape(var(0)))])
    excluded = row("excluded", [])
    excluded["excluded"] = ["noMainFile"]
    for item in (changed, excluded):
        identity = dict(group=GROUP, name=item["name"])
        corpus["inputs"].append(item)
        builtins["inputs"].append(dict(
            **identity, primitives=[], effects=["State"] if item is changed else [], dataDecls=[]))
        stdlib["inputs"].append(dict(**identity, functions=[], impls=[], standardRefs=[]))
    corpus["annotations"] = dict(tailMatch=[1, 1] if "changed" in names else [0, 0])
    for path, doc in zip(paths, (corpus, builtins, stdlib)):
        items = {entry["name"]: entry for entry in doc["inputs"]}
        doc["inputs"] = [items[name] for name in names]
        write(path, doc)
    return paths


def batch(exe, docs, folder, expected, options=()):
    folder.mkdir()
    report = folder / "report.json"
    invoke(exe, [*docs, report, *options], expected)
    return read(report)


def keys(report, names, states):
    assert report["version"] == 2
    assert report["inputKeys"] == [dict(group=GROUP, input=name) for name in names]
    actual = report["inputOutcomes"]
    assert [(r["group"], r["input"], r["status"]) for r in actual] == [
        (GROUP, name, status) for name, status in zip(names, states)
    ]
    assert all(bool(r["reasons"]) == (r["status"] != "checked") for r in actual)


def split_and_reader(surface, surface_all, tmp):
    names = ["multi", "auto", "changed"]
    docs = documents(tmp / "whole-input", names)
    step = ["--proof-steps", "6000"]
    whole = batch(surface_all, docs, tmp / "whole", 1, step)
    keys(whole, names, ["checked"] * 3)
    first_docs = documents(tmp / "first-input", ["multi"])
    second_docs = documents(tmp / "second-input", ["auto", "changed"])
    first = batch(surface_all, first_docs, tmp / "first", 1, step)
    second = batch(surface_all, second_docs, tmp / "second", 1, step)
    for field in ("inputKeys", "inputOutcomes", "outcomes"):
        assert first[field] + second[field] == whole[field], field
    for field in ("inputs", "definitions", "implementations", "tailMatches", "replacements"):
        assert first[field] + second[field] == whole[field], field
    assert first["effectiveDefaultProofSteps"] == second["effectiveDefaultProofSteps"] == 6000
    assert whole["tailMatchAgrees"] and whole["replacements"] == 1
    assert [(r["input"], r["kind"], r["definition"]) for r in whole["outcomes"]] == [
        ("multi", "definition", "fn:0"), ("multi", "definition", "fn:1"),
        ("multi", "definition", "fn:2"), ("multi", "implementation", "ProbeInt"),
        ("auto", "definition", "fn:0"), ("changed", "definition", "fn:0"),
    ]
    assert [r["check"]["status"] for r in whole["outcomes"]] == [
        "rejected", "rejected", "rejected", "rejected", "accepted", "rejected",
    ]
    for name, part, expected in (("multi", first_docs, 1), ("auto", second_docs, 0), ("changed", second_docs, 1)):
        for label, source in [("whole", docs), ("part", part)]:
            invoke(surface, [*source, GROUP, name, tmp / f"{label}-{name}.json", *step], expected)
        assert read(tmp / f"whole-{name}.json")["result"] == read(tmp / f"part-{name}.json")["result"]
    print("C17 whole / two parts: 3 single verdicts; 6 body keys; 1 tail replacement", flush=True)

    plain = tmp / "plain.json"
    invoke(surface, [*docs, GROUP, "auto", plain], 0)
    assert read(plain)["effectiveDefaultProofSteps"] == 4096
    invoke(surface, [*docs, GROUP, "auto", plain, "fn:0", "2", *step], 0)
    observed = read(plain)
    assert observed["result"] == dict(ok=True) and observed["effectiveDefaultProofSteps"] == 6000
    assert len(observed["checkNanos"]) == 2
    auto = documents(tmp / "auto-input", ["auto"])
    old = batch(surface_all, auto, tmp / "old", 0)
    same = batch(surface_all, auto, tmp / "same", 0, ["--proof-steps", "4096"])
    assert old["effectiveDefaultProofSteps"] == same["effectiveDefaultProofSteps"] == 4096
    assert old["outcomes"] == same["outcomes"]
    for opt in (["--proof-steps", "0"], ["--proof-steps", "18446744073709551616"],
                step + step, step + ["fn:0"], ["--proof-steps"]):
        invoke(surface, [*docs, GROUP, "auto", plain, *opt], 2)
        invoke(surface_all, [*auto, plain, *opt], 2)
    print("C17 default and explicit steps: 4096/6000; 5 invalid forms per entry", flush=True)

    for i, (sidecar, damage) in enumerate([
        (1, lambda rows: rows[0].update(name="other")),
        (2, lambda rows: rows.reverse()),
        (1, lambda rows: rows.append(dict(rows[0], name="surplus"))),
    ]):
        broken = read(docs[sidecar])
        damage(broken["inputs"])
        altered = tmp / f"sidecar-{i}.json"
        write(altered, broken)
        changed_docs = docs.copy()
        changed_docs[sidecar] = altered
        report = batch(surface_all, changed_docs, tmp / f"broken-{i}", 2, step)
        keys(report, names, ["notReached"] * 3)
        assert all("identities or order disagree" in line["reasons"][0] for line in report["inputOutcomes"])
        error = invoke(surface, [*changed_docs, GROUP, "auto", plain], 2)
        assert "identities or order disagree" in error.stderr
    duplicate = read(docs[0])
    duplicate["inputs"].append(duplicate["inputs"][0])
    duplicate_path = tmp / "duplicate-corpus.json"
    write(duplicate_path, duplicate)
    broken = batch(surface_all, [duplicate_path, *docs[1:]], tmp / "duplicate", 2, step)
    keys(broken, names, ["notReached"] * 3)
    assert "duplicate corpus input identity" in broken["inputOutcomes"][0]["reasons"][0]
    empty = batch(surface_all, documents(tmp / "empty-input", []), tmp / "empty", 1, step)
    keys(empty, [], [])
    proof_docs = documents(tmp / "status-input", ["auto", "excluded", "return-proof"])
    report = batch(surface_all, proof_docs, tmp / "statuses", 2,
                   ["--write-queries", tmp / "status-queries", *BUDGET])
    keys(report, ["auto", "excluded", "return-proof"], ["checked", "excluded", "preparationFailed"])
    assert "empty certificate table" in report["inputOutcomes"][2]["reasons"][0]
    print("C17 sidecars: wrong key, order, surplus and duplicate rejected; empty part failed", flush=True)

    unconverted_docs = documents(tmp / "unconverted-input", ["auto"])
    unconverted = read(unconverted_docs[0])
    definition = unconverted["inputs"][0]["definitions"][0]
    definition["scope"] = tag("outOfScope", elements=["fixture is outside the surface conversion"])
    write(unconverted_docs[0], unconverted)
    report = batch(surface_all, unconverted_docs, tmp / "unconverted", 0)
    [body] = report["outcomes"]
    assert body["kind"] == body["category"] == "unconverted" and body["check"] is None
    assert body["definition"] == "closed (fn:0)"
    assert body["reasons"] == ["fixture is outside the surface conversion"]
    definition["scope"]["outOfScope"]["elements"] = []
    write(unconverted_docs[0], unconverted)
    report = batch(surface_all, unconverted_docs, tmp / "unconverted-no-reason", 2)
    keys(report, ["auto"], ["preparationFailed"])
    assert "unconverted definition lacks a reason" in report["inputOutcomes"][0]["reasons"][0]
    print("C17 unconverted: reason and null check preserved; missing reason refused", flush=True)
    return docs


def runs_at(path):
    index = read(path / "index.json")
    assert index["version"] == 1
    return index["runs"]


def answer(exe, docs, root, queries, name):
    response_path = root / f"{name}.json"
    invoke(exe, [*docs, queries, response_path], 0)
    response = read(response_path)
    assert response["basis"] == read(queries)["basis"]
    assert response["queriesSha256"] == artifact(root, queries)["sha256"]
    return dict(round=read(queries)["round"], queries=artifact(root, queries), responses=artifact(root, response_path))


def c2_targets(surface_all, solver, docs, tmp):
    query_dir = tmp / "targets-query"
    report = batch(surface_all, docs, tmp / "targets", 0, ["--write-queries", query_dir, *BUDGET])
    wanted = [("multi", "definition", "fn:0"), ("multi", "definition", "fn:1"),
              ("multi", "definition", "fn:2"), ("multi", "implementation", "ProbeInt"),
              ("auto", "definition", "fn:0"), ("changed", "definition", "fn:0")]
    runs = runs_at(query_dir)
    assert [(r["basis"]["key"]["input"], r["basis"]["entry"]["mode"], r["basis"]["entry"]["target"])
            for r in runs] == wanted
    assert [sum(len(read(query_dir / ref["queries"]["path"])["queryRows"]) for ref in r["rounds"])
            for r in runs] == [18, 6, 6, 6, 0, 12]
    first = read(query_dir / runs[0]["rounds"][0]["queries"]["path"])
    assert {(row["productionLimit"], row["comparisonLimit"]) for row in first["queryRows"]} == {(17, 170)}
    assert report["outcomes"][4]["proofExchange"]["stage"] == "collected"
    for i, target in [(1, "fn:1"), (3, "ProbeInt")]:
        [ref] = runs[i]["rounds"]
        query = query_dir / ref["queries"]["path"]
        answer(solver, docs, tmp, query, f"target-{i}")
        original = read(query)
        assert {(row["productionLimit"], row["comparisonLimit"])
                for row in original["queryRows"]} == {(6000, 60000)}
        assert len(read(tmp / f"target-{i}.json")["responses"]) == 6
        controls = [
            ("unknown target", lambda q: q["basis"]["entry"].update(target="missing"), "unknown query entry target"),
            ("wrong root", lambda q: q["queryRows"][0]["path"].__setitem__(1, 0 if i == 1 else 1),
             "proof path is outside the query entry target"),
            ("wrong dependency", lambda q: q["queryRows"][0].update(dependsOn=[
                dict(path=[0, 2, 1, 0, 0], index=0, candidate=q["queryRows"][0]["candidate"])]),
             "proof path is outside the query entry target"),
        ]
        for name, corrupt, why in controls:
            changed = deepcopy(original)
            corrupt(changed)
            request = tmp / "broken-query.json"
            write(request, changed)
            process = invoke(solver, [*docs, request, tmp / "broken-response.json"], 1)
            assert why in process.stderr, (name, target, process.stderr)
    print("C2 target reading: 6 definition and 6 implementation answers; 6 invalid targets/paths rejected", flush=True)


def paired_targets(surface_all, solver, tmp):
    docs = documents(tmp / "paired-input", ["multi"])
    corpus = read(docs[0])
    [item] = corpus["inputs"]
    item["definitions"] = [d for d in item["definitions"] if d["name"] in {"second (fn:1)", "impl (fn:3)"}]
    write(docs[0], corpus)
    query_dir = tmp / "pair-queries"
    collection = batch(surface_all, docs, tmp / "paired-collect", 0,
                       ["--write-queries", query_dir, *BUDGET])
    wanted = [("definition", "fn:1"), ("implementation", "ProbeInt")]
    assert [(row["kind"], row["definition"]) for row in collection["outcomes"]] == wanted
    runs = []
    for i, run in enumerate(runs_at(query_dir)):
        [ref] = run["rounds"]
        query = query_dir / ref["queries"]["path"]
        runs.append(dict(basis=run["basis"], rounds=[answer(solver, docs, tmp, query, f"pair-response-{i}")]))
    index = tmp / "pair-index.json"
    write(index, dict(version=1, runs=runs))
    result = batch(surface_all, docs, tmp / "paired-recheck", 0,
                   ["--read-answers", index, "--write-queries", tmp / "pair-next",
                    "--write-certificates", tmp / "pair-tables", *BUDGET])
    assert [(row["kind"], row["definition"]) for row in result["outcomes"]] == wanted
    for row in result["outcomes"]:
        assert row["check"]["status"] == "accepted"
        proof = row["proofExchange"]
        assert proof["stage"] == "rechecked" and proof["round"] == 1 and proof["nextRound"] is None
        assert [r["status"] for r in proof["responses"]].count("used") == 1
    print("C17 separate entries: definition and implementation both rechecked using their own answers", flush=True)


def proof_chain(surface, surface_all, solver, tmp):
    docs = documents(tmp / "proof-input", ["changed"])
    report = tmp / "single.json"
    original_dir = tmp / "original"
    invoke(surface, [*docs, GROUP, "changed", report, "--write-queries", original_dir, *BUDGET], 0)
    assert read(report)["result"]["ok"] is False
    original = original_dir / "queries.json"
    old = read(original)
    assert {tuple(q["path"]) for q in old["queryRows"]} == {tuple(RETURN), tuple(LEGACY)}
    assert len(old["queryRows"]) == 12
    index = tmp / "answer-index.json"
    original_run = dict(basis=old["basis"], rounds=[answer(solver, docs, tmp, original, "original-response")])
    write(index, dict(version=1, runs=[original_run]))
    invoke(surface, [*docs, GROUP, "changed", report, "--read-answers", index,
                     "--write-queries", tmp / "single-next", "--write-certificates", tmp / "single-table", *BUDGET], 0)
    assert read(report)["result"] == dict(ok=True)
    assert read(report)["proofExchange"]["stage"] == "rechecked"

    def rerun(label, expected):
        dest = tmp / label
        options = ["--read-answers", index, "--write-queries", dest / "queries",
                   "--write-certificates", dest / "certificates", *BUDGET]
        result = batch(surface_all, docs, dest, expected, options)
        keys(result, ["changed"], ["checked"])
        [body] = result["outcomes"]
        assert body["tailMatchPaths"] == [[0, 0, 1, 0]]
        assert body["tailMatchOriginalError"] == dict(path=[0, 0, 1], reason="type or certificate check failed")
        return body, dest

    pending, dest = rerun("reuse", 0)
    assert pending["proofExchange"]["stage"] == "collected" and pending["check"]["status"] == "rejected"
    [run] = runs_at(dest / "queries")
    [ref] = run["rounds"]
    additional = dest / "queries" / ref["queries"]["path"]
    query = read(additional)
    assert ref["round"] == query["round"] == 1
    assert len(query["queryRows"]) == 6
    assert {tuple(q["path"]) for q in query["queryRows"]} == {tuple(ADDITIONAL)}
    before = [q for q in old["queryRows"] if q["path"] == LEGACY and q["priority"] == 0][0]
    after = [q for q in query["queryRows"] if q["priority"] == 0][0]
    assert before["sorts"] == ["integer", "integer"] and after["sorts"] == ["integer", "unit", "integer"]
    assert before["premises"][-1] == tag("lt", left=tag("integer", value=0), right=tag("var", index=1))
    assert after["premises"][-1] == tag("lt", left=tag("integer", value=0), right=tag("var", index=2))
    normalized = dict(basis=run["basis"], rounds=[answer(solver, docs, tmp, additional, "normalized-response")])
    write(index, dict(version=1, runs=[original_run, normalized]))
    completed, dest = rerun("completed", 0)
    proof = completed["proofExchange"]
    assert completed["category"] == "tailMatchNormalized" and completed["check"]["status"] == "accepted"
    assert proof["stage"] == "rechecked" and proof["round"] == 1 and proof["nextRound"] is None
    [finished_run] = runs_at(dest / "queries")
    assert finished_run["basis"] == run["basis"] and finished_run["rounds"] == []
    reused_answers = [r for r in proof["responses"] if r["round"] == 0]
    assert len(reused_answers) == 6 and all(r["path"] == RETURN for r in reused_answers)
    assert [(r["path"], r["round"]) for r in proof["responses"] if r["status"] == "used"] == [
        (RETURN, 0), (ADDITIONAL, 1),
    ]
    assert len(proof["responses"]) == 12
    assert [(r["query"]["path"], r["status"]) for r in proof["observations"]
            if r.get("reason") == "reused original certificate"] == [(RETURN, "used")]
    reused = [r for r in proof["observations"] if r.get("query", {}).get("path") == RETURN]
    assert len(reused) == 6 and all(r["status"] in {"used", "unused", "undetermined"} for r in reused)
    [table] = runs_at(dest / "certificates")
    [path] = table["rounds"]
    certs = read(dest / "certificates" / path["certificates"]["path"])["logicCertificates"]
    assert {tuple(r["path"]) for r in certs} == {tuple(ADDITIONAL), tuple(RETURN)}
    print("C17 proof chain: 12 original queries; 6 reused candidate answers, 6 additional queries; accepted with 2 certificates", flush=True)

    retargeted = deepcopy(old)
    retargeted["basis"] = run["basis"]
    misplaced = tmp / "retargeted-queries.json"
    write(misplaced, retargeted)
    wrongly_attached = dict(basis=run["basis"], rounds=[answer(solver, docs, tmp, misplaced, "retargeted-response")])
    write(index, dict(version=1, runs=[original_run, wrongly_attached]))
    failed, _ = rerun("misplaced", 1)
    assert failed["proofExchange"]["stage"] == "failed"
    assert "recorded queries differ from the recalculated query document" in failed["proofExchange"]["reason"]
    print("C17 old context reattached under normalized entry: rejected, exit 1", flush=True)


def required_check(surface, surface_all, tmp):
    from test_range_exchange import fixtures

    fixture = fixtures()
    paths = [tmp / f"required-{name}.json" for name in ("corpus", "builtins", "stdlib")]
    for name, path in zip(("corpus", "builtins", "stdlib"), paths):
        doc = fixture[name]
        doc["inputs"] = [item for item in doc["inputs"] if item["name"] == "range-budget"]
        write(path, doc)
    report = batch(surface_all, paths, tmp / "required", 1)
    [rejected] = [r for r in report["outcomes"] if r["definition"] == "fn:21"]
    verdict = tmp / "required-single.json"
    invoke(surface, [*paths, "golden", "range-budget", verdict, "fn:21"], 1)
    assert read(verdict)["result"]["cover"] == dict(
        key=dict(definition="fn:21", surfacePreorder=0), reason="budgetExceeded")
    assert rejected["check"] == dict(status="rejected", phase="requiredCheck", code="E0519",
                                     location=dict(source=None, start=None, end=None, path=[0, 0, 1], index=0),
                                     reason="budgetExceeded")
    print("C17 required check: E0519 at fn:21 preorder 0, budgetExceeded", flush=True)


def main(surface, surface_all, solver):
    with TemporaryDirectory(prefix="r50-l11-check-") as directory:
        tmp = Path(directory)
        corpus = split_and_reader(surface, surface_all, tmp)
        c2_targets(surface_all, solver, corpus, tmp)
        paired_targets(surface_all, solver, tmp)
        proof_chain(surface, surface_all, solver, tmp)
        required_check(surface, surface_all, tmp)


if __name__ == "__main__":
    main(*sys.argv[1:])
