import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
names = [
    "connection-proof.bnt",
    "connection-proof-rejected.bnt",
    "connection-dependent.bnt",
    "connection-return-u64.bnt",
    "connection-at.bnt",
    "connection-external",
]
sidecar_names = [names[i] for i in (0, 2, 3, 4)]
interval_keys = ["golden:" + names[i] for i in (0, 2, 3, 4, 5)]
expected = {
    "connection-corpus.json": (17, "name", names),
    "connection-builtins.json": (8, "name", sidecar_names),
    "connection-stdlib.json": (8, "name", sidecar_names),
    "connection-coverage.json": (8, "name", sidecar_names),
    "connection-interval/interval-summary.json": (1, "name", names),
    "connection-interval/interval-manifest.json": (1, "name", names),
    "connection-interval/interval-manifest-corpus.json": (1, "name", interval_keys),
    "connection-interval/interval-material.json": (1, "name", interval_keys),
    "connection-interval/interval-observations.json": (1, "name", interval_keys),
}
assert {str(path.relative_to(root)) for path in root.rglob("*") if path.is_file()} == expected.keys()
for name, (version, key, inputs) in expected.items():
    data = (root / name).read_bytes()
    output = json.loads(data)
    assert output["version"] == version, name
    assert [row[key] for row in output["inputs"]] == inputs, name
    print(f"{name} version={version} inputs={len(inputs)}")
