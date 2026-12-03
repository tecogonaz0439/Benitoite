#!/usr/bin/env python3
"""型検査で採った義務と、共通の writer の束縛の型を突き合わせる。"""

import argparse
from collections import Counter, defaultdict
from functools import lru_cache
import gzip
from hashlib import sha256
import json
from pathlib import Path
import re


PREFIX = "binding-inventory "
LOCAL_VALUE = re.compile(r"Var\(Local\(BindingId\(([0-9]+)\)\)\)")
PLAIN_INTEGER = "Con(Builtin(BuiltinTypeId(0)), [], RangeIndex(None))"
LEAFLESS_UNCONFIRMED = "leafless from matches a created relation type without a located source"


def rows(path):
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            yield json.loads(line)


def read_trace(path):
    inputs = {}
    current = None
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            if not line.startswith(PREFIX):
                raise ValueError(f"unexpected trace output: {line[:300]}")
            row = json.loads(line[len(PREFIX):])
            if row["event"] == "input":
                key = row["key"]
                if key in inputs:
                    raise ValueError(f"duplicate trace input {key}")
                current = inputs[key] = []
            elif current is not None:
                current.append(row)
    return inputs


def relation_key(row):
    if "binding" in row:
        return "binding", row["binding"]
    return "slot", row["call"], row["index"]


def relation_events(events):
    creations = defaultdict(list)
    attempts = []
    final = {}
    pending = None
    for row in events:
        event = row["event"]
        if event in ("binding", "slot"):
            key = relation_key(row)
            if row not in creations[key]:
                creations[key].append(row)
        elif event == "attempt":
            pending = dict(row, leaves={"type": [], "value": []})
            attempts.append(pending)
        elif event in ("route", "leaf", "selected"):
            # writer の前処理も判定を呼ぶ。その経路に、型検査の義務番号はない。
            if pending is not None:
                if "selected" in pending:
                    raise ValueError(f"route after selected attempt {pending['number']}")
                if event == "route":
                    pending["route"] = row["name"]
                elif event == "leaf":
                    pending["leaves"][pending["route"]].append(row)
                else:
                    pending["selected"] = row
                    pending = None
        elif event == "result":
            number = row["number"]
            if number in final:
                raise ValueError(f"duplicate result number {number}")
            if pending is not None:
                raise ValueError(f"incomplete attempt at {number}")
            if any(a["number"] != number or a["owner"] != row["owner"] for a in attempts):
                raise ValueError(f"attempt outside result {number}")
            chosen = next(
                (a for a in reversed(attempts) if a["selected"]["accepted"]), None
            )
            if row["accepted"] and chosen is not None:
                leaf = chosen["leaves"][chosen["selected"]["name"]]
                if len(leaf) != row["leaves"]:
                    raise ValueError(f"leaf number differs at {number}")
                final[number] = (row, chosen, leaf)
            else:
                if row["accepted"] and (attempts or row["leaves"]):
                    raise ValueError(f"no accepted attempt at {number}")
                final[number] = (row, None, [])
            attempts = []
        else:
            raise ValueError(f"unknown trace event {event}")
    if pending is not None or attempts:
        raise ValueError("unterminated refinement attempt")
    return creations, final


def conjunctions(p):
    if set(p) == {"and"}:
        return conjunctions(p["and"]["left"]) + conjunctions(p["and"]["right"])
    return [p]


def compare(expected, written):
    if expected == written:
        return "present"
    if set(expected) != {"refined"}:
        return "unconfirmed"
    if set(written) != {"refined"}:
        return "missing" if written == expected["refined"]["base"] else "unconfirmed"
    if expected["refined"]["base"] != written["refined"]["base"]:
        return "unconfirmed"
    have = conjunctions(written["refined"]["predicate"])
    wanted = conjunctions(expected["refined"]["predicate"])
    return "present" if all(p in have for p in wanted) else "missing"


DIRECT_HEADS = {"funName", "funDicts", "methName", "primName", "externalName", "opName", "opDicts"}
SCALAR_VALUES = {"local", "literal", "negInt", "negFloat", "negDecimal",
                 "negInteger8", "negInteger16", "negInteger32", "negFloat32", "nullCon"}
