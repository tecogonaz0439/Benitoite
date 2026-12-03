"""期待台帳の全行の全ての証拠の指紋を今のファイルと照合し、指紋以外の欄が起点と同じことを確かめる。

使い方（リポジトリの根で）:
    python3 -B <この台本> <起点のコミット> [--fix] [--independent]

--fix を付けると、bytes・sha256 が今のファイルと合わない証拠を今の値に直してから照合する。
台帳の書式は一行一件の JSON の配列のまま保つ（直すのは該当の二つの値だけ）。
--independent を付けると、全比較の束を作る前の照合（`scripts/check/formal_plan.py` の
`_require_independent_surface_expectations`）を、台帳の全行を表層の部分の期待として呼ぶ。
目録と固定の拒否から独立に作った下書きの判定・証拠が台帳と合わなければ止まる。
"""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

LEDGER = Path("scripts/check/fixtures/formal-surface-expectations.json")


def fingerprint(path):
    data = Path(path).read_bytes()
    return len(data), hashlib.sha256(data).hexdigest()


def strip(value):
    if isinstance(value, dict):
        return {k: strip(v) for k, v in value.items() if k not in ("bytes", "sha256")}
    if isinstance(value, list):
        return [strip(v) for v in value]
    return value


def main():
    base, fix = sys.argv[1], "--fix" in sys.argv[2:]
    text = LEDGER.read_text()
    rows = json.loads(text)
    fixed = []
    if fix:
        current = {}
        for row in rows:
            for evidence in row.get("evidence", []):
                path = evidence["path"]
                current.setdefault(path, fingerprint(path))
                size, digest = current[path]
                if (evidence["bytes"], evidence["sha256"]) != (size, digest):
                    fixed.append(path)
        for path in sorted(set(fixed)):
            size, digest = current[path]
            pattern = re.compile(r'("path":%s,"bytes":)\d+(,"sha256":")[0-9a-f]{64}(")' % re.escape(json.dumps(path)))
            text, count = pattern.subn(lambda m: f"{m[1]}{size}{m[2]}{digest}{m[3]}", text)
            assert count > 0, path
        LEDGER.write_text(text)
        rows = json.loads(text)
    evidences = [(row["key"]["input"], e) for row in rows for e in row.get("evidence", [])]
    mismatched = [(key, e["path"]) for key, e in evidences
                  if (e["bytes"], e["sha256"]) != fingerprint(e["path"])]
    old = json.loads(subprocess.check_output(["git", "show", f"{base}:{LEDGER}"]))
    same_rest = strip(old) == strip(rows)
    changed_rows = [i for i, (a, b) in enumerate(zip(old, rows)) if a != b]
    print(f"rows {len(rows)} (base {len(old)}); evidences {len(evidences)}, files {len({e['path'] for _, e in evidences})}")
    print(f"fixed evidences {len(fixed)} in files {sorted(set(fixed))}")
    print(f"(a) evidences not matching the current files: {len(mismatched)}")
    print(f"(b) fields other than bytes/sha256 equal to {base} in all rows: {same_rest}")
    print(f"rows whose fingerprints differ from {base}: {len(changed_rows)}")
    if "--independent" in sys.argv[2:]:
        import runpy
        sys.path.insert(0, str(Path("scripts/check").resolve()))
        plan_api = runpy.run_path(str(Path("scripts/check/formal_plan.py").resolve()))
        plan_api["_require_independent_surface_expectations"](
            {"units": [{"stage": "surface-all", "expected": rows}]})
        print("independent surface expectations: the ledger agrees with the drafts from the manifests")
    sys.exit(0 if not mismatched and same_rest and len(rows) == len(old) else 1)


if __name__ == "__main__":
    main()
