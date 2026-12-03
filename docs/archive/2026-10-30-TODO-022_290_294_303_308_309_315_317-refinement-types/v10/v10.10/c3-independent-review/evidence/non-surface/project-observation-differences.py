#!/usr/bin/env python3
"""旧新の完了済みRust区間観測を全実入力で比較し、異なるleafだけを返す。"""
import argparse
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def canon(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False)


def file_hash(path):
    h = hashlib.sha256()
    size = 0
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
            size += len(block)
    return dict(bytes=size, sha256=h.hexdigest())


def diff(old, new):
    pending, rows = [("", old, new)], []
    while pending:
        pointer, left, right = pending.pop()
        if type(left) is not type(right):
            rows.append(dict(pointer=pointer, old=left, c3=right))
        elif isinstance(left, dict):
            for key in sorted(left.keys() | right.keys(), reverse=True):
                if key not in left or key not in right:
                    rows.append(dict(pointer=pointer + "/" + key, old=left.get(key), c3=right.get(key), presence_changed=True))
                else:
                    pending.append((pointer + "/" + key, left[key], right[key]))
        elif isinstance(left, list):
            if len(left) != len(right):
                rows.append(dict(pointer=pointer, old=left, c3=right, array_length_changed=True))
            else:
                pending.extend((pointer + "/" + str(i), left[i], right[i]) for i in range(len(left) - 1, -1, -1))
        elif left != right:
            rows.append(dict(pointer=pointer, old=left, c3=right))
    return rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--old-root", type=Path, required=True)
    p.add_argument("--c3-root", type=Path, required=True)
    p.add_argument("--request", type=Path, required=True)
    p.add_argument("--helper", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    a = p.parse_args()
    assert not a.out.exists()
    request_raw = a.request.read_bytes()
    request = json.loads(request_raw)
    assert sha(a.helper.read_bytes()) == request["helper_sha256"]
    spec = importlib.util.spec_from_file_location("fixed_reader", a.helper)
    reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reader)
    roots = dict(old=a.old_root.resolve(), c3=a.c3_root.resolve())
    paths, identities = {}, {}
    for ref in request["files"]:
        side = ref["side"]
        root = roots[side]
        raw = (root / "results.json").read_bytes()
        assert sha(raw) == request["resultsSha256"][side]
        result = json.loads(raw)
        for selection in result["parts"]:
            raw = (root / selection["resultPath"]).read_bytes()
            assert sha(raw) == selection["sha256"]
            part = json.loads(raw)
            if part["id"] != ref["part"]:
                continue
            assert selection["machine"] == ref["machine"]
            original, = [x for x in part["artifacts"] if x["path"] == ref["path"]]
            assert original == {k: ref[k] for k in ("path", "bytes", "sha256")}
            path = root / selection["resultPath"]
            path = path.parent / ref["path"]
            assert path.resolve().is_relative_to(root)
            assert file_hash(path) == {k: ref[k] for k in ("bytes", "sha256")}
            stat = path.stat()
            paths[side] = path
            identities[side] = (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns)
            break
        assert side in paths
    offsets = {}

    def locate(row, span):
        assert row["name"] not in offsets
        offsets[row["name"]] = span

    new_header = reader.array_header(paths["c3"], "inputs", None, locate=locate)
    a.out.mkdir(parents=True)
    counts = dict(old_inputs=0, c3_inputs=len(offsets), common_inputs=0, changed_inputs=0, changed_fields=0)
    seen = set()
    output_path = a.out / "differences.jsonl.gz"
    with output_path.open("xb") as sink, gzip.GzipFile(filename="", mode="wb", fileobj=sink, mtime=0) as output, paths["c3"].open("rb") as current:
        def visit(old):
            counts["old_inputs"] += 1
            name = old["name"]
            assert name not in seen
            seen.add(name)
            assert name in offsets, ("old input removed", name)
            offset, size = offsets[name]
            current.seek(offset)
            new = json.loads(current.read(size))
            assert new["name"] == name
            counts["common_inputs"] += 1
            changes = diff(old, new)
            if changes:
                counts["changed_inputs"] += 1
                counts["changed_fields"] += len(changes)
                output.write((canon(dict(name=name, old_canonical_sha256=sha(canon(old).encode()),
                    c3_canonical_sha256=sha(canon(new).encode()), differences=changes)) + "\n").encode())

        old_header = reader.array_header(paths["old"], "inputs", visit)
    for side, path in paths.items():
        stat = path.stat()
        assert (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns) == identities[side]
        ref, = [x for x in request["files"] if x["side"] == side]
        assert file_hash(path) == {k: ref[k] for k in ("bytes", "sha256")}
    index = dict(request_sha256=sha(request_raw), reader_sha256=sha(Path(__file__).read_bytes()),
                 helper_sha256=sha(a.helper.read_bytes()), originals=request["files"], counts=counts,
                 added_names=sorted(offsets.keys() - seen), removed_names=[], old_header=old_header,
                 c3_header=new_header, differences=file_hash(output_path), all_differing_values_preserved=True,
                 product_execution=False, formal_stage_execution=False, read_only_originals=True, designer_acceptance=False)
    (a.out / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(counts))


if __name__ == "__main__":
    main()
