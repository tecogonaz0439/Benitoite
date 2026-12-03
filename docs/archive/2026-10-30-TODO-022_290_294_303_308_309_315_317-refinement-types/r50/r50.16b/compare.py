"""O131〜O137 の元ソース・Lean の実入口・対象の比較を照合する。"""
import argparse
from collections import Counter
import importlib.util
from pathlib import Path
import sys

PREVIOUS = Path(__file__).resolve().parents[1] / "r50.16" / "compare.py"
SPEC = importlib.util.spec_from_file_location("r50_16_compare", PREVIOUS)
shared = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(shared)

DOMAINS = (
    "list-length", "bytes-length", "map-size-and-variance", "set-size-and-invariance",
    "record-fields-and-whole-condition", "dependent-endpoints-and-linear-relations",
    "arithmetic-contracts",
)
CONTROLS = {
    "list-literal-length": """function main() -> Unit
  bind xs: List[Integer]{v | List.length(v) = 2} <- [1, 2]
  ()
end function""",
    "list-map-length": """function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> List[Integer]{r | List.length(r) = List.length(xs)}
  return List.map(xs: xs, f: f)
end function""",
    "list-reverse-length": """function probe(xs: List[Integer]) -> List[Integer]{r | List.length(r) = List.length(xs)}
  return List.reverse(xs: xs)
end function""",
    "list-append-length": """function probe(xs: List[Integer], x: Integer) -> List[Integer]{r | List.length(r) = List.length(xs) + 1}
  return List.append(xs: xs, x: x)
end function""",
    "list-filter-upper-bound": """function probe(xs: List[Integer], p: function(value: Integer) -> Boolean) -> List[Integer]{r | List.length(r) <= List.length(xs)}
  return List.filter(xs: xs, p: p)
end function""",
    "list-filter-effect": """effect Audit
  function keep(value: Integer) -> Boolean
end effect
function probe(xs: List[Integer], p: function(value: Integer) -> Boolean uses Audit) -> List[Integer]{r | List.length(r) <= List.length(xs)} uses Audit
  return List.filter(xs: xs, p: p)
end function""",
    "bytes-length-nonnegative": """function probe(bs: Bytes) -> Integer{r | 0 <= r}
  return Bytes.length(b: bs)
end function""",
    "bytes-element-boundaries": """function probe() -> Bytes{r | Bytes.length(r) = 2}
  return Bytes.fromList(bs: [0u8, 255u8])
end function""",
    "map-set-size-bounds": """function probe(m: Map[Integer, Integer], k: Integer, x: Integer) -> Map[Integer, Integer]{r | Map.size(m) <= Map.size(r) and Map.size(r) <= Map.size(m) + 1}
  return Map.set(m: m, k: k, value: x)
end function""",
    "set-add-size-bounds": """function probe(s: Set[Integer], x: Integer) -> Set[Integer]{r | Set.size(s) <= Set.size(r) and Set.size(r) <= Set.size(s) + 1}
  return Set.add(s: s, x: x)
end function""",
    "record-chain-and-alias": """record Span
  low: Integer{v | 0 <= v}
  high: Integer{v | low <= v}
end record
type Window = Span{s | Span.high(s) - Span.low(s) <= 10}
function make(lo: Integer{v | 0 <= v}, hi: Integer{v | lo <= v}) -> Span
  return Span(low: lo, high: hi)
end function
function keep(s: Window) -> Window
  return s
end function
function get(s: Window) -> Integer
  return Span.high(s)
end function""",
    "record-projection-conjunction": """record R
  a: Integer{v | 0 < v}
  b: Integer{v | 0 < v}
end record
@proofSteps(100000)
function probe(x: Integer{v | 0 < v}, y: Integer{v | 0 < v}) -> R{r | 0 < R.a(r) and 0 < R.b(r)}
  return R(a: x, b: y)
end function
function main() -> Unit
  ()
end function""",
    "dependent-linear-proof": """function between(lo: Integer, hi: Integer, x: Integer{v | lo < v and v < hi}) -> Integer
  return x
end function
@proofSteps(100000)
function probe(lo: Integer, hi: Integer, x: Integer{v | lo + 1 < v and v + 1 < hi}) -> Integer
  return between(hi: hi, x: x, lo: lo)
end function""",
    "arithmetic-width-contract": """function overflow(x: Integer8) -> Unit
  bind y: Integer8{v | x < v} <- x + 1s8
  ()
end function
function main() -> Unit
  ()
end function""",
}
MAP_PARTIAL = "map-partial-dependent"
PROOF_PATHS = {
    "record-projection-conjunction": {(0, 0, 1, 0, 0)},
    "dependent-linear-proof": {(0, 1, 1, 0, 0, 2, 2, 1), (0, 1, 1, 0, 0, 2, 2, 3)},
}
TYPING_ERROR = "type or certificate check failed"
PROOF_STEPS = 100000
OPTIONS = ["--proof-multiplier", "10", "--proof-steps", str(PROOF_STEPS)]