RULE_PREFIX = "formal/Benitoite/Release/Refinement/Surface/"
REBUILD_RULE = RULE_PREFIX + "CheckValueBinding.lean::bindingAt?"
DIRECT_RULE = RULE_PREFIX + "Desugar.lean::Exprs.argPlan"
PIPE_RULE = RULE_PREFIX + "CheckInfer.lean::inferPipeFuel"
CONSTANT_RULE = RULE_PREFIX + "CheckInfer.lean::inferExprFuel.constE"


def constructor(value):
    if isinstance(value, dict) and len(value) == 1:
        return next(iter(value))
    return None


def at(body, path):
    for part in path:
        body = body[part]
    return body


def as_value(expr, *, argument=False):
    tag = constructor(expr)
    while tag == "paren":
        expr = expr[tag]["inner"]
        tag = constructor(expr)
    if expr == "unit" or tag in SCALAR_VALUES:
        return True
    return argument and tag == "list" and all(as_value(e) for e in expr["list"]["elems"])


def slot_position(input_row, owner, rel):
    """元位置と実際の writer の子を両方照合し、値渡しの分岐まで特定する。"""
    surfaces = input_row.get("surfaces", {})
    expressions = input_row.get("expressions", {})
    body = surfaces.get(str(owner))
    positions = expressions.get(str(owner))
    if body is None or positions is None:
        raise ValueError("no surface body or expression origins for slot owner")
    parents = [x["path"] for x in positions if x["node"] == rel["call"]]
    if len(parents) != 1:
        raise ValueError("slot parent is missing or has several surface positions")
    path, = parents
    expression = at(body, path)
    tag = constructor(expression)
    index = rel["index"]
    direct = False
    rule = REBUILD_RULE
    # パイプの左辺は先に評価する。右辺の呼び出しに挿入した場合も、
    # 左辺の型は右辺の args ではなく同じ pipe の lhs から作る。
    pipe_rhs = path[-2:] == ["pipe", "rhs"]
    if tag == "pipe" or (pipe_rhs and index == 0 and tag in {"conCall", "call"}):
        if index != 0 or not rel["kind"].startswith("CallArg { index: "):
            raise ValueError("pipe operand is not the inserted call slot")
        if pipe_rhs and tag == "call" and 0 in expression["call"]["positions"]:
            raise ValueError("pipe call already has an explicit argument at position zero")
        arg_path = [*path, "pipe", "lhs"] if tag == "pipe" else [*path[:-1], "lhs"]
        rule = PIPE_RULE
    elif tag == "list":
        if rel["kind"] != "ListElement":
            raise ValueError("slot kind differs from written list")
        arg_path = [*path, tag, "elems", index]
        # 括弧は argValueOf? の判定を変えない。
        outer = path
        while outer[-2:] == ["paren", "inner"]:
            outer = outer[:-2]
        if outer[-3:-1] == ["call", "args"]:
            call_path = outer[:-3]
            call = at(body, call_path)["call"]
            direct = (call_path[-2:] != ["pipe", "rhs"]
                      and constructor(call["callee"]) in DIRECT_HEADS
                      and as_value(call["args"][outer[-1]], argument=True))
    elif tag in {"conCall", "record", "recordUpdate", "call"}:
        parent = expression[tag]
        if tag == "conCall":
            source_index = index - 1 if pipe_rhs else index
        else:
            indices = [i for i, param in enumerate(parent["positions"]) if param == index]
            if len(indices) != 1:
                raise ValueError("slot has no unique argument in surface positions")
            source_index, = indices
        arg_path = [*path, tag, "args", source_index]
        if tag == "call":
            direct = (not pipe_rhs and constructor(parent["callee"]) in DIRECT_HEADS
                      and as_value(parent["args"][source_index], argument=True))
        if pipe_rhs:
            rule = PIPE_RULE
    else:
        raise ValueError(f"no slot rule for surface constructor {tag!r}")
    operand = at(body, arg_path)
    matches = [x for x in positions if x["path"] == arg_path and x["span"] == rel["span"]]
    if len(matches) != 1:
        raise ValueError("written operand does not match the slot's source position")
    if not as_value(operand, argument=direct and tag == "call"):
        raise ValueError("written operand does not provide the recorded slot value")
    return dict(path=arg_path, operand=operand, node=matches[0]["node"], parent=tag,
                rule=DIRECT_RULE if direct else rule, direct=direct)


