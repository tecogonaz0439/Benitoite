"""再収集した束の指紋と区間の部分の依存を照合する。"""

import argparse
import csv
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[4] / "scripts/check"))
import formal_plan as formal

INTERVAL_FILES = frozenset({
    "interval-summary.json", "interval-manifest.json", "interval-material.json",
    "interval-manifest-corpus.json", "interval-observations.json",
})
SURFACE_REQUIRED = frozenset({
    *(f"{stem}-{role}.json" for stem in ("named-programs", "independent-program")
      for role in ("corpus", "builtins", "stdlib", "coverage")),
    "coverage-source/named-all-corpus.json", "coverage-source/future-corpus.json",
})
EXPORTS = ("interval-export-identity", "interval-export-manifest", "interval-export-range", "interval-export-vm")
ROOT_PARTS = {"interval-collect-0000", "interval-0000", "interval-manifest-0000"}


def category(name):
    parts = formal._relative(name).parts
    if parts[0] == "interval" or (len(parts) == 2 and parts[0].endswith("-interval")
                                  and parts[1] in INTERVAL_FILES):
        return "interval"
    if parts[0] == "export-logs":
        return "preparationLog"
    return "compared"


def bundle_inventory(prep, plan):
    bundle = prep / "bundle"
    formal._require(bundle.is_dir() and not bundle.is_symlink(), f"{prep}: 通常の束がない")
    declared = formal._unique(plan["artifacts"], formal._artifact_path, "束の資料")
    actual = {}
    omitted = {"interval": [], "preparationLog": []}
    for path in sorted(bundle.rglob("*")):
        name = path.relative_to(bundle).as_posix()
        formal._require(not path.is_symlink(), f"{name}: 束にリンクがある")
        if path.is_dir():
            continue
        formal._require(path.is_file(), f"{name}: 通常のファイルではない")
        group = category(name)
        if group == "compared":
            actual[name] = formal._reference(bundle, path)
        else:
            omitted[group].append(name)
    expected = {name: row for name, row in declared.items() if category(name) == "compared"}
    invalid = set(expected) ^ set(actual)
    invalid.update(name for name in expected.keys() & actual.keys() if expected[name] != actual[name])
    return actual, omitted, invalid


def compare(old_prep, new_prep):
    old_file, new_file = (prep / "execution-plan.json" for prep in (old_prep, new_prep))
    old_plan, new_plan = map(formal._read, (old_file, new_file))
    formal._require(all(formal._distributed(plan) and plan["profile"] == "full"
                        for plan in (old_plan, new_plan)), "前後とも版 2 の全計画が必要")
    expected_fields = ("version", "distributed", "profile", "base", "config", "units")
    plan_differences = [field for field in expected_fields if old_plan[field] != new_plan[field]]
    old, old_omitted, old_invalid = bundle_inventory(old_prep, old_plan)
    new, new_omitted, new_invalid = bundle_inventory(new_prep, new_plan)
    problems = {}
    for name in sorted(old.keys() | new.keys() | SURFACE_REQUIRED | old_invalid | new_invalid):
        reasons = []
        if name in old_invalid:
            reasons.append("oldInventory")
        if name in new_invalid:
            reasons.append("newInventory")
        if name in SURFACE_REQUIRED and (name not in old or name not in new):
            reasons.append("requiredSurface")
        if old.get(name) != new.get(name):
            reasons.append("differentBytesOrPath")
        if reasons:
            problems[name] = dict(reasons=reasons, old=old.get(name), new=new.get(name))
    return dict(version=1, equal=not problems and not plan_differences, planDifferences=plan_differences,
                old=dict(head=old_plan["head"], planSha256=formal.digest(old_file), omitted=old_omitted),
                new=dict(head=new_plan["head"], planSha256=formal.digest(new_file), omitted=new_omitted),
                identical=[row for name, row in old.items() if name not in problems], differences=problems)


def part_rows():
    with (HERE / "parts.tsv").open(newline="") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    return formal._unique(rows, lambda row: row["part"], "区間の再実行部分")


def parts(plan):
    formal._require(formal._distributed(plan) and plan["profile"] == "full", "版 2 の全計画が必要")
    units = formal._unique(plan["units"], lambda unit: unit["id"], "計画の部分")
    rows = part_rows()
    gates = formal._gate_commands()
    formal._require(tuple(x for x in formal._EXPORT_STAGES if x.startswith("interval-export-")) == EXPORTS
                    and not set(EXPORTS).intersection(gates),
                    "区間の書き出しは prepare の四段でなければならない")
    formal._require(ROOT_PARTS <= rows.keys() <= units.keys()
                    and {i for i, u in units.items() if u["stage"].startswith("interval")} == ROOT_PARTS,
                    "区間の部分の ID 集合が異なる")
    direct = {}
    builds = set()
    for identifier, row in rows.items():
        unit = units[identifier]
        stage = unit["stage"]
        expected = set(row["report_dependencies"].split(",")) - {"-"}
        dependencies = set(unit["dependsOn"])
        formal._require(identifier == stage + "-0000" and stage in gates
                        and not formal._is_build_stage(stage), f"{identifier}: 通常の部分ではない")
        formal._require(dependencies <= rows.keys()
                        and {units[dep]["stage"] for dep in dependencies} == expected
                        and formal._needs_reports(stage) == expected,
                        f"{identifier}: 計画または報告の直接依存が固定表と異なる")
        direct[identifier] = sorted(dependencies)
        builds.update(formal._build_dependencies(unit, units, plan))
    remaining = set(ROOT_PARTS)
    pending = list(remaining)
    while pending:
        current = pending.pop()
        additions = set(direct[current]) - remaining
        remaining.update(additions)
        pending.extend(additions)
    formal._require(remaining == rows.keys(), "区間の依存を閉じた集合以外が選ばれている")
    others = [i for i, u in units.items() if i not in rows and any(dep in rows for dep in u["dependsOn"])]
    formal._require(not others, f"区間から固定表の外へ依存が増えた: {others}")
    pending = list(builds)
    while pending:
        identifier = pending.pop()
        additions = set(formal._build_dependencies(units[identifier], units, plan)) - builds
        builds.update(additions)
        pending.extend(additions)
    return dict(prepareExports=list(EXPORTS), workerParts=direct, automaticBuilds=sorted(builds))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    command = commands.add_parser("compare")
    command.add_argument("old_prep", type=Path)
    command.add_argument("new_prep", type=Path)
    command.add_argument("output", type=Path)
    command = commands.add_parser("parts")
    command.add_argument("plan", type=Path)
    command.add_argument("output", type=Path)
    args = parser.parse_args()
    formal._require(not args.output.exists(), "照合の記録を上書きしない")
    if args.action == "parts":
        formal._write(args.output, parts(formal._read(args.plan)))
        return 0
    result = compare(args.old_prep, args.new_prep)
    formal._write(args.output, result)
    print(f"一致 {len(result['identical'])} ファイル、不一致 {len(result['differences'])} ファイル")
    for name, row in result["differences"].items():
        print(f"{name}\t{','.join(row['reasons'])}")
    if result["planDifferences"]:
        print("計画の差 " + ", ".join(result["planDifferences"]))
    return 0 if result["equal"] else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (KeyError, OSError, TypeError, ValueError) as error:
        sys.exit(f"区間の走り直しを停止: {error}")