def required_and_controls():
    table = shared.read(shared.TABLE)
    rows = [r for r in table["required"] if r["obligation"] in DOMAINS]
    expected = [
        (domain, shared.key(domain + "-" + verdict))
        for domain in DOMAINS
        for verdict in ("accept", "reject")
    ]
    assert [(r["obligation"], r["key"]) for r in rows] == expected
    for i, row in enumerate(rows):
        rejects = i % 2 == 1
        assert row["comparison"] == ("expectedRejection" if rejects else "matched")
        assert row["rust"]["status"] == row["lean"]["status"] == ("rejected" if rejects else "accepted")
        assert row["lean"]["exit"] == int(rejects)
        code = "E0401" if row["obligation"] in {"map-size-and-variance", "set-size-and-invariance"} else "E0474"
        assert row["rust"]["code"] == (code if rejects else None)
    controls = [r for r in table["controls"] if r["obligation"] in DOMAINS]
    assert Counter(r["input"] for r in controls) == Counter([
        *(name + "-envelope" for name in DOMAINS),
        "whole-record-envelope", "list-filter-wrong-equality", "bytes-length-negative",
        "bytes-length-above-integer", "bytes-element-above-byte",
        "whole-record-refinement-fails", "dependent-two-endpoints-swapped",
    ])
    return rows, controls


def inputs(rows, controls):
    result = [(r["key"]["input"], r["source"]) for r in rows[::2]]
    result.extend((r["input"], r["source"]) for r in controls if r.get("lean") == "envelope")
    result.extend(CONTROLS.items())
    result.append((MAP_PARTIAL, (
        shared.REPO / "crates/benitoite/testdata/stdlib/l40-collections.bnt"
    ).read_text(encoding="utf-8")))
    assert len(result) == len(dict(result))
    return result


def prepare(directory, rows, controls):
    directory.mkdir()
    cases = []
    for name, source in inputs(rows, controls):
        (directory / f"{name}.bnt").write_text(source, encoding="utf-8")
        cases.append(dict(name=name, accepted=True))
    shared.write(directory / "cases.json", cases)
    print(f"Rust comparison sources: {len(cases)}")


def typing_error(path):
    return dict(ok=False, error=dict(reason=TYPING_ERROR, path=path))


def strict(files, directory, name, phase, verdict):
    result, report = shared.surface(files, directory, name, phase)
    assert result.returncode == (0 if verdict["ok"] else 1), (phase, result.returncode, result.stderr)
    actual = shared.surface_report(report, name)["result"]
    assert actual == verdict, (phase, actual, verdict)
    print(f"{name}: {phase}; exit={result.returncode}; {actual}", flush=True)