def same_creation(rows):
    if len(rows) == 1:
        return rows[0]
    # 同じ呼出しを引数の制約と実引数の義務の両方が記録することがある。
    # 番号の基点だけが違い、位置・項・元の型・作成した型まで同じ時に限り一件にする。
    first = rows[0]
    if first["event"] != "slot":
        return None
    kind = first["kind"]
    index = first["index"]
    expected = {f"CallArg {{ index: {index} }}", f"CallArg {{ index: {index + 1} }}"}
    if {row["kind"] for row in rows} == expected and all(
        dict(row, kind=kind) == first for row in rows
    ):
        return first
    return None


def source_identity(row, body):
    return (row["group"], row["key"], row["sha256"], body["name"], tuple(body["span"]),
            tuple(row["exchangeSha256"]), f"fn:{body['owner']}")


def entry_evidence(row, owners, subjects, accepted):
    for owner in subjects:
        identity = source_identity(row, owners[owner])
        if identity in accepted:
            return accepted[identity]
    return None


def constant_names(expr):
    pending = [expr]
    names = set()
    while pending:
        node = pending.pop()
        if isinstance(node, dict):
            if constructor(node) == "constName":
                names.add(node["constName"]["name"])
            else:
                pending.extend(node.values())
        elif isinstance(node, list):
            pending.extend(node)
    return names


def constant_consumers(surfaces, owners, target):
    # Lean は参照箇所へ .constE を展開し、参照した本体の検査の中で初期化式を検査する。
    refs = {f"const:{owner}": constant_names(surfaces[str(owner)])
            for owner, b in owners.items() if b.get("constant") and str(owner) in surfaces}
    users = []
    for owner, body in owners.items():
        if not body.get("constant") and str(owner) in surfaces:
            pending = list(constant_names(surfaces[str(owner)]))
            seen = set()
            while pending:
                name = pending.pop()
                if name == target:
                    users.append(owner)
                    break
                if name not in seen:
                    seen.add(name)
                    pending.extend(refs[name])
    return users


def leafless_sources(outcome, attempt, from_ty, creations, slots):
    # 葉のない採否には証明の前提がないため、文脈の型だけで使用とはしない。
    matches = set(slots.get((tuple(outcome["span"]), outcome["kind"], from_ty), ()))
    value = outcome["value"]
    local = LOCAL_VALUE.fullmatch(value) if value is not None else None
    if local:
        source = ("binding", int(local[1]))
        if any(rel["type"] == from_ty for rel in creations.get(source, ())):
            matches.add(source)
    context = outcome["recordedContext"] if attempt is None else attempt["context"]
    if not matches:
        for entry in context:
            if "fact" not in entry and entry["type"] == from_ty:
                source = relation_key(entry)
                if any(rel["type"] == from_ty for rel in creations.get(source, ())):
                    matches.add(source)
    return matches


def evidence_doc(root, ref):
    path = (root / ref["path"]).resolve(strict=True)
    if not path.is_relative_to(root.resolve()):
        raise ValueError("acceptance evidence is outside its manifest directory")
    b = path.read_bytes()
    if path.suffix == ".gz":
        b = gzip.decompress(b)
    if sha256(b).hexdigest() != ref["sha256"]:
        raise ValueError(f"acceptance report SHA-256 differs: {ref['path']}")
    return json.loads(b)


def batch_entry_for(corpus, pair, body):
    inputs = [x for x in corpus["inputs"] if x["group"] == pair["group"] and x["name"] == pair["input"]]
    if len(inputs) != 1:
        raise ValueError(f"expected one prepared input: {pair}")
    item, = inputs
    surfaces = [x["scope"]["inScope"]["surface"] for x in item["definitions"]
                if x["name"].rpartition(" (")[2] == body + ")" and "inScope" in x["scope"]]
    if len(surfaces) != 1:
        raise ValueError(f"expected one prepared body: {pair} {body}")
    surface, = surfaces
    owner, method = surface["implementation"], surface["method"]
    if owner is None and method is None:
        return dict(mode="definition", target=body, variant="normalized")
    # SurfaceCheckAll はメソッド単位でなく実装の全メソッドを検査する。
    # 上位辞書の行、別実装の同名メソッド、重複した定義は証拠に使わない。
    if (not isinstance(owner, str) or not owner.startswith("impl:")
        or not isinstance(method, str) or not method.startswith("meth:")
        or sum(x["name"] == owner for x in item["impls"]) != 1
        or sum((s["implementation"], s["method"]) == (owner, method)
               for x in item["definitions"] if "inScope" in x["scope"]
               for s in (x["scope"]["inScope"]["surface"],)) != 1):
        raise ValueError(f"expected one method in its prepared implementation: {pair} {body}")
    return dict(mode="implementation", target=owner, variant="normalized")


