#!/usr/bin/env python3
"""D10 のコメント変更でずれた診断台帳のバイト範囲を一時ファイルへ出す。"""

import argparse
from bisect import bisect_right
from collections import Counter
from functools import lru_cache
import json
from pathlib import Path
import re

from relocate_golden_offsets import comment_positions, git, relocate


LOCATION = re.compile(
    rb'"location"\s*:\s*\{\s*"source"\s*:\s*("(?:[^"\\]|\\.)*")'
    rb'\s*,\s*"start"\s*:\s*(\d+)\s*,\s*"end"\s*:\s*(\d+)\s*,'
    rb'\s*"path"\s*:\s*null\s*,\s*"index"\s*:\s*null\s*\}'
)


def flat_locations(node):
    if isinstance(node, dict):
        location = node.get("location")
        if isinstance(location, dict) and isinstance(location.get("source"), str):
            if isinstance(location.get("start"), int) and isinstance(location.get("end"), int):
                yield location["source"], location["start"], location["end"]
        for item in node.values():
            yield from flat_locations(item)
    elif isinstance(node, list):
        for item in node:
            yield from flat_locations(item)


def byte_positions(source, before, after, start, end):
    if not 0 <= start <= end <= len(before):
        raise ValueError(f"{source}: position outside original source: [{start}, {end})")
    old, new = comment_positions(source, before, after)
    starts = [pos for pos, _ in old]
    new_start, new_end = (
        relocate(bisect_right(starts, pos), 0, pos, old, new)[1] for pos in (start, end)
    )
    if before[start:end] != after[new_start:new_end]:
        raise ValueError(f"{source}: diagnostic points to edited bytes: [{start}, {end})")
    return new_start, new_end


def relocate_ledger(data, sources):
    # 構造と字面を照合し、対応していない書式の位置を黙って飛ばさない。
    matches = list(LOCATION.finditer(data))
    keys = [(json.loads(m[1]), int(m[2]), int(m[3])) for m in matches]
    if Counter(keys) != Counter(flat_locations(json.loads(data))):
        raise ValueError("unsupported location fields in fixture")
    edits = []
    changes = []
    for match, (source, start, end) in zip(matches, keys):
        pair = sources(source)
        if pair is None:
            continue
        new_start, new_end = byte_positions(source, *pair, start, end)
        if (start, end) == (new_start, new_end):
            continue
        changes.append((source, start, end, new_start, new_end))
        for field, value in ((2, new_start), (3, new_end)):
            edits.append((*match.span(field), str(value).encode()))
    for start, end, value in reversed(edits):
        data = data[:start] + value + data[end:]
    return data, changes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", help="revision before the comment-only source edits")
    parser.add_argument("--inputs-at", required=True, help="revision after the comment-only source edits")
    parser.add_argument("--fixture-at", required=True, help="revision with the original, unrelocated fixture")
    parser.add_argument("--output", required=True, type=Path, help="new candidate file, not the ledger")
    parser.add_argument("fixture", help="repository-relative JSON fixture path")
    args = parser.parse_args()

    changed = set(git("diff", "--name-only", "--diff-filter=M", "--no-renames", "-z",
                      args.base, args.inputs_at, "--", "crates/benitoite/testdata").split(b"\0"))

    @lru_cache(maxsize=None)
    def sources(source):
        path = f"crates/benitoite/{source}"
        if path.encode() not in changed or not path.endswith(".bnt"):
            return None
        return tuple(git("show", f"{rev}:{path}") for rev in (args.base, args.inputs_at))

    data = git("show", f"{args.fixture_at}:{args.fixture}")
    updated, changes = relocate_ledger(data, sources)
    with args.output.open("xb") as stream:
        stream.write(updated)
    for source, start, end, new_start, new_end in changes:
        print(f"{source}: [{start}, {end}) -> [{new_start}, {new_end}) "
              f"({new_start - start:+}, {new_end - end:+} bytes)")
    print(f"Relocated {len(changes)} locations; evidence and approvals are unchanged.")


if __name__ == "__main__":
    main()
