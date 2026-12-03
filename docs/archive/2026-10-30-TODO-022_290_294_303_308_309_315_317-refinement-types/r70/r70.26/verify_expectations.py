"""R70 の診断期待の実差分を、単位の結果表と R60 の独立期待に照合する。"""

from __future__ import annotations

import argparse
import ast
from collections import Counter, defaultdict
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "scripts/check.sh").is_file())
B_STAGE = "6bb207274fdf4302982bb3c5d21e5b4db018cc83"
B_WORK = "6dae3a7c7c64d24c64558e6329381ec59d6c7649"
BASE = HERE.parents[1] / "r60/r60.23/expected.json"
R60_SHA = "f0eacb4927d3940d220778015d70a25a97195f2c16bf414c3a4edb01612c0329"
CRATE = "crates/benitoite/"
TESTDATA = CRATE + "testdata/"
SUFFIXES = (".diag.json", ".exit", ".text.stderr")
TABLE = ("比較キー", "パス", "操作", "旧 bytes", "旧 SHA-256", "新 bytes", "新 SHA-256",
         "判定・符号・位置・終了の新旧", "承認元")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def git(*args):
    return subprocess.run(
        ["git", "--no-optional-locks", *args], cwd=ROOT, check=True,
        capture_output=True, timeout=1200,
    ).stdout


def fingerprint(data):
    return None if data is None else (len(data), hashlib.sha256(data).hexdigest())


def read_fp(size, sha, source):
    if size == sha == "null":
        return None
    require(re.fullmatch(r"[0-9]+|[0-9]{1,3}(?:,[0-9]{3})+", size)
            and re.fullmatch(r"[0-9a-f]{64}", sha), f"{source}: 大きさまたは SHA-256 が不正")
    return int(size.replace(",", "")), sha


def operation(old, new):
    return "A" if old is None else "D" if new is None else "M"


@dataclass(frozen=True)
class Edge:
    unit: str
    key: str
    old: tuple | None
    new: tuple | None
    approval: str


def cells(line):
    stripped = line.strip()
    if not (stripped.startswith("|") and stripped.endswith("|")):
        return ()
    return tuple(cell.strip() for cell in re.split(r"(?<!\\)\|", stripped)[1:-1])


def report_edges(report, unit):
    in_table = False
    last_approval = None
    for no, line in enumerate(report.splitlines(), 1):
        values = cells(line)
        if values[:2] == TABLE[:2]:
            require(values == TABLE, f"{unit}/results.md:{no}: 診断の期待の表の見出しが不正")
            in_table, last_approval = True, None
            continue
        if not line.strip().startswith("|"):
            in_table = False
        if not in_table or (values and all(re.fullmatch(r":?-+:?", cell) for cell in values)):
            continue
        source = f"{unit}/results.md:{no}"
        require(len(values) == len(TABLE), f"{source}: 診断の期待の表の列数が不正")
        key, path, op, old_size, old_sha, new_size, new_sha, judgment, approval = (
            value.strip("`") for value in values
        )
        require(path.endswith(SUFFIXES) and re.fullmatch(r"[^\s`]+", path)
                and all(part not in ("", ".", "..") for part in path.split("/")),
                f"{source}: 診断の期待のパスが不正")
        old, new = read_fp(old_size, old_sha, source), read_fp(new_size, new_sha, source)
        require(old != new and op == operation(old, new), f"{source}: 新旧と操作が不一致")
        require(judgment and judgment not in {"-", "—", "null"}, f"{source}: 判定の記録がない")
        if approval == "同上":
            approval = last_approval
        require(approval and approval not in {"-", "—", "null"},
                f"{source}: 未承認差（承認元がない）")
        last_approval = approval
        yield path, Edge(unit, key, old, new, approval)


