"""O138〜O144 の固定入力を Rust と Lean の実入口で照合する。"""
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
    ("branch-and-short-circuit-facts", "E0474"),
    ("named-function-and-lambda-contracts", "E0474"),
    ("higher-order-contracts", "E0474"),
    ("permission-uses-and-target-membership", "E0519"),
    ("nonempty-list-is-usable", "E0474"),
    ("same-length-index-is-usable", "E0474"),
    ("logic-measure-and-target-membership", "E0470"),
)
TESTS = shared.REPO / "crates/benitoite/tests/desugar_export"
GROUP_D = Path(__file__).resolve().parents[1] / "r50-d.review-fix"
CONTROLS = {
    "branch-if": """function positive(x: Integer{v | 0 < v}) -> Unit
  ()
end function
function probe(x: Integer) -> Unit
  if x > 0 then positive(x: x) else () end if
end function""",
    "branch-or": """function positive(x: Integer{v | 0 < v}) -> Boolean
  return true
end function
function probe(x: Integer, b: Boolean{v | v = false and 0 < x}) -> Boolean
  return b or positive(x)
end function""",
    "branch-guard-and-constructor": """function positive(x: Integer{v | 0 < v}) -> Unit
  ()
end function
function probe(x: Integer, b: Boolean{v | v = true and 0 < x}, p: Option[Integer{v | 0 < v}]) -> Unit
  match p with
    case Option.Some(item) if b ->
      positive(x: x)
      positive(x: item)
    case _ -> ()
  end match
end function""",
    "contract-effects": """effect Audit
  function observe(value: Integer) -> Unit
end effect
function observed(x: Integer{v | 0 < v}) -> Integer{v | 0 < v} uses Audit
  observe(value: x)
  return x
end function
function apply(f: function(x: Integer{v | 0 < v}) -> Integer{v | 0 < v} uses Audit, x: Integer{v | 0 < v}) -> Integer{v | 0 < v} uses Audit
  return f(x: x)
end function
function probe(input: Integer{v | 0 < v}) -> Integer{v | 0 < v} uses Audit
  bind g <- lambda(x: Integer{v | 0 < v}) -> Integer{v | 0 < v} uses Audit
    return observed(x: x)
  end lambda
  return apply(f: g, x: input)
end function""",
    "higher-order-result-and-list": """function wide(x: Integer) -> Integer{v | 0 < v}
  return 1
end function
function callback() -> function(x: Integer{v | 0 < v}) -> Integer
  return wide
end function
function probe() -> List[function(x: Integer{v | 0 < v}) -> Integer]
  return [wide]
end function""",
    "range-variable": TESTS / "at-entry/range-variable.bnt",
    "at-open-io": """import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
function sample[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, pattern: String, path: String) -> String uses File.Read[R]
  bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
  return match checked with
    case Result.Ok(value) ->
      bind _ <- File.readTextIn(path: value)
      Scope.pathInValue(path: value)
    case Result.Error(_) -> "missing"
  end match
end function""",
    "open-range-top-envelope": """import Benitoite.Unofficial.Scope
function accept[range R: path](witness: Scope.PathIn[R], g: function(path: Scope.PathIn[R]) -> String) -> String
 return g(path: witness)
end function
function topPath(path: Scope.PathIn) -> String
 return Scope.pathInValue(path: path)
end function
function check[range R: path](witness: Scope.PathIn[R], next: function(path: Scope.PathIn[R]) -> String) -> String
 return accept(witness: witness, g: next)
end function""",
    "list-at-bare": TESTS / "entry-acceptance/list-at-bare.bnt",
    "contravariant-open-range-forward": TESTS / "entry-acceptance/contravariant-open-range-forward.bnt",
    "mixed-lambda-bounds": TESTS / "entry-acceptance/mixed-lambda-bounds.bnt",
    "nonempty-alias": """type NonEmpty[T] = List[T]{xs | 0 < List.length(xs)}
function head[T](xs: NonEmpty[T]) -> T
  return match xs with
    case [x, ..rest] -> x
  end match
end function
function use(xs: NonEmpty[Integer]) -> Integer
  return head(xs: xs)
end function
function main() -> Unit
  ()
end function""",
    "same-length-other-list": """import Benitoite.Unofficial.Range
function probe(xs: List[Integer], i: Integer, f: function(value: Integer) -> Integer) -> Integer
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind vs <- Range.indexValues(c)
      bind ys <- List.map(xs: vs, f: f)
      Range.getFrom(checked: c, ys: ys)
    case Result.Error(_) -> 0
  end match
end function""",
    "same-length-checked-projection": """import Benitoite.Unofficial.Range
function probe(xs: List[Integer], i: Integer) -> Unit
  match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind ys <- Range.indexValues(c)
      bind _: Integer <- Range.getFrom(checked: c, ys: ys)
      ()
    case Result.Error(_) -> ()
  end match
end function""",
    "finite-logic": """function plain(x: Integer{v | true}, r: Reference[Integer{v | true}]) -> Integer
  return x
end function
function probe(x: Integer{v | 0 < v and (v < 10 and true)}, r: Reference[Integer]) -> Unit
  bind n: Integer{v | 0 < v and v < 10} <- x
  bind k <- plain(x: n, r: r)
  ()
end function""",
    "contravariant-proof": """function probe(n: Integer, xs: List[Integer{v | v < n}], g: function(value: Integer{v | v < n + 1}) -> Integer) -> List[Integer]
  return List.map(xs: xs, f: g)
end function""",
    "branch-proof": """function positive(x: Integer{v | 0 < v}) -> Unit
  ()
end function
function probe(x: Integer) -> Unit
  if x > 1 then positive(x: x) else () end if
end function""",
    "target-widen-envelope": """import Benitoite.Unofficial.Scope
function narrow(value: Scope.PathIn["/data/**"]) -> Scope.PathIn["/data/**"]
  return value
end function
function main() -> Unit
  ()
end function""",
    "fixed-target-membership": """import Benitoite.Unofficial.Scope
function sample(path: String) -> Result[String, Scope.ScopeError]
  bind result <- Scope.checkPathIn(pattern: "/data/**", path: path)
  return match result with
    case Result.Ok(value) -> Result.Ok(Scope.pathInValue(path: value))
    case Result.Error(error) -> Result.Error(error)
  end match
end function
function main() -> Unit
  ()
end function""",
}


