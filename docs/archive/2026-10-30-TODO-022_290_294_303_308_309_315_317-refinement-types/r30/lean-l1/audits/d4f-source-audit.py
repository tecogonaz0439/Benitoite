"""開始版の核・信頼条件・主な言明と、sendIn以外の標準署名を照合する。"""
import hashlib
import json
from pathlib import Path
import re
import subprocess

base = '62a48dc7764afc35ad91398aa734639da6b36f2f'
# 実行位置を正として、gitの読み取りにだけ使う。
repo = Path.cwd()
def old(p):
    return subprocess.check_output(['git', 'show', f'{base}:{p}'])
def sha(b):
    return hashlib.sha256(b).hexdigest()
paths = subprocess.check_output(['git', 'ls-files', 'formal'], text=True).splitlines()
protected = []
for path in paths:
    p = Path(path)
    if p.suffix == '.lean' and ('Assumptions' in p.stem or 'Statements' in p.stem):
        before, after = old(path), p.read_bytes()
        assert before == after, path
        protected.append({'path': path, 'sha256': sha(after)})
name = 'formal/Benitoite/Release/Refinement/ScopeSignatures.lean'
before, after = old(name).decode(), Path(name).read_text()
pattern = r'def sendIn : PrimSig :=.*?(?=\ndef checkPathIn)'
assert re.sub(pattern, '', before, flags=re.S) == re.sub(pattern, '', after, flags=re.S)
semantics = ['ScopeDelta', 'ScopeValueDelta', 'RequestDelta', 'RequestValueDelta', 'AtDelta',
             'ModelHttp', 'ModelTargets', 'TargetTable']
unchanged = []
for name in semantics:
    path = f'formal/Benitoite/Release/Refinement/{name}.lean'
    before, after = old(path).decode(), Path(path).read_text()
    if name == 'ModelTargets':
        # このファイルの変更は証明内で送信を排除する一行だけである。
        before = before.split('/-- 全九行の実応答を型付け')[0]
        after = after.split('/-- 全九行の実応答を型付け')[0]
    assert before == after, path
    unchanged.append({'path': path, 'sha256': sha(after.encode()),
                      'portion': 'definitions before io_typed' if name == 'ModelTargets' else 'whole'})
for path in paths:
    if Path(path).suffix != '.lean':
        continue
    text = Path(path).read_text()
    assert not re.search(r'^\s*(?:axiom\s|(?:by\s+)?sorry\b|admit\b)', text, re.M), path
patch = subprocess.check_output(['git', 'diff', base, '--', 'formal'], text=True)
assert not any(re.search(r'\b(?:sorry|admit|axiom)\b', l) for l in patch.splitlines()
               if l.startswith('+') and not l.startswith('+++'))
result = {'base': base, 'protected_sources': protected, 'other_scope_signatures_identical': True,
          'unchanged_semantics': unchanged, 'new_axioms': [], 'sorry_admit': [],
          'rust_changes': subprocess.check_output(['git', 'diff', base, '--', 'crates']).decode()}
assert result['rust_changes'] == ''
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2)+'\n')
print(json.dumps({'protected_sources': len(protected), 'other_scope_signatures_identical': True,
                  'unchanged_semantics': len(unchanged), 'new_axioms': [], 'sorry_admit': [], 'rust_changes': 0}))
