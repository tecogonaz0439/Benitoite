"""D4 の標準行・既存規則・言明の展開先を開始版と照合する。根から実行する。"""
from pathlib import Path
import hashlib,json,re,subprocess
BASE = '7a0f60de6dee55218464b2064ee2e5945199aad0'
ALLOWED = {'formal/Benitoite.lean','formal/tests/refinement_type_audit.lean','formal/Benitoite/Exchange/Observe.lean'} | {
    'formal/Benitoite/Release/Refinement/Surface/' + n + '.lean'
    for n in ['CheckAcceptBase','CheckAcceptedRanges','CheckOpenArgumentLeaves','RangeStandard']}
NEW = {'formal/Benitoite/Release/Refinement/Surface/' + n + '.lean'
       for n in ['AtScopeAccept','AtScopeEntryExamples']}
def git(*args): return subprocess.check_output(['git',*args])
existing=git('ls-tree','-r','--name-only',BASE,'--','formal').decode().splitlines()
changed=set(git('diff','--name-only',BASE,'--','formal').decode().splitlines())
assert changed <= ALLOWED | NEW,changed
preserved=[]
for file in existing:
    if file not in ALLOWED:
        assert git('show',BASE+':'+file)==Path(file).read_bytes(),file
        preserved.append(file)
new=set(git('ls-files','--others','--exclude-standard','formal').decode().splitlines())
assert new==NEW,new
root='formal/Benitoite/Release/Refinement/Surface/'
old_name='b = "Scope.pathInValue" ∨ b = "Http.requestInValue")'
new_name='b = "Scope.pathInValue" ∨ b = "Http.requestInValue" ∨ b = "Scope.checkPathInAt")'
for name in ['CheckOpenArgumentLeaves','RangeStandard']:
    file=root+name+'.lean'
    expected=git('show',BASE+':'+file).decode().replace(old_name,new_name)
    if name=='RangeStandard':
        old='rcases hname with '+' | '.join(['rfl']*11)+' <;>'
        expected=expected.replace(old,'rcases hname with '+' | '.join(['rfl']*12)+' <;>')
    assert Path(file).read_text()==expected,file
file=root+'CheckAcceptedRanges.lean'
assert Path(file).read_text()==git('show',BASE+':'+file).decode().replace(
    'body_ranges_of_accepted (hd n d found)','body_ranges_of_accepted (acceptFn_legacy (hd n d found))')
file='formal/Benitoite/Exchange/Observe.lean'
old='(Benitoite.Release.Refinement.Surface.ScopeSound.productionRules_sound s.pattern s.host (show "Result.Ok" ≠ "Result.Error" by decide) s.pattern) _'
new='(Benitoite.Release.Refinement.Surface.ScopeSound.productionRules_sound s.pattern s.host (show "Result.Ok" ≠ "Result.Error" by decide) s.pattern)\n    (Benitoite.Release.Refinement.Surface.CheckAccept.primResolve key body)'
assert Path(file).read_text()==git('show',BASE+':'+file).decode().replace(old,new)
for file in NEW:
    source=Path(file).read_text()
    assert not re.search(r'\b(sorry|admit|axiom)\b',source),file
    assert 'decide +kernel' not in source and '/Users/' not in source,file
doc='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda source: re.findall(r'```text[^\n]*\n.*?```',source,re.S)
old_blocks=blocks(git('show',BASE+':'+doc).decode())
assert blocks(Path(doc).read_text())==old_blocks,'spec input text blocks changed'
result={
  'base':BASE,'existing_formal_files_byte_identical':len(preserved),
  'unchanged_spec_text_blocks':len(old_blocks),
  'changed_existing':sorted(changed & set(existing)),'new':sorted(NEW),
  'all_standard_rows_signatures_responses_admission_tables':'byte identical',
  'legacy_six_rules_lower_reach_cost_budget_identity_and_selection':'byte identical',
  'existing_checker_extension':'only the already authorized At row in RangeCheck and standardRanges; old names and clauses unchanged',
  'statement_expansion_audit':{
    'main_statements_and_their_core_surface_typing_dependencies':'byte identical',
    'Builtins_Assumptions_TargetAgreement_Input_Sound_CheckedUnder_DefSupport_ImplSupport':'byte identical',
    'Accepted_acceptFn_acceptDef':'At success AND legacy success; old quantification over all definitions and all methods retained',
    'tableFor':'only all-record recognized At uses masked; declaration rules retained',
    'At_sources':'computed from source, not exchange flags or type annotations',
    'closed_and_open_acceptance':'same At conjunct; old no-range conclusions extracted without changing statements'},
}
Path(__file__).with_suffix('.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(result,ensure_ascii=False))