def required_and_controls():
    table = shared.read(shared.TABLE)
    obligations = {domain for domain, _ in DOMAINS}
    rows = [row for row in table["required"] if row["obligation"] in obligations]
    expected = [
        (domain, shared.key(domain + "-" + verdict), code if verdict == "reject" else None)
        for domain, code in DOMAINS
        for verdict in ("accept", "reject")
    ]
    assert [(r["obligation"], r["key"], r["rust"]["code"]) for r in rows] == expected
    for i, row in enumerate(rows):
        rejects = i % 2 == 1
        expected_status = "rejected" if rejects else "accepted"
        assert row["rust"]["status"] == row["lean"]["status"] == expected_status
        assert row["comparison"] == ("expectedRejection" if rejects else "matched")
        assert row["lean"]["exit"] == int(rejects)
    controls = [row for row in table["controls"] if row["obligation"] in obligations]
    return rows, controls


def inputs(rows, controls):
    sources = [(r["key"]["input"], r["source"]) for r in rows[::2]]
    sources.extend((r["input"], r["source"]) for r in controls if r["rust"]["code"] is None)
    sources.extend((name, src.read_text(encoding="utf-8") if isinstance(src, Path) else src)
                   for name, src in CONTROLS.items())
    assert len(sources) == len(dict(sources))
    return sources


def prepare(directory, rows, controls):
    directory.mkdir()
    entries = []
    for name, source in inputs(rows, controls):
        (directory / (name + ".bnt")).write_text(source, encoding="utf-8")
        entries.append(dict(name=name, accepted=True))
    shared.write(directory / "cases.json", entries)
    print(f"Rust comparison sources: {len(entries)}")


OPTIONS = ["--proof-multiplier", "10", "--proof-steps", "100000"]
TYPING = "type or certificate check failed"
ACCEPT = {"ok": True}
BRANCH_AND = "branch-and-short-circuit-facts-accept"
REQUIRED_RESPONSES_USED = {
    "branch-proof": 2,
    "mixed-lambda-bounds": 1,
    "contravariant-proof": 1,
}


