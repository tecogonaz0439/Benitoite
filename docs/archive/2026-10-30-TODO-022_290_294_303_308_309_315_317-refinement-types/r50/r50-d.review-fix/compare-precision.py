"""群 C と現行版で同じ位置の区間観測を比較する。"""
import argparse
from collections import Counter
from itertools import zip_longest
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
from interval_artifacts import BOUNDS, base_kind, body_return_types, input_rows, non_top


def bodies_by_key(observation):
    rows = observation["bodies"]
    assert rows and rows[-1]["definition"] == ""
    by_key = {row["definition"]: row for row in rows[:-1]}
    assert len(by_key) == len(rows)-1 and "" not in by_key
    return by_key


def profile(directory):
    manifests = input_rows(directory / "interval-manifest.json")
    observations = input_rows(directory / "interval-observations.json")
    for manifest in manifests:
        if manifest["checker"] == "succeeded":
            observation = next(observations)
            assert manifest["input"] == observation["name"]
            yield manifest, bodies_by_key(observation)
        else:
            assert manifest["checker"] == "failed"
    assert next(observations, None) is None


def types(manifest):
    normal, returned, correspondence = {}, {}, {}
    for item in manifest["definitions"]:
        if item["outside"]:
            continue
        normal.update((row["definition"], row["type"]) for row in item["bodyTypes"])
        returned.update(body_return_types(item))
        correspondence[item["source"]["name"]] = item["correspondence"]
        correspondence.update((child["name"], child["correspondence"]) for child in item["embedded"])
    return normal, returned, correspondence


def top(value):
    return value in ("top", {"closed": list(map(str, BOUNDS["integer"]))})


def differences(old, new, known_types, rule, identity, totals, losses):
    if old is None or new is None:
        totals["valueMissing"] += 1
        return
    normal, returned = known_types
    totals["compared"] += 1
    for label, before, after in (
        ("normal", non_top(old, normal), non_top(new, normal)),
        ("returnedAllInteger", not top(old["returnedInteger"]), not top(new["returnedInteger"])),
    ):
        if before and not after:
            totals[label+"Lost"] += 1
            losses.append(dict(key=identity, component=label, reason=rule,
                               returnType=base_kind(returned)))
    if base_kind(returned) == "Integer":
        totals["returnedIntegerRows"] += 1
        if not top(old["returnedInteger"]) and top(new["returnedInteger"]):
            totals["returnedTypedIntegerLost"] += 1


def compare(old, new):
    def keys(directory):
        rows = [m["input"] for m in input_rows(directory / "interval-manifest.json")
                if m["checker"] == "succeeded"]
        assert len(set(rows)) == len(rows)
        return set(rows)
    old_keys, new_keys = keys(old), keys(new)
    common = old_keys & new_keys
    old_inputs = (pair for pair in profile(old) if pair[0]["input"] in common)
    new_inputs = (pair for pair in profile(new) if pair[0]["input"] in common)
    totals = {"body": Counter(), "independent": Counter()}
    losses = []
    for old_input, new_input in zip_longest(old_inputs, new_inputs):
        assert old_input is not None and new_input is not None
        old_manifest, old_bodies = old_input
        manifest, bodies = new_input
        name = manifest["input"]
        assert old_manifest["input"] == name
        normal, returned, correspondence = types(manifest)
        totals["body"]["unpaired"] += len(old_bodies.keys() ^ bodies.keys())
        for definition in sorted(old_bodies.keys() & bodies.keys()):
            old_body, body = old_bodies[definition], bodies[definition]
            coverage = body["coverage"]
            reason = "stopped" if coverage.startswith("Stopped") else (
                "unsupported" if body["unsupported"] else "complete")
            differences(old_body["value"], body["value"], (normal.get(definition), returned.get(definition)),
                        reason, [name, definition], totals["body"], losses)
            old_children = {row["start"]: row for row in old_body["independent"]}
            children = {row["start"]: row for row in body["independent"]}
            assert len(old_children) == len(old_body["independent"])
            assert len(children) == len(body["independent"])
            totals["independent"]["unpaired"] += len(old_children.keys() ^ children.keys())
            for start in sorted(old_children.keys() & children.keys(), key=int):
                old_child, child = old_children[start], children[start]
                rows = correspondence.get(definition)
                normal_type = rows[int(start)]["type"] if rows is not None else None
                reason = "stopped" if child["stopped"] else (
                    "unsupported" if child["unsupported"] else "complete")
                differences(old_child["value"], child["value"], (normal_type, returned.get(definition)),
                            reason, [name, definition, start], totals["independent"], losses)
    return dict(counts=totals, losses=losses, comparedInputs=len(common),
                beforeOnly=sorted(old_keys-common), afterOnly=sorted(new_keys-common))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(args.before, args.after), ensure_ascii=False))
