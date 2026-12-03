#!/usr/bin/env python3
"""Term consistency checker for Benitoite design document EN/JA translation.

Implements the mechanical term checks defined in proposal.md Section 8.4:
  1. Orig-vs-EN check (Item 7): For every glossary Japanese term occurring on a
     line of the original Japanese chapter, verify that its authoritative
     English term (allowing standard inflections, plurals, and space/hyphen
     variations) appears at least as many times on the corresponding line of the
     English chapter.
  2a. JA-vs-EN annotation mismatch check (Item 8a): For every bilingual
      annotation `日本語（English）` (or `日本語（English。...）`) in the
      Japanese translation, verify that `English` appears on the corresponding
      line of the English chapter.
  2b. JA missing-annotation check (Item 8b): Report glossary Japanese terms
      appearing in Japanese translation prose (outside headings, code spans,
      markdown link labels, parenthetical notes, quoted heading titles `「...」`,
      and mid-verb/mid-suffix positions prohibited by Rule 4) without an
      accompanying `（...）` annotation, categorized into `term` and `ordinary`
      (never silently excluding `ORDINARY_JA_TERMS`; RV-D10-EN.09 中1).
  2c. JA mid-word annotation check (Item 8c): Reject bilingual annotations
      `日本語（English）` inserted immediately before verb endings or
      compound/suffix tails in violation of proposal.md Section 5 Rule 4
      (RV-D10-EN.09 中2).
  3. Backtick identifier diff (`--check-identifiers`): Compare CommonMark
     inline code spans line-by-line, reporting missing items, items absorbed
     into larger EN code spans (`merged`), malformed code spans (EN-only
     leading/trailing whitespace in a code span or backtick-count parity
     mismatch vs orig; `malformed`), and added/replaced items
     (RV-D10-EN.11 中1, RV-D10-EN.12 軽4, RV-D10-EN.13 軽5, RV-D10-EN.16 軽2).
  4. Link label and quoted heading check (`--check-links`): Verify consistent
     chapter link labels and existence of quoted headings.
  5. Prefixed glossary term check (`--check-prefixed-terms`): List multi-word
     glossary English terms immediately preceded by an extra content word.
  6. Reverse EN-vs-orig glossary term check (`--check-reverse-terms`): List
     glossary English terms (highlighting `†` terms and watch terms such as
     `path base`, `call stack`, `error type`, `standalone`) appearing on an EN
     line when none of their corresponding Japanese glossary terms appear on
     the matching orig line (RV-D10-EN.13 軽5). Catches cases like RV-D10-EN.13
     中2(a) and 軽3 where the orig line lacks the glossary Japanese term, but
     cannot catch 中1 or 中2(b) where the orig line uses a homonymous glossary
     Japanese term in an ordinary/other sense (RV-D10-EN.14 中1(b)).
  7. Homonymous glossary term listing (`--check-homonyms`): For glossary
     Japanese terms that are also used in ordinary or other senses (such as
     `起点`, `根`, `定数`, `誤りの型`, `証明書`, `選択肢`, `リソース`, `資源の不足`,
     `レコード`, `処理系`, etc.), list one entry per `(orig line, glossary term)`
     pair alongside the matched English words on the EN line and any bilingual
     annotation on the JA line for manual inspection (read-only listing; does
     not affect pass/fail; RV-D10-EN.14 中1(b), RV-D10-EN.15 中1(b) & 軽4).

  Japanese residue (`--check-japanese-residue`): List Japanese and fullwidth
     characters remaining in EN, including punctuation, code and URLs.

Standard library only; works under `python3 -I`.
"""

from __future__ import annotations

import argparse
import dataclasses
import pathlib
import re
import subprocess
import sys
import tempfile
from typing import Dict, List, Optional, Sequence, Set, Tuple

# Regular expression for Japanese characters (hiragana, katakana, CJK, prolonged mark).
JA_CHAR_RE = re.compile(r"[\u3040-\u309F\u30A0-\u30FF\u4E00-\u9FFFー]")
# Keep this inventory separate from the term and annotation heuristics.
JA_RESIDUE_RE = re.compile(
    r"[\u3000-\u303F\u3040-\u309F\u30A0-\u30FF\u3400-\u4DBF\u4E00-\u9FFF\uFF00-\uFFEF]"
)
KANJI_RE = re.compile(r"[\u4E00-\u9FFF]")
# Katakana word characters EXCLUDING middle dot `・` (U+30FB) and double hyphen `゠` (U+30A0)
# so `・`-separated enumerations (`レコード・型クラス・エフェクト`) are classified as standalone
# rather than compound (RV-D10-EN.10 軽1).
KATAKANA_WORD_RE = re.compile(r"[\u30A1-\u30FA\u30FC-\u30FF]")

# Explicit morphological families (noun/verb/adjective forms of glossary headwords).
# Synonyms that contradict the glossary (e.g. range argument, configuration file,
# base-prefixed, round-to-nearest-even, value-passing, builtin) are excluded.
MORPH_FAMILIES: Dict[str, Tuple[str, ...]] = {
    "polymorphism": ("polymorphism", "polymorphic"),
    "unification": ("unification", "unify", "unifies", "unified", "unifying"),
    "exhaustiveness": ("exhaustiveness", "exhaustive"),
    "idempotence": ("idempotence", "idempotent"),
    "reentrancy": ("reentrancy", "reentrant"),
    "visibility": ("visibility", "visible"),
    "subsumption": ("subsumption", "subsume", "subsumes", "subsumed", "subsuming"),
    "interpolation": (
        "interpolation",
        "interpolations",
        "interpolate",
        "interpolates",
        "interpolated",
        "interpolating",
    ),
    "monomorphization": (
        "monomorphization",
        "monomorphize",
        "monomorphizes",
        "monomorphized",
        "monomorphizing",
    ),
    "variance": ("variance", "variances", "covariant", "contravariant", "invariant"),
    "laziness": ("laziness", "lazy"),
    "exhaustion": ("exhaustion", "exhaust", "exhausts", "exhausted", "exhausting"),
    "pure": ("pure", "purity"),
    "strict": ("strict", "strictly"),
    "stable": ("stable", "stably"),
    "mutable": ("mutable", "mutability"),
    "binding": ("binding", "bindings", "bind", "binds", "bound"),
    "parsing": ("parsing", "parse", "parses", "parsed", "parser", "parsers"),
    "desugaring": ("desugaring", "desugar", "desugars", "desugared"),
    "covering": ("covering", "cover", "covers", "covered"),
    "currying": ("currying", "curry", "curries", "curried"),
    "shadowing": ("shadowing", "shadow", "shadows", "shadowed"),
    "checking": ("checking", "check", "checks", "checked", "checker", "checkers"),
    "matching": ("matching", "match", "matches", "matched"),
    "formatting": ("formatting", "format", "formats", "formatted", "formatter"),
    "counting": ("counting", "count", "counts", "counted"),
    "linking": ("linking", "link", "links", "linked"),
    "passing": ("passing", "pass", "passes", "passed"),
    "wrapping": ("wrapping", "wrap", "wraps", "wrapped"),
    "starting": ("starting", "start", "starts", "started"),
    "terminating": ("terminating", "terminate", "terminates", "terminated"),
    "sharing": ("sharing", "share", "shares", "shared"),
    "running": ("running", "run", "runs", "ran"),
    "run": ("run", "runs", "running"),
    "collection": ("collection", "collections", "collect", "collects", "collected", "collecting"),
    "substitution": (
        "substitution",
        "substitutions",
        "substitute",
        "substitutes",
        "substituted",
        "substituting",
    ),
    "implementation": ("implementation", "implementations", "implement", "implements", "implemented"),
    "declaration": ("declaration", "declarations", "declare", "declares", "declared", "declaring"),
    "annotation": (
        "annotation",
        "annotations",
        "annotate",
        "annotates",
        "annotated",
        "unannotated",
    ),
    "suggestion": (
        "suggestion",
        "suggestions",
        "suggest",
        "suggests",
        "suggested",
        "suggesting",
    ),
    "guard": ("guard", "guards", "guarded", "unguarded"),
    "evaluation": ("evaluation", "evaluations", "evaluate", "evaluates", "evaluated", "evaluating"),
    "operation": ("operation", "operations"),
    "diagnostic": ("diagnostic", "diagnostics"),
    "dependency": ("dependency", "dependencies"),
    "capability": ("capability", "capabilities"),
    "entry": ("entry", "entries"),
    "query": ("query", "queries"),
    "library": ("library", "libraries"),
    "boundary": ("boundary", "boundaries"),
    "summary": ("summary", "summaries"),
    "directory": ("directory", "directories"),
    "equality": ("equality",),
    "property": ("property", "properties"),
    "category": ("category", "categories"),
    "box": ("box", "boxes"),
    "branch": ("branch", "branches"),
    "match": ("match", "matches", "matched", "matching"),
    "dispatch": ("dispatch", "dispatches", "dispatched", "dispatching"),
    "alias": ("alias", "aliases", "aliased"),
    "prefix": ("prefix", "prefixes", "prefixed"),
    "suffix": ("suffix", "suffixes", "suffixed"),
    "index": ("index", "indices", "indexes", "indexed", "indexing"),
    "matrix": ("matrix", "matrices"),
    "status": ("status", "statuses"),
    "process": ("process", "processes"),
    "class": ("class", "classes"),
    "address": ("address", "addresses"),
    "access": ("access", "accesses", "accessed"),
    "basis": ("basis", "bases"),
    "base": ("base", "bases", "based"),
    "release": ("release", "releases", "released", "releasing"),
    "type": ("type", "types", "typed", "typing"),
    "scope": ("scope", "scopes", "scoped"),
    "handle": ("handle", "handles", "handled", "handling"),
    "resume": ("resume", "resumes", "resumed", "resuming"),
    "capture": ("capture", "captures", "captured", "capturing"),
    "resolve": ("resolve", "resolves", "resolved", "resolving"),
    "export": ("export", "exports", "exported", "exporting"),
    "import": ("import", "imports", "imported", "importing"),
    "abort": ("abort", "aborts", "aborted", "aborting"),
    "normal": ("normal", "normality"),
}

# Strictly glossary-backed alternate renderings (RV-D10-EN.05 軽5).
# Every entry cites the exact line in 00-04-glossary.md where the form appears.
DOCUMENTED_ALT_TERMS: Dict[str, Tuple[str, ...]] = {
    # 00-04 L88: "language processor, language implementation" (both listed in Term col;
    # "処理系" itself maps strictly to "language implementation", not "language processor").
    "言語処理系": ("language processor", "language implementation"),
    # 00-04 L217: "visibility" and modifier "public" in defining cell.
    "公開": ("visibility", "public"),
    # 00-04 L171: "the Eff.Allows relation" / "relation `Eff.Allows`" in defining cell.
    "許可の関係": ("the Eff.Allows relation", "Eff.Allows"),
}

# Context markers distinguishing type/effect normal form (`normal form`) from
# formatter canonical form (`canonical form`) when standalone `正規形` appears
# (RV-D10-EN.05 軽5).
TYPE_NORMAL_FORM_CONTEXT_RE = re.compile(
    r"型|効果|エフェクト|篩|Ty\.|Eff\.|Canonical|ValueMeaning|値の形|束縛|正規化|T\{"
)

# High-frequency ordinary Japanese words that also appear in the glossary.
# IMPORTANT (RV-D10-EN.09 中1 / RV-D10-EN.10 情報1): This set is ONLY for categorizing
# noise in Check 1 / Check 2b ("ordinary" vs "term"). It is NOT a "do not annotate" list;
# technical uses of these words (e.g. `解放`, `束縛`) still take English annotations per
# Decision 6 and proposal.md Section 5, and Check 2b reports both categories by default.
# `被覆` and `起点` were moved to `term` per RV-D10-EN.10 情報1.
ORDINARY_JA_TERMS: Set[str] = {
    "利用者",
    "設計者",
    "実行",
    "検査",
    "段",
    "操作",
    "公開",
    "範囲",
    "依存",
    "実装",
    "束縛",
    "分岐",
    "解放",
    "制約",
    "書式",
    "組",
    "根",
    "枠",
    "芯",
    "単位",
    "版",
    "変数",
    "型",
    "穴",
    "リンク",
    "問い合わせ",
}

# Conflicting English terms mapped to a DIFFERENT glossary concept (RV-D10-EN.10 情報1).
# When an `ordinary` (or `term`) glossary term falls short on an EN line and a conflicting
# English term appears on that line outside backticks (not accounted for by its own JA term),
# Check 1 elevates the mismatch to category="conflict" so `--exclude-ordinary` never hides it.
CONFLICTING_EN_MAP: Dict[str, Tuple[str, ...]] = {
    "範囲": ("scope",),
    "有効範囲": ("range",),
    "範囲引数": ("range argument",),
    "設定ファイル": ("configuration file",),
    "受け渡しの予算": ("value-passing budget",),
    "最近接偶数丸め": ("round-to-nearest-even",),
    "区画": ("region",),
    "後続": ("continuation",),
    "実行列": ("execution trace",),
}

# Exact word-boundary regexes for conflict terms that must NOT match derived forms
# (e.g. `scope` must NOT match `scoped` or `scoping`; RV-D10-EN.11 中2).
CONFLICT_EXACT_EN_RE: Dict[str, re.Pattern[str]] = {
    "scope": re.compile(
        r"(?<![A-Za-z0-9_])scopes?(?:'s|\u2019s)?(?![A-Za-z0-9_])",
        re.IGNORECASE,
    ),
}

# Allowed English abbreviations in Check 2a when JA uses the canonical glossary English
# term while the EN line legitimately uses an established short form (RV-D10-EN.11 軽5).
ALLOWED_JA_ANNOTATION_ABBREVS: Dict[str, Tuple[str, ...]] = {
    "path base": ("base",),
}

# Independent kanji-starting words that may validly follow a noun's `（English）`
# annotation without forming a broken mid-compound split (RV-D10-EN.10 軽3).
ALLOWED_INDEP_NEXT: Tuple[str, ...] = (
    "自身",
    "自体",
    "全体",
    "以外",
    "又は",
    "以上",
    "以下",
    "以前",
    "以後",
    "以降",
    "同様",
    "単独",
    "固有",
    "直接",
    "間接",
    "同時",
    "別途",
    "同士",
    "一切",
    "一方",
    "一部",
    "一覧",
    "一致",
    "一定",
    "一つ",
    "二つ",
    "三つ",
    "複数",
    "全て",
    "すべて",
    "各",
)

# Single-kanji glossary terms that easily occur as substrings inside unrelated words.
SINGLE_KANJI_FOLLOW_BLOCK: Dict[str, Set[str]] = {
    "組": {"み", "む", "め", "ま", "ん"},
    "段": {"階", "落"},
}

# Non-term parenthetical English strings commonly appearing in Japanese prose.
NON_TERM_PAREN_RE = re.compile(
    r"^(?:"
    r"[0-9][0-9.,^/\s~–—+-]*(?:bit|bits|byte|bytes|B|KiB|MiB|GiB|ms|s|ns|us|μs|Hz)?"
    r"|v?\d+(?:\.\d+)+"
    r"|TODO-\d+(?:\s+in\s+docs/todo)?"
    r"|blob\s+[0-9a-f]{40}"
    r"|p\.\s*\d+|pp\.\s*\d+[-–]\d+"
    r"|e\.g\.|i\.e\.|etc\.|vs\."
    r"|RFC\s+\d+"
    r"|U\+[0-9A-Fa-f]+.*"
    r"|[A-Za-z]"
    r")$"
)


@dataclasses.dataclass(frozen=True)
class GlossaryEntry:
    ja: str
    en_variants: Tuple[str, ...]
    line_no: int
    is_dagger: bool = False


@dataclasses.dataclass(frozen=True)
class OrigEnMismatch:
    line_no: int
    ja_term: str
    expected_en: Tuple[str, ...]
    orig_count: int
    en_count: int
    category: str  # "term", "conflict", or "ordinary"
    orig_line: str
    en_line: str


@dataclasses.dataclass(frozen=True)
class JaEnAnnotationMismatch:
    ja_line_no: int
    en_line_no: int
    ja_prefix: str
    annotated_en: str
    ja_line: str
    en_line: str


@dataclasses.dataclass(frozen=True)
class JaMissingAnnotation:
    ja_line_no: int
    ja_term: str
    expected_en: Tuple[str, ...]
    category: str  # "term" or "ordinary"
    context: str  # "standalone", "paren", "prefixed", or "compound"
    ja_line: str