def reconcile(actual, reports, approved):
    missing, extra = actual.keys() - reports.keys(), reports.keys() - actual.keys()
    require(not (missing or extra),
            f"一覧漏れ {len(missing)} 件 {sorted(missing)!r}、余分 {len(extra)} 件 {sorted(extra)!r}")
    for path, (old, end) in sorted(actual.items()):
        remaining = list(reports[path])
        current = old
        while remaining:
            candidates = [edge for edge in remaining if edge.old == current]
            require(len(candidates) == 1, f"{path}: 旧 SHA-256 または新旧の連鎖が不一致")
            edge, = candidates
            remaining.remove(edge)
            current = edge.new
        require(current == end, f"{path}: 最終 SHA-256 または大きさが不一致")
        for edge in reports[path]:
            independent = approved.get((path, edge.unit))
            require(independent is not None, f"{path}: 未承認差（{edge.unit}）")
            require((edge.key, edge.approval) == (independent.key, independent.approval),
                    f"{path}: 未承認差（比較キーまたは承認元が不一致）")
            require((edge.old, edge.new) == (independent.old, independent.new),
                    f"{path}: 承認済みの版と SHA-256 または大きさが不一致")
    extra_approvals = approved.keys() - {
        (path, edge.unit) for path, edges in reports.items() for edge in edges
    }
    require(not extra_approvals, f"承認済みの変更が一覧にない: {sorted(extra_approvals)!r}")


def key_for(stem):
    return f"golden / {stem.removeprefix(CRATE)} / program / null"


def blob(commit, path):
    return git("show", f"{commit}:{path}")


def names(data):
    return {path for path in data.decode("utf-8").split("\0") if path.endswith(SUFFIXES)}


def actual_changes():
    old = names(git("ls-tree", "-r", "-z", "--name-only", B_STAGE))
    touched = names(git("diff", "--no-renames", "--name-only", "-z", B_STAGE, "--"))
    untracked = names(git("ls-files", "--others", "--exclude-standard", "-z"))
    actual = {}
    for path in sorted(touched | untracked):
        before = fingerprint(blob(B_STAGE, path)) if path in old else None
        file = ROOT / path
        require(not file.is_symlink(), f"{path}: 期待は通常ファイルでなければならない")
        after = fingerprint(file.read_bytes()) if file.exists() else None
        if before != after:
            actual[path] = before, after
    return actual


def diagnostic_judgment(data, prose):
    records = [json.loads(line) for line in data.splitlines()]
    for record in records:
        if prose == "message":
            del record["message"]
        else:
            for help_item in record["helps"]:
                del help_item["message"]
    return records


def check_approved_diagnostic(path, old, new, old_exit, new_exit, prose):
    require(diagnostic_judgment(old, prose) == diagnostic_judgment(new, prose),
            f"{path}: 未承認差（承認された文面以外の欄が変化）")
    require(old_exit == new_exit, f"{path}: 未承認差（終了状態が変化）")


def approved_edges():
    # 結果表を承認元にしない。決定・群レビューに対応する取り込み済みの版から両側を読む。
    packages = TESTDATA + "packages/"
    warnings = TESTDATA + "warnings/"
    config = [packages + name + ".diag.json" for name in
              ("config-declaration", "dependency-config-declaration")]
    bases = [warnings + name + suffix for name in
             ("w0406-path-bases", "w0406-path-bases-denied")
             for suffix in (".diag.json", ".text.stderr")]
    groups = (
        ("r70.02", "2c46dac097c6ad5b54a41a0c7e251bc2ee218d9f", config,
         "[S33](../signatures.md#診断) と [2026-11-27 の設計者の決定](../detail.md#5-設計者の判断)"),
        ("r70.23", "200e1cc11cd539434a77b0fa44273bf46e2ed3a8", bases,
         "[R70.23](../units.md#群-d--固定する起点と実行前の確認)・[S33](../signatures.md#診断)・D53/DET-R18"),
        ("r70.d-fix", "eb87d2fba1050bf596af132f10a1cfb4b0e46d2f", bases,
         "[RV-R70.D](../../reviews/RV-R70.D.md) の I2 と 2026-11-28 の処置依頼"),
    )
    approved = {}
    for unit, commit, paths, approval in groups:
        git("merge-base", "--is-ancestor", commit, B_WORK)
        for path in paths:
            stem = next(path.removesuffix(suffix) for suffix in SUFFIXES if path.endswith(suffix))
            old, new = blob(commit + "^", path), blob(commit, path)
            if path.endswith(".diag.json"):
                prose = "message" if unit == "r70.02" else "helps"
                check_approved_diagnostic(path, old, new, blob(commit + "^", stem + ".exit"),
                                          blob(commit, stem + ".exit"), prose)
            approved[path, unit] = Edge(unit, key_for(stem), fingerprint(old), fingerprint(new), approval)
    return approved