def tagged(value, tag):
    if isinstance(value, dict):
        if tag in value:
            yield value[tag]
        for child in value.values():
            yield from tagged(child, tag)
    elif isinstance(value, list):
        for child in value:
            yield from tagged(child, tag)


def var(index):
    return {"var": {"index": index}}


def integer(value):
    return {"integer": {"value": value}}


def pred(tag, left, right):
    return {tag: {"left": left, "right": right}}


def boolean_fact(value, left):
    return {"compare": {"sort": "boolean", "operation": "eq", "left": left,
                        "right": {"boolean": {"value": value}}}}


def check_queries(name, rows):
    if name in (BRANCH_AND, "branch-or"):
        truth = name == BRANCH_AND
        assert len(rows) == 2
        for row in rows:
            assert (row["path"], row["index"]) == ([0, 1, 1, 0, 0], 1 if truth else 2)
            assert row["sorts"] == ["boolean", "boolean", "integer"]
            assert row["premises"][:4] == [
                boolean_fact(truth, var(0)), pred("lt", integer(0), var(2)),
                boolean_fact(truth, var(1)), pred("lt", integer(0), var(2)),
            ]
            assert row["goal"] == pred(
                "and", boolean_fact(truth, {"boolean": {"value": truth}}),
                pred("lt", integer(0), var(2)),
            )
    elif name == "branch-proof":
        assert Counter((tuple(row["path"]), row["index"]) for row in rows) == {
            ((0, 1, 1, 0), 1): 1, ((0, 1, 1, 0), 2): 1,
            ((0, 1, 1, 0, 1, 0, 1), 0): 6,
        }
        for row in rows:
            if row["index"] == 0:
                assert row["sorts"] == ["integer"]
                premises = row["premises"]
                assert premises[:2] == [
                    pred("le", integer(-(2**63)), var(0)),
                    pred("le", var(0), integer(2**63 - 1)),
                ]
                if len(premises) == 3:
                    [condition] = tagged(premises[2], "or")
                    assert condition["left"]["and"]["right"] == pred("lt", integer(1), var(0))
                else:
                    assert len(premises) == 2
                assert row["goal"] == pred("lt", integer(0), var(0))
            else:
                assert row["sorts"] == ["boolean", "integer"]
                assert row["premises"][-1] == boolean_fact(row["index"] == 1, var(0))
    elif name in ("contravariant-proof", "mixed-lambda-bounds"):
        assert len(rows) == 6
        for row in rows:
            assert row["index"] == 0
            if name == "contravariant-proof":
                assert row["path"] == [0, 0, 1, 0, 0, 3]
                assert row["sorts"] == ["integer", "list", "integer"]
                assert row["premises"][0] == pred("lt", var(0), var(2))
                assert row["goal"] == pred("lt", var(0), pred("add", var(2), integer(1)))
            else:
                assert row["path"] == [0, 3, 1, 0, 2, 3, 0]
                assert row["sorts"] == ["integer", "integer"]
                assert row["premises"][0] == pred("lt", var(0), var(1))
                assert row["premises"][-2:] == [
                    pred("le", integer(0), var(1)), pred("le", var(1), integer(0))
                ]
                assert row["goal"] == pred("lt", var(0), integer(0))


