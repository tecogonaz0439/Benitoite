#!/usr/bin/env python3
"""Verify within-line phrase diffs for D10-G.06 against an explicit allowlist.

Checks:
  1. Every modified line in the patch is either an expected phrase replacement
     or an L3 `訳の元` 40-char blob SHA-1 update for one of the 9 EN-modified chapters.
  2. Applying ONLY the named (old_phrase, new_phrase) replacements transforms
     `old` into `new` byte-for-byte (zero unintended character changes).
  3. For every modified Japanese body line, stripping bilingual annotations
     from `old` and `new` yields the exact same Japanese prose string.
"""

from __future__ import annotations

import argparse
import difflib
import re
import sys
from pathlib import Path
from typing import Dict, List, Set, Tuple

# Expected EN-modified chapters whose JA L3 `訳の元` blob SHA-1 must be updated.
G06_EN_MODIFIED_CHAPTERS: Set[str] = {
    "00-overview/00-04-glossary.md",
    "01-spec/01-03-names-modules.md",
    "02-impl/02-03-frontend.md",
    "02-impl/02-05-typechecker.md",
    "02-impl/02-09-runtime.md",
    "03-interop/03-06-stdlib.md",
    "06-tooling/06-01-cli.md",
    "06-tooling/06-09-packages.md",
    "07-quality/07-01-security-model.md",
}

