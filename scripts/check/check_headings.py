#!/usr/bin/env python3
"""処理系・テスト・道具から引く見出しを英語版の設計書と照合する。"""

import argparse
from bisect import bisect_right
from collections.abc import Iterator
from dataclasses import dataclass
from itertools import chain
from pathlib import Path
import re
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
SOURCE_ROOTS = ("crates", "scripts", "tools", "fuzz")
HEADING = re.compile(r"^ {0,3}(#{1,6})[ \t]+(.+?)[ \t]*$")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
REFERENCE = re.compile(
    r"(?<![0-9])(?P<chapter>[0-9]{2}-[0-9]{2})「[^」\n]+」(?:・?「[^」\n]+」)*"
)
QUOTED = re.compile(r"「([^」\n]+)」")
CHAPTER_PREFIX = re.compile(r"(?<![0-9-])([0-9]{2}-[0-9]{2})(?:\s*の)?\s*(?=「)")
BLOCK_QUOTE = re.compile(r"「([^「」]+)」")
COMMENT_PREFIX = re.compile(r"^[ \t]*(//[!/]?|--|#|\*(?!/))[ \t]*")
CONTINUATION = re.compile(r"\s*(?:(?:[、・]|および)\s*)*")
SAME_CHAPTER = re.compile(r"同\s*$")
MARKER = re.compile(r"^[\ufeff \t]*//[ \t]*spec[ \t]*:[ \t]*(.*)$")
MARKER_TARGET = re.compile(r"([0-9]{2}-[0-9]{2})[ \t]+(.+)")
RENDERED_MARKER = re.compile(r"^[ \t]*[0-9]+ \| (//[ \t]*spec:.*?)(?:\\u\{D\})?$")
IGNORED_DIRS = {".git", ".lake", "target", "__pycache__"}
BINARY_SUFFIXES = {".png", ".wasm", ".bin", ".tar", ".gz", ".zip", ".pdf", ".olean", ".ilean"}
FROZEN_COPY = Path("tools/syntax-measure/variants/V00")


@dataclass(frozen=True)
class Reference:
    line: int
    kind: str
    chapter: str
    name: str
    start: int
    end: int


def design_headings(root: Path, translated: bool = False) -> dict[tuple[str, str], set[int]]:
    headings: dict[tuple[str, str], set[int]] = {}
    design = root / ("docs/ja/design" if translated else "docs/design")
    for path in [design / "README.md", *sorted(design.glob("[0-9][0-9]-*/[0-9][0-9]-[0-9][0-9]-*.md"))]:
        chapter = "README" if path.name == "README.md" else path.name[:5]
        fence = ""
        for line in path.read_text(encoding="utf-8").splitlines():
            delimiter = FENCE.fullmatch(line)
            if fence:
                if delimiter and delimiter[1].startswith(fence) and not delimiter[2].strip():
                    fence = ""
                continue
            if delimiter:
                fence = delimiter[1]
                continue
            if match := HEADING.fullmatch(line):
                headings.setdefault((chapter, match[2]), set()).add(len(match[1]))
    return headings


def source_paths(root: Path, *, all_paths=False) -> Iterator[Path]:
    # 未追跡の作業も検査する。ビルドの生成物・外部を指すシンボリックリンクは読まない。
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--",
         *(() if all_paths else SOURCE_ROOTS)],
        cwd=root,
    )
    for name in sorted(set(output.decode("utf-8", errors="surrogateescape").split("\0")) - {""}):
        path = Path(name)
        if (IGNORED_DIRS.intersection(path.parts) or path.suffix in BINARY_SUFFIXES
                or (not all_paths and FROZEN_COPY in path.parents)):
            continue
        if (root / path).is_file() and not (root / path).is_symlink():
            yield path


def references(path: Path, text: str) -> Iterator[Reference]:
    """区分 B の初回の置換表と同じ範囲から参照を取る。"""
    offset = 0
    for number, line in enumerate(text.splitlines(keepends=True), 1):
        for match in REFERENCE.finditer(line):
            for quote in QUOTED.finditer(line, match.start(), match.end()):
                yield Reference(number, "comment", match["chapter"], quote[1],
                                offset + quote.start(1), offset + quote.end(1))
        offset += len(line)
    yield from marker_references(path, text)


