"""局所検査の終了値・所要・生出力のハッシュを保存する。"""
import re
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time


def main():
    label, *command = sys.argv[1:]
    repo = next(p for p in Path(__file__).resolve().parents if (p / "Cargo.toml").is_file())
    phase = os.environ.get("R30_CHECK_PHASE", "continued4")
    if phase not in ("continued4", "continued5", "continued6", "continued7"):
        raise ValueError("unknown evidence phase")
    directory = repo / "target/r30.33" / phase
    directory.mkdir(parents=True, exist_ok=True)
    log = directory / f"{label}.log"
    started = time.monotonic()
    with log.open("w") as stream:
        try:
            result = subprocess.run(command, cwd=repo, stdout=stream,
                                    stderr=subprocess.STDOUT, timeout=1200)
            code = result.returncode
        except subprocess.TimeoutExpired:
            code = 124
    raw = log.read_bytes()
    lines = raw.decode(errors="replace").splitlines()
    evidence = Path(__file__).with_name("evidence") / phase
    evidence.mkdir(parents=True, exist_ok=True)
    record = {"command": command, "exit": code, "seconds": round(time.monotonic() - started, 3),
              "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
              "lines": [s for s in lines if s.startswith(("test result:", "Build completed", "[lake-locked]"))
                        or "Finished `" in s or s.startswith(("== formal:", "At correspondence", "AtDelta.core_agrees"))]}
    # 記録には手元の絶対パスを持ち込まない。
    encoded = json.dumps(record, ensure_ascii=False, indent=2).replace(str(repo), "<repo>")
    encoded = re.sub(r"/Users/[^/\s\"]+/src/Benitoite/private/tools/lean/lake-locked\.sh", "<lake-locked>", encoded)
    encoded = re.sub(r"/Users/[^/\s\"]+/src/Benitoite/work/[^\s\"]*", "<locks>", encoded)
    (evidence / f"{label}.json").write_text(encoded + "\n")
    print(encoded)
    if code:
        print("\n".join(lines[-25:]).replace(str(repo), "<repo>"))
    return code


if __name__ == "__main__":
    raise SystemExit(main())
