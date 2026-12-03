#!/usr/bin/env python3
"""新規の二つの必須入口を、固定例・実照会・回答・再検査へ結ぶ。"""
import collections
import hashlib
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]
C3 = "b34f502269fa717c98150c05cc792f2a10e42012"
OLD = "e8e88b8d6462f0cf34307f69dd199d6bb4b3d150"


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    observed = json.loads((HERE / "payload-reading.json").read_bytes())
    refs = {x["path"]: x["right"] for x in observed["pairs"]
            if x["part"] == "entry-acceptance-0000" and x["right"]}
    read_refs = []

    def load(path):
        size, digest = refs[path]
        raw = (R / pool[digest]).read_bytes()
        assert len(raw) == size and sha(raw) == digest
        read_refs.append(dict(path=path, bytes=size, sha256=digest))
        return json.loads(raw)

    source = "crates/benitoite/tests/desugar_export/entry-acceptance/cases.json"
    source_refs, cases = [], {}
    for side, commit in (("old", OLD), ("c3", C3)):
        raw = subprocess.check_output(["git", "--no-optional-locks", "show", commit + ":" + source])
        cases[side] = json.loads(raw)
        source_refs.append(dict(side=side, commit=commit, path=source, bytes=len(raw), sha256=sha(raw)))
    assert len(cases["old"]) == 13 and len(cases["c3"]) == 15
    assert cases["old"] == cases["c3"][:13]
    additions = cases["c3"][13:]
    assert [x["key"]["input"] for x in additions] == ["contravariant-paren-head-counterpart", "length-lower-bound"]
    results = []
    for case in additions:
        name = case["key"]["input"]
        prefix = "data/desugar/entry-acceptance-comparison/" + name + "/"
        documents = {key: load(prefix + path) for key, path in {
            "original": "original.json", "queries": "queries-1/queries.json", "query_index": "queries-1/index.json",
            "responses": "responses-1.json", "answers": "answers-1.json", "recheck": "recheck-1.json",
            "next_index": "queries-2/index.json", "certificates": "certificates-1/certificates.json",
            "certificate_index": "certificates-1/index.json"}.items()}
        q, a, report = [documents[key] for key in ("queries", "responses", "recheck")]
        assert q["basis"] == a["basis"] == report["proofExchange"]["basis"]
        assert q["basis"]["key"] == case["key"]
        assert q["round"] == a["round"] == 1
        assert a["queriesSha256"] == refs[prefix + "queries-1/queries.json"][1]
        assert len(q["queryRows"]) == len(a["responses"]) == 6
        assert all(x["status"] == "proved" and x["reason"] is None and x["certificate"] is not None for x in a["responses"])
        assert all(x["usedOperations"] == len(x["actions"]) <= q["queryRows"][i]["comparisonLimit"]
                   for i, x in enumerate(a["responses"]))
        run, = documents["answers"]["runs"]
        assert run["basis"] == q["basis"]
        for item in run["rounds"]:
            for field in ("queries", "responses"):
                ref = item[field]
                assert refs[prefix + ref["path"]] == [ref["bytes"], ref["sha256"]]
        assert documents["original"]["result"]["ok"] is False
        assert documents["original"]["proofExchange"]["stage"] == "collected"
        assert report["result"] == {"ok": True}
        exchange = report["proofExchange"]
        assert exchange["stage"] == "rechecked" and exchange["reason"] is None
        status = collections.Counter(x["status"] for x in exchange["responses"])
        assert status == {"used": 1, "unused": 5}
        next_run, = documents["next_index"]["runs"]
        assert next_run["basis"] == q["basis"] and next_run["rounds"] == []
        certificate_run, = documents["certificate_index"]["runs"]
        assert certificate_run["basis"] == q["basis"]
        for item in certificate_run["rounds"]:
            ref = item["certificates"]
            assert refs[prefix + "certificates-1/" + ref["path"]] == [ref["bytes"], ref["sha256"]]
        results.append(dict(key=case["key"], fixed=case, round=1, answers=6, statuses=dict(status),
                            original_result_ok=False, original_stage="collected", final_result_ok=True,
                            final_stage="rechecked", next_round_empty=True))
    output = dict(candidate=C3, source_refs=source_refs, old_required=13, c3_required=15,
                  original_required_rows_equal=True, additions=results, original_refs=read_refs,
                  scope="新規26参照中の実比較18参照。残8参照はP1と共通の固定prepare入力。",
                  product_or_remote_execution=False, designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "new-entry-reading.json").write_bytes(raw)
    print(json.dumps(dict(cases=len(results), bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
