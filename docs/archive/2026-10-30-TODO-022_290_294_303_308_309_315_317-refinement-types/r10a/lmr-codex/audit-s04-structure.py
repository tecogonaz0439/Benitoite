"""段04の規則・言明・供給源・写しを開始版へ照合する。"""
from pathlib import Path
import json
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
root = repo / 'formal/Benitoite/Release/Refinement'
base = 'c25cf17a3'


def old(path):
    return subprocess.check_output(['git', 'show', base + ':' + str(path.relative_to(repo))], cwd=repo, text=True)


def norm(s):
    return re.sub(r'\s+', ' ', s).strip()


def signatures(source):
    result = {}
    for m in re.finditer(r'(?m)^ *(?:(?:private|protected) )?theorem (\S+)', source):
        depth = 0
        pos = m.start()
        while pos < len(source):
            if source.startswith(':=', pos) and depth == 0:
                break
            if source[pos] in '({[':
                depth += 1
            if source[pos] in ')}]':
                depth -= 1
            pos += 1
        assert pos < len(source), m[1]
        result[m[1]] = source[m.start():pos].strip()
    return result


# 公開・私用を含む旧署名の変更を全て列挙し、許可した差だけを認める。
allowed = {
    ('HandlerContracts.lean', 'ClauseSig.of_opSig'),
    ('TypeSubstCalls.lean', 'op_subst'),
    ('TypeSubstCalls.lean', 'HasTypeCQ.type_subst_meth'),
    ('TypeSubstTyping.lean', 'case_V_Op'),
    ('TypeSubstTyping.lean', 'case_C_Meth'),
    ('TypeSubstTyping.lean', 'case_V_OpR'),
    ('TypeSubstTyping.lean', 'case_C_MethR'),
    ('Surface/OpenSurfaceCalls.lean', 'op_core'),
    ('Surface/OpenSurfaceCalls.lean', 'meth_head_glue_core'),
}
paths = subprocess.check_output(['git', 'diff', '--name-only', base, '--', 'formal'], cwd=repo, text=True).splitlines()
changed, added = [], []
for relative in paths:
    path = repo / relative
    if path.suffix != '.lean':
        continue
    before, after = signatures(old(path)), signatures(path.read_text())
    assert set(before) <= set(after), relative
    for name, sig in after.items():
        if name not in before:
            added.append((relative, name, sig))
        elif norm(before[name]) != norm(sig):
            key = (str(path.relative_to(root)), name)
            assert key in allowed, key
            stripped = re.sub(r'\s*\(hkr : (?:ms|od)\.rkinds = \[\]\)', '', sig)
            stripped = re.sub(r'(?:od|ms)\.rkinds = \[\] →\s*', '', stripped)
            if name == 'ClauseSig.of_opSig':
                stripped = stripped.replace('(hu : ∀ name od, o = .user name → P.ops name = some od → od.rkinds = [])', '')
            if name not in ['op_subst', 'case_V_OpR', 'case_C_MethR']:
                assert norm(stripped) == norm(before[name]), key
            if name in ['case_V_OpR', 'case_C_MethR']:
                goal = 'VGoal P B' if name == 'case_V_OpR' else 'CGoal P B'
                assert norm(sig[sig.index(goal):]) == norm(before[name][before[name].index(goal):]), key
            changed.append((relative, name, before[name], sig))
assert {(str((repo / p).relative_to(root)), n) for p, n, _, _ in changed} == allowed
print(f'旧署名の変更: {len(changed)}件。空条件・範囲列の一般化・新しい腕の実前提だけ。新規定理: {len(added)}件')

# 核と表層の規則は、予定した局所の空条件だけを足す。
for relative in ['Typing.lean', 'Surface/Rules.lean', 'Surface/OpenSurface.lean']:
    path = root / relative
    after = path.read_text()
    stripped = after.replace('od.rkinds = [] →', '').replace('ms.rkinds = [] →', '')
    assert norm(stripped) == norm(old(path)), relative
    print('規則の差は局所の種類列の空性だけ: ' + relative)

fixed = ['ProgramWellFormed.lean', 'ProgramTyping.lean', 'MainStatements.lean', 'MainTheorems.lean',
         'MainEffects.lean', 'SurfaceMain.lean', 'StateTyping.lean', 'ConstraintAssumptions.lean',
         'BuiltinResponse.lean', 'ExternalResponse.lean', 'SubstitutionContracts.lean', 'TypeSubstContracts.lean',
         'LegacyStateInputs.lean', 'LegacyCallInputs.lean', 'LegacyInput.lean',
         'Surface/Theorems.lean', 'Surface/CheckProgramSound.lean']