def replay_wrong_key(files, directory, name, certificates, failure):
    document = shared.read(files["corpus"])
    [program] = document["inputs"]
    assert program["logicCertificates"] == []
    # 照会入口の --proof-steps と同じ値を、直接読込用の手書き対照に明示する。
    # Rust の元の交換と C2/C3 の再検査には手を加えない。
    header = shared.named_definition(program, "probe")["surface"]["header"]
    assert header["proofSteps"] is None
    header["proofSteps"] = PROOF_STEPS
    program["logicCertificates"] = certificates
    path = directory / "strict-corpus.json"
    shared.write(path, document)
    replay = dict(files, corpus=path)
    strict(replay, directory, name, "strict-replay", dict(ok=True))
    certificates[0]["index"] = 1
    shared.write(path, document)
    strict(replay, directory, name, "wrong-index", failure)


def var(index):
    return dict(var=dict(index=index))


def relation(kind, left, right):
    return {kind: dict(left=left, right=right)}


def proof_goal(name, path):
    if name == "dependent-linear-proof":
        lo, hi = {1: (2, 1), 3: (3, 2)}[path[-1]]
        return relation("and", relation("lt", var(lo), var(0)), relation("lt", var(0), var(hi)))
    assert name == "record-projection-conjunction"
    receiver = dict(dataValue=dict(constructor="con:43:0", fields=[var(1), var(0)]))

    def field_positive(position):
        ref = dict(owner="data:43", constructor="con:43:0", position=position, result="integer")
        field = dict(field=dict(ref=ref, receiver=receiver))
        return relation("lt", dict(integer=dict(value=0)), field)

    return relation("and", field_positive(0), relation("and", field_positive(1), "truth"))


def check_acceptance(files, directory, name, solver):
    queries = directory / "queries-1"
    result, report = shared.surface(files, directory, name, "collect",
                                    ["--write-queries", queries, *OPTIONS])
    assert result.returncode == 0, (name, result.returncode, result.stderr)
    first = shared.surface_report(report, name)
    exchange = first["proofExchange"]
    query_file = queries / "queries.json"
    data = shared.read(query_file)
    assert data["basis"] == exchange["basis"] and data["basis"]["key"] == shared.key(name)
    assert data["basis"]["proofSteps"] == dict(value=PROOF_STEPS, source="--proof-steps")
    assert data["round"] == exchange["round"] == 1 and exchange["stage"] == "collected"
    assert exchange["reason"] is None
    rows = data["queryRows"]
    if first["result"] == {"ok": True}:
        assert rows == [] and name not in PROOF_PATHS, (name, rows)
        print(f"{name}: matched; queries=0", flush=True)
        return "matched"

    assert first["result"]["ok"] is False and rows, (name, first["result"])
    response = directory / "answers.json"
    command = shared.command(solver, [files[k] for k in ("corpus", "builtins", "stdlib")]
                             + [query_file, response], directory, "answer")
    assert command.returncode == 0, (name, command.returncode, command.stderr)
    answers = shared.read(response)
    source = shared.fingerprint(query_file, directory)
    assert answers["queriesSha256"] == source["sha256"]
    assert answers["round"] == 1 and answers["basis"] == data["basis"]
    assert len(answers["responses"]) == len(rows)
    index = directory / "answer-index.json"
    shared.write(index, dict(version=1, runs=[dict(
        basis=data["basis"], rounds=[dict(round=1, queries=source,
                                         responses=shared.fingerprint(response, directory))])]))
    certificates = directory / "certificates"
    next_queries = directory / "queries-2"
    result, report = shared.surface(files, directory, name, "recheck",
        ["--read-answers", index, "--write-queries", next_queries,
         "--write-certificates", certificates, *OPTIONS])
    assert result.returncode in (0, 1) and report.is_file(), (
        name, result.returncode, result.stderr
    )
    verdict = shared.surface_report(report, name)
    exchange = verdict["proofExchange"]
    dispositions = Counter(r["status"] for r in exchange["responses"])
    assert sum(dispositions.values()) == len(rows), (name, dispositions)
    print(f"{name}: queries={len(rows)}; exit={result.returncode}; {verdict['result']}; "
          f"{dict(dispositions)}; {exchange['reason']}", flush=True)
    if verdict["result"]["ok"] is False:
        assert result.returncode == 1 and exchange["stage"] == "failed", (name, result.stderr)
        assert verdict["result"]["error"]["reason"] == TYPING_ERROR, (name, verdict["result"])
        return "P1 candidate"

    assert verdict["result"] == {"ok": True} and result.returncode == 0
    assert exchange["stage"] == "rechecked" and exchange["reason"] is None
    assert exchange["basis"] == data["basis"] and exchange["nextRound"] is None
    assert not (next_queries / "queries.json").exists()
    [finished] = shared.read(next_queries / "index.json")["runs"]
    assert finished == dict(basis=data["basis"], rounds=[])
    assert all(exchange[k] == [] for k in (
        "rejectedCertificates", "aboveProductionLimit", "comparisonLimitExceeded"
    ))
    assert dispositions["used"] > 0
    if name in PROOF_PATHS:
        expected = PROOF_PATHS[name]
        assert Counter(tuple(row["path"]) for row in rows) == {path: 6 for path in expected}
        assert all(row["index"] == 0 and row["goal"] == proof_goal(name, row["path"])
                   for row in rows)
        material = shared.read(certificates / "certificates.json")["logicCertificates"]
        assert {tuple(row["path"]) for row in material} == expected
        assert len(material) == dispositions["used"] == len(expected)
        assert all(row["index"] == 0 and row["actions"] for row in material)
        replay_wrong_key(files, directory, name, material, first["result"])
    return "matched"


