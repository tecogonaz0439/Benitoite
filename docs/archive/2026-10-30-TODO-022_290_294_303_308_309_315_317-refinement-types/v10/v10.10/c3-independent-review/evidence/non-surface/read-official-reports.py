#!/usr/bin/env python3
"""正式二報の全欄を読み、非表層の独立候補集合をraw実集合へ結ぶ。"""
import collections
import gzip
import hashlib
import io
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    run = R / "c3-formal-intake/observed/old-01/received/files/run"
    original_refs, documents = [], {}
    for filename in ("compare-results.json", "proof-compare.json"):
        raw = (run / filename).read_bytes()
        original_refs.append(dict(file=filename, bytes=len(raw), sha256=sha(raw)))
        documents[filename] = json.loads(raw)
    compare, proof = [documents[x] for x in ("compare-results.json", "proof-compare.json")]
    candidates = {(x["part"], x["path"]): x for x in map(json.loads, gzip.open(HERE / "candidates.jsonl.gz", "rt"))}
    official = []
    for raw in compare["raw"]:
        key = raw["part"], raw["path"]
        if key in candidates:
            candidate = candidates[key]
            assert all(raw[k] == candidate[k] for k in ("part", "path", "left", "right"))
            official.append(raw)
    assert len({(x["part"], x["path"]) for x in official}) == len(official)
    official_keys = {(x["part"], x["path"]) for x in official}
    timing = [candidates[k] for k in candidates.keys() - official_keys]
    read = {(x["part"], x["path"]): x for x in json.loads((HERE / "payload-reading.json").read_bytes())["pairs"]}
    print(json.dumps(dict(selected_official_raw=len(official), absent_from_official_raw=len(timing))))
    assert len(official) == 9661 and len(timing) == 236
    independently_read_timing = [x for x in timing if (x["part"], x["path"]) in read]
    assert len(independently_read_timing) == 49
    assert all(read[x["part"], x["path"]]["attribution"] == "timing fields only" for x in independently_read_timing)
    all_candidates = {(x["part"], x["path"]) for x in map(json.loads, gzip.open(R / "c3-formal-reading/raw-preparation-01/raw-candidates.jsonl.gz", "rt"))}
    all_official_keys = {(x["part"], x["path"]) for x in compare["raw"]}
    assert len(all_candidates) == 161951 and len(all_candidates - all_official_keys) == compare["timingOnly"] == 303
    assert all_official_keys <= all_candidates
    counts = collections.Counter(x["kind"] for x in compare["differences"])
    assert len(compare["raw"]) == 161648 and compare["timingOnly"] == 303
    assert counts == {"row": 89152, "counts": 56, "part": 12, "result": 4}
    part_names = [name for name in json.loads((HERE / "parts.json").read_bytes())["c3"] if "/" not in name]
    non_surface_changes = [x for x in compare["differences"]
                           if any(x["where"] == name or x["where"].startswith(name + " ")
                                  for name in part_names)]
    # 順序は正式報告のまま保持し、独立候補と区分だけを加える。
    bundle = dict(original_refs=original_refs, compare_header={k: v for k, v in compare.items() if k not in ("raw", "differences")},
                  difference_kinds=dict(counts), total_differences=len(compare["differences"]),
                  official_non_surface_raw=official,
                  official_non_surface_timing_only=[{k: x[k] for k in ("part", "path", "left", "right")} for x in timing],
                  non_surface_part_changes=non_surface_changes,
                  proof_report={k: v for k, v in proof.items() if k not in ("left", "right")},
                  proof_report_roots="原票のleft/rightは非公開の機械内位置であり、本要約には写さない。原SHAは保持。",
                  interpretation="正式二報は終了1の差分報告である。raw差・計数差・証明入口名の差を受入成功へ読み替えない。",
                  independent_candidates=9897, official_non_surface_raw_count=9661,
                  official_non_surface_timing_only_count=236,
                  independently_content_read_timing_only_count=49,
                  timing_only_classification_by_official_report_without_local_payload=187,
                  all_non_surface_semantics_attributed=False, designer_acceptance=False)
    raw = (json.dumps(bundle, ensure_ascii=False, indent=2) + "\n").encode()
    compressed = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=compressed, mtime=0) as stream:
        stream.write(raw)
    packed = compressed.getvalue()
    (HERE / "official-reports-reading.json.gz").write_bytes(packed)
    print(json.dumps(dict(official_non_surface_raw=len(official), timing_only=len(timing),
                          non_surface_part_changes=len(non_surface_changes), bytes=len(packed), sha256=sha(packed))))


if __name__ == "__main__":
    main()
