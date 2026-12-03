#!/usr/bin/env python3
"""R70.E-fix2 の新旧の手数を、リポジトリの根から実 CLI で比較する。"""
import csv
import json
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from compare import arguments, capture, inputs


FIELDS = ("selectedUsed", "workUsed", "queries", "maxQueryUsed")
CHARACTER_STEPS = (25000, 50000, 100000, 200000, 250000, 400000)


def projection(binary, case, full_diagnostics=False):
    row = capture(binary, case, proof_attempts=True, full_diagnostics=full_diagnostics)
    proof = row.pop("proofSteps", None)
    if proof is None:
        return dict(row, cost=dict.fromkeys(FIELDS), attempts=None, measures=None)
    work = proof["work"]
    details = work["conditionDetails"]
    queried = []
    for detail in details:
        if sum(a["used"] for a in detail["attempts"]) != detail["totalUsed"]:
            raise ValueError(f"{case}: condition total does not match queries")
        if detail["attempts"]:
            queried.append(detail)
    used = [a["used"] for detail in queried for a in detail["attempts"]]
    if (proof["counting"] != "proof-steps-v1"
            or len(used) != work["queries"]
            or sum(used) != work["totalUsed"]
            or max((d["totalUsed"] for d in details), default=0) != work["maxPerCondition"]):
        raise ValueError(f"{case}: proof accounting does not match query details")
    return dict(row, cost=dict(zip(FIELDS, (
        proof["totalUsed"], work["totalUsed"], work["queries"], max(used, default=None),
    ))), attempts=queried, measures=proof["measures"])


def compare_pair(old, new):
    proof_fields = {"cost", "attempts", "measures"}
    verdict_changed = (
        {k: v for k, v in old.items() if k not in proof_fields}
        != {k: v for k, v in new.items() if k not in proof_fields}
    )
    record = {
        "group": old["group"], "name": old["name"], "entry": old["entry"],
        "options": " ".join(old["options"]), "verdictChanged": verdict_changed,
        "oldExit": old["exit"], "newExit": new["exit"],
        "oldStatus": old["status"], "newStatus": new["status"],
    }
    for field in FIELDS:
        before, after = old["cost"][field], new["cost"][field]
        delta = after - before if before is not None and after is not None else None
        record.update({field + "Old": before, field + "New": after,
                       field + "Delta": delta, field + "Ratio":
                       f"{after / before:.9f}" if delta is not None and before else None})
    return record


def write_tsv(path, rows, columns):
    with path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=columns, delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows({k: "null" if v is None else v for k, v in row.items()} for row in rows)


def main(old_bin, new_bin, output, full_diagnostics=False):
    out = Path(output)
    out.mkdir(parents=True)
    cases = list(inputs())
    source = Path(__file__).resolve().relative_to(Path.cwd()).parent / "sources/character-transitive.bnt"
    cases.extend(("character", str(steps), Path("."), source, (f"--proof-steps={steps}",))
                 for steps in CHARACTER_STEPS)
    keys = [(case[0], case[1]) for case in cases]
    if len(keys) != len(set(keys)):
        raise ValueError("duplicate comparison key")
    rows = []
    for binary in (old_bin, new_bin):
        binary = str(Path(binary).resolve(strict=True))
        with ThreadPoolExecutor(max_workers=4) as pool:
            rows.append(list(pool.map(lambda case: projection(binary, case, full_diagnostics), cases)))

    table = [compare_pair(old, new) for old, new in zip(*rows)]
    changed = [row for row in table if any(row[f + "Old"] != row[f + "New"] for f in FIELDS)
               or row["verdictChanged"]]
    increased = [row for row in table if any((row[f + "Delta"] or 0) > 0 for f in FIELDS)]
    for name, records in (("all", table), ("changed", changed), ("increased", increased)):
        write_tsv(out / f"{name}.tsv", records, list(table[0]))
    changed_keys = {(r["group"], r["name"]) for r in changed}
    evidence = [dict(old=old, new=new) for old, new in zip(*rows)
                if (old["group"], old["name"]) in changed_keys]
    (out / "changes.json").write_text(json.dumps(evidence, indent=2, ensure_ascii=False) + "\n")
    print(dict(Counter(row["group"] for row in table)))
    print(f"cost or verdict changed={len(changed)}, any metric increased={len(increased)}")
    print("increased by metric:", {f: sum((r[f + "Delta"] or 0) > 0 for r in table)
                                  for f in FIELDS})
    print("verdict changed:", [(r["group"], r["name"]) for r in table if r["verdictChanged"]])


if __name__ == "__main__":
    main(**arguments())
