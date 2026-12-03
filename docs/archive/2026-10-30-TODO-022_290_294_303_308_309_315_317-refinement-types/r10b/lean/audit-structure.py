"""A1で変える既存定義の差を限定し、旧い候補生成と全ての旧い有限補題を保つ。"""
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
BASE = '7917665f8dfb15ecde8c17570a1058f1636bacdb'
ROOT = 'formal/Benitoite/Release/Refinement/'


def old(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=REPO, text=True)


def add(source, before, after):
    assert source.count(before) == 1, before
    return source.replace(before, after, 1)


path = ROOT + 'PreparedLeafSyntax.lean'
expected = add(old(path), '  | measured\n',
               '  | measured\n  | valueBindingRefl (sort : «Sort») (constructors : List ConName)\n')
assert expected == (REPO / path).read_text(), path
print('BuiltinLemma: 旧14構成子の保持、新しいvalueBindingReflだけを追加')

path = ROOT + 'BuiltinSchema.lean'
expected = add(old(path), 'import Benitoite.Release.Refinement.FieldAtomSound\n',
               'import Benitoite.Release.Refinement.FieldAtomSound\nimport Benitoite.Release.Refinement.ValueBindingRelation\n')
expected = add(expected, '  | .measured, [a,b] => measuredCandidates a b\n',
               '  | .measured, [a,b] => measuredCandidates a b\n  | .valueBindingRefl s cs, [u] => [fieldRelation s cs none u u]\n')
assert expected == (REPO / path).read_text(), path
print('BuiltinSchema.candidates: 旧い全節の保持、一項の反射性だけを追加')

path = ROOT + 'BuiltinLogic.lean'
expected = add(old(path), '  · exact measuredCandidates_sound_at hp ν η\n',
               '  · exact measuredCandidates_sound_at hp ν η\n  · simp only [List.mem_singleton] at hp\n    subst p\n    exact valueBindingRelation_refl_sound_at _ _ _ ν η\n')
assert expected == (REPO / path).read_text(), path
print('BuiltinLogic.candidates_sound_at: 言明は同一、新節も全置換・全解釈で証明')

path = ROOT + 'Surface/CheckPropositional.lean'
assert (REPO / path).read_text() == old(path)
print('CheckPropositional.candidateと既存の探索: ファイル全体を変更しない')

path = 'formal/Benitoite.lean'
after = (REPO / path).read_text()
for module in ['ValueBindingRelation', 'ValueTermSubstitution', 'Surface.CheckValueBinding', 'Surface.ValueBindingExamples']:
    line = 'import Benitoite.Release.Refinement.' + module + '\n'
    if line in after:
        after = after.replace(line, '', 1)
assert after == old(path)
print('既定のimport: A1の新規モジュールだけを追加')
print('基準: ' + BASE)
