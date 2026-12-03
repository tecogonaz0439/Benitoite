#!/usr/bin/env python3
"""Verify within-line phrase diffs against an explicit allowlist of expected edits.

Addresses RV-D10-G.03 Info 1: inspects the exact character-level diffs inside
each modified line (not just file/line position) and rejects any edit outside
the explicitly named phrase changes.
"""

from __future__ import annotations

import argparse
import difflib
import re
import sys
from pathlib import Path
from typing import Dict, List, Tuple

# Expected exact phrase replacements per (file, line_no):
# list of (old_phrase, new_phrase) replacements that must transform `old` into
# `new` exactly (proving zero characters outside the named phrases changed),
# plus the human-readable rationale for G04.md.
G04_EXPECTED: Dict[Tuple[str, int], Tuple[List[Tuple[str, str]], str]] = {
    ("docs/design/07-quality/07-03-compiler-testing.md", 40): (
        [('"Ownership boundaries" section', '"Ownership boundaries" ("持ち主の境界") section')],
        "設計者の決定 1（第 5 節 1/8: `07-03` L40 案 3）",
    ),
    ("docs/design/07-quality/07-03-compiler-testing.md", 171): (
        [('"Checks" section', '"Checks" ("検査") section')],
        "設計者の決定 1（第 5 節 2/8: `07-03` L171 案 3）",
    ),
    ("docs/design/07-quality/07-03-compiler-testing.md", 299): (
        [('"Check assignment" section', '"Check assignment" ("検査の割り当て") section')],
        "設計者の決定 1（第 5 節 3/8: `07-03` L299 案 3）",
    ),
    ("docs/design/07-quality/07-03-compiler-testing.md", 510): (
        [('"Reusing previous results" section', '"Reusing previous results" ("前回の結果の再利用") section')],
        "設計者の決定 1（第 5 節 4/8: `07-03` L510 案 3）",
    ),
    ("docs/design/07-quality/07-03-compiler-testing.md", 551): (
        [('"Implementation conventions" table', '"Implementation conventions" ("実装の規約") table')],
        "設計者の決定 1（第 5 節 5/8: `07-03` L551 案 3）",
    ),
    ("docs/design/07-quality/07-03-compiler-testing.md", 565): (
        [('"Implementation conventions" section', '"Implementation conventions" ("実装の規約") section')],
        "設計者の決定 1（第 5 節 6/8: `07-03` L565 案 3）",
    ),
    ("docs/design/07-quality/07-04-formal-semantics.md", 685): (
        [('"Structure" section', '"Structure" ("構成") section')],
        "設計者の決定 1（第 5 節 7/8: `07-04` L685 案 3）",
    ),
    ("docs/design/07-quality/07-04-formal-semantics.md", 1092): (
        [('[formal/README.md "Checks"]', '[formal/README.md "Checks" ("検査")]')],
        "設計者の決定 1（第 5 節 8/8: `07-04` L1092 案 3）",
    ),
    ("docs/design/02-impl/02-04-resolver.md", 151): (
        [('"Modules, imports, and visibility"', '"Modules"')],
        "設計者の決定 2（第 2 節 原文由来 1/2: `02-04` EN L151 案 A、01-12 L645 `#### Modules` へ統一）",
    ),
    ("docs/ja/design/02-impl/02-04-resolver.md", 153): (
        [("「モジュールと import、公開」", "「モジュール」")],
        "設計者の決定 2（第 2 節 原文由来 1/2: `02-04` JA L153 案 A、01-12 L647 `#### モジュール` へ統一）",
    ),
    ("docs/design/02-impl/02-05-typechecker.md", 474): (
        [('("Kinds of types" below).', '(the description of kinds of types under "Representation of types and effects" below).')],
        "設計者の決定 2（第 2 節 原文由来 2/2: `02-05` EN L474 案 A、引用符を外し段落参照へ変更）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 476): (
        [("（後述の「型の形」）。", "（後述の「型とエフェクトの表現」の型の形の説明）。")],
        "設計者の決定 2（第 2 節 原文由来 2/2: `02-05` JA L476 案 A、引用符を外し段落参照へ変更）",
    ),
    ("docs/ja/design/01-spec/01-12-core-calculus.md", 4140): (
        [("append[U](acc,y)", "`append[U](acc,y)`")],
        "設計者の決定 3（第 7 節: `01-12` JA L4140 案 A、`append[U](acc,y)` をコード書体化）",
    ),
    ("docs/design/07-quality/07-04-formal-semantics.md", 823): (
        [("non-pure kinds", "impure kinds")],
        "RV-D10-G.03 申し送り 1（情報 4: `07-04` EN L823 `non-pure`→`impure`）",
    ),
    ("docs/design/07-quality/07-04-formal-semantics.md", 937): (
        [("indirect or non-pure heads", "indirect or impure heads")],
        "RV-D10-G.03 申し送り 1（情報 4: `07-04` EN L937 `non-pure`→`impure`）",
    ),
    ("docs/ja/design/01-spec/01-12-core-calculus.md", 604): (
        [("値を書式化する頭", "値を書式化（formatting）する頭"), ("`String`にも書式化（formatting）の頭", "`String`にも書式化の頭")],
        "RV-D10-G.03 申し送り 2（情報 5: `01-12` JA L604 `（formatting）` を原文の語の位置へ戻す）",
    ),
    ("docs/ja/design/01-spec/01-02-syntax.md", 687): (
        [("複数のパターン（選択肢、alternative）", "複数のパターン（選択肢（alternative））")],
        "RV-D10-G.03 申し送り 2（情報 5: `01-02` JA L687 `（選択肢、alternative）`→`（選択肢（alternative））`）",
    ),
}

