#!/usr/bin/env python3
"""全入力の限定投影を元SHAへ結び、連番ではなく実入力のキーで比較する。"""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def canon(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--projections", type=Path, required=True)
    args = p.parse_args()
    index_raw = (args.projections / "index.json").read_bytes()
    index = json.loads(index_raw)
    request_raw = (HERE / "large-meaning-04.request.json").read_bytes()
    request = json.loads(request_raw)
    assert index["request_sha256"] == sha(request_raw)
    assert index["reader_sha256"] == sha((HERE / "project-interval.py").read_bytes())
    assert index["helper_sha256"] == sha((HERE / "projection-helper.py").read_bytes())
    assert len(index["files"]) == len(request["files"]) == 35
    selected = {(x["side"], x["path"]): x for x in request["files"]}
    catalog, inventory, owner_count = {}, [], 0
    owner_file = (HERE / "interval-input-owners.jsonl.gz").open("wb")
    owner_stream = gzip.GzipFile(filename="", mode="wb", fileobj=owner_file, mtime=0)
    for receipt in index["files"]:
        ref = receipt["source"]
        assert ref == selected[ref["side"], ref["path"]]
        assert receipt["original_full_bytes_hashed"] and receipt["all_original_inputs_parsed"]
        path = args.projections / receipt["projection_file"]
        raw = path.read_bytes()
        assert {"bytes": len(raw), "sha256": sha(raw)} == receipt["projection"]
        digest = hashlib.sha256()
        rows = {}
        del raw
        with gzip.open(path, "rb") as stream:
          for ordinal, line in enumerate(stream):
            digest.update(line)
            row = json.loads(line)
            assert row["ordinal"] == ordinal
            key = canon(row["identity"])
            assert key not in rows
            # 元の入力全体の指紋は保持する。指定例以外の本文値はこの投影の範囲外。
            row.pop("selected_full_row", None)
            if "interval-material.json" in ref["path"]:
                owner = dict(side=ref["side"], source_path=ref["path"], source_sha256=ref["sha256"],
                                         ordinal=ordinal, identity=row["identity"],
                                         whole_input=row["whole_input"],
                                         definitions=[dict(module=m["identity"].get("name"),
                                                           definition=d["identity"].get("name"),
                                                           rangeParams=d["identity"].get("rangeParams"),
                                                           fields={k: v for k, v in d["fields"].items() if k in ("body", "params", "type", "rangeParams")}) for m in row.get("modules", []) for d in m["definitions"]])
                owner_stream.write((canon(owner) + "\n").encode())
                owner_count += 1
            row.pop("modules", None)
            row.pop("definitions", None)
            row.pop("object_array_nodes", None)
            rows[key] = row
        assert len(rows) == receipt["rows"] and digest.hexdigest() == receipt["projected_rows_sha256"]
        catalog[ref["side"], ref["path"]] = rows
        inventory.append(dict(source=ref, rows=len(rows), projection=receipt["projection"],
                              projected_rows_sha256=digest.hexdigest(), header=receipt["header"]))
    owner_stream.close()
    owner_file.close()
    comparisons = []
    for path in sorted({path for side, path in catalog}):
        old, new = catalog.get(("old", path)), catalog.get(("c3", path))
        if old is None or new is None:
            comparisons.append(dict(path=path, sides=[side for side in ("old", "c3") if (side, path) in catalog],
                                    paired_in_this_projection=False))
            continue
        changed = []
        for key in sorted(old.keys() & new.keys()):
            a, b = old[key], new[key]
            fields = sorted(k for k in a["top_fields"].keys() | b["top_fields"].keys() if a["top_fields"].get(k) != b["top_fields"].get(k))
            meaning_changes = [{"field": k, "old": a["meaning"].get(k), "c3": b["meaning"].get(k)}
                               for k in sorted(a["meaning"].keys() | b["meaning"].keys())
                               if canon(a["meaning"].get(k)) != canon(b["meaning"].get(k))]
            histogram_changes = [{"field": k, "old": a["semantic_value_histograms"].get(k), "c3": b["semantic_value_histograms"].get(k)}
                                 for k in sorted(a["semantic_value_histograms"].keys() | b["semantic_value_histograms"].keys())
                                 if canon(a["semantic_value_histograms"].get(k)) != canon(b["semantic_value_histograms"].get(k))]
            if fields:
                changed.append(dict(identity=a["identity"], old_ordinal=a["ordinal"], c3_ordinal=b["ordinal"],
                                    old_whole_input=a["whole_input"], c3_whole_input=b["whole_input"],
                                    top_fields_changed=fields, meaning_changes=meaning_changes,
                                    semantic_histogram_changes=histogram_changes))
        comparisons.append(dict(path=path, paired_in_this_projection=True, old_inputs=len(old), c3_inputs=len(new),
                                added=[new[k]["identity"] for k in sorted(new.keys() - old.keys())],
                                removed=[old[k]["identity"] for k in sorted(old.keys() - new.keys())],
                                common_inputs=len(old.keys() & new.keys()), changed=changed,
                                changed_input_count=len(changed)))
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", original_index=dict(bytes=len(index_raw), sha256=sha(index_raw)),
                  inventory=inventory, comparisons=comparisons, input_owner_rows=owner_count,
                  rows=sum(x["rows"] for x in inventory),
                  limitation="全入力キー・計数・除外・型/本体子欄の指紋と選択意味値の照合。指紋だけの本体差の意味解釈完了を主張しない。",
                  all_non_surface_semantics_attributed=False, designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "projection-reading.json").write_bytes(raw)
    print(json.dumps(dict(files=len(inventory), rows=output["rows"], owner_rows=owner_count, bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
