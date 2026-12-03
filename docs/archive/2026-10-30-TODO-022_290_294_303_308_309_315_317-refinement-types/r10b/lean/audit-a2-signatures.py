"""A2開始版から主な十言明と、その展開先・宣言的判断を変更していないことを検査する。"""
from pathlib import Path
import hashlib
import re
import subprocess

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
BASE = '0127cd868a9cf35daa38374a63b9aec9523bfcdb'
ROOT = 'formal/Benitoite/Release/Refinement/'
checks = {
    'MainTheorems.lean': ['preservation', 'steps_preservation', 'progress', 'step_sound',
        'initial_typing', 'step_target_sound', 'reachable_target_sound', 'reachable_target_sound_event'],
    'Surface/Theorems.lean': ['desugar_typed'],
    'Surface/CheckProgramSound.lean': ['checkProgram_sound'],
}
for relative, names in checks.items():
    path = ROOT + relative
    before = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=REPO, text=True)
    after = (REPO / path).read_text()
    # A2では証明を含むファイル全体を同一とする。空白を除く署名比較より強い条件。
    assert before == after, path
    for name in names:
        assert re.search(r'^theorem ' + re.escape(name) + r'(?=[\s({])', after, re.M), name
        print(f'同一: {relative}:{name}（ファイル全体一致）')
print('主な言明: 10/10 同一')

# 展開先を別名で変える抜け道を含め、許可した実装箇所以外の既存formalファイルを全て保護する。
allowed = {
'formal/Benitoite.lean',
    ROOT+'Surface/CheckValueBinding.lean',
    ROOT+'Surface/CheckInferCertificates.lean',
    ROOT+'Surface/CheckInfer.lean',
    ROOT+'Surface/CheckOpenInfer.lean',
    ROOT+'Surface/CheckEntrypoints.lean',
    ROOT+'Surface/CheckDeclarations.lean',
    ROOT+'Surface/CheckDeclarationsSound.lean',
    ROOT+'Surface/CheckOpenDeclarations.lean',
    ROOT+'Surface/CheckClauseExamples.lean',
    ROOT+'Surface/CheckInferExamples.lean',
    ROOT+'Surface/CheckOperationRangeExamples.lean',
    ROOT+'Surface/CheckPredicateProjectionExamples.lean',
    ROOT+'Surface/LogExamples.lean',
    ROOT+'SurfaceCheckedMainExamples.lean',
}
changed = subprocess.check_output(['git', 'diff', BASE, '--name-only', '--', 'formal'], cwd=REPO, text=True).splitlines()
assert not set(changed) - allowed, sorted(set(changed) - allowed)
for p in sorted(changed):
    print('A2の候補生成・読出側の変更: ' + p)
print('宣言的判断・Assumptionsを含む許可一覧外の既存formalファイル: 差0')
print('基準: ' + BASE)
