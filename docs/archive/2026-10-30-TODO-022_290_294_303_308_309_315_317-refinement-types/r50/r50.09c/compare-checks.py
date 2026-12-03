"""一時の写しに診断の採取を足し、同じ入力ごとに二版の結果を照合する。"""

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re


def replace_once(source, needle, replacement):
    if source.count(needle) != 1:
        raise ValueError(f"expected one insertion point: {needle!r}")
    return source.replace(needle, replacement)


def instrument(source_root):
    tests = source_root / "crates/benitoite/tests"
    record_check = r'''
fn record_check(name: &str, checked: &pipeline::CheckResult) {
    let diagnostics: Vec<_> = checked.diagnostics.iter().map(|diagnostic| {
        benitoite::diag::render::render_json_line(diagnostic, &checked.sources)
    }).collect();
    println!("R50-CHECK {}", serde_json::json!([name, checked.program.is_some(), diagnostics]));
}
'''
    p = tests / "refinement_domains.rs"
    s = p.read_text()
    needle = "    pipeline::check_files("
    s = replace_once(s, needle, "    let result = pipeline::check_files(")
    needle = """    )
}
fn run_rows"""
    s = replace_once(s, needle, r'''    );
    let input: Vec<_> = all.iter().map(|(name, bytes)| (*name, *bytes)).collect();
    record_check(&serde_json::to_string(&input).unwrap(), &result);
    result
}
fn run_rows''')
    needle = "    assert_eq!(\n        checked.error_count(),"
    s = replace_once(s, needle, '    record_check(&source, &checked);\n' + needle)
    p.write_text(s + record_check)

    p = tests / "golden.rs"
    s = p.read_text()
    needle = "        let actual = split_actual(exit, out, err)?;"
    s = replace_once(s, needle, needle + r'''
        let name = format!("{name} ({mode:?})");
        let diagnostics = if has_diagnostics_option(&case.options) {
            vec![String::from_utf8_lossy(&actual.stderr).into_owned()]
        } else {
            actual.diagnostics.clone()
        };
        println!("R50-CLI {}", serde_json::json!([name, exit, diagnostics]));''')
    for needle, label in (
        ("                        let program = checked.program.ok_or_else(|| {", "benchmark"),
        ("            let Some(program) = checked.program else {", "run"),
        ("        let program = checked\n            .program\n", "check"),
    ):
        indent = needle[:len(needle) - len(needle.lstrip())]
        s = replace_once(s, needle,
                         indent + f'record_check(&format!("{{name}} ({label})"), &checked);\n' + needle)
    p.write_text(s + record_check)

    p = tests / "golden/formatting.rs"
    s = p.read_text()
    needle = "    compare_actual(&case.expected, &actual, &name, failures);"
    s = replace_once(s, needle, r'''    let diagnostics = if has_diagnostics_option(&case.options) {
        vec![String::from_utf8_lossy(&actual.stderr).into_owned()]
    } else {
        actual.diagnostics.clone()
    };
    println!("R50-CLI {}", serde_json::json!([
        format!("{name} ({})", case.mode), actual.exit_code, diagnostics
    ]));
''' + needle)
    p.write_text(s)


def records(path):
    data = path.read_bytes()
    result = defaultdict(list)
    for line in data.decode().splitlines():
        match = re.search(r"\b(R50-CLI|R50-CHECK) (\[.*)$", line)
        if match:
            case, outcome, diagnostics = json.loads(match[2])
            result[match[1], case].append((outcome, diagnostics))
    if not result:
        raise ValueError(f"no observations: {path.name}")
    print(path.name, len(data), hashlib.sha256(data).hexdigest())
    return result


def compare(before, after):
    baseline, candidate = records(before), records(after)
    if baseline.keys() != candidate.keys():
        raise ValueError("the two runs covered different inputs")
    counts = defaultdict(Counter)
    for (kind, case), lhs in baseline.items():
        rhs = candidate[kind, case]
        if len(lhs) != len(rhs):
            raise ValueError(f"{kind}: input occurrence count differs")
        for (old, old_diag), (new, new_diag) in zip(lhs, rhs):
            old_accepted = old if kind == "R50-CHECK" else old == 0
            new_accepted = new if kind == "R50-CHECK" else new == 0
            row = counts[kind]
            row["records"] += 1
            row["newlyAccepted"] += int(not old_accepted and new_accepted)
            row["newlyRejected"] += int(old_accepted and not new_accepted)
            row["outcomeChanged"] += int(old != new)
            row["diagnosticsChanged"] += int(old_diag != new_diag)
            if old != new or old_diag != new_diag:
                identifier = case if kind == "R50-CLI" or case.startswith("testdata/") else (
                    hashlib.sha256(case.encode()).hexdigest())
                print(f"difference: {kind} {identifier}")
    print(json.dumps(counts, indent=2))
    return int(any(row["outcomeChanged"] or row["diagnosticsChanged"] for row in counts.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    command = parser.add_subparsers(dest="command", required=True)
    command.add_parser("instrument").add_argument("directory", type=Path)
    comparison = command.add_parser("compare")
    comparison.add_argument("before", type=Path)
    comparison.add_argument("after", type=Path)
    args = parser.parse_args()
    if args.command == "instrument":
        instrument(args.directory)
        return 0
    return compare(args.before, args.after)


if __name__ == "__main__":
    raise SystemExit(main())
