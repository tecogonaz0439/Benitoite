#!/usr/bin/env python3
"""新規4負例の入力・最終報告・stdout/stderrを固定台本へ結ぶ。"""
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def main():
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    values = json.loads((HERE / "payload-reading.json").read_bytes())
    refs = {(x["part"], x["path"]): x["right"] for x in values["pairs"] if x["left"] is None}
    expected = {"mismatch-returned-top": ("M.independentReturn", "independent"),
                "mismatch-returned-normal-bottom": ("M.independentReturn", "independent"),
                "mismatch-returned-following-sentinel": ("M.lambdaReturn%body:1:0", "boolean")}
    rows = []
    for part in ("interval-0000", "interval-manifest-0000"):
        for case in ("invalid-previous-version", *expected):
            documents, originals = {}, []
            for suffix in (".json", ".report.json", ".stdout", ".stderr"):
                path = "data/interval/comparison/" + case + suffix
                size, digest = refs[part, path]
                raw = (R / pool[digest]).read_bytes()
                assert len(raw) == size and hashlib.sha256(raw).hexdigest() == digest
                documents[suffix] = json.loads(raw) if suffix.endswith("json") else raw.decode()
                originals.append(dict(path=path, bytes=size, sha256=digest))
            report = documents[".report.json"]
            assert report["version"] == 3 and report["accepted"] is False
            if case == "invalid-previous-version":
                assert documents[".json"]["version"] == 2
                assert report["invalidInput"] == "unsupported interval corpus version"
                assert documents[".stdout"] == ""
                assert documents[".stderr"] == "intervalDiff: unsupported interval corpus version\n"
                mismatch = None
            else:
                assert report["matched"] is False and report["comparedCount"] == "5"
                mismatch = [(body["definition"], body["mismatches"]) for row in report["inputs"] for body in row["bodies"] if body["mismatches"]]
                assert mismatch == [(expected[case][0], [expected[case][1]])]
                assert documents[".stdout"] == "intervalDiff: mode=analyze matched=false accepted=false\n"
                assert documents[".stderr"] == ""
            rows.append(dict(part=part, case=case, originals=originals, invalid_input=report.get("invalidInput"),
                             mismatch=mismatch, matched=report.get("matched"), accepted=report["accepted"],
                             fixed_source="formal/tests/test_interval_exchange.py: returned_independent tests / previous-version negative",
                             expected_child_exit=2 if case == "invalid-previous-version" else 1, part_exit=0))
    raw = (json.dumps(dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", rows=rows,
                           references=32, unique_case_payloads=4, physical_duplicates_are_not_new_reads=True,
                           designer_acceptance=False), ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "new-negatives-reading.json").write_bytes(raw)
    print(json.dumps(dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())))


if __name__ == "__main__":
    main()