for relative in fixed:
    path = root / relative
    assert path.read_text() == old(path), relative
print(f'開始版とファイル全体が同一: {len(fixed)}件（主な言明・状態・信頼条件・旧入力・暫定形成）')

typing = (root / 'TypeSubstTyping.lean').read_text()
calls = (root / 'TypeSubstCalls.lean').read_text()
assert not re.search(r'op_no_ranges|meth_no_ranges|\.opRanges|\.methRanges', typing + calls)
assert 'gate_op_case_ranges hf hi hc hq (.V_OpR' in typing
assert 'HasTypeCQ.type_subst_meth_ranges (rs := r :: rs)' in typing
assert 'gate_op_case_ranges hf hi _hc hq h' in calls
assert 'type_subst_meth_ranges (rs := [])' in calls
assert 'Tel.rowsIn_instR' in calls
assert 'h.rangeFreeTys h.rangeFreeEffs' in calls
print('新しい型代入の腕: 暫定拒否を読まず、署名・行支持・RangesFitを保存。旧gateは空列の系')

handler = (root / 'HandlerContracts.lean').read_text()
assert '(∀ (b : PrimName) (s : PrimSig)' in handler
assert '∀ name od, o = .user name → P.ops name = some od → od.rkinds = []' in handler
assert 's.rkinds = []' not in handler
print('ClauseSig: 空条件は利用者だけ。組み込みの範囲の種類列は制限しない')

formal = repo / 'formal'
graph = {str(p.relative_to(formal).with_suffix('')).replace('/', '.'):
         re.findall(r'^import (\S+)', p.read_text(), re.M)
         for p in formal.rglob('*.lean') if '.lake' not in p.parts}
seen, todo = set(), ['Benitoite', 'DesugarDiff.Main', 'BuiltinCheck.Main', 'CoverageDiff.Main',
                     'CoverageProgramDiff.Main', 'SurfaceCheck.Main', 'SurfaceCheck.All', 'IntervalDiff.Main']
while todo:
    m = todo.pop()
    if m not in seen:
        seen.add(m)
        todo.extend(graph.get(m, []))
downstream = json.loads(Path(__file__).with_name('s04-imports.json').read_text())['downstream']
assert set(downstream) <= seen
print(f'開始目録の下流{len(downstream)}モジュールは全て既定8入口のimport閉包内')

copy = (repo / 'docs/design/01-spec/01-12-core-calculus.md').read_text()
for name, endname in [('V_Op', 'V_ExternalRef'), ('C_Meth', 'C_External')]:
    text = (root / 'Typing.lean').read_text()
    start = text.index('    | ' + name + ' {')
    end = text.index('    | ' + endname + ' {', start)
    assert text[start:end].rstrip() in copy, name
start = handler.index('def ClauseSig ')
end = handler.index('\ntheorem ClauseSig.ne_fail', start)
assert handler[start:end].strip() in copy
for relative in ['docs/design/01-spec/01-12-core-calculus.md', 'docs/design/07-quality/07-04-formal-semantics.md']:
    path = repo / relative
    blocks = lambda s: re.findall(r'(?m)^```text\n(.*?)^```', s, re.S)
    assert blocks(old(path)) == blocks(path.read_text()), relative
print('写し: 操作・メソッドの空/非空4規則とClauseSigがLeanと一致。textの例は不変')
print('判定: OK')

out = ['# 段04の言明の差\n\n基準: `' + base + '`。旧の署名を変えた全定理と新規定理を記す。\n']
for path, name, before, after in changed:
    out += ['\n## ' + path.removeprefix('formal/Benitoite/Release/Refinement/') + ': ' + name + '\n',
            '\n旧:\n\n```lean\n' + before + '\n```\n\n新:\n\n```lean\n' + after + '\n```\n']
out += ['\n## 新規定理\n\n旧には同名の定理が無い。\n']
for path, name, sig in added:
    out += ['\n### ' + path.removeprefix('formal/Benitoite/Release/Refinement/') + ': ' + name + '\n',
            '\n```lean\n' + sig + '\n```\n']
Path(__file__).with_name('s04-statements.md').write_text(''.join(out))