def nodes(value, kind):
    if isinstance(value, dict):
        if kind in value:
            yield value[kind]
        for child in value.values():
            yield from nodes(child, kind)
    elif isinstance(value, list):
        for child in value:
            yield from nodes(child, kind)


def check_argument_shapes(files, name):
    [program] = shared.read(files["corpus"])["inputs"]
    if name == MAP_PARTIAL:
        main = shared.named_definition(program, "main")
        [signature] = list(nodes(main["core"], "dependentLam"))
        tel = signature["signature"]["dependentFn"]
        key = dict(base=dict(name="String"))
        value = dict(base=dict(name="Integer"))
        mapping = dict(map=dict(key=key, value=value))
        assert tel["names"] == ["m"] and tel["params"] == [mapping] and tel["eff"] == []
        result_size = dict(measure=dict(argument=var(0), operation="mapSize"))
        input_size = dict(measure=dict(argument=var(1), operation="mapSize"))
        minus_one = dict(add=dict(left=input_size, right=dict(integer=dict(value=-1))))
        predicate = relation("or", relation("eq", result_size, input_size),
                             relation("eq", result_size, minus_one))
        assert tel["ret"] == dict(refined=dict(base=mapping, predicate=predicate)), tel
        print(f"{name}: dependentFn names={tel['names']}; Map.size in result", flush=True)
    elif name in {"list-filter-upper-bound", "list-filter-effect"}:
        probe = shared.named_definition(program, "probe")["surface"]
        effect = dict(name=dict(ix=dict(fixed="top"), value="effect:43"))
        expected = [effect] if name == "list-filter-effect" else []
        assert probe["header"]["eff"] == probe["header"]["params"][1]["fn"]["eff"] == expected
        [call] = list(nodes(probe["body"], "call"))
        assert call["callee"]["funName"]["effs"] == [expected]
        print(f"{name}: callback and call effects={expected}", flush=True)
    elif name == "record-chain-and-alias":
        [record] = program["records"]
        assert record["constructor"] == "con:43:0" and record["data"] == "data:43"
        [low, high] = record["fields"]
        assert low[0] == "low" and high[0] == "high"
        assert high[1]["refined"]["predicate"] == relation("le", var(1), var(0))
        [alias] = program["aliases"]
        predicate = alias["body"]["refined"]["predicate"]
        assert predicate["le"]["right"] == dict(integer=dict(value=10))
        assert {field["ref"]["position"] for field in nodes(predicate, "field")} == {0, 1}
        print(f"{name}: high reads low; alias reads both fields", flush=True)
    elif name == "dependent-linear-proof":
        probe = shared.named_definition(program, "probe")
        [call] = list(nodes(probe["surface"]["body"], "call"))
        assert call["labels"] == ["hi", "x", "lo"] and call["positions"] == [1, 2, 0]
        assert call["args"] == [{"local": {"index": i}} for i in (1, 0, 2)]
        print(f"{name}: source positions={call['positions']}; binder indices=[1, 0, 2]", flush=True)


