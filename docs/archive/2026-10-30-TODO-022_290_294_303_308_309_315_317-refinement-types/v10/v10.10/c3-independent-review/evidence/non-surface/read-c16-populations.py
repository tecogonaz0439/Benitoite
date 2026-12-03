#!/usr/bin/env python3
"""固定期待524と拒否欄500を、分類と実keyで区別する。"""
import collections
import hashlib
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEAD = "b34f502269fa717c98150c05cc792f2a10e42012"


def main():
    refs = []

    def get(path):
        raw = subprocess.check_output(["git", "--no-optional-locks", "show", HEAD + ":" + path])
        refs.append(dict(commit=HEAD, path=path, bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest()))
        return json.loads(raw)

    expected = get("scripts/check/fixtures/formal-surface-expectations.json")
    manifest = get("crates/benitoite/tests/desugar_export/exchange-manifest.json")
    outside = {(x["group"], x["name"]): x.get("p1Outside", manifest["p1OutsideByGroup"].get(x["group"], []))
               for x in manifest["programs"] if x.get("p1Outside", manifest["p1OutsideByGroup"].get(x["group"], []))}
    keyed = {(x["key"]["group"], x["key"]["input"]): x for x in expected if x["comparison"] == "notComparable"}
    assert keyed.keys() == outside.keys()
    classes = collections.Counter((x["rust"]["status"], x["comparison"]) for x in expected)
    assert len(expected) == 524 and classes == {("rejected", "excluded"): 499, ("accepted", "notComparable"): 24, ("rejected", "expectedRejection"): 1}
    output = dict(candidate=HEAD, source_refs=refs, fixed_total=len(expected),
                  classes=[dict(rust_status=a, comparison=b, count=n) for (a, b), n in classes.items()],
                  catalog_outside=[dict(key=keyed[k]["key"], p1Outside=outside[k], comparison=keyed[k]["comparison"],
                                        rust=keyed[k]["rust"], lean=keyed[k]["lean"], reason=keyed[k]["reason"]) for k in sorted(outside)],
                  rejected_subset_count=sum(x["rust"]["status"] == "rejected" for x in expected),
                  catalog_outside_keyset_equal=True,
                  interpretation="固定期待524行と、rust.status=rejectedだけを数える現在側C16欄500行は母数の定義が異なる。24は同じ実keyでmanifestのcatalog外へ結ぶ。500だけを524期待全体の件数と呼ばず、catalog外24のRust受理を診断拒否へ足さない。",
                  current_reader_source="surface_content.py:69-73 in current-readback-b34f50226", designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "c16-populations.json").write_bytes(raw)
    print(json.dumps(dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())))


if __name__ == "__main__":
    main()