G05_EXPECTED: Dict[Tuple[str, int], Tuple[List[Tuple[str, str]], str]] = {
    ("docs/ja/design/01-spec/01-05-data-types.md", 210): (
        [("パターン（選択肢、alternative）は", "パターン（選択肢（alternative））は")],
        "RV-D10-G.04 情報 2（`01-05` JA L210 `（選択肢、alternative）`→`（選択肢（alternative））`）",
    ),
    ("docs/ja/design/01-spec/01-12-core-calculus.md", 604): (
        [("`String`にも書式化の頭", "`String`にも書式化（formatting）の頭")],
        "RV-D10-G.04 軽 1（`01-12` JA L604 二つ目の「書式化」へ `（formatting）` を復元）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 825): (
        [("効果、非純粋な種類", "効果、非純粋（impure）な種類")],
        "RV-D10-G.04 中 1（`07-04` JA L825 `非純粋`→`非純粋（impure）`）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 939): (
        [("間接・非純粋な頭", "間接・非純粋（impure）な頭")],
        "RV-D10-G.04 中 1（`07-04` JA L939 `非純粋`→`非純粋（impure）`）",
    ),
    ("docs/ja/design/08-appendix/08-02-prior-art.md", 53): (
        [("非純粋・正格の実用路線", "非純粋（impure）・正格の実用路線")],
        "RV-D10-G.04 中 1（`08-02` JA L53 `非純粋`→`非純粋（impure）`）",
    ),
    ("docs/ja/design/08-appendix/08-02-prior-art.md", 72): (
        [("非純粋 FP＋ホスト stdlib＋スクリプト", "非純粋（impure） FP＋ホスト stdlib＋スクリプト")],
        "RV-D10-G.04 中 1（`08-02` JA L72 `非純粋`→`非純粋（impure）`）",
    ),
}

BATCH_CONFIGS: Dict[str, Tuple[Dict[Tuple[str, int], Tuple[List[Tuple[str, str]], str]], bool]] = {
    "g04": (G04_EXPECTED, True),
    "g05": (G05_EXPECTED, False),
}

BLOB_LINE_RE = re.compile(
    r"^> この文書は、\[英語版\]\(\.\./\.\./\.\./design/[^)]+\)（`docs/design/[^`]+`）の日本語の訳である。"
    r"訳の元: 英語版 `docs/design/[^`]+`（blob `[0-9a-f]{40}`）。英語版を正とし、食い違うときは英語版に従う。$"
)


def extract_diffs(old: str, new: str) -> List[Tuple[str, str]]:
    sm = difflib.SequenceMatcher(None, old, new, autojunk=False)
    out: List[Tuple[str, str]] = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag != "equal":
            out.append((old[i1:i2], new[j1:j2]))
    return out


def is_blob_only_diff(old: str, new: str) -> bool:
    if not (BLOB_LINE_RE.match(old) and BLOB_LINE_RE.match(new)):
        return False
    o_stripped = re.sub(r"blob `[0-9a-f]{40}`", "blob `<SHA>`", old)
    n_stripped = re.sub(r"blob `[0-9a-f]{40}`", "blob `<SHA>`", new)
    return o_stripped == n_stripped and old != new


def parse_patch(patch_path: Path) -> List[Tuple[str, int, str, str]]:
    lines = patch_path.read_text(encoding="utf-8").splitlines()
    entries: List[Tuple[str, int, str, str]] = []
    cur_file = None
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("+++ b/"):
            cur_file = line[6:]
        elif line.startswith("@@ "):
            m = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line)
            assert m is not None
            old_cnt = int(m.group(2)) if m.group(2) else 1
            new_start = int(m.group(3))
            new_cnt = int(m.group(4)) if m.group(4) else 1
            assert old_cnt == new_cnt, f"Line count changed in {cur_file} at L{new_start}"
            olds, news = [], []
            j = i + 1
            while j < len(lines) and not lines[j].startswith(("diff ", "@@ ")):
                if lines[j].startswith("-"):
                    olds.append(lines[j][1:])
                elif lines[j].startswith("+"):
                    news.append(lines[j][1:])
                j += 1
            assert len(olds) == len(news) == old_cnt and cur_file is not None
            for k in range(old_cnt):
                entries.append((cur_file, new_start + k, olds[k], news[k]))
            i = j - 1
        i += 1
    return entries


