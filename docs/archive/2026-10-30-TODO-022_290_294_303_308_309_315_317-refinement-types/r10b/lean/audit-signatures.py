"""A1開始版から主な十言明と、その展開先・宣言的判断を変更していないことを検査する。"""
from pathlib import Path
import hashlib
import re
import subprocess

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
BASE = '7917665f8dfb15ecde8c17570a1058f1636bacdb'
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
    # A1では証明を含むファイル全体を同一とする。空白を除く署名比較より強い条件。
    assert before == after, path
    for name in names:
        assert re.search(r'^theorem ' + re.escape(name) + r'(?=[\s({])', after, re.M), name
        print(f'同一: {relative}:{name}（ファイル全体一致）')
print('主な言明: 10/10 同一')

# 展開先を別名で変える抜け道を含め、許可した実装箇所以外の既存formalファイルを全て保護する。
allowed = {'formal/Benitoite.lean', ROOT+'PreparedLeafSyntax.lean', ROOT+'BuiltinSchema.lean',
           ROOT+'BuiltinLogic.lean'}
changed = subprocess.check_output(['git', 'diff', BASE, '--name-only', '--', 'formal'], cwd=REPO, text=True).splitlines()
assert not set(changed) - allowed, sorted(set(changed) - allowed)
for p in sorted(changed):
    print('A1の登録・importの変更: ' + p)
print('宣言的規則・Assumptions・十言明の展開先: 既存ファイルの差0')
print('基準: ' + BASE)