@dataclasses.dataclass(frozen=True)
class JaMidwordAnnotation:
    ja_line_no: int
    ja_prefix: str
    annotated_en: str
    following: str
    kind: str  # "verb" or "suffix"
    ja_line: str


@dataclasses.dataclass(frozen=True)
class IdentifierDiff:
    line_no: int
    missing: Tuple[str, ...]  # orig backtick items absent from EN line
    merged: Tuple[Tuple[str, str], ...]  # (orig_tok, en_span) absorbed into larger EN code span
    added: Tuple[str, ...]  # EN backtick items absent from orig line
    orig_line: str
    en_line: str
    malformed: Tuple[str, ...] = ()  # EN-only leading/trailing-space code spans or backtick parity mismatch


@dataclasses.dataclass(frozen=True)
class LinkOrHeadingIssue:
    line_no: int
    kind: str  # "link_label_inconsistent", "link_label_title_mismatch", "quoted_heading_missing"
    target: str
    detail: str
    en_line: str


@dataclasses.dataclass(frozen=True)
class PrefixedTermHit:
    line_no: int
    prefix_word: str
    matched_term: str
    glossary_term: str
    en_line: str


@dataclasses.dataclass(frozen=True)
class ReverseTermHit:
    line_no: int
    en_term: str
    matched_text: str
    expected_ja: Tuple[str, ...]
    category: str  # "watch" († terms & priority watch terms) or "glossary"
    orig_line: str
    en_line: str


@dataclasses.dataclass(frozen=True)
class HomonymTermHit:
    line_no: int
    ja_line_no: Optional[int]
    ja_term: str
    glossary_en: Tuple[str, ...]
    en_matched: Tuple[str, ...]
    ja_annotations: Tuple[str, ...]
    orig_line: str
    en_line: str
    ja_line: Optional[str]


def _iter_code_spans(line: str) -> List[Tuple[int, int, str]]:
    """Extract CommonMark 6.1 inline code spans on a single line as (start, end, content).

    A code span opens with a maximal run of N backticks and closes at the first
    subsequent maximal run of exactly N backticks. If no matching closing run
    exists, the opening backticks are literal characters. When content both starts
    and ends with a space (and is not all spaces), one space is stripped from each end.
    """
    spans: List[Tuple[int, int, str]] = []
    n = len(line)
    i = 0
    while i < n:
        if line[i] != "`":
            i += 1
            continue
        open_start = i
        while i < n and line[i] == "`":
            i += 1
        tick_len = i - open_start
        j = i
        found_end = -1
        while j < n:
            if line[j] != "`":
                j += 1
                continue
            run_start = j
            while j < n and line[j] == "`":
                j += 1
            if j - run_start == tick_len:
                found_end = j
                content = line[i:run_start]
                if (
                    len(content) >= 2
                    and content[0] == " "
                    and content[-1] == " "
                    and content.strip(" ") != ""
                ):
                    content = content[1:-1]
                spans.append((open_start, found_end, content))
                break
        if found_end != -1:
            i = found_end
    return spans


def _mask_code_spans(line: str) -> str:
    """Replace CommonMark inline code spans with same-length spaces, preserving offsets."""
    spans = _iter_code_spans(line)
    if not spans:
        return line
    chars = list(line)
    for start, end, _ in spans:
        for k in range(start, end):
            chars[k] = " "
    return "".join(chars)


def _token_in_text(tok: str, text: str) -> bool:
    """Return True if tok appears in text with identifier boundaries on word-char edges."""
    left = r"(?<![A-Za-z0-9_])" if re.match(r"^[A-Za-z0-9_]", tok) else ""
    right = r"(?![A-Za-z0-9_])" if re.search(r"[A-Za-z0-9_]$", tok) else ""
    return bool(re.search(f"{left}{re.escape(tok)}{right}", text))


def _normalize_dashes(text: str) -> str:
    return text.replace("\u2013", "-").replace("\u2014", "-").replace("\u2212", "-")


def _split_outside_parens(text: str, sep: str = ",") -> List[str]:
    parts: List[str] = []
    buf: List[str] = []
    depth = 0
    for ch in text:
        if ch in "（(":
            depth += 1
        elif ch in "）)":
            depth = max(0, depth - 1)
        if ch == sep and depth == 0:
            part = "".join(buf).strip()
            if part:
                parts.append(part)
            buf = []
        else:
            buf.append(ch)
    tail = "".join(buf).strip()
    if tail:
        parts.append(tail)
    return parts


def _expand_en_cell_item(item: str) -> List[str]:
    cleaned = item.replace("†", "").replace("`", "").strip()
    variants: List[str] = []
    m = re.match(r"^(.+?)\s*\(([^)]+)\)\s*$", cleaned)
    if m:
        main = m.group(1).strip()
        alt = m.group(2).strip()
        if main:
            variants.append(main)
        if alt:
            variants.append(alt)
    elif cleaned:
        variants.append(cleaned)
    return variants


def _split_markdown_table_row(inner: str) -> List[str]:
    """Split a markdown table row (without outer `|`) on unescaped `|` characters."""
    cells: List[str] = []
    buf: List[str] = []
    i = 0
    n = len(inner)
    while i < n:
        ch = inner[i]
        if ch == "\\" and i + 1 < n and inner[i + 1] in ("|", "\\"):
            buf.append(ch)
            buf.append(inner[i + 1])
            i += 2
            continue
        if ch == "|":
            cells.append("".join(buf).strip())
            buf = []
        else:
            buf.append(ch)
        i += 1
    cells.append("".join(buf).strip())
    return cells


def load_glossary(ja_glossary_path: pathlib.Path) -> Tuple[List[GlossaryEntry], Set[str]]:
    """Parse 4-column tables from docs/ja/design/00-overview/00-04-glossary.md."""
    entries_map: Dict[str, Tuple[List[str], int, bool]] = {}
    all_en_terms: Set[str] = set()

    lines = ja_glossary_path.read_text(encoding="utf-8").splitlines()
    for line_no, line in enumerate(lines, 1):
        s = line.strip()
        if not s.startswith("|") or not s.endswith("|"):
            continue
        cells = _split_markdown_table_row(s[1:-1])
        if len(cells) != 4:
            continue
        if cells[0] in ("語", "---") or all(set(c) <= {"-", ":"} for c in cells):
            continue

        raw_ja, raw_en = cells[0], cells[1]
        is_dagger = "†" in raw_en
        raw_ja = re.sub(r"（[^）]*）", "", raw_ja).strip()

        if "、" in raw_ja:
            ja_items = [x.replace("`", "").strip() for x in raw_ja.split("、") if x.strip()]
        elif "`・`" in raw_ja:
            ja_items = [x.replace("`", "").strip() for x in raw_ja.split("・") if x.strip()]
        else:
            ja_items = [raw_ja.replace("`", "").strip()]

        en_raw_items = _split_outside_parens(raw_en.replace("†", "").strip(), sep=",")
        en_expanded_groups = [_expand_en_cell_item(x) for x in en_raw_items]

        for grp in en_expanded_groups:
            for term in grp:
                all_en_terms.add(term.lower())

        pairs: List[Tuple[str, List[str]]] = []
        if len(ja_items) == len(en_expanded_groups):
            for ja_t, en_grp in zip(ja_items, en_expanded_groups):
                pairs.append((ja_t, list(en_grp)))
        elif len(en_expanded_groups) == 1:
            for ja_t in ja_items:
                pairs.append((ja_t, list(en_expanded_groups[0])))
        elif len(ja_items) == 1:
            flat_en = [t for grp in en_expanded_groups for t in grp]
            pairs.append((ja_items[0], flat_en))
        else:
            flat_en = [t for grp in en_expanded_groups for t in grp]
            for ja_t in ja_items:
                pairs.append((ja_t, list(flat_en)))

        for ja_t, en_list in pairs:
            if not ja_t:
                continue
            if ja_t in DOCUMENTED_ALT_TERMS:
                for alt in DOCUMENTED_ALT_TERMS[ja_t]:
                    if alt not in en_list:
                        en_list.append(alt)
                    all_en_terms.add(alt.lower())
            if ja_t in entries_map:
                existing, first_line, prev_dagger = entries_map[ja_t]
                for e in en_list:
                    if e not in existing:
                        existing.append(e)
                entries_map[ja_t] = (existing, first_line, prev_dagger or is_dagger)
            else:
                entries_map[ja_t] = (en_list, line_no, is_dagger)

    entries = [
        GlossaryEntry(ja=k, en_variants=tuple(v[0]), line_no=v[1], is_dagger=v[2])
        for k, v in entries_map.items()
    ]
    entries.sort(key=lambda e: (-len(e.ja), e.ja))
    return entries, all_en_terms


def _word_inflection_pattern(word: str) -> str:
    """Return a regex fragment matching standard inflections of a single English token."""
    low = word.lower()
    forms: Set[str] = {low}

    if low in MORPH_FAMILIES:
        forms.update(MORPH_FAMILIES[low])

    if re.fullmatch(r"[a-z]{2,}", low):
        forms.add(low + "s")
        if low.endswith(("s", "x", "z", "ch", "sh")):
            forms.add(low + "es")
        if len(low) >= 3 and low.endswith("y") and low[-2] not in "aeiou":
            forms.add(low[:-1] + "ies")
            forms.add(low[:-1] + "ied")
        if low.endswith("e") and len(low) >= 3:
            forms.add(low + "d")
            if not low.endswith("ee"):
                forms.add(low[:-1] + "ing")
        else:
            forms.add(low + "ed")
            forms.add(low + "ing")
        if low.endswith("ing") and len(low) >= 5:
            stem = low[:-3]
            forms.add(stem)
            forms.add(stem + "s")
            forms.add(stem + "ed")
            forms.add(stem + "e")
            forms.add(stem + "es")
        base_escaped = "|".join(re.escape(f) for f in sorted(forms, key=len, reverse=True))
        return f"(?:{base_escaped})(?:'s|\\u2019s)?"

    return re.escape(word)


_TERM_REGEX_CACHE: Dict[str, re.Pattern[str]] = {}


def compile_en_term_regex(en_term: str) -> re.Pattern[str]:
    """Compile a case-insensitive regex matching an English term with inflections and space/hyphen flexibility."""
    key = en_term.lower()
    cached = _TERM_REGEX_CACHE.get(key)
    if cached is not None:
        return cached

    norm = _normalize_dashes(en_term.strip())
    tokens = [t for t in re.split(r"[\s-]+", norm) if t]
    if not tokens:
        pat = re.compile(r"(?!)")
        _TERM_REGEX_CACHE[key] = pat
        return pat

    token_patterns = [_word_inflection_pattern(t) for t in tokens]
    body = r"[\s-]+".join(token_patterns)
    pat = re.compile(rf"(?<![A-Za-z0-9_])(?:{body})(?![A-Za-z0-9_])", re.IGNORECASE)
    _TERM_REGEX_CACHE[key] = pat
    return pat


SPLIT_SCOPE_ARG_JA_RE = re.compile(
    r"範囲(?:実|(?:[・/](?:型|行|値|実|効果))+の?全?)引数"
)
COORDINATED_SCOPE_ARG_EN_RE = re.compile(
    r"(?<![A-Za-z0-9_])scope(?:\s+actual|(?:[\s,/]+(?:and|or))?[\s,/]+(?:type|row|effect|value|actual))+[\s-]+arguments?(?![A-Za-z0-9_])",
    re.IGNORECASE,
)


def _count_en_term_matches(en_variants: Sequence[str], en_line: str) -> int:
    """Count non-overlapping matches of any English variant on en_line."""
    norm_line = _normalize_dashes(en_line)
    prose_line = re.sub(r"\]\([^)]*\)", "]()", norm_line)
    spans: List[Tuple[int, int]] = []
    for variant in en_variants:
        for m in compile_en_term_regex(variant).finditer(prose_line):
            spans.append((m.start(), m.end()))
        if variant.lower() == "scope argument":
            for m in COORDINATED_SCOPE_ARG_EN_RE.finditer(prose_line):
                spans.append((m.start(), m.end()))
    if not spans:
        return 0
    # Merge overlapping spans and count distinct occurrences.
    spans.sort(key=lambda s: (s[0], -(s[1] - s[0])))
    count = 0
    last_end = -1
    for start, end in spans:
        if start >= last_end:
            count += 1
            last_end = end
    return count


def en_term_matches_line(en_term: str, en_line: str) -> bool:
    return _count_en_term_matches((en_term,), en_line) > 0


def _strip_ja_non_prose(line: str) -> str:
    """Remove CommonMark inline code spans and markdown URL targets while preserving prose text."""
    s = re.sub(r"\]\([^)]*\)", "]()", line)
    s = _mask_code_spans(s)
    return s


def _find_glossary_term_counts_in_ja_line(
    orig_line: str, entries: Sequence[GlossaryEntry]
) -> List[Tuple[GlossaryEntry, int]]:
    """Greedy longest-match extraction returning (GlossaryEntry, occurrence_count) on a single line."""
    prose = _strip_ja_non_prose(orig_line)
    occupied = [False] * len(prose)
    found: List[Tuple[GlossaryEntry, int]] = []

    # Detect split/coordinated forms of `範囲引数` (e.g. `型・行・範囲・値引数`,
    # `範囲・値の引数`, `範囲実引数`) before regular matching consumes `範囲` alone
    # (RV-D10-EN.08 軽3).
    scope_arg_entry = next((e for e in entries if e.ja == "範囲引数"), None)
    split_scope_cnt = 0
    if scope_arg_entry is not None:
        for m in SPLIT_SCOPE_ARG_JA_RE.finditer(prose):
            s_pos, e_pos = m.start(), m.end()
            if any(occupied[s_pos:e_pos]):
                continue
            for pos in range(s_pos, e_pos):
                occupied[pos] = True
            split_scope_cnt += 1

    for entry in entries:
        term = entry.ja
        if not JA_CHAR_RE.search(term):
            continue
        tlen = len(term)
        start = 0
        cnt = split_scope_cnt if entry is scope_arg_entry else 0
        while True:
            idx = prose.find(term, start)
            if idx == -1:
                break
            end = idx + tlen
            start = idx + 1
            if any(occupied[idx:end]):
                continue
            if tlen == 1 and KANJI_RE.fullmatch(term):
                prev_ch = prose[idx - 1] if idx > 0 else ""
                next_ch = prose[end] if end < len(prose) else ""
                if (prev_ch and KANJI_RE.fullmatch(prev_ch)) or (
                    next_ch and KANJI_RE.fullmatch(next_ch)
                ):
                    continue
                if next_ch in SINGLE_KANJI_FOLLOW_BLOCK.get(term, set()):
                    continue
            for pos in range(idx, end):
                occupied[pos] = True
            cnt += 1
        if cnt > 0:
            found.append((entry, cnt))
    return found


def _expected_en_for_context(entry: GlossaryEntry, orig_line: str) -> Tuple[str, ...]:
    """Resolve context-dependent glossary terms such as standalone `正規形`."""
    if entry.ja == "正規形" and TYPE_NORMAL_FORM_CONTEXT_RE.search(orig_line):
        return ("normal form",)
    return entry.en_variants


def _count_conflict_en_matches(conflicts: Sequence[str], en_prose_no_code: str) -> int:
    """Count occurrences of conflicting English terms using exact boundary rules where configured.

    For `scope`, only word-boundary `scope`/`scopes` are counted; `scoped` and `scoping` are
    excluded (RV-D10-EN.11 中2).
    """
    norm_line = _normalize_dashes(en_prose_no_code)
    prose_line = re.sub(r"\]\([^)]*\)", "]()", norm_line)
    total = 0
    for term in conflicts:
        exact_re = CONFLICT_EXACT_EN_RE.get(term.lower())
        if exact_re is not None:
            total += len(exact_re.findall(prose_line))
        else:
            total += _count_en_term_matches((term,), prose_line)
    return total


def _has_non_scoped_han_i(orig_line: str) -> bool:
    """Return True if orig_line contains at least one `範囲` outside
    `範囲付き`/`有効範囲`/`範囲引数` (RV-D10-EN.11 中2, RV-D10-EN.12 軽4)."""
    prose = _strip_ja_non_prose(orig_line)
    # Remove known non-standalone `範囲` compounds that legitimately map to `scoped` / `scope`.
    cleaned = re.sub(r"範囲付き|有効範囲|範囲引数", "  ", prose)
    return "範囲" in cleaned


