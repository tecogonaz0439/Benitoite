#!/usr/bin/env python3
"""残る固定sourceの小さい原入力・最終報告を全件読み、版と範囲欄を分離する。"""
import argparse
import copy
import gzip
import hashlib
import json
import re
from pathlib import Path
from read_payload_support import differences

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collection", type=Path, required=True)
    args = parser.parse_args()
    request_raw = (args.collection / "request.json").read_bytes()
    request = json.loads(request_raw)
    parts = json.loads((HERE / "parts.json").read_bytes())
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    originals = []
    for ref in request["files"]:
        item = parts[ref["side"]][ref["part"]]
        assert item["machine"] == ref["machine"]
        original, = [x for x in item["part"]["artifacts"] if x["path"] == ref["path"]]
        assert original == {k: ref[k] for k in ("path", "bytes", "sha256")}
        path = args.collection / "objects" / ref["sha256"]
        raw = path.read_bytes()
        assert len(raw) == ref["bytes"] and sha(raw) == ref["sha256"]
        pool[ref["sha256"]] = str(path.resolve().relative_to(R.resolve()))
        originals.append(ref)
    (HERE / "local-pool-final.json").write_text(json.dumps(pool, ensure_ascii=False, indent=2) + "\n")
    pairs, material_orders = [], []
    candidate_rows = [json.loads(line) for line in gzip.open(HERE / "candidates.jsonl.gz", "rt")]
    for row in candidate_rows:
        match = re.search(r"/real-source-(\d+)/source-analysis-(\d+)(?:-definition-\d+)?\.(?:json\.gz|report\.json)$", row["path"])
        if row["part"] not in ("interval-0000", "interval-manifest-0000") or not match or int(match[1]) in (0, 2):
            continue
        values = []
        for field in ("left", "right"):
            size, digest = row[field]
            raw = (R / pool[digest]).read_bytes()
            assert len(raw) == size and sha(raw) == digest
            values.append(json.loads(gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else raw))
        old, new = values
        normalized = copy.deepcopy(old)
        version_change = None
        if normalized.get("version") != new.get("version"):
            version_change = [normalized.get("version"), new.get("version")]
            assert version_change == [2, 3]
            normalized["version"] = 3
        added_ranges = []

        def ranges(left, right, path=""):
            if isinstance(left, dict) and isinstance(right, dict):
                if "rangeParams" not in left and "rangeParams" in right:
                    value = right["rangeParams"]
                    assert isinstance(value, list) and all(isinstance(x, str) for x in value)
                    left["rangeParams"] = value
                    added_ranges.append(dict(pointer=path + "/rangeParams", value=value))
                for key in left.keys() & right.keys():
                    ranges(left[key], right[key], path + "/" + key)
            elif isinstance(left, list) and isinstance(right, list) and len(left) == len(right):
                for index, (a, b) in enumerate(zip(left, right)):
                    ranges(a, b, path + "/" + str(index))

        ranges(normalized, new)
        remaining = differences(normalized, new)
        pairs.append(dict(part=row["part"], path=row["path"], left=row["left"], right=row["right"],
                          version_change=version_change, added_ranges=added_ranges, remaining=remaining,
                          semantic_complete=not remaining))
    for ref in originals:
        if not ref["path"].endswith("/interval-material.json"):
            continue
        doc = json.loads((R / pool[ref["sha256"]]).read_bytes())
        material_orders.append(dict(side=ref["side"], source=ref,
                                    inputs=[dict(ordinal=i, name=x["name"],
                                                 canonical_input_sha256=sha(json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()))
                                            for i, x in enumerate(doc["inputs"])]))
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", request=dict(bytes=len(request_raw), sha256=sha(request_raw)),
                  originals=originals, pairs=pairs, material_orders=material_orders,
                  summary=dict(references=len(pairs), unique_physical_pairs=len({json.dumps([x["left"], x["right"]]) for x in pairs}),
                               remaining_pairs=sum(bool(x["remaining"]) for x in pairs)),
                  limitation="全最終報告の意味欄と生成された子corpusを比較する。materialの本体は実ownerの同定に用い、二重収録の参照を追加の独立読解として数えない。",
                  product_or_remote_execution=False, designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "remaining-sources-reading.json").write_bytes(raw)
    print(json.dumps(dict(summary=output["summary"], bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
