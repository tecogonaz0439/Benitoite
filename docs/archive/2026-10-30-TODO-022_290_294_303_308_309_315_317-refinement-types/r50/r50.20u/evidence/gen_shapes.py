"""R50.20u の形ごとの入力を作る。tools/bench/compare を引数に取り、出力先へ .bnt を書く。

使い方: python3 gen_shapes.py <repo>/tools/bench/compare <出力先>
"""
import sys
from pathlib import Path

sys.path.insert(0, sys.argv[1])
from scenarios import builders  # noqa: E402

out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
HDR = 'import Benitoite.Trait\nimport Benitoite.Unofficial.IO.Console\n'
MAIN = 'function main() -> Unit uses Console.Write\n Console.writeLine(Trait.Show.show(f(1)))\nend function\n'


def write(name, text):
    (out / f'{name}.bnt').write_text(text, encoding='utf-8')


# 比較の入力（束縛の連なりと別名とリストのリテラル）
for n in [1, 2, 4, 8, 16, 32, 64, 96, 112, 120, 124, 128, 256, 500, 990, 1024]:
    write(f'list-concat-{n}', builders.repeated_source('list', 'repeat', n, 0, 'concatenate'))
for n in [1, 4, 16, 64, 100, 128, 200, 256, 500, 990, 1000, 5000]:
    # 整数の束縛の連なり（篩なし）
    t = HDR + 'function f(a: Integer) -> Integer\n bind x0 <- a\n'
    t += ''.join(f' bind x{i} <- x{i-1} + 1\n' for i in range(1, n + 1))
    write(f'int-bind-{n}', t + f' return x{n}\nend function\n' + MAIN.replace('f(1)', 'f(0)'))
    # 文の並び
    t = HDR + 'function main() -> Unit uses Console.Write\n'
    write(f'stmt-{n}', t + ''.join(f' Console.writeLine("{i}")\n' for i in range(n)) + 'end function\n')
for n in [4, 64, 128]:
    # 篩付きの結果の連なり、別名なし
    t = HDR + 'function g(input: List[Integer]) -> List[List[Integer]]\n bind x0: List[Integer] <- []\n'
    t += ''.join(f' bind x{i} <- List.concatenate(xs: x{i-1}, ys: [{i}])\n' for i in range(1, n + 1))
    t += f' return [x{n}]\nend function\n'
    write(f'concat-noalias-{n}', t + 'function main() -> Unit uses Console.Write\n Console.writeLine(Trait.Show.show(g([])))\nend function\n')
for n in [16, 64, 128, 256, 500, 990]:
    # 左結合の演算の連なり
    write(f'op-chain-{n}', HDR + 'function f(a: Integer) -> Integer\n return a' + ' + 1' * n + '\nend function\n' + MAIN)
    # else if の連なり
    e = ' else '.join(f'if a = {i} then {i}' for i in range(n)) + f' else {n} end if'
    write(f'elif-{n}', HDR + 'function f(a: Integer) -> Integer\n return ' + e + '\nend function\n' + MAIN)
for n in [16, 24, 32, 40, 48, 64, 128, 256]:
    # 篩の述語の連言
    p = ' and '.join(f'{i} < x + {i+1}' for i in range(n))
    write(f'pred-and-{n}', HDR + f'function f(a: Integer{{x | {p}}}) -> Integer\n return a\nend function\n' + MAIN)
for n in [16, 64]:
    # 篩付きの注釈を持つ束縛の連なり（64 は応答器がメモリを使い尽くす。上限なしで走らせない）
    t = HDR + 'function f(a: Integer{v | 0 < v}) -> Integer{v | 0 < v}\n bind x0: Integer{v | 0 < v} <- a\n'
    t += ''.join(f' bind x{i}: Integer{{v | 0 < v}} <- x{i-1} + 1\n' for i in range(1, n + 1))
    write(f'refined-bind-{n}', t + f' return x{n}\nend function\n' + MAIN)