def acceptances(path):
    if path is None:
        return {}
    return acceptance_rows(path.parent, json.loads(path.read_bytes()))


def acceptance_identity(row):
    return (row["group"], row["key"], row["sourceSha256"], row["owner"],
            tuple(row["declaration"]), tuple(row["exchangeSha256"]), row["formalName"])


def collected_acceptances(manifest):
    # 取りまとめが全原報告を照合した目録だけを、葉なしの義務に使う。
    if manifest is None:
        return {}
    path, expected = manifest
    data = Path(path).read_bytes()
    if sha256(data).hexdigest() != expected:
        raise ValueError("collected acceptance manifest SHA-256 differs")
    evidence = {}
    for row in json.loads(data):
        key = acceptance_identity(row)
        if row["entry"] != "surfaceCheck+surfaceCheckAll" or key in evidence:
            raise ValueError(f"unexpected collected acceptance for {key}")
        evidence[key] = row
    return evidence


def acceptance_rows(root, rows):
    @lru_cache(maxsize=8)
    def report(name, fingerprint):
        return evidence_doc(root, dict(path=name, sha256=fingerprint))

    evidence = {}
    for row in rows:
        if row["entry"] != "surfaceCheck+surfaceCheckAll":
            raise ValueError(f"unsupported evidence entry: {row['entry']}")
        refs = row["reports"]
        summary, program, batch = (
            report(refs[name]["path"], refs[name]["sha256"])
            for name in ("summary", "program", "batch")
        )
        pair = dict(group=row["group"], input=row["key"])
        body = row["formalName"]
        batch_entry = dict(mode="definition", target=body, variant="normalized")
        if "preparedCorpus" in refs:
            ref = refs["preparedCorpus"]
            if ref["sha256"] != row["preparedExchangeSha256"][0]:
                raise ValueError(f"prepared corpus SHA-256 differs: {pair} {body}")
            batch_entry = batch_entry_for(report(ref["path"], ref["sha256"]), pair, body)
        matched = [x for x in batch["outcomes"] if all(x[k] == v for k, v in pair.items())
                   and x["definition"] == batch_entry["target"] and x["kind"] == batch_entry["mode"]]
        wanted = [dict(mode="program", target=None, variant="original"), batch_entry]
        runs = [r for entry in wanted for r in summary["proofRuns"]
                if r["entry"] == entry and all(r["key"][k] == v for k, v in pair.items())]
        commands = summary["commandExits"]
        successful_tools = {Path(c["argv"][0]).name for c in commands
                            if c["exit"] == {"code": 0, "signal": None, "timedOut": False}}
        if ([r["entry"] for r in runs] != wanted
            or [r["final"]["sha256"] for r in runs] != [refs["program"]["sha256"], refs["batch"]["sha256"]]
            or not all(r["assessment"]["status"] == "complete"
                       and r["assessment"]["comparisonLimitExceeded"] == 0
                       and r["assessment"]["rejectedCertificates"] == 0
                       and all(r["key"][k] == v for k, v in pair.items()) for r in runs)
            or not {"surfaceCheck", "surfaceCheckAll"} <= successful_tools
            or any(c["exit"]["signal"] is not None or c["exit"]["timedOut"] for c in commands)
            or [x["sha256"] for x in summary["sourceArtifacts"]] != row["exchangeSha256"]
            or [program["proofExchange"]["basis"][f"{x}Sha256"]
                for x in ("corpus", "builtins", "stdlib")] != row["preparedExchangeSha256"]
            or not all(program[k] == v for k, v in pair.items())
            or program["definition"] is not None or program["result"] != {"ok": True}
            or len(matched) != 1 or matched[0]["category"] != "matched"
            or matched[0]["check"]["status"] != "accepted"
            or matched[0]["proofExchange"]["basis"]["entry"] != batch_entry
            or matched[0]["proofExchange"]["basis"]["key"] != dict(pair, kind="program", name=None)
            or [matched[0]["proofExchange"]["basis"][f"{x}Sha256"]
                for x in ("corpus", "builtins", "stdlib")] != row["preparedExchangeSha256"]):
            raise ValueError(f"real entry did not confirm this body: {pair} {body}")
        key = acceptance_identity(row)
        if key in evidence:
            raise ValueError(f"duplicate real entry for {key}")
        evidence[key] = row
    return evidence