def verify_entry(
    fpath: str, lno: int, old: str, new: str, batch: str = "g04"
) -> Tuple[bool, str, List[Tuple[str, str]]]:
    diffs = extract_diffs(old, new)
    expected_map, allow_blob_l3 = BATCH_CONFIGS[batch]
    key = (fpath, lno)
    if allow_blob_l3 and fpath.startswith("docs/ja/design/") and lno == 3:
        if is_blob_only_diff(old, new):
            return True, "英語版修正後の `訳の元` blob SHA-1 更新", diffs
        return False, "L3 changed text outside 40-char blob SHA-1", diffs
    if key not in expected_map:
        return False, f"Unexpected modified line: {fpath} L{lno}", diffs
    expected_replacements, reason = expected_map[key]
    transformed = old
    for old_p, new_p in expected_replacements:
        if transformed.count(old_p) != 1:
            return False, f"Expected unique phrase {old_p!r} not found uniquely on {fpath} L{lno}", diffs
        transformed = transformed.replace(old_p, new_p, 1)
    if transformed == new and old != new:
        return True, reason, diffs
    return False, f"Extra or mismatched edit on {fpath} L{lno}: extracted_diffs={diffs}", diffs


def run_self_test() -> int:
    # G04 Positive: exact phrase replacement
    ok1, _, _ = verify_entry(
        "docs/design/07-quality/07-04-formal-semantics.md",
        823,
        "effects, non-pure kinds, and constraints.",
        "effects, impure kinds, and constraints.",
        batch="g04",
    )
    # G04 Positive: blob-only L3 change
    ok2, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        3,
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
        batch="g04",
    )
    # G04 Negative: extra edit on allowed line must FAIL
    ok3, _, _ = verify_entry(
        "docs/design/07-quality/07-04-formal-semantics.md",
        823,
        "effects, non-pure kinds, and constraints.",
        "effects, impure kinds, and extra constraints.",
        batch="g04",
    )
    # G04 Negative: L3 change outside blob must FAIL
    ok4, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        3,
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
        batch="g04",
    )
    # G04 Negative: unexpected line must FAIL
    ok5, _, _ = verify_entry(
        "docs/design/07-quality/07-04-formal-semantics.md",
        100,
        "foo",
        "bar",
        batch="g04",
    )
    # G05 Positive: exact phrase replacement
    ok6, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        825,
        "効果、非純粋な種類、操作や型クラスの制約",
        "効果、非純粋（impure）な種類、操作や型クラスの制約",
        batch="g05",
    )
    # G05 Negative: extra edit on allowed line must FAIL
    ok7, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        825,
        "効果、非純粋な種類、操作や型クラスの制約",
        "効果、非純粋（impure）な種類、余分な制約",
        batch="g05",
    )
    # G05 Negative: L3 blob edit must FAIL (no EN files changed in G05)
    ok8, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        3,
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
        batch="g05",
    )
    checks = [
        (ok1, True),
        (ok2, True),
        (ok3, False),
        (ok4, False),
        (ok5, False),
        (ok6, True),
        (ok7, False),
        (ok8, False),
    ]
    passed = sum(1 for got, exp in checks if got == exp)
    if passed != len(checks):
        print(f"FAIL self-test: {checks}", file=sys.stderr)
        return 1
    print(f"SELF_TEST: OK ({passed}/{len(checks)} cases passed)")
    return 0


def escape_cell(text: str) -> str:
    return text.replace("|", r"\|")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--batch", choices=sorted(BATCH_CONFIGS.keys()), default="g04")
    ap.add_argument("--patch", type=Path)
    ap.add_argument("--emit-table", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return run_self_test()

    assert args.patch is not None
    entries = parse_patch(args.patch)
    rows = []
    errors = []
    seen_keys = set()
    for fpath, lno, old, new in entries:
        ok, reason, diffs = verify_entry(fpath, lno, old, new, batch=args.batch)
        actual = Path(fpath).read_text(encoding="utf-8").splitlines()[lno - 1]
        if actual != new:
            errors.append(f"Working-tree mismatch: {fpath} L{lno}")
        if not ok:
            errors.append(reason)
        seen_keys.add((fpath, lno))
        rows.append((fpath, lno, old, new, reason, diffs))

    expected_map, _ = BATCH_CONFIGS[args.batch]
    missing = sorted(set(expected_map.keys()) - seen_keys)
    for fpath, lno in missing:
        errors.append(f"Expected modified line missing from patch: {fpath} L{lno}")

    if errors:
        for e in errors:
            print("ERROR:", e, file=sys.stderr)
        return 1

    if args.emit_table:
        print("| ファイルと行 | 直す前の行の全文 | 直した後の行の全文 | 根拠 |")
        print("|---|---|---|---|")
        for fpath, lno, old, new, reason, _ in rows:
            print(f"| `{fpath}` L{lno} | {escape_cell(old)} | {escape_cell(new)} | {reason} |")
    else:
        print(f"PHRASE_DIFF_OK: {len(rows)} lines verified, 0 unexpected edits")
        for fpath, lno, _, _, reason, diffs in rows:
            print(f"  {fpath} L{lno}: {diffs} | {reason}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
