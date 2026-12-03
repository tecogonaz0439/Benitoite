"""段05の言明・規則・読者・写しを開始版と照合する。"""
from pathlib import Path
import json
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
out = Path(__file__).resolve().parent
root = repo / 'formal/Benitoite/Release/Refinement'
base = '6045b73a3'


def previous(path):
    p = subprocess.run(['git', 'show', f'{base}:{path.relative_to(repo)}'], cwd=repo, text=True, capture_output=True)
    return p.stdout if p.returncode == 0 else ''


def norm(s):
    return re.sub(r'\s+', ' ', s).strip()


def signatures(s):
    result = {}
    for m in re.finditer(r'(?m)^ *(?:@\[[^\n]*?\] *)?(?:(?:private|protected) )?theorem (\S+)', s):
        pos, depth = m.start(), 0
        while pos < len(s):
            if s.startswith(':=', pos) and depth == 0:
                break
            if s[pos] in '({[':
                depth += 1
            elif s[pos] in ')}]':
                depth -= 1
            pos += 1
        assert pos < len(s), m[1]
        assert m[1] not in result, m[1]
        result[m[1]] = s[m.start():pos].strip()
    return result


tracked = subprocess.check_output(['git', 'diff', '--name-only', base, '--', 'formal'], cwd=repo, text=True).splitlines()
untracked = subprocess.check_output(['git', 'ls-files', '--others', '--exclude-standard', 'formal'], cwd=repo, text=True).splitlines()
paths = sorted(set(tracked + untracked))
allowed = {('TypeSubstCallSites.lean', 'HasTypeClausesQ.findClause_body'), ('HandlerGeneral.lean', 'clause_selected')}
moved = {'renameTy_shiftIndex', 'renameEff_shiftIndex'}
changes, additions = [], []
for relative in paths:
    p = repo / relative
    if p.suffix != '.lean':
        continue
    old, new = signatures(previous(p)), signatures(p.read_text())
    assert set(old) - set(new) <= moved, (relative, set(old) - set(new))
    for name, sig in new.items():
        if name not in old:
            if name not in moved:
                additions.append((relative, name, sig))
        elif norm(old[name]) != norm(sig):
            assert (str(p.relative_to(root)), name) in allowed, (relative, name)
            changes.append((relative, name, old[name], sig))
assert {(str((repo / f).relative_to(root)), n) for f, n, _, _ in changes} == allowed
for name in moved:
    assert norm(signatures(previous(root / 'TypingShift.lean'))[name]) == norm(signatures((root / 'ValueRenameAlgebra.lean').read_text())[name])

typing = (root / 'Typing.lean').read_text()
start = typing.index('    | consRanges {')
end = typing.index('\n\n  inductive HasFailureClause', start)
assert typing[:start-1] + typing[end:] == previous(root / 'Typing.lean')
clause = typing[typing.index('  inductive HasTypeClausesQ'):end]
assert re.findall(r'^    \| (\w+)', clause, re.M) == ['nil', 'cons', 'consRanges']
judgments = {}
for m in re.finditer(r'^  inductive (\w+)', typing, re.M):
    stop = typing.find('\n  inductive ', m.end())
    block = typing[m.start():stop if stop >= 0 else len(typing)].split('\nend\n')[0]
    judgments[m[1]] = len(re.findall(r'^    \| (\w+)', block, re.M))
assert len(judgments) == 14 and sum(judgments.values()) == 80, judgments

report = '# 段05の完全な言明の差\n\n基準: `6045b73a3`。署名の空白だけを正規化して比較した。\n\n'
for f, n, before, after in changes:
    report += f'## `{f}`: `{n}`\n\n旧:\n\n```lean\n{before}\n```\n\n新:\n\n```lean\n{after}\n```\n\n'
report += '## 新規の補題（旧には同名の定理なし）\n\n'
for f, n, sig in additions:
    report += f'### `{f}`: `{n}`\n\n```lean\n{sig}\n```\n\n'
report += '## 移した公開名\n\n次の2件は `TypingShift` から `ValueRenameAlgebra` へ同じ署名で移した。\n\n'
for name in sorted(moved):
    report += '```lean\n' + signatures((root / 'ValueRenameAlgebra.lean').read_text())[name] + '\n```\n\n'
(out / 's05-statements.md').write_text(report)
(out / 's05-changed-files.md').write_text('# 段05の変更ファイル\n\n' + ''.join(f'- `{p}`\n' for p in paths))
print(f'既存言明の変更 {len(changes)}、新規定理 {len(additions)}、移した公開名 {len(moved)}')

unchanged = ['MainStatements.lean', 'MainTheorems.lean', 'MainEffects.lean', 'StateTyping.lean',
    'ProgramTyping.lean', 'ProgramWellFormed.lean', 'LegacyStateInputs.lean', 'LegacyStateTyping.lean',
    'LegacyInput.lean', 'SubstitutionContracts.lean', 'TypeSubstContracts.lean', 'ConstraintAssumptions.lean',
    'BuiltinResponse.lean', 'ExternalResponse.lean', 'Admissible.lean', 'External.lean', 'RangeScope.lean',
    'RangeState.lean', 'StandardModelCore.lean', 'StandardModelComposedRows.lean',
    'Surface/Theorems.lean', 'Surface/CheckProgramSound.lean']