def relate(input_row, events, accepted, leafless_accepted=None):
    key = input_row["key"]
    if input_row["status"] != "checked":
        return {"key": key, "status": input_row["status"], "reason": input_row.get("reason"),
                "diagnostics": input_row.get("diagnostics")}
    creations, final = relation_events(events)
    slots = defaultdict(set)
    # 作成記録には本体の鍵がない。束縛と呼び出しの書き出し位置から本体を求める。
    created_types = defaultdict(set)
    call_owners = defaultdict(set)
    for owner, positions in input_row.get("expressions", {}).items():
        for position in positions:
            call_owners[position["node"]].add(int(owner))
    for source, types in creations.items():
        if source[0] == "slot":
            for rel in types:
                slots[(tuple(rel["span"]), rel["kind"], rel["type"])].add(source)
                for owner in call_owners.get(rel["call"], ()):
                    created_types[owner].add(rel["type"])
    written = {}
    bodies = input_row["bodies"]
    owners = {}
    surfaces = input_row.get("surfaces")
    for body in bodies:
        owner = body["owner"]
        if owner in owners:
            raise ValueError(f"duplicate body {key}: {owner}")
        owners[owner] = dict(body)
        owners[owner]["relations"] = []
        if surfaces is not None:
            owners[owner]["surfaceWritten"] = str(owner) in surfaces
        if body["bindings"] is not None:
            for origin in body["bindings"]:
                binding = origin["binding"]
                if binding in written:
                    raise ValueError(f"duplicate binding {key}: {binding}")
                written[binding] = (owner, origin)
                for rel in creations.get(("binding", binding), ()):
                    created_types[owner].add(rel["type"])
    uses = defaultdict(set)
    exceptions = []
    for outcome in input_row["obligations"]:
        number = outcome["number"]
        owner = outcome["owner"]
        result, attempt, leaves = final.pop(number)
        if result["owner"] != owner or result["accepted"] != outcome["accepted"]:
            raise ValueError(f"result differs at {key}: {number}")
        count = 0 if outcome["leaves"] is None else len(outcome["leaves"])
        if count != result["leaves"]:
            raise ValueError(f"reported leaf count differs at {key}: {number}")
        if result["accepted"] and not leaves:
            from_ty = outcome["from"] if attempt is None else attempt["from"]
            sources = leafless_sources(outcome, attempt, from_ty, creations, slots)
            if not sources and from_ty in created_types[owner]:
                record = {
                    "owner": owner, "obligation": number, "kind": outcome["kind"],
                    "span": outcome["span"], "from": from_ty, "value": outcome["value"],
                    "to": outcome["to"],
                }
                evidence = None
                if outcome["to"] == PLAIN_INTEGER:
                    evidence = entry_evidence(input_row, owners, [owner], accepted)
                    if evidence is None and leafless_accepted is not None:
                        evidence = entry_evidence(input_row, owners, [owner], leafless_accepted)
                if evidence is None:
                    exceptions.append(dict(record, status="unconfirmed", reason=LEAFLESS_UNCONFIRMED))
                else:
                    owners[owner]["relations"].append(dict(
                        record, status="notRebuiltLeanAccepted", leanEvidence=[evidence],
                        reason="leafless from has no located source; the plain Integer target needs no relation"))
            use = "from-ambiguous" if len(sources) > 1 else "from"
            for source in sources:
                uses[(owner, source)].add((number, use))
        elif attempt is not None:
            for entry in attempt["context"]:
                if "fact" not in entry:
                    source = relation_key(entry)
                    for rel in creations.get(source, []):
                        if rel["type"] == entry["type"]:
                            use = "Binding" if source[0] == "binding" else "Arg"
                            uses[(owner, source)].add((number, use))
        for leaf in leaves:
            candidates = []
            for source, types in creations.items():
                for rel in types:
                    if leaf["siteFrom"] == rel["type"] and (
                        (source[0] == "slot" and rel["span"] == outcome["span"])
                        or (source[0] == "binding" and source[1] in written
                            and written[source[1]][0] == owner)
                    ):
                        candidates.append(source)
            candidates = sorted(set(candidates))
            if len(candidates) > 1:
                for source in candidates:
                    uses[(owner, source)].add((number, "from-ambiguous"))
            elif candidates:
                uses[(owner, candidates[0])].add((number, "from"))
    if final:
        raise ValueError(f"unjoined result {key}: {list(final)}")

    for (owner, source), used in sorted(uses.items()):
        all_created = creations[source]
        rel = same_creation(all_created)
        if rel is None:
            exceptions.append({"owner": owner, "relation": source, "status": "unconfirmed",
                "reason": "multiple inequivalent types at relation source", "created": all_created})
            continue
        record = {"inputSha256": input_row["sha256"], "uses": sorted(used), "created": rel}
        if surfaces is not None and str(owner) not in surfaces:
            record.update(status="unconfirmed", reason="owner has no written surface body")
        elif any(use == "from-ambiguous" for _, use in used):
            record.update(status="unconfirmed", reason="from type has several possible sources")
        elif source[0] == "slot":
            try:
                position = slot_position(input_row, owner, rel)
            except (KeyError, IndexError, TypeError, ValueError) as error:
                record.update(status="unconfirmed", reason=str(error))
            else:
                record["slot"] = position
                if not position["direct"]:
                    record["status"] = "leanRebuilt"
                else:
                    subjects = [owner]
                    if owners[owner].get("constant"):
                        subjects = constant_consumers(surfaces, owners, f"const:{owner}")
                        record.update(entryBodies=subjects, entryRule=CONSTANT_RULE)
                    evidence = entry_evidence(input_row, owners, subjects, accepted)
                    if not subjects:
                        record.update(status="unconfirmed", reason="no written body checks this constant")
                    elif evidence is None:
                        record["status"] = "awaitingLeanEntry"
                    else:
                        record.update(status="notRebuiltLeanAccepted", leanEvidence=evidence)
        elif source[1] not in written:
            record.update(status="unconfirmed", reason="binding was not located by writer")
        else:
            written_owner, origin = written[source[1]]
            if written_owner != owner or origin["span"][0:1] + origin["rhs"] != rel["span"]:
                raise ValueError(f"binding origin differs at {key}: {source}")
            record["binding"] = origin
            if origin["annotated"] or origin["expected"] is None or origin["normalizationError"] is not None:
                record.update(status="unconfirmed", reason="related type could not be normalized from recorded context")
            else:
                record["status"] = compare(origin["expected"], origin["written"])
        if owner not in owners:
            exceptions.append(dict(record, owner=owner))
        else:
            owners[owner]["relations"].append(record)
    return {"key": key, "group": input_row.get("group", "inventory"),
        "sha256": input_row["sha256"], "status": "checked",
        "exchangeSha256": input_row["exchangeSha256"], "bodies": list(owners.values()),
        "exceptions": exceptions}