def extra_negatives(export, directory):
    for name, material, definition in (
        ("list-filter-wrong-equality", "list-filter-upper-bound", "probe"),
        ("bytes-length-negative", "bytes-length-nonnegative", "probe"),
        ("whole-record-refinement-fails", "whole-record-envelope", "main"),
        ("dependent-two-endpoints-swapped", "dependent-linear-proof", "probe"),
    ):
        target = directory / name
        target.mkdir()
        files = shared.documents(export, target, name, material)
        document = shared.read(files["corpus"])
        [program] = document["inputs"]
        surface = shared.named_definition(program, definition)["surface"]
        if name == "list-filter-wrong-equality":
            predicate = surface["header"]["ret"]["refined"]["predicate"]
            predicate["eq"] = predicate.pop("le")
        elif name == "bytes-length-negative":
            surface["header"]["ret"]["refined"]["predicate"] = dict(
                lt=dict(left=dict(var=dict(index=0)), right=dict(integer=dict(value=0))))
        elif name == "whole-record-refinement-fails":
            binding = surface["body"]["bind"]
            record = binding["expr"]["record"]
            [arg] = record["args"]
            assert arg == {"literal": {"value": {"integer": {"value": 1}}}}
            assert record["name"] == "con:43:0" and binding["ty"] == {
                "data": {"name": "data:43", "args": []}
            }
            arg["literal"]["value"]["integer"]["value"] = 0
            projection = dict(field=dict(
                ref=dict(owner="data:43", constructor="con:43:0", position=0, result="integer"),
                receiver=dict(var=dict(index=0))))
            binding["ty"] = dict(refined=dict(
                base=binding["ty"], predicate=dict(lt=dict(
                    left=dict(integer=dict(value=0)), right=projection))))
        else:
            inner = surface["body"]["last"]["expr"]["returnE"]["inner"]["call"]
            assert inner["labels"] == ["hi", "x", "lo"] and inner["positions"] == [1, 2, 0]
            inner["args"][0], inner["args"][2] = inner["args"][2], inner["args"][0]
        shared.write(files["corpus"], document)
        strict(files, target, name, "reject", typing_error([0, 1 if name.startswith("dependent") else 0, 1]))


def compare(args, rows, controls):
    args.directory.mkdir()
    shared.check_rust_rejections(rows, args.rust_log)
    lines = Counter(args.rust_log.read_text(encoding="utf-8").splitlines())
    for row in controls:
        rust = row["rust"]
        if rust["code"] is not None:
            line = f'{row["input"]}: ["{rust["code"]}"] at [{rust["start"]}, {rust["end"]})'
            assert lines[line] == 1, line
    got = shared.read(args.export / "rust-observed.json")
    assert [(r["name"], r["accepted"]) for r in got] == [
        (name, True) for name, _ in inputs(rows, controls)
    ]

    required, supplemental = Counter(), Counter()
    for row in rows:
        name = row["key"]["input"]
        directory = args.directory / name
        directory.mkdir()
        expected = row["lean"]
        if row["comparison"] == "matched":
            files = shared.documents(args.export, directory, name, name)
            required[check_acceptance(files, directory, name, args.solver)] += 1
            shared.compare_desugar(args.export, directory, name)
        else:
            assert expected["phase"] == "typing" and expected["reason"] == TYPING_ERROR
            files = shared.documents(args.export, directory, name, expected["material"],
                                     expected["body"], expected["definition"])
            strict(files, directory, name, "expectedRejection", typing_error(expected["path"]))
            required["expectedRejection"] += 1
    print(f"surfaceCheck required: {dict(required)}", flush=True)

    for name in (*CONTROLS, MAP_PARTIAL):
        directory = args.directory / name
        directory.mkdir()
        files = shared.documents(args.export, directory, name, name)
        check_argument_shapes(files, name)
        supplemental[check_acceptance(files, directory, name, args.solver)] += 1
    extra_negatives(args.export, args.directory)
    print(f"surfaceCheck supplemental: {dict(supplemental)}; independent rejections: 4", flush=True)
    return 0 if required == Counter(matched=7, expectedRejection=7) and supplemental["P1 candidate"] == 0 else 1



