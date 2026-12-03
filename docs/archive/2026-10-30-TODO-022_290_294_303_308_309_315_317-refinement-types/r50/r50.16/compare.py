"""R50.16 の固定入力と、既存の Rust 書き出し・Lean の実入口を照合する。"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess

REPO = Path(__file__).resolve().parents[4]
TABLE = REPO / "crates/benitoite/tests/desugar_export/refinement-cases.json"
BIN = REPO / "formal/.lake/build/bin"
DOMAINS = (
    "integer-widths-and-signs", "byte-value-range", "character-value-range",
    "string-character-range", "float-and-float32", "decimal-range-and-comparison",
    "string-lengths",
)


def read(path):
    return json.loads(path.read_bytes())


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False) + "\n", encoding="utf-8")


def key(name):
    return dict(group="refinements", input=name, kind="program", name=None)


def required_rows(table):
    expected = [
        (domain, key(domain + "-" + verdict),
         "matched" if verdict == "accept" else "expectedRejection")
        for domain in DOMAINS
        for verdict in ("accept", "reject")
    ]
    rows = [row for row in table["required"] if row["obligation"] in DOMAINS]
    assert [(r["obligation"], r["key"], r["comparison"]) for r in rows] == expected
    for row in rows:
        reject = row["comparison"] == "expectedRejection"
        assert row["rust"]["status"] == row["lean"]["status"] == (
            "rejected" if reject else "accepted"
        )
        assert row["rust"]["code"] == ("E0474" if reject else None)
        assert row["lean"]["exit"] == int(reject)
    return rows


def input_sources(table):
    rows = [(r["key"]["input"], r["source"]) for r in required_rows(table)
            if r["rust"]["status"] == "accepted"]
    for control in table["controls"]:
        if control["rust"]["code"] is None:
            assert control["lean"] in ("surface", "coverage", "envelope"), control
            rows.append((control["input"], control["source"]))
        else:
            assert "lean" not in control, control
    assert len(rows) == len({name for name, _ in rows})
    return rows


def prepare(table, sources):
    sources.mkdir()
    entries = []
    for name, source in input_sources(table):
        (sources / (name + ".bnt")).write_text(source, encoding="utf-8")
        entries.append(dict(name=name, accepted=True))
    write(sources / "cases.json", entries)
    print(f"Rust comparison sources: {len(entries)}", flush=True)


def command(tool, args, directory, phase):
    argv = list(map(str, [tool, *args]))
    result = subprocess.run(argv, capture_output=True, timeout=60)
    (directory / (phase + ".stdout")).write_bytes(result.stdout)
    (directory / (phase + ".stderr")).write_bytes(result.stderr)
    write(directory / (phase + ".command.json"), dict(argv=argv, exit=result.returncode))
    return result


def named_definition(input_row, name):
    [row] = [d for d in input_row["definitions"] if d["name"].split(" (fn:")[0] == name]
    return row["scope"]["inScope"]


def documents(export, directory, name, material, body=None, definition=None):
    files = {}
    for kind in ("corpus", "builtins", "stdlib", "coverage"):
        data = read(export / material / ("named-programs-" + kind + ".json"))
        [row] = data["inputs"]
        assert (row["group"], row["name"]) == ("golden", material), row
        row["group"], row["name"] = "refinements", name
        if kind == "corpus":
            assert row["excluded"] == [] and row["logicCertificates"] == [], row
            if body is not None:
                named_definition(row, definition)["surface"]["body"] = body
        files[kind] = directory / (kind + ".json")
        write(files[kind], data)
    return files


def surface(files, directory, name, phase, options=()):
    report = directory / (phase + ".json")
    args = [files[k] for k in ("corpus", "builtins", "stdlib")]
    args += ["refinements", name, report, *options]
    result = command(BIN / "surfaceCheck", args, directory, phase)
    return result, report


def surface_report(path, name):
    value = read(path)
    assert (value["group"], value["input"], value["definition"]) == ("refinements", name, None)
    assert value["unknownBuiltins"] == [] and value["definitions"] > 0, value
    return value


def fingerprint(path, directory):
    data = path.read_bytes()
    return dict(path=str(path.relative_to(directory)), bytes=len(data),
                sha256=hashlib.sha256(data).hexdigest())


def accept(files, directory, name, solver):
    rounds = []
    proof_options = ["--proof-multiplier", "10", "--proof-steps", "100000"]
    queries = directory / "queries-1"
    result, report = surface(files, directory, name, "surface-1",
                             ["--write-queries", queries, *proof_options])
    for round_ in range(1, 4):
        assert result.returncode == 0, (name, result.returncode, result.stderr)
        verdict = surface_report(report, name)
        exchange = verdict["proofExchange"]
        queries_file = queries / "queries.json"
        assert exchange["basis"]["key"] == key(name)
        assert exchange["round"] == max(1, len(rounds)) and exchange["reason"] is None
        if rounds and verdict["result"] == {"ok": True}:
            assert exchange["stage"] == "rechecked" and exchange["nextRound"] is None
            assert not queries_file.exists()
            [finished] = read(queries / "index.json")["runs"]
            assert finished == dict(basis=exchange["basis"], rounds=[])
            assert all(exchange[category] == [] for category in (
                "rejectedCertificates", "aboveProductionLimit", "comparisonLimitExceeded"
            ))
            dispositions = Counter(r["status"] for r in exchange["responses"])
            assert sum(dispositions.values()) == sum(rounds)
            assert name == "string-both-length-contracts"
            assert rounds == [24] and dispositions == Counter(used=4, unused=20)
            print(f"{name}: proof responses {dict(dispositions)}", flush=True)
            return [*rounds, 0]
        assert exchange["stage"] == "collected"
        data = read(queries_file)
        assert data["basis"] == exchange["basis"] and data["round"] == round_, data
        if verdict["result"] == {"ok": True}:
            assert data["queryRows"] == [], data
            if name == "float-and-float32-accept":
                obligations = [o for o in exchange["observations"]
                               if o["obligation"] == "required"]
                assert {o["query"]["goal"]["compare"]["sort"] for o in obligations} == {
                    "float64", "float32"
                }
                assert all(o["status"] == "internal" for o in obligations)
            return [*rounds, len(data["queryRows"])]
        assert data["queryRows"], (name, verdict)
        assert round_ <= 2, (name, "proof recheck exhausted", rounds)
        response = directory / f"responses-{round_}.json"
        answer = command(solver, [files[k] for k in ("corpus", "builtins", "stdlib")]
                         + [queries_file, response], directory, f"answer-{round_}")
        assert answer.returncode == 0, (name, answer.returncode, answer.stderr)
        new = read(response)
        assert new["basis"] == data["basis"] and new["round"] == round_, new
        assert new["queriesSha256"] == fingerprint(queries_file, directory)["sha256"]
        assert len(new["responses"]) == len(data["queryRows"])
        rounds.append(len(data["queryRows"]))
        index = directory / "answer-index.json"
        refs = [dict(round=i,
                     queries=fingerprint(directory / f"queries-{i}/queries.json", directory),
                     responses=fingerprint(directory / f"responses-{i}.json", directory))
                for i in range(1, round_ + 1)]
        write(index, dict(version=1, runs=[dict(basis=data["basis"], rounds=refs)]))
        queries = directory / f"queries-{round_+1}"
        result, report = surface(
            files, directory, name, f"surface-{round_+1}",
            ["--read-answers", index, "--write-queries", queries,
             "--write-certificates", directory / f"certificates-{round_}", *proof_options])
    raise AssertionError((name, "proof replay did not settle", rounds))


def compare_coverage(files, directory, name, expect):
    report = directory / "coverage-report.json"
    result = command(BIN / "coverageProgramDiff", [files["coverage"], files["builtins"], report],
                     directory, "coverage")
    data = read(report)
    assert result.returncode == 0, (name, data, result.stderr)
    assert data["inputs"] == 1 and data["matched"] == sum(expect.values()) > 0, data
    for field, count in expect.items():
        assert data[field] == dict(cases=count, matched=count, mismatched=0,
                                  outOfScope=0, fuelExhausted=0), data
    print(f"{name}: {result.stdout.decode().strip()}", flush=True)


def compare_desugar(export, directory, name):
    # desugarDiff の元の読者が受ける群は golden と random である。
    files = [export / name / ("named-programs-" + k + ".json")
             for k in ("corpus", "builtins", "stdlib")]
    report = directory / "desugar-report.json"
    result = command(BIN / "desugarDiff", [*files, report], directory, "desugar")
    assert report.exists(), (name, result.returncode, result.stderr)
    data = read(report)
    assert result.returncode == 0 and data["mismatches"] == [], (name, data, result.stderr)
    assert data["golden"]["definitions"]["matched"] > 0, data
    print(f"{name}: erased core {data['golden']['definitions']['matched']} definitions matched")


def batch4(inputs, directory):
    directory.mkdir()
    for tool, files, name, exit_code, matched in (
        ("coverageDiff", ["coverage.json"], "independent", 0, 3),
        ("coverageProgramDiff", ["accepted-program.json", "accepted-builtins.json"],
         "accepted", 0, 2),
        ("coverageProgramDiff", ["hole-program.json", "hole-builtins.json"], "hole", 1, 0),
    ):
        report = directory / (name + "-report.json")
        result = command(BIN / tool, [*(inputs / file for file in files), report], directory, name)
        assert result.returncode == exit_code, (name, result.returncode, result.stderr)
        data = read(report)
        assert data["matched"] == matched and data["fuelExhausted"] == 0, data
        if name == "hole":
            assert data["mismatched"] == 1, data
            [hole] = data["mismatches"]
            assert hole["kind"] == "match" and hole["name"] == "hole", hole
            assert hole["outcome"]["detail"] == dict(
                exhaustive=False, uncovered="_", unreachable=[], coveredBy=[]), hole
        else:
            assert data["mismatched"] == 0, data
        print(f"batch4 {name}: exit={exit_code}; {result.stdout.decode().strip()}")


def check_rust_rejections(rows, log):
    lines = Counter(log.read_text(encoding="utf-8").splitlines())
    assert lines["test refinement_comparison_source_diagnostics ... ok"] == 1
    for row in rows:
        if row["comparison"] == "expectedRejection":
            name = row["key"]["input"]
            rust = row["rust"]
            line = f'{name}: ["{rust["code"]}"] at [{rust["start"]}, {rust["end"]})'
            assert lines[line] == 1, line


def compare(table, export, out, solver, rust_log):
    out.mkdir()
    rows = required_rows(table)
    check_rust_rejections(rows, rust_log)
    got = read(export / "rust-observed.json")
    assert [(r["name"], r["accepted"]) for r in got] == [
        (name, True) for name, _ in input_sources(table)
    ]
    statuses = Counter()
    for row in rows:
        name = row["key"]["input"]
        directory = out / name
        directory.mkdir()
        expected = row["lean"]
        if row["comparison"] == "matched":
            files = documents(export, directory, name, name)
            rounds = accept(files, directory, name, solver)
            print(f"{name}: matched; queries={rounds}", flush=True)
        else:
            assert expected["phase"] == "typing"
            files = documents(export, directory, name, expected["material"],
                              expected["body"], expected["definition"])
            result, report = surface(files, directory, name, "surface-reject")
            assert result.returncode == expected["exit"], (name, result.stderr)
            error = dict(reason=expected["reason"], path=expected["path"])
            assert surface_report(report, name)["result"] == dict(ok=False, error=error)
            print(f"{name}: expectedRejection; exit={result.returncode}; {error}", flush=True)
        statuses[row["comparison"]] += 1
    assert statuses == Counter(matched=7, expectedRejection=7), statuses
    print(f"surfaceCheck required: {dict(statuses)}", flush=True)

    for row in table["controls"]:
        kind = row.get("lean")
        if kind in ("surface", "coverage"):
            name = row["input"]
            directory = out / name
            directory.mkdir()
            files = documents(export, directory, name, name)
            rounds = accept(files, directory, name, solver)
            print(f"{name}: accepted; queries={rounds}", flush=True)
            if kind == "coverage":
                compare_coverage(files, directory, name, row["coverage"])
            if kind == "coverage" or row.get("coreValues"):
                compare_desugar(export, directory, name)
            if row.get("coreValues"):
                [input_row] = read(files["corpus"])["inputs"]
                for definition, value in row["coreValues"].items():
                    body = named_definition(input_row, definition)["core"]["body"]
                    assert body == {"ret": {"value": {"const": {"value": value}}}}, (definition, body)
                print(f"{name}: {len(row['coreValues'])} fixed core values", flush=True)

    name = "character-invalid-scalar"
    directory = out / name
    directory.mkdir()
    row = next(r for r in rows if r["key"] == key("character-value-range-reject"))
    expected = row["lean"]
    files = documents(export, directory, name, expected["material"],
                      expected["body"], expected["definition"])
    corpus = read(files["corpus"])
    [inp] = corpus["inputs"]
    body = named_definition(inp, expected["definition"])["surface"]["body"]
    term = body["bind"]["ty"]["refined"]["predicate"]["compare"]["left"]["character"]
    assert term["value"] == 98
    term["value"] = 0xd800
    write(files["corpus"], corpus)
    result, report = surface(files, directory, name, "scalar-reject")
    assert result.returncode == 2 and not report.exists(), result
    assert b"invalid Unicode scalar in logic term" in result.stderr, result.stderr
    print(f"{name}: exit=2; {result.stderr.decode().strip()}", flush=True)


def main():
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest="mode", required=True)
    sources = subcommands.add_parser("sources")
    sources.add_argument("directory", type=Path)
    check = subcommands.add_parser("compare")
    for name in ("export", "directory", "solver", "rust_log"):
        check.add_argument(name, type=Path)
    batch = subcommands.add_parser("batch4")
    batch.add_argument("inputs", type=Path)
    batch.add_argument("directory", type=Path)
    args = parser.parse_args()
    table = read(TABLE)
    if args.mode == "sources":
        prepare(table, args.directory)
    elif args.mode == "compare":
        compare(table, args.export, args.directory, args.solver, args.rust_log)
    else:
        batch4(args.inputs, args.directory)


if __name__ == "__main__":
    main()
