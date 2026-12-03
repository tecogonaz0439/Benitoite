#!/usr/bin/env python3
"""合成（merge）が作れないときに、部分の出力を直接読んで再読の表の件数を集める。

失敗した部分があると before-collect と merge は拒むので、成功した部分の出力の置き場を名指しして読む。
合成の置き場を書き作ることはせず、判定と件数の数え方は readback.py・formal_plan.py・
formal_proof_compare.py の関数をそのまま使う。出力は台帳の材料であり、merge --final や verify --final の
代わりではない。実行は実行 HEAD の作業木の根から、PYTHONPATH に readback.py の置き場を指して行う。
"""

import argparse
from collections import Counter
from pathlib import Path
import sys

from draft import assignments, f
from readback import above

import formal_proof_compare as pc

# 区間の予算の修正の後に走り直した部分（interval-rerun/parts.tsv）。この 7 部分は走り直しの出力だけを読む。
RERUN = ("range-sources-0000", "range-budget-0000", "range-known-differences-0000", "interval-collect-0000",
         "batch-profile-g2-0000", "interval-0000", "interval-manifest-0000")
# 部分としては成功せず、別の確認で埋める部分。
SEPARATE = ("batch-profile-b3-0000", "named-final-0000")


def collect(units, table, roots, rerun):
    """部分の ID ごとの (置き場, part.json) と、ビルドの部分。終了 0 でないものは採らない。"""
    chosen, builds = {}, []
    for root in (*roots, rerun):
        for path in sorted(root.glob("*/part.json")):
            part = f._read(path)
            key = part["id"]
            if part["exit"]["code"] != 0:
                continue
            if f._is_build_stage(units[key]["stage"]):
                builds.append((path.parent, part))
            elif (root == rerun) == (key in RERUN) and key not in SEPARATE:
                assert key not in chosen, f"重複の部分 {key}"
                chosen[key] = path.parent, part
    wanted = set(table) - set(SEPARATE)
    assert set(chosen) == wanted, f"部分の欠落 {sorted(wanted - set(chosen))} 余分 {sorted(set(chosen) - wanted)}"
    return chosen, builds


def old_rows(root):
    """旧の合成の部分ごとの行。部分の ID は今の計画と同じである。"""
    rows = {}
    for selection in f._read(root / "results.json")["parts"]:
        part = f._read(root / selection["resultPath"])
        for row in part.get("rows") or []:
            rows[selection["id"], f._canonical(row["key"])] = row
    return rows


