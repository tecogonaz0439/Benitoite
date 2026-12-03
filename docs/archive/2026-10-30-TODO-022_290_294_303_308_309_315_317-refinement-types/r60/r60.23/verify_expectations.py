"""独立の起草案・承認済みの期待・各単位のゴールデンの記録を照合する。"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as fp  # noqa: E402

R60_START = "b7943367c783b56e2657837e0bc4cebff36355de"
B_WORK = "2fe725ea47af1d563eee7c3579f96c9d6864b03c"
BASE = HERE.parents[1] / "r50/r50.20c/expected.json"
BASE_SHA256 = "6335667e591e22f78050f69fea725d2dd543dfabecd7b237fdc7e3b46b7f3920"
GROUP_E_APPROVAL = (HERE.parents[1] / "r50/r50.18a/expected-diff.md").relative_to(ROOT).as_posix()
TESTDATA = "crates/benitoite/testdata/"
DIAG = ".diag.json"
BUDGET = ("golden", "budget-whole-inner", "program", None)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def git(*args):
    return subprocess.run(["git", "--no-optional-locks", *args], cwd=ROOT, check=True,
                          capture_output=True, timeout=1200).stdout


def judgments(row):
    return {field: value for field, value in row.items() if field not in {"approval", "evidence"}}


def compare_draft(rows, document):
    fp._fields(document, "version drafts unexplained", "起草案")
    require(type(document["version"]) is int and document["version"] == 1
            and document["unexplained"] == [], "起草案の版が違うか、独立資料が足りない")
    approved = fp._unique(rows, lambda row: fp._row_key(row["key"]), "承認済みの期待")
    require(BUDGET in approved, "budget-whole-inner の別承認が見つからない")
    surface_keys = approved.keys() - {BUDGET}
    draft = fp._unique(document["drafts"], lambda item: fp._row_key(item["key"]), "起草案")
    missing, extra = surface_keys - draft.keys(), draft.keys() - surface_keys
    require(not (missing or extra), f"判定の鍵に差がある。欠落 {missing!r}、追加 {extra!r}")
    differences = []
    for key, item in draft.items():
        fp._fields(item, "key draft outsideNames", "起草案の行")
        row = item["draft"]
        require("approval" in row and row["approval"] is None, f"{key}: 未承認の起草案でない")
        before, after = judgments(approved[key]), judgments(row)
        fields = sorted(field for field in before.keys() | after.keys()
                        if field not in before or field not in after
                        or fp._canonical(before[field]) != fp._canonical(after[field]))
        if fields:
            differences.append((key, fields))
    require(not differences, f"判定の欄が変わった {len(differences)} 行。{differences!r}")
    return {key: item["draft"] for key, item in draft.items()}


def report_changes():
    changes = defaultdict(list)

    def fingerprint(size, sha, source):
        require(re.fullmatch(r"\d+(?:,\d{3})*", size) and re.fullmatch(r"[0-9a-f]{64}", sha),
                f"{source}: 大きさか SHA-256 の形式が違う")
        return int(size.replace(",", "")), sha

    # 後段で再固定した証拠も、承認済みの新旧の表で連鎖を照合する。
    r70 = HERE.parents[1] / "r70"
    reports = sorted(HERE.parent.glob("r60.*/results.md"))
    reports.extend(r70 / unit / "results.md" for unit in ("r70.23", "r70.d-fix", "r70.26"))
    for report in reports:
        if report.parent == HERE:
            continue
        for no, line in enumerate(report.read_text(encoding="utf-8").splitlines(), 1):
            source = f"{report.parent.name}/results.md:{no}"
            # W0406 は R60 の入力目録にもある。R70 の比較キー付きの表からその後の変更を読む。
            if report.parent.name in {"r70.23", "r70.d-fix"}:
                match = re.match(r"^\| `golden / [^`]+` \| `(crates/benitoite/testdata/[^\x60]+\.diag\.json)`", line)
                if match:
                    cells = [cell.strip().strip("`") for cell in line.split("|")[1:-1]]
                    require(len(cells) == 9 and cells[2] == "M", f"{source}: 診断の表の形式が違う")
                    old = fingerprint(*cells[3:5], source)
                    new = fingerprint(*cells[5:7], source)
                    changes[match[1]].append((old, new, source))
                continue
            match = re.match(r"^\| `([^\x60]+\.diag\.json)`", line)
            if match is None:
                continue
            filename = match[1]
            # .18 だけは表の前提が testdata/types/ からの相対パスである。
            if report.parent.name == "r60.18":
                filename = "types/" + filename
            path = TESTDATA + filename.removeprefix("testdata/")
            cells = [cell.strip().strip("`") for cell in line.split("|")[1:-1]]
            require(len(cells) in (4, 5, 7), f"{source}: 証拠の表の列数が違う")
            new = fingerprint(*cells[-2:], source)
            old_cells = cells[-4:-2] if len(cells) > 4 else ["なし", "なし"]
            old = (None if all(cell in ("—", "-", "なし") for cell in old_cells)
                   else fingerprint(*old_cells, source))
            changes[path].append((old, new, source))
    return changes


def reconcile_diagnostics(status):
    reports = report_changes()
    changed = {path for path in status if path.endswith(DIAG)}
    unlisted, extra = changed - reports.keys(), reports.keys() - changed
    require(not (unlisted or extra),
            f"ゴールデン差分に対する一覧漏れ {len(unlisted)} 件 {sorted(unlisted)!r}、"
            f"差分にない一覧 {len(extra)} 件 {sorted(extra)!r}")
    checked = {}
    for path, records in sorted(reports.items()):
        require(status[path] in ("A", "M"), f"{path}: 想定外の差分 {status[path]}")
        old = None
        if status[path] == "M":
            blob = git("show", f"{R60_START}:{path}")
            old = len(blob), hashlib.sha256(blob).hexdigest()
        current = old
        remaining = records.copy()
        while remaining:
            edges = [edge for edge in remaining if edge[0] == current]
            require(len(edges) == 1, f"{path}: 一覧の新旧がつながらない {remaining!r}")
            edge, = edges
            remaining.remove(edge)
            current = edge[1]
        ref = fp._reference(ROOT, fp._file(ROOT, path))
        require(current == (ref["bytes"], ref["sha256"]), f"{path}: 一覧の最終値と実ファイルが違う")
        checked[path] = old, ref
    print(f"診断の一覧 {sum(map(len, reports.values()))} 記録、{len(reports)} ファイル。"
          "ゴールデンの差分に対する一覧漏れ・余分な一覧とも 0 件。")
    return checked


def checked_expectations(rows, draft, diagnostics):
    result, changes, evidence, approvals = [], [], {}, set()
    for row in rows:
        key = fp._row_key(row["key"])
        refs = []
        for ref in row["evidence"]:
            path = fp._artifact_path(ref)
            if path in diagnostics:
                old, new = diagnostics[path]
                require(old == (ref["bytes"], ref["sha256"]), f"{key}: {path} の旧証拠が一覧と違う")
                require(key in draft and new in draft[key]["evidence"], f"{key}: {path} の新証拠が起草案にない")
                changes.append((key, path))
                ref = new
            if path not in evidence:
                fp._artifact(ROOT, ref)
                evidence[path] = ref
            require(evidence[path] == ref, f"{key}: {path} の証拠が他の行と違う")
            refs.append(ref)
        if key in draft:
            # 群 E の承認を出どころとする参照は、独立の起草案には含まれない。
            standalone = [ref for ref in refs if ref["path"] != GROUP_E_APPROVAL]
            require(fp._canonical(draft[key]["evidence"]) == fp._canonical(standalone),
                    f"{key}: 起草案の証拠が不足か不一致")
        decision = row["approval"]["decision"]
        approvals.add(fp._file(ROOT, decision).relative_to(ROOT).as_posix())
        result.append(dict(row, evidence=refs))
    inventory = {**evidence, **dict.fromkeys(approvals)}
    for row in result:
        fp._expected(row, inventory)
    changed_paths = {path for _, path in changes}
    missing = diagnostics.keys() - changed_paths
    existing = sorted(path for path in missing if diagnostics[path][0] is not None)
    print(f"更新した行 {len({key for key, _ in changes})} 行、証拠 {len(changed_paths)} ファイル。"
          f"一覧にない証拠の変化 0 件、期待に現れない一覧 {len(missing)} 件"
          f"（新規 {len(missing) - len(existing)} 件、既存 {len(existing)} 件）。")
    for key, path in changes:
        print(f"{key[0]} / {key[1]} / {key[2]} / {key[3]}  {path}")
    for path in existing:
        print(f"期待に現れない既存の診断 {path}")
    return result


def new_goldens(status, roster_status, rows, diagnostics):
    routing = fp._read(ROOT / "crates/benitoite/tests/desugar_export/routing-manifest.json")
    known = {row["name"] for row in routing if row["group"] == "golden"}
    known.update(row["key"]["input"] for row in rows if row["key"]["group"] == "golden")
    cases, diag_paths, later = [], set(), []
    for path, change in sorted(status.items()):
        if change != "A" or not path.endswith(".mode"):
            continue
        stem = path.removesuffix(".mode")
        sources = [p for p in (stem + ".bnt", stem + "/main.bnt") if status.get(p) == "A"]
        require(len(sources) == 1 and (ROOT / sources[0]).is_file(), f"{path}: 新しい入口が一つに定まらない")
        # パッケージの比較キーは main.bnt でなくディレクトリを指す。
        key = (stem if sources[0].endswith("/main.bnt") else sources[0]).removeprefix("crates/benitoite/")
        require(key not in known, f"{key}: 新規ゴールデンが目録または承認済みの期待にある")
        mode = (ROOT / path).read_text(encoding="utf-8").strip()
        exit_code = int((ROOT / (stem + ".exit")).read_text(encoding="utf-8"))
        diag = stem + DIAG
        if diag in diagnostics:
            diag_paths.add(diag)
        evidence = diag.removeprefix("crates/benitoite/") if diag in diagnostics else "-"
        case = (key, mode, str(exit_code), evidence)
        # 診断は現在の作業木まで照合するが、R60.21 が読む入力目録の範囲は変えない。
        (cases if roster_status.get(path) == "A" else later).append(case)
    require(diag_paths == {path for path, (old, _) in diagnostics.items() if old is None},
            "新しい診断の一覧と新しいゴールデンの対応が異なる")
    print(f"承認済みの期待・routing にない新しいゴールデン {len(cases) + len(later)} 件"
          f"（診断あり {len(diag_paths)} 件）。うち目録の固定後に追加 {len(later)} 件。")
    for key, _, _, _ in later:
        print(f"入力目録の固定後に追加したゴールデン {key}")
    return "input\tmode\texit\tdiagnostic\n" + "".join("\t".join(case) + "\n" for case in cases)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("draft", type=Path, help="独立の起草案 expected-diff.draft.json")
    parser.add_argument("--write", action="store_true", help="照合後に成果物を新規作成する。上書きしない")
    args = parser.parse_args()
    require(fp.digest(BASE) == BASE_SHA256, "開始版の期待の SHA-256 が違う")
    rows = fp._read(BASE)
    draft = compare_draft(rows, fp._read(args.draft))
    print(f"開始版 {len(rows)} 行。起草案と {len(draft)} 行の全判定欄が一致。"
          "別承認の budget-whole-inner 1 行は原本のまま照合する。")
    # 再固定は取り込みの前にも検査する。報告と実ファイルの照合に使う範囲をそろえる。
    def testdata_status(*end):
        diff = git("diff", "--no-renames", "--name-status", R60_START, *end, "--", TESTDATA)
        return {path: change for change, path in
                (line.split("\t") for line in diff.decode("utf-8").splitlines())}

    status = testdata_status()
    diagnostics = reconcile_diagnostics(status)
    expected = checked_expectations(rows, draft, diagnostics)
    listing = new_goldens(status, testdata_status(B_WORK), rows, diagnostics)
    surface = [row for row in expected if fp._row_key(row["key"]) != BUDGET]
    fp._require_independent_surface_expectations(dict(units=[dict(stage="surface-all", expected=surface)]))
    expected_path, list_path = HERE / "expected.json", HERE / "new-goldens.tsv"
    if args.write:
        require(not (expected_path.exists() or list_path.exists()), "成果物を上書きできない")
        with expected_path.open("x", encoding="utf-8") as stream:
            stream.write("[\n" + ",\n".join("  " + json.dumps(row, ensure_ascii=False, separators=(",", ":"))
                                            for row in expected) + "\n]\n")
        with list_path.open("x", encoding="utf-8") as stream:
            stream.write(listing)
    require(fp._canonical(fp._read(expected_path)) == fp._canonical(expected),
            "再固定した期待に、照合した証拠の大きさ・SHA-256 以外の差があるか、更新漏れがある")
    require(list_path.read_text(encoding="utf-8") == listing, "新しいゴールデンの一覧が一致しない")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"照合失敗。{error}", file=sys.stderr)
        sys.exit(1)
