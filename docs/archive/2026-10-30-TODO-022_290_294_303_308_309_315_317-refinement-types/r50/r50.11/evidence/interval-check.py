from collections import Counter
from pathlib import Path
import json
import sys

output = Path(sys.argv[1])
summary = json.loads((output / "interval-summary.json").read_bytes())["inputs"]
materials = json.loads((output / "interval-material.json").read_bytes())["inputs"]
observations = json.loads((output / "interval-observations.json").read_bytes())["inputs"]
checked = [i for i in summary if i["checker"] == "succeeded"]
assert len(summary) == 18 and len(checked) == len(materials) == len(observations) == 17
keys = {f"{i['group']}:{i['name']}" for i in checked}
material = {i["name"]: i for i in materials}
observed = {i["name"]: i for i in observations}
assert len(keys) == 17 and keys == material.keys() == observed.keys()
reasons = Counter(r for i in checked for e in i["excluded"] for r in e["reasons"])
assert reasons == {"outsideDependentFunction": 17, "outsideRangeVariable": 2,
                   "outsideGeneratedTester": 2}
assert sum(len(i["excluded"]) for i in checked) == 19
expected = {
    "testdata/external/resource": {".createMany": 1, ".main": 1},
    "testdata/external/wit-docs-declarations": {".main": 1},
    "testdata/packages/json-wasm-same": {".compare": 2, ".pointers": 3},
    "testdata/packages/wasm-regex-same": {
        f"WasmRegex.Pattern.{m}": 1
        for m in ("compile", "isMatch", "find", "findAll", "replaceAll", "count")
    },
}
for src, roots in expected.items():
    key = f"golden:{src}"
    definitions = {d["name"]: d for m in material[key]["modules"] for d in m["definitions"]}
    for root, count in roots.items():
        typed = definitions[root]
        assert isinstance(typed["params"], list) and typed["type"] and typed["types"]
        assert typed["body"]
        names = [b["definition"] for b in observed[key]["bodies"]
                 if b["definition"] == root or b["definition"].startswith(root + "%body:")]
        assert len(names) == count and root in names
        print(src, root, "typed", "observed", ",".join(names))
print(f"inputs={len(summary)} checkerSucceeded={len(checked)} "
      f"excludedDefinitions=19 externalType={reasons['externalType']}")
