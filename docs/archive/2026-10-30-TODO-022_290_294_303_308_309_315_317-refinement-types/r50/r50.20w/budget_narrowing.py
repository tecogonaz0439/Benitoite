# -*- coding: utf-8 -*-
"""予算の分割で受理が狭くなる反例 budget-narrowing.bnt を作る（RV-R50 段末のレビューの軽-2）。

外側で非 Top の At の結果 outer を作り、同じ関数の中に四つのラムダを置く。各ラムダは旧の checkPathIn の
bind を 2 個、At の bind を 4,096 個持つ。最後に outer を Result.Ok(value) で開き pathInValue で射影する。
At の bind は scripts/check/generate-budget.py と同じく 32 個ずつの match の腕に置く（費用は bind の数で決まり、
連続した一万超の bind の深い入れ子を避けるためである）。
使い方: python3 -B budget_narrowing.py <出力の .bnt> [--at-binds N]
--at-binds 4095 は対照である（各ラムダの At の Run が 16,380 になり、分割の後も全体の上限を超えない）。
"""
import hashlib
import sys
from pathlib import Path

LAMBDAS = 4
LEGACY_BINDS = 2
AT_BINDS = 4096


def padding(count):
    arms = []
    for arm, start in enumerate(range(0, count, 32)):
        binds = "".join(f' bind padding{i} <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/a", path: input)\n'
                        for i in range(min(32, count - start)))
        arms.append(f" case {arm} ->\n{binds} ()\n")
    return " match 0 with\n" + "".join(arms) + " case _ -> ()\n end match\n"


def source(at_binds=AT_BINDS):
    legacy = "".join(f' bind legacy{i} <- Scope.checkPathIn(pattern: "/data/a", path: input)\n'
                     for i in range(LEGACY_BINDS))
    chunk = "lambda() -> String\n" + legacy + padding(at_binds) + ' return "padding"\n end lambda'
    text = "import Benitoite.Unofficial.Scope\n"
    text += "function sample(bases: Scope.PathBases, input: String) -> String\n"
    text += ' bind outer <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)\n'
    text += "".join(f" bind _ <- invoke(action: {chunk})\n" for _ in range(LAMBDAS))
    text += " return match outer with\n"
    text += " case Result.Ok(value) -> Scope.pathInValue(path: value)\n"
    text += ' case Result.Error(_) -> "missing"\n'
    text += " end match\nend function\n"
    text += "function invoke(action: function() -> String) -> String\n return action()\nend function\n"
    # benitoite check は main を求める。main は検査の対象の sample を呼ばない。
    text += "function main() -> Unit\n return ()\nend function\n"
    return text


def main():
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--at-binds", type=int, default=AT_BINDS)
    args = parser.parse_args()
    output = args.output
    data = source(args.at_binds).encode("utf-8")
    output.write_bytes(data)
    print(f"{output.name} {len(data)} bytes sha256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
