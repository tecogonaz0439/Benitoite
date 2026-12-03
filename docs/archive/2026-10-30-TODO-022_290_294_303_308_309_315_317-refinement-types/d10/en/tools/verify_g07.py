#!/usr/bin/env python3
"""Verify within-line phrase diffs for D10-G.07 (RV-D10-gemini-merge 軽1・軽2).

Checks:
  1. Every modified line in the patch is either one of the 3 named body edits
     or an L3 `訳の元` 40-char blob SHA-1 update for 02-05 or 02-09.
  2. Applying ONLY the named (old_phrase, new_phrase) replacements transforms
     `old` into `new` byte-for-byte.
  3. For the modified Japanese body line (02-09 L86), stripping bilingual
     annotations from `old` and `new` yields the exact same Japanese prose.
"""

from __future__ import annotations

import argparse
import difflib
import re
import sys
from pathlib import Path
from typing import Dict, List, Set, Tuple

G07_EN_MODIFIED_CHAPTERS: Set[str] = {
    "02-impl/02-05-typechecker.md",
    "02-impl/02-09-runtime.md",
}

G07_EXPECTED: Dict[Tuple[str, int], Tuple[List[Tuple[str, str]], str]] = {
    ("docs/design/02-impl/02-05-typechecker.md", 716): (
        [
            (
                "The continuation value context, refinement obligations",
                "The value context for the rest of the block, refinement obligations",
            ),
        ],
        "RV-D10-gemini-merge 軽1（用語集の `continuation`〔継続〕との誤読を避け、`The value context for the rest of the block` へ修正）",
    ),
    ("docs/design/02-impl/02-09-runtime.md", 84): (
        [
            (
                "and combines them with the entry’s `root`.",
                "and combines them with the entry’s `root` to fix the path bases.",
            ),
        ],
        "RV-D10-gemini-merge 軽2（日本語版 L86「起点を固定する」に対応する `to fix the path bases` を補完）",
    ),
    ("docs/ja/design/02-impl/02-09-runtime.md", 86): (
        [
            (
                "入口の `root` と合わせて起点を固定する。",
                "入口の `root` と合わせて起点（path base）を固定する。",
            ),
        ],
        "RV-D10-gemini-merge 軽2（英語版 L84 への `path bases` 補完に伴い、用語集どおり `起点（path base）` の注記を復元）",
    ),
}

BLOB_LINE_RE = re.compile(
    r"^> この文書は、\[英語版\]\(\.\./\.\./\.\./design/[^)]+\)（`docs/design/[^`]+`）の日本語の訳である。"
    r"訳の元: 英語版 `docs/design/[^`]+`（blob `[0-9a-f]{40}`）。英語版を正とし、食い違うときは英語版に従う。$"
)

ASCII_ANN_RE = re.compile(r"（[A-Za-z][A-Za-z0-9 _\-/]*）")
LEADING_ANN_RE = re.compile(r"（([A-Za-z][A-Za-z0-9 _\-/]*)[。、]")


def strip_ja_annotations(line: str) -> str:
    prev = None
    cur = line
    while cur != prev:
        prev = cur
        cur = ASCII_ANN_RE.sub("", cur)
        cur = LEADING_ANN_RE.sub("（", cur)
    return cur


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


def verify_entry(fpath: str, lno: int, old: str, new: str) -> Tuple[bool, str, List[Tuple[str, str]]]:
    diffs = extract_diffs(old, new)
    key = (fpath, lno)
    if fpath.startswith("docs/ja/design/") and lno == 3:
        rel_ch = fpath[len("docs/ja/design/"):]
        if rel_ch not in G07_EN_MODIFIED_CHAPTERS:
            return False, f"Unexpected L3 blob update on unmodified EN chapter: {fpath}", diffs
        if is_blob_only_diff(old, new):
            return True, "英語版修正後の `訳の元` blob SHA-1 更新", diffs
        return False, "L3 changed text outside 40-char blob SHA-1", diffs
    if key not in G07_EXPECTED:
        return False, f"Unexpected modified line: {fpath} L{lno}", diffs
    expected_replacements, reason = G07_EXPECTED[key]
    transformed = old
    for old_p, new_p in expected_replacements:
        if transformed.count(old_p) != 1:
            return False, f"Expected unique phrase {old_p!r} not found uniquely on {fpath} L{lno}", diffs
        transformed = transformed.replace(old_p, new_p, 1)
    if transformed != new or old == new:
        return False, f"Extra or mismatched edit on {fpath} L{lno}: extracted_diffs={diffs}", diffs
    if fpath.startswith("docs/ja/design/"):
        if strip_ja_annotations(old) != strip_ja_annotations(new):
            return False, f"Japanese prose changed outside annotations on {fpath} L{lno}", diffs
    return True, reason, diffs


