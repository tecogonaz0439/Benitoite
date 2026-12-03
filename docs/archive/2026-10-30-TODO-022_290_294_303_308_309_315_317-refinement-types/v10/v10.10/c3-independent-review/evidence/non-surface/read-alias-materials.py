#!/usr/bin/env python3
"""追加の別名fixtureを実corpus/区間入力と固定Rustテストへ結ぶ。"""
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    observed = json.loads((HERE / "payload-reading.json").read_bytes())
    pool = json.loads((HERE / "local-pool-final.json").read_bytes())
    refs = {x["path"]: x["right"] for x in observed["pairs"] if x["part"] == "p1-scope-0000" and x["left"] is None}
    originals = []

    def load(path):
        size, digest = refs[path]
        raw = (R / pool[digest]).read_bytes()
        assert len(raw) == size and sha(raw) == digest
        originals.append(dict(path=path, bytes=size, sha256=digest))
        return json.loads(raw)

    inputs, checks = [], []
    fixtures = ["atom-order", "effect-set", "groups", "review", "single-atom", "type-argument"]
    corpora = {}
    materials = {}
    for fixture in fixtures:
        stem = "data/desugar/alias-range-" + fixture
        values = {suffix: load(stem + suffix) for suffix in (
            "-builtins.json", "-corpus.json", "-coverage.json", "-stdlib.json",
            "-interval/interval-manifest-corpus.json", "-interval/interval-manifest.json",
            "-interval/interval-material.json", "-interval/interval-observations.json", "-interval/interval-summary.json")}
        corpus, material, summary = [values[x] for x in ("-corpus.json", "-interval/interval-material.json", "-interval/interval-summary.json")]
        assert corpus["version"] == 21
        assert material["version"] == 1 and material["kind"] == "interval-source-material"
        assert values["-interval/interval-manifest-corpus.json"]["version"] == 3
        corpora[fixture] = corpus
        materials[fixture] = material
        for row in corpus["inputs"]:
            if row["excluded"]:
                assert fixture == "groups" and row["name"] in ["alias-range-group-too-few.bnt", "alias-range-group-too-many.bnt"]
                assert row["excluded"] == ["Some(E0520)"] and row["definitions"] == []
            else:
                assert all(set(x["scope"]) == {"inScope"} for x in row["definitions"])
            inputs.append(dict(fixture=fixture, group=row["group"], name=row["name"],
                               definitions=len(row["definitions"]), excluded=row["excluded"],
                               aliases=[dict(name=x.get("name"), rangeParams=x.get("rangeParams")) for x in row.get("aliases", [])]))
        for row in summary["inputs"]:
            assert row["enumerationComplete"] is (row["checker"] == "succeeded")

    def parameter(fixture, name, index=0, method=None):
        row, = corpora[fixture]["inputs"]
        definitions = row["definitions"]
        if method is None:
            d, = [x for x in definitions if x["name"].startswith(name + " (")]
        else:
            d, = [x for x in definitions if x["scope"]["inScope"]["surface"]["method"] == method]
        scope = d["scope"]["inScope"]
        material, = materials[fixture]["inputs"]
        interval, = [x for x in material["modules"][0]["definitions"]
                      if x["name"] == "." + name or (method is not None and x["name"].endswith(":" + name))]
        return [scope[layer]["header"]["params"][index] for layer in ("surface", "core")] + [interval["params"][index]]

    def atom(ix, label="IO.File.Read"):
        return {"name": {"value": label, "ix": ix}}

    def effect(fixture, name, expected, index=0, method=None):
        actual = [x["fn"]["eff"] for x in parameter(fixture, name, index, method)]
        assert actual == [expected] * 3, (fixture, name, actual, expected)
        checks.append(dict(fixture=fixture, name=name, field="fn.eff", layers=["surface", "core", "interval"], expected=expected))

    absolute = atom({"fixed": {"path": {"tree": ["data"]}}})
    based = atom({"fixed": {"based": {"base": "root", "pattern": {"tree": ["data"]}}}})
    secrets = atom({"fixed": "secrets"})
    endpoint = atom({"fixed": {"endpoint": {"host": {"name": {"exact": ["api", "example", "com"]}}, "ports": {"lo": 443, "hi": 443}}}}, "Network.Http.Connect")
    for name, expected in (("absolute", [absolute, endpoint]), ("based", [endpoint, based]), ("secrets", [secrets, endpoint])):
        effect("atom-order", name, expected)
    for name in ("tmp", "root", "secrets"):
        ix = {"fixed": "secrets"} if name == "secrets" else {"fixed": {"based": {"base": name, "pattern": {"tree": ["data"]}}}}
        effect("single-atom", name, [atom(ix)])
    row, = corpora["effect-set"]["inputs"]
    trait, = row["classes"]
    a = atom({"fixed": {"path": {"tree": ["a"]}}})
    z = atom({"fixed": {"path": {"tree": ["z"]}}})
    av, bv = atom({"rvar": 0}), atom({"rvar": 1})
    for method, (name, expected) in zip(trait["methods"], (("same", [a]), ("reversed", [a, z]), ("ordered", [a, z]), ("sameVar", [av]), ("reversedVar", [av, bv]))):
        assert method["header"]["params"][1]["fn"]["eff"] == expected
        effect("effect-set", name, expected, 1, method["name"])
    for name, inner, outer in (("innerA", [av], [bv]), ("innerB", [bv], [av])):
        actual = parameter("type-argument", name)
        assert all(x["fn"]["params"][0]["fn"]["eff"] == inner and x["fn"]["eff"] == outer for x in actual)
        checks.append(dict(fixture="type-argument", name=name, layers=["surface", "core", "interval"], inner=inner, outer=outer))
    effect("type-argument", "typeOnly", [av])
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", fixtures=6, original_refs=originals,
                  inputs=inputs, fixed_effect_checks=checks,
                  source_contracts=["crates/benitoite/tests/desugar_export/alias_ranges.rs: export_alias_range_*",
                                    "crates/benitoite/tests/desugar_export.rs: export_alias_range_groups/export_alias_range_review_shapes"],
                  limitation="groups/reviewの全値は実読したが、ここで機械assertした効果の三層同値はatom-order/single-atom/effect-set/type-argumentの14項に限る。",
                  product_or_remote_execution=False, designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "alias-materials-reading.json").write_bytes(raw)
    print(json.dumps(dict(files=len(originals), inputs=len(inputs), checks=len(checks), bytes=len(raw), sha256=sha(raw))))


if __name__ == "__main__":
    main()
