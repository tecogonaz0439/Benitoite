"""指定した書き出しと golden の採取済み部分を R50.17 の一巡へ渡す。"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as plan


ROLES = ("corpus", "builtins", "stdlib")
CATALOG = ROOT / "formal/Benitoite/Exchange/standard/catalog.json"
CONFIG = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=100000),
              timeoutSeconds=plan._TIMEOUTS, proofExchange=dict(maxRounds=2, proofMultiplier=10))


def golden_prefix(directory, role):
    """書き出し器は golden 全件の後に random を書く。境界までの JSON 行を読む。"""
    path = directory / f"named-programs-{role}.inputs.tmp"
    data = path.read_text(encoding="utf-8")
    decoder = json.JSONDecoder()
    offset, count = 0, 0
    while offset < len(data):
        row, offset = decoder.raw_decode(data, offset)
        if row["group"] == "random":
            assert row["name"] == "random-0.bnt" and count == 832, (role, count)
            return
        assert row["group"] == "golden", (role, row["group"])
        count += 1
        yield row
        assert data[offset] == ",", (role, count)
        offset += 1
    raise ValueError(f"{role}: golden の後の境界がない")


def golden_input(directory, names):
    catalog = plan._read(CATALOG)
    identity = dict(profile=catalog["profile"], revision=catalog["revision"], digest=plan.digest(CATALOG))
    documents, indexes = [], []
    for role in ROLES:
        rows = [row for row in golden_prefix(directory, role) if Path(row["name"]).stem in names]
        assert sorted(Path(row["name"]).stem for row in rows) == sorted(names), (role, names)
        documents.append(dict(version=19 if role == "corpus" else 10, standardTable=identity, inputs=rows))
        indexes.append(plan._unique(rows, lambda row: (row["group"], row["name"]), role))
    assert list(indexes[0]) == list(indexes[1]) == list(indexes[2])
    return documents, indexes


def local_exchanges(stem, names):
    documents, indexes = plan._exchange_inputs([Path(stem + role + ".json") for role in ROLES], CONFIG)
    if names:
        selected = [key for key in indexes[0] if key[1] in names]
        assert sorted(name for _, name in selected) == sorted(names), names
        indexes = [{key: index[key] for key in selected} for index in indexes]
    return documents, indexes


def full_scope(stem, output):
    files = [Path(stem + role + ".json") for role in ROLES]
    documents, indexes = plan._exchange_inputs(files, CONFIG)
    scope = plan._scope(documents)
    counts, references = Counter(), defaultdict(Counter)
    for pair, row in indexes[0].items():
        group, _ = pair
        names = scope(indexes[1][pair], indexes[2][pair])
        if row["excluded"]:
            assert not names
            counts[group, "RustRejected"] += 1
        elif names:
            counts[group, "outside"] += 1
            references[group].update(names)
        else:
            counts[group, "inside"] += 1
    assert {name for group, name in indexes[0] if group == "random"} == {
        f"random-{seed}.bnt" for seed in range(1000)}
    assert counts["random", "outside"] == references["random"]["TaskGroup.open"] == 1000
    observed = dict(sources=[plan._reference(path.parent, path) for path in files],
                    counts=[dict(group=g, scope=s, count=n) for (g, s), n in counts.items()],
                    references={group: dict(rows) for group, rows in references.items()})
    output.mkdir()
    plan._write(output / "scope.json", observed)
    print(observed)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("golden-prefix", "exchange", "full-scope"))
    parser.add_argument("source")
    parser.add_argument("output", type=Path)
    parser.add_argument("inputs", nargs="*")
    args = parser.parse_args()
    if args.mode == "full-scope":
        assert not args.inputs
        full_scope(args.source, args.output)
        return 0
    if args.mode == "golden-prefix":
        assert args.inputs
        documents, indexes = golden_input(Path(args.source), args.inputs)
    else:
        documents, indexes = local_exchanges(args.source, args.inputs)
    directory = args.output.resolve()
    directory.mkdir()
    keys = [dict(group=group, input=name) for group, name in indexes[0]]
    result = plan._surface_part(directory, documents, indexes, keys, CONFIG)
    plan._write(directory / "report.json", result)
    compared = [row for row in result["inputs"] if row["original"] is not None]
    return int(not compared or any(row["original"]["reason"] is not None or row["batch"]["reason"] is not None
                                   for row in compared))


if __name__ == "__main__":
    sys.exit(main())
