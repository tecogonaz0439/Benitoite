#!/usr/bin/env python3
"""K10.08 の保存済み報告を読み、named-final の集計を照合する。書き込みも外部起動もしない。"""

import argparse
from collections import Counter, defaultdict
from contextlib import redirect_stdout
import hashlib
import io
import json
from pathlib import Path
import runpy
import sys

sys.dont_write_bytecode = True
ROOT = next(p for p in Path(__file__).resolve().parents if (p / "scripts/check/formal_plan.py").is_file())
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as f

SOURCE = ROOT / "crates/benitoite/tests/desugar_export"
CHANGE = Path(__file__).resolve().parents[2]
ROLES = ("corpus", "builtins", "stdlib", "coverage")
STAGES = {
    "program-desugar": "desugar/report.json",
    "program-builtins": "desugar/builtin-report.json",
    "program-coverage": "desugar/named-programs-coverage-report.json",
    "coverage-total": "coverage/report.json",
    "coverage-view-total": "coverage/future-report.json",
}
OK = dict(code=0, signal=None, timedOut=False)


def require(condition, label):
    if not condition:
        raise ValueError(label)


def keys_sha(keys):
    wire = json.dumps(sorted(keys), ensure_ascii=False, separators=(",", ":")) + "\n"
    return hashlib.sha256(wire.encode()).hexdigest()


def summary(keys):
    return dict(count=len(keys), sha256=keys_sha(keys))


def inventory_read(root, inventory, name):
    return root / f._artifact(root, inventory[name])