def check_orig_vs_en(
    orig_lines: Sequence[str],
    en_lines: Sequence[str],
    entries: Sequence[GlossaryEntry],
    *,
    start_line: int = 1,
    skip_code_blocks: bool = True,
    exclude_ordinary: bool = False,
) -> List[OrigEnMismatch]:
    """Check 1: Verify glossary JA terms on orig lines appear >= orig_count times on matching EN lines."""
    if len(orig_lines) != len(en_lines):
        raise ValueError(
            f"Line count mismatch between orig ({len(orig_lines)}) and en ({len(en_lines)})"
        )

    mismatches: List[OrigEnMismatch] = []
    in_fence = False

    for offset, (orig_line, en_line) in enumerate(zip(orig_lines, en_lines)):
        line_no = start_line + offset
        stripped = orig_line.lstrip()
        if stripped.startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if not orig_line.strip():
            continue

        matched_counts = _find_glossary_term_counts_in_ja_line(orig_line, entries)
        # Track remaining EN matches per expected_en tuple so distinct JA terms
        # that map to the same EN target on the same line (e.g. `型の正規形` +
        # context-resolved `正規形` both expecting `normal form`) cannot share
        # a single EN occurrence.
        remaining_by_expected: Dict[Tuple[str, ...], int] = {}
        orig_terms_on_line = {e.ja for e, _ in matched_counts}
        en_prose_no_code = _mask_code_spans(en_line)
        for entry, orig_cnt in matched_counts:
            category = "ordinary" if entry.ja in ORDINARY_JA_TERMS else "term"
            expected_en = _expected_en_for_context(entry, orig_line)
            if expected_en not in remaining_by_expected:
                remaining_by_expected[expected_en] = _count_en_term_matches(expected_en, en_line)
            avail = remaining_by_expected[expected_en]
            if avail < orig_cnt:
                remaining_by_expected[expected_en] = 0
                # Elevate to "conflict" when a conflicting English term from another glossary
                # concept appears in prose on en_line (RV-D10-EN.10 情報1, RV-D10-EN.11 中2).
                conflicts = CONFLICTING_EN_MAP.get(entry.ja, ())
                if conflicts:
                    # For `範囲` vs `scope`, ignore legitimate `scope` occurrences belonging to
                    # `有効範囲`, `範囲引数`, `リソーススコープ`, or `スコープ` on the same line,
                    # and ignore when all `範囲` on orig_line are part of `範囲付き` (RV-D10-EN.11 中2).
                    has_legit_scope = entry.ja == "範囲" and (
                        "有効範囲" in orig_terms_on_line
                        or "範囲引数" in orig_terms_on_line
                        or "スコープ" in orig_line
                        or not _has_non_scoped_han_i(orig_line)
                    )
                    if (
                        not has_legit_scope
                        and _count_conflict_en_matches(conflicts, en_prose_no_code) > 0
                    ):
                        category = "conflict"
                if not (exclude_ordinary and category == "ordinary"):
                    mismatches.append(
                        OrigEnMismatch(
                            line_no=line_no,
                            ja_term=entry.ja,
                            expected_en=expected_en,
                            orig_count=orig_cnt,
                            en_count=avail,
                            category=category,
                            orig_line=orig_line,
                            en_line=en_line,
                        )
                    )
            else:
                remaining_by_expected[expected_en] = avail - orig_cnt
    return mismatches


def _extract_ja_english_annotations(
    ja_line: str, known_en_terms: Set[str]
) -> List[Tuple[str, str]]:
    """Extract (preceding_ja_snippet, english_term) pairs from `日本語（English）` annotations,
    including nested annotations inside Japanese prose parentheses."""
    cleaned = _mask_code_spans(ja_line)
    cleaned = re.sub(r"\]\([^)]*\)", "]()", cleaned)

    results: List[Tuple[str, str]] = []
    i = 0
    n = len(cleaned)
    while i < n:
        if cleaned[i] == "（":
            if i == 0 or not JA_CHAR_RE.fullmatch(cleaned[i - 1]):
                i += 1
                continue
            depth = 1
            j = i + 1
            while j < n and depth > 0:
                if cleaned[j] == "（":
                    depth += 1
                elif cleaned[j] == "）":
                    depth -= 1
                j += 1
            if depth != 0:
                i += 1
                continue
            inner = cleaned[i + 1 : j - 1]
            lead = inner.split("。", 1)[0].strip()
            if lead and not JA_CHAR_RE.search(lead):
                if not NON_TERM_PAREN_RE.fullmatch(lead):
                    has_lower = bool(re.search(r"[a-z]", lead))
                    is_known = lead.lower() in known_en_terms
                    if has_lower or is_known:
                        if re.search(r"[A-Za-z]", lead) and "://" not in lead:
                            prefix_start = max(0, i - 16)
                            results.append((cleaned[prefix_start:i].strip(), lead))
                # If the rest after `。` contains Japanese text, advance past `。` so nested
                # annotations inside the Japanese explanation are also inspected.
                if "。" in inner and JA_CHAR_RE.search(inner.split("。", 1)[1]):
                    i = i + 1 + inner.index("。") + 1
                else:
                    i = j
            else:
                # Japanese prose parenthesis: step inside to inspect any nested annotations.
                i += 1
        else:
            i += 1
    return results


def _align_ja_to_en_index(ja_lines: Sequence[str], en_lines: Sequence[str]) -> Dict[int, int]:
    """Map 0-based JA line index to 0-based EN line index, handling the 2-line JA header note."""
    mapping: Dict[int, int] = {}
    has_header_note = (
        len(ja_lines) == len(en_lines) + 2
        and len(ja_lines) >= 4
        and ja_lines[2].startswith("> この文書は、")
        and ja_lines[3].strip() == ""
    )
    if has_header_note:
        mapping[0] = 0
        mapping[1] = 1
        for ja_idx in range(4, len(ja_lines)):
            mapping[ja_idx] = ja_idx - 2
    elif len(ja_lines) == len(en_lines):
        for idx in range(len(ja_lines)):
            mapping[idx] = idx
    else:
        raise ValueError(
            f"Cannot align JA ({len(ja_lines)} lines) to EN ({len(en_lines)} lines)"
        )
    return mapping


def check_ja_annotations_vs_en(
    ja_lines: Sequence[str],
    en_lines: Sequence[str],
    known_en_terms: Set[str],
    *,
    skip_code_blocks: bool = True,
) -> List[JaEnAnnotationMismatch]:
    """Check 2a: Verify every `日本語（English）` annotation in JA appears on the matching EN line
    (allowing registered abbreviations in ALLOWED_JA_ANNOTATION_ABBREVS; RV-D10-EN.11 軽5)."""
    alignment = _align_ja_to_en_index(ja_lines, en_lines)
    mismatches: List[JaEnAnnotationMismatch] = []
    in_fence = False

    for ja_idx, ja_line in enumerate(ja_lines):
        stripped = ja_line.lstrip()
        if stripped.startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if ja_idx not in alignment:
            continue
        if stripped.startswith("#"):
            continue
        en_idx = alignment[ja_idx]
        en_line = en_lines[en_idx]
        for ja_prefix, ann_en in _extract_ja_english_annotations(ja_line, known_en_terms):
            candidates = (ann_en,) + ALLOWED_JA_ANNOTATION_ABBREVS.get(ann_en.lower(), ())
            if not any(en_term_matches_line(cand, en_line) for cand in candidates):
                mismatches.append(
                    JaEnAnnotationMismatch(
                        ja_line_no=ja_idx + 1,
                        en_line_no=en_idx + 1,
                        ja_prefix=ja_prefix,
                        annotated_en=ann_en,
                        ja_line=ja_line,
                        en_line=en_line,
                    )
                )
    return mismatches


def _mask_ja_excluded_regions(line: str) -> Tuple[str, List[bool]]:
    """Replace inline code, markdown links `[label](url)`, quoted headings `「...」`, and
    non-Japanese parenthetical content `（English）` with spaces, keeping the opening `（` itself
    so we can detect whether a term is immediately followed by an annotation.

    Parentheses whose inner text contains Japanese characters (original Japanese prose
    parentheticals) are NOT masked; instead their character positions are marked True in the
    returned `in_paren` mask so Check 2b reports bare terms inside them with context='paren'
    (RV-D10-EN.11 中3).
    """
    chars = list(line)

    # 1. Mask CommonMark inline code spans
    for start, end, _ in _iter_code_spans(line):
        for k in range(start, end):
            chars[k] = " "
    s1 = "".join(chars)

    # 2. Mask markdown links [label](url) entirely (link text excludes annotations per Decision 6)
    for m in re.finditer(r"\[[^\]]*\]\([^)]*\)", s1):
        for k in range(m.start(), m.end()):
            chars[k] = " "
    s2 = "".join(chars)

    # 3. Mask quoted heading references 「...」
    for m in re.finditer(r"「[^」]*」", s2):
        for k in range(m.start(), m.end()):
            chars[k] = " "
    s3 = "".join(chars)

    # 4. Find all balanced full-width parentheses （...） pairs using a stack.
    #    - If inner text contains NO Japanese characters: mask i+1 .. j (keeping opening `（`).
    #    - If inner text contains Japanese characters: keep contents unmasked and mark in_paren.
    pairs: List[Tuple[int, int]] = []
    stack: List[int] = []
    for idx, ch in enumerate(s3):
        if ch == "（":
            stack.append(idx)
        elif ch == "）" and stack:
            open_idx = stack.pop()
            pairs.append((open_idx, idx))

    in_paren = [False] * len(s3)
    for open_idx, close_idx in pairs:
        inner = s3[open_idx + 1 : close_idx]
        if not JA_CHAR_RE.search(inner):
            for k in range(open_idx + 1, close_idx + 1):
                chars[k] = " "
        else:
            for k in range(open_idx + 1, close_idx):
                in_paren[k] = True

    return "".join(chars), in_paren


def _midword_violation_kind(prefix: str, after: str) -> Optional[str]:
    """Return 'verb' or 'suffix' if `after` starts with a forbidden mid-word continuation
    immediately after a term or its `（English）` annotation (proposal.md Section 5 Rule 4,
    RV-D10-EN.09 中2, RV-D10-EN.10 軽3).

    Any immediate kanji continuation not starting an independent word in ALLOWED_INDEP_NEXT
    (or any katakana word character excluding middle dot `・`) is rejected as a mid-compound
    or mid-suffix split.
    """
    if not after:
        return None
    ch0 = after[0]
    # Verb endings / suru-verb / -sa nominalization: す, さ, せ, ず, でき, し (except particle しか),
    # or で after hiragana ん (e.g. 呼んで).
    if ch0 in ("す", "さ", "せ", "ず"):
        return "verb"
    if after.startswith("でき"):
        return "verb"
    if ch0 == "し" and not after.startswith("しか"):
        return "verb"
    if ch0 == "で" and prefix.endswith("ん"):
        return "verb"
    # General kanji continuation (covers 器/済/性/数/名/列/前/後/管理/生成/識別/etc.)
    # excluding known independent following words (自身/自体/全体/以外/又は/以上/...).
    if KANJI_RE.fullmatch(ch0):
        if any(after.startswith(w) for w in ALLOWED_INDEP_NEXT):
            return None
        return "suffix"
    if KATAKANA_WORD_RE.fullmatch(ch0):
        return "suffix"
    return None


# Single-char and multi-char prefixes forming compound nouns whose tail is a glossary term
# that takes an annotation after the whole compound (RV-D10-EN.21 日本語版 中1).
AFFIXED_COMPOUND_SINGLE_PREFIXES: Set[str] = set(
    "全各旧両同新元生空非無残一二三四五六七八九十百千万別現前後外内主副実仮総直"
)
AFFIXED_COMPOUND_MULTI_PREFIXES: Tuple[str, ...] = (
    "単一",
    "有限",
    "外部",
    "内部",
    "公開",
    "専用",
    "局所",
    "保存",
    "生成",
    "応答",
    "標準",
    "通常",
    "既定",
    "独立",
)
AFFIXED_COMPOUND_SUFFIXES: Set[str] = {"器", "性"}


def _expected_en_variants_for_ja_annotation(entry: GlossaryEntry) -> Tuple[str, ...]:
    """Return English variants accepted as a valid bilingual annotation for `entry`."""
    variants = list(entry.en_variants)
    if entry.ja == "正規形" and "normal form" not in variants:
        variants.append("normal form")
    if entry.ja == "証明書" and "certificate" not in variants:
        variants.append("certificate")
    return tuple(variants)


def _has_following_en_annotation(
    raw_line: str, pos: int, entry: GlossaryEntry, *, required_en: Optional[str] = None
) -> bool:
    """Return True if `raw_line[pos]` opens a full-width parenthesis `（English）` or
    `（English。...）` whose leading English segment matches `entry` (RV-D10-EN.21 日本語版 軽1)."""
    n = len(raw_line)
    if pos >= n or raw_line[pos] != "（":
        return False
    depth = 1
    j = pos + 1
    while j < n and depth > 0:
        if raw_line[j] == "（":
            depth += 1
        elif raw_line[j] == "）":
            depth -= 1
        j += 1
    if depth != 0:
        return False
    inner = raw_line[pos + 1 : j - 1]
    lead = inner.split("。", 1)[0].strip()
    if not lead or JA_CHAR_RE.search(lead):
        return False
    if "`" in lead or "://" in lead or NON_TERM_PAREN_RE.fullmatch(lead):
        return False
    if not re.search(r"[A-Za-z]", lead):
        return False
    if required_en is not None:
        return lead.casefold() == required_en.casefold()
    variants = _expected_en_variants_for_ja_annotation(entry)
    return any(en_term_matches_line(var, lead) for var in variants)


def _is_affixed_suffix_tail(masked: str, end: int) -> bool:
    """Return True if `masked[end]` is `器` or `性` followed by a valid annotation boundary."""
    if end >= len(masked) or masked[end] not in AFFIXED_COMPOUND_SUFFIXES:
        return False
    after_suf = masked[end + 1 : end + 5]
    if not after_suf:
        return True
    ch = after_suf[0]
    if KATAKANA_WORD_RE.fullmatch(ch):
        return False
    if KANJI_RE.fullmatch(ch) and not any(after_suf.startswith(w) for w in ALLOWED_INDEP_NEXT):
        return False
    return True


def _has_affixed_prefix(masked: str, idx: int) -> bool:
    """Return True if `masked[:idx]` immediately ends with a quantifier/modifier prefix."""
    if idx <= 0:
        return False
    if masked[idx - 1] in AFFIXED_COMPOUND_SINGLE_PREFIXES:
        return True
    before = masked[max(0, idx - 4) : idx]
    return any(before.endswith(p) for p in AFFIXED_COMPOUND_MULTI_PREFIXES)


def _classify_ja_occurrence_context(masked: str, idx: int, end: int) -> str:
    """Classify a JA term occurrence as 'standalone', 'prefixed', or 'compound'
    (RV-D10-EN.10 軽1, RV-D10-EN.21 日本語版 中1).

    Middle dot `・` (U+30FB) is excluded from KATAKANA_WORD_RE so `・`-separated lists
    such as `レコード・型クラス・エフェクト` are classified as 'standalone'.
    Quantifier/modifier-prefixed compounds (e.g. `全構成子`, `保存継続`) and `〜器`/`〜性`
    forms followed by a non-compound boundary (e.g. `型検査器`, `型の整形式性`) are
    classified as 'prefixed' so missing whole-compound annotations are separated from
    Rule-4-forbidden mid-compound positions ('compound').
    """
    prev_ch = masked[idx - 1] if idx > 0 else ""
    after = masked[end : end + 4]
    next_ch = after[0] if after else ""
    if _is_affixed_suffix_tail(masked, end):
        return "prefixed"
    has_trailing_compound = False
    if next_ch:
        if KATAKANA_WORD_RE.fullmatch(next_ch):
            has_trailing_compound = True
        elif KANJI_RE.fullmatch(next_ch) and not any(
            after.startswith(w) for w in ALLOWED_INDEP_NEXT
        ):
            has_trailing_compound = True
    if has_trailing_compound:
        return "compound"
    if prev_ch and (KANJI_RE.fullmatch(prev_ch) or KATAKANA_WORD_RE.fullmatch(prev_ch)):
        if _has_affixed_prefix(masked, idx):
            return "prefixed"
        return "compound"
    return "standalone"