def check_acceptance(files, directory, name, solver):
    docs = [files[k] for k in ("corpus", "builtins", "stdlib")]
    query_dir = directory / "queries-1"
    result, report = shared.surface(files, directory, name, "collect",
                                    ["--write-queries", query_dir, *OPTIONS])
    if result.returncode == 2 and not report.exists():
        message = result.stderr.decode().strip()
        assert message.startswith("surfaceCheck: "), (name, message)
        print(f"{name}: P1 candidate; preparation failed; exit=2; {message}", flush=True)
        return "P1 candidate"
    refs = []
    count = 0
    for round_ in range(1, 4):
        assert result.returncode in (0, 1) and report.is_file(), (name, result)
        observed = shared.surface_report(report, name)
        outcome = observed["result"]
        exchange = observed["proofExchange"]
        basis = exchange["basis"]
        assert basis["key"] == shared.key(name)
        assert basis["entry"] == dict(mode="program", target=None, variant="original")
        assert basis["proofMultiplier"] == 10
        assert basis["proofSteps"] == dict(value=100000, source="--proof-steps")
        for field, doc in zip(("corpusSha256", "builtinsSha256", "stdlibSha256"), docs):
            assert basis[field] == shared.fingerprint(doc, directory)["sha256"]
        assert exchange["round"] == max(1, len(refs))
        if result.returncode == 1:
            assert exchange["stage"] == "failed" and exchange["reason"], (name, exchange)
            print(f"{name}: P1 candidate; exit=1; {outcome}; {exchange['reason']}", flush=True)
            return "P1 candidate"

        assert exchange["reason"] is None
        query = query_dir / "queries.json"
        if exchange["stage"] == "rechecked":
            assert refs and outcome == ACCEPT and exchange["nextRound"] is None
            assert not query.exists()
            [finished] = shared.read(query_dir / "index.json")["runs"]
            assert finished == dict(basis=basis, rounds=[])
            assert all(exchange[field] == [] for field in (
                "rejectedCertificates", "aboveProductionLimit", "comparisonLimitExceeded"
            ))
            dispositions = Counter(row["status"] for row in exchange["responses"])
            assert sum(dispositions.values()) == count
            if name in REQUIRED_RESPONSES_USED:
                assert dispositions["used"] == REQUIRED_RESPONSES_USED[name], (name, dispositions)
            print(f"{name}: matched; queries={count}; responses={dict(dispositions)}", flush=True)
            return "matched"

        assert exchange["stage"] == "collected", (name, exchange)
        material = shared.read(query)
        assert material["basis"] == basis and material["round"] == round_
        queries = material["queryRows"]
        if round_ == 1:
            check_queries(name, queries)
        if not queries:
            assert not refs and outcome == ACCEPT
            print(f"{name}: matched; queries=0", flush=True)
            return "matched"

        assert round_ <= 2, (name, "proof response round limit")
        response = directory / f"responses-{round_}.json"
        run = shared.command(solver, [*docs, query, response], directory, f"answer-{round_}")
        assert run.returncode == 0, (name, run.returncode, run.stderr)
        answers = shared.read(response)
        query_ref = shared.fingerprint(query, directory)
        assert answers["basis"] == basis and answers["round"] == round_
        assert answers["queriesSha256"] == query_ref["sha256"]
        assert len(answers["responses"]) == len(queries)
        count += len(queries)
        refs.append(dict(round=round_, queries=query_ref,
                         responses=shared.fingerprint(response, directory)))
        index = directory / f"answer-index-{round_}.json"
        shared.write(index, dict(version=1, runs=[dict(basis=basis, rounds=refs)]))
        query_dir = directory / f"queries-{round_ + 1}"
        result, report = shared.surface(
            files, directory, name, f"recheck-{round_}",
            ["--read-answers", index, "--write-queries", query_dir,
             "--write-certificates", directory / f"certificates-{round_}", *OPTIONS],
        )
    raise AssertionError((name, "proof replay did not settle"))


def check_rejection(files, directory, name, path, reason=TYPING):
    result, report = shared.surface(files, directory, name, "reject")
    assert result.returncode == 1, (name, result.returncode, result.stderr)
    expected = dict(ok=False, error=dict(reason=reason, path=path))
    actual = shared.surface_report(report, name)["result"]
    assert actual == expected, (name, actual, expected)
    print(f"{name}: expectedRejection; exit=1; {actual}", flush=True)


def check_rust(rows, controls, export, rust_log):
    observed = shared.read(export / "rust-observed.json")
    assert [(row["name"], row["accepted"], row["diagnostics"]) for row in observed] == [
        (name, True, []) for name, _ in inputs(rows, controls)
    ]
    shared.check_rust_rejections(rows, rust_log)
    lines = Counter(rust_log.read_text(encoding="utf-8").splitlines())
    for row in controls:
        rust = row["rust"]
        if rust["code"] is not None:
            line = f'{row["input"]}: ["{rust["code"]}"] at [{rust["start"]}, {rust["end"]})'
            assert lines[line] == 1, line


