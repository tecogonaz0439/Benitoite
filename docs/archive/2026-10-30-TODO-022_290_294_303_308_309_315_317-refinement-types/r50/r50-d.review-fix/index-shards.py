"""区間の全件書き出しを、入力順を保つ索引として collect へ渡す。"""
import argparse
import json
import os
from pathlib import Path

NAMES = ("interval-summary.json", "interval-manifest.json", "interval-material.json",
         "interval-observations.json", "interval-manifest-corpus.json")
SHARDS = ["golden", *(f"{start}:{start+100}" for start in range(0, 1000, 100))]


def index(target, paths):
    assert all(path.is_file() for path in paths), target
    target.write_text(json.dumps(dict(kind="interval-source-index", version=1,
                                     sources=[os.path.relpath(path, target.parent) for path in paths]),
                                 separators=(",", ":")) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path, help="golden および seed の書き出しを置いたディレクトリ")
    parser.add_argument("output", type=Path, help="集めた区間の入力の置き場")
    args = parser.parse_args()
    interval = args.output / "named-programs-interval"
    interval.mkdir(parents=True)
    shards = [args.exports / shard for shard in SHARDS]
    for filename in NAMES:
        index(interval / filename, [shard / "named-programs-interval" / filename for shard in shards])
    # collect は旧 corpus の入力名だけを使う。各元文書を入力順に参照する。
    filename = "named-programs-corpus.json"
    index(args.output / filename, [shard / filename for shard in shards])