def check_ja_missing_annotations(
    ja_lines: Sequence[str],
    entries: Sequence[GlossaryEntry],
    *,
    skip_code_blocks: bool = True,
    exclude_ordinary: bool = False,
) -> List[JaMissingAnnotation]:
    """Check 2b: Find glossary terms in JA prose lacking an accompanying `（English）`.

    Reports both `term` and `ordinary` categories unless `exclude_ordinary=True`,
    and distinguishes `standalone`, `paren` (standalone inside Japanese prose parentheses),
    `prefixed` (quantifier/modifier-prefixed or `〜器`/`〜性` compound eligible for a
    whole-compound annotation), and `compound` contexts (RV-D10-EN.09 中1, RV-D10-EN.10 軽1,
    RV-D10-EN.11 中3, RV-D10-EN.21 日本語版 中1・軽1).
    Only a following `（English）` or `（English。...）` annotation matching the term counts
    as already annotated; original Japanese or non-matching parentheticals do not mask it.
    Positions where Rule 4 forbids mid-verb insertion are skipped.
    """
    missing: List[JaMissingAnnotation] = []
    in_fence = False

    for ja_idx, ja_line in enumerate(ja_lines):
        stripped = ja_line.lstrip()
        if stripped.startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if stripped.startswith("#") or stripped.startswith("> この文書は、"):
            continue
        if not stripped:
            continue

        masked, in_paren = _mask_ja_excluded_regions(ja_line)
        occupied = [False] * len(masked)

        for entry in entries:
            term = entry.ja
            if not JA_CHAR_RE.search(term):
                continue
            tlen = len(term)
            category = "ordinary" if term in ORDINARY_JA_TERMS else "term"
            start = 0
            while True:
                idx = masked.find(term, start)
                if idx == -1:
                    break
                end = idx + tlen
                start = idx + 1
                if any(occupied[idx:end]):
                    continue
                if tlen == 1 and KANJI_RE.fullmatch(term):
                    prev_ch = masked[idx - 1] if idx > 0 else ""
                    next_ch = masked[end] if end < len(masked) else ""
                    if (prev_ch and KANJI_RE.fullmatch(prev_ch)) or (
                        next_ch and KANJI_RE.fullmatch(next_ch)
                    ):
                        continue
                    if next_ch in SINGLE_KANJI_FOLLOW_BLOCK.get(term, set()):
                        continue
                for pos in range(idx, end):
                    occupied[pos] = True
                if exclude_ordinary and category == "ordinary":
                    continue
                # The decided annotations for these two compounds are not the base adjective.
                # In particular, a positive annotation on 非純粋 must not hide a missing impure.
                required_en = None
                ann_pos = end
                if term == "純粋":
                    if masked[end:end + 1] == "性" and _is_affixed_suffix_tail(masked, end):
                        required_en = "purity"
                        ann_pos = end + 1
                    elif idx > 0 and masked[idx - 1] == "非":
                        required_en = "impure"
                if _has_following_en_annotation(
                    ja_line, ann_pos, entry, required_en=required_en
                ):
                    continue
                # Other 〜器/〜性 compounds can also be annotated after their suffix.
                if required_en is None and _is_affixed_suffix_tail(masked, end):
                    if _has_following_en_annotation(ja_line, end + 1, entry):
                        continue
                # Skip verb-conjugation positions where Rule 4 forbids mid-word insertion.
                after = masked[end : end + 4]
                if _midword_violation_kind(term, after) == "verb":
                    continue
                ctx = _classify_ja_occurrence_context(masked, idx, end)
                if ctx == "standalone" and in_paren[idx]:
                    ctx = "paren"
                missing.append(
                    JaMissingAnnotation(
                        ja_line_no=ja_idx + 1,
                        ja_term=term,
                        expected_en=(required_en,) if required_en else entry.en_variants,
                        category=category,
                        context=ctx,
                        ja_line=ja_line,
                    )
                )
    return missing


def check_ja_midword_annotations(
    ja_lines: Sequence[str],
    known_en_terms: Set[str],
    *,
    skip_code_blocks: bool = True,
) -> List[JaMidwordAnnotation]:
    """Check 2c: Detect `日本語（English）` annotations inserted before verb endings or
    compound/suffix tails in violation of proposal.md Section 5 Rule 4 (RV-D10-EN.09 中2),
    including annotations nested inside Japanese prose parentheses."""
    violations: List[JaMidwordAnnotation] = []
    in_fence = False

    for ja_idx, ja_line in enumerate(ja_lines):
        stripped = ja_line.lstrip()
        if stripped.startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if stripped.startswith("#") or stripped.startswith("> この文書は、"):
            continue
        if not stripped:
            continue

        cleaned = _mask_code_spans(ja_line)
        cleaned = re.sub(r"\]\([^)]*\)", "]()", cleaned)
        n = len(cleaned)
        i = 0
        while i < n:
            if cleaned[i] == "（":
                if i == 0 or not JA_CHAR_RE.fullmatch(cleaned[i - 1]):
                    i += 1
                    continue
                depth = 1
                j = i + 1
                while j < n and depth > 0:
                    if cleaned[j] == "（":
                        depth += 1
                    elif cleaned[j] == "）":
                        depth -= 1
                    j += 1
                if depth != 0:
                    i += 1
                    continue
                inner = cleaned[i + 1 : j - 1]
                lead = inner.split("。", 1)[0].strip()
                if lead and not JA_CHAR_RE.search(lead):
                    if (
                        not NON_TERM_PAREN_RE.fullmatch(lead)
                        and (bool(re.search(r"[a-z]", lead)) or lead.lower() in known_en_terms)
                        and re.search(r"[A-Za-z]", lead)
                        and "://" not in lead
                    ):
                        prefix = cleaned[max(0, i - 16) : i].strip()
                        after = cleaned[j : j + 4]
                        kind = _midword_violation_kind(prefix, after)
                        if kind is not None:
                            violations.append(
                                JaMidwordAnnotation(
                                    ja_line_no=ja_idx + 1,
                                    ja_prefix=prefix,
                                    annotated_en=lead,
                                    following=after,
                                    kind=kind,
                                    ja_line=ja_line,
                                )
                            )
                    if "。" in inner and JA_CHAR_RE.search(inner.split("。", 1)[1]):
                        i = i + 1 + inner.index("。") + 1
                    else:
                        i = j
                else:
                    i += 1
            else:
                i += 1
    return violations


def check_backtick_identifiers(
    orig_lines: Sequence[str],
    en_lines: Sequence[str],
    *,
    start_line: int = 1,
    skip_code_blocks: bool = True,
) -> List[IdentifierDiff]:
    """Check 3 (RV-D10-EN.11 中1, RV-D10-EN.12 軽4, RV-D10-EN.13 軽5, RV-D10-EN.16 軽2): Compare
    CommonMark inline code spans line-by-line (matching opening/closing backtick run lengths),
    excluding only code spans containing Japanese characters while reporting:
      - missing: orig ASCII code items absent from EN line
      - merged: orig ASCII code items absorbed into a larger new/changed EN code span
      - malformed: EN code spans with leading/trailing whitespace not present in orig,
        or lines whose total backtick count parity differs from orig
      - added: EN ASCII code items absent from orig line."""
    if len(orig_lines) != len(en_lines):
        raise ValueError(
            f"Line count mismatch between orig ({len(orig_lines)}) and en ({len(en_lines)})"
        )
    diffs: List[IdentifierDiff] = []
    in_fence = False
    for offset, (orig_line, en_line) in enumerate(zip(orig_lines, en_lines)):
        line_no = start_line + offset
        if orig_line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        orig_bt_all = [content for _, _, content in _iter_code_spans(orig_line)]
        en_bt_all = [content for _, _, content in _iter_code_spans(en_line)]
        orig_bt_set = set(orig_bt_all)
        orig_ascii = {s for s in orig_bt_all if s and not JA_CHAR_RE.search(s)}
        en_ascii = {s for s in en_bt_all if s and not JA_CHAR_RE.search(s)}

        orig_no_url = re.sub(r"\]\([^)]*\)", "]()", orig_line)
        en_no_url = re.sub(r"\]\([^)]*\)", "]()", en_line)

        en_only = sorted(en_ascii - orig_ascii)
        missing: List[str] = []
        merged: List[Tuple[str, str]] = []
        for tok in sorted(orig_ascii - en_ascii):
            absorbing = next(
                (en_tok for en_tok in en_only if len(en_tok) > len(tok) and _token_in_text(tok, en_tok)),
                None,
            )
            if absorbing is not None:
                merged.append((tok, absorbing))
            elif not _token_in_text(tok, en_no_url):
                missing.append(tok)

        malformed: List[str] = []
        for s in sorted({c for c in en_bt_all if c != c.strip() and c not in orig_bt_set}):
            malformed.append(f"spaced({s!r})")
        orig_bt_cnt = orig_line.count("`")
        en_bt_cnt = en_line.count("`")
        if (orig_bt_cnt % 2) != (en_bt_cnt % 2):
            malformed.append(f"backtick_parity(orig={orig_bt_cnt},en={en_bt_cnt})")

        added: List[str] = []
        for tok in en_only:
            if _token_in_text(tok, orig_no_url):
                continue
            added.append(tok)

        if missing or merged or malformed or added:
            diffs.append(
                IdentifierDiff(
                    line_no=line_no,
                    missing=tuple(missing),
                    merged=tuple(merged),
                    added=tuple(added),
                    orig_line=orig_line,
                    en_line=en_line,
                    malformed=tuple(malformed),
                )
            )
    return diffs


def _chapter_id_from_path(path: pathlib.Path) -> str:
    m = re.match(r"^(\d{2}-\d{2})-", path.name)
    return m.group(1) if m else path.stem


def _load_markdown_headings(path: pathlib.Path) -> Tuple[Set[str], Optional[str]]:
    """Return (set of all headings, H1 title) from a markdown file outside fenced blocks."""
    if not path.exists():
        return set(), None
    headings: Set[str] = set()
    h1: Optional[str] = None
    in_fence = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        m = re.match(r"^(#{1,6})\s+(.+?)\s*$", line)
        if m:
            title = m.group(2).strip()
            if len(m.group(1)) == 1 and h1 is None:
                h1 = title
            headings.add(title)
    return headings, h1


def _load_headings_tsv(
    tsv_path: Optional[pathlib.Path],
) -> Tuple[Dict[str, Set[str]], Dict[str, str]]:
    """Load (chapter -> set of en_heading, chapter -> H1 en_heading) from headings.tsv."""
    by_chap: Dict[str, Set[str]] = {}
    titles: Dict[str, str] = {}
    if tsv_path is None or not tsv_path.exists():
        return by_chap, titles
    for line in tsv_path.read_text(encoding="utf-8").splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) >= 4:
            chap, lvl, _, en_h = parts[0], parts[1], parts[2], parts[3]
            by_chap.setdefault(chap, set()).add(en_h)
            if lvl == "1":
                titles[chap] = en_h
    return by_chap, titles


def check_links_and_quoted_headings(
    en_path: pathlib.Path,
    en_lines: Sequence[str],
    *,
    headings_tsv: Optional[pathlib.Path] = None,
    skip_code_blocks: bool = True,
) -> List[LinkOrHeadingIssue]:
    """Check 4 (RV-D10-EN.11 B12 cond 1): Verify link label consistency to each target
    chapter (and match against translated target H1) and verify that quoted heading names
    (`"..." in [Chapter](...)` and `"..." above/below`) exist in the target chapter."""
    tsv_headings, tsv_titles = _load_headings_tsv(headings_tsv)
    self_headings, _ = _load_markdown_headings(en_path)
    if not self_headings:
        in_f = False
        for line in en_lines:
            if line.lstrip().startswith("```"):
                in_f = not in_f
                continue
            if not in_f:
                m = re.match(r"^(#{1,6})\s+(.+?)\s*$", line)
                if m:
                    self_headings.add(m.group(2).strip())

    target_cache: Dict[pathlib.Path, Tuple[Set[str], Optional[str]]] = {}

    def get_target_info(resolved: pathlib.Path) -> Tuple[Set[str], Optional[str]]:
        if resolved not in target_cache:
            target_cache[resolved] = _load_markdown_headings(resolved)
        return target_cache[resolved]

    links_by_target: Dict[pathlib.Path, List[Tuple[int, str, str]]] = {}
    issues: List[LinkOrHeadingIssue] = []
    in_fence = False

    for line_no, line in enumerate(en_lines, 1):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue

        # Collect markdown chapter links [label](target.md[#anchor])
        for m in re.finditer(r"\[([^\]]+)\]\(([^)]+)\)", line):
            label, raw_target = m.group(1), m.group(2)
            if raw_target.startswith(("http://", "https://", "#")):
                continue
            file_part = raw_target.split("#", 1)[0]
            if not file_part.endswith(".md"):
                continue
            resolved = (en_path.parent / file_part).resolve()
            links_by_target.setdefault(resolved, []).append((line_no, label, line))

        # Check quoted headings in another chapter:
        # `"H1" in [Chapter](target.md...)` or `"H1" and "H2" in [Chapter](target.md...)`
        for m in re.finditer(
            r'"([^"]+)"(?:\s+(?:and|or)\s+"([^"]+)")?\s+in\s+\[([^\]]+)\]\(([^)]+)\)',
            line,
        ):
            qs = [m.group(1)] + ([m.group(2)] if m.group(2) else [])
            raw_target = m.group(4)
            if raw_target.startswith(("http://", "https://")):
                continue
            file_part = raw_target.split("#", 1)[0]
            if not file_part.endswith(".md"):
                continue
            resolved = (en_path.parent / file_part).resolve()
            cid = _chapter_id_from_path(resolved)
            fhs, _ = get_target_info(resolved)
            # Only verify against translated target chapters (or headings registered in headings.tsv)
            en_fhs = {h for h in fhs if not JA_CHAR_RE.search(h)}
            known_hs = en_fhs | tsv_headings.get(cid, set())
            for q in qs:
                if q not in known_hs:
                    status = "target untranslated" if not en_fhs else "not found in target"
                    issues.append(
                        LinkOrHeadingIssue(
                            line_no=line_no,
                            kind="quoted_heading_missing",
                            target=f"{resolved.name} ({cid})",
                            detail=f'"{q}" ({status})',
                            en_line=line,
                        )
                    )

        # Check quoted headings in the same chapter: `"H" above` / `"H" below`
        for m in re.finditer(r'"([^"]+)"\s+(?:above|below)\b', line):
            q = m.group(1)
            if q not in self_headings:
                issues.append(
                    LinkOrHeadingIssue(
                        line_no=line_no,
                        kind="quoted_heading_missing",
                        target="SELF",
                        detail=f'"{q}" (not found in current chapter)',
                        en_line=line,
                    )
                )

    # Check link label consistency per target file
    for resolved, occs in sorted(links_by_target.items()):
        cid = _chapter_id_from_path(resolved)
        _, h1 = get_target_info(resolved)
        en_h1 = h1 if (h1 and not JA_CHAR_RE.search(h1)) else tsv_titles.get(cid)
        unique_labels = sorted({lbl for _, lbl, _ in occs})
        if len(unique_labels) > 1:
            for ln, lbl, line in occs:
                if en_h1 and lbl == en_h1:
                    continue
                issues.append(
                    LinkOrHeadingIssue(
                        line_no=ln,
                        kind="link_label_inconsistent",
                        target=resolved.name,
                        detail=f"label={lbl!r} (variants={unique_labels}, H1={en_h1!r})",
                        en_line=line,
                    )
                )
        elif en_h1 and unique_labels[0] != en_h1:
            for ln, lbl, line in occs:
                issues.append(
                    LinkOrHeadingIssue(
                        line_no=ln,
                        kind="link_label_title_mismatch",
                        target=resolved.name,
                        detail=f"label={lbl!r} != H1={en_h1!r}",
                        en_line=line,
                    )
                )

    issues.sort(key=lambda x: (x.line_no, x.kind, x.target))
    return issues


