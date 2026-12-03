"""f02_bindings の束縛型だけに等式を記した交換の対照を作る。"""

import argparse
import json
from pathlib import Path
import shutil


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    document = json.loads((args.source / "corpus.json").read_bytes())
    [row] = document["inputs"]
    assert row["name"] == "testdata/syntax/f02_bindings.bnt" and row["excluded"] == []
    [definition] = [d for d in row["definitions"] if d["name"].endswith("(fn:43)")]
    bind = definition["scope"]["inScope"]["surface"]["body"]["bind"]
    assert bind["shadow"] is True and bind["ty"] == {"base": {"name": "Integer"}}
    assert bind["expr"]["binary"] == {
        "lhs": {"local": {"index": 0}},
        "op": "add",
        "operand": bind["ty"],
        "rhs": {"literal": {"value": {"integer": {"value": 1}}}},
    }
    bind["ty"] = {
        "refined": {
            "base": bind["ty"],
            "predicate": {
                "eq": {
                    "left": {"var": {"index": 0}},
                    "right": {"add": {"left": {"var": {"index": 1}}, "right": {"integer": {"value": 1}}}},
                }
            },
        }
    }
    args.output.mkdir()
    for name in ("builtins.json", "stdlib.json"):
        shutil.copyfile(args.source / name, args.output / name)
    (args.output / "corpus.json").write_text(json.dumps(document, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
