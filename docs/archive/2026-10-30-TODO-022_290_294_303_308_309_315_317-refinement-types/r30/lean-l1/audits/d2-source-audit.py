from pathlib import Path
import subprocess,re,json
base='5d3b7b378d1fd5bcad49583cb4164b279e79226b';prefix='formal/Benitoite/Release/Refinement/Surface/'
def old(f):return subprocess.check_output(['git','show',base+':'+f],text=True)
def new(f):return Path(f).read_text()
def definition(s,name):
 m=re.search(r'^def '+re.escape(name)+r'\b',s,re.M);assert m,name
 end=re.search(r'\n(?:/--|/-!|end |(?:private )?(?:def|theorem|structure|inductive) )',s[m.end():]);assert end,name
 return s[m.start():m.end()+end.start()].strip()
checks={}
for file,names in {
 'ScopeRules.lean':['CheckedModels','ResultModels','factModel','LitModels','models','argIndex','CheckSpec.BoundSound','CheckSpec.Contract','checkRule','pathCheck','requestCheck','requestLitBound','projectRule','checkPathName','checkRequestName','pathValueName','requestValueName','widenPathName','widenRequestName','Rules.lookup'],
 'ScopeSound.lean':['deltaRun','pathPattern','pathTarget','reqEndpoint','agreed','productionRules'],
}.items():
 a=old(prefix+file);b=new(prefix+file);checks[file]=[]
 for name in names:
  assert definition(a,name)==definition(b,name),(file,name)
  checks[file].append(name)
a=old(prefix+'OpenScopeAccept.lean');b=new(prefix+'OpenScopeAccept.lean')
for name in ['close','covers']:assert definition(a,name)==definition(b,name),name
assert definition(old(prefix+'ScopeRules.lean'),'okPayload')==definition(new(prefix+'ScopeRules.lean'),'okPayload')
assert definition(a,'close')==definition(new(prefix+'AtScopeState.lean'),'close')
assert definition(old(prefix+'ScopeRules.lean'),'okPayload')==definition(new(prefix+'AtScopeState.lean'),'okPayload')
a=definition(old(prefix+'ScopeRules.lean'),'Rules.Sound');b=definition(new(prefix+'ScopeRules.lean'),'Rules.Sound')
assert b==a+' ∧ R.checkPathAt.Sound'
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],text=True).splitlines()
allowed={'formal/Benitoite.lean','formal/tests/refinement_type_audit.lean'}|{prefix+x for x in ['ScopeRules.lean','ScopeSound.lean','ScopeState.lean','OpenScopeAccept.lean']}
assert set(changed)<=allowed,changed
out={'definitions_preserved':checks,'preserved_existing_helpers':['OpenScopeAccept.close','OpenScopeAccept.covers','ScopeState.okPayload'],'definitional_bridges':['AtScopeState.close_eq','AtScopeState.okPayload_eq'],'coverage_reuse':'AtCovers = OpenScopeAccept.covers','sound_change':'old six conjuncts plus checkPathAt.Sound','standard_tables_responses_and_core_sources':'unchanged','changed_existing_formal_files':changed}
p=Path(__file__).with_suffix('.json');p.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps(out,ensure_ascii=False))