PREFIX_STOPWORDS: Set[str] = {
    "a", "an", "the", "this", "that", "these", "those", "each", "every", "any", "some", "no",
    "all", "both", "other", "another", "same", "such", "its", "their", "our", "my", "your",
    "his", "her", "whose", "which", "what", "of", "in", "on", "to", "for", "with", "from",
    "by", "as", "at", "into", "onto", "through", "during", "without", "between", "under",
    "over", "via", "per", "about", "after", "before", "since", "until", "within", "across",
    "against", "toward", "towards", "than", "unlike", "except", "beyond", "above", "below",
    "outside", "inside", "and", "or", "nor", "but", "if", "when", "while", "where", "not",
    "only", "also", "even", "just", "still", "then", "thus", "here", "there", "whether",
    "because", "although", "though", "unless", "whereas", "either", "neither", "is", "are",
    "was", "were", "be", "being", "been", "has", "have", "had", "do", "does", "did", "can",
    "cannot", "could", "may", "might", "must", "shall", "should", "will", "would", "one",
    "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "zero", "first",
    "second", "third", "single", "multiple", "own", "new", "old", "more", "most", "less",
    "least", "few", "many", "several", "various", "see", "using", "including", "excluding",
    "containing", "carrying", "holding", "taking", "returning", "giving", "making", "getting",
    "setting", "calling", "checking", "reading", "writing", "emitting", "producing",
    "creating", "running", "starting", "stopping", "entering", "leaving", "passing",
    "following", "matching", "handling", "reporting", "raising", "catching", "releasing",
    "dropping", "ignoring", "skipping", "omitting", "awaiting", "waiting", "blocking",
    "resuming", "capturing", "collecting", "allocating", "storing", "tracking", "recording",
    "showing", "printing", "defining", "specifying", "describing", "requiring", "allowing",
    "forbidding", "preventing", "accepting", "rejecting", "supporting", "providing",
    "preserving", "sharing", "copying", "moving", "transferring", "mapping", "binding",
    "resolving", "inferring", "evaluating", "executing", "compiling", "lowering",
    "desugaring", "parsing", "formatting", "inspecting", "comparing", "counting", "wrapping",
    "unwinding", "aborting", "exiting", "terminating", "canceling", "cancelling",
    "exceeding", "reaching", "hitting", "violating", "satisfying", "reads", "read", "writes",
    "write", "checks", "check", "calls", "call", "uses", "use", "takes", "take", "sets",
    "set", "produces", "produce", "emits", "emit", "returns", "return", "runs", "run",
    "starts", "start", "stops", "stop", "enters", "enter", "leaves", "leave", "passes",
    "pass", "gives", "give", "makes", "make", "gets", "get", "becomes", "become", "remains",
    "remain", "includes", "include", "requires", "require", "allows", "allow", "forbids",
    "forbid", "prevents", "prevent", "accepts", "accept", "rejects", "reject", "supports",
    "support", "provides", "provide", "defines", "define", "specifies", "specify",
    "describes", "describe", "follows", "follow", "matches", "match", "replaces", "replace",
    "removes", "remove", "adds", "add", "appends", "append", "inserts", "insert", "updates",
    "update", "resets", "reset", "clears", "clear", "closes", "close", "opens", "open",
    "waits", "wait", "awaits", "await", "sends", "send", "receives", "receive", "raises",
    "raise", "catches", "catch", "exceeds", "exceed", "reaches", "reach", "hits", "hit",
    "preserves", "preserve", "shares", "share", "copies", "copy", "moves", "move",
    "transfers", "transfer", "maps", "map", "binds", "bind", "resolves", "resolve", "infers",
    "infer", "evaluates", "evaluate", "executes", "execute", "compiles", "compile", "lowers",
    "lower", "desugars", "desugar", "parses", "parse", "formats", "format", "inspects",
    "inspect", "compares", "compare", "counts", "count", "wraps", "wrap", "unwinds",
    "unwind", "aborts", "abort", "exits", "exit", "terminates", "terminate", "cancels",
    "cancel", "resumes", "resume", "captures", "capture", "collects", "collect", "allocates",
    "allocate", "releases", "release", "drops", "drop", "ignores", "ignore", "skips", "skip",
    "omits", "omit", "stores", "store", "holds", "hold", "tracks", "track", "records",
    "record", "shows", "show", "prints", "print", "creates", "create", "triggers", "trigger",
    "causes", "cause", "handles", "handle", "reports", "report", "avoids", "avoid", "keeps",
    "keep", "carries", "carry", "contains", "contain", "means", "mean", "denotes", "denote",
    "represents", "represent", "indicates", "indicate", "assigns", "assign", "performs",
    "perform", "applies", "apply", "invokes", "invoke", "constructs", "construct", "builds",
    "build", "generates", "generate", "computes", "compute", "determines", "determine",
    "selects", "select", "chooses", "choose", "identifies", "identify", "detects", "detect",
    "finds", "find", "looks", "look", "searches", "search", "decision", "provisional",
    "rationale", "note", "example", "table", "section", "chapter", "vs",
}


def check_prefixed_glossary_terms(
    en_lines: Sequence[str],
    all_en_terms: Set[str],
    *,
    skip_code_blocks: bool = True,
) -> List[PrefixedTermHit]:
    """Check 5 (RV-D10-EN.12 B13 cond 2): List occurrences where a multi-word glossary English
    term is immediately preceded by a content word that does not form a longer registered
    glossary term (e.g. `language implementation limit` where glossary has `implementation limit`)."""
    multi_terms = sorted(
        {t.lower() for t in all_en_terms if len(re.split(r"[\s-]+", t.strip())) >= 2},
        key=len,
        reverse=True,
    )
    hits: List[PrefixedTermHit] = []
    in_fence = False
    for line_no, line in enumerate(en_lines, 1):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        prose = re.sub(r"\]\([^)]*\)", "]()", line)
        prose = _mask_code_spans(prose)
        matched_spans: List[Tuple[int, int]] = []
        for term in multi_terms:
            for m in compile_en_term_regex(term).finditer(prose):
                s_pos, e_pos = m.start(), m.end()
                # Skip only if strictly contained within an already-matched longer glossary term
                # (e.g. `standard library` inside `standard library source`), NOT partial overlaps
                # such as `language implementation` overlapping `implementation limit`.
                if any(os <= s_pos and e_pos <= oe for os, oe in matched_spans):
                    continue
                matched_spans.append((s_pos, e_pos))
                before = prose[:s_pos]
                pm = re.search(r"(?<![A-Za-z0-9_'\u2019-])([A-Za-z][A-Za-z0-9_-]*)\s+$", before)
                if not pm:
                    continue
                pw = pm.group(1)
                if pw.lower() in PREFIX_STOPWORDS:
                    continue
                combined = f"{pw.lower()} {term}"
                if combined in all_en_terms or any(et.endswith(combined) for et in all_en_terms):
                    continue
                hits.append(
                    PrefixedTermHit(
                        line_no=line_no,
                        prefix_word=pw,
                        matched_term=m.group(0),
                        glossary_term=term,
                        en_line=line,
                    )
                )
    hits.sort(key=lambda h: (h.line_no, h.glossary_term, h.prefix_word))
    return hits


# Priority English terms highlighted in Check 6 (`watch` category) in addition to all
# `†`-marked multi-word glossary terms (RV-D10-EN.13 軽5 (3)).
REVERSE_PRIORITY_EN_TERMS: Set[str] = {
    "path base",
    "call stack",
    "error type",
    "standalone",
}

# Extra non-headword watch terms mapped to expected Japanese substrings in orig lines.
REVERSE_EXTRA_WATCH: Dict[str, Tuple[str, ...]] = {
    "standalone": ("スタンドアロン",),
}

# Supplementary expected Japanese substrings for glossary English terms whose standalone
# Japanese form is registered under another headword (e.g. `正規形` for `normal form`).
REVERSE_EXTRA_JA_FOR_EN: Dict[str, Tuple[str, ...]] = {
    "normal form": ("正規形",),
}


def check_en_vs_orig_reverse(
    orig_lines: Sequence[str],
    en_lines: Sequence[str],
    entries: Sequence[GlossaryEntry],
    *,
    start_line: int = 1,
    skip_code_blocks: bool = True,
) -> List[ReverseTermHit]:
    """Check 6 (RV-D10-EN.13 軽5 (3), scope clarified in RV-D10-EN.14 中1(b)):
    Reverse EN-vs-orig glossary term check.

    Lists occurrences where a multi-word glossary English term (or priority watchword
    such as `standalone`) appears in EN prose on a line, while none of its corresponding
    Japanese glossary terms appear on the matching orig line. Uses longest-match span
    occupation on the EN line so longer glossary terms (e.g. `path base symbol`,
    `standalone mode`, `entry root directory`) do not trigger shorter sub-terms.
    Hits for `†`-marked terms and REVERSE_PRIORITY_EN_TERMS are tagged category='watch';
    other multi-word glossary terms are tagged category='glossary'.

    Scope limitation: This check catches RV-D10-EN.13 中2(a) and 軽3 shapes (where the
    orig line does not contain the glossary Japanese term), but by design cannot catch
    中1 or 中2(b) shapes (where the orig line contains the glossary Japanese term used in
    an ordinary or different sense, and EN rendered it with the glossary English term).
    Use Check 7 (`check_homonymous_terms` / `--check-homonyms`) to inspect those cases.
    """
    if len(orig_lines) != len(en_lines):
        raise ValueError(
            f"Line count mismatch between orig ({len(orig_lines)}) and en ({len(en_lines)})"
        )

    # Invert glossary entries: en_term (lowercase) -> (set of JA terms, is_watch)
    en_to_ja: Dict[str, Set[str]] = {}
    en_is_watch: Dict[str, bool] = {}

    for entry in entries:
        if not JA_CHAR_RE.search(entry.ja):
            continue
        for var in entry.en_variants:
            low = _normalize_dashes(var.strip()).lower()
            if not low:
                continue
            tokens = [t for t in re.split(r"[\s-]+", low) if t]
            if len(tokens) < 2 and low not in REVERSE_PRIORITY_EN_TERMS:
                continue
            en_to_ja.setdefault(low, set()).add(entry.ja)
            if entry.is_dagger or low in REVERSE_PRIORITY_EN_TERMS:
                en_is_watch[low] = True
            else:
                en_is_watch.setdefault(low, False)

    for en_w, ja_tuple in REVERSE_EXTRA_WATCH.items():
        en_to_ja.setdefault(en_w, set()).update(ja_tuple)
        en_is_watch[en_w] = True

    for en_k, ja_tuple in REVERSE_EXTRA_JA_FOR_EN.items():
        if en_k in en_to_ja:
            en_to_ja[en_k].update(ja_tuple)

    # Longest-match order so `path base symbol` / `standalone mode` consume before
    # `path base` / `standalone`.
    sorted_terms = sorted(en_to_ja.keys(), key=lambda t: (-len(t), t))
    term_regexes = [(t, compile_en_term_regex(t)) for t in sorted_terms]

    hits: List[ReverseTermHit] = []
    in_fence = False

    for offset, (orig_line, en_line) in enumerate(zip(orig_lines, en_lines)):
        line_no = start_line + offset
        if orig_line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if not en_line.strip():
            continue

        en_prose = re.sub(r"\]\([^)]*\)", "]()", _normalize_dashes(en_line))
        en_prose = _mask_code_spans(en_prose)
        orig_search = re.sub(r"\]\([^)]*\)", "]()", orig_line)

        occupied = [False] * len(en_prose)
        seen_on_line: Set[str] = set()

        for en_term, pat in term_regexes:
            for m in pat.finditer(en_prose):
                s_pos, e_pos = m.start(), m.end()
                if any(occupied[s_pos:e_pos]):
                    continue
                for pos in range(s_pos, e_pos):
                    occupied[pos] = True
                if en_term in seen_on_line:
                    continue
                expected_jas = sorted(en_to_ja[en_term])
                has_ja = any(ja in orig_search for ja in expected_jas)
                if not has_ja and en_term == "scope argument":
                    has_ja = bool(SPLIT_SCOPE_ARG_JA_RE.search(orig_search))
                if not has_ja:
                    seen_on_line.add(en_term)
                    hits.append(
                        ReverseTermHit(
                            line_no=line_no,
                            en_term=en_term,
                            matched_text=m.group(0),
                            expected_ja=tuple(expected_jas),
                            category="watch" if en_is_watch.get(en_term, False) else "glossary",
                            orig_line=orig_line,
                            en_line=en_line,
                        )
                    )
    hits.sort(key=lambda h: (h.line_no, 0 if h.category == "watch" else 1, h.en_term))
    return hits


# Glossary Japanese terms that are also commonly used in ordinary or non-glossary senses
# (RV-D10-EN.14 中1(b), RV-D10-EN.15 中1(b)). Check 7 lists one entry per `(orig line, term)`
# pair alongside EN words and JA annotations so reviewers and translators can inspect
# homonymous uses manually.
HOMONYMOUS_JA_TERMS: Tuple[str, ...] = (
    # Core 14 from RV-D10-EN.14 中1(b)
    "起点",
    "根",
    "定数",
    "誤りの型",
    "呼び出しの情報",
    "中断の印",
    "証明書",
    "選択肢",
    "解放",
    "契約",
    "字句",
    "正規形",
    "属性",
    "権限",
    # Additional homonymous glossary terms prone to ordinary/external-domain senses
    "パイプ",
    "リンク",
    "ストア",
    "問い合わせ",
    "修正案",
    "型の別名",
    "区画",
    "単位",
    "枠",
    "バージョン",
    "パッケージ",
    "リソース",
    # Added per RV-D10-EN.15 中1(b)
    "資源の不足",
    "レコード",
    "処理系",
)


def _extract_annotations_after_term(ja_line: str, ja_term: str) -> Tuple[str, ...]:
    """Extract English parenthetical annotations immediately following `ja_term` on `ja_line`."""
    cleaned = _strip_ja_non_prose(ja_line)
    anns: List[str] = []
    tlen = len(ja_term)
    start = 0
    n = len(cleaned)
    while True:
        idx = cleaned.find(ja_term, start)
        if idx == -1:
            break
        end = idx + tlen
        start = idx + 1
        if tlen == 1 and KANJI_RE.fullmatch(ja_term):
            prev_ch = cleaned[idx - 1] if idx > 0 else ""
            next_ch = cleaned[end] if end < n else ""
            if (prev_ch and KANJI_RE.fullmatch(prev_ch)) or (
                next_ch and KANJI_RE.fullmatch(next_ch)
            ):
                continue
        if end < n and cleaned[end] == "（":
            depth = 1
            j = end + 1
            while j < n and depth > 0:
                if cleaned[j] == "（":
                    depth += 1
                elif cleaned[j] == "）":
                    depth -= 1
                j += 1
            if depth == 0:
                inner = cleaned[end + 1 : j - 1]
                lead = inner.split("。", 1)[0].strip()
                if (
                    lead
                    and not JA_CHAR_RE.search(lead)
                    and re.search(r"[A-Za-z]", lead)
                    and "://" not in lead
                    and not NON_TERM_PAREN_RE.fullmatch(lead)
                ):
                    anns.append(lead)
    return tuple(anns)


def check_homonymous_terms(
    orig_lines: Sequence[str],
    en_lines: Sequence[str],
    entries: Sequence[GlossaryEntry],
    *,
    ja_lines: Optional[Sequence[str]] = None,
    homonyms: Sequence[str] = HOMONYMOUS_JA_TERMS,
    start_line: int = 1,
    skip_code_blocks: bool = True,
) -> List[HomonymTermHit]:
    """Check 7 (RV-D10-EN.14 中1(b), RV-D10-EN.15 中1(b) & 軽4): Read-only listing of
    homonymous glossary terms.

    Emits one entry per `(orig line, glossary term)` pair where a term in `homonyms`
    occurs on an orig line (extracted via the standard longest-match glossary matcher so
    longer compound terms such as `起点付きの範囲` or `定数式` do not shadow-fire),
    recording the matched glossary English words on the corresponding EN line and any
    bilingual annotations attached to that term on the aligned JA line. Intended purely
    for human inspection; does not affect pass/fail status.
    """
    if len(orig_lines) != len(en_lines):
        raise ValueError(
            f"Line count mismatch between orig ({len(orig_lines)}) and en ({len(en_lines)})"
        )

    homonym_set = set(homonyms)
    en_to_ja_idx: Dict[int, int] = {}
    if ja_lines is not None and start_line == 1:
        ja_to_en = _align_ja_to_en_index(ja_lines, en_lines)
        for j_i, e_i in ja_to_en.items():
            en_to_ja_idx[e_i] = j_i

    hits: List[HomonymTermHit] = []
    in_fence = False

    for offset, (orig_line, en_line) in enumerate(zip(orig_lines, en_lines)):
        line_no = start_line + offset
        if orig_line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if skip_code_blocks and in_fence:
            continue
        if not orig_line.strip():
            continue

        matched_counts = _find_glossary_term_counts_in_ja_line(orig_line, entries)
        hom_entries = [entry for entry, _ in matched_counts if entry.ja in homonym_set]
        if not hom_entries:
            continue

        en_prose = _mask_code_spans(re.sub(r"\]\([^)]*\)", "]()", _normalize_dashes(en_line)))
        ja_idx = en_to_ja_idx.get(offset)
        ja_line = ja_lines[ja_idx] if (ja_lines is not None and ja_idx is not None) else None
        ja_line_no = (ja_idx + 1) if ja_idx is not None else None

        for entry in hom_entries:
            variants: List[str] = list(entry.en_variants)
            for v in _expected_en_for_context(entry, orig_line):
                if v not in variants:
                    variants.append(v)
            if entry.ja == "正規形" and "normal form" not in variants:
                variants.append("normal form")

            en_found: List[str] = []
            for var in variants:
                for m in compile_en_term_regex(var).finditer(en_prose):
                    txt = m.group(0)
                    if txt not in en_found:
                        en_found.append(txt)

            ja_anns = (
                _extract_annotations_after_term(ja_line, entry.ja)
                if ja_line is not None
                else ()
            )
            hits.append(
                HomonymTermHit(
                    line_no=line_no,
                    ja_line_no=ja_line_no,
                    ja_term=entry.ja,
                    glossary_en=tuple(variants),
                    en_matched=tuple(en_found),
                    ja_annotations=ja_anns,
                    orig_line=orig_line,
                    en_line=en_line,
                    ja_line=ja_line,
                )
            )

    hits.sort(key=lambda h: (h.line_no, h.ja_term))
    return hits


