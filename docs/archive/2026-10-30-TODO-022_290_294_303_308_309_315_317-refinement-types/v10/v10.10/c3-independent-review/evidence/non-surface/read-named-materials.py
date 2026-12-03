#!/usr/bin/env python3
"""独立named入力の実三資料と版・省略値・実装IDを読み、残る差を保存する。"""
import argparse
import collections
import copy
import gzip
import hashlib
import json
import subprocess
from pathlib import Path
from read_payload_support import differences

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def canon(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--objects", type=Path, required=True)
    parser.add_argument("--request", type=Path, required=True)
    args = parser.parse_args()
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    request_raw = args.request.read_bytes()
    request = json.loads(request_raw)
    parts = json.loads((HERE / "parts.json").read_bytes())
    for ref in request["files"]:
        item = parts[ref["side"]][ref["part"]]
        assert item["machine"] == ref["machine"]
        original, = [x for x in item["part"]["artifacts"] if x["path"] == ref["path"]]
        assert original == {k: ref[k] for k in ("path", "bytes", "sha256")}
        path = args.objects / ref["sha256"]
        raw = path.read_bytes()
        assert len(raw) == ref["bytes"] and sha(raw) == ref["sha256"]
        pool[ref["sha256"]] = str(path.resolve().relative_to(R.resolve()))
    candidates = [json.loads(line) for line in gzip.open(HERE / "candidates.jsonl.gz", "rt")]
    material_rows = []
    standard_maps = {}
    standard_impl_maps = {}
    catalogs = {}
    for side, commit in (("old", "e8e88b8d6462f0cf34307f69dd199d6bb4b3d150"), ("c3", "b34f502269fa717c98150c05cc792f2a10e42012")):
        raw = subprocess.check_output(["git", "--no-optional-locks", "show", commit + ":formal/Benitoite/Exchange/standard/catalog.json"])
        catalog = json.loads(raw)
        catalogs[side] = dict(bytes=len(raw), sha256=sha(raw), revision=catalog["revision"], profile=catalog["profile"])
    for row in candidates:
        if not row["part"].startswith("named-input-") or "-proof/" in row["path"]:
            continue
        if not row["path"].endswith(("-corpus.json", "-builtins.json", "-stdlib.json", "-coverage.json")):
            continue
        values = []
        for side, key in (("old", "left"), ("c3", "right")):
            size, digest = row[key]
            raw = (R / pool[digest]).read_bytes()
            assert len(raw) == size and sha(raw) == digest
            value = json.loads(raw)
            if "standardTable" in value:
                assert value["standardTable"] == {"digest": catalogs[side]["sha256"], "revision": catalogs[side]["revision"], "profile": catalogs[side]["profile"]}
            values.append(value)
        material_rows.append((row, values))
        if row["path"].endswith("-stdlib.json"):
            mapping, refs = {}, []
            for old_input, new_input in zip(*[value["inputs"] for value in values]):
                left = {(x["kind"], canon(x["keys"][1:])): x for x in old_input["standardRefs"]}
                right = {(x["kind"], canon(x["keys"][1:])): x for x in new_input["standardRefs"]}
                assert len(left) == len(old_input["standardRefs"]) and left.keys() == right.keys()
                for identity, old_ref in left.items():
                    new_ref = right[identity]
                    if old_ref["keys"][0] != new_ref["keys"][0]:
                        mapping[old_ref["keys"][0]] = new_ref["keys"][0]
                        refs.append(dict(kind=identity[0], stable_keys=old_ref["keys"][1:], old=old_ref["keys"][0], c3=new_ref["keys"][0]))
            standard_maps[row["part"]] = mapping, refs
            impl_mapping, impl_refs = {}, []
            for old_input, new_input in zip(*[value["inputs"] for value in values]):
                left = {canon(x["bodyKeys"]): x for x in old_input.get("impls", [])}
                right = {canon(x["bodyKeys"]): x for x in new_input.get("impls", [])}
                assert len(left) == len(old_input.get("impls", [])) and left.keys() == right.keys()
                for identity, old_impl in left.items():
                    new_impl = right[identity]
                    if old_impl["name"] != new_impl["name"]:
                        impl_mapping[old_impl["name"]] = new_impl["name"]
                        impl_refs.append(dict(bodyKeys=json.loads(identity), old=old_impl["name"], c3=new_impl["name"]))
            standard_impl_maps[row["part"]] = impl_mapping, impl_refs
    results = []
    for row, values in material_rows:
        old, new = values
        normalized = copy.deepcopy(old)
        initial = differences(old, new)
        defaults = []

        def add_defaults(a, b, path=""):
            if isinstance(a, dict) and isinstance(b, dict):
                if "effectiveProofSteps" not in a and "effectiveProofSteps" in b:
                    selected = b["effectiveProofSteps"]
                    assert selected is None or type(selected) is int and selected == 100000
                    a["effectiveProofSteps"] = selected
                    defaults.append(dict(pointer=path + "/effectiveProofSteps", value=selected))
                for key in a.keys() & b.keys():
                    add_defaults(a[key], b[key], path + "/" + key)
            elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
                for index, (x, y) in enumerate(zip(a, b)):
                    add_defaults(x, y, path + "/" + str(index))

        add_defaults(normalized, new)
        version = None
        if normalized.get("version") != new.get("version"):
            version = [normalized.get("version"), new.get("version")]
            assert version == [19, 21]
            normalized["version"] = 21
        descriptors = []
        standard_impl_mapping, standard_impl_refs = standard_impl_maps.get(row["part"], ({}, []))
        renames = dict(standard_impl_mapping)
        for old_input, new_input in zip(normalized.get("inputs", []), new.get("inputs", [])):
            assert (old_input.get("group"), old_input.get("name")) == (new_input.get("group"), new_input.get("name"))
            impls_old, impls_new = old_input.get("impls", []), new_input.get("impls", [])
            def descriptor(impl):
                if "cls" in impl:
                    return canon({k: impl[k] for k in ("cls", "target", "dictParams", "tparams")})
                return canon({"bodyKeys": impl["bodyKeys"]})
            left = {descriptor(x): x for x in impls_old}
            right = {descriptor(x): x for x in impls_new}
            assert len(left) == len(impls_old) and len(right) == len(impls_new) and left.keys() == right.keys()
            for key in left:
                if left[key]["name"] != right[key]["name"]:
                    renames[left[key]["name"]] = right[key]["name"]
                    descriptors.append(dict(input=[old_input.get("group"), old_input.get("name")], descriptor=json.loads(key),
                                            old=left[key]["name"], c3=right[key]["name"]))
        rename_fields = []

        def rename(value, path=""):
            if isinstance(value, dict):
                for key, item in value.items():
                    if isinstance(item, str) and key in ("name", "implementation"):
                        changed = renames.get(item)
                        if changed is None:
                            for before, after in renames.items():
                                if item.endswith(" (" + before + ")"):
                                    changed = item[:-len(before)-1] + after + ")"
                                    break
                        if changed is not None:
                            rename_fields.append(dict(pointer=path + "/" + key, old=item, c3=changed))
                            value[key] = changed
                    elif isinstance(item, (dict, list)):
                        rename(item, path + "/" + key)
            elif isinstance(value, list):
                for index, item in enumerate(value):
                    rename(item, path + "/" + str(index))

        rename(normalized)
        standard_mapping, standard_refs = standard_maps.get(row["part"], ({}, []))
        standard_rewrites = []

        def standard(value, path=""):
            if isinstance(value, dict):
                for key, child in value.items():
                    standard(child, path + "/" + key)
            elif isinstance(value, list):
                for index, child in enumerate(value):
                    pointer = path + "/" + str(index)
                    if isinstance(child, str) and child in standard_mapping:
                        assert path.endswith("/coverageView") or "/standardRefs/" in path and path.endswith("/keys")
                        standard_rewrites.append(dict(pointer=pointer, old=child, c3=standard_mapping[child]))
                        value[index] = standard_mapping[child]
                    else:
                        standard(child, pointer)

        standard(normalized)
        if "standardTable" in normalized:
            normalized["standardTable"] = copy.deepcopy(new["standardTable"])
        occurrence_changes = []
        if row["path"].endswith("-coverage.json"):
            for i, (a, b) in enumerate(zip(normalized["inputs"], new["inputs"])):
                assert (a["group"], a["name"]) == (b["group"], b["name"])
                for j, (left, right) in enumerate(zip(a.get("matches", []), b.get("matches", []))):
                    if left.get("node") != right.get("node"):
                        stripped_left, stripped_right = [copy.deepcopy(x) for x in (left, right)]
                        old_node, new_node = stripped_left.pop("node"), stripped_right.pop("node")
                        assert canon(stripped_left) == canon(stripped_right)
                        occurrence_changes.append(dict(pointer=f"/inputs/{i}/matches/{j}/node", old=old_node, c3=new_node,
                                                       all_other_occurrence_fields_equal=True))
                        left["node"] = new_node
        remaining = differences(normalized, new)
        results.append(dict(part=row["part"], path=row["path"], left=row["left"], right=row["right"],
                            original_differences=initial, effective_proof_steps_additions=defaults, version=version,
                            descriptor_bijections=descriptors, renamed_fields=rename_fields, remaining=remaining,
                            standard_reference_bijections=standard_refs, standard_reference_rewrites=standard_rewrites,
                            standard_impl_bijections=standard_impl_refs, coverage_occurrence_changes=occurrence_changes,
                            semantic_complete=not remaining))
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", files=results,
                  actual_git_catalogs=catalogs,
                  accepted_request=dict(bytes=len(request_raw), sha256=sha(request_raw)),
                  rejected_preliminary_request="旧7部分22参照のmachineを中央へ誤記した初稿。元合成による入口検査で取得前に拒否され、実所有M1へ修正した別要求を採用。",
                  summary=dict(files=len(results), remaining_files=sum(bool(x["remaining"]) for x in results),
                               effective_proof_steps_additions=sum(len(x["effective_proof_steps_additions"]) for x in results),
                               null_additions=sum(y["value"] is None for x in results for y in x["effective_proof_steps_additions"]),
                               default_100000_additions=sum(y["value"] == 100000 for x in results for y in x["effective_proof_steps_additions"])),
                  limitation="省略値の挿入位置・実装descriptor・実フィールド差を記録する。外部意味の全入力同値の主張ではない。",
                  product_or_remote_execution=False, designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "named-materials-reading.json").write_bytes(raw)
    print(json.dumps(dict(summary=output["summary"], bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
