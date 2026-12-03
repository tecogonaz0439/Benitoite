"""R50.20v: exchange-manifest.json の変更が、承認済みの期待の判定の欄に及ばないことを確かめる。

リポジトリの根をカレントディレクトリにして `python3 -B <このファイル> <基準のコミット>` で実行する。
1. manifest の差が、R50.20v で決めた三か所（programReports の追加、named の追加と旧の既知の差の削除、
   historicalProgramReports の旧の既知の差の削除）だけであり、範囲外の 24 行が読む p1Outside を変えないこと。
2. 承認済みの期待と差分台帳の差が、manifest の根拠の参照（大きさと SHA-256）と台帳の expectedSha256 だけであること。
3. 更新後の 443 行が formal_plan.py の _expected・_preparation_diff・独立資料との照合を通ること。
4. 今の作業木で起草案（draft-surface-expectations と同じ _draft_surface_expectations）を作り直すと、
   台帳の draft が承認の欄（起草案では null）を除いて一致すること。範囲外の 24 行は全欄が一致し、
   残りは R50.20c が承認の証拠を足した 4 行の evidence だけが起草案を含む上位の集合になる。
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as fp  # noqa: E402

BASE = sys.argv[1]
MANIFEST = "crates/benitoite/tests/desugar_export/exchange-manifest.json"
APPROVED = Path(__file__).resolve().parent.parent / "r50.20c"


def at_base(path):
    return json.loads(subprocess.run(["git", "show", f"{BASE}:{path}"], check=True, capture_output=True).stdout)


old, new = at_base(MANIFEST), fp._read(ROOT / MANIFEST)
assert set(new) - set(old) == {"programReports"} and not set(old) - set(new), "manifest top-level keys"
for key in old:
    if key not in ("named", "historicalProgramReports"):
        assert old[key] == new[key], f"manifest field changed: {key}"
history = dict(old["historicalProgramReports"])
del history["desugarKnownDifferences"]
assert new["historicalProgramReports"] == history, "historical program reports changed beyond the known differences"
named = [dict(entry) for entry in old["named"]]
for entry in named:
    entry.pop("desugarKnownDifferences", None)
assert new["named"][:-1] == named and new["named"][-1]["stem"] == "checked-index-replay", "named entries"
assert all(old[k] == new[k] for k in ("p1OutsideRule", "p1OutsideByGroup", "programs")), "P1 outside material"

relative = APPROVED.relative_to(ROOT).as_posix()
reference = fp._reference(ROOT, ROOT / MANIFEST)
for name in ("expected.json", "expected-diff.json"):
    before, after = at_base(f"{relative}/{name}"), fp._read(APPROVED / name)

    def strip(value):
        if isinstance(value, dict):
            if value.get("path") == MANIFEST:
                return "<manifest>"
            return {k: strip(v) for k, v in value.items() if k != "expectedSha256"}
        if isinstance(value, list):
            return [strip(v) for v in value]
        return value

    assert strip(before) == strip(after), f"{name}: changed beyond the manifest reference"
    text = json.dumps(after)
    assert text.count(json.dumps(reference)) == (24 if name == "expected.json" else 72), f"{name}: reference count"

rows = fp._read(APPROVED / "expected.json")
difference = fp._read(APPROVED / "expected-diff.json")
key = dict(group="golden", input="budget-whole-inner", kind="program", name=None)
plan = dict(profile="full", source=dict(untracked=[]), config=dict(exchangeVersions=fp._DOCUMENT_VERSIONS),
            units=[dict(stage="surface-all", expected=[r for r in rows if r["key"] != key]),
                   dict(stage="budget-whole-inner", expected=[r for r in rows if r["key"] == key])])
inventory = fp._generation_evidence(plan, difference)
for row in rows:
    fp._expected(row, inventory)
fp._preparation_diff(APPROVED / "execution-plan.json", plan, ROOT, inventory)
fp._require_independent_surface_expectations(plan)
ledger = {fp._row_key(change["key"]): change for change in difference["changes"]}
draft = fp._draft_surface_expectations()
assert not draft["unexplained"] and len(draft["drafts"]) == 442, "regenerated draft"
superset = []
for item in draft["drafts"]:
    key = fp._row_key(item["key"])
    recorded = ledger[key]["draft"]
    assert item["draft"]["approval"] is None and recorded["approval"] is not None, f"{key}: draft approval"
    differ = [field for field, value in item["draft"].items() if field != "approval" and recorded[field] != value]
    if item["draft"]["reason"] == "outOfScope":
        assert not differ, f"{key}: regenerated out-of-scope draft differs in {differ}"
    elif differ:
        assert differ == ["evidence"] and all(ref in recorded["evidence"] for ref in item["draft"]["evidence"]), key
        superset.append(key)
assert len(superset) == 4, f"rows with added approval evidence: {superset}"
print(f"draft: regenerated {len(draft['drafts'])} drafts agree with the ledger except the approval field; "
      f"24 out-of-scope drafts agree in every other field, {len(superset)} rows keep added approval evidence")
print(f"manifest: only the R50.20v fields changed; {len(rows)} expectations keep their judgments and pass "
      f"_expected, _preparation_diff and the independent surface check (manifest {reference['sha256']})")
