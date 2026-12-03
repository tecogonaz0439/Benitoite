"""定義の差の列挙と、受理監査のバイナリ鮮度の境界を確かめる。"""
import ast
import os
import tempfile
from pathlib import Path
from audit_definitions import compare_definitions, declarations

HERE = Path(__file__).resolve().parent
source = '''/- outer /- inner -/ -/
mutual
  inductive X where
    | c : X
  @[inline] @[specialize] def f : String := "def fake := 1"
end
private abbrev A := Nat
instance : Inhabited A := ⟨0⟩
structure S where
  val : Nat
class K where
  k : Int
opaque o : Nat := 0
'''
assert {k[0] for k in declarations(source)} == {
    'def', 'abbrev', 'instance', 'inductive', 'structure', 'class', 'opaque'}
mutants = [('inductive', '| c : X', '| c : X\n    | d : X'),
           ('def', 'fake := 1', 'fake := 2'), ('abbrev', 'A := Nat', 'A := Int'),
           ('instance', '⟨0⟩', '⟨1⟩'), ('structure', 'val : Nat', 'val : Int'),
           ('class', 'k : Int', 'k : Nat'), ('opaque', 'o : Nat := 0', 'o : Nat := 1')]
for kind, old, new in mutants:
    report = compare_definitions({'x'}, {'x'}, lambda _: source, lambda _: source.replace(old, new))
    assert [row['kind'] for row in report['changed']] == [kind], (kind, report)
comments = compare_definitions({'x'}, {'x'}, lambda _: source, lambda _: source.replace('outer', 'other'))
assert not comments['changed']
print('宣言七種類の本体の変更を各一件として検出（def/abbrev/instance/inductive/structure/class/opaque）: OK')
print('匿名instance・多重属性・入れ子のコメント・文字列中の偽の宣言・コメントだけの変更: OK')

# CLIの全件再実行を始めず、実台本の鮮度判定そのものを取り出して試す。
tree = ast.parse((HERE / 'audit-acceptance.py').read_text())
function = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'binary_freshness')
namespace = {}
exec(compile(ast.Module(body=[function], type_ignores=[]), 'binary_freshness', 'exec'), namespace)
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    input = root / 'X.lean'
    input.write_text('def x := 0')
    binary = root / 'surfaceCheck'
    binary.write_text('compiled')
    os.utime(input, ns=(10, 10))
    os.utime(binary, ns=(20, 20))
    assert namespace['binary_freshness'](binary, root)['source_count'] == 1
    os.utime(input, ns=(30, 30))
    try:
        namespace['binary_freshness'](binary, root)
    except RuntimeError:
        pass
    else:
        raise AssertionError('stale binary was accepted')
print('新しいバイナリを許可し、古いバイナリを拒否: OK')

# B2レビュー所見3: 宣言の属性と、定理の後の独立したコマンド。
forms = [
    ('def f := 0\n', '@[csimp]\ndef f := 0\n', 'def'),
    ('theorem t : True := by trivial\n', '@[csimp]\ntheorem t : True := by trivial\n', 'declaration_attributes'),
    ('def f := 0\n', 'def f := 0\nattribute [implemented_by g] f\n', 'attribute'),
    ('theorem t : True := by trivial\n', 'theorem t : True := by trivial\nnotation "z" => 1\n', 'notation'),
    ('theorem t : True := by trivial\n', 'theorem t : True := by trivial\nmacro_rules\n | `(z) => `(1)\n', 'macro_rules')]
for before, after, expected in forms:
    report = compare_definitions({'x'}, {'x'}, lambda _: before, lambda _: after)
    assert any(row['kind'] == expected for row in report['changed'] + report['added']), (expected, report)
for command in ['infixl:65 " +++ " => Nat.add', 'syntax "z" : term',
                'macro "z" : term => `(1)', 'elab "z" : term => return Lean.mkNatLit 1',
                'deriving instance Repr for Nat']:
    report = compare_definitions({'x'}, {'x'}, lambda _: '', lambda _: command + '\n')
    assert report['added'], command
print('前行の@[csimp]・attribute [implemented_by]・notation・macro_rulesを差として検出: OK')
print('infixl・syntax・macro・elab・deriving instanceを独立した差として検出: OK')

# B3レビュー所見3: 宣言の外側の文脈も独立に比較する。
for before, after, kind in [
    ('variable {n : Nat}\n', 'variable {n : Int}\n', 'variable'),
    ('open Nat in\ndef f := 0\n', 'open Int in\ndef f := 0\n', 'open'),
    ('set_option maxRecDepth 10 in\ndef f := 0\n', 'set_option maxRecDepth 20 in\ndef f := 0\n', 'set_option'),
    ('export Nat (add)\n', 'export Nat (sub)\n', 'export')]:
    report = compare_definitions({'x'}, {'x'}, lambda _: before, lambda _: after)
    assert any(row['kind'] == kind for row in report['changed']), (kind, report)
print('variable・open … in・set_option … in・exportの差を独立して検出: OK')

# B4レビュー所見4: include/omit/universeと、同じ字面の局所コマンドの移動。
for before, after, kind in [
    ('include h\n', 'include k\n', 'include'),
    ('omit h in\ntheorem t : True := by trivial\n', 'omit k in\ntheorem t : True := by trivial\n', 'omit'),
    ('universe u\n', 'universe v\n', 'universe')]:
    report = compare_definitions({'x'}, {'x'}, lambda _: before, lambda _: after)
    assert any(row['kind'] == kind for row in report['changed']), (kind, report)
for kind, command in [('set_option','set_option maxRecDepth 50 in'), ('open','open Nat in'), ('omit','omit h in')]:
    before = command + '\ndef f := 0\ndef g := 1\n'
    after = 'def f := 0\n' + command + '\ndef g := 1\n'
    report = compare_definitions({'x'}, {'x'}, lambda _: before, lambda _: after)
    assert any(row['kind'] == kind for row in report['changed']), (kind, report)
print('include・omit … in・universeの差と、同じset_option/open/omitの宣言間の移動を検出: OK')
