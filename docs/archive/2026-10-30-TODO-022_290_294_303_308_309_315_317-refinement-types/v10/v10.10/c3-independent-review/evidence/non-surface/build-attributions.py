#!/usr/bin/env python3
"""非表層9897候補の全件台帳。本文未読を意味完了へ昇格させない。"""
import collections
import gzip
import hashlib
import io
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main():
    payload = json.loads((HERE / "payload-reading.json").read_bytes())
    read = {(x["part"], x["path"]): x for x in payload["pairs"]}
    sources = json.loads((HERE / "new-role-source-bindings.json").read_bytes())
    fixed = {(x["part"], x["path"]): x for x in sources["bindings"]}
    aliases = {x["path"] for x in json.loads((HERE / "alias-materials-reading.json").read_bytes())["original_refs"]}
    entry = {x["path"] for x in json.loads((HERE / "new-entry-reading.json").read_bytes())["original_refs"]}
    named_path = HERE / "named-materials-reading.json"
    named = {(x["part"], x["path"]): x for x in json.loads(named_path.read_bytes())["files"]} if named_path.exists() else {}
    remaining_path = HERE / "remaining-sources-reading.json"
    remaining = {(x["part"], x["path"]): x for x in json.loads(remaining_path.read_bytes())["pairs"]} if remaining_path.exists() else {}
    owner_path = HERE / "interval-owner-bindings.json.gz"
    owners = {(x["part"], x["path"]): x for x in json.loads(gzip.decompress(owner_path.read_bytes()))["rows"]} if owner_path.exists() else {}
    official = json.loads(gzip.decompress((HERE / "official-reports-reading.json.gz").read_bytes()))
    official_raw = {(x["part"], x["path"]) for x in official["official_non_surface_raw"]}
    official_timing = {(x["part"], x["path"]) for x in official["official_non_surface_timing_only"]}
    derived_rows = json.loads((HERE / "derived-named-copies.json").read_bytes())["rows"]
    derived = {(x["part"], x["path"]): x for x in derived_rows}
    basis_pairs = {(x["left"][1], x["right"][1]) for x in derived_rows}
    negatives = {(x["part"], ref["path"]) for x in json.loads((HERE / "new-negatives-reading.json").read_bytes())["rows"] for ref in x["originals"]}
    named_impls = {(x["old"], x["c3"]) for value in named.values()
                   for x in value["descriptor_bijections"] + value["standard_impl_bijections"]}
    statuses = collections.Counter()
    output = []
    for line in gzip.open(HERE / "candidates.jsonl.gz", "rt"):
        row = json.loads(line)
        key = row["part"], row["path"]
        reading = read.get(key)
        refs = ["contracts.json: part=" + row["part"]]
        complete = False
        attribution = "fixed-plan-unit-role; payload difference not fully read"
        coverage = "role_only"
        if key in fixed:
            attribution = "new preparation copy equals the full candidate Git source blob"
            refs.append("new-role-source-bindings.json: " + fixed[key]["candidate_source"])
            coverage, complete = "fixed_source_bytes", True
        elif row["part"] == "p1-scope-0000" and row["path"] in aliases:
            attribution = "new alias range fixture output; actual input/type/effect/expected-rejection contract read"
            refs.append("alias-materials-reading.json")
            coverage, complete = "input_and_fixed_contract", True
        elif row["part"] == "entry-acceptance-0000" and row["path"] in entry:
            attribution = "new required entry; query/answer/certificate/recheck/empty-next-round linked"
            refs.append("new-entry-reading.json")
            coverage, complete = "full_changed_payload_contract", True
        elif row["path"].startswith("data/desugar/entry-acceptance/") and row["left"] is None:
            attribution = "new required entry preparation input; same bytes as entry-acceptance part"
            refs.append("new-entry-reading.json")
            coverage, complete = "fixed_preparation_input", True
        elif row["path"] == "data/standard-bodies/standard-bodies-input.json":
            attribution = "84 implementation descriptor bijections; four List index bodies changed"
            refs.extend(["standard-meaning.json", "source-bases.json: List.bnt"])
            coverage, complete = "all_typed_changed_fields", True
        elif key in named:
            attribution = "actual named material version/default/implementation descriptor read"
            refs.append("named-materials-reading.json")
            coverage, complete = "all_typed_changed_fields", named[key]["semantic_complete"]
        elif key in remaining:
            attribution = "fixed source comparison actual corpus/report: only interval version and rangeParams change"
            refs.append("remaining-sources-reading.json")
            coverage, complete = "all_typed_changed_fields", remaining[key]["semantic_complete"]
        elif key in derived:
            attribution = "actual staged input equals the already-read named source full bytes or its exact one-LF extension"
            refs.append("derived-named-copies.json")
            coverage, complete = "exact_derived_bytes_identity", True
        elif key in negatives:
            attribution = "new fixed previous-version rejection or returned-value mismatch negative; expected child exit and full report/stdout/stderr checked"
            refs.append("new-negatives-reading.json")
            coverage, complete = "fixed_negative_full_payload_contract", True
        elif reading is not None:
            refs.append("payload-reading.json: " + row["part"] + "/" + row["path"])
            if reading["attribution"] == "timing fields only":
                attribution = "only the fixed formal-plan timing fields differ"
                coverage, complete = "full_payload_except_approved_timing", True
            elif row["part"] == "named-input-checked-index-replay-0000" and row["path"].endswith("/program/report-1.json"):
                attribution = "same six queries/certificates; action trace adds one writeCertificate/node and one search/node"
                refs.append("checked-index-actions-reading.json")
                coverage, complete = "all_typed_changed_fields", True
            elif reading["differences"] and all(x["pointer"].endswith(("/builtinsSha256", "/corpusSha256", "/stdlibSha256")) for x in reading["differences"]):
                attribution = "only proof basis original-input fingerprints differ; all other observed fields equal"
                if all((x["old"], x["c3"]) in basis_pairs for x in reading["differences"]):
                    refs.extend(["derived-named-copies.json", "named-materials-reading.json"])
                    coverage, complete = "full_report_and_exact_input_identity", True
                else:
                    coverage = "full_report_fields; input-basis meaning requires named-materials or projection"
            elif reading["differences"] and row["part"].startswith("named-input-") and all(
                    (x["pointer"].endswith(("/builtinsSha256", "/corpusSha256", "/stdlibSha256")) and (x["old"], x["c3"]) in basis_pairs)
                    or x["pointer"].endswith(("/name", "/target")) and (x["old"], x["c3"]) in named_impls
                    for x in reading["differences"]):
                attribution = "all report differences are exact staged-input basis fingerprints or actual implementation descriptor bijections"
                refs.extend(["derived-named-copies.json", "named-materials-reading.json"])
                coverage, complete = "full_report_and_descriptor_identity", True
            elif reading["differences"] and all(x["pointer"] == "/version" and [x.get("old"), x.get("c3")] == [2, 3] for x in reading["differences"]):
                attribution = "interval report version 2 to 3; all remaining payload fields equal"
                refs.append("source-bases.json: interval source/exchange version contract")
                coverage, complete = "all_typed_changed_fields", True
            else:
                coverage = "full_original_bytes_and_typed_diff; detailed meaning remains bounded"
        input_owners = owners.get(key, {}).get("input_owners", {})
        owner_relation = None
        if input_owners:
            left_owner, right_owner = input_owners.get("old"), input_owners.get("c3")
            owner_relation = "one_sided" if not left_owner or not right_owner else "same_input" if left_owner["identity"] == right_owner["identity"] else "different_inputs_at_same_ordinal"
            attribution += "; source-analysis numeric suffix resolved through actual input order: " + owner_relation
            refs.append("interval-owner-bindings.json.gz")
            if owner_relation == "different_inputs_at_same_ordinal":
                attribution = "different actual input owners at the same invocation ordinal; not a counterpart comparison; " + attribution
            if not complete:
                refs.append("observation-differences-reading.json: full common Rust observation differences; source contract links to successful Lean comparisons")
                coverage += "; exact_input_owner_and_source_contract_inference"
        if key in official_timing and not complete:
            attribution = "official comparator timingOnly classification; local original payload not independently read"
            refs.append("official-reports-reading.json.gz")
            coverage = "official_timing_only_quoted"
        statuses[coverage] += 1
        output.append(dict(part=row["part"], path=row["path"], left=row["left"], right=row["right"],
                           attribution=attribution, basis_refs=refs, semantic_complete=complete,
                           coverage=coverage, original_payload_read=reading is not None or key in named or key in remaining,
                           official_classification="raw" if key in official_raw else "timingOnly",
                           actual_input_owners=input_owners, actual_input_owner_relation=owner_relation,
                           physical_pair_key=hashlib.sha256(json.dumps([row["left"], row["right"]], separators=(",", ":")).encode()).hexdigest(),
                           original_unit_owner={side: endpoint.get("owner") for side, endpoint in row["endpoints"].items() if endpoint is not None}))
    known_pairs = {x["physical_pair_key"]: x for x in output if x["semantic_complete"]}
    for row in output:
        if not row["semantic_complete"] and row["physical_pair_key"] in known_pairs:
            source = known_pairs[row["physical_pair_key"]]
            row["physical_pair_identity_reference_only"] = dict(part=source["part"], path=source["path"], left=source["left"], right=source["right"])
            row["physical_identity_does_not_complete_role_semantics"] = True
    statuses = collections.Counter(x["coverage"] for x in output)
    assert len(output) == 9897 and len({(x["part"], x["path"]) for x in output}) == len(output)
    raw = b"".join((json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode() for x in output)
    buffer = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=buffer, mtime=0) as stream:
        stream.write(raw)
    compressed = buffer.getvalue()
    (HERE / "attributions.jsonl.gz").write_bytes(compressed)
    summary = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", rows=len(output),
                   unique_physical_pairs=len({x["physical_pair_key"] for x in output}), duplicate_references=len(output)-len({x["physical_pair_key"] for x in output}),
                   official_raw=len(official_raw), official_timing_only=len(official_timing),
                   exact_input_owner_bindings=sum(bool(x["actual_input_owners"]) for x in output),
                   complete_changed_payload_or_fixed_source=sum(x["semantic_complete"] for x in output),
                   not_semantically_complete=sum(not x["semantic_complete"] for x in output), statuses=dict(statuses),
                   uncompressed=dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest()),
                   gzip=dict(bytes=len(compressed), sha256=hashlib.sha256(compressed).hexdigest()),
                   all_non_surface_semantics_attributed=False, designer_acceptance=False)
    (HERE / "attribution-summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(summary, ensure_ascii=False))


if __name__ == "__main__":
    main()
