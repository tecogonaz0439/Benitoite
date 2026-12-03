"""段Nからの言明の差と、レビュー済みの定義・旧入力の維持を検査する。"""
from pathlib import Path
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
base = 'b9b6c4b37'  # 段N。主な言明の比較はこの基準を維持する。
reviewed = '63a65a93a'  # 段O＋00の定義・仮定を早期レビューした候補。
root = Path('formal/Benitoite/Release/Refinement')
checks = {
    'MainTheorems.lean': ['preservation', 'steps_preservation', 'progress', 'step_sound',
        'initial_typing', 'step_target_sound', 'reachable_target_sound', 'reachable_target_sound_event'],
    'MainEffects.lean': ['effect_soundness', 'effect_soundness_noLamNames'],
    'Surface/Theorems.lean': ['desugar_typed'],
    'Surface/CheckProgramSound.lean': ['checkProgram_sound'],
    'LegacyStateTyping.lean': ['embedStateTyE'],
    'SurfaceMain.lean': ['desugar_additions', 'main_typed_realized', 'main_typed',
        'main_start', 'surface_effect_soundness', 'surface_target_sound'],
}


def old(revision, path):
    return subprocess.check_output(['git', 'show', f'{revision}:{path}'], cwd=repo, text=True)


def signature(source, name):
    match = re.search(r'^theorem ' + re.escape(name) + r'(?=[\s{(])', source, re.M)
    assert match, name
    return source[match.start():source.index(':=', match.start())].strip()


def structure(source, name):
    match = re.search(r'^structure ' + re.escape(name) + r'(?=[\s{(])', source, re.M)
    assert match, name
    # 対象の構造体はヘッダが行頭、全欄が字下げされている。
    end = re.search(r'\n(?=[^\s])', source[match.end():])
    assert end, name
    return source[match.start():match.end() + end.start()].strip()


def add_once(source, before, after):
    """承認した一箇所の追加だけを期待値にする。"""
    assert source.count(before) == 1, before
    return source.replace(before, after, 1)


def code_tokens(source):
    """コメントだけを除いたコード字句。文字列内のコメント記号は残す。"""
    out = []
    pos = depth = 0
    quoted = False
    while pos < len(source):
        if depth:
            if source.startswith('/-', pos):
                depth += 1
                pos += 2
            elif source.startswith('-/', pos):
                depth -= 1
                pos += 2
            else:
                pos += 1
        elif quoted:
            out.append(source[pos])
            if source[pos] == '\\':
                pos += 1
                out.append(source[pos])
            elif source[pos] == '"':
                quoted = False
            pos += 1
        elif source.startswith('/-', pos):
            depth = 1
            pos += 2
            if not out or out[-1] != ' ':
                out.append(' ')
        elif source.startswith('--', pos):
            end = source.find('\n', pos)
            pos = len(source) if end < 0 else end
            if not out or out[-1] != ' ':
                out.append(' ')
        else:
            quoted = source[pos] == '"'
            if source[pos].isspace():
                if not out or out[-1] != ' ':
                    out.append(' ')
            else:
                out.append(source[pos])
            pos += 1
    assert depth == 0 and not quoted, 'コメント又は文字列が閉じていない'
    return ''.join(out).strip()


print(f'言明の基準: 段N {base}')
count = unchanged = 0
for relative, names in checks.items():
    path = root / relative
    source = (repo / path).read_text()
    previous = old(base, path)
    for name in names:
        before = signature(previous, name)
        after = signature(source, name)
        if relative == 'MainEffects.lean' and name == 'effect_soundness_noLamNames':
            expected = add_once(before,
                '(hp : InitialPrepared P B σ (.run q [] Store.empty)) :',
                '(hp : InitialPrepared P B σ (.run q [] Store.empty)) (hranges : q.RangesClosed) :')
            assert after == expected, str(path) + ':' + name
            print(f'承認差: {relative}: {name}: 開始条件 q.RangesClosed だけを追加（案A）')
        else:
            assert before == after, str(path) + ':' + name
            unchanged += 1
            print(f'段Nと同一: {relative}: {name}')
        count += 1

path = root / 'StandardModelApplication.lean'
before = structure(old(base, path), 'ProgramGuarantees')
after = structure((repo / path).read_text(), 'ProgramGuarantees')
expected = add_once(before,
    'InitialPrepared P B σ (.run q [] Store.empty) → ∀ evs s,',
    'InitialPrepared P B σ (.run q [] Store.empty) → q.RangesClosed → ∀ evs s,')
assert after == expected, 'ProgramGuarantees: 承認した開始条件以外の変更'
print('承認差: ProgramGuarantees.effect_soundness_noLamNames: 開始条件 q.RangesClosed だけを追加（案A）')

# 段Nから不変な旧入力と外部・代入の信頼条件も、段Nへ直接照合する。
for relative in ['LegacyStateInputs.lean', 'ExternalResponse.lean', 'SubstitutionContracts.lean']:
    path = root / relative
    assert code_tokens(old(base, path)) == code_tokens((repo / path).read_text()), str(path)
    print(f'段Nとコード同一（コメントを除外）: {relative}')

# 段Oで承認された構造条件の追加を「段Nと同一」とは扱わない。
# 今回の変更では、レビュー済み候補からコードを変えていないことを別に検査する。
print(f'定義・入力のレビュー済み基準: {reviewed}')
for relative in ['MainStatements.lean', 'LegacyStateInputs.lean', 'ConstraintAssumptions.lean',
    'BuiltinResponse.lean', 'ExternalResponse.lean', 'SubstitutionContracts.lean',
    'TypeSubstContracts.lean', 'Admissible.lean', 'Context/Declarations.lean',
    'External.lean', 'RangeState.lean', 'RangeScope.lean', 'StateTyping.lean']:
    path = root / relative
    assert code_tokens(old(reviewed, path)) == code_tokens((repo / path).read_text()), str(path)
    print(f'レビュー済み候補とコード同一（コメントを除外）: {relative}')
print(f'判定: OK（{count}定理: 段Nと同一{unchanged}・承認差1、ProgramGuaranteesの承認差1、定義・旧入力13ファイルを照合）')