RANGE = {"rvar": 0}
FILE_READ = {"name": {"ix": RANGE, "value": "IO.File.Read"}}
AUDIT = [{"name": {"ix": {"fixed": "top"}, "value": "effect:43"}}]
COVERAGE = {
    "nonempty-list-is-usable-accept", "branch-guard-and-constructor", "nonempty-alias",
    "fixed-target-membership",
}


def check_shape(name, files, export, directory):
    [program] = shared.read(files["corpus"])["inputs"]
    if name in ("at-open-io", "permission-uses-and-target-membership-accept"):
        sample = shared.named_definition(program, "sample")
        for version, head in (("surface", "primName"), ("core", "prim")):
            tree = sample[version]
            assert tree["header"]["rangeParams"] == ["path"]
            assert tree["header"]["eff"] == [FILE_READ]
            [io] = [p for p in tagged(tree["body"], head)
                    if p["name"] == "Benitoite.IO.File.readTextIn"]
            assert io["ranges"] == [RANGE]
        observation = dict(io=io, effect=FILE_READ)
        if name == "at-open-io":
            binding = sample["surface"]["body"]["bind"]
            check = binding["expr"]["call"]
            assert check["callee"]["primName"]["name"] == "Scope.checkPathInAt"
            assert check["callee"]["primName"]["ranges"] == [RANGE]
            assert check["positions"] == [0, 1, 2]
            assert check["args"] == [{"local": {"index": n}} for n in (2, 1, 0)]
            match = binding["rest"]["last"]["expr"]["returnE"]["inner"]["matchE"]
            assert match["scrutinee"] == {"local": {"index": 0}}
            [ok, _] = match["arms"]
            discard = ok["mk"]["body"]["discard"]
            read_call = discard["expr"]["call"]
            projection = discard["rest"]["last"]["expr"]["call"]
            assert read_call["args"] == projection["args"] == [{"local": {"index": 0}}]
            assert projection["callee"]["primName"]["ranges"] == [RANGE]
            spec = importlib.util.spec_from_file_location("check_at", TESTS / "check_at.py")
            at = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(at)
            [dedicated] = shared.read(export / name / "at-core.json")
            [dedicated_call] = at.check_pair(sample["core"], dedicated["core"])
            occurrence = dedicated_call["checkAt"]
            assert occurrence["index"] == RANGE
            assert [occurrence[k] for k in ("bases", "pattern", "input")] == [
                var(2), var(1), var(0)
            ]
            observation["at"] = occurrence
            print(f"{name}: same Ok path, bases=2, pattern=1, input=0", flush=True)
        shared.write(directory / "io-observation.json", observation)
        print(f"{name}: IO ranges=[rvar 0] before widening", flush=True)
    elif name == "contravariant-open-range-forward":
        check = shared.named_definition(program, "check")["surface"]
        expected = {"opaqueApp": {"name": "Scope.PathIn", "args": [], "ix": RANGE}}
        witness, callback = check["header"]["params"]
        assert witness == expected and callback["fn"]["params"] == [expected]
        [call] = list(tagged(check["body"], "call"))
        assert call["args"] == [{"local": {"index": 1}}, {"local": {"index": 0}}]
        assert call["positions"] == [0, 1] and call["callee"]["funName"]["ranges"] == [RANGE]
        print(f"{name}: callback argument and witness retain rvar 0", flush=True)
    elif name == "contract-effects":
        probe = shared.named_definition(program, "probe")["surface"]
        apply = shared.named_definition(program, "apply")["surface"]
        observed = shared.named_definition(program, "observed")["surface"]
        [lam] = list(tagged(probe["body"], "lam"))
        assert lam["eff"] == apply["header"]["params"][0]["fn"]["eff"] == AUDIT
        assert probe["header"]["eff"] == observed["header"]["eff"] == AUDIT
        assert lam["params"] == observed["header"]["params"]
        assert lam["ret"] == observed["header"]["ret"]
        print(f"{name}: named function and lambda retain parameter, result and Audit", flush=True)
    elif name == "finite-logic":
        plain = shared.named_definition(program, "plain")["surface"]
        probe = shared.named_definition(program, "probe")["surface"]
        integer_type = {"base": {"name": "Integer"}}
        reference = {"reference": {"elem": integer_type}}
        assert plain["header"]["params"] == [integer_type, reference]
        source, target = probe["header"]["params"]
        assert target == reference and source["refined"]["base"] == integer_type
        assert source["refined"]["predicate"] == pred(
            "and", pred("lt", integer(0), var(0)), pred("lt", var(0), integer(10)),
        )
        print(f"{name}: flattened conjunction and true erased, invariant Reference equal",
              flush=True)
    if name in COVERAGE:
        shared.compare_coverage(files, directory, name, {"matches": 1, "bindings": 0})