def compare_intervals(args):
    sys.path.insert(0, str(shared.REPO / "formal/tests"))
    from test_interval_exchange import Runner
    import interval_source_compare
    import interval_vm_compare

    args.directory.mkdir()
    executable = shared.BIN / "intervalDiff"
    ranges = args.directory / "range"
    ranges.mkdir()
    interval_source_compare.exercise(Runner(ranges, executable), args.range)
    summary = shared.read(ranges / "source-analysis-summary.json")
    assert summary["inputs"] == 11 and summary["comparedBodies"] == "65"
    assert summary["independentInputs"] == 60 and summary["rustLeanMatched"]
    assert summary["depthExcluded"] == summary["phaseDepth"] == "0" and summary["excluded"] == []
    print("interval range: 11 inputs; 65 bodies; 60 independent inputs; exclusions=0")

    vm = args.directory / "vm"
    vm.mkdir()
    result = interval_vm_compare.exercise(Runner(vm, executable), args.vm, args.cli)
    assert result["compared"] == 39 and result["excluded"] == 0 and result["operations"] == 80
    assert len(result["negativeCases"]) == 5
    [report] = shared.read(vm / "vm-closed.report.json")["inputs"]
    runs = {r["definition"]: r for r in result["runs"]}
    evaluations = {r["definition"]: r["actual"]["outcome"] for r in report["bodies"]}
    [observed] = shared.read(args.vm / "original/interval-observations.json")["inputs"]
    rust = {r["definition"]: r for r in observed["bodies"]}
    for width, normal, overflow in (
        ("integer", "matrixinteger", "overflow"),
        ("Integer8", "matrixs8", "signed8"),
        ("Integer16", "matrixs16", "signed16"),
        ("Integer32", "matrixs32", "signed32"),
        ("UnsignedInteger16", "matrixu16", "unsigned16"),
        ("UnsignedInteger32", "matrixu32", "unsigned32"),
        ("UnsignedInteger64", "matrixu64", "unsigned64"),
    ):
        ok, stop = "." + normal, "." + overflow
        assert evaluations[ok] == dict(returned={width: "1"}) and runs[ok]["exit"] == 0
        assert evaluations[stop] == dict(failed="overflow") and runs[stop]["exit"] == 1
        assert runs[stop]["errors"] == ["R0102"]
        assert rust[stop]["coverage"] == "Prepared" and not rust[stop]["unsupported"]
        flow = rust[stop]["value"]
        assert flow["mayFail"] is True and flow["integer"] == flow["returnedInteger"] == "bottom"
        assert set(flow["widths"].values()) == set(flow["returnedWidths"].values()) == {"bottom"}
        print(f"{width}: {normal}=returned 1; {overflow}=Stop/overflow/R0102; mayFail=true")
    print("interval VM: 39 definitions; 80 operations; exclusions=0; independent rejections=5")

def main():
    parser = argparse.ArgumentParser()
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("sources").add_argument("directory", type=Path)
    comparison = modes.add_parser("compare")
    for value in ("export", "directory", "solver", "rust_log"):
        comparison.add_argument(value, type=Path)
    intervals = modes.add_parser("intervals")
    for value in ("range", "vm", "directory", "cli"):
        intervals.add_argument(value, type=Path)
    args = parser.parse_args()
    if args.mode == "intervals":
        compare_intervals(args)
        return 0
    rows, controls = required_and_controls()
    if args.mode == "sources":
        prepare(args.directory, rows, controls)
        return 0
    return compare(args, rows, controls)


if __name__ == "__main__":
    sys.exit(main())
