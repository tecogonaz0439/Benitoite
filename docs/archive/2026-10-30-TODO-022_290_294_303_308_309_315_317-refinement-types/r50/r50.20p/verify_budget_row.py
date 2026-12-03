"""R50.20p: budget-whole-inner の想定どおりの拒否の承認済みの期待を、formal_plan.py の照合の関数に通す。

リポジトリの根をカレントディレクトリにして `python3 -B <このファイル>` で実行する。
期待の行の形（_expected）、差分台帳（_preparation_diff）、独立資料との照合
（_require_independent_surface_expectations）を確かめる。続けて、F-CONN の 4 回目の部分の記録の写しから
子の終了・Lean の報告・Rust の観測を _budget_whole_row と _comparison_exit に渡し、記録の行と同じ行を
作り直すことと、承認の有無で終了状態が分かれることを確かめる。
"""

import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path.cwd()
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as fp  # noqa: E402

approved = HERE.parent / "r50.20c"
rows = fp._read(approved / "expected.json")
difference = fp._read(approved / "expected-diff.json")
key = dict(group="golden", input="budget-whole-inner", kind="program", name=None)
budget = [row for row in rows if row["key"] == key]
assert len(rows) == 443 and len(budget) == 1 and rows[-1] == budget[0], "budget row is not the single last row"
plan = dict(profile="full", source=dict(untracked=[]), config=dict(exchangeVersions=fp._DOCUMENT_VERSIONS),
            units=[dict(stage="surface-all", expected=rows[:-1]), dict(stage="budget-whole-inner", expected=budget)])

inventory = fp._generation_evidence(plan, difference)
for row in rows:
    fp._expected(row, inventory)
fp._preparation_diff(approved / "execution-plan.json", plan, ROOT, inventory)
fp._require_independent_surface_expectations(plan)
print(f"expectations: {len(rows)} rows pass _expected, _preparation_diff and the independent surface check")

[row] = budget
evidence = HERE / "evidence"
part = fp._read(evidence / "fconn-4-part.redacted.json")
[child] = part["commandExits"]
[recorded] = part["rows"]
observed = recorded["rust"]["detail"]
config = dict(timeoutSeconds=fp._TIMEOUTS)
with tempfile.TemporaryDirectory() as temporary:
    directory = Path(temporary)
    shutil.copyfile(evidence / "fconn-4-surface.json", directory / "surface.json")
    shutil.copyfile(evidence / "fconn-4-command-0000.log", directory / child["artifact"]["path"])
    files = {name: fp._reference(directory, directory / name) for name in ("surface.json", child["artifact"]["path"])}
    assert files[child["artifact"]["path"]] == child["artifact"], "copied child log differs from the part record"
    for label, expected, code in (("approved", [row], 0), ("unapproved", [], 1)):
        unit = {field: part[field] for field in ("id", "stage", "first", "last", "keys", "rowKeys")}
        unit["expected"] = expected
        result = fp._budget_whole_row(directory, unit, child, observed, config)
        assert result == recorded, (label, result)
        # 期待の行と比較の道具の行は、比較区分・batch・理由・両側の status/code/location で一致する。
        assert all(result[field] == row[field] for field in ("comparison", "batch", "reason"))
        assert all({field: result[side][field] for field in row[side]} == row[side] for side in ("rust", "lean"))
        status = fp._comparison_exit(unit, [result], files, fp._budget_part_status(result, child["exit"]))
        assert status == dict(code=code, signal=None, timedOut=False), (label, status)
        if label == "approved":
            assert fp._counts([result]) == part["counts"]
        print(f"fconn-4 {label}: comparison={result['comparison']} reason={result['reason']} exit={status}")