def short(row):
    counts = Counter()
    if row["status"] != "checked":
        counts[row["status"]] += 1
    else:
        counts["checked"] += 1
        for body in row["bodies"]:
            counts["bodies"] += 1
            if body.get("surfaceWritten") is False:
                counts["no-surface-bodies"] += 1
            statuses = Counter(r["status"] for r in body["relations"])
            if not statuses:
                counts["no-used-relation-bodies"] += 1
            for s, n in statuses.items():
                counts[s + "-relations"] += n
                counts[s + "-bodies"] += 1
        counts["unconfirmed-relations"] += len(row["exceptions"])
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("raw", "trace", "ledger"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--acceptance", type=Path)
    parser.add_argument("--leafless-acceptance", nargs=2, metavar=("MANIFEST", "SHA256"))
    args = parser.parse_args()
    traces = read_trace(args.trace)
    accepted = acceptances(args.acceptance)
    leafless_accepted = collected_acceptances(args.leafless_acceptance)
    totals = Counter()
    seen = set()
    with args.ledger.open("x", encoding="utf-8") as ledger:
        for row in rows(args.raw):
            key = row["key"]
            if key in seen:
                raise ValueError(f"duplicate input key: {key}")
            seen.add(key)
            checked = relate(row, traces.pop(key), accepted, leafless_accepted)
            totals.update(short(checked))
            ledger.write(json.dumps(checked, ensure_ascii=False) + "\n")
    if traces:
        raise ValueError(f"unjoined traces: {list(traces)}")
    print(json.dumps(totals, sort_keys=True))


if __name__ == "__main__":
    main()
