"""D4d の保存した全定理の型・主な言明・公理依存を比較する。"""
import argparse
import hashlib
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser()
for name in ('before', 'after', 'before_log', 'after_log'):
    parser.add_argument(name, type=Path)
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

# 型の保存物そのものを読み、変わった型と本文を証拠として控えへ残す。
def select(path, names):
    result = {}
    decoder = json.JSONDecoder()
    for line in path.open():
        name, _ = decoder.raw_decode(line.split('"name":', 1)[1])
        if name in names:
            result[name] = json.loads(line)
    return result

names = set(changed) | set(missing) | set(added)
old, new = select(args.before, names), select(args.after, names)
details = {n: {'before': old.get(n), 'after': new.get(n)} for n in sorted(names)}
(args.after.parent / 'D4d-type-differences.json').write_text(json.dumps(details, ensure_ascii=False) + '\n')

def norm(v):
 root,nodes=v;cache={}
 def go(i):
  if i in cache:return cache[i]
  tag,body=nodes[i]
  if tag=='app':x=[tag,go(body[0]),go(body[1])]
  elif tag in ['lam','forall']:
   _,(t,(b,bi))=body;x=[tag,go(t),go(b),bi]
  elif tag=='let':
   _,(t,(v,(b,nd)))=body;x=[tag,go(t),go(v),go(b),nd]
  elif tag=='proj':
   n,(j,b)=body;x=[tag,n,j,go(b)]
  else:x=[tag,body]
  cache[i]=hashlib.sha256(json.dumps(x).encode()).hexdigest();return cache[i]
 return go(root)


categories = {n: [] for n in ('binder_names_only', 'preparation_projection', 'parts_generated',
                              'preparation_generated', 'public_equations', 'private_match_equations')}
for n in changed:
    fields = [k for k in old[n] if k != 'name']
    if all(norm(old[n][k]) == norm(new[n][k]) for k in fields): category = 'binder_names_only'
    elif n == 'Benitoite.Exchange.CheckInput.Parts.custom': category = 'preparation_projection'
    elif n in {'Benitoite.Exchange.CheckInput.Parts.mk.' + suffix for suffix in ('inj','injEq','sizeOf_spec')}: category = 'parts_generated'
    elif n in {'Benitoite.Exchange.CheckInput.prepareParts._proof_' + i for i in ('7','8')}: category = 'preparation_generated'
    elif n.startswith('_private.') and re.search(r'\.(?:Check\.BuiltinSource\.builtins|CheckOpenArguments\.(?:ranges|typeArguments)|CheckPreparation\.enabled|PredicateGeneratedNames\.builtinNames)\.match_[0-9]+\.eq_[0-9]+$', n): category = 'private_match_equations'
    elif n in {'Benitoite.Release.Refinement.Surface.' + base + suffix
               for base, suffixes in [
                   ('Check.BuiltinSource.builtins', ('.eq_2','.eq_3','.eq_4','.eq_5','.eq_def')),
                   ('CheckOpenArguments.ranges', ('.eq_5','.eq_def')),
                   ('CheckOpenArguments.typeArguments', ('.eq_5','.eq_def')),
                   ('CheckPreparation.enabled', ('.eq_5','.eq_def')),
                   ('PredicateGeneratedNames.builtinNames', ('.eq_5','.eq_def'))]
               for suffix in suffixes}: category = 'public_equations'
    else: raise AssertionError(('unclassified changed declaration', n))
    categories[category].append(n)
assert {k: len(v) for k,v in categories.items()} == {
    'binder_names_only':16, 'preparation_projection':1, 'parts_generated':3,
    'preparation_generated':2, 'public_equations':13, 'private_match_equations':235}
renamed = {}
for n in missing:
    other = n.replace('1762','1765')
    assert other in added and 'AtScopeEntryExamples.0.' in n
    renamed[n] = other
    for field in [k for k in old[n] if k != 'name']:
        # 生成名の番号だけを写し、束縛名以外の型の全構造を照合する。
        mapped = json.loads(json.dumps(old[n][field]).replace('1762','1765'))
        assert norm(mapped) == norm(new[other][field]), n
new_authored = sorted(['Benitoite.Exchange.' + n for n in (
    'AdmitsEntry.admitsOpen_sound', 'AdmitsRule.checkOpen_sound', 'openRangeCovers_sound')] +
    ['Benitoite.Release.Refinement.Surface.CheckPreparation.prepare_checkedCustom'])
assert set(new_authored) <= set(added)
for n in set(added) - set(new_authored) - set(renamed.values()):
    assert (re.search(r'\.(?:eq_[0-9]+|else_eq|inj|injEq|sizeOf_spec|_proof_1|_simp_[0-9_]+)$', n)
            or n == 'Benitoite.Release.Refinement.Surface.Check.RangeAdmission.sound'), n
assert len(added) == 84 and len(renamed) == 3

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
          'changed': changed, 'removed': missing, 'added': added,
          'classification': categories, 'renamed_generated': renamed, 'new_authored_theorems': new_authored,
          'authored_existing_theorem_type_changes': [], 'main_statement_and_trust_condition_changes': [],
          'unclassified_changes': [], 'main_axiom_comparisons': len(old_axioms), 'main_axiom_changes': [], 'project_axioms': []}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(result, ensure_ascii=False))