def _read_lines_from_git(rev: str, rel_path: str) -> List[str]:
    proc = subprocess.run(
        ["git", "show", f"{rev}:{rel_path}"],
        capture_output=True,
        text=True,
        check=True,
    )
    return proc.stdout.splitlines()


def check_japanese_residue(en_lines: Sequence[str]) -> List[Tuple[int, str]]:
    hits = []
    for line_no, line in enumerate(en_lines, 1):
        chars = "".join(JA_RESIDUE_RE.findall(line))
        if chars:
            hits.append((line_no, chars))
    return hits


def run_self_test() -> None:
    """Run built-in self-tests verifying all checks (RV-D10-EN.04 中1 & RV-D10-EN.05 軽5)."""
    mini_glossary = """# 用語集

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 範囲引数 | scope argument | 定義 | 01-07 |
| 起点付きの範囲 | based range | 定義 | 01-07 |
| 設定ファイル | settings file | 定義 | 06-09 |
| 最近接偶数丸め | round half to even | 定義 | 01-04 |
| 受け渡しの予算 | value-transfer budget | 定義 | 03-10 |
| 選ばれない分岐 | unreachable branch † | 定義 | 01-05 |
| 型の正規形 | normal form | 定義 | 01-12 |
| フォーマッタ、正規形 | formatter, canonical form | 定義 | 06-03 |
| 選択肢 | alternative | 定義 | 01-05 |
| 脱糖 | desugaring | 定義 | 01-12 |
| 多相 | polymorphism | 定義 | 01-06 |
| 言語処理系、処理系 | language processor, language implementation | 定義 | 00-02 |
| 被覆 | covering † | 定義 | 01-07 |
| 組み込みの関数 | built-in function | 定義 | 03-06 |
| 依存 | dependency | 定義 | 06-09 |
| 組 | tuple † | 定義 | 01-05 |
"""
    with tempfile.TemporaryDirectory() as tmp:
        gpath = pathlib.Path(tmp) / "glossary.md"
        gpath.write_text(mini_glossary, encoding="utf-8")
        entries, known_en = load_glossary(gpath)

        # Case 1: Catch all 5 RV-D10-EN.04 mid-1 mismatches + builtin spelling + processor on 処理系.
        orig_bad = [
            "# テスト",
            "パスの範囲引数を指定する。",
            "起点付きの範囲は区別する。",
            "設定ファイルに書く。",
            "最近接偶数丸めを行う。",
            "受け渡しの予算を超える。",
            "組み込みの関数を呼ぶ。",
            "処理系が検査する。",
        ]
        en_bad = [
            "# Test",
            "Specify path range arguments.",
            "Base-prefixed ranges remain distinct.",
            "Write it in the configuration file.",
            "Perform round-to-nearest-even.",
            "Exceeds value-passing budgets.",
            "Call a builtin function.",
            "The language processor checks it.",
        ]
        m1 = check_orig_vs_en(orig_bad, en_bad, entries)
        bad_terms = {(m.line_no, m.ja_term) for m in m1}
        expected_bad = {
            (2, "範囲引数"),
            (3, "起点付きの範囲"),
            (4, "設定ファイル"),
            (5, "最近接偶数丸め"),
            (6, "受け渡しの予算"),
            (7, "組み込みの関数"),
            (8, "処理系"),
        }
        assert expected_bad == bad_terms, f"Case 1 failed: got {bad_terms}, expected {expected_bad}"

        # Case 2: Allow plurals, verb inflections, hyphens, morphological families, single-kanji boundary.
        orig_ok = [
            "# テスト",
            "範囲引数を複数書く。依存は複数ある。",
            "起点付きの範囲と設定ファイルと受け渡しの予算。",
            "最近接偶数丸めで丸める。",
            "表層の構文を脱糖し、多相な関数を被覆する。",
            "組み込みの仕組みでは組を返す。",
        ]
        en_ok = [
            "# Test",
            "Write multiple scope arguments. There are multiple dependencies.",
            "Based ranges, settings files, and value-transfer budgets.",
            "Round using round-half-to-even.",
            "Desugars surface syntax and covers polymorphic functions.",
            "The built-in mechanism returns a tuple.",
        ]
        m2 = check_orig_vs_en(orig_ok, en_ok, entries)
        assert m2 == [], f"Case 2 failed: unexpected mismatches {m2}"

        # Case 3 (RV-D10-EN.05 軽5): Duplicate term on same line where 1 of 2 is mistranslated.
        orig_dup = [
            "設定ファイルに書き、別の設定ファイルも読む。",
        ]
        en_dup = [
            "Write to a settings file and read another configuration file.",
        ]
        m3 = check_orig_vs_en(orig_dup, en_dup, entries)
        assert len(m3) == 1 and m3[0].ja_term == "設定ファイル" and m3[0].orig_count == 2 and m3[0].en_count == 1, (
            f"Case 3 failed: {m3}"
        )

        # Case 4 (RV-D10-EN.05 軽5): Context-sensitive 正規形 (type context -> normal form, formatter -> canonical form).
        orig_nf = [
            "内部の潜在効果の正規形を検査する。",
            "ソースを正規形に整形する。",
            "型の正規形と、潜在効果の正規形が一致しない。",
        ]
        en_nf = [
            "Checks the normal form of inner latent effects.",
            "Formats source into canonical form.",
            "Type normal form disagrees with canonical form of latent effects.",
        ]
        m4 = check_orig_vs_en(orig_nf, en_nf, entries)
        # Line 1 & 2 pass; Line 3 has 型の正規形 (normal form) OK, standalone 正規形 (type context -> normal form) appears only once total vs needed!
        assert len(m4) == 1 and m4[0].line_no == 3 and m4[0].ja_term == "正規形" and m4[0].expected_en == ("normal form",), (
            f"Case 4 failed: {m4}"
        )

        # Case 5: Check 2a catches JA bilingual annotation mismatches while allowing valid annotations.
        en_for_ja = [
            "# Test",
            "",
            "Untaken branches of `if` are not evaluated.",
            "The normal form of `T{x | p}` is unique.",
            "Built-in functions take scope arguments and settings files.",
        ]
        ja_mixed = [
            "# テスト",
            "",
            "> この文書は、[英語版](../../../design/01-spec/x.md)（`docs/design/01-spec/x.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/x.md`（blob `0000000000000000000000000000000000000000`）。英語版を正とし、食い違うときは英語版に従う。",
            "",
            "`if` の選ばれない分岐（unreachable branch）は評価しない。",
            "`T{x | p}` の正規形（canonical form）は一意である。",
            "組み込みの関数（built-in function。標準）は範囲引数（scope argument）と設定ファイル（settings file）を取る。",
        ]
        m5 = check_ja_annotations_vs_en(ja_mixed, en_for_ja, known_en)
        caught_ja = [(m.ja_line_no, m.en_line_no, m.annotated_en) for m in m5]
        expected_ja = [
            (5, 3, "unreachable branch"),
            (6, 4, "canonical form"),
        ]
        assert caught_ja == expected_ja, f"Case 5 failed: got {caught_ja}, expected {expected_ja}"

        # Case 6 (RV-D10-EN.05 軽5 / RV-D10-EN.11 中3): Check 2b catches missing JA annotations
        # (bare 選択肢 both outside and inside Japanese parens as `paren`) while ignoring
        # headings, link labels, quoted headings, English-only annotation parens, and annotated terms.
        ja_missing = [
            "# 選択肢の見出し",
            "",
            "> この文書は、[英語版](../../../design/01-spec/x.md)の日本語の訳である。",
            "",
            "分岐のコンマは選択肢の区切りである。",
            "選択肢（alternative）は左から調べ、[選択肢](x.md)の「選択肢」も見る（選択肢）。",
        ]
        m6 = check_ja_missing_annotations(ja_missing, entries)
        assert [(m.ja_line_no, m.ja_term, m.context) for m in m6] == [
            (5, "選択肢", "standalone"),
            (6, "選択肢", "paren"),
        ], f"Case 6 failed: {m6}"

        # Case 7: Code blocks skipped by default, checked when skip_code_blocks=False.
        orig_code = ["```text", "// 範囲引数", "```"]
        en_code = ["```text", "// range argument", "```"]
        assert check_orig_vs_en(orig_code, en_code, entries, skip_code_blocks=True) == []
        m7 = check_orig_vs_en(orig_code, en_code, entries, skip_code_blocks=False)
        assert len(m7) == 1 and m7[0].ja_term == "範囲引数"

        # Case 8 (RV-D10-EN.08 軽3): Split/coordinated forms of 範囲引数
        # (型・行・範囲・値引数, 範囲・値の引数, 範囲実引数) require scope argument(s)
        # and catch `range ... arguments` regressions.
        orig_split_bad = [
            "全型・行・範囲・値引数について証明する。",
            "型・行・範囲・値の引数を持たない。",
            "範囲実引数が空の規則である。",
        ]
        en_split_bad = [
            "Proves for all type/row/range/value arguments.",
            "Has no type, row, range, or value arguments.",
            "Rule with empty range actual arguments.",
        ]
        m8_bad = check_orig_vs_en(orig_split_bad, en_split_bad, entries)
        assert [(m.line_no, m.ja_term) for m in m8_bad] == [
            (1, "範囲引数"),
            (2, "範囲引数"),
            (3, "範囲引数"),
        ], f"Case 8 bad failed: {m8_bad}"

        en_split_ok = [
            "Proves for all type/row/scope/value arguments.",
            "Has no type, row, scope, or value arguments.",
            "Rule with empty scope actual arguments.",
        ]
        m8_ok = check_orig_vs_en(orig_split_bad, en_split_ok, entries)
        assert m8_ok == [], f"Case 8 ok failed: {m8_ok}"

        # Case 9 (RV-D10-EN.09 中1): Check 2b reports bare technical terms (including
        # formerly ORDINARY_JA_TERMS like 処理系/構成子) as category="term" AND reports
        # ordinary terms (like 依存) as category="ordinary" instead of silently hiding them,
        # while skipping Rule 4 mid-verb/mid-suffix positions.
        ja_cov = [
            "処理系が検査し、脱糖した後に依存を持つ。",
        ]
        m9 = check_ja_missing_annotations(ja_cov, entries)
        m9_pairs = [(m.ja_term, m.category) for m in m9]
        assert m9_pairs == [("処理系", "term"), ("依存", "ordinary")], (
            f"Case 9 failed: got {m9_pairs}"
        )
        m9_excl = check_ja_missing_annotations(ja_cov, entries, exclude_ordinary=True)
        assert [(m.ja_term, m.category) for m in m9_excl] == [("処理系", "term")], (
            f"Case 9 exclude_ordinary failed: {m9_excl}"
        )

        # Case 10 (RV-D10-EN.09 中2 / RV-D10-EN.10 軽3): Check 2c catches mid-verb and
        # general mid-compound/suffix annotations (including 管理/生成/識別) while allowing
        # valid noun+particle and independent followers (自体/以外).
        ja_mid = [
            "表層を脱糖（desugaring）した計算を型検査（type checking）器へ渡す。",
            "型検査（type checking）済みの値と型の整形式（well-formedness）性を見る。",
            "パッケージ（package）管理とバイトコード（bytecode）生成、パッケージ（package）識別。",
            "処理系（language implementation）で扱い、脱糖（desugaring）の規則しか使わない。ラムダ（lambda）自体はモジュール（module）以外。",
        ]
        m10 = check_ja_midword_annotations(ja_mid, known_en)
        m10_res = [(m.ja_line_no, m.annotated_en, m.kind) for m in m10]
        assert m10_res == [
            (1, "desugaring", "verb"),
            (1, "type checking", "suffix"),
            (2, "type checking", "suffix"),
            (2, "well-formedness", "suffix"),
            (3, "package", "suffix"),
            (3, "bytecode", "suffix"),
            (3, "package", "suffix"),
        ], f"Case 10 failed: got {m10_res}"

        # Case 11 (RV-D10-EN.10 情報1): Check 1 elevates ordinary term translated with a
        # conflicting glossary English word (e.g. 範囲 -> scope) to category="conflict",
        # so `--exclude-ordinary` never hides it.
        extra_glossary = mini_glossary + "| 範囲 | range | 定義 | 01-07 |\n| 有効範囲 | scope | 定義 | 01-03 |\n| レコード | record | 定義 | 01-05 |\n| 型クラス | type class | 定義 | 01-06 |\n| エフェクト | effect | 定義 | 01-07 |\n| 識別子 | identifier | 定義 | 01-01 |\n"
        gpath2 = pathlib.Path(tmp) / "glossary2.md"
        gpath2.write_text(extra_glossary, encoding="utf-8")
        entries2, _ = load_glossary(gpath2)
        m11 = check_orig_vs_en(
            ["相対範囲は root を起点にする。"],
            ["Relative scopes are anchored at root."],
            entries2,
            exclude_ordinary=True,
        )
        assert len(m11) == 1 and m11[0].ja_term == "範囲" and m11[0].category == "conflict", (
            f"Case 11 failed: {m11}"
        )

        # Case 12 (RV-D10-EN.10 軽1): Check 2b distinguishes standalone vs compound,
        # excluding middle dot `・` (U+30FB) from katakana word chars.
        ja_sc = [
            "レコード・型クラス・エフェクトの宣言と、レコード構文・小文字識別子。",
        ]
        m12 = check_ja_missing_annotations(ja_sc, entries2, exclude_ordinary=True)
        m12_res = [(m.ja_term, m.context) for m in m12]
        assert m12_res == [
            ("エフェクト", "standalone"),
            ("レコード", "standalone"),
            ("レコード", "compound"),
            ("型クラス", "standalone"),
            ("識別子", "compound"),
        ], f"Case 12 failed: got {m12_res}"

        # Case 13 (RV-D10-EN.11 中2, RV-D10-EN.12 軽4): `範囲付き原子` + `scoped atom` and
        # `scoped`/`scoping` must NOT trigger Check 1 `conflict`, while standalone `範囲` +
        # `scope`/`scopes` MUST trigger `conflict`.
        m13_ok = check_orig_vs_en(
            [
                "範囲付き原子の種類は File.Read である。",
                "範囲の検査は scoped atom と scoping を使う。",
            ],
            [
                "Scoped atom kinds are File.Read.",
                "Checking uses scoped atom and scoping.",
            ],
            entries2,
            exclude_ordinary=True,
        )
        assert [m for m in m13_ok if m.category == "conflict"] == [], (
            f"Case 13 ok failed: {m13_ok}"
        )
        m13_bad = check_orig_vs_en(
            [
                "範囲の検査は一つの範囲で行う。",
            ],
            [
                "The check uses one scope.",
            ],
            entries2,
            exclude_ordinary=True,
        )
        assert [(m.line_no, m.ja_term, m.category) for m in m13_bad] == [
            (1, "範囲", "conflict"),
        ], f"Case 13 bad failed: {m13_bad}"

        # Case 14 (RV-D10-EN.11 中3): Check 2b inspects Japanese-containing parentheses
        # and reports bare terms inside them with context='paren', while skipping annotated terms.
        extra_glossary3 = extra_glossary + "| 定数 | constant | 定義 | 01-03 |\n| 起点 | path base | 定義 | 01-07 |\n"
        gpath3 = pathlib.Path(tmp) / "glossary3.md"
        gpath3.write_text(extra_glossary3, encoding="utf-8")
        entries3, known_en3 = load_glossary(gpath3)
        ja_paren = [
            "宣言（関数、定数、レコード）と、注記済み（定数（constant）、レコード（record））。",
        ]
        m14 = check_ja_missing_annotations(ja_paren, entries3, exclude_ordinary=True)
        m14_res = [(m.ja_term, m.context) for m in m14]
        assert m14_res == [
            ("レコード", "paren"),
            ("定数", "paren"),
        ], f"Case 14 failed: got {m14_res}"
        # Nested Check 2a inside Japanese parens also catches mismatches.
        m14_2a = check_ja_annotations_vs_en(
            ["宣言（定数（constant）、レコード（wrong term））。"],
            ["Declarations (constants, records)."],
            known_en3,
        )
        assert [(m.annotated_en,) for m in m14_2a] == [("wrong term",)], (
            f"Case 14 nested Check 2a failed: {m14_2a}"
        )

        # Case 15 (RV-D10-EN.11 軽5): Check 2a accepts canonical `path base` annotation
        # when EN line uses the registered short form `base` (or `based`).
        m15 = check_ja_annotations_vs_en(
            [
                "起点付きの範囲（based range）は起点（path base）を比較する。",
                "起点（path base）と設定ファイル（wrong file）を使う。",
            ],
            [
                "Based ranges compare the same base.",
                "Uses the same base and a settings file.",
            ],
            known_en3,
        )
        assert [(m.ja_line_no, m.annotated_en) for m in m15] == [(2, "wrong file")], (
            f"Case 15 failed: {m15}"
        )

        # Case 16 (RV-D10-EN.11 中1, RV-D10-EN.12 軽4): Check 3 detects both missing and
        # replaced/added backticked identifiers on the same line (including on lines that also
        # contain a Japanese backtick metavariable), while allowing bare orig identifiers promoted to code.
        m16 = check_backtick_identifiers(
            [
                "誤りの確認と `finalize` と同じ具体化を行う。",
                "戻り値の型は Unit である。",
                "`名前#関数` と `finalize` を使う。",
            ],
            [
                "Error checking and `finish`-equivalent finalization.",
                "The return type is `Unit`.",
                "`name#function` and `finish` are used.",
            ],
        )
        assert len(m16) == 2 and (
            m16[0].line_no == 1
            and m16[0].missing == ("finalize",)
            and m16[0].merged == ()
            and m16[0].added == ("finish",)
        ) and (
            m16[1].line_no == 3
            and m16[1].missing == ("finalize",)
            and m16[1].merged == ()
            and m16[1].added == ("finish", "name#function")
        ), f"Case 16 failed: {m16}"

        # Case 17 (RV-D10-EN.11 B12 cond 1): Check 4 detects inconsistent link labels
        # to the same chapter and missing quoted heading references (cross-chapter and same-chapter).
        chap_a = pathlib.Path(tmp) / "01-04-types-basic.md"
        chap_a.write_text("# Basic types semantics\n\n### Integer literals\n", encoding="utf-8")
        chap_b = pathlib.Path(tmp) / "02-05-typechecker.md"
        chap_b_lines = [
            "# Type checker",
            "",
            "### Resolving type class constraints",
            "",
            'See "Integer literals" in [Basic types semantics](01-04-types-basic.md).',
            'See "Missing sec" in [Basic type semantics](01-04-types-basic.md).',
            'See "Type class constraint resolution" above.',
            'See "Resolving type class constraints" above.',
        ]
        chap_b.write_text("\n".join(chap_b_lines) + "\n", encoding="utf-8")
        m17 = check_links_and_quoted_headings(chap_b, chap_b_lines)
        m17_res = [(x.line_no, x.kind, x.target) for x in m17]
        assert m17_res == [
            (6, "link_label_inconsistent", "01-04-types-basic.md"),
            (6, "quoted_heading_missing", "01-04-types-basic.md (01-04)"),
            (7, "quoted_heading_missing", "SELF"),
        ], f"Case 17 failed: {m17_res}"

        # Case 18 (RV-D10-EN.12 B13 cond 2): Check 5 lists multi-word glossary English terms
        # preceded by an extra content word (e.g. `language implementation limit`), while
        # ignoring stopwords and registered longer glossary terms (`entry root directory`).
        pref_terms = {
            "implementation limit",
            "language implementation",
            "root directory",
            "entry root directory",
        }
        m18 = check_prefixed_glossary_terms(
            [
                "A language implementation limit is emitted.",
                "An implementation limit is emitted.",
                "The entry root directory holds the module.",
            ],
            pref_terms,
        )
        assert [(h.line_no, h.prefix_word, h.glossary_term) for h in m18] == [
            (1, "language", "implementation limit"),
        ], f"Case 18 failed: {m18}"

        # Case 19 (RV-D10-EN.13 軽5 (1) & (2)): CommonMark double-backtick code spans (02-10 L85
        # shape) produce no false positives, real diffs on the same line are still caught, and
        # an orig code span absorbed into a larger EN code span (02-09 L291 shape) is reported
        # under `merged`.
        m19 = check_backtick_identifiers(
            [
                "主メッセージは ``effects of `{function}` exceed `--allow-effects` `` とする。",
                "メッセージ ``a `b` c`` と `foo` を使う。",
                "たとえば `String.repeat(s: s, n: n)` は `n` が上限 ÷ `s` のバイト数を超えるかを確かめる。",
            ],
            [
                "The primary message is ``effects of `{function}` exceed `--allow-effects` ``.",
                "Uses message ``a `b` c`` and `bar`.",
                "For example, `String.repeat(s: s, n: n)` checks whether `n` exceeds `limit / byte length of s`.",
            ],
        )
        assert len(m19) == 2 and (
            m19[0].line_no == 2
            and m19[0].missing == ("foo",)
            and m19[0].merged == ()
            and m19[0].added == ("bar",)
        ) and (
            m19[1].line_no == 3
            and m19[1].missing == ()
            and m19[1].merged == (("s", "limit / byte length of s"),)
            and m19[1].added == ("limit / byte length of s",)
        ), f"Case 19 failed: {m19}"

        # Case 20 (RV-D10-EN.13 軽5 (3), scope clarified in RV-D10-EN.14 中1(b)): Check 6 reverse
        # EN-vs-orig glossary term check catches 中2(a) (`call stack`) and 軽3 (`standalone`) —
        # and any other glossary English term whose corresponding Japanese glossary term is
        # absent from the orig line (e.g. `始点` -> `path base`, `エラー型` -> `error type`),
        # while respecting longest-match (`path base symbol`, `standalone mode`).
        # Note: Check 6 CANNOT catch RV-D10-EN.13 中1 (`起点` in ordinary sense -> `path base`)
        # or 中2(b) (`誤りの型` in Rust sense -> `error type`) because the glossary Japanese word
        # IS present on the orig line; those are inspected via Check 7 (Case 21).
        rev_glossary = (
            extra_glossary3
            + "| 定数式 | constant expression | 定義 | 01-02 |\n"
            + "| 基準のディレクトリ | base directory | 定義 | 02-11 |\n"
            + "| パス変数 | path base symbol † | 定義 | 01-07 |\n"
            + "| 呼び出しの情報 | call stack † | 定義 | 02-08 |\n"
            + "| 誤りの型 | error type † | 定義 | 02-05 |\n"
            + "| スタンドアロンモード | standalone mode | 定義 | 00-03 |\n"
        )
        gpath4 = pathlib.Path(tmp) / "glossary4.md"
        gpath4.write_text(rev_glossary, encoding="utf-8")
        entries4, _ = load_glossary(gpath4)
        m20 = check_en_vs_orig_reverse(
            [
                "基準のディレクトリは、相対パスを解決する始点である。",
                "処理系のスタックを使い果たさないよう明示の積み重ねで辿る。",
                "専用のエラー型で返す。",
                "run単独は専用の所有者を持つ。",
                "起点とパス変数、呼び出しの情報、誤りの型、スタンドアロンモードを使う。",
                "パス変数は固定の記号である。",
                "処理系のスタックを使い果たさない。",
            ],
            [
                "The base directory is the path base for resolving relative paths.",
                "Traversal uses an explicit stack so as not to exhaust the language implementation's call stack.",
                "Returns a dedicated error type.",
                "Standalone run has its own owner.",
                "Uses a path base, a path base symbol, the call stack, an error type, and standalone mode.",
                "A path base symbol is a fixed symbol.",
                "Does not exhaust the language implementation's stack.",
            ],
            entries4,
        )
        m20_res = [(h.line_no, h.en_term, h.category) for h in m20]
        assert m20_res == [
            (1, "path base", "watch"),
            (2, "call stack", "watch"),
            (3, "error type", "watch"),
            (4, "standalone", "watch"),
        ], f"Case 20 failed: got {m20_res}"

        # Case 21 (RV-D10-EN.14 中1(b)): Check 7 lists homonymous glossary Japanese terms
        # alongside matched EN terms and JA annotations, including the actual 02-09 L80 shape
        # (orig `相対パスを解決する起点` + pre-fix EN `path base` + pre-fix JA `起点（path base）`),
        # the actual 02-09 L395 shape (`誤りの型` + `error type`), and 03-06 L524 (`定数`),
        # while Check 6 itself returns 0 hits on 02-09 L80 / L395.
        hom_orig = [
            "# ランタイム",
            "",
            "基準のディレクトリは、相対パスを解決する起点である。",
            "専用の誤りの型で返す。",
            "実用上の長さでは小さい定数になる。",
            "起点付きの範囲と定数式は長い術語である。",
        ]
        hom_en = [
            "# Runtime",
            "",
            "The base directory is the path base for resolving relative paths.",
            "Returns a dedicated error type.",
            "Becomes a small constant for practical lengths.",
            "Based ranges and constant expressions are longer terms.",
        ]
        hom_ja = [
            "# ランタイム",
            "",
            "> この文書は、[英語版](../../../design/02-impl/x.md)（`docs/design/02-impl/x.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/x.md`（blob `0000000000000000000000000000000000000000`）。英語版を正とし、食い違うときは英語版に従う。",
            "",
            "基準のディレクトリ（base directory）は、相対パスを解決する起点（path base）である。",
            "専用の誤りの型（error type）で返す。",
            "実用上の長さでは小さい定数になる。",
            "起点付きの範囲（based range）と定数式（constant expression）は長い術語である。",
        ]
        # Verify Check 6 cannot catch L3 (02-09 L80) or L4 (02-09 L395) because orig has 起点/誤りの型.
        assert check_en_vs_orig_reverse(hom_orig, hom_en, entries4) == [], (
            "Case 21 precondition failed: Check 6 unexpectedly matched homonymous orig terms"
        )
        m21 = check_homonymous_terms(hom_orig, hom_en, entries4, ja_lines=hom_ja)
        m21_res = [
            (h.line_no, h.ja_line_no, h.ja_term, h.en_matched, h.ja_annotations)
            for h in m21
        ]
        assert m21_res == [
            (3, 5, "起点", ("path base",), ("path base",)),
            (4, 6, "誤りの型", ("error type",), ("error type",)),
            (5, 7, "定数", ("constant",), ()),
        ], f"Case 21 failed: got {m21_res}"

        # Case 22 (RV-D10-EN.15 中1(b)): Check 7 catches the 03-09 L87 shape (`資源の不足` ->
        # `resource exhaustion` + JA `資源の不足（resource exhaustion）` vs `OS resource shortage`
        # without JA annotation), and `load_glossary` parses markdown table rows containing
        # escaped `\|` (the `パイプ` row with `` `x \|> e` ``) so Check 1, 2b, and 7 see it.
        pipe_res_glossary = (
            rev_glossary
            + "| 資源の不足 | resource exhaustion † | 上限で止まること | 01-09 |\n"
            + "| パイプ | pipe | `x \\|> e` の形の構文 | 01-02 |\n"
        )
        gpath5 = pathlib.Path(tmp) / "glossary5.md"
        gpath5.write_text(pipe_res_glossary, encoding="utf-8")
        entries5, _ = load_glossary(gpath5)
        loaded_ja5 = {e.ja: e.en_variants for e in entries5}
        assert loaded_ja5.get("パイプ") == ("pipe",), f"Case 22 pipe load failed: {loaded_ja5.get('パイプ')}"
        assert loaded_ja5.get("資源の不足") == ("resource exhaustion",), (
            f"Case 22 resource load failed: {loaded_ja5.get('資源の不足')}"
        )

        hom5_orig = [
            "# ネットワーク",
            "",
            "一つの接続だけの失敗と資源の不足では失敗を返さない。",
            "資源の不足でやり直すまで待つ。",
            "読み手のいないパイプへ書き込む。",
        ]
        hom5_en = [
            "# Network",
            "",
            "Does not return failure for single-connection failures or resource exhaustion.",
            "Waits before retrying after OS resource shortage.",
            "Writing to a pipe with no reader.",
        ]
        hom5_ja = [
            "# ネットワーク",
            "",
            "> この文書は、[英語版](../../../design/03-interop/x.md)（`docs/design/03-interop/x.md`）の日本語の訳である。訳の元: 英語版 `docs/design/03-interop/x.md`（blob `0000000000000000000000000000000000000000`）。英語版を正とし、食い違うときは英語版に従う。",
            "",
            "一つの接続だけの失敗と資源の不足（resource exhaustion）では失敗を返さない。",
            "資源の不足でやり直すまで待つ。",
            "読み手のいないパイプへ書き込む。",
        ]
        m22_hom = check_homonymous_terms(hom5_orig, hom5_en, entries5, ja_lines=hom5_ja)
        m22_res = [
            (h.line_no, h.ja_line_no, h.ja_term, h.en_matched, h.ja_annotations)
            for h in m22_hom
        ]
        assert m22_res == [
            (3, 5, "資源の不足", ("resource exhaustion",), ("resource exhaustion",)),
            (4, 6, "資源の不足", (), ()),
            (5, 7, "パイプ", ("pipe",), ()),
        ], f"Case 22 homonyms failed: got {m22_res}"
        # Also verify `パイプ` participates in Check 1 and Check 2b.
        m22_c1 = check_orig_vs_en(["パイプでつなぐ。"], ["Chains with an arrow."], entries5)
        assert len(m22_c1) == 1 and m22_c1[0].ja_term == "パイプ", f"Case 22 Check 1 failed: {m22_c1}"
        m22_c2b = check_ja_missing_annotations(["パイプでつなぐ。"], entries5, exclude_ordinary=True)
        assert [(m.ja_term, m.context) for m in m22_c2b] == [("パイプ", "standalone")], (
            f"Case 22 Check 2b failed: {m22_c2b}"
        )

        # Case 23 (RV-D10-EN.16 軽2): Check 3 detects malformed code spans (06-04 L255 shape
        # where Japanese quotes around inline code were turned into single backticks, splitting
        # into space-edged spans, plus odd/mismatched backtick parity) while accepting properly
        # quoted inline code and orig-matched double-backtick spans.
        m23 = check_backtick_identifiers(
            [
                "テキスト形式では、通常の「called `Process.exit` with status 1」の行は出さない。",
                "テキスト形式では、通常の「called `Process.exit` with status 1」の行は出さない。",
                "テキスト形式では、通常の「called `Process.exit` with status 1」の行は出さない。",
                "主メッセージは ``invalid Skill document name `{name}` `` とする。",
            ],
            [
                "In text format, the ordinary `called `Process.exit` with status 1` line is omitted.",
                "In text format, the ordinary `called `Process.exit` with status 1 line is omitted.",
                'In text format, the ordinary "called `Process.exit` with status 1" line is omitted.',
                "The primary message is ``invalid Skill document name `{name}` ``.",
            ],
        )
        assert len(m23) == 2 and (
            m23[0].line_no == 1
            and m23[0].malformed == ("spaced(' with status 1')", "spaced('called ')")
        ) and (
            m23[1].line_no == 2
            and m23[1].malformed == ("spaced('called ')", "backtick_parity(orig=2,en=3)")
        ), f"Case 23 failed: {m23}"

        # Case 24 (RV-D10-EN.21 日本語版 軽1): Check 2b treats a following `（...）` as
        # already annotated ONLY when its leading segment is an English annotation matching
        # the term (`（English）` or `（English。...）`), so non-annotation parens such as
        # `処理系（Rust）`, `処理系（Rust の VM）`, `契約（`PureRow`）`, and
        # `ファイル単位のエフェクトの宣言（docs/todo の TODO-206）` are reported until merged.
        c24_glossary = (
            pipe_res_glossary
            + "| 契約 | contract | 定義 | 01-06 |\n"
            + "| 構成子 | constructor | 定義 | 01-05 |\n"
            + "| 継続 | continuation | 定義 | 01-07 |\n"
            + "| 型検査 | type checking | 定義 | 02-05 |\n"
            + "| 型の整形式 | well-formedness | 定義 | 01-12 |\n"
            + "| ファイル単位のエフェクトの宣言 | file-level effect declaration | 定義 | 01-07 |\n"
        )
        gpath6 = pathlib.Path(tmp) / "glossary6.md"
        gpath6.write_text(c24_glossary, encoding="utf-8")
        entries6, _ = load_glossary(gpath6)
        ja_c24_bad = [
            "処理系（Rust）と処理系（Rust の VM とランタイム）を使う。",
            "同じ形の契約（`StandardModel.PureRow`）とファイル単位のエフェクトの宣言（docs/todo の TODO-206 の追加部分）。",
        ]
        m24_bad = check_ja_missing_annotations(ja_c24_bad, entries6, exclude_ordinary=True)
        m24_bad_res = [(m.ja_line_no, m.ja_term, m.context) for m in m24_bad]
        assert m24_bad_res == [
            (1, "処理系", "standalone"),
            (1, "処理系", "standalone"),
            (2, "ファイル単位のエフェクトの宣言", "standalone"),
            (2, "契約", "standalone"),
        ], f"Case 24 bad failed: got {m24_bad_res}"
        ja_c24_ok = [
            "処理系（language implementation。Rust）と処理系（language implementation。Rust の VM とランタイム）を使う。",
            "同じ形の契約（contract。`StandardModel.PureRow`）とファイル単位のエフェクトの宣言（file-level effect declaration。docs/todo の TODO-206 の追加部分）。",
        ]
        m24_ok = check_ja_missing_annotations(ja_c24_ok, entries6, exclude_ordinary=True)
        assert m24_ok == [], f"Case 24 ok failed: {m24_ok}"

        # Case 25 (RV-D10-EN.21 日本語版 中1): Check 2b classifies quantifier/modifier-prefixed
        # compounds (`全構成子`, `旧構成子（パス…）`, `保存継続`) and `〜器`/`〜性` forms
        # (`型検査器`, `型の整形式性`) under context='prefixed', skips them once annotated
        # after the whole compound, and keeps `レコード構文`/`小文字識別子` as 'compound'.
        ja_c25 = [
            "全構成子と旧構成子（パスは除く）と保存継続と型検査器と型の整形式性と小文字識別子。",
            "全構成子（constructor）と旧構成子（constructor。パスは除く）と保存継続（continuation）と型検査器（type checker）と型の整形式性（well-formedness）。",
        ]
        m25 = check_ja_missing_annotations(ja_c25, entries6, exclude_ordinary=True)
        m25_res = [(m.ja_line_no, m.ja_term, m.context) for m in m25]
        assert m25_res == [
            (1, "型の整形式", "prefixed"),
            (1, "型検査", "prefixed"),
            (1, "構成子", "prefixed"),
            (1, "構成子", "prefixed"),
            (1, "識別子", "compound"),
            (1, "継続", "prefixed"),
        ], f"Case 25 failed: got {m25_res}"

        # Case 26 (RV-D10-EN.22 情報2): use the full English compound, not just its tail.
        gpath7 = pathlib.Path(tmp) / "glossary7.md"
        gpath7.write_text(
            c24_glossary
            + "| エフェクト | effect | 定義 | 01-07 |\n"
            + "| ハンドラ | handler | 定義 | 01-07 |\n"
            + "| 純粋 | pure | 定義 | 01-07 |\n",
            encoding="utf-8",
        )
        entries7, known7 = load_glossary(gpath7)
        ja_compound = ["エフェクトハンドラ（effect handler）が動く。"]
        assert check_ja_annotations_vs_en(ja_compound, ["Effect handlers run."], known7) == []
        m26 = check_ja_annotations_vs_en(ja_compound, ["A handler runs."], known7)
        assert len(m26) == 1 and m26[0].annotated_en == "effect handler", m26
        m26_missing = check_ja_missing_annotations(ja_compound, entries7, exclude_ordinary=True)
        assert [(m.ja_term, m.context) for m in m26_missing] == [("エフェクト", "compound")]
        assert check_ja_midword_annotations(ja_compound, known7) == []

        # Case 27 (RV-D10-EN.22 軽8・情報2・情報7): distinguish 非純粋 and 純粋性 from 純粋.
        ja_pure = [
            "非純粋な式と純粋性を調べる。",
            "非純粋（pure）な式と純粋性（pure）を調べる。",
            "非純粋（impure）な式と純粋性（purity）を調べる。",
            "非純粋（impure。関数の性質）と純粋（pure）な式を調べる。",
        ]
        m27 = check_ja_missing_annotations(ja_pure, entries7, exclude_ordinary=True)
        assert [(m.ja_line_no, m.context, m.expected_en) for m in m27] == [
            (1, "prefixed", ("impure",)),
            (1, "prefixed", ("purity",)),
            (2, "prefixed", ("impure",)),
            (2, "prefixed", ("purity",)),
        ], m27

    # Case 28 (RV-D10-EN.22 後半 中1): punctuation-only lines and range boundaries.
    assert check_japanese_residue([
        "ASCII (), punctuation … and λ",
        "`Float`（binary64）、`Float32`。",
        "Fullwidth Ａ＝",
        "かな漢",
        "\u3000\u303F\uFF00\uFFEF",
    ]) == [
        (2, "（）、。"),
        (3, "Ａ＝"),
        (4, "かな漢"),
        (5, "\u3000\u303F\uFF00\uFFEF"),
    ]

    print("SELF_TEST: OK (28/28 cases passed)")


