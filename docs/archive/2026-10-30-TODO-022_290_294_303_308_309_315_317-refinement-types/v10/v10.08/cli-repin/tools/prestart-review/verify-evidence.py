#!/usr/bin/env python3
"""CLI を起動せず、git の候補と旧 blob から根拠・実行入力を独立に確認する。"""
import argparse
import collections
import csv
import difflib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess

C = "5beeec48237a76ea28af6f566c295c8745fdfbb5"
V10 = "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def blob(data):
    return hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def git(repo, *argv):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(repo), *argv])


def batch(repo, expressions):
    raw = git_input(repo, "cat-file", "--batch", data="".join(x + "\n" for x in expressions).encode())
    stream = io.BytesIO(raw)
    found = {}
    for expression in expressions:
        head = stream.readline().decode().strip().split()
        if len(head) != 3 or head[1] != "blob":
            raise ValueError(f"blob でない応答: {expression}: {head}")
        data = stream.read(int(head[2]))
        if stream.read(1) != b"\n" or blob(data) != head[0]:
            raise ValueError(f"blob の応答が不正: {expression}")
        found[expression] = data
    if stream.read():
        raise ValueError("余分な blob の応答")
    return found


def git_input(repo, *argv, data):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(repo), *argv], input=data)


def differences(old, new, path=""):
    if type(old) is not type(new):
        return [dict(path=path, old=old, new=new)]
    if isinstance(old, dict):
        result = []
        for key in sorted(old.keys() | new.keys()):
            if key not in old or key not in new:
                result.append(dict(path=path + "/" + key, old=old.get(key), new=new.get(key)))
            else:
                result.extend(differences(old[key], new[key], path + "/" + key))
        return result
    if isinstance(old, list):
        if len(old) != len(new):
            return [dict(path=path, old=old, new=new)]
        return [change for n, pair in enumerate(zip(old, new)) for change in differences(*pair, path + "/" + str(n))]
    return [] if old == new else [dict(path=path, old=old, new=new)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    folder = Path(__file__).resolve().parent.parent
    output = args.output
    output.mkdir(parents=True, exist_ok=True)
    ledger_data = git(args.repo, "show", C + ":" + V10 + "/cli-inputs/sha256.tsv")
    document_data = git(args.repo, "show", C + ":" + V10 + "/cli-expectations.md")
    rows = list(csv.DictReader(io.StringIO(ledger_data.decode()), delimiter="\t"))
    paths = {r["path"]: (V10 + "/" + r["path"] if r["path"].startswith("cli-inputs/") else r["path"]) for r in rows}
    contents = batch(args.repo, [C + ":" + path for path in paths.values()])
    verified = [dict(r, actual_sha256=sha(contents[C + ":" + paths[r["path"]]]),
                     actual_bytes=len(contents[C + ":" + paths[r["path"]]]),
                     ok=(sha(contents[C + ":" + paths[r["path"]]]) == r["sha256"] and
                         len(contents[C + ":" + paths[r["path"]]]) == int(r["bytes"]))) for r in rows]
    save(output / "ledger-verification.json", verified)
    metadata = json.loads((folder / "evidence-drift/drift.json").read_text())
    locators = {r["path"]: r for r in metadata}
    drift = []
    diagnostics = []
    ancestors = {}
    review_material = []
    for row in verified:
        if row["ok"]:
            continue
        locator = locators[row["path"]]
        old = git(args.repo, "cat-file", "blob", locator["fixed_blob"])
        new = contents[C + ":" + paths[row["path"]]]
        historical = git(args.repo, "show", locator["fixed_reference_commit"] + ":" + row["path"])
        if sha(old) != row["sha256"] or old != historical:
            raise ValueError("旧 blob と固定 SHA の不一致: " + row["path"])
        if blob(new) != locator["candidate_blob"]:
            raise ValueError("候補 blob の不一致: " + row["path"])
        fixed_commit = locator["fixed_reference_commit"]
        ancestors[fixed_commit] = subprocess.call(["git", "--no-optional-locks", "-C", str(args.repo), "merge-base", "--is-ancestor", fixed_commit, C]) == 0
        target = output / f"{locator['index']:02}"
        target.mkdir(exist_ok=True)
        (target / "fixed").write_bytes(old)
        (target / "candidate").write_bytes(new)
        (target / "independent.diff").write_text("".join(difflib.unified_diff(old.decode().splitlines(True), new.decode().splitlines(True), fromfile=locator["fixed_blob"], tofile=locator["candidate_blob"])))
        drift.append(dict(path=row["path"], index=locator["index"], fixed_blob=blob(old), candidate_blob=blob(new),
                          expected_sha256=sha(old), actual_sha256=sha(new), old_bytes=len(old), new_bytes=len(new),
                          fixed_reference_commit=locator["fixed_reference_commit"]))
        if row["path"].endswith(".diag.json"):
            old_json = [json.loads(line) for line in old.splitlines()]
            new_json = [json.loads(line) for line in new.splitlines()]
            diagnostics.append(dict(path=row["path"], old=old_json, new=new_json,
                                    changes=differences(old_json, new_json), approved=False))
        for change in locator["changed_commits"]:
            commit = change["commit"]
            ancestors[commit] = subprocess.call(["git", "--no-optional-locks", "-C", str(args.repo), "merge-base", "--is-ancestor", commit, C]) == 0
        for review in locator.get("independent_review_evidence", []):
            key = (review["commit"], review["path"])
            if any((r["commit"], r["path"]) == key for r in review_material):
                continue
            review_data = git(args.repo, "show", review["commit"] + ":" + review["path"])
            ancestors[review["commit"]] = subprocess.call(["git", "--no-optional-locks", "-C", str(args.repo), "merge-base", "--is-ancestor", review["commit"], C]) == 0
            review_material.append(dict(commit=review["commit"], path=review["path"], blob=blob(review_data), sha256=sha(review_data),
                                        locator_blob_matches=blob(review_data) == review["blob"],
                                        locator_sha256_matches=sha(review_data) == review["sha256"], candidate_ancestor=ancestors[review["commit"]]))
            (output / ("review-" + review["path"].split("/")[-1])).write_bytes(review_data)
    save(output / "drift-objects.json", drift)
    save(output / "diagnostic-changes-proposed.json", diagnostics)
    save(output / "candidate-ancestors.json", ancestors)
    save(output / "review-provenance.json", review_material)
    # 表の実行入力は候補の固定票から独立に読み、台帳の一致件数を集計する。
    temp = output / "cli-expectations-fixed.md"
    temp.write_bytes(document_data)
    spec = importlib.util.spec_from_file_location("capture", folder / "capture.py")
    capture = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(capture)
    cases, sections = capture.parse_document(temp)
    by_path = {r["path"]: r for r in verified}
    input_paths = sorted({copy["source"] for r in cases if r["kind"] == "execute" for copy in r["copies"]})
    input_verification = [dict(path=p, sha256=by_path[p]["sha256"], bytes=int(by_path[p]["bytes"]), ok=by_path[p]["ok"]) for p in input_paths]
    save(output / "execution-input-verification.json", input_verification)
    aliases = {r["id"]: r["alias_of"] for r in cases if r["kind"] == "alias"}
    affected = {"O161/refinement-e0481-coefficient-representation", "O161/refinement-e0481-coefficient-representation-details", "O114/refinement-o069-standard-signature"}
    alias_affected = {}
    for identifier, target in aliases.items():
        visited = set()
        while target in aliases and target not in visited:
            visited.add(target)
            target = aliases[target]
        if target in affected:
            alias_affected[identifier] = target
    save(output / "affected-reference-closure.json", alias_affected)
    result = dict(candidate=C, ledger_sha256=sha(ledger_data), document_sha256=sha(document_data),
                  ledger_rows=len(verified), matched=sum(r["ok"] for r in verified), drift=len(drift),
                  declared_execution_rows=sum(r["kind"] == "execute" for r in cases),
                  distinct_execution_inputs=len(input_paths), execution_input_failures=[r for r in input_verification if not r["ok"]],
                  old_blob_verified=len(drift), changed_commits_and_review_commits=len(ancestors),
                  non_ancestors=[c for c, good in ancestors.items() if not good],
                  diagnostic_files=len(diagnostics), changed_json_fields=sum(len(r["changes"]) for r in diagnostics),
                  affected_execution_rows=sorted(affected), affected_alias_rows=alias_affected,
                  canonical_files_modified=False, cli_executed=False, approved=False)
    save(output / "summary.json", result)
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