# Expected exact phrase replacements per (file, line_no):
# (list of (old_phrase, new_phrase), rationale)
G06_EXPECTED: Dict[Tuple[str, int], Tuple[List[Tuple[str, str]], str]] = {
    # --- English chapters (9 files, 19 lines) ---
    ("docs/design/00-overview/00-04-glossary.md", 176): (
        [("load adjacent settings,", "load an adjacent settings file,")],
        "用語集の語へ統一（`settings` → `settings file`、用語集 00-04 L201）",
    ),
    ("docs/design/01-spec/01-03-names-modules.md", 291): (
        [("read adjacent settings,", "read an adjacent settings file,")],
        "用語集の語へ統一（`settings` → `settings file`、用語集 00-04 L201）",
    ),
    ("docs/design/02-impl/02-03-frontend.md", 274): (
        [("preceding doc comments", "preceding documentation comments")],
        "用語集の語へ統一（`doc comments` → `documentation comments`、用語集 00-04 L227）",
    ),
    ("docs/design/02-impl/02-05-typechecker.md", 714): (
        [("Explicit annotations remain", "Explicit type annotations remain")],
        "用語集の語へ統一（`annotations` → `type annotations`、用語集 00-04 L52）",
    ),
    ("docs/design/02-impl/02-05-typechecker.md", 716): (
        [
            (
                "The continuation context, obligations originating",
                "The continuation value context, refinement obligations originating",
            ),
        ],
        "用語集の語へ統一（`context` → `value context`・`obligations` → `refinement obligations`、用語集 00-04 L323・L324）",
    ),
    ("docs/design/02-impl/02-05-typechecker.md", 976): (
        [("display and suggested remedies,", "display and suggestions,")],
        "用語集の語へ統一（`suggested remedies` → `suggestions`、用語集 00-04 L365）",
    ),
    ("docs/design/02-impl/02-09-runtime.md", 84): (
        [("For a project, it is", "For a project entry, it is")],
        "用語集の語へ統一（`project` → `project entry`、用語集 00-04 L177）",
    ),
    ("docs/design/02-impl/02-09-runtime.md", 86): (
        [("before preflight and VM startup.", "before the preflight report and VM startup.")],
        "用語集の語へ統一（`preflight` → `the preflight report`、用語集 00-04 L178）",
    ),
    ("docs/design/03-interop/03-06-stdlib.md", 842): (
        [
            ("a private helper. The helper takes", "a private helper function. The helper function takes"),
            ("the private built-in `getFront`", "the private built-in function `getFront`"),
        ],
        "用語集の語へ統一（`helper` → `helper function`・`built-in` → `built-in function`、用語集 00-04 L335・L236）",
    ),
    ("docs/design/03-interop/03-06-stdlib.md", 871): (
        [
            ("The helper reads", "The helper function reads"),
            ("the private built-in `getFront`", "the private built-in function `getFront`"),
        ],
        "用語集の語へ統一（`helper` → `helper function`・`built-in` → `built-in function`、用語集 00-04 L335・L236）",
    ),
    ("docs/design/06-tooling/06-01-cli.md", 106): (
        [("for a project and the parent", "for a project entry and the parent")],
        "用語集の語へ統一（`project` → `project entry`、用語集 00-04 L177）",
    ),
    ("docs/design/06-tooling/06-01-cli.md", 107): (
        [
            ("selects a project and loads", "selects a project entry and loads"),
            ("read adjacent settings and rejects", "read an adjacent settings file and rejects"),
        ],
        "用語集の語へ統一（`project` → `project entry`・`settings` → `settings file`、用語集 00-04 L177・L201）",
    ),
    ("docs/design/06-tooling/06-01-cli.md", 115): (
        [("still selects a project.", "still selects a project entry.")],
        "用語集の語へ統一（`project` → `project entry`、用語集 00-04 L177）",
    ),
    ("docs/design/06-tooling/06-01-cli.md", 336): (
        [
            ("A single-file target has", "A single-file entry target has"),
            ("A project target has", "A project entry target has"),
        ],
        "用語集の語へ統一（`single-file` → `single-file entry`・`project` → `project entry`、用語集 00-04 L176・L177）",
    ),
    ("docs/design/06-tooling/06-01-cli.md", 450): (
        [("exits with status 2.", "exits with exit status 2.")],
        "用語集の語へ統一（`status 2` → `exit status 2`、用語集 00-04 L137・同章既存表記に統一）",
    ),
    ("docs/design/06-tooling/06-09-packages.md", 15): (
        [("A project’s `package.bnt` sits", "A project’s settings file `package.bnt` sits")],
        "用語集の語へ統一（`settings file` を補い用語集 00-04 L201・変更前表現に統一）",
    ),
    ("docs/design/06-tooling/06-09-packages.md", 56): (
        [("becomes a refinement of `List`", "becomes a refinement type of `List`")],
        "用語集の語へ統一（`refinement` → `refinement type`、用語集 00-04 L242）",
    ),
    ("docs/design/06-tooling/06-09-packages.md", 68): (
        [("exits with status 2 on a settings error.", "exits with exit status 2 on a settings error.")],
        "用語集の語へ統一（`status 2` → `exit status 2`、用語集 00-04 L137・06-01 既存表記に統一）",
    ),
    ("docs/design/07-quality/07-01-security-model.md", 62): (
        [("fixing paths, and preflight do not", "fixing paths, and preflight reports do not")],
        "用語集の語へ統一（`preflight` → `preflight reports`、用語集 00-04 L178）",
    ),
    # --- Japanese body lines (9 files, 24 lines) ---
    ("docs/ja/design/01-spec/01-02-syntax.md", 1124): (
        [("その名前が範囲変数なら", "その名前が範囲変数（range variable）なら")],
        "proposal 5.1（用語集の術語 `範囲変数` へ `（range variable）` を追加）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 682): (
        [("診断（diagnostic）の主な位置は", "診断の主な位置は")],
        "proposal 5.1（英語版 L680 に `diagnostic` がないため注記を除去、02-04 JA L54 と統一）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 720): (
        [
            ("リストの値の項で篩を開く", "リストの値の項（value term）で篩を開く"),
            ("理由: 型検査と応答器は", "理由: 型検査（type checking）と応答器は"),
            ("照会に対して作る証明書には", "照会に対して作る証明書（certificate）には"),
        ],
        "proposal 5.1（用語集の術語 `値の項`・`型検査`・`証明書` へ注記を追加。EN L718 は `certificate` のため `証明書（certificate）`）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 934): (
        [
            ("その葉一枚の証明書（proof certificate）を作る", "その葉一枚の証明書（certificate）を作る"),
            ("閉じた葉の証明書を作る", "閉じた葉の証明書（proof certificate）を作る"),
        ],
        "proposal 5.1（1 箇所目を EN L932 `a certificate` に揃え、2 箇所目の無注記 `証明書` へ EN `proof certificate` を追加）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 958): (
        [("一問い合わせ（proof query）の最大使用数", "一問い合わせ（query）の最大使用数")],
        "proposal 5 細則 1・1.3（EN L956 `one query` に合わせて `（query）` へ統一）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 970): (
        [
            ("実行した問い合わせ（proof query）は", "実行した問い合わせ（query）は"),
            ("実行済みの問い合わせ（proof query）が", "実行済みの問い合わせ（query）が"),
            ("内部エラー（internal error、終了状態 3）", "内部エラー（internal error。終了状態（exit status） 3）"),
        ],
        "proposal 5 細則 1・2・5.1（EN L968 `queries` に合わせ `（query）`、括弧統合 `。` 化と括弧内の `終了状態（exit status）` 追加）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 978): (
        [
            ("一問い合わせ（proof query）の上限での打ち切り", "一問い合わせ（query）の上限での打ち切り"),
            ("表示と修正案は [診断エンジン]", "表示と修正案（suggestion）は [診断エンジン]"),
        ],
        "proposal 5 細則 1・5.1（EN L976 `per-query` に合わせ `（query）`、EN `suggestions` 統一に伴い `修正案（suggestion）` を追加）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 992): (
        [("| 篩（refinement）の比較で、", "| 篩の比較で、")],
        "proposal 5（用語集に単独見出しのない `篩` の非標準注記を除去、直上 L990 と統一）",
    ),
    ("docs/ja/design/02-impl/02-05-typechecker.md", 993): (
        [("対応するデータ型（data type）の値を", "対応するデータ型の値を")],
        "proposal 5（用語集にない `データ型` の注記を除去、EN L991 は `` `data` type ``）",
    ),
    ("docs/ja/design/02-impl/02-09-runtime.md", 86): (
        [("合わせて起点（path base）を固定する", "合わせて起点を固定する")],
        "proposal 5.1（EN L84 に `path base`／`base` がないため注記を除去）",
    ),
    ("docs/ja/design/02-impl/02-10-diagnostics.md", 73): (
        [("診断（diagnostic）の主な位置には", "診断の主な位置には")],
        "proposal 5.1（EN L71 に `diagnostic` がないため注記を除去、02-04 JA L54 と統一）",
    ),
    ("docs/ja/design/02-impl/02-10-diagnostics.md", 222): (
        [
            ("診断（diagnostic）の修正案は、", "診断（diagnostic）の修正案（suggestion）は、"),
            ("パッケージ（package）由来なら", "パッケージ由来なら"),
        ],
        "proposal 5.1・細則 4（用語集の術語 `修正案（suggestion）` を追加し、語中注記 Check 2c 違反の `パッケージ（package）由来` を解消）",
    ),
    ("docs/ja/design/03-interop/03-06-stdlib.md", 823): (
        [("処理系の不具合として報告する", "処理系の不具合（internal error）として報告する")],
        "proposal 5.1（用語集の術語 `処理系の不具合` へ `（internal error）` を追加）",
    ),
    ("docs/ja/design/06-tooling/06-01-cli.md", 260): (
        [("一問い合わせ（proof query）あたりの上限", "一問い合わせ（query）あたりの上限")],
        "proposal 5 細則 1・1.3（EN L258 `per-query` に合わせて `（query）` へ統一）",
    ),
    ("docs/ja/design/06-tooling/06-01-cli.md", 394): (
        [("一問い合わせ（proof query）あたりの上限", "一問い合わせ（query）あたりの上限")],
        "proposal 5 細則 1・1.3（EN L392 `per-query` に合わせて `（query）` へ統一）",
    ),
    ("docs/ja/design/06-tooling/06-01-cli.md", 395): (
        [("`alias` は依存の別名（dependency alias）で、", "`alias` は依存の別名で、")],
        "proposal 5.1（EN L393 に `dependency alias` がないため注記を除去）",
    ),
    ("docs/ja/design/06-tooling/06-01-cli.md", 400): (
        [("全問い合わせ（proof query）の件数", "全問い合わせ（query）の件数")],
        "proposal 5 細則 1・1.3（EN L398 `all accounted queries` に合わせて `（query）` へ統一）",
    ),
    ("docs/ja/design/06-tooling/06-09-packages.md", 58): (
        [
            ("相対パスには起点を明示して At を使う", "相対パスには起点（path base）を明示して At を使う"),
            ("対応する関数型（function type）の引数名も変える", "対応する関数型の引数名も変える"),
            ("要求される関数型（function type）の引数名が", "要求される関数型の引数名が"),
            ("`value` に型注釈（type annotation）を付けたラムダ（lambda）か、引数名が `value` の補助の関数を渡す", "`value` に型注釈を付けたラムダ（lambda）か、引数名が `value` の補助の関数（helper function）を渡す"),
            ("`Set` などの不変（invariance）の位置では", "`Set` などの不変の位置では"),
            ("引数に型注釈（type annotation）を付けたラムダ（lambda）に置き換える", "引数に型注釈を付けたラムダ（lambda）に置き換える"),
        ],
        "proposal 5・5.1（`起点（path base）`・`補助の関数（helper function）` を追加し、EN L56 に該当語のない `型注釈（type annotation）` 2 箇所と用語集見出し外の `関数型（function type）` 2 箇所・`不変（invariance）` 1 箇所を除去）",
    ),
    ("docs/ja/design/07-quality/07-01-security-model.md", 64): (
        [("隔離はハーネスと OS が担う。", "隔離はハーネス（harness）と OS が担う。")],
        "proposal 5.1（用語集の術語 `ハーネス` へ `（harness）` を追加）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 107): (
        [
            ("応答の証明書（proof certificate）は、", "応答の証明書（certificate）は、"),
            ("証明書（proof certificate）の交換に", "証明書（certificate）の交換に"),
        ],
        "proposal 5.1（EN L105 が `certificate` のため `証明書（certificate）` へ統一）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 537): (
        [("参照できないスロット（継続や `Ctx.extendNone`", "参照できないスロット（継続（continuation）や `Ctx.extendNone`")],
        "proposal 5.1（括弧内の術語 `継続` へ入れ子注記 `（continuation）` を追加）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 539): (
        [
            ("Lean の照会に型検査と同じ判定の手続きで答え、Lean は応答器がその照会に対して作った証明書を再検査する。", "Lean の照会に型検査（type checking）と同じ判定の手続きで答え、Lean は応答器がその照会に対して作った証明書（certificate）を再検査する。"),
            ("葉一枚の証明書を作り、", "葉一枚の証明書（certificate）を作り、"),
        ],
        "proposal 5.1（用語集の術語 `型検査（type checking）` と EN L537 `certificate` に合わせた `証明書（certificate）` 2 箇所を追加）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 895): (
        [("固定の証明書（proof certificate）を使う", "固定の証明書（certificate）を使う")],
        "proposal 5.1（EN L893 が `certificates` のため `証明書（certificate）` へ統一）",
    ),
    ("docs/ja/design/07-quality/07-04-formal-semantics.md", 1118): (
        [("有限な証明書（proof certificate）の再検査", "有限な証明書（certificate）の再検査")],
        "proposal 5.1（EN L1116 が `certificate` のため `証明書（certificate）` へ統一）",
    ),
}