def main(argv: Optional[Sequence[str]] = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check glossary term consistency across orig/EN/JA design chapters."
    )
    parser.add_argument("--self-test", action="store_true", help="Run built-in self-tests")
    parser.add_argument(
        "--glossary",
        type=pathlib.Path,
        default=pathlib.Path("docs/ja/design/00-overview/00-04-glossary.md"),
        help="Path to the Japanese 4-column glossary",
    )
    parser.add_argument(
        "--headings-tsv",
        type=pathlib.Path,
        default=pathlib.Path(
            "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/d10/en/headings.tsv"
        ),
        help="Path to headings.tsv for Check 4",
    )
    parser.add_argument("--orig", type=pathlib.Path, help="Original Japanese markdown file")
    parser.add_argument(
        "--orig-git",
        help="Read original Japanese file via `git show REV:PATH` (format: REV:PATH)",
    )
    parser.add_argument(
        "--orig-start-line",
        type=int,
        default=1,
        help="1-based start line slice in --orig (for split parts like 01-12.part1.md)",
    )
    parser.add_argument(
        "--orig-end-line",
        type=int,
        default=0,
        help="1-based inclusive end line slice in --orig (0 = end of file)",
    )
    parser.add_argument("--en", type=pathlib.Path, help="English markdown file")
    parser.add_argument("--ja", type=pathlib.Path, help="Japanese translation markdown file")
    parser.add_argument(
        "--include-code-blocks",
        action="store_true",
        help="Also run checks inside fenced code blocks",
    )
    parser.add_argument(
        "--exclude-ordinary",
        action="store_true",
        help="Hide high-frequency ordinary-word hits in Check 1",
    )
    parser.add_argument(
        "--check-identifiers",
        action="store_true",
        help="Run Check 3 (backtick identifier missing/replaced diff; requires --orig/--orig-git)",
    )
    parser.add_argument(
        "--check-links",
        action="store_true",
        help="Run Check 4 (link label consistency and quoted heading existence)",
    )
    parser.add_argument(
        "--check-prefixed-terms",
        action="store_true",
        help="Run Check 5 (list multi-word glossary English terms preceded by an extra content word)",
    )
    parser.add_argument(
        "--check-reverse-terms",
        action="store_true",
        help="Run Check 6 (reverse EN-vs-orig glossary term check; requires --orig/--orig-git)",
    )
    parser.add_argument(
        "--check-homonyms",
        action="store_true",
        help="Run Check 7 (read-only listing of homonymous glossary terms with EN words & JA annotations; requires --orig/--orig-git)",
    )
    parser.add_argument(
        "--check-japanese-residue",
        action="store_true",
        help="List remaining Japanese and fullwidth characters in EN (including code and URLs)",
    )
    parser.add_argument(
        "--report-only",
        action="store_true",
        help="Always exit 0 even when mismatches are found",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        run_self_test()
        return 0

    if not args.en:
        parser.error("--en is required unless --self-test is specified")

    entries, known_en = load_glossary(args.glossary)
    en_lines = args.en.read_text(encoding="utf-8").splitlines()
    skip_code = not args.include_code_blocks
    total_issues = 0
    orig_lines: Optional[List[str]] = None
    s_idx = max(1, args.orig_start_line) - 1

    if args.orig or args.orig_git:
        if args.orig_git:
            rev, rel = args.orig_git.split(":", 1)
            orig_all = _read_lines_from_git(rev, rel)
        else:
            orig_all = args.orig.read_text(encoding="utf-8").splitlines()
        e_idx = args.orig_end_line if args.orig_end_line > 0 else len(orig_all)
        orig_lines = orig_all[s_idx:e_idx]
        m1 = check_orig_vs_en(
            orig_lines,
            en_lines,
            entries,
            start_line=s_idx + 1,
            skip_code_blocks=skip_code,
            exclude_ordinary=args.exclude_ordinary,
        )
        term_cnt = sum(1 for m in m1 if m.category == "term")
        conf_cnt = sum(1 for m in m1 if m.category == "conflict")
        ord_cnt = sum(1 for m in m1 if m.category == "ordinary")
        print(
            f"[Check 1: orig-vs-EN] {args.en}: {len(m1)} hits "
            f"(term={term_cnt}, conflict={conf_cnt}, ordinary={ord_cnt})"
        )
        for m in m1:
            exp = " / ".join(m.expected_en)
            print(
                f"  L{m.line_no} [{m.category}] {m.ja_term} "
                f"(orig={m.orig_count}, en={m.en_count}) -> expected [{exp}]"
            )
            print(f"    ORIG: {m.orig_line[:160]}")
            print(f"    EN  : {m.en_line[:160]}")
        total_issues += len(m1)

    ja_lines_loaded: Optional[List[str]] = None
    if args.ja:
        ja_lines = args.ja.read_text(encoding="utf-8").splitlines()
        ja_lines_loaded = ja_lines
        m2a = check_ja_annotations_vs_en(
            ja_lines, en_lines, known_en, skip_code_blocks=skip_code
        )
        print(f"[Check 2a: JA-annotation-vs-EN] {args.ja}: {len(m2a)} hits")
        for m in m2a:
            print(
                f"  JA L{m.ja_line_no} (EN L{m.en_line_no}): "
                f"{m.ja_prefix}（{m.annotated_en}） not found on EN line"
            )
            print(f"    EN  : {m.en_line[:160]}")
        total_issues += len(m2a)

        m2b = check_ja_missing_annotations(
            ja_lines,
            entries,
            skip_code_blocks=skip_code,
            exclude_ordinary=args.exclude_ordinary,
        )
        m2b_ts = sum(1 for m in m2b if m.category == "term" and m.context == "standalone")
        m2b_tp = sum(1 for m in m2b if m.category == "term" and m.context == "paren")
        m2b_tx = sum(1 for m in m2b if m.category == "term" and m.context == "prefixed")
        m2b_tc = sum(1 for m in m2b if m.category == "term" and m.context == "compound")
        m2b_ord = sum(1 for m in m2b if m.category == "ordinary")
        print(
            f"[Check 2b: JA-missing-annotation] {args.ja}: {len(m2b)} hits "
            f"(term_standalone={m2b_ts}, term_paren={m2b_tp}, term_prefixed={m2b_tx}, term_compound={m2b_tc}, ordinary={m2b_ord})"
        )
        for m in m2b:
            exp = " / ".join(m.expected_en)
            print(
                f"  JA L{m.ja_line_no} [{m.category}:{m.context}]: "
                f"bare {m.ja_term} (expected [{exp}])"
            )
        total_issues += len(m2b)

        m2c = check_ja_midword_annotations(ja_lines, known_en, skip_code_blocks=skip_code)
        print(f"[Check 2c: JA-midword-annotation] {args.ja}: {len(m2c)} hits")
        for m in m2c:
            print(
                f"  JA L{m.ja_line_no} [{m.kind}]: "
                f"{m.ja_prefix}（{m.annotated_en}）+{m.following}"
            )
        total_issues += len(m2c)

    if args.check_identifiers and orig_lines is not None:
        m3 = check_backtick_identifiers(
            orig_lines, en_lines, start_line=s_idx + 1, skip_code_blocks=skip_code
        )
        miss_cnt = sum(len(x.missing) for x in m3)
        merge_cnt = sum(len(x.merged) for x in m3)
        malf_cnt = sum(len(x.malformed) for x in m3)
        add_cnt = sum(len(x.added) for x in m3)
        print(
            f"[Check 3: backtick-identifiers] {args.en}: {len(m3)} lines "
            f"(missing={miss_cnt}, merged={merge_cnt}, malformed={malf_cnt}, added_or_replaced={add_cnt})"
        )
        for x in m3:
            merged_fmt = [f"{o} -> {e}" for o, e in x.merged]
            print(
                f"  L{x.line_no}: missing={list(x.missing)} merged={merged_fmt} "
                f"malformed={list(x.malformed)} added={list(x.added)}"
            )
        total_issues += miss_cnt + merge_cnt + malf_cnt

    if args.check_links:
        m4 = check_links_and_quoted_headings(
            args.en, en_lines, headings_tsv=args.headings_tsv, skip_code_blocks=skip_code
        )
        print(f"[Check 4: links-and-quoted-headings] {args.en}: {len(m4)} hits")
        for x in m4:
            print(f"  L{x.line_no} [{x.kind}] {x.target}: {x.detail}")
        total_issues += len(m4)

    if args.check_prefixed_terms:
        m5 = check_prefixed_glossary_terms(en_lines, known_en, skip_code_blocks=skip_code)
        print(f"[Check 5: prefixed-glossary-terms] {args.en}: {len(m5)} hits")
        for h in m5:
            print(f"  L{h.line_no}: {h.prefix_word} + {h.matched_term} (glossary: {h.glossary_term})")

    if args.check_reverse_terms and orig_lines is not None:
        m6 = check_en_vs_orig_reverse(
            orig_lines, en_lines, entries, start_line=s_idx + 1, skip_code_blocks=skip_code
        )
        watch_cnt = sum(1 for h in m6 if h.category == "watch")
        gloss_cnt = sum(1 for h in m6 if h.category == "glossary")
        print(
            f"[Check 6: reverse-glossary-terms] {args.en}: {len(m6)} hits "
            f"(watch={watch_cnt}, glossary={gloss_cnt})"
        )
        for h in m6:
            exp_ja = " / ".join(h.expected_ja)
            print(
                f"  L{h.line_no} [{h.category}] {h.matched_text} "
                f"(glossary: {h.en_term} -> expected JA [{exp_ja}])"
            )

    if args.check_homonyms and orig_lines is not None:
        m7 = check_homonymous_terms(
            orig_lines,
            en_lines,
            entries,
            ja_lines=ja_lines_loaded,
            start_line=s_idx + 1,
            skip_code_blocks=skip_code,
        )
        en_hit_cnt = sum(1 for h in m7 if h.en_matched)
        ja_ann_cnt = sum(1 for h in m7 if h.ja_annotations)
        print(
            f"[Check 7: homonymous-terms (read-only)] {args.en}: {len(m7)} hits "
            f"(en_matched={en_hit_cnt}, ja_annotated={ja_ann_cnt})"
        )
        for h in m7:
            g_en = " / ".join(h.glossary_en)
            en_m = ", ".join(h.en_matched) if h.en_matched else "(other)"
            ja_a = ", ".join(h.ja_annotations) if h.ja_annotations else "(none)"
            ja_loc = f" / JA L{h.ja_line_no}" if h.ja_line_no is not None else ""
            print(
                f"  L{h.line_no}{ja_loc} [{h.ja_term}] glossary=[{g_en}] "
                f"| EN_matched=[{en_m}] | JA_ann=[{ja_a}]"
            )
            print(f"    ORIG: {h.orig_line[:160]}")
            print(f"    EN  : {h.en_line[:160]}")

    if args.check_japanese_residue:
        residue = check_japanese_residue(en_lines)
        print(
            f"[Japanese residue] {args.en}: {len(residue)} lines "
            f"({sum(len(chars) for _, chars in residue)} characters)"
        )
        for line_no, chars in residue:
            points = " ".join(f"U+{ord(c):04X}" for c in chars)
            print(f"  L{line_no}: {points}")
        total_issues += len(residue)

    if total_issues > 0 and not args.report_only:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
