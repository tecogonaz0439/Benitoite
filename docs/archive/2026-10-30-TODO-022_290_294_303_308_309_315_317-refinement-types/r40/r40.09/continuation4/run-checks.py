#!/usr/bin/env python3
"""続き4の局所検査。最後に lib 全件を一度実行する。"""

import json
from pathlib import Path
import subprocess
import time


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
BASE = "27860e58413678210b07865ee280c5ab54b02ce1"
commands = [
    ("list-lib", "cargo test -p benitoite --lib -- --list"),
    ("list-runtime", "cargo test -p benitoite --test runtime_builtins -- --list"),
    ("existing-exact", "cargo test -p benitoite --test runtime_builtins -- --exact map_and_set_source_functions_call_in_key_order_once_and_use_the_results"),
    ("refined-exact", "cargo test -p benitoite --test runtime_builtins -- --exact refined_values_erase_runtime_operation_types_and_preserve_results"),
    ("traits-exact", "cargo test -p benitoite --test runtime_builtins -- --exact map_and_set_standard_traits_show_combine_and_empty"),
    ("erasure-exact", "cargo test -p benitoite --lib -- --exact ir::desugar::tests::refinement_erasure_covers_effects_projection_functions_and_adt_fields"),
    ("runtime", "cargo test -p benitoite --test runtime_builtins"),
    ("build", "cargo build -p benitoite --all-targets"),
    ("clippy", "cargo clippy -p benitoite --all-targets -- -D warnings"),
    ("fmt", "cargo fmt --all -- --check"),
    ("lib", "cargo test -p benitoite --lib"),
]
record = {"base": BASE, "checks": []}
started = time.monotonic()
for label, command in commands:
    before = time.monotonic()
    proc = subprocess.run(
        ["rtk", "proxy", *command.split()],
        cwd=REPO,
        capture_output=True,
        text=True,
        timeout=1200,
        check=False,
    )
    output = (proc.stdout + proc.stderr).replace(str(REPO), "<repo>")
    filename = f"{label}.log"
    (HERE / filename).write_text(output)
    check = {
        "label": label,
        "command": command,
        "exit": proc.returncode,
        "seconds": round(time.monotonic() - before, 3),
        "output": filename,
    }
    record["checks"].append(check)
    record["elapsed_seconds"] = round(time.monotonic() - started, 3)
    (HERE / "checks.json").write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({**check, "result": [line for line in output.splitlines() if "test result:" in line]}, ensure_ascii=False), flush=True)
    if proc.returncode and label != "lib":
        raise SystemExit(proc.returncode)