for f in unchanged:
    assert (root / f).read_text() == previous(root / f), f
for f, begin, finish in [('SubstTyping.lean', '    | .consRanges', '  private theorem subst_failure'),
                        ('TypeSubstTyping.lean', 'theorem case_Clauses_consRanges', 'theorem case_Failure_one')]:
    s = (root / f).read_text()
    if f == 'SubstTyping.lean':
        s = s[s.index('  private theorem subst_clauses'):]
    assert not re.search(r'op_no_ranges|opRanges|meth_no_ranges|methRanges', s[s.index(begin):s.index(finish)]), f

modules = {}
for p in (repo / 'formal').rglob('*.lean'):
    if '.lake' not in p.parts:
        name = p.relative_to(repo / 'formal').with_suffix('').as_posix().replace('/', '.')
        modules[name] = re.findall(r'^import (\S+)', p.read_text(), re.M)
visiting, visited = set(), set()


def visit(name):
    assert name not in visiting, ('import cycle', name)
    if name in visited:
        return
    visiting.add(name)
    for d in modules.get(name, []):
        visit(d)
    visiting.remove(name)
    visited.add(name)


for name in modules:
    visit(name)
closure = {'Benitoite', 'DesugarDiff.Main', 'BuiltinCheck.Main', 'CoverageDiff.Main',
           'CoverageProgramDiff.Main', 'SurfaceCheck.Main', 'SurfaceCheck.All', 'IntervalDiff.Main'}
while True:
    more = {d for m in closure for d in modules.get(m, [])} - closure
    if not more:
        break
    closure |= more
inventory = json.loads((out / 's05-imports.json').read_text())
assert set(inventory['downstream']) <= closure
for f in untracked:
    if f.endswith('.lean'):
        assert f.removeprefix('formal/').removesuffix('.lean').replace('/', '.') in closure, f
for name, forbidden in [('LocalRefsFixed', 'LocalResolveLemmas'), ('RangeValueShift', 'TypingShift')]:
    assert 'Benitoite.Release.Refinement.' + forbidden not in modules['Benitoite.Release.Refinement.' + name]

handler = (root / 'HandlerContracts.lean').read_text()
a = handler.index('noncomputable def OpDecl.sigR')
b = handler.index('\n\n@[simp]', a)
doc = (repo / 'docs/design/01-spec/01-12-core-calculus.md').read_text()
assert handler[a:b] in doc and clause in doc
for f in ['docs/design/01-spec/01-12-core-calculus.md', 'docs/design/07-quality/07-04-formal-semantics.md']:
    p = repo / f
    examples = lambda s: re.findall(r'^```text\n(.*?)^```', s, re.M | re.S)
    assert examples(previous(p)) == examples(p.read_text()), f
old = previous(root / 'Typing.lean')
old_clause = old[old.index('  inductive HasTypeClausesQ'):old.index('\n\n  inductive HasFailureClause')]
(out / 's05-definitions.md').write_text('# 段05の定義・規則の差\n\n`OpDecl.sigR` は新規である。\n\n```lean\n' + handler[a:b] + '\n```\n\n`HasTypeClausesQ` の旧:\n\n```lean\n' + old_clause + '\n```\n\n新:\n\n```lean\n' + clause + '\n```\n')
support = (root / 'ValueReferenceSupport.lean').read_text()
support = support[support.index('def Ctx.Defined'):support.index('theorem upSupport.mono')].strip()
with (out / 's05-definitions.md').open('a') as f:
    f.write('\n## 代入が読む位置の構文補助\n\n旧には同名の定義は無い。以下の条件は型付けの導出から証明し、公開の型付けや主な言明の新しい前提にはしない。\n\n```lean\n' + support + '\n```\n')
comparison_path = root / 'SurfaceTargetClauseExamples.lean'
comparison_old, comparison_new = previous(comparison_path), comparison_path.read_text()
def comparison_block(s):
    return s[s.index('inductive WrongClausesTyped'):s.index('/-- 誤った規則による handle')].strip()
with (out / 's05-definitions.md').open('a') as f:
    f.write('\n## 反例用の比較規則の追随\n\n利用者の非空の範囲節には本番と同じ規則を加え、旧の比較規則と反例の条件を保つ。\n\n旧:\n\n```lean\n' + comparison_block(comparison_old) + '\n```\n\n新:\n\n```lean\n' + comparison_block(comparison_new) + '\n```\n')
print(f'旧cons/nil、{len(unchanged)}ファイルの全体の不変性、import非循環を照合')
print('相互判断14・構成子80（節3）を実ソースから集計')
print(f'開始目録の下流{len(inventory["downstream"])}モジュールと全新規ファイルは既定8入口の閉包内')
print('値代入・型代入の一般の腕は暫定拒否に依存しない。01-12の写しとtext例の不変性を照合')
print('判定: OK')
