"""段06/07の言明・形成・一般経路・写しを開始版と照合する。"""
from pathlib import Path
import datetime
import hashlib
import json
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
out = Path(__file__).resolve().parent
root = repo / 'formal/Benitoite/Release/Refinement'
base = '7bd98ef9c'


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


def theorem_body(s, name):
    m = re.search(r'(?m)^ *(?:@\[[^\n]*?\] *)?(?:(?:private|protected) )?theorem ' + re.escape(name) + r'\s', s)
    assert m, name
    end = re.search(r'(?m)^ *(?:@\[[^\n]*?\] *)?(?:(?:private|protected|noncomputable) )?(?:theorem|def|structure|inductive) ', s[m.end():])
    return s[m.start():m.end() + end.start()] if end else s[m.start():]


def definition(s, name):
    start = s.index('def ' + name + ' ')
    end = s.find('\n\n', start)
    return s[start:end if end >= 0 else len(s)].strip()


tracked = subprocess.check_output(['git', 'diff', '--name-only', base, '--', 'formal'], cwd=repo, text=True).splitlines()
untracked = subprocess.check_output(['git', 'ls-files', '--others', '--exclude-standard', 'formal'], cwd=repo, text=True).splitlines()
paths = sorted(set(tracked + untracked))
allowed = {('RangeScopedRuntime.lean', 'Program.WellFormed.impl_body_rangesScoped')}
removed = {('TypeSubstCalls.lean', 'method_input_aux')}
changes, additions = [], []
for relative in paths:
    p = repo / relative
    if p.suffix != '.lean':
        continue
    old, new = signatures(previous(p)), signatures(p.read_text())
    lost = {(str(p.relative_to(root)), n) for n in set(old) - set(new)}
    assert lost <= removed, (relative, lost)
    for name, sig in new.items():
        if name not in old:
            additions.append((relative, name, sig))
        elif norm(old[name]) != norm(sig):
            assert (str(p.relative_to(root)), name) in allowed, (relative, name)
            changes.append((relative, name, old[name], sig))
assert {(str((repo / f).relative_to(root)), n) for f, n, _, _ in changes} == allowed
old_scope, new_scope = changes[0][2:]
assert norm(new_scope.replace('(hk : ms.rkinds = [])', '')) == norm(old_scope)
assert ('formal/Benitoite/Release/Refinement/TypeSubstCalls.lean', 'method_input_aux_ranges') in {(f,n) for f,n,_ in additions}
report = '# 段06/07の完全な言明の差\n\n基準: `7bd98ef9c`。署名の空白だけを正規化して比較した。\n\n'
for f, n, before, after in changes:
    report += f'## `{f}`: `{n}`\n\n旧:\n\n```lean\n{before}\n```\n\n新:\n\n```lean\n{after}\n```\n\n'
report += '## 私用補題の一般化と改名\n\n`method_input_aux` を `method_input_aux_ranges` に一般化した。新しい署名は新規の補題の一覧にある。旧:\n\n```lean\n' + signatures(previous(root / 'TypeSubstCalls.lean'))['method_input_aux'] + '\n```\n\n'
report += '## 新規の補題（旧には同名の定理なし）\n\n'
for f, n, sig in additions:
    report += f'### `{f}`: `{n}`\n\n```lean\n{sig}\n```\n\n'
(out / 's0607-statements.md').write_text(report)
(out / 's0607-changed-files.md').write_text('# 段06/07の形式化の変更ファイル\n\n' + ''.join(f'- `{p}`\n' for p in paths))
print(f'既存言明の変更 {len(changes)}（空条件hkの追加だけ）、私用補題の一般化と改名1、新規定理 {len(additions)}（改名を含む）')

unchanged = ['Typing.lean', 'MainStatements.lean', 'MainTheorems.lean', 'MainEffects.lean', 'StateTyping.lean',
    'LegacyStateInputs.lean', 'LegacyStateTyping.lean', 'LegacyInput.lean', 'SubstitutionContracts.lean',
    'TypeSubstContracts.lean', 'ConstraintAssumptions.lean', 'BuiltinResponse.lean', 'ExternalResponse.lean',
    'Admissible.lean', 'External.lean', 'RangeScope.lean', 'RangeState.lean', 'Step.lean',
    'StandardModelCore.lean', 'StandardModelComposedRows.lean', 'Surface/CheckProgramSound.lean']
unchanged += [str(p.relative_to(root)) for pattern in ['*Assumptions.lean', 'ProgramExtension*.lean', 'RangeStandard*.lean', 'StandardModel*Rows.lean'] for p in root.glob(pattern)]
unchanged = sorted(set(unchanged))
for f in unchanged:
    assert (root / f).read_text() == previous(root / f), f
for f, names in [('ProgramTyping.lean', ['Def.WellTyped', 'ImplDecl.WellTyped']), ('ProgramWellFormed.lean', ['OpDecl.Scoped'])]:
    for name in names:
        assert definition((root / f).read_text(), name) == definition(previous(root / f), name), (f,name)
program_typing = (root / 'ProgramTyping.lean').read_text()
old_program_typing = previous(root / 'ProgramTyping.lean')
assert program_typing[program_typing.index('structure Program.WellTyped'):] == old_program_typing[old_program_typing.index('structure Program.WellTyped'):]
wellformed = (root / 'ProgramWellFormed.lean').read_text()
old_wellformed = previous(root / 'ProgramWellFormed.lean')
for name in ['MethSig.Scoped', 'ImplDecl.Scoped']:
    expected = definition(old_wellformed, name)
    if name == 'MethSig.Scoped':
        expected = expected.replace('SignatureScoped P (ms.tparams', 'SignatureScopedR P ms.rkinds (ms.tparams')
    else:
        expected = expected.replace('body.SourceScoped 0 ', 'body.SourceScoped ms.rkinds.length ')
    assert definition(wellformed,name) == expected, name
