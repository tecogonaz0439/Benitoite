#!/usr/bin/env python3
"""保存した非表層読解票を再集計する。製品・別機・Gitは起動しない。"""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path

C3 = "b34f502269fa717c98150c05cc792f2a10e42012"


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--evidence", type=Path, default=Path(__file__).resolve().parent)
    p.add_argument("--out", type=Path, required=True)
    args = p.parse_args()
    assert not args.out.exists()
    used = []

    def data(name):
        candidates = [args.evidence / name, args.evidence / (name + ".gz")]
        path = next(x for x in candidates if x.is_file())
        raw = path.read_bytes()
        used.append(dict(file=path.name, bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest()))
        return gzip.decompress(raw) if path.suffix == ".gz" else raw

    def load(name):
        return json.loads(data(name))

    rows = [json.loads(line) for line in data("attributions.jsonl.gz").splitlines()]
    assert len(rows) == len({(x["part"], x["path"]) for x in rows}) == 9897
    classification = collections.Counter(x["official_classification"] for x in rows)
    assert classification == {"raw": 9661, "timingOnly": 236}
    assert len({x["physical_pair_key"] for x in rows}) == 5008
    owner = load("interval-owner-bindings.json.gz")
    assert len(owner["rows"]) == 6044 and owner["unresolved_rows"] == []
    assert sum(bool(x["actual_input_owners"]) for x in rows) == 6044
    relations = collections.Counter(x["actual_input_owner_relation"] for x in rows if x["actual_input_owners"])
    assert relations == {"different_inputs_at_same_ordinal": 4556, "same_input": 1328, "one_sided": 160}
    contracts = load("contracts.json")
    assert contracts["candidate"] == C3 and contracts["comparison_units"] == 70
    comparisons = [x for x in contracts["parts"] if x["category"] == "comparison"]
    assert len(comparisons) == 70
    assert all(x["fixed_unit_fields_equal"] and x["argv_contract_equal"] and x["part_exit_equal"] and x["child_exits_equal"] and x["counts_equal"] for x in comparisons)
    assert len(contracts["non_surface_row_changes"]) == 1 and contracts["non_surface_row_changes"][0]["part"] == "budget-whole-inner-0000"
    assert len(contracts["producer_bindings"]) == 560 and contracts["build_parts"] == dict(old=28, c3=18)
    official = load("official-reports-reading.json.gz")
    assert official["official_non_surface_raw_count"] == 9661
    assert official["official_non_surface_timing_only_count"] == 236
    assert official["difference_kinds"] == {"row": 89152, "counts": 56, "part": 12, "result": 4}
    assert official["total_differences"] == 89224 and len(official["non_surface_part_changes"]) == 1
    named = load("named-materials-reading.json")
    assert named["summary"] == dict(files=33, remaining_files=0, effective_proof_steps_additions=61, null_additions=7, default_100000_additions=54)
    remaining = load("remaining-sources-reading.json")
    assert remaining["summary"] == dict(references=168, unique_physical_pairs=84, remaining_pairs=0)
    observation = load("observation-differences-reading.json")
    assert observation["counts"] == dict(old_inputs=1414, c3_inputs=1452, common_inputs=1414, changed_inputs=309, changed_fields=45651)
    assert observation["field_classes"] == dict(source_position_mapped=34872, node_id=10775, actual_operations=4)
    assert not any(x["source_position_not_mapped"] for x in observation["per_input"])
    assert sum(observation["patterns"].values()) == 45651
    actions = load("checked-index-actions-reading.json")
    assert len(actions["responses"]) == 6 and actions["query_rows_equal"]
    assert all(x["certificate_equal"] and x["old_used"] == 10964 and x["c3_used"] == 10966 for x in actions["responses"])
    c16 = load("c16-populations.json")
    assert c16["fixed_total"] == 524 and c16["rejected_subset_count"] == 500 and len(c16["catalog_outside"]) == 24 and c16["catalog_outside_keyset_equal"]
    assert sum(x["semantic_complete"] for x in rows) == 660
    assert not any(x["semantic_complete"] and x.get("physical_identity_does_not_complete_role_semantics") for x in rows)
    summary = dict(candidate=C3, checks_passed=True, references=9897, unique_physical_pairs=5008, duplicate_references=4889,
                   official_classification=dict(classification), exact_input_owner_bindings=6044, owner_relations=dict(relations),
                   directly_verified_changed_payload_or_fixed_contract=660, limited_or_quoted=9237,
                   all_raw_payload_leaf_semantics_independently_read=False,
                   unresolved_direct_cause=["CheckedIndex action trace +2", "range-selection-waits .main interval operation -1"],
                   new_product_or_remote_execution=False, designer_acceptance=False, inputs=used)
    raw = (json.dumps(summary, ensure_ascii=False, indent=2) + "\n").encode()
    with args.out.open("xb") as stream:
        stream.write(raw)
    print(json.dumps(dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest(), checks_passed=True)))


if __name__ == "__main__":
    main()
