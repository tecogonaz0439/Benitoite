#!/usr/bin/env python3
"""Check English design documents for residual Japanese characters.

Allows only explicitly enumerated exceptions matched by (relative_path, allowed_substring),
independent of line numbers:
  1. External Japanese-document section-name parentheticals of the form
     `"English" ("日本語")` for the 8 decided references in 07-03 and 07-04,
     plus their Japanese URL fragment anchors (`#検査`, `#前回の結果の再利用`).
  2. Existing intentional Japanese strings in 00-04-glossary.md (translation
     conventions and bibliography), 01-01-lexical.md (character literal `'あ'`),
     01-04-types-basic.md (Unicode normalization example), and
     01-12-core-calculus.md (fullwidth `＝` in the three monad-law equations).
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Dict, List, Tuple

JP_RE = re.compile(r"[\u3000-\u303F\u3040-\u309F\u30A0-\u30FF\u4E00-\u9FFF\uFF00-\uFFEF]")

# Allowed external Japanese document section-name parentheticals ("English" ("日本語")).
# Keyed by relative_path -> tuple of exact allowed substrings (line-number independent).
ALLOWED_EXTERNAL_HEADING_PARENS: Dict[str, Tuple[str, ...]] = {
    "docs/design/07-quality/07-03-compiler-testing.md": (
        '"Ownership boundaries" ("持ち主の境界")',
        '"Checks" ("検査")',
        "(../../../formal/README.md#検査)",
        '"Check assignment" ("検査の割り当て")',
        '"Reusing previous results" ("前回の結果の再利用")',
        "(../../../formal/README.md#前回の結果の再利用)",
        '"Implementation conventions" ("実装の規約")',
    ),
    "docs/design/07-quality/07-04-formal-semantics.md": (
        '"Structure" ("構成")',
        '"Checks" ("検査")',
        "(../../../formal/README.md#検査)",
    ),
}

# Pre-existing intentional Japanese strings in English design documents.
# Keyed by relative_path -> tuple of exact allowed substrings (line-number independent).
ALLOWED_PREEXISTING: Dict[str, Tuple[str, ...]] = {
    "docs/design/00-overview/00-04-glossary.md": (
        "`脱糖（desugaring）`",
        "利用者, 設計者, 実行, 検査, 段, 操作, or 公開",
        '"言語処理系"',
        '"処理系"',
        '"言語処理系（処理系）"',
        '"変性"',
        "[変位指定]",
        '"篩型"',
    ),
    "docs/design/01-spec/01-01-lexical.md": (
        "`'あ'`",
    ),
    "docs/design/01-spec/01-04-types-basic.md": (
        'NFC "が" and NFD "か"',
    ),
    "docs/design/01-spec/01-12-core-calculus.md": (
        "let x ⇐ return V in M             ＝  M[V/x]",
        "let x ⇐ M in return x             ＝  M",
        "let y ⇐ (let x ⇐ M in N) in P     ＝  let x ⇐ M in (let y ⇐ N in P)",
    ),
}


def strip_allowed(rel_path: str, line: str) -> Tuple[str, int]:
    """Strip explicitly allowed substrings for rel_path and return (remainder, stripped_count)."""
    rem = line
    count = 0
    for table in (ALLOWED_EXTERNAL_HEADING_PARENS, ALLOWED_PREEXISTING):
        for token in table.get(rel_path, ()):
            if token in rem:
                rem = rem.replace(token, "")
                count += 1
    return rem, count


def check_lines(rel_path: str, lines: List[str]) -> Tuple[List[Tuple[str, int, str]], int]:
    """Return (unexpected_hits, allowed_line_count)."""
    unexpected: List[Tuple[str, int, str]] = []
    allowed_lines = 0
    for idx, line in enumerate(lines, 1):
        if not JP_RE.search(line):
            continue
        rem, stripped = strip_allowed(rel_path, line)
        if JP_RE.search(rem):
            unexpected.append((rel_path, idx, rem))
        elif stripped > 0:
            allowed_lines += 1
    return unexpected, allowed_lines


def run_self_test() -> int:
    cases = [
        # Positive cases (allowed exceptions must produce 0 unexpected hits, including shifted line numbers)
        (
            "pos_external_heading_with_anchor",
            "docs/design/07-quality/07-03-compiler-testing.md",
            171,
            'Output destinations are documented in the "Checks" ("検査") section of [formal/README.md](../../../formal/README.md#検査).',
            0,
        ),
        (
            "pos_shifted_line_number_07_03",
            "docs/design/07-quality/07-03-compiler-testing.md",
            573,
            'Specified in the "Implementation conventions" ("実装の規約") section of `AGENTS.md`.',
            0,
        ),
        (
            "pos_shifted_line_number_00_04",
            "docs/design/00-overview/00-04-glossary.md",
            450,
            'The Japanese term "篩型" also has usage in the Erg Book.',
            0,
        ),
        (
            "pos_shifted_line_number_07_04_link",
            "docs/design/07-quality/07-04-formal-semantics.md",
            1150,
            'Follow [formal/README.md "Checks" ("検査")](../../../formal/README.md#検査).',
            0,
        ),
        (
            "pos_preexisting_char_literal",
            "docs/design/01-spec/01-01-lexical.md",
            246,
            "Examples: `'a'`, `'あ'`.",
            0,
        ),
        # Negative cases (unexpected Japanese must be flagged)
        (
            "neg_unlisted_heading_paren",
            "docs/design/07-quality/07-03-compiler-testing.md",
            171,
            'Documented in the "Checks" ("別の見出し") section of [formal/README.md](../../../formal/README.md#検査).',
            1,
        ),
        (
            "neg_allowed_phrase_in_wrong_file",
            "docs/design/02-impl/02-05-typechecker.md",
            50,
            'Documented in the "Checks" ("検査") section.',
            1,
        ),
        (
            "neg_extra_jp_prose_on_allowed_line",
            "docs/design/07-quality/07-03-compiler-testing.md",
            40,
            'The "Ownership boundaries" ("持ち主の境界") section と余分な日本語.',
            1,
        ),
        (
            "neg_stray_fullwidth_eq_in_01_12",
            "docs/design/01-spec/01-12-core-calculus.md",
            100,
            "Stray fullwidth equals ＝ in prose.",
            1,
        ),
        (
            "neg_fullwidth_punct_in_en",
            "docs/design/08-appendix/08-03-language-surveys.md",
            10,
            "English prose with fullwidth punctuation、here.",
            1,
        ),
    ]

    passed = 0
    for name, rel_path, line_no, text, expected_hits in cases:
        lines = [""] * (line_no - 1) + [text]
        unexpected, _ = check_lines(rel_path, lines)
        if len(unexpected) != expected_hits:
            print(f"FAIL {name}: expected {expected_hits}, got {len(unexpected)} ({unexpected})", file=sys.stderr)
            return 1
        passed += 1
    print(f"SELF_TEST: OK ({passed}/{len(cases)} cases passed)")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--root", type=Path, default=Path("docs/design"))
    args = ap.parse_args()

    if args.self_test:
        return run_self_test()

    files = sorted(args.root.rglob("*.md"))
    all_unexpected: List[Tuple[str, int, str]] = []
    total_allowed_lines = 0
    for fp in files:
        rel = fp.as_posix()
        unexpected, allowed = check_lines(rel, fp.read_text(encoding="utf-8").splitlines())
        all_unexpected.extend(unexpected)
        total_allowed_lines += allowed

    print(
        f"EN_JP_RESIDUE: files={len(files)}, allowed_exception_lines={total_allowed_lines}, "
        f"unexpected_lines={len(all_unexpected)}"
    )
    for rel, lno, rem in all_unexpected:
        print(f"  UNEXPECTED {rel} L{lno}: {rem[:120]}")
    return 0 if not all_unexpected else 1


if __name__ == "__main__":
    raise SystemExit(main())