NEGATIVES = {
    "branch-facts-do-not-escape": ("branch-if", "probe", [0, 1, 1]),
    "callback-wrong-name": ("higher-order-result-and-list", "callback", [0, 1, 1]),
    "callback-extra-effect": ("contract-effects", "apply", [0, 2, 1]),
    "open-range-top-callback": ("open-range-top-envelope", "check", [0, 2, 1]),
    "nonempty-tail-may-be-empty": ("nonempty-list-is-usable-accept", "use", [0, 0, 1]),
    "list-at-outside": ("list-at-bare", "main", [0, 0, 1]),
    "broader-target-does-not-narrow": ("target-widen-envelope", "narrow", [0, 0, 1]),
}


def variant(program, definition, name):
    source = shared.named_definition(program, definition)["surface"]
    body = source["body"]
    if name == "branch-facts-do-not-escape":
        branch = body["last"]["expr"]["ite"]
        assert branch["no"] == {"last": {"expr": "unit"}}
        source["body"] = {"seq": {"expr": body["last"]["expr"], "rest": branch["yes"]}}
    elif name == "callback-wrong-name":
        callback = source["header"]["ret"]["fn"]
        assert callback["names"] == ["x"]
        callback["names"] = ["other"]
    elif name == "callback-extra-effect":
        callback = source["header"]["params"][0]["fn"]
        assert callback["eff"] == AUDIT
        callback["eff"] = []
    elif name == "open-range-top-callback":
        [call] = list(tagged(body, "call"))
        assert call["labels"] == ["witness", "g"]
        assert call["args"] == [{"local": {"index": 1}}, {"local": {"index": 0}}]
        top = shared.named_definition(program, "topPath")["surface"]["header"]
        assert top["params"] == [{"opaqueApp": {
            "name": "Scope.PathIn", "args": [], "ix": {"fixed": "top"}
        }}]
        assert call["callee"]["funName"]["ranges"] == [RANGE]
        call["args"][1] = {"funName": {"name": "fn:44", "tys": [], "effs": [], "ranges": []}}
    elif name == "nonempty-tail-may-be-empty":
        [match] = list(tagged(body, "matchE"))
        [ok, _] = match["arms"]
        tail = ok["mk"]["body"]["bind"]["rest"]["bind"]
        assert tail["expr"]["call"]["labels"] == ["value"]
        assert tail["ty"] == {"list": {"elem": {"base": {"name": "Integer"}}}}
        length = {"measure": {"operation": "listLength", "argument": var(0)}}
        tail["ty"] = {"refined": {"base": tail["ty"], "predicate": pred("lt", integer(0), length)}}
    elif name == "broader-target-does-not-narrow":
        target = source["header"]["ret"]["opaqueApp"]
        assert target["name"] == "Scope.PathIn" and target["args"] == []
        pattern = target["ix"]["fixed"]["path"]
        assert pattern == {"tree": ["data"]}
        target["ix"]["fixed"]["path"] = {"exact": ["data", "a"]}
    else:
        assert name == "list-at-outside"
        args = body["bind"]["expr"]["call"]["args"]
        assert args[1] == {"literal": {"value": integer(1)}}
        args[1] = {"literal": {"value": integer(2)}}