def marker_references(path: Path, text: str) -> Iterator[Reference]:
    if path.suffix not in {".rs", ".bnt", ".formatted", ".stderr"}:
        return
    offset = 0
    for number, line in enumerate(text.splitlines(keepends=True), 1):
        # 埋め込んだ自己検査用の文字列は対象外である。ゴールデンの表示例は入力と同じ印を引く。
        marker_text = line.rstrip("\r\n")
        marker_offset = 0
        if path.name.endswith(".stderr") and (rendered := RENDERED_MARKER.fullmatch(marker_text)):
            marker_text = rendered[1]
            marker_offset = rendered.start(1)
        if marker := MARKER.fullmatch(marker_text):
            target = MARKER_TARGET.fullmatch(marker[1].rstrip())
            start = offset + marker_offset + marker.start(1)
            if target:
                yield Reference(number, "marker", target[1], target[2],
                                start + target.start(2), start + target.end(2))
            else:
                yield Reference(number, "marker", "", marker[1], start, start + len(marker[1]))
        offset += len(line)


@dataclass(frozen=True)
class BlockLine:
    joined: int
    original: int
    number: int


def prose_blocks(text: str) -> Iterator[tuple[str, list[BlockLine]]]:
    # 空行とコメントの前置きの変わり目で前の章番号を忘れる。
    offset = joined = 0
    prev_prefix = ""
    contents: list[str] = []
    lines: list[BlockLine] = []
    for number, line in enumerate(text.splitlines(keepends=True), 1):
        prefix = COMMENT_PREFIX.match(line)
        start = prefix.end() if prefix else len(line) - len(line.lstrip(" \t"))
        body = line[start:].rstrip()
        prefix_type = prefix[1] if prefix else ""
        if lines and (not body or prefix_type != prev_prefix):
            yield "\n".join(contents), lines
            contents, lines, joined = [], [], 0
        if body:
            contents.append(body)
            lines.append(BlockLine(joined, offset + start, number))
            joined += len(body) + 1
        prev_prefix = prefix_type
        offset += len(line)
    if lines:
        yield "\n".join(contents), lines


def comment_references(text: str, headings: set[tuple[str, str]],
                       old_names: set[str]) -> Iterator[Reference]:
    if "「" not in text:
        return
    for block, lines in prose_blocks(text):
        if "「" not in block:
            continue
        explicit = {m.end(): m[1] for m in CHAPTER_PREFIX.finditer(block)}
        starts = [line.joined for line in lines]
        previous = None
        previous_chapter = ""
        recent_chapter = ""
        for quote in BLOCK_QUOTE.finditer(block):
            gap = block[previous.end():quote.start()] if previous else block[:quote.start()]
            chapter = explicit.get(quote.start(), "")
            if not chapter:
                if previous_chapter and CONTINUATION.fullmatch(gap):
                    chapter = previous_chapter
                elif SAME_CHAPTER.search(gap):
                    chapter = recent_chapter
            parts = [line.strip() for line in quote[1].splitlines()]
            names = (" ".join(parts), "".join(parts))
            name = next((name for name in names if (chapter, name) in headings),
                        next((name for name in names if name in old_names), names[0]))
            if chapter or name in old_names:
                start, end = quote.span(1)
                first = lines[bisect_right(starts, start) - 1]
                last = lines[bisect_right(starts, end) - 1]
                yield Reference(first.number, "comment" if chapter else "legacy", chapter, name,
                                first.original + start - first.joined, last.original + end - last.joined)
            previous = quote
            previous_chapter = chapter
            recent_chapter = chapter or recent_chapter


def problems(root: Path, include_lean: bool, *, sources=None) -> tuple[int, list[str]]:
    headings = set(design_headings(root))
    old_names = {name for _, name in design_headings(root, translated=True)} - {name for _, name in headings}
    count = 0
    errors = []
    source_root = root if sources is None else sources
    for path in source_paths(source_root, all_paths=sources is not None):
        if path.suffix == ".lean" and not include_lean:
            continue
        contents = (source_root / path).read_bytes().decode("utf-8", errors="surrogateescape")
        for ref in chain(comment_references(contents, headings, old_names), marker_references(path, contents)):
            count += 1
            # Rust のテストの印には、言語仕様以外の章への参照もある。
            if (ref.chapter, ref.name) in headings:
                continue
            where = f"{path.as_posix()}:{ref.line}"
            if ref.kind == "legacy":
                errors.append(f"{where}: obsolete heading without a chapter: {ref.name}")
            elif not ref.chapter:
                errors.append(f"{where}: malformed spec marker: {ref.name}")
            else:
                errors.append(f"{where}: {ref.kind} heading not found: {ref.chapter} {ref.name}")
    if not count:
        errors.append("no design heading references found")
    return count, errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--sources", type=Path, help="read references from a separate Git working tree")
    parser.add_argument("--include-lean", action="store_true", help="also check references in .lean files")
    args = parser.parse_args()
    count, errors = problems(args.root, args.include_lean, sources=args.sources)
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    print(f"Design heading references: {count} checked, {len(errors)} invalid")
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
