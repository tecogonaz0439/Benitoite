#!/usr/bin/env python3
"""未追跡の新規モジュールも含め、変更した全宣言を公理監査に含める。"""
from pathlib import Path
import re
import subprocess

BASE = "66181d52bf40aa34512b46d15e51ecead8dc492c"
ROOT = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"],
    cwd=Path(__file__).resolve().parent, text=True).strip())
changed = subprocess.check_output(["git", "diff", "--name-only", BASE, "--", "formal"], cwd=ROOT, text=True).splitlines()
new = subprocess.check_output(["git", "ls-files", "--others", "--exclude-standard", "formal"], cwd=ROOT, text=True).splitlines()
modules = sorted({path.removeprefix("formal/").removesuffix(".lean").replace("/", ".")
    for path in changed + new if path.endswith(".lean") and (ROOT / path).is_file()})
assert "Benitoite.Release.Refinement.Surface.MixedCallPlanProperties" in modules
file = Path(__file__).with_name("axioms.lean")
source = file.read_text()
source, count = re.subn(r"  let modules : List Lean.Name := \[.*?\]\n", "  let modules : List Lean.Name := [\n" +
    ",\n".join("    `" + name for name in modules) + "]\n", source, count=1, flags=re.S)
assert count == 1
file.write_text(source)
print(f"A-L module list: {len(modules)} changed modules (including untracked files)")