def supplemental_rejections(export, directory):
    for name, (material, definition, path) in NEGATIVES.items():
        target = directory / name
        target.mkdir()
        files = shared.documents(export, target, name, material)
        corpus = shared.read(files["corpus"])
        [program] = corpus["inputs"]
        variant(program, definition, name)
        shared.write(files["corpus"], corpus)
        check_rejection(files, target, name, path)
        if name == "open-range-top-callback":
            q = target / "queries-1"
            result, report = shared.surface(files, target, name, "collect-reject",
                                            ["--write-queries", q, *OPTIONS])
            observed = shared.surface_report(report, name)
            exchange = observed["proofExchange"]
            assert result.returncode == 1 and observed["result"]["ok"] is False
            assert exchange["stage"] == "failed", exchange
            assert exchange["reason"] == "incomplete certificate query collection"
            observations = exchange["observations"]
            assert len(observations) == 6
            assert all((o["stage"], o["reason"], o["path"]) ==
                       ("formation", "type formation failed", path) for o in observations)
            material = shared.read(q / "queries.json")
            assert material["basis"] == exchange["basis"] and material["round"] == 1
            assert material["queryRows"] == []
            print(f"{name}: six formation failures; C2 queryRows=0; no C3 response", flush=True)


def open_at_coverage(files, directory):
    report = directory / "coverage-report.json"
    result = shared.command(shared.BIN / "coverageProgramDiff",
                            [files["coverage"], files["builtins"], report],
                            directory, "coverage")
    if result.returncode == 2 and not report.exists():
        reason = result.stderr.decode().strip()
        assert reason == "coverageProgramDiff: range variable outside declaration", reason
        print(f"at-open-io: coverage mismatch; exit=2; {reason}", flush=True)
        return 1
    data = shared.read(report)
    assert result.returncode == 0 and data["inputs"] == data["matched"] == 1, data
    assert data["matches"] == dict(cases=1, matched=1, mismatched=0,
                                   outOfScope=0, fuelExhausted=0), data
    assert data["bindings"] == dict(cases=0, matched=0, mismatched=0,
                                    outOfScope=0, fuelExhausted=0), data
    print(f"at-open-io: {result.stdout.decode().strip()}", flush=True)
    return 0


def compare(args, rows, controls):
    args.directory.mkdir()
    prepare_sources = inputs(rows, controls)
    check_rust(rows, controls, args.export, args.rust_log)
    required = Counter()
    for row in rows:
        name = row["key"]["input"]
        directory = args.directory / name
        directory.mkdir()
        if row["comparison"] == "expectedRejection":
            expected = row["lean"]
            assert expected["phase"] == "typing"
            files = shared.documents(args.export, directory, name, expected["material"],
                                     expected["body"], expected["definition"])
            check_rejection(files, directory, name, expected["path"], expected["reason"])
            required["expectedRejection"] += 1
        else:
            files = shared.documents(args.export, directory, name, name)
            status = check_acceptance(files, directory, name, args.solver)
            required[status] += 1
            if status == "matched":
                check_shape(name, files, args.export, directory)
                shared.compare_desugar(args.export, directory, name)
    assert sum(required.values()) == 14 and required["expectedRejection"] == 7
    print(f"surfaceCheck required: {dict(required)}", flush=True)

    supplemental = Counter()
    coverage_mismatches = 0
    for name, _ in prepare_sources[7:]:
        directory = args.directory / name
        directory.mkdir()
        files = shared.documents(args.export, directory, name, name)
        status = check_acceptance(files, directory, name, args.solver)
        supplemental[status] += 1
        if status == "matched":
            check_shape(name, files, args.export, directory)
            if name == "at-open-io":
                shared.compare_desugar(args.export, directory, name)
                coverage_mismatches += open_at_coverage(files, directory)
    supplemental_rejections(args.export, args.directory)
    print(f"surfaceCheck supplemental: {dict(supplemental)}; "
          f"independent rejections={len(NEGATIVES)}; coverage mismatches={coverage_mismatches}",
          flush=True)
    return int(required != Counter(matched=7, expectedRejection=7)
               or supplemental["P1 candidate"] > 0 or coverage_mismatches > 0)


def main():
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest="mode", required=True)
    sources = subcommands.add_parser("sources")
    sources.add_argument("directory", type=Path)
    check = subcommands.add_parser("compare")
    for name in ("export", "directory", "solver", "rust_log"):
        check.add_argument(name, type=Path)
    args = parser.parse_args()
    rows, controls = required_and_controls()
    if args.mode == "sources":
        prepare(args.directory, rows, controls)
    else:
        sys.exit(compare(args, rows, controls))


if __name__ == "__main__":
    main()
