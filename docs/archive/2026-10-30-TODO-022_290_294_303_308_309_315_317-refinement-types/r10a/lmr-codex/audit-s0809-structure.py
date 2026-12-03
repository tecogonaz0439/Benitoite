"""段08/09の言明・形成・一般経路・写しを開始版と照合する。"""
from pathlib import Path
import datetime
import hashlib
import json
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
out = Path(__file__).resolve().parent
root = repo / 'formal/Benitoite/Release/Refinement'
base = '349a13fc4'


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
changes, additions, removals = [], [], []
for relative in paths:
    p = repo / relative
    if p.suffix != '.lean':
        continue
    old, new = signatures(previous(p)), signatures(p.read_text())
    for name in old.keys() - new.keys():
        assert old[name].startswith('private theorem '), ('公開補題の撤去', relative, name)
        removals.append((relative, name, old[name]))
    for name, sig in new.items():
        if name not in old:
            additions.append((relative, name, sig))
        elif norm(old[name]) != norm(sig):
            assert sig.startswith('private theorem '), ('既存公開補題の言明変更', relative, name)
            changes.append((relative, name, old[name], sig))
report = '# 段08/09の完全な言明の差\n\n基準: `349a13fc4`。署名の空白だけを正規化して比較した。既存の公開補題の署名は全て維持する。\n\n'
for f, n, before, after in changes:
    report += f'## `{f}`: `{n}`\n\n旧:\n\n```lean\n{before}\n```\n\n新:\n\n```lean\n{after}\n```\n\n'
for f, n, sig in removals:
    report += f'## 撤去・改名した私用補題 `{f}`: `{n}`\n\n旧:\n\n```lean\n{sig}\n```\n\n新の入口は新規の補題一覧へ記す。\n\n'
report += '## 新規の補題（旧には同名の定理なし）\n\n'
for f, n, sig in additions:
    report += f'### `{f}`: `{n}`\n\n```lean\n{sig}\n```\n\n'
# 証明を一般形へ接続し直した既存公開入口も、完全な署名で残す。
preserved={
    'HandlerCalls.lean':['HasTypeVQ.op_signature','HasTypeVQ.op_typeScope','HasTypeCQ.operation_call_all'],
    'TypeSubstCallSites.lean':['HasTypeVQ.op_body_input','type_subst_op_body'],
    'HandlerGeneral.lean':['StateTyE.operation_all_ranges','StateTyE.operation_all','StateTyE.operation_primitive'],
    'MainProgress.lean':['StateTyE.operation_progress','StateTyE.app_progress'],
}
report += '## 証明を変更した既存公開入口（旧・新の言明は同一）\n\n'
for relative,names in preserved.items():
    p=root/relative
    before,after=signatures(previous(p)),signatures(p.read_text())
    for name in names:
        assert norm(before[name])==norm(after[name]),name
        report+=f'### \u0060{relative}: {name}\u0060\n\n旧・新共通:\n\n\u0060\u0060\u0060lean\n{after[name]}\n\u0060\u0060\u0060\n\n'
(out / 's0809-statements.md').write_text(report)
(out / 's0809-changed-files.md').write_text('# 段08/09の形式化の変更ファイル\n\n' + ''.join(f'- `{p}`\n' for p in paths))
print(f'既存公開言明の変更0、私用言明の変更{len(changes)}・撤去改名{len(removals)}、新規定理{len(additions)}')

unchanged = ['Typing.lean', 'MainStatements.lean', 'MainTheorems.lean', 'MainEffects.lean', 'StateTyping.lean',
    'LegacyStateInputs.lean', 'LegacyStateTyping.lean', 'LegacyInput.lean', 'SubstitutionContracts.lean',
    'TypeSubstContracts.lean', 'ConstraintAssumptions.lean', 'BuiltinResponse.lean', 'ExternalResponse.lean',
    'Admissible.lean', 'External.lean', 'RangeScope.lean', 'RangeState.lean', 'Step.lean',
    'StandardModelCore.lean', 'StandardModelComposedRows.lean', 'Surface/CheckProgramSound.lean', 'ProgramTyping.lean']
unchanged += [str(p.relative_to(root)) for pattern in ['*Assumptions.lean', 'RangeStandard*.lean', 'StandardModel*Rows.lean'] for p in root.glob(pattern)]
unchanged = sorted(set(unchanged))
for f in unchanged:
    assert (root / f).read_text() == previous(root / f), f
wellformed = (root / 'ProgramWellFormed.lean').read_text()
old_wellformed = previous(root / 'ProgramWellFormed.lean')
for name in ['MethSig.Scoped', 'ImplDecl.Scoped', 'SignatureScopedR']:
    assert definition(wellformed, name) == definition(old_wellformed, name), name
expected = definition(old_wellformed, 'OpDecl.Scoped').replace('SignatureScoped P (TypeCtx.values od.tparams)', 'SignatureScopedR P od.rkinds (TypeCtx.values od.tparams)')
assert definition(wellformed,'OpDecl.Scoped') == expected, 'OpDecl.Scopedの想定外の差'
start = 'structure Program.WellFormed'
assert wellformed[wellformed.index(start):wellformed.index('\n\n', wellformed.index('  methRanges :'))] == old_wellformed[old_wellformed.index(start):old_wellformed.index('\n\n', old_wellformed.index('  methRanges :'))]
definition_report = '# 段08/09の定義の差\n\n基準: `349a13fc4`。変更した形成の定義は次の1件である。\n\n'
name='OpDecl.Scoped'
definition_report += '## `' + name + '`\n\n旧:\n\n```lean\n' + definition(old_wellformed,name) + '\n```\n\n新:\n\n```lean\n' + definition(wellformed,name) + '\n```\n\n'
# 形成以外の定義・構造体・帰納的判断の追加や変更を見落とさない。
def blocks(source):
    declarations=list(re.finditer(r'(?m)^(?:(?:private|protected|noncomputable) )?(?:def|structure|inductive) (\S+)',source))
    result={}
    for match in declarations:
        start=match.start()
        end=re.search(r'(?m)^(?:(?:private|protected|noncomputable) )?(?:theorem|def|structure|inductive|end|namespace)\b',source[match.end():])
        stop=match.end()+end.start() if end else len(source)
        # 次の宣言に付くコメントは比較に含めない。
        block=source[start:stop].strip()
        block=re.sub(r'(?s)\n/--.*?-/\s*$','',block)
        result[match[1]]=block
    return result
