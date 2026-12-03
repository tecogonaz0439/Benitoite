#!/usr/bin/env python3
"""定数の実効上限と手書き交換を候補の道具で確かめる。"""

import argparse
import json
from pathlib import Path
import subprocess
import sys

from draft import ROOT, bound_plan, f, require
from observe import tree, write

FIXTURES = Path("crates/benitoite/tests/fixtures/constant-proof-steps")
HAND_WRITTEN = "formal/Benitoite/Exchange/FormatExamples.lean"
GROUP = "constant-limit-control"


def limit(value, source):
    return dict(value=value, source=source)


def expected(default):
    return {
        "single.bnt": (limit(default, "default"), {}, {"value": 1}, "root"),
        "dependency": (limit(1, "entryPackage"), {"Dep": limit(default, "default")}, {}, "package:Dep"),
        "partial-application.bnt": (
            limit(default, "default"), {}, {"partialFunction": 5000, "partialConstructor": 5000}, "root"),
    }


def check_cli(rust, lean, spec):
    entry, packages, overrides, _ = spec
    proof = rust["proofSteps"]
    require(rust["kind"] == "checkReport" and rust["status"] == "ok" and rust["complete"] is True
            and rust["executed"] is False, "Rust の局所対照が受理されていない")
    require(proof["limit"] == entry, "入口の証明上限の値または出どころが違う")
    actual = f._unique(proof["packages"], lambda row: row["alias"], "通常報告の依存")
    require({key: row["limit"] for key, row in actual.items()} == packages, "依存の証明上限の値または出どころが違う")
    actual = f._unique(proof["functions"], lambda row: row["symbol"], "通常報告の上限属性")
    require({key: row["limit"] for key, row in actual.items()} ==
            {key: limit(value, "function") for key, value in overrides.items()},
            "関数の証明上限の値または出どころが違う")
    require(lean["rust"]["status"] == lean["lean"]["status"] == "accepted" and lean["lean"]["reason"] is None
            and lean["lean"]["detail"]["result"] == {"ok": True}, "formal-check の原報告を含む両側の受理がない")


def references(value):
    if isinstance(value, dict):
        if "constName" in value:
            yield value["constName"]["name"]
        for node in value.values():
            yield from references(node)
    elif isinstance(value, list):
        for node in value:
            yield from references(node)


def check_exchange(item, spec, default):
    entry, _, overrides, owner = spec
    constants = item["constants"]
    require(len(constants) == 2 and len({row["name"] for row in constants}) == 2
            and all(row["package"] == owner and row["effectiveProofSteps"] == default for row in constants),
            "定数二つの所有者または宣言元の上限が違う")
    ids = {row["name"] for row in constants}
    edges = [(row["name"], target) for row in constants for target in references(row["body"])]
    require(len(edges) == 1 and set(edges[0]) == ids, "定数間の参照が違う")
    positive = edges[0][0]
    declarations = {}
    for row in item["definitions"]:
        if "inScope" not in row["scope"]:
            continue
        body = row["scope"]["inScope"]["surface"]
        if body["package"] != "root" or body["implementation"] is not None:
            continue
        symbol = row["name"].rsplit(" (fn:", 1)[0].rsplit(".", 1)[-1]
        require(symbol not in declarations, "使用側の関数が重複")
        require(body["effectiveProofSteps"] == overrides.get(symbol, entry["value"])
                and body["header"]["proofSteps"] == overrides.get(symbol),
                f"{symbol}: 使用側の実効上限または明示属性が違う")
        declarations[symbol] = list(references(body["body"]))
    consumers = set(overrides) if overrides else {"value"}
    require(consumers <= declarations.keys() and all(declarations[k] == [positive] for k in consumers),
            "使用側の本体が宣言元の定数を参照していない")
    return dict(constants=constants, consumers=sorted(consumers))


def writer_request(path, request):
    """writer の依頼を書き、標準入力に渡すバイト列を返す。

    binding_relation_inventory は標準入力を 1 行に 1 件の JSON（JSONL）として読むので、依頼を 1 行で書く。
    渡したバイト列をそのまま記録に残す。
    """
    data = (json.dumps(request, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    with path.open("xb") as stream:
        stream.write(data)
    return data


def observe(slot, label, argv, stdin=None):
    report = slot / f"{label}.json"
    errors = slot / f"{label}.stderr"
    with report.open("xb") as out, errors.open("xb") as err:
        proc = subprocess.run(argv, input=stdin, stdout=out, stderr=err, cwd=ROOT)
    write(slot / f"{label}-command.json", dict(argv=list(map(str, argv)), exit=proc.returncode))
    require(proc.returncode == 0, f"{slot.name}: {label} が終了 {proc.returncode}")
    return f._read(report)


def constants(plan_path, out, cli, writer):
    plan = f._read(plan_path)
    bound_plan(plan)
    config = plan["config"]
    default = config["proofSteps"]["value"]
    require(config["exchangeVersions"]["corpus"] == 21, "定数の局所対照には corpus 21 が必要")
    out.mkdir()
    rows = {}
    for name, spec in expected(default).items():
        path = ROOT / FIXTURES / name
        slot = out / name.removesuffix(".bnt")
        slot.mkdir()
        rust = observe(slot, "check", [cli, "check", "--report=json", path])
        lean = observe(slot, "formal-check", [cli, "formal-check", path, "--lean-bin",
                                              ROOT / "formal/.lake/build/bin/surfaceCheck"])
        check_cli(rust, lean, spec)
        exchange = slot / "exchange"
        request = dict(key=name, group=GROUP, path=str(path), form="project" if path.is_dir() else "file",
                       requireMain=True, verifyWriter=True, exchangeDir=str(exchange))
        recorded = observe(slot, "writer", [writer], writer_request(slot / "writer-request.json", request))
        require((recorded["key"], recorded["group"], recorded["status"]) == (name, GROUP, "checked"),
                f"{name}: writer が固定対照から交換を作らなかった")
        files = [exchange / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
        docs, indexes = f._exchange_inputs(files, config)
        pair = (GROUP, name)
        require(list(indexes[0]) == [pair] and recorded["exchangeSha256"] == [f.digest(file) for file in files],
                f"{name}: writer の交換の鍵または指紋が違う")
        item, builtins, stdlib = (i[pair] for i in indexes)
        require(not item["excluded"] and not f._scope(docs)(builtins, stdlib), f"{name}: 表層の比較対象外")
        shapes = check_exchange(item, spec, default)
        rows[name] = dict(proofSteps=rust["proofSteps"], formalCheck=lean, shapes=shapes,
                          files=tree(slot, []))
    write(out / "report.json", dict(planSha256=f.digest(plan_path), head=plan["head"], cases=rows))


def hand_written(plan_path):
    plan = f._read(plan_path)
    bound_plan(plan)
    file = Path(HAND_WRITTEN).relative_to("formal")
    subprocess.run(["lake", "env", "lean", *plan["config"]["leanArgs"], file], cwd=ROOT / "formal", check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    hand = sub.add_parser("hand-written")
    con = sub.add_parser("constants")
    for child in (hand, con):
        child.add_argument("plan", type=Path)
    for field in ("output", "cli", "writer"):
        con.add_argument(field, type=Path)
    args = parser.parse_args()
    if args.action == "constants":
        constants(args.plan, args.output, args.cli, args.writer)
    else:
        hand_written(args.plan)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (KeyError, OSError, TypeError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"V10 局所対照の停止: {error}")