BLOB_LINE_RE = re.compile(
    r"^> この文書は、\[英語版\]\(\.\./\.\./\.\./design/[^)]+\)（`docs/design/[^`]+`）の日本語の訳である。"
    r"訳の元: 英語版 `docs/design/[^`]+`（blob `[0-9a-f]{40}`）。英語版を正とし、食い違うときは英語版に従う。$"
)

# Strip ASCII-only bilingual annotations `（english）` and leading `english。`/`english、` inside parens.
ASCII_ANN_RE = re.compile(r"（[A-Za-z][A-Za-z0-9 _\-/]*）")
LEADING_ANN_RE = re.compile(r"（([A-Za-z][A-Za-z0-9 _\-/]*)[。、]")


def strip_ja_annotations(line: str) -> str:
    """Remove bilingual English annotations to verify underlying Japanese prose is untouched."""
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
        if rel_ch not in G06_EN_MODIFIED_CHAPTERS:
            return False, f"Unexpected L3 blob update on unmodified EN chapter: {fpath}", diffs
        if is_blob_only_diff(old, new):
            return True, "英語版修正後の `訳の元` blob SHA-1 更新", diffs
        return False, "L3 changed text outside 40-char blob SHA-1", diffs
    if key not in G06_EXPECTED:
        return False, f"Unexpected modified line: {fpath} L{lno}", diffs
    expected_replacements, reason = G06_EXPECTED[key]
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
    # 1. Positive: exact EN phrase replacement
    ok1, _, _ = verify_entry(
        "docs/design/02-impl/02-03-frontend.md",
        274,
        "associates preceding doc comments with the method.",
        "associates preceding documentation comments with the method.",
    )
    # 2. Positive: exact JA annotation edit preserving Japanese prose
    ok2, _, _ = verify_entry(
        "docs/ja/design/02-impl/02-05-typechecker.md",
        970,
        "実行した問い合わせ（proof query）は…実行済みの問い合わせ（proof query）が…内部エラー（internal error、終了状態 3）とする。",
        "実行した問い合わせ（query）は…実行済みの問い合わせ（query）が…内部エラー（internal error。終了状態（exit status） 3）とする。",
    )
    # 3. Positive: L3 blob-only update on an EN-modified chapter
    ok3, _, _ = verify_entry(
        "docs/ja/design/00-overview/00-04-glossary.md",
        3,
        "> この文書は、[英語版](../../../design/00-overview/00-04-glossary.md)（`docs/design/00-overview/00-04-glossary.md`）の日本語の訳である。訳の元: 英語版 `docs/design/00-overview/00-04-glossary.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/00-overview/00-04-glossary.md)（`docs/design/00-overview/00-04-glossary.md`）の日本語の訳である。訳の元: 英語版 `docs/design/00-overview/00-04-glossary.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
    )
    # 4. Negative: extra edit on allowed EN line must FAIL
    ok4, _, _ = verify_entry(
        "docs/design/02-impl/02-03-frontend.md",
        274,
        "associates preceding doc comments with the method.",
        "associates preceding documentation comments with all methods.",
    )
    # 5. Negative: L3 blob update on a chapter whose EN was NOT modified must FAIL
    ok5, _, _ = verify_entry(
        "docs/ja/design/07-quality/07-04-formal-semantics.md",
        3,
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`）。英語版を正とし、食い違うときは英語版に従う。",
        "> この文書は、[英語版](../../../design/07-quality/07-04-formal-semantics.md)（`docs/design/07-quality/07-04-formal-semantics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/07-quality/07-04-formal-semantics.md`（blob `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`）。英語版を正とし、食い違うときは英語版に従う。",
    )
    # 6. Negative: JA prose change detected by strip_ja_annotations
    prose_same = (
        strip_ja_annotations("隔離はハーネスと OS が担う。")
        == strip_ja_annotations("隔離はハーネス（harness）と OS が担当する。")
    )
    # 7. Negative: unexpected line must FAIL
    ok7, _, _ = verify_entry(
        "docs/design/07-quality/07-04-formal-semantics.md",
        100,
        "foo",
        "bar",
    )
    checks = [
        (ok1, True),
        (ok2, True),
        (ok3, True),
        (ok4, False),
        (ok5, False),
        (prose_same, False),
        (ok7, False),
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

    expected_keys = set(G06_EXPECTED.keys()) | {
        (f"docs/ja/design/{ch}", 3) for ch in G06_EN_MODIFIED_CHAPTERS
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
