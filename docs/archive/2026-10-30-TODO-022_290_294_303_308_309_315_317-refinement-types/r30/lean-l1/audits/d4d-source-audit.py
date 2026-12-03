"""D4d の差分が交換の範囲許容に限られることを開始版と照合する。"""
from pathlib import Path
import json
import re
import subprocess

BASE = 'c469d98503f4c72f2b4090c0099632923843a29e'
allowed = {'formal/Benitoite/Exchange/CheckInput.lean',
           'formal/Benitoite/Exchange/RangeAdmissionExamples.lean'}
allowed |= {'formal/Benitoite/Release/Refinement/Surface/' + n + '.lean' for n in (
    'CheckBuiltinSource', 'CheckOpenArgumentLeaves', 'CheckPreparation', 'PredicateGeneratedNames',
    'PredicateSimulationActiveProviders', 'PredicateSimulationLookup',
    'PredicateSimulationResponseSteps', 'PredicateSimulationStateOperations')}

def git(*args):
    return subprocess.check_output(['git', *args])

existing = git('ls-tree', '-r', '--name-only', BASE, '--', 'formal').decode().splitlines()
changed = set(git('diff', '--name-only', BASE, '--', 'formal').decode().splitlines())
assert changed == allowed, changed
new = set(git('ls-files', '--others', '--exclude-standard', 'formal').decode().splitlines())
assert new == {'formal/Benitoite/Exchange/OpenRangeAdmission.lean'}, new
same = []
for name in existing:
    if name not in allowed:
        assert git('show', BASE + ':' + name) == Path(name).read_bytes(), name
        same.append(name)
# 公開名の処理と内部行の供給の証明は、custom と同じ不活性な分岐を加えただけである。
for name in sorted(allowed):
    if '/Predicate' in name:
        old = git('show', BASE + ':' + name).decode()
        expected = old.replace('| .custom _ | .unrestrictedRanges _', '| .custom _ | .checkedCustom .. | .unrestrictedRanges _')
        expected = expected.replace('| custom _ | unrestrictedRanges _', '| custom _ | checkedCustom _ _ | unrestrictedRanges _')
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
