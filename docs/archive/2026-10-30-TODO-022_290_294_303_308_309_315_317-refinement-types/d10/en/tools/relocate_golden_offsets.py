#!/usr/bin/env python3
"""D10 のコメント変更前後のバイト列からゴールデンの位置だけを更新する。"""

import argparse
import json
from pathlib import Path
import re
import subprocess


ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / "AGENTS.md").is_file())
CRATE = ROOT / "crates/benitoite"
POINT = rb'\{"line":(\d+),"column":(\d+),"offset":(\d+)\}'
SPAN = re.compile(rb'"file":("(?:[^"\\]|\\.)*"),"start":' + POINT + b',"end":' + POINT)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def positions(lines):
    start = 0
    for line in lines:
        yield start, line
        start += len(line)


def comment_positions(name, before, after):
    previous = before.splitlines(keepends=True)
    current = after.splitlines(keepends=True)
    if len(previous) != len(current):
        raise ValueError(f"{name}: line count changed")
    for old, new in zip(previous, current):
        old_ending = old[len(old.rstrip(b"\r\n")):]
        new_ending = new[len(new.rstrip(b"\r\n")):]
        if old != new and (
            not all(line.removeprefix(b"\xef\xbb\xbf").lstrip(b" \t").startswith(b"//") for line in (old, new))
            or old_ending != new_ending
        ):
            raise ValueError(f"{name}: non-comment or line ending changed")
    return list(positions(previous)), list(positions(current))


def relocate(line, column, offset, old, new):
    old_start, old_line = old[line - 1]
    new_start, new_line = new[line - 1]
    relative = offset - old_start
    if not 0 <= relative <= len(old_line):
        raise ValueError(f"position outside line {line}: {offset}")
    if new_line == old_line:
        return column, new_start + relative
    # BOM の例は変えたコメントと同じ行の単独 CR を指す。印の内部にある位置は推測しない。
    if new_line[:relative] == old_line[:relative]:
        return column, new_start + relative
    delta = len(new_line) - len(old_line)
    if relative + delta >= 0 and old_line[relative:] == new_line[relative + delta:]:
        width = len(new_line.decode("utf-8")) - len(old_line.decode("utf-8"))
        return column + width, new_start + relative + delta
    raise ValueError(f"position inside edited line {line}: {offset}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", help="revision for the golden expectations and the original source")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()

    changes = {}
    for filename in git("diff", "--name-only", "--no-renames", "-z", args.base, "--", "*.bnt").split(b"\0"):
        if not filename:
            continue
        relative = filename.decode()
        path = ROOT / relative
        previous = git("show", f"{args.base}:{relative}")
        changes[path] = comment_positions(relative, previous, path.read_bytes())

    def replace(match):
        source = (CRATE / json.loads(match[1])).resolve()
        if source not in changes:
            return match[0]
        old, new = changes[source]
        result = match[0]
        for l, c, o in ((5, 6, 7), (2, 3, 4)):
            line, column, offset = (int(match[i]) for i in (l, c, o))
            new_column, new_offset = relocate(line, column, offset, old, new)
            for group, value in ((o, new_offset), (c, new_column)):
                start, end = match.span(group)
                result = result[:start - match.start()] + str(value).encode() + result[end - match.start():]
        return result

    pending = []
    for path in sorted((CRATE / "testdata").rglob("*")):
        if not path.name.endswith((".diag.json", ".stdout")) or not path.is_file():
            continue
        data = path.read_bytes()
        if SPAN.search(data) is None:
            continue
        base = git("show", f"{args.base}:{path.relative_to(ROOT).as_posix()}")
        updated = SPAN.sub(replace, base)
        if data not in (base, updated):
            raise ValueError(f"{path.relative_to(ROOT)}: golden differs from both base and expected relocation")
        if updated != data:
            pending.append((path, updated))
    for path, data in pending:
        print(path.relative_to(ROOT))
        if args.apply:
            path.write_bytes(data)
    print(f"{'Updated' if args.apply else 'Would update'} {len(pending)} golden files")


if __name__ == "__main__":
    main()
