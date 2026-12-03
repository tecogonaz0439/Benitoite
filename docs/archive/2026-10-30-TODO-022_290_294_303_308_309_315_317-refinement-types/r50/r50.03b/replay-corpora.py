import copy
import json
import sys
from pathlib import Path

exports, scratch = map(Path, sys.argv[1:])
base = json.loads((exports / "connection-corpus.json").read_text())
name = "connection-proof.bnt"
[proof] = [row for row in base["inputs"] if (row["group"], row["name"]) == ("golden", name)]
assert proof["logicCertificates"] == []
certificate = json.loads((scratch / "certificate.json").read_text())
assert isinstance(certificate, dict) and set(certificate) == {"refute"}
cases = {
    "accepted": ([0, 0, 1, 0, 0], 0),
    "old-key": ([0, 0, 1, 0], 0),
    "missing": None,
    "wrong-index": ([0, 0, 1, 0, 0], 1),
}
for label, key in cases.items():
    corpus = copy.deepcopy(base)
    [row] = [row for row in corpus["inputs"] if (row["group"], row["name"]) == ("golden", name)]
    if key is not None:
        path, index = key
        row["logicCertificates"] = [{"path": path, "index": index, "certificate": certificate, "actions": []}]
    (scratch / f"connection-proof-{label}.json").write_text(json.dumps(corpus, ensure_ascii=False) + "\n")
