"""A2Lの候補生成、メタデータ境界、既存の言明を開始版と照合する。"""
from pathlib import Path
import re
import subprocess
HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
BASE = 'c326e2a3cce276a6975e4706fcc940052603a877'
ROOT = 'formal/Benitoite/Release/Refinement/Surface/'
def old(path):
    return subprocess.check_output(['git','show',BASE+':'+path],cwd=REPO,text=True)
for name in ['CheckInfer','CheckOpenInfer']:
    before = old(ROOT+name+'.lean'); after=(REPO/(ROOT+name+'.lean')).read_text()
    # 通常の束縛と期待型付き束縛の腕をそのまま保持する。
    pattern = r'      \| \.bind k a e rest =>[\s\S]*?(?=      \| |  termination_by)'
    assert re.findall(pattern,before) == re.findall(pattern,after), name
    assert 'bindingAs?' in after and '(fun seed =>' in after
    assert 'certs.bindingMode == .related && rawTyEq q.formation.atoms a.core b.core' in after
    assert 'then .ok (a.core, [])' in after
    assert 'branchFactsLegacy' in after and 't.refinementPredicates.foldl' in after
    assert 'Pred.ofConjuncts sg.type.refinementPredicates' in after
    print(name+': bindの両腕不変、子のseedへの適合、共通core、Bool全層、従来候補を確認')
source=(REPO/(ROOT+'LetBindingSource.lean')).read_text()
assert 'constructors d' in source and 'dataConstructors' not in source  # 列は呼出側から供給
for text in ['info.origin == .inferred','info.site == .named','e.valueOf?','v.toTerm?','Ty.refineNorm a p']:
    assert text in source, text
completion=(REPO/(ROOT+'LetBindingCompletion.lean')).read_text()
assert '| .constE a e => .constE a e' in completion
assert 'sourceAt table path' in completion
binding=(REPO/(ROOT+'CheckValueBinding.lean')).read_text()
assert 'D.dataConstructors d' in binding and 'bindingPredicatesEq' in binding
assert 'asType seed' in binding and 'normTyEq atoms t target' in binding
print('Source: 注釈由来は型補完のみ、constEを走査しない。data全件、末尾の関係の構文照合')
exceptions={'refinement_accept_reject','nested_proof_errors'}
count=0; changed=[]
for path in [ROOT+'CheckValueBinding.lean',ROOT+'CheckInfer.lean',ROOT+'CheckOpenInfer.lean',ROOT+'CheckInferExamples.lean']:
    before=old(path);after=(REPO/path).read_text()
    pattern=r'^theorem\s+(\w+)([\s\S]*?)(?::=\s+by\b|:=\n)'
    a=dict(re.findall(pattern,before,re.M));b=dict(re.findall(pattern,after,re.M))
    for name,header in a.items():
        if b.get(name)!=header:
            assert name in exceptions,(path,name)
            changed.append(name)
        else: count+=1
assert set(changed)==exceptions,changed
print(f'既存公開theorem: {count}言明同一。診断用の拒否入力を修正: '+', '.join(changed))
print('主な十言明は別のaudit-a2l-signatures.pyでファイル全体を照合する')
print('判定: OK')
