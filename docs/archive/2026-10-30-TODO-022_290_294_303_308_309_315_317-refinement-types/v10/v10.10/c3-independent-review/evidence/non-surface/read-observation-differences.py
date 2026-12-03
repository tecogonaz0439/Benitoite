#!/usr/bin/env python3
"""全差投影を検証し、出現ID・元ソース位置・実解析費用を区別する。"""
import argparse
import collections
import difflib
import gzip
import hashlib
import json
import posixpath
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = "e8e88b8d6462f0cf34307f69dd199d6bb4b3d150"
C3 = "b34f502269fa717c98150c05cc792f2a10e42012"


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def tree(commit):
    raw = subprocess.check_output(["git", "--no-optional-locks", "ls-tree", "-rz", "-r", commit, "--", "crates/benitoite/testdata"])
    return {entry.split(b"\t", 1)[1].decode(): entry.split(b"\t", 1)[0].split()[2].decode() for entry in raw.split(b"\0") if entry}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collection", type=Path, required=True)
    args = parser.parse_args()
    index_raw = (args.collection / "index.json").read_bytes()
    index = json.loads(index_raw)
    assert index["request_sha256"] == sha((HERE / "observation-differences-08.request.json").read_bytes())
    assert index["reader_sha256"] == sha((HERE / "project-observation-differences.py").read_bytes())
    assert index["helper_sha256"] == sha((HERE / "projection-helper.py").read_bytes())
    raw = (args.collection / "differences.jsonl.gz").read_bytes()
    assert dict(bytes=len(raw), sha256=sha(raw)) == index["differences"]
    rows = [json.loads(line) for line in gzip.decompress(raw).splitlines()]
    projection = json.loads((HERE / "projection-reading.json").read_bytes())
    comparison, = [x for x in projection["comparisons"] if x["path"] == "data/desugar/named-programs-interval/interval-observations.json"]
    previous = {x["identity"]["name"]: x for x in comparison["changed"]}
    assert {x["name"] for x in rows} == previous.keys()
    trees = dict(old=tree(OLD), c3=tree(C3))
    selected_paths = {}
    for row in rows:
        prefix = "crates/benitoite/" + row["name"].split(":", 1)[1]
        selected_paths[row["name"]] = sorted(path for path in trees["old"].keys() & trees["c3"].keys()
                                            if path == prefix or path.startswith(prefix + "/") and path.endswith(".bnt"))
    blob_names = sorted({trees[side][path] for paths in selected_paths.values() for path in paths for side in ("old", "c3")})
    output = subprocess.check_output(["git", "--no-optional-locks", "cat-file", "--batch"], input=("\n".join(blob_names) + "\n").encode())
    cursor, blobs = 0, {}
    for expected in blob_names:
        end = output.index(b"\n", cursor)
        name, kind, size = output[cursor:end].split()
        assert name.decode() == expected and kind == b"blob"
        cursor = end + 1
        value = output[cursor:cursor + int(size)]
        assert hashlib.sha1(b"blob " + str(len(value)).encode() + b"\0" + value).hexdigest() == expected
        blobs[expected] = value
        cursor += int(size) + 1
    assert cursor == len(output)
    dependency_refs = []
    for input_name, initial in selected_paths.items():
        selected, pending = set(initial), list(initial)
        while pending:
            path = pending.pop()
            for side in ("old", "c3"):
                blob = trees[side][path]
                if blob not in blobs:
                    value = subprocess.check_output(["git", "--no-optional-locks", "cat-file", "blob", blob])
                    assert hashlib.sha1(b"blob " + str(len(value)).encode() + b"\0" + value).hexdigest() == blob
                    blobs[blob] = value
                source = blobs[blob].decode()
                for block in re.findall(r"(?ms)^\s*dependency\b.*?^\s*end dependency\b", source):
                    for relative in re.findall(r'(?m)^\s*path\s+"([^"\n]+)"', block):
                        root = posixpath.normpath(posixpath.join(posixpath.dirname(path), relative))
                        assert root.startswith("crates/benitoite/testdata/")
                        files = sorted(p for p in trees["old"].keys() & trees["c3"].keys()
                                       if p == root or p.startswith(root + "/") and p.endswith(".bnt"))
                        dependency_refs.append(dict(input=input_name, side=side, declaring_source=path, relative=relative,
                                                    resolved_fixture_root=root, resolved_source_files=files))
                        for dependency in files:
                            if dependency not in selected:
                                selected.add(dependency)
                                pending.append(dependency)
                                for endpoint in ("old", "c3"):
                                    name = trees[endpoint][dependency]
                                    if name not in blobs:
                                        value = subprocess.check_output(["git", "--no-optional-locks", "cat-file", "blob", name])
                                        assert hashlib.sha1(b"blob " + str(len(value)).encode() + b"\0" + value).hexdigest() == name
                                        blobs[name] = value
        selected_paths[input_name] = sorted(selected)
    maps = {}
    sources = []
    for path in sorted({p for paths in selected_paths.values() for p in paths}):
        left, right = [blobs[trees[side][path]] for side in ("old", "c3")]
        a, b = left.splitlines(keepends=True), right.splitlines(keepends=True)
        prefix_a, prefix_b = [0], [0]
        for line in a:
            prefix_a.append(prefix_a[-1] + len(line))
        for line in b:
            prefix_b.append(prefix_b[-1] + len(line))
        maps[path] = [(prefix_a[i], prefix_a[j], prefix_b[k] - prefix_a[i])
                      for tag, i, j, k, l in difflib.SequenceMatcher(a=a, b=b, autojunk=False).get_opcodes() if tag == "equal"]
        sources.append(dict(path=path, old=dict(blob_sha1=trees["old"][path], bytes=len(left), sha256=sha(left)),
                            c3=dict(blob_sha1=trees["c3"][path], bytes=len(right), sha256=sha(right))))
    patterns, node_deltas, counts = collections.Counter(), collections.Counter(), collections.Counter()
    details, costs = [], []
    for row in rows:
        prior = previous[row["name"]]
        assert row["old_canonical_sha256"] == prior["old_whole_input"]["canonical_sha256"]
        assert row["c3_canonical_sha256"] == prior["c3_whole_input"]["canonical_sha256"]
        mapped, unbound = collections.Counter(), []
        for change in row["differences"]:
            pattern = re.sub(r"/[0-9]+", "/*", change["pointer"])
            patterns[pattern] += 1
            assert not change.get("array_length_changed") and not change.get("presence_changed")
            old, new = change["old"], change["c3"]
            if change["pointer"].endswith("/node"):
                assert type(old) is type(new) is int
                node_deltas[new - old] += 1
                counts["node_id"] += 1
            elif type(old) is type(new) is int:
                assert any(token in change["pointer"] for token in ("/span/", "/primary/", "/originSpan/"))
                matching = [path for path in selected_paths[row["name"]] if any(start <= old <= end and old + delta == new for start, end, delta in maps[path])]
                if matching:
                    mapped[matching[0]] += 1
                    counts["source_position_mapped"] += 1
                else:
                    unbound.append(change)
                    counts["source_position_not_mapped"] += 1
            else:
                assert type(old) is type(new) is str and change["pointer"].endswith("/operations")
                assert row["name"] == "golden:testdata/eval/range-selection-waits.bnt"
                assert int(new) == int(old) - 1
                costs.append(dict(name=row["name"], **change))
                counts["actual_operations"] += 1
        details.append(dict(name=row["name"], changed_fields=len(row["differences"]),
                            source_position_mapped=dict(mapped), source_position_not_mapped=unbound))
    assert sum(patterns.values()) == index["counts"]["changed_fields"] == 45651
    assert node_deltas == {3: 10775} and counts["actual_operations"] == 4
    result = dict(candidate=C3, original_index=dict(bytes=len(index_raw), sha256=sha(index_raw)), raw_projection=index["differences"],
                  original_sources=index["originals"], counts=index["counts"], field_classes=dict(counts), patterns=dict(patterns),
                  node_id_deltas=[dict(delta=k, count=n) for k, n in node_deltas.items()], actual_operations=costs,
                  per_input=details, git_sources=sources, actual_dependency_sources=dependency_refs,
                  operation_cause="差は.mainの実解析費用と末尾whole合計である。.size自体の費用25は不変。同じ入力で範囲宣言接続の変更と同時観測したが、1操作を発行しなくなったRust分岐の直接原因は未特定。",
                  unchanged="全共通入力の他のleaf値・JSON値の型・配列長・整数/幅/戻り値・mayFail・停止・警告code/原因は旧新同一。元位置は上記の対象。",
                  designer_acceptance=False, product_or_remote_execution=False)
    raw = (json.dumps(result, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "observation-differences-reading.json").write_bytes(raw)
    print(json.dumps(dict(fields=dict(counts), bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