def fixed_expectations(original, current, actual, read_evidence):
    require(len(current) == len(original), "R60 の固定期待の行数が変化")
    evidence = {}
    updated = set()
    for row, fixed in zip(original, current):
        key = row["key"]
        refs = []
        for ref in row["evidence"]:
            path = ref["path"]
            old = ref["bytes"], ref["sha256"]
            if path not in evidence:
                data = read_evidence(path)
                evidence[path] = fingerprint(data), data if path in actual else None
            observed, data = evidence[path]
            if path not in actual:
                require(old == observed, f"{path}: R60 の証拠の SHA-256 または大きさが不一致")
                refs.append(ref)
                continue
            require(path.endswith(".diag.json") and observed is not None,
                    f"{path}: 未承認差（R60 の証拠の形式または削除）")
            require(actual[path] == (old, observed),
                    f"{path}: R60 の新旧の証拠の SHA-256 または大きさが不一致")
            record = json.loads(data.splitlines()[0])
            primary = record["primary"]
            loc = row["rust"]["location"]
            require(row["rust"]["status"] == "rejected" and record["severity"] == "error"
                    and primary is not None and loc is not None
                    and (record["code"], primary["file"], primary["start"]["offset"], primary["end"]["offset"])
                    == (row["rust"]["code"], loc["source"], loc["start"], loc["end"]),
                    f"{key}: 未承認差（R60 の符号・主位置・判定）")
            updated.add(path)
            refs.append(dict(ref, bytes=observed[0], sha256=observed[1]))
        require(fixed == dict(row, evidence=refs),
                f"{key}: R60 の再固定に判定欄・承認・証拠の不一致")
    return len(original), len(evidence), len(updated)


def read_evidence(path):
    file = ROOT / path
    require(not file.is_symlink(), f"{path}: R60 の証拠は通常ファイルでなければならない")
    return file.read_bytes() if file.exists() else None


