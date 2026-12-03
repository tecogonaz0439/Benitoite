"""D4e の変更を開始版と照合し、核・主な言明・信頼条件の保持を確認する。"""
from pathlib import Path
import json
import re
import subprocess
BASE = 'ff7c44cd172facd5d39ff30763145581d6d0fe4e'
def git(*args):
    return subprocess.check_output(['git', *args])
existing = git('ls-tree', '-r', '--name-only', BASE, '--', 'formal').decode().splitlines()
changed = set(git('diff', '--name-only', BASE, '--', 'formal').decode().splitlines())
new = set(git('ls-files', '--others', '--exclude-standard', 'formal').decode().splitlines())
# 規則・主要定理・標準表・信頼条件の既存ソースへ変更を許さない。
allowed = lambda n: (n.startswith('formal/Benitoite/Exchange/') or
    n.startswith('formal/tests/') or n == 'formal/README.md' or
    n == 'formal/Benitoite/Interval/ExchangeExamples.lean')
assert all(allowed(n) for n in changed | new), changed | new
interval_sample = 'formal/Benitoite/Interval/ExchangeExamples.lean'
old_sample = git('show', BASE + ':' + interval_sample).decode()
new_sample = old_sample.replace('"surfaceVersion":16', '"surfaceVersion":17').replace(
    '(["surfaceVersion"], toJson (15 : Nat)), (["traversalVersion"]',
    '(["surfaceVersion"], toJson (15 : Nat)), (["surfaceVersion"], toJson (16 : Nat)), (["traversalVersion"]')
assert Path(interval_sample).read_text() == new_sample
same = []
for name in existing:
    if name not in changed:
        assert git('show', BASE + ':' + name) == Path(name).read_bytes(), name
        same.append(name)
for name in ('docs/design/01-spec/01-12-core-calculus.md',):
    assert git('show', BASE + ':' + name) == Path(name).read_bytes(), name
for file in Path('formal').rglob('*.lean'):
    if '.lake' in file.parts:
        continue
    assert not re.search(r'\b(sorry|admit)\b|^\s*(?:(?:private|protected)\s+)?axiom\b', file.read_text(), re.M), str(file)
result = {'base': BASE, 'changed_existing_formal': sorted(changed), 'new_formal': sorted(new),
    'existing_formal_files_byte_identical': len(same),
    'core_rules_standard_rows_main_statements_and_trust_conditions': 'byte identical',
    'forbidden_tokens': []}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(result, ensure_ascii=False))