def load_part(store, units, sha, identifier):
    directory = store / identifier
    part = f._read(directory / "part.json")
    unit = units[identifier]
    require(part["planSha256"] == sha and all(part[k] == unit[k] for k in f._UNIT_FIELDS),
            f"{identifier}: 計画と部分の記録が異なる")
    require(part["exit"] == OK, f"{identifier}: 部分が成功していない")
    files = f._unique(part["artifacts"], lambda row: row["path"], identifier)
    return directory, part, files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--store", type=Path, required=True)
    parser.add_argument("--bundle", type=Path, required=True)
    parser.add_argument("--plan", type=Path, help="既定は bundle の親の execution-plan.json")
    args = parser.parse_args()
    plan_file = args.plan or args.bundle.parent / "execution-plan.json"
    plan, sha = f._read(plan_file), f.digest(plan_file)
    units = f._unique(plan["units"], lambda u: u["id"], "部分")
    inventory = f._unique(plan["artifacts"], lambda row: row["path"], "束")
    parts = sorted((u for u in units.values() if u["stage"] == "surface-all"), key=lambda u: u["first"])
    require(parts and {u["id"] for u in parts} <= set(units["named-final-0000"]["dependsOn"]),
            "named-final の表層の依存が異なる")
    for role in ROLES:
        inventory_read(args.bundle, inventory, f"named-programs-{role}.json")
    reader = runpy.run_path(str(SOURCE / "check_named.py"))
    docs = reader["program_documents"](args.bundle)
    corpus, builtins, stdlib, coverage = docs
    scope = f._scope([d.header for d in docs[:3]])
    manifest = f._read(SOURCE / "exchange-manifest.json")
    roster = f._unique(manifest["programs"], lambda r: (r["group"], r["name"]), "入力目録")
    order = list(corpus.offsets)
    require(all(list(reader["document_keys"](d)) == order for d in docs)
            and order == [f._input_key(k) for u in parts for k in u["keys"]]
            and set(order) == roster.keys(), "束・計画・固定の入力目録が異なる")

    categories = reader["SURFACE_CATEGORIES"]
    fixed = manifest["programReports"]["surfaceCounts"]
    rows, body, standard_keys = {}, {}, set()
    observed = {g: dict.fromkeys(categories, 0) for g in fixed}
    scope_counts = defaultdict(Counter)
    coverage_counts = defaultdict(Counter)
    standard = Counter(checked=0, tailNotCompared=0)
    standard_rows = []
    expected = {g: dict.fromkeys(categories, 0) for g in fixed}
    removed, rejected, checked = {}, set(), []
    next_index = 0
    for unit in parts:
        part_id = unit["id"]
        path, part, files = load_part(args.store, units, sha, part_id)
        raw = f._read(inventory_read(path, files, "surface-report.json"))
        pairs = [f._input_key(k) for k in unit["keys"]]
        require((unit["first"], unit["last"]) == (next_index, next_index + len(pairs)), "部分の入力範囲が異なる")
        next_index = unit["last"]
        require([f._input_key(r["key"]) for r in raw["inputs"]] == pairs, f"{part_id}: 入力順が異なる")
        published = f._unique(part["rows"], lambda r: f._row_key(r["key"]), part_id)
        require(set(published) == set(map(f._row_key, unit["rowKeys"])), f"{part_id}: part.json と計画の行鍵が異なる")
        part_counts = Counter()
        for pair, out, c, b, s, v in zip(pairs, raw["inputs"], *(d.rows(pairs) for d in docs)):
            group = pair[0]
            entry = roster[pair]
            names = scope(b, s)
            require(names == out["outsideNames"] == entry.get("p1Outside", manifest["p1OutsideByGroup"].get(group, []))
                    and c["excluded"] == out["rustExcluded"] == entry.get("excluded", []),
                    f"{pair}: 束・部分・固定目録の除外が異なる")
            pk = (*pair, "program", None)
            verdict = published[pk]["comparison"]
            rows[pk] = verdict
            cov = {k: len(v[k]) for k in ("matches", "bindings")}
            require((not any(cov.values()) and entry["coverage"] is None) if c["excluded"] else cov == entry["coverage"],
                    f"{pair}: 網羅性の入力件数が異なる")
            coverage_counts[group].update({f"{k}BeforeP1": n for k, n in cov.items()})
            if not names:
                coverage_counts[group].update(cov)
                coverage_counts[group]["inputs"] += 1
            if c["excluded"] or names:
                require(out["original"] is None and out["batch"] is None, f"{pair}: 除外された入力に表層バッチがある")
                require(verdict == ("excluded" if c["excluded"] else "notComparable"), f"{pair}: 除外の判定が異なる")
                if names:
                    removed[pair] = names
                else:
                    rejected.add(pair)
                scope_counts[group][verdict] += 1
                continue
            checked.append(pair)
            scope_counts[group]["checked"] += 1
            expected[group]["matched"] += entry["surfaceChecks"]
            expected[group]["outOfScope"] += entry["scopes"].get("outOfScope", 0)
            require(verdict == "matched" and out["original"] == {"reason": None, "result": {"ok": True}}
                    and out["batch"]["reason"] is None, f"{pair}: 表層が成功していない")
            ref = out["batch"]["report"]
            require(ref == files[ref["path"]], f"{pair}: バッチ報告の指紋が部分と異なる")
            batch = f._read(path / f._artifact(path, ref))
            require(not batch["preparationErrors"] and batch["tailMatchAgrees"] is True, f"{pair}: 表層の準備か末尾照合が失敗")
            standard.update(batch["standardBodies"])
            counts = dict.fromkeys(categories, 0)
            for r in batch["outcomes"]:
                key = (r["group"], r["input"], r["kind"], r["definition"])
                require(key[:2] == pair, f"{key}: 別入力のバッチ結果")
                compact = {k: r[k] for k in ("group", "input", "kind", "definition", "category")}
                if r.get("standardBody") is True:
                    require(key not in standard_keys, f"{key}: 標準本体の重複")
                    standard_keys.add(key)
                    standard_rows.append(dict(compact, standardBody=True))
                    continue
                require(key not in body and key in published and published[key]["batch"]["category"] == r["category"],
                        f"{key}: バッチ鍵または分類が part.json と異なる")
                body[key] = r["category"]
                counts["outOfScope" if r["category"] == "unconverted" else r["category"]] += 1
            require(counts == out["batch"]["counts"] == batch["counts"], f"{pair}: バッチ件数が異なる")
            part_counts.update(counts)
            for k, n in counts.items():
                observed[group][k] += n
        require(Counter(raw["counts"]) == part_counts, f"{part_id}: 表層部分の合計が異なる")

    wanted = {key for u in parts for r in u["rowKeys"] if (key := f._row_key(r))[2] != "program"}
    require(wanted == body.keys(), f"バッチ鍵の不足 {len(wanted - body.keys())}、余分 {len(body.keys() - wanted)}")
    adopted = defaultdict(set)
    for line in (CHANGE / "k10.05/adoption.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row["approval"] == "J-K10-4":
            adopted[row["questionGroup"]].add(f._row_key(row["key"]))
    program_keys = set(rows)
    group_summary = {}
    for number, approvals in sorted(adopted.items()):
        members = approvals & program_keys
        keys = {k for k in body if (*k[:2], "program", None) in members}
        rejected_keys = {k for k in members if rows[k] == "excluded"}
        group_summary[number] = dict(registered=summary(members), rejected=summary(rejected_keys),
                                     batch=summary(keys), kinds=dict(Counter(k[2] for k in keys)),
                                     categories=dict(Counter(body[k] for k in keys)))
    require(adopted[1] & program_keys == adopted[1] == {k for k in adopted[1] if rows[k] == "excluded"}
            and group_summary[1]["batch"]["count"] == 0, "承認群 1 と Rust 除外の鍵が異なる")
    additions = set().union(*adopted.values())
    new_body = {k for k in body if (*k[:2], "program", None) in additions}

    checks = {}
    stage_counts = {}

    def check(label, action):
        try:
            with redirect_stdout(io.StringIO()):
                action()
        except (AssertionError, KeyError, OSError, ValueError) as error:
            checks[label] = str(error)
        else:
            checks[label] = None

    check("surfaceAgainstInventory", lambda: require(observed == expected, "表層の分類が現行目録から求めた期待と異なる"))
    check("standardBodies", lambda: reader["check_standard_body_rows"](
        dict(outcomes=standard_rows, preparationErrors=[], standardBodies=dict(standard), tailMatchAgrees=True),
        corpus.offsets, stdlib.offsets, stdlib.row, rejected, (), removed))
    check("routing", lambda: reader["check_routing"](args.bundle, manifest, docs))
    check("coverageExports", lambda: reader["check_coverage_exports"](
        args.bundle / "coverage-source", manifest["coverageExports"]))

    def stage_report(stage, relative):
        path, _, files = load_part(args.store, units, sha, stage + "-0000")
        return f._read(inventory_read(path, files, "data/" + relative))

    def compare_stage(stage, relative):
        report = stage_report(stage, relative)
        if stage == "program-desugar":
            stage_counts[stage] = {g: report[g] for g in fixed}
            reference = stage_report(stage, "desugar/p1-scope/outside-inputs.json")
            require({(r["group"], r["input"]): r["names"] for r in reference["inputs"]} == removed,
                    "脱糖の P1 除外鍵が表層と異なる")
            reader["check_program_desugar"](report, manifest["programs"], removed, manifest["p1OutsideByGroup"])
        elif stage == "program-builtins":
            fields = ("checkedInputs", "summaryMismatchCount", "nonconvergedCount")
            stage_counts[stage] = {k: report[k] for k in fields}
            require([(r["group"], r["name"]) for r in report["inputs"]] == checked
                    and stage_counts[stage] == dict(checkedInputs=len(checked), summaryMismatchCount=0, nonconvergedCount=0)
                    and not report["errors"], "組み込みの入力鍵または集計が異なる")
        elif stage == "program-coverage":
            cases = sum(c["matches"] + c["bindings"] for c in coverage_counts.values())
            expect = dict(inputs=len(order) - len(removed), cases=cases, matched=cases,
                          mismatched=0, outOfScope=0, fuelExhausted=0)
            stage_counts[stage] = {k: report[k] for k in expect}
            require(cases > 0 and stage_counts[stage] == expect, "プログラムの網羅性の集計が異なる")
        else:
            expect = manifest["allCoverageReport" if stage == "coverage-total" else "futureCoverageReport"]
            stage_counts[stage] = {k: report[k] for k in expect}
            require(stage_counts[stage] == expect, "独立の網羅性の固定件数が異なる")

    for stage, relative in STAGES.items():
        check(stage, lambda: compare_stage(stage, relative))
    print(json.dumps(dict(planSha256=sha, head=plan["head"], surfaceParts=len(parts),
                          programs=scope_counts, coverage=coverage_counts, standardBodies=dict(standard),
                          standardKeys=summary(standard_keys), observed=observed, fixed=fixed, inventoryExpected=expected,
                          delta={g: {k: observed[g][k] - fixed[g][k] for k in categories} for g in fixed},
                          approvedGroups=group_summary, newBatchKeys=summary(new_body),
                          goldenBatchKeys=summary({k for k in body if k[0] == "golden"}),
                          existingGoldenBatchKeys=summary({k for k in body if k[0] == "golden"} - new_body),
                          stagedReports=stage_counts, checks=checks), ensure_ascii=False, indent=2))
    return int(any(checks.values()))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (KeyError, OSError, ValueError) as error:
        sys.exit(f"集計中止 — {error}")