allowed_definition_changes={('formal/Benitoite/Release/Refinement/ProgramWellFormed.lean','OpDecl.Scoped')}
seen_definition_changes=set()
for relative in paths:
    p=repo/relative
    if p.suffix!='.lean': continue
    before,after=blocks(previous(p)),blocks(p.read_text())
    for name in before.keys()|after.keys():
        if norm(before.get(name,'')) != norm(after.get(name,'')):
            key=(relative,name)
            assert key in allowed_definition_changes,('定義の想定外の差',key)
            seen_definition_changes.add(key)
assert seen_definition_changes==allowed_definition_changes
(out / 's0809-definitions.md').write_text(definition_report)

forbidden = r'\b(?:opRanges|op_no_ranges|op_ranges_nil)\b'
checked = []
for relative in paths:
    p = repo / relative
    if p.suffix != '.lean':
        continue
    source = p.read_text()
    names = {n for f,n,_ in additions if f == relative}
    names |= {n for n in signatures(source) if n in ['StateTyE.operation_all_ranges', 'StateTyE.operation_progress_ranges']}
    # 空列の補題は互換系であり、一般の経路とは別に記録する。
    for name in names:
        assert not re.search(forbidden, theorem_body(source,name)), (relative,name)
        checked.append((relative,name))
progress = (root / 'MainProgress.lean').read_text()
operation_arm = theorem_body(progress, 'StateTyE.app_progress')
assert not re.search(forbidden, operation_arm)
assert 'operation_progress_ranges' in operation_arm
required_general = ['HasTypeVQ.op_signature_ranges', 'HasTypeCQ.operation_call_all_ranges',
    'HasTypeClausesQ.user_clause_selected_ranges', 'type_subst_op_body_ranges', 'StateTyE.operation_progress_ranges']
all_names={n for relative in paths if relative.endswith('.lean') for n in signatures((repo/relative).read_text())}
assert set(required_general) <= all_names, ('必要な一般形の欠落', set(required_general)-all_names)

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
inventory = json.loads((out / 's0809-imports.json').read_text())
required = {f.removeprefix('formal/').removesuffix('.lean').replace('/', '.') for f in inventory['direct'] + inventory['downstream']}
assert required <= closure
for relative in paths:
    if relative.endswith('.lean'):
        assert relative.removeprefix('formal/').removesuffix('.lean').replace('/', '.') in closure, relative

doc = (repo / 'docs/design/01-spec/01-12-core-calculus.md').read_text()
for name in ['SignatureScopedR', 'OpDecl.Scoped']:
    assert definition(wellformed,name) in doc, name
for f in ['docs/design/01-spec/01-12-core-calculus.md', 'docs/design/07-quality/07-04-formal-semantics.md']:
    p = repo / f
    examples = lambda s: re.findall(r'^```text\n(.*?)^```', s, re.M | re.S)
    assert examples(previous(p)) == examples(p.read_text()), f

axioms = (out / 'axioms.lean').read_text()
old_axioms = previous(out / 'axioms.lean')
assert axioms.startswith(old_axioms)
old_commands = re.findall(r'^#print axioms (\S+)', old_axioms, re.M)
commands = re.findall(r'^#print axioms (\S+)', axioms, re.M)
assert len(old_commands) == 348
assert len(commands) == len(set(commands)), '公理監査の命令の重複'
required = ['Benitoite.Release.Refinement.' + n for _,n,sig in additions if not re.match(r'private theorem ',sig)]
required += ['Benitoite.Release.Refinement.' + n for n in ['StateTyE.operation_all_ranges','StateTyE.operation_progress_ranges']]
assert set(required) <= set(commands), sorted(set(required)-set(commands))
patch = subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
manifest = {'base':base, 'recorded':datetime.datetime.now().astimezone().isoformat(),
    'formal_patch_bytes':len(patch), 'formal_patch_sha256':hashlib.sha256(patch).hexdigest(),
    'formal_files':[{'path':f,'bytes':len((repo/f).read_bytes()),'sha256':hashlib.sha256((repo/f).read_bytes()).hexdigest()} for f in paths],
    'protected_files':unchanged, 'general_theorems_checked':[{'path':f,'name':n} for f,n in checked],
    'axiom_prints':len(commands)}
(out / 's0809-final-manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
print(f'保護する{len(unchanged)}ファイル全体、形成3定義と暫定の形成構造体の不変性を照合')
print(f'一般の操作補題{len(checked)}件とapp_progressの操作経路に暫定拒否の使用なし')
print(f'import非循環、開始目録の直接{len(inventory["direct"])}・下流{len(inventory["downstream"])}モジュールと全変更ファイルの既定8入口への到達性を照合')
print(f'01-12の形成2写し・text例の不変性、既存348件を含む公理印刷命令{len(commands)}件を照合')
print('判定: OK')
