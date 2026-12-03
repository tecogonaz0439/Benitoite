"""R50.17 の 81 入力を再構成し、入力行をそのまま保つ測定用の束を作る。"""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import sys

UNIT = Path(__file__).resolve().parent
ROOT = UNIT.parents[3]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as plan


ROLES = ("corpus", "builtins", "stdlib")
PACKAGE_NAMES = (
    "json-pure-depth-array",
    "json-pure-depth-object",
    "json-pure-same",
    "json-wasm-same",
)


def golden_stream(source, output):
    """Rust の三つのストリームから、生成入力が始まる直前までを読む。"""
    api = runpy.run_path(str(ROOT / "formal/tests/p1_scope.py"))
    catalog = api["read"](api["CATALOG"])
    identity = dict(revision=catalog["revision"], profile=catalog["profile"],
                    digest=plan.digest(api["CATALOG"]))
    output.mkdir()
    decoder = json.JSONDecoder()
    for role in ROLES:
        source_file = source / f"named-programs-{role}.inputs.tmp"
        with source_file.open("rb") as stream:
            # 書き出し中に末尾の UTF-8 文字が分かれても、確定済みの先頭を読める。
            data = stream.read().decode("utf-8", errors="surrogateescape")
        rows = []
        offset = 0
        for i in range(833):
            row, end = decoder.raw_decode(data, offset)
            if i == 832:
                if (row["group"], row["name"]) != ("random", "random-0.bnt"):
                    raise ValueError("the golden stream is missing its confirmed end")
            else:
                if row["group"] != "golden" or data[end] != ",":
                    raise ValueError("unexpected row in the golden stream")
                rows.append(row)
                offset = end + 1
        version = plan._DOCUMENT_VERSIONS["corpus" if role == "corpus" else "table"]
        document = dict(version=version, standardTable=identity, inputs=rows)
        if role == "corpus":
            annotations = {"tailMatch": [0, 0]}
            for row in rows:
                for definition in row["definitions"]:
                    for kind, (left, right) in definition["annotations"].items():
                        count = annotations.setdefault(kind, [0, 0])
                        count[0] += left
                        count[1] += right
            document["annotations"] = annotations
        plan._write(output / f"named-programs-{role}.json", document)
    return output


def fingerprint(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest()}


def summary(rows):
    definitions = [definition for row in rows for definition in row["definitions"]]
    bodies = sum("inScope" in definition["scope"] for definition in definitions)
    return dict(inputs=len(rows), excluded=sum(bool(row["excluded"]) for row in rows),
                definitions=len(definitions), bodies=bodies,
                largestInputBytes=max(len(json.dumps(row, ensure_ascii=False,
                                                     separators=(",", ":")).encode()) for row in rows))


def write_bundle(docs, indexes, keys, dest):
    if not keys or len(set(keys)) != len(keys):
        raise ValueError("bundle must have distinct input keys")
    if len(docs) != len(indexes) or len(docs) != len(ROLES):
        raise ValueError("bundle requires the corpus and both sidecars")
    dest.mkdir()
    docs_out = [dict(doc, inputs=[index[key] for key in keys])
                for doc, index in zip(docs, indexes)]
    annotations = {kind: [0, 0] for kind in docs[0]["annotations"]}
    for row in docs_out[0]["inputs"]:
        for definition in row["definitions"]:
            for kind, counts in definition["annotations"].items():
                left, right = counts
                total = annotations[kind]
                total[0] += left
                total[1] += right
    docs_out[0]["annotations"] = annotations
    files = {}
    for role, data in zip(ROLES, docs_out):
        path = dest / f"{role}.json"
        plan._write(path, data)
        files[role] = fingerprint(path)
    return dict(summary(docs_out[0]["inputs"]), keys=keys, files=files)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--golden-stream", type=Path, metavar="GOLDEN_EXPORT")
    args = parser.parse_args()
    source = (golden_stream(args.export, args.golden_stream)
              if args.golden_stream is not None else args.export)
    paths = [source / f"named-programs-{role}.json" for role in ROLES]
    docs, indexes = plan._exchange_inputs(paths, dict(exchangeVersions=plan._DOCUMENT_VERSIONS))
    scope = plan._scope(docs)
    eligible = [key for key in indexes[0] if not scope(indexes[1][key], indexes[2][key])]
    probe = eligible[::10]
    if len(eligible) != 808 or len(probe) != 81:
        raise ValueError("R50.17 population differs")
    accepted = [key for key in probe if not indexes[0][key]["excluded"]]
    if len(accepted) != 39:
        raise ValueError("R50.17 accepted subset differs")
    package_keys = {}
    for name in PACKAGE_NAMES:
        key, = [key for key in indexes[0] if key[0] == "golden" and Path(key[1]).name == name]
        if indexes[0][key]["excluded"]:
            raise ValueError(f"excluded JSON package: {key}")
        package_keys[name] = key
    slow = package_keys["json-pure-same"]
    if slow not in accepted:
        raise ValueError("the 81-input sample is missing json-pure-same")
    ordinary = [key for key in probe if key != slow]
    args.out.mkdir()
    bundles = {"batch-81": probe, "batch-80": ordinary}
    for n in (1, 4, 16, 32):
        bundles[f"batch-{n}"] = ordinary[:n]
    bundles["batch-json"] = [slow]
    bundles.update((name, [key]) for name, key in package_keys.items())
    bundles["query-control"] = [min((key for key in accepted if key != slow),
                                    key=lambda key: len(json.dumps(indexes[0][key])))]
    manifest = {name: write_bundle(docs, indexes, keys, args.out / name)
                for name, keys in bundles.items()}
    manifest["export"] = {role: fingerprint(path) for role, path in zip(ROLES, paths)}
    plan._write(args.out / "manifest.json", manifest)
    for name in bundles:
        row = manifest[name]
        print(name, *(f"{k}={row[k]}" for k in ("inputs", "excluded", "definitions", "bodies", "largestInputBytes")))


if __name__ == "__main__":
    main()
