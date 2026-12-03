"""二版の照会と旧バッチの結果を、同じ入力の報告から照合する。"""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path


def read(path):
    return json.loads(path.read_bytes())


def key(row):
    return tuple(row["path"]), row["index"], tuple(sorted(row["candidate"].items()))


def exchange(folder):
    initial = read(folder / "initial.json")["proofExchange"]
    responses = read(folder / "answers.json")
    issued = read(folder / "queries" / "queries.json")
    assert initial["basis"] == responses["basis"] == issued["basis"]
    assert [key(row) for row in issued["queryRows"]] == [key(row) for row in responses["responses"]]
    seen = defaultdict(list)
    for observation in initial["observations"]:
        seen[key(observation["query"])].append(observation)
    stopped = {}
    for row in responses["responses"]:
        if row["reason"] == "comparisonStepsExhausted":
            k = key(row)
            assert k not in stopped
            observed = seen[k]
            role, = {item["obligation"] for item in observed}
            query = observed[0]["query"]
            assert all(item["query"] == query for item in observed)
            assert row["status"] == "stopped" and row["usedOperations"] == query["comparisonLimit"]
            stopped[k] = (role, query)
    return initial["basis"], stopped, seen


def compare_package(before, after, name):
    old_basis, old, _ = exchange(before / name)
    new_basis, new, observed = exchange(after / name)
    assert old_basis == new_basis
    print(name, "before", dict(Counter(role for role, _ in old.values())),
          "after", dict(Counter(role for role, _ in new.values())))
    resolved = Counter()
    differences = Counter()
    for k, (role, query) in old.items():
        rows = observed.get(k, ())
        exact = tuple(sorted({row["status"] for row in rows if row["query"] == query}))
        changed = tuple(sorted({row["status"] for row in rows if row["query"] != query}))
        resolved[(role, exact, changed)] += 1
        fields = {field for row in rows for field in query.keys() | row["query"].keys()
                  if query.get(field) != row["query"].get(field)}
        if fields:
            differences[tuple(sorted(fields))] += 1
    print("  statuses (role, same query, changed query at the same key):", sorted(resolved.items()))
    if differences:
        print("  changed fields:", sorted(differences.items()))
    for k, (role, query) in new.items():
        path, index, _ = k
        print("  stopped:", list(path), index, role, query["priority"], query["comparisonLimit"],
              "goal:", next(iter(query["goal"])) if isinstance(query["goal"], dict) else query["goal"],
              "same stopped query in the baseline:", k in old and query == old[k][1])


def compare_batch(before, after):
    old = read(before / "batch-81" / "report.json")
    new = read(after / "batch-81" / "report.json")
    assert len(old["inputOutcomes"]) == len(new["inputOutcomes"]) == 81
    assert old["inputKeys"] == new["inputKeys"]
    print("batch-81", dict(Counter(row["category"] for row in old["outcomes"])),
          "->", dict(Counter(row["category"] for row in new["outcomes"])))
    for row in old["outcomes"]:
        if row["category"] == "mismatched":
            fields = ("group", "input", "kind", "definition")
            [updated] = [item for item in new["outcomes"]
                         if all(item[field] == row[field] for field in fields)]
            print("  baseline mismatch:", row["input"], row["definition"], row["check"],
                  "->", updated["category"], updated["check"]["status"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    for name in ("json-pure-depth-array", "json-pure-depth-object", "json-pure-same", "json-wasm-same"):
        compare_package(args.before, args.after, name)
    compare_batch(args.before, args.after)


if __name__ == "__main__":
    main()
