"""D4c の差分が交換の範囲許容に限られることを開始版と照合する。"""
from pathlib import Path
import json
import re
import subprocess

BASE = 'a4b7f2511418d1cff82a1bd2197a82607cd3e3d5'
allowed = {'formal/Benitoite.lean', 'formal/Benitoite/Exchange/Range.lean',
           'formal/Benitoite/Exchange/Builtins.lean', 'formal/Benitoite/Exchange/RangeExamples.lean'}

def git(*args):
    return subprocess.check_output(['git', *args])

existing = git('ls-tree', '-r', '--name-only', BASE, '--', 'formal').decode().splitlines()
changed = set(git('diff', '--name-only', BASE, '--', 'formal').decode().splitlines())
assert changed == allowed, changed
new = set(git('ls-files', '--others', '--exclude-standard', 'formal').decode().splitlines())
assert new == {'formal/Benitoite/Exchange/RangeAdmissionExamples.lean'}, new
same = []
for name in existing:
    if name not in allowed:
        assert git('show', BASE + ':' + name) == Path(name).read_bytes(), name
        same.append(name)
for name in ('formal/Benitoite.lean', 'formal/Benitoite/Exchange/RangeExamples.lean'):
    old = git('show', BASE + ':' + name).decode()
    if name.endswith('RangeExamples.lean'):
        expected = old.replace('[.path (.tree ["data", "x"]), dataTree]',
                               '[.path (.tree ["data", "x"]), .absolute dataTree]')
        expected = expected.replace('[dataTree, .path (.tree ["data", "x"])]',
                                    '[.absolute dataTree, .path (.tree ["data", "x"])]')
        expected = expected.replace('[dataTree]\n', '[.absolute dataTree]\n')
    else:
        expected = old + '\nimport Benitoite.Exchange.RangeAdmissionExamples\n'
    assert Path(name).read_text() == expected, name
for name in ('docs/design/01-spec/01-12-core-calculus.md',
             'docs/design/07-quality/07-04-formal-semantics.md'):
    assert git('show', BASE + ':' + name) == Path(name).read_bytes(), name
for file in Path('formal').rglob('*.lean'):
    if '.lake' in file.parts:
        continue
    assert not re.search(r'\b(sorry|admit)\b|^\s*(?:(?:private|protected)\s+)?axiom\b',
                         file.read_text(), re.M), str(file)
result = {'base': BASE, 'changed_existing_formal': sorted(changed), 'new_formal': sorted(new),
          'existing_formal_files_byte_identical': len(same),
          'core_rules_standard_rows_main_statements_and_trust_conditions': 'byte identical',
          'spec_and_formal_semantics_chapters': 'byte identical', 'forbidden_tokens': []}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(result, ensure_ascii=False))
