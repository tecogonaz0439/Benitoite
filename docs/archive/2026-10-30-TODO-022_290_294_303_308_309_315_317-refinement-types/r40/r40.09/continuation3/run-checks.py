#!/usr/bin/env python3
"""続き3の局所検査を順に実行し、出力と終了値を保存する。"""

import json
from pathlib import Path
import subprocess
import time


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
PREVIOUS = HERE.parent / "continuation2" / "checks.json"
previous = json.loads(PREVIOUS.read_text())
checks = previous["checks"]
checks = [check for check in checks if check["label"] != "gen-skill"]
checks.insert(3, {
    "label": "operator-relations",
    "command": "cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores",
})
result = {"base": previous["base"], "checks": []}
started = time.monotonic()
for check in checks:
    command = check["command"]
    label = check["label"]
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
    record = {
        "label": label,
        "command": command,
        "exit": proc.returncode,
        "seconds": round(time.monotonic() - before, 3),
        "output": filename,
    }
    result["checks"].append(record)
    result["elapsed_seconds"] = round(time.monotonic() - started, 3)
    (HERE / "checks.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    lines = [line for line in output.splitlines() if "test result:" in line]
    print(json.dumps({**record, "result": lines}, ensure_ascii=False), flush=True)
    if proc.returncode and label not in {"exchange-named", "exchange-manifest", "exchange", "lib"}:
        raise SystemExit(proc.returncode)
