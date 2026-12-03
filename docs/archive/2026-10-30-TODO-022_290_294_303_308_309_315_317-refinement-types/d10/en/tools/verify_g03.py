#!/usr/bin/env python3
"""Verify D10-G.03 diffs and emit the full-line Markdown table for G03.md."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import List, Tuple

SEC2_QUOTES = {
    ("docs/design/00-overview/00-02-architecture.md", 62): "第 2 節 節名引用（00-02 EN L62: 02-01 の `Checking and execution paths` へ統一）",
    ("docs/design/02-impl/02-04-resolver.md", 142): "第 2 節 節名引用（02-04 EN L142: 03-10 の `Matching` へ統一）",
    ("docs/design/02-impl/02-06-ir-and-lowering.md", 100): "第 2 節 節名引用（02-06 EN L100: 01-12 の `Desugaring from the surface language` へ統一）",
}

SEC2_TERMS = {
    ("docs/design/01-spec/01-12-core-calculus.md", 3709): "第 2 節 語の揺れ（01-12 EN L3709: `public-boundary`→`visibility-boundary`）",
    ("docs/design/01-spec/01-12-core-calculus.md", 3977): "第 2 節 語の揺れ（01-12 EN L3977: `public boundaries`→`visibility boundaries`）",
    ("docs/design/02-impl/02-05-typechecker.md", 906): "第 2 節 語の揺れ（02-05 EN L906: `public-boundary`→`visibility-boundary`）",
    ("docs/design/07-quality/07-03-compiler-testing.md", 173): "第 2 節 語の揺れ（07-03 EN L173: `constructor-tester`→`constructor-predicate`）",
    ("docs/design/01-spec/01-06-type-system.md", 226): "第 2 節 語の揺れ（01-06 EN L226: `Hindley-Milner`→`Hindley–Milner`〔U+2013〕）",
    ("docs/design/01-spec/01-12-core-calculus.md", 1838): "第 2 節 語の揺れ（01-12 EN L1838: `typed arm`→`kinded arm`）",
    ("docs/design/02-impl/02-05-typechecker.md", 190): "第 2 節 語の揺れ（02-05 EN L190: `typed integer slots`→`kinded integer slots`）",
}

SEC6_ITEMS = {
    ("docs/design/06-tooling/06-06-agent-skills.md", 37): "第 6 節（06-06 EN L37: `stripping Japanese annotations`→`stripping annotations`）",
    ("docs/ja/design/06-tooling/06-06-agent-skills.md", 39): "第 6 節（06-06 JA L39: `日本語の注釈`→`注釈`）",
}

SEC3_PIPE_LINES = {
    "docs/ja/design/README.md": {41},
    "docs/ja/design/01-spec/01-02-syntax.md": {206, 375, 653},
    "docs/ja/design/01-spec/01-09-errors.md": {79},
    "docs/ja/design/01-spec/01-12-core-calculus.md": {
        425, 440, 536, 566, 572, 596, 597, 615, 853, 931, 1173, 1187, 1234,
        1264, 1268, 1270, 1563, 2209, 2901, 2921, 3088, 3102, 3112, 3402,
        3428, 3430, 3827,
    },
    "docs/ja/design/02-impl/02-02-source-and-spans.md": {129, 146},
    "docs/ja/design/02-impl/02-03-frontend.md": {158, 284, 290, 303, 343},
    "docs/ja/design/02-impl/02-04-resolver.md": {125, 131, 268},
    "docs/ja/design/02-impl/02-05-typechecker.md": {
        78, 108, 124, 277, 297, 424, 442, 464, 648, 722, 817, 850, 1022, 1032, 1098,
    },
    "docs/ja/design/02-impl/02-06-ir-and-lowering.md": {92, 104, 129, 135},
    "docs/ja/design/03-interop/03-06-stdlib.md": {35},
}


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
            assert old_cnt == new_cnt, f"Line count changed in {cur_file} at {new_start}"
            olds, news = [], []
            j = i + 1
            while j < len(lines) and not lines[j].startswith(("diff ", "@@ ")):
                if lines[j].startswith("-"):
                    olds.append(lines[j][1:])
                elif lines[j].startswith("+"):
                    news.append(lines[j][1:])
                j += 1
            assert len(olds) == len(news) == old_cnt
            assert cur_file is not None
            for k in range(old_cnt):
                entries.append((cur_file, new_start + k, olds[k], news[k]))
            i = j - 1
        i += 1
    return entries


def classify(fpath: str, lno: int) -> str:
    key = (fpath, lno)
    if key in SEC2_QUOTES:
        return SEC2_QUOTES[key]
    if key in SEC2_TERMS:
        return SEC2_TERMS[key]
    if key in SEC6_ITEMS:
        return SEC6_ITEMS[key]
    if fpath.startswith("docs/ja/design/") and lno == 3:
        return "手順 6（英語版修正後の `訳の元` blob SHA-1 更新）"
    if lno in SEC3_PIPE_LINES.get(fpath, set()):
        return "第 3 節 日本語版の注記（構文の「パイプ」へ `（pipe）` 追加）"
    if fpath == "docs/ja/design/02-impl/02-05-typechecker.md":
        return "第 3 節 日本語版の注記（節名引用内の英語注記除去）"
    raise ValueError(f"Unclassified modified line: {fpath} L{lno}")


def escape_cell(text: str) -> str:
    return text.replace("|", r"\|")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--patch", required=True, type=Path)
    ap.add_argument("--emit-table", action="store_true")
    args = ap.parse_args()

    entries = parse_patch(args.patch)
    rows = []
    for fpath, lno, old, new in entries:
        reason = classify(fpath, lno)
        # Verify working tree matches `new` verbatim
        actual = Path(fpath).read_text(encoding="utf-8").splitlines()[lno - 1]
        if actual != new:
            print(f"MISMATCH in working tree: {fpath} L{lno}", file=sys.stderr)
            return 1
        rows.append((fpath, lno, old, new, reason))

    if args.emit_table:
        print("| ファイルと行 | 直す前の行の全文 | 直した後の行の全文 | 根拠の一覧の項目 |")
        print("|---|---|---|---|")
        for fpath, lno, old, new, reason in rows:
            print(f"| `{fpath}` L{lno} | {escape_cell(old)} | {escape_cell(new)} | {reason} |")
    else:
        print(f"VERIFIED: {len(rows)} modified lines, 0 unclassified, 0 working-tree mismatches")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