def run_self_test() -> int:
    ok1, _, _ = verify_entry(
        "docs/design/02-impl/02-05-typechecker.md",
        716,
        "The continuation value context, refinement obligations originating from this binding.",
        "The value context for the rest of the block, refinement obligations originating from this binding.",
    )
    ok2, _, _ = verify_entry(
        "docs/design/02-impl/02-09-runtime.md",
        84,
        "Startup resolves `cwd`, and combines them with the entry’s `root`. If failed.",
        "Startup resolves `cwd`, and combines them with the entry’s `root` to fix the path bases. If failed.",
    )
    ok3, _, _ = verify_entry(
        "docs/ja/design/02-impl/02-09-runtime.md",
        86,
        "入口の `root` と合わせて起点を固定する。",
        "入口の `root` と合わせて起点（path base）を固定する。",
    )
    ok4, _, _ = verify_entry(
        "docs/ja/design/02-impl/02-05-typechecker.md",
        3,
        "> この文書は、[英語版](../../../design/02-impl/02-05-typechecker.md)（`docs/design/02-impl/02-05-typechecker.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-05-typechecker.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/02-impl/02-05-typechecker.md)（`docs/design/02-impl/02-05-typechecker.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-05-typechecker.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
    )
    ok5, _, _ = verify_entry(
        "docs/design/02-impl/02-05-typechecker.md",
        716,
        "The continuation value context, refinement obligations originating from this binding.",
        "The value context for the rest of the block, refinement obligations from this binding.",
    )
    ok6, _, _ = verify_entry(
        "docs/ja/design/02-impl/02-10-diagnostics.md",
        3,
        "> この文書は、[英語版](../../../design/02-impl/02-10-diagnostics.md)（`docs/design/02-impl/02-10-diagnostics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-10-diagnostics.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/02-impl/02-10-diagnostics.md)（`docs/design/02-impl/02-10-diagnostics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-10-diagnostics.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
    )
    prose_same = (
        strip_ja_annotations("入口の `root` と合わせて起点を固定する。")
        == strip_ja_annotations("入口の `root` と合わせて起点（path base）を定める。")
    )
    ok8, _, _ = verify_entry("docs/design/02-impl/02-09-runtime.md", 10, "a", "b")
    checks = [
        (ok1, True),
        (ok2, True),
        (ok3, True),
        (ok4, True),
        (ok5, False),
        (ok6, False),
        (prose_same, False),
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
        ok, reason, diffs = verify_entry(fpath, lno, old, new)
        actual = Path(fpath).read_text(encoding="utf-8").splitlines()[lno - 1]
        if actual != new:
            errors.append(f"Working-tree mismatch: {fpath} L{lno}")
        if not ok:
            errors.append(reason)
        seen_keys.add((fpath, lno))
        rows.append((fpath, lno, old, new, reason, diffs))

    expected_keys = set(G07_EXPECTED.keys()) | {
        (f"docs/ja/design/{ch}", 3) for ch in G07_EN_MODIFIED_CHAPTERS
    }
    missing = sorted(expected_keys - seen_keys)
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
        print(f"PHRASE_DIFF_OK: {len(rows)} lines verified, 0 unexpected edits, 0 JA prose diffs")
        for fpath, lno, _, _, reason, diffs in rows:
            print(f"  {fpath} L{lno}: {diffs} | {reason}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