def verdict(row):
    return row["rust"]["status"], row["lean"]["status"], row["comparison"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path, required=True)
    parser.add_argument("--results", type=Path, nargs="+", required=True)
    parser.add_argument("--rerun", type=Path, required=True)
    parser.add_argument("--attempts", type=Path, nargs="*", default=[], help="失敗した試行の部分の置き場")
    parser.add_argument("--old", type=Path, required=True, help="旧の合成（merged-4a）")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    plan = f._read(args.plan)
    units, _ = f._plan(plan, None)
    table = assignments(units)
    chosen, builds = collect(units, table, args.results, args.rerun)

    totals, term, external, comparisons = Counter(), Counter(), Counter(), Counter()
    program, outside, production, above_rows, part_rows, c16, non_top = Counter(), [], [], [], [], [], {}
    c16_rows, current = [], {}
    bins = dict(initial=Counter(), rechecked=Counter())
    for directory, part in (*builds, *chosen.values()):
        env = part["environment"]
        part_rows.append(dict(id=part["id"], machine=env["worker"], wallSeconds=part["wallNanos"] / 1e9,
                              memoryLimitBytes=env["memoryLimitBytes"], peakRssBytes=env["peakRssBytes"],
                              planSha256=part["planSha256"], sha256=f.digest(directory / "part.json")))
    for key, (directory, part) in sorted(chosen.items()):
        rows = part.get("rows") or []
        totals.update(f._counts(rows))
        for row in rows:
            current[key, f._canonical(row["key"])] = row
            term["unknown"] += "unknown" in f._terminal_statuses(row)
            term["p1Violations"] += f._is_p1_violation(row)
            comparisons[row["comparison"]] += 1
            if row["comparison"] in ("excluded", "notComparable"):
                reason = "".join(c for c in (row["reason"] or "").lower() if "a" <= c <= "z")
                for label in ("externaltype", "externalfunction"):
                    external[label] += label in reason
        if key == "budget-whole-inner-0000" or units[key]["stage"] == "surface-all":
            c16.append(str(directory / "part.json"))
            c16_rows.extend(dict(row, part=key) for row in rows if row["rust"]["status"] == "rejected")
        if part["stage"] != "surface-all":
            continue
        surface = f._read(directory / "surface-report.json")
        # 行の鍵は四欄、入力の鍵は二欄である。readback.summarize は行の鍵をそのまま渡していた。
        by_key = {(row["key"]["group"], row["key"]["input"]): row for row in rows if row["key"]["kind"] == "program"}
        children = f._unique([child for child in surface["commandExits"]
                              if f._production_child(part, plan["config"], child)],
                             lambda child: f._input_key(child["key"]), "倍率 1 の子")
        runs = {}
        for run in surface["proofRuns"]:
            runs.setdefault(f._input_key(run["key"]), []).append(run)
        for pos, outcome in enumerate(surface["inputs"]):
            pair = f._input_key(outcome["key"])
            row = by_key[pair]
            dest = directory / f"input-{pos:04d}"
            assert f._read(dest / "scope.json") == outcome, f"対象の記録が異なる {pair}"
            program["inputs"] += 1
            program["rustExcluded" if outcome["rustExcluded"] else f"rust-{row['rust']['status']}"] += 1
            if outcome["outsideNames"]:
                program["outsideNames"] += 1
                outside.append(dict(key=outcome["key"], names=outcome["outsideNames"]))
            if outcome["rustExcluded"] or outcome["outsideNames"]:
                assert pair not in children and pair not in runs, f"対象外に判定がある {pair}"
                production.append(dict(key=outcome["key"], part=key, reason=row["reason"], production=None))
                continue
            assert row["rust"]["status"] == "accepted", f"比較対象が Rust の受理でない {pair}"
            program["compared"] += 1
            program[f"lean-{f._terminal_statuses(row)[1]}"] += 1
            files = [dest / "exchange" / f"{role}.json" for role in ("corpus", "builtins", "stdlib")]
            prod = f._production_result(directory, dest, outcome["key"], files, plan["config"], children.pop(pair))
            original = f._read(dest / "program/report-0.json")
            initial = original["result"] == {"ok": True}
            final = outcome["original"]["result"] == {"ok": True}
            term["productionUnknown"] += f._strict_result_status(
                f._read(dest / "production.json")["result"]) == "unknown"
            bins["initial"][f._PRODUCTION_BUCKETS[initial, prod]] += 1
            bins["rechecked"][f._PRODUCTION_BUCKETS[final, prod]] += 1
            proof = []
            for run in runs.pop(pair):
                term["exchangeIncomplete"] += run["assessment"]["status"] != "complete"
                ordered = above(directory, run)
                if ordered:
                    proof.append(dict(entry=run["entry"], count=len(ordered), queries=ordered))
            record = dict(key=outcome["key"], part=key, initial=initial, rechecked=final, production=prod,
                          productionReportSha256=f.digest(dest / "production.json"))
            production.append(record)
            if proof:
                above_rows.append(dict(record, proofs=proof))
            batch = f._read(f._file(directory, f._artifact(directory, outcome["batch"]["report"])))
            non_top[key] = non_top.get(key, 0) + batch["nonTopRanges"]
        assert not children and not runs, f"予定外の子または交換 {key}"

    attempts = []
    for root in args.attempts:
        for path in sorted(root.glob("*/part.json")):
            part = f._read(path)
            if part["exit"]["code"] != 0:
                rows = part.get("rows") or []
                attempts.append(dict(root=root.name, id=part["id"], exit=part["exit"], rows=len(rows),
                                     p1Violations=f._p1_violations(rows), sha256=f.digest(path)))

    old = old_rows(args.old)
    changed = [dict(part=k[0], key=current[k]["key"], old=verdict(old[k]), new=verdict(current[k]))
               for k in old.keys() & current.keys() if verdict(old[k]) != verdict(current[k])]
    lost = [dict(part=k[0], key=old[k]["key"], old=verdict(old[k])) for k in old.keys() - current.keys()]
    added = Counter(k[0] for k in current.keys() - old.keys())

    surface_parts = [(directory, part) for key, (directory, part) in sorted(chosen.items())
                     if part.get("stage") == "surface-all"]
    original_reader = pc._surface_parts
    pc._surface_parts = lambda root: surface_parts if root == "current" else original_reader(root)
    proof = pc.compare(args.old, "current")
    pc._summary(proof)

    desugar = f._read(chosen["program-desugar-0000"][0] / "data/desugar/report.json")
    args.output.mkdir(parents=True, exist_ok=False)
    f._write(args.output / "stages.json", part_rows)
    f._write(args.output / "c16-rows.json", c16_rows)
    f._write(args.output / "c16-parts.json", c16)
    f._write(args.output / "production.json", production)
    f._write(args.output / "above-production.json", above_rows)
    f._write(args.output / "row-differences.json", dict(changed=changed, onlyOld=lost, onlyNewByPart=added))
    f._write(args.output / "proof-compare.json", proof)
    f._write(args.output / "summary.json", dict(
        planSha256=f.digest(args.plan), parts=dict(planned=len(table), read=len(chosen), separate=SEPARATE, builds=len(builds)),
        rows=sum(comparisons.values()), counts=totals, comparisons=comparisons,
        terminal=dict(dict.fromkeys(("unknown", "exchangeIncomplete", "p1Violations", "productionUnknown"), 0),
                      **term),
        program=program, outsidePrograms=outside,
        externalReasonRows=dict(dict.fromkeys(("externaltype", "externalfunction"), 0), **external),
        productionLimit=bins, aboveProductionInputs=len(above_rows), c16RejectedRows=len(c16_rows),
        nonTopRanges=dict(desugar=desugar["nonTopRanges"], surfaceBatchByPart=non_top),
        failedAttempts=attempts,
        oldComparison=dict(oldRows=len(old), newRows=len(current), changed=len(changed), onlyOld=len(lost),
                           onlyNew=sum(added.values()), proofFailures=proof["failures"])))


if __name__ == "__main__":
    sys.exit(main())
