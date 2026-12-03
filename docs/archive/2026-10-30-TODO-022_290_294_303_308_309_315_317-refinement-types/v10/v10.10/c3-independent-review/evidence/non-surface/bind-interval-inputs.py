#!/usr/bin/env python3
"""実入力の順序と固定の索引からsource-analysisの連番を実入力へ結ぶ。"""
import gzip
import hashlib
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def canon(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def main():
    parts = json.loads((HERE / "parts.json").read_bytes())
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    owners = [json.loads(line) for line in gzip.open(HERE / "interval-input-owners.jsonl.gz", "rt")]
    order = {}
    for side in ("old", "c3"):
        for source, prefix in enumerate(("data/desugar/named-programs-interval", "data/interval/identity",
                "data/interval/manifest/manifest-interval", "data/interval/range/interval",
                "data/interval/vm/original", "data/interval/vm/instrumented", "data/interval/vm/range/original",
                "data/interval/vm/range/instrumented", "data/interval/vm/shifts/original", "data/interval/vm/shifts/instrumented")):
            material = prefix + "/interval-material.json"
            rows = sorted((x for x in owners if x["side"] == side and x["source_path"] == material), key=lambda x: x["ordinal"])
            if not rows:
                ref, = [x for x in parts[side]["interval-0000"]["part"]["artifacts"] if x["path"] == material]
                raw = (R / pool[ref["sha256"]]).read_bytes()
                assert len(raw) == ref["bytes"] and hashlib.sha256(raw).hexdigest() == ref["sha256"]
                document = json.loads(raw)
                rows = [dict(ordinal=i, identity={"name": x["name"]}, source_sha256=ref["sha256"],
                             whole_input={"canonical_sha256": hashlib.sha256(canon(x).encode()).hexdigest()}) for i, x in enumerate(document["inputs"])]
            assert [x["ordinal"] for x in rows] == list(range(len(rows)))
            order[side, source] = [dict(identity=x["identity"], source_path=material, source_sha256=x["source_sha256"],
                                      canonical_input=x["whole_input"], basis="actual original full-input projection or locally read original") for x in rows]
        ref, = [x for x in parts[side]["interval-0000"]["part"]["artifacts"] if x["path"] == "data/interval/programs/interval-material.json"]
        reconstructed = (json.dumps(dict(kind="interval-source-index", version=1,
            sources=["../../desugar/" + stem + "-interval/interval-material.json" for stem in ("named-programs", "independent-program")]),
            ensure_ascii=False, separators=(",", ":")) + "\n").encode()
        assert len(reconstructed) == ref["bytes"] and hashlib.sha256(reconstructed).hexdigest() == ref["sha256"]
        independent_ref, = [x for x in parts[side]["interval-0000"]["part"]["artifacts"] if x["path"] == "data/desugar/independent-program-interval/interval-material.json"]
        raw = (R / pool[independent_ref["sha256"]]).read_bytes()
        assert len(raw) == independent_ref["bytes"] and hashlib.sha256(raw).hexdigest() == independent_ref["sha256"]
        independent, = json.loads(raw)["inputs"]
        assert independent["name"] == "golden:independent-program"
        order[side, 0].append(dict(identity={"name": independent["name"]}, source_path=independent_ref["path"],
                                  source_sha256=independent_ref["sha256"], index_original=ref,
                                  basis="actual independent original and fixed collect source order; reproduced original index bytes/SHA"))
    bound, unresolved = [], []
    for line in gzip.open(HERE / "candidates.jsonl.gz", "rt"):
        row = json.loads(line)
        match = re.search(r"/real-source-(\d+)/source-analysis-(\d+)(?:-definition-\d+)?\.(?:json\.gz|report\.json)$", row["path"])
        if row["part"] not in ("interval-0000", "interval-manifest-0000") or not match:
            continue
        source, ordinal = map(int, match.groups())
        bindings = {}
        for side, key in (("old", "left"), ("c3", "right")):
            if row[key] is None:
                continue
            if (side, source) in order:
                assert ordinal < len(order[side, source])
                bindings[side] = dict(source_collection=source, invocation_ordinal=ordinal, **order[side, source][ordinal])
        item = dict(part=row["part"], path=row["path"], left=row["left"], right=row["right"], input_owners=bindings,
                    original_unit_owner_retained=True, payload_semantic_complete=False)
        (bound if bindings else unresolved).append(item)
    out = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", rows=bound, unresolved_rows=unresolved,
               input_counts={side: {str(source): len(order[side, source]) for source in range(10)} for side in ("old", "c3")},
               limitation="input-ownerのみ。子のdefinition連番の意味や未転送のLean報告本文の全欄は、この結合から推定しない。",
               designer_acceptance=False)
    raw = (json.dumps(out, ensure_ascii=False, indent=2) + "\n").encode()
    with (HERE / "interval-owner-bindings.json.gz").open("wb") as sink, gzip.GzipFile(filename="", mode="wb", fileobj=sink, mtime=0) as stream:
        stream.write(raw)
    print(json.dumps(dict(bound=len(bound), unresolved=len(unresolved), counts=out["input_counts"])))


if __name__ == "__main__":
    main()
