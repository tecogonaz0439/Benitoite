"""D4c の保存した全定理の型・主な言明・公理依存を比較する。"""
import argparse
import hashlib
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser()
parser.add_argument('before', type=Path)
parser.add_argument('after', type=Path)
parser.add_argument('before_log', type=Path)
parser.add_argument('after_log', type=Path)
args = parser.parse_args()

def index(path):
    result = {}
    decoder = json.JSONDecoder()
    for line in path.open():
        name, _ = decoder.raw_decode(line.split('"name":', 1)[1])
        result[name] = hashlib.sha256(line.encode()).hexdigest()
    return result

before, after = index(args.before), index(args.after)
changed = sorted(n for n in before.keys() & after.keys() if before[n] != after[n])
missing, added = sorted(before.keys() - after.keys()), sorted(after.keys() - before.keys())
prefix = 'Benitoite.Exchange.'
authored = {prefix + 'AdmitsRule.check_sound', prefix + 'AdmitsEntry.admitsRDec_sound'}
equations = {prefix + n for n in ['AdmitsRule.check._sparseCasesOn_1.else_eq',
                                 'AdmitsRule.check.eq_1', 'AdmitsRule.check.eq_2', 'builtinsOf.eq_1']}
equations |= {'_private.Benitoite.Exchange.Range.0.' + prefix + n
              for n in ['AdmitsRule.Holds.match_1.eq_1', 'AdmitsRule.Holds.match_1.eq_2',
                        'AdmitsRule.check.match_1.eq_1', 'AdmitsRule.check.match_1.eq_2']}
assert set(changed) == authored | equations, changed
expected_missing = {prefix + 'absoluteRanges' + suffix for suffix in
                    ['._sparseCasesOn_1.else_eq', '.eq_1', '.eq_2', '.eq_3', '.eq_def',
                     '_eq', '_eq._simp_1_5']}
expected_missing |= {'_private.Benitoite.Exchange.Builtins.0.' + prefix +
                     f'absoluteRanges.match_1.eq_{i}' for i in range(1, 4)}
assert set(missing) == expected_missing, missing
expected_added = {prefix + 'rangeExprCovers' + suffix for suffix in
                  ['._sparseCasesOn_1.else_eq', '._sparseCasesOn_2.else_eq',
                   '._sparseCasesOn_3.else_eq', '.eq_1', '.eq_2', '.eq_3', '.eq_4',
                   '_spec', '_spec._simp_1_6', '_spec._simp_1_7']}
expected_added |= {'_private.Benitoite.Exchange.Range.0.' + prefix +
                   f'rangeExprCovers.match_1.eq_{i}' for i in range(1, 5)}
expected_added |= {'_private.Benitoite.Exchange.Range.0.Benitoite.Scope.Domain.' +
                   f'Range.Covers.match_1.eq_{i}' for i in range(1, 6)}
expected_added.add('_private.Benitoite.Exchange.RangeAdmissionExamples.0.' + prefix +
                   'RangeAdmissionExamples.endpoint._proof_1')
assert set(added) == expected_added, added

def axioms(path):
    source = path.read_text()
    result = dict(re.findall(r"'([^']+)' depends on axioms: \[(.*?)\]", source, re.S))
    for name in re.findall(r"'([^']+)' does not depend on any axioms", source):
        result[name] = ''
    assert 'project axioms: []' in source
    return result

old_axioms, new_axioms = axioms(args.before_log), axioms(args.after_log)
assert len(old_axioms) == 72
assert old_axioms == new_axioms
for name, used in new_axioms.items():
    assert set(re.findall(r'[A-Za-z_.]+', used)) <= {'propext', 'Classical.choice', 'Quot.sound'}, name
result = {'before_count': len(before), 'after_count': len(after),
          'raw_identical': len(before) - len(changed) - len(missing),
          'authored_type_changes': sorted(authored), 'definition_equation_changes': sorted(equations),
          'removed_absolute_conversion_theorem_and_generated_equations': missing,
          'added': added, 'main_statement_and_trust_condition_changes': [],
          'main_axiom_comparisons': len(old_axioms), 'main_axiom_changes': [], 'project_axioms': [],
          'unclassified_changes': []}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(result, ensure_ascii=False))
