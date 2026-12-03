"""D4b の変更範囲と既存の言明の展開先を開始版と照合する。根から実行する。"""
from pathlib import Path
import json,re,subprocess
BASE='b7937f3fc9bbf4548c9c55af5563b6aed87ec707'
ROOT='formal/Benitoite/Release/Refinement/Surface/'
ALLOWED={ROOT+n+'.lean' for n in ['AtScopeLower','AtScopeRun','AtScopeEntryExamples','AtScopeLowerExamples']}
def git(*args): return subprocess.check_output(['git',*args])
existing=git('ls-tree','-r','--name-only',BASE,'--','formal').decode().splitlines()
changed=set(git('diff','--name-only',BASE,'--','formal').decode().splitlines())
assert changed==ALLOWED,changed
assert not git('ls-files','--others','--exclude-standard','formal').strip()
preserved=[]
for file in existing:
    if file not in ALLOWED:
        assert git('show',BASE+':'+file)==Path(file).read_bytes(),file
        preserved.append(file)
# コメントを除いて、二つの定義の変更だけを許す。既存の証明の本文も同一である。
def uncomment(s): return re.sub(r'/--.*?-/', '', s, flags=re.S)
file=ROOT+'AtScopeLower.lean'
expected=git('show',BASE+':'+file).decode().replace(
    '| .withE _ e body =>\n        lowerExpr ok resolve (advance key 1) e +++ .restore',
    '| .withE _ e body =>\n        lowerExpr ok resolve (advance key 1) e ordinary +++ .restore')
assert uncomment(expected)==uncomment(Path(file).read_text()),file
file=ROOT+'AtScopeRun.lean'
expected=git('show',BASE+':'+file).decode().replace(
    '| .widen _ _ i => 1 + readCost st i + (if (transfer st a).isSome then 1 else 0)',
    '| .widen _ _ i => if (transfer st a).isSome then 1 + readCost st i + 1 else 0').replace(
    '| .okArm _ => 1 + (if (transfer st a).isSome then 1 else 0)',
    '| .okArm _ => if (transfer st a).isSome then 2 else 0')
assert uncomment(expected)==uncomment(Path(file).read_text()),file
for file in Path('formal').rglob('*.lean'):
    if '.lake' not in file.parts:
        source = re.sub(r'/-.*?-/', '', file.read_text(), flags=re.S)
        assert not re.search(r'\b(sorry|admit|axiom)\b',source),str(file)
doc='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda s:re.findall(r'```text[^\n]*\n.*?```',s,re.S)
old_blocks=blocks(git('show',BASE+':'+doc).decode())
assert blocks(Path(doc).read_text())==old_blocks
result={'base':BASE,'changed_existing_formal':sorted(changed),
 'existing_formal_files_byte_identical':len(preserved),'unchanged_spec_text_blocks':len(old_blocks),
 'authored_proof_source_changes':[],
 'all_standard_rows_signatures_responses_admission_tables':'byte identical',
 'legacy_six_rules_lower_reach_cost_budget_identity_selection':'byte identical',
 'main_statements_and_typing_definitions_Assumptions_TargetAgreement':'byte identical',
 'AtScopeLower_change':'withE value inherits ordinary; ordinary=false is unchanged',
 'AtScopeRun_change':'factless widen and okArm cost zero; transfer and all proof sources unchanged',
 'forbidden_tokens':[]}
Path(__file__).with_suffix('.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(result,ensure_ascii=False))
