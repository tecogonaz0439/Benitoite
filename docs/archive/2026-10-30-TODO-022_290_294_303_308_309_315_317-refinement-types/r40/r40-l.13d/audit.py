#!/usr/bin/env python3
"""単位の記録の形式・リンク・差分を点検する。実行の成功は各検査ログで確認する。"""
from pathlib import Path
import re
import subprocess

BASE = "66181d52bf40aa34512b46d15e51ecead8dc492c"
OUT = Path(__file__).resolve().parent
ROOT = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], cwd=OUT, text=True).strip())
subprocess.run(["git", "diff", "--check"], cwd=ROOT, check=True)
print("PASS: git diff --check")
new_formal = subprocess.check_output(
    ["git", "ls-files", "--others", "--exclude-standard", "formal"], cwd=ROOT, text=True).splitlines()
for name in new_formal:
    p = ROOT / name
    text = p.read_bytes().decode("utf-8")
    assert "\r" not in text, f"CR: {name}"
    assert all(line == line.rstrip(" \t") for line in text.splitlines()), f"trailing whitespace: {name}"
print(f"PASS: new formal files UTF-8/LF and whitespace ({len(new_formal)} files)")
prefixes = ["/" + "Users/", "/private/" + "tmp", "/private/" + "var", "/" + "home/"]
files = [p for p in OUT.iterdir() if p.is_file()]
for p in files:
    text = p.read_bytes().decode("utf-8")
    assert "\r" not in text, f"CR: {p.name}"
    assert not any(prefix in text for prefix in prefixes), f"absolute path: {p.name}"
    if p.suffix == ".md":
        for target in re.findall(r"\[[^\]]+\]\(([^)]+)\)", text):
            target = target.strip("<>").split("#", 1)[0]
            if not target or re.match(r"[a-z]+:", target):
                continue
            assert (p.parent / target).exists(), f"broken link: {p.name}: {target}"
print(f"PASS: UTF-8/LF, local absolute paths absent, Markdown links ({len(files)} files)")
changed = subprocess.check_output(
    ["git", "diff", "--name-only", BASE, "--", "formal", "docs/design"], cwd=ROOT, text=True).splitlines()
documented = {(OUT / target).resolve() for target in re.findall(
    r"\[[^\]]+\]\(([^)]+)\)", (OUT / "results.md").read_text())}
required = {ROOT / name for name in changed + new_formal}
assert required <= documented, "source files missing from results.md: " + str(required - documented)
print(f"PASS: source/design inventory in results.md ({len(required)} files)")
source = ROOT / "formal/Benitoite/Release/Refinement/Surface"
for name in ["CheckedRangeEntryExamples", "ValueCallEntryExamples"]:
    text = (source / (name + ".lean")).read_text()
    count = len(re.findall(r"^#guard\s", text, re.M))
    print(f"COUNT source #guard: {name} = {count} (execution is recorded separately)")
rust = subprocess.check_output(["git", "diff", BASE, "--", "crates/benitoite/src", "crates/benitoite/examples"], cwd=ROOT, text=True)
pattern = re.compile(r"^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)", re.M)
lines = [m.group() for m in pattern.finditer(rust)]
print(f"COUNT Rust risky additions: {len(lines)}")
for line in lines:
    print(line)
assert not rust, "Rust changes require a separate audit"
print("PASS: no Rust source/example changes")
