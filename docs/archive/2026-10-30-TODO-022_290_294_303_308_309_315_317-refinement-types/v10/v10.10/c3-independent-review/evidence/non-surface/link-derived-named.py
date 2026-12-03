#!/usr/bin/env python3
"""既読named資料と、その末尾改行だけを加えた実コピーを原SHAで結ぶ。"""
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    materials = json.loads((HERE / "named-materials-reading.json").read_bytes())
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    root = R / "c3-formal-intake/observed/named-materials-by-owner-06"
    request = json.loads((root / "request.json").read_bytes())
    pool.update({x["sha256"]: str((root / "objects" / x["sha256"]).relative_to(R)) for x in request["files"]})
    variants = {}
    for source in materials["files"]:
        assert source["semantic_complete"]
        for side, key in (("old", "left"), ("c3", "right")):
            size, digest = source[key]
            raw = (R / pool[digest]).read_bytes()
            assert len(raw) == size and sha(raw) == digest
            for mode, variant in (("original full bytes", raw), ("same bytes with one appended LF", raw + b"\n")):
                variants[side, len(variant), sha(variant)] = dict(part=source["part"], path=source["path"], original=source[key], mode=mode)
    rows = []
    for line in gzip.open(HERE / "candidates.jsonl.gz", "rt"):
        row = json.loads(line)
        if row["left"] is None or row["right"] is None:
            continue
        old = variants.get(("old", *row["left"]))
        new = variants.get(("c3", *row["right"]))
        if old and new and (old["part"], old["path"]) == (new["part"], new["path"]):
            rows.append(dict(part=row["part"], path=row["path"], left=row["left"], right=row["right"], old=old, c3=new,
                             meaning_source="named-materials-reading.json", additional_original_payload_read=False))
    output = dict(candidate=materials["candidate"], rows=rows, references=len(rows),
                  interpretation="各元bytes/SHAを確認した上で、同じ全バイトまたは末尾LF一つ追加の結果が実partのbytes/SHAに完全一致する参照だけを結ぶ。元をもう一度独立読解した件数には加えない。",
                  designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "derived-named-copies.json").write_bytes(raw)
    print(json.dumps(dict(references=len(rows), bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
