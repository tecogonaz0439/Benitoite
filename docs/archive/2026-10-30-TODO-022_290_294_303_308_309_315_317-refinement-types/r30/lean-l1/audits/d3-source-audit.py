"""D3 の既存定義・規則・標準表・予算・番号の保存の監査。リポジトリの根から実行する。"""
from pathlib import Path
import hashlib
import json
import subprocess

BASE = '79291b6c1621382e0eec839f3cf710a57728665a'
ALLOWED = {'formal/Benitoite.lean', 'formal/tests/refinement_type_audit.lean'}
NEW = {
    'formal/Benitoite/Release/Refinement/Surface/' + name + '.lean'
    for name in ['AtScopeRun', 'AtScopeLower', 'AtScopeReach', 'AtScopeNumbering', 'AtScopeLowerExamples']
}


def git(*args):
    return subprocess.check_output(['git', *args])


existing = git('ls-tree', '-r', '--name-only', BASE, '--', 'formal').decode().splitlines()
changed = set(git('diff', '--name-only', BASE, '--', 'formal').decode().splitlines())
assert changed <= ALLOWED | NEW, changed
preserved = []
for file in existing:
    if file in ALLOWED:
        continue
    assert git('show', BASE + ':' + file) == Path(file).read_bytes(), file
    preserved.append(file)
assert Path('formal/Benitoite.lean').read_bytes() == git('show', BASE + ':formal/Benitoite.lean') + (
    b'\nimport Benitoite.Release.Refinement.Surface.AtScopeLowerExamples\n'
)
new_files = (changed - set(existing)) | set(
    git('ls-files', '--others', '--exclude-standard', 'formal').decode().splitlines()
)
assert new_files == NEW, new_files
for file in NEW:
    source = Path(file).read_text()
    assert 'decide +kernel' not in source, file
    assert '/Users/' not in source, file
result = {
    'base': BASE,
    'existing_formal_files_byte_identical': len(preserved),
    'existing_formal_changed': sorted(changed & set(existing)),
    'new_formal_files': sorted(NEW),
    'standard_tables_all_rows_responses_admission_and_core': 'byte identical',
    'legacy_scope_rules_lower_reach_accept_budget_and_identity': 'byte identical',
    'at_costs': {
        'ordinary_bind': '0, position only',
        'check': '1 + sum(argument costs) + 1 write',
        'widen': '1 + local read (including success-id check) + successful write',
        'ok': '1 read + successful write',
        'explicit_join': 'held fact positions',
        'read_record': '0',
        'held_items': 'one per position with a fact',
        'exceeded': 'freeze counters, forget all, no transfer in later steps',
        'enter_leave_restore': 'same Budget.enter/leave and failure-scope policy as legacy Run',
    },
    'numbering_proofs': ['Run.step_scope', 'lowerExpr_numbered', 'lowerBlock_numbered',
                         'analyze_trace', 'analyzeBody_occurrences', 'reach_occurrences'],
    'range_binding_proofs': ['close_outer_shift', 'close_clause_local', 'close_checkRangeShift'],
    'note': 'Source preservation is separate from compiled type/axiom comparison and behavioral guards.',
}
output = Path(__file__).with_suffix('.json')
output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(result, ensure_ascii=False))