definition_report = '# 段06/07の定義の差\n\n基準: `7bd98ef9c`。変更した定義は次の2件である。\n\n'
for name in ['MethSig.Scoped', 'ImplDecl.Scoped']:
    definition_report += '## `' + name + '`\n\n旧:\n\n```lean\n' + definition(old_wellformed,name) + '\n```\n\n新:\n\n```lean\n' + definition(wellformed,name) + '\n```\n\n'
(out / 's0607-definitions.md').write_text(definition_report)
start = 'structure Program.WellFormed'
end = '\n\n'
# 暫定2欄を含む構造体全体を照合する。
assert wellformed[wellformed.index(start):wellformed.index('\n\n', wellformed.index('  methRanges :'))] == old_wellformed[old_wellformed.index(start):old_wellformed.index('\n\n', old_wellformed.index('  methRanges :'))]

# ライブラリ結合の旧表層は、既存の空種類の条件で形成の深さを合わせるだけである。
linked_old = previous(root / 'SurfaceLibrary.lean')
linked_line = '      simpa [hlen,bindParams,TypeCtx.values,ImplSig.dictTys,ImplDecl.dictTys,desugarImpl] using hb'
linked_new = """      have hkr : ms.rkinds = [] :=
        hwf.types.methRanges sid.cls cd0 ((congrFun hS.classes sid.cls).trans hcd) m ms hms
      simpa [hkr,hlen,bindParams,TypeCtx.values,ImplSig.dictTys,ImplDecl.dictTys,desugarImpl] using hb"""
assert linked_old.count(linked_line) == 1
assert (root / 'SurfaceLibrary.lean').read_text() == linked_old.replace(linked_line, linked_new)

forbidden = r'\b(?:methRanges|meth_no_ranges|meth_ranges_nil|meth_view_ranges_nil)\b'
checked = []
for relative in paths:
    p = repo / relative
    if p.suffix != '.lean':
        continue
    source = p.read_text()
    names = {n for f,n,_ in additions if f == relative}
    names |= {n for n in signatures(source) if n in ['StateTyE.method_step_ranges', 'StateTyE.super_step_ranges', 'StateTyE.method_progress_ranges']}
    for name in names:
        assert not re.search(forbidden, theorem_body(source,name)), (relative,name)
        checked.append((relative,name))
progress = (root / 'MainProgress.lean').read_text()
method_arm = progress[progress.index('  | meth v m ss es ws rs =>'):progress.index('/-- 進行。型が付いた状態')]
assert not re.search(forbidden, method_arm)
assert 'h.method_progress_ranges' in method_arm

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
inventory = json.loads((out / 's0607-imports.json').read_text())
downstream = {f.removeprefix('formal/').removesuffix('.lean').replace('/', '.') for f in inventory['downstream']}
assert downstream <= closure
for relative in paths:
    if relative.endswith('.lean'):
        assert relative.removeprefix('formal/').removesuffix('.lean').replace('/', '.') in closure, relative

doc = (repo / 'docs/design/01-spec/01-12-core-calculus.md').read_text()
for name in ['SignatureScopedR', 'MethSig.Scoped', 'ImplDecl.Scoped']:
    assert definition(wellformed,name) in doc, name
for f in ['docs/design/01-spec/01-12-core-calculus.md', 'docs/design/07-quality/07-04-formal-semantics.md']:
    p = repo / f
    examples = lambda s: re.findall(r'^```text\n(.*?)^```', s, re.M | re.S)
    assert examples(previous(p)) == examples(p.read_text()), f

# 既存312件の命令を保ち、新規公開補題と一般の保存・進行を追加したことを確認する。
axioms = (out / 'axioms.lean').read_text()
old_axioms = previous(out / 'axioms.lean')
assert axioms.startswith(old_axioms)
old_commands = re.findall(r'^#print axioms (\S+)', old_axioms, re.M)
commands = re.findall(r'^#print axioms (\S+)', axioms, re.M)
assert len(old_commands) == 312
assert len(commands) == len(set(commands)), '公理監査の命令の重複'
required = ['Benitoite.Release.Refinement.' + n for _,n,sig in additions if not re.match(r'private theorem ',sig)]
required += ['Benitoite.Release.Refinement.' + n for n in ['StateTyE.method_step_ranges','StateTyE.super_step_ranges','StateTyE.method_progress_ranges']]
assert set(required) <= set(commands), sorted(set(required)-set(commands))
patch = subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
manifest = {'base':base, 'recorded':datetime.datetime.now().astimezone().isoformat(),
    'formal_patch_bytes':len(patch), 'formal_patch_sha256':hashlib.sha256(patch).hexdigest(),
    'formal_files':[{'path':f,'bytes':len((repo/f).read_bytes()),'sha256':hashlib.sha256((repo/f).read_bytes()).hexdigest()} for f in paths],
    'protected_files':unchanged, 'general_theorems_checked':[{'path':f,'name':n} for f,n in checked],
    'axiom_prints':len(commands)}
(out / 's0607-final-manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
print(f'保護する{len(unchanged)}ファイル全体、型付け3定義と暫定の形成構造体の不変性を照合')
print(f'一般のメソッド補題{len(checked)}件とrun_progressのメソッド腕に暫定拒否の使用なし')
print(f'import非循環、開始目録の下流{len(inventory["downstream"])}モジュールと全変更ファイルの既定8入口への到達性を照合')
print(f'01-12の形成3写し・text例の不変性、既存312件を含む公理印刷命令{len(commands)}件を照合')
print('判定: OK')
