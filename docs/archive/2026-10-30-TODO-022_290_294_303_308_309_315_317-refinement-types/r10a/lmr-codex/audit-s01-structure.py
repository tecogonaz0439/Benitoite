"""段01の旧公開宣言と、代入より下層に置くモジュールの依存を照合する。"""
from pathlib import Path
import re
import subprocess

repo = Path(__file__).resolve().parents[4]
base = '63a65a93a'
root = Path('formal/Benitoite/Release/Refinement')

def previous(path):
    return subprocess.check_output(['git', 'show', f'{base}:{path}'], cwd=repo, text=True)

def signatures(source):
    result = {}
    for match in re.finditer(r'^[ \t]*(?:noncomputable )?(?:def|theorem) ([\w.?]+)', source, re.M):
        end = source.index(':=', match.start())
        result[match.group(1)] = source[match.start():end].strip()
    return result

before = signatures(previous(root / 'ContextNormEq.lean'))
after = signatures((repo / root / 'ContextNormEqBase.lean').read_text())
after.update(signatures((repo / root / 'ContextNormEq.lean').read_text()))
for name, statement in before.items():
    assert statement == after[name], name
print(f'旧ContextNormEqの宣言: {len(before)}件全て同一')
before = signatures(previous(root / 'Surface/NormalContext.lean'))
after = signatures((repo / root / 'Surface/NormalContext.lean').read_text())
assert before == after
print(f'旧Surface.NormalContextの公開定理: {len(before)}件全て同一')

# 範囲の一致と観測の補題も、移動前の全ての公開名・署名を保つ。
low = (repo / root / 'RangeScopedCodeBase.lean').read_text()
for relative in ['RangeScopedCode.lean', 'RangeCommute.lean']:
    old_declarations = signatures(previous(root / relative))
    current = signatures((repo / root / relative).read_text())
    current.update(signatures(low))
    for name, statement in old_declarations.items():
        assert current[name] == statement, name
    print(f'{relative}: 旧公開宣言{len(old_declarations)}件の署名が同一')

# import行から閉包を数える。外部のLean/Stdモジュールは末端として扱う。
graph = {}
for path in (repo / 'formal').rglob('*.lean'):
    if '.lake' in path.parts:
        continue
    name = '.'.join(path.relative_to(repo / 'formal').with_suffix('').parts)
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

blocked = {'SubstTyping', 'ContextNormEq', 'Surface.NormalContext'}
blocked = {'Benitoite.Release.Refinement.' + name for name in blocked}
for short in ['ContextNormEqBase', 'ContextNormTransport', 'RangeScopedCodeBase', 'AnnotationNormalize']:
    name = 'Benitoite.Release.Refinement.' + short
    dependencies = closure(name)
    assert not (dependencies & blocked), short
    print(f'{short}: import閉包{len(dependencies)}、代入と旧の上層3モジュールへの依存なし')
root_closure = closure('Benitoite')
for short in ['ExternalRangeWitness', 'ExternalRangeModelWitness',
              'ContextNormEqBase', 'ContextNormTransport', 'RangeScopedCodeBase', 'AnnotationNormalize']:
    assert 'Benitoite.Release.Refinement.' + short in root_closure, short
print('既定import根: 外部反例2件と新規4モジュールを全て含む')
for short in ['SubstTyping.lean', 'Typing.lean', 'ProgramTyping.lean', 'HandlerContracts.lean']:
    path = root / short
    assert previous(path) == (repo / path).read_text(), short
print('段02以後の型付け・代入規則4ファイル: 開始版と同一')
print('判定: OK')
