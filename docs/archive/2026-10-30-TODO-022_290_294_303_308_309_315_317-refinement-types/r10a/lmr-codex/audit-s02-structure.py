"""段02の依存位置、既存ソースの不変性、帰納の腕を照合する。"""
from pathlib import Path
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
formal = repo / 'formal'
base = 'd0ef9748102569d1229177dd48cb8d5f65ba2c69'
prefix = 'Benitoite.Release.Refinement.'
modules = ['AnnotationNormalizeTyping', 'AnnotationNormalizeCommute']
graph = {}
for path in formal.rglob('*.lean'):
    if '.lake' in path.parts:
        continue
    name = '.'.join(path.relative_to(formal).with_suffix('').parts)
    graph[name] = re.findall(r'^import\s+(\S+)', path.read_text(), re.M)

def closure(name):
    seen, pending = set(), [name]
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        pending.extend(graph.get(current, []))
    return seen

for module in modules:
    dependencies = closure(prefix + module)
    blocked = [name for name in dependencies if name in {
        prefix + 'SubstTyping', prefix + 'ContextNormEq', prefix + 'ContextTransport'
    } or name.startswith(prefix + 'Surface.')]
    assert not blocked, blocked
    assert prefix + module in closure('Benitoite'), module
    print(f'{module}: import閉包{len(dependencies)}、代入・旧移送・表層への依存なし、既定import内')

changed = subprocess.check_output(
    ['git', 'diff', '--name-only', base, '--', 'formal'], cwd=repo, text=True).splitlines()
assert changed == ['formal/Benitoite.lean'], changed
before = subprocess.check_output(['git', 'show', f'{base}:formal/Benitoite.lean'], cwd=repo, text=True)
after = (formal / 'Benitoite.lean').read_text()
for module in modules:
    after = after.replace('import ' + prefix + module + '\n', '')
assert before == after
print('既存formalソース: 根のimport2行以外は開始版とバイト単位で同一')

source = (formal / 'Benitoite/Release/Refinement/Typing.lean').read_text()
proof = (formal / 'Benitoite/Release/Refinement/AnnotationNormalizeTyping.lean').read_text()

def body(name):
    start = proof.index('private theorem ' + name)
    remaining = proof[start:]
    next_match = re.search(r'\n[ \t]*private theorem ', remaining[1:])
    return remaining if next_match is None else remaining[:next_match.start() + 1]

for judgment, normal, exact in [
    ('HasTypeVQ', 'value_normal', 'value_exact'),
    ('HasTypeVsQ', 'values_normal', 'values_exact'),
    ('HasTypeEachQ', 'each_normal', 'each_exact'),
    ('HasTypeCQ', 'comp_normal', 'comp_exact'),
    ('HasTypeTelArgsQ', 'telArgs_normal', 'telArgs_exact'),
    ('TelBodyTy', 'telBody_normal', 'telBody_exact'),
    ('HasTypeArmsQ', 'arms_normal', 'arms_exact'),
    ('HasTypeClausesQ', 'clauses_normal', 'clauses_exact'),
    ('HasFailureClause', 'failure_normal', 'failure_exact'),
    ('AtCallAdmissible', 'atCall_normal', 'atCall_exact'),
]:
    start = source.index('  inductive ' + judgment + ' ')
    rest = source[start:]
    end = re.search(r'\n  (?:/--|inductive )|\nend', rest[1:])
    segment = rest if end is None else rest[:end.start() + 1]
    constructors = set(re.findall(r'^    \| (\w+)', segment, re.M))
    for name in [normal, exact]:
        arms = set(re.findall(r'^\s*\| \.(\w+)', body(name), re.M))
        missing = constructors - arms
        assert not missing, (judgment, name, missing)
    print(f'{judgment}: {len(constructors)}構成子、正規化・元の型の両証明に全腕あり')

for name in ['SubstTyping', 'Typing', 'ProgramTyping', 'HandlerContracts']:
    assert prefix + name in graph
print('段03以後の定義・代入・信頼条件の変更なし')
print('判定: OK')