class SelfTest(unittest.TestCase):
    path = TESTDATA + "example.diag.json"
    key = key_for(path.removesuffix(".diag.json"))
    old, mid, new = map(fingerprint, (b"old", b"mid", b"new"))
    first = Edge("first", key, old, mid, "決定一")
    second = Edge("second", key, mid, new, "決定二")
    actual = {path: (old, new)}
    approvals = {(path, "first"): first, (path, "second"): second}

    def test_chain_in_either_order(self):
        for edges in ([self.first, self.second], [self.second, self.first]):
            reconcile(self.actual, {self.path: edges}, self.approvals)

    def test_missing(self):
        with self.assertRaisesRegex(ValueError, "一覧漏れ 1 件"):
            reconcile(self.actual, {}, self.approvals)
        with self.assertRaisesRegex(ValueError, "連鎖"):
            reconcile(self.actual, {self.path: [self.second]}, self.approvals)

    def test_extra(self):
        with self.assertRaisesRegex(ValueError, "余分 1 件"):
            reconcile({}, {self.path: [self.first]}, self.approvals)

    def test_sha(self):
        changed = Edge("second", self.key, self.mid, fingerprint(b"bad"), "決定二")
        for actual, message in ((self.actual, "最終 SHA-256"),
                                ({self.path: (self.old, changed.new)}, "承認済みの版と SHA-256")):
            with self.assertRaisesRegex(ValueError, message):
                reconcile(actual, {self.path: [self.first, changed]}, self.approvals)

    def test_unapproved(self):
        for approval in ("", "未確認"):
            changed = Edge("second", self.key, self.mid, self.new, approval)
            for edges in ([self.first, changed], [changed, self.first]):
                with self.assertRaisesRegex(ValueError, "未承認差"):
                    reconcile(self.actual, {self.path: edges}, self.approvals)
        for old, new in ((None, self.new), (self.old, None)):
            edge = Edge("unapproved", self.key, old, new, "決定を名乗った文")
            with self.assertRaisesRegex(ValueError, "未承認差"):
                reconcile({self.path: (old, new)}, {self.path: [edge]}, {})

    def test_table_null_and_inherited_approval(self):
        header = "| " + " | ".join(TABLE) + " |\n"
        addition = f"| `{self.key}` | `{self.path}` | A | null | null | 3 | {self.new[1]} | 拒否 | 決定 |\n"
        removal = f"| `{self.key}` | `{self.path}` | D | 3 | {self.new[1]} | null | null | なし | 同上 |\n"
        self.assertEqual(list(report_edges(header + addition + removal, "sample")), [
            (self.path, Edge("sample", self.key, None, self.new, "決定")),
            (self.path, Edge("sample", self.key, self.new, None, "決定")),
        ])

    def test_approved_diagnostic_keeps_judgment_and_exit(self):
        before = dict(code="E0912", message="old", helps=[dict(message="old", kind="hint")])
        for prose, after in (("message", dict(before, message="new")),
                             ("helps", dict(before, helps=[dict(message="new", kind="hint")]))):
            def check(new, exit_code=b"2\n"):
                check_approved_diagnostic(self.path, json.dumps(before).encode(),
                                          json.dumps(new).encode(), b"2\n", exit_code, prose)

            with self.subTest(prose=prose):
                check(after)
                with self.assertRaisesRegex(ValueError, "文面以外の欄"):
                    check(dict(after, code="E0931"))
                with self.assertRaisesRegex(ValueError, "終了状態"):
                    check(after, b"0\n")

    def test_fixed_expectations_keeps_judgment_and_checks_all_evidence(self):
        file = "package.bnt"
        mode = self.path.removesuffix(".diag.json") + ".mode"
        primary = dict(file=file, start=dict(offset=18), end=dict(offset=41))
        before = dict(code="E0912", severity="error", primary=primary, message="old")
        after = dict(before, message="new")

        def reference(path, data):
            size, digest = fingerprint(data)
            return dict(path=path, bytes=size, sha256=digest)

        def rows(record):
            return [dict(
                key=self.key,
                rust=dict(status="rejected", code="E0912", location=dict(source=file, start=18, end=41)),
                evidence=[reference(self.path, json.dumps(record).encode()), reference(mode, b"check\n")],
            )]

        def check(record, fixed=None, mode_data=b"check\n"):
            data = json.dumps(record).encode()
            files = {self.path: data, mode: mode_data}
            actual = {self.path: (fingerprint(json.dumps(before).encode()), fingerprint(data))}
            return fixed_expectations(rows(before), rows(record) if fixed is None else fixed,
                                      actual, files.get)

        self.assertEqual(check(after), (1, 2, 1))
        for field, value in (("code", "E0931"), ("primary", dict(primary, start=dict(offset=19)))):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "符号・主位置・判定"):
                check(dict(after, **{field: value}))
        changed = rows(after)
        changed[0]["rust"]["status"] = "accepted"
        with self.assertRaisesRegex(ValueError, "判定欄・承認・証拠"):
            check(after, fixed=changed)
        with self.assertRaisesRegex(ValueError, r"\.mode: R60 の証拠"):
            check(after, mode_data=b"run\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="自己検査だけを走らせる")
    args = parser.parse_args()
    ast.parse(Path(__file__).read_text(encoding="utf-8"))
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(SelfTest)
    require(unittest.TextTestRunner(verbosity=1).run(suite).wasSuccessful(), "自己検査に失敗")
    if args.self_test:
        return
    git("merge-base", "--is-ancestor", B_STAGE, B_WORK)
    git("merge-base", "--is-ancestor", B_WORK, "HEAD")
    reports = defaultdict(list)
    for file in sorted(HERE.parent.glob("r70.*/results.md")):
        for path, edge in report_edges(file.read_text(encoding="utf-8"), file.parent.name):
            reports[path].append(edge)
    actual = actual_changes()
    reconcile(actual, reports, approved_edges())
    original = blob(B_STAGE, BASE.relative_to(ROOT).as_posix())
    require(hashlib.sha256(original).hexdigest() == R60_SHA, "R60 の旧固定期待の SHA-256 が不一致")
    rows, evidence, updated = fixed_expectations(json.loads(original), json.loads(BASE.read_bytes()),
                                                actual, read_evidence)
    print(f"R60 の固定期待 {rows} 行、全証拠 {evidence} ファイル、再固定した証拠 {updated} 件。")
    for suffix in SUFFIXES:
        count = Counter(operation(*pair) for path, pair in actual.items() if path.endswith(suffix))
        print(f"{suffix}: 追加 {count['A']}、変更 {count['M']}、削除 {count['D']}")
    print(f"{len(actual)} ファイル、結果表 {sum(map(len, reports.values()))} 行。"
          "一覧漏れ・余分・指紋不一致・未承認差は 0 件。")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, IndexError, OSError, TypeError, ValueError, SyntaxError, subprocess.SubprocessError) as error:
        detail = error.stderr.decode("utf-8", errors="replace").strip() if getattr(error, "stderr", None) else error
        print(f"照合失敗。{detail}", file=sys.stderr)
        sys.exit(1)
