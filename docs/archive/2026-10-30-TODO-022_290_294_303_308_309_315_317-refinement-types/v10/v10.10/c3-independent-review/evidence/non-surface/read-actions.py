#!/usr/bin/env python3
"""受領済みの旧新照会・action列を読む。製品も別機も起動しない。"""
import collections
import difflib
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    request = json.loads((HERE / "checked-index-05.request.json").read_bytes())
    values, originals = {}, []
    for ref in request["files"]:
        path = R / "c3-formal-intake/observed/checked-index-actions-05/objects" / ref["sha256"]
        raw = path.read_bytes()
        assert len(raw) == ref["bytes"] and sha(raw) == ref["sha256"]
        values[ref["side"], Path(ref["path"]).name] = json.loads(raw)
        originals.append(ref)
    old_q, new_q = [values[side, "queries.json"] for side in ("old", "c3")]
    old_a, new_a = [values[side, "response-0-0.json"] for side in ("old", "c3")]
    assert old_q["queryRows"] == new_q["queryRows"]
    assert len(old_q["queryRows"]) == len(old_a["responses"]) == len(new_a["responses"]) == 6
    rows = []
    for index, (old, new) in enumerate(zip(old_a["responses"], new_a["responses"])):
        assert set(old) == set(new)
        for key in set(old) - {"actions", "usedOperations"}:
            assert old[key] == new[key], (index, key)
        assert old["usedOperations"] == len(old["actions"]) == 10964
        assert new["usedOperations"] == len(new["actions"]) == 10966
        left, right = [[canonical(x) for x in row["actions"]] for row in (old, new)]
        edits = []
        for tag, i, j, k, l in difflib.SequenceMatcher(a=left, b=right, autojunk=False).get_opcodes():
            if tag != "equal":
                edits.append(dict(kind=tag, old_range=[i, j], c3_range=[k, l],
                                  old=old["actions"][i:j], c3=new["actions"][k:l]))
        assert len(edits) == 2 and all(x["kind"] == "insert" for x in edits)
        additions = collections.Counter(right) - collections.Counter(left)
        assert additions == collections.Counter({
            canonical({"work": {"op": "node", "phase": "search"}}): 1,
            canonical({"work": {"op": "node", "phase": "writeCertificate"}}): 1,
        })
        rows.append(dict(response=index, query_sha256=sha(canonical(old_q["queryRows"][index]).encode()),
                         certificate_sha256=sha(canonical(old["certificate"]).encode()),
                         certificate_equal=True, response_except_actions_and_used_equal=True,
                         old_used=10964, c3_used=10966, edits=edits))
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", originals=originals,
                  query_rows_equal=True, responses=rows,
                  conclusion="同じ6照会・証明書に対する実action列の追加2操作。実装内でその操作を発した分岐は未確定。",
                  final_report_basis="payload-reading.json: named-input-checked-index-replay-0000 program/report-1.json",
                  final_selection={"used": 1, "unused": 5}, designer_acceptance=False,
                  product_or_remote_execution=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "checked-index-actions-reading.json").write_bytes(raw)
    print(json.dumps(dict(responses=len(rows), bytes=len(raw), sha256=sha(raw)), ensure_ascii=False))


if __name__ == "__main__":
    main()
