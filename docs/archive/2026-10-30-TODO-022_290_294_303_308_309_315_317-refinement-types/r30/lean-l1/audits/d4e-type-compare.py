"""D4e の保存した全定理の型・主な言明・公理依存を比較する。"""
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
(args.after.parent / 'D4e-type-differences.json').write_text(json.dumps(details, ensure_ascii=False) + '\n')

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



categories = {k: [] for k in ('binder_names_only', 'exchange_generated', 'exchange_version_example')}
unclassified = []
for n in changed:
    fields = [k for k in old[n] if k != 'name']
    if all(norm(old[n][k]) == norm(new[n][k]) for k in fields):
        categories['binder_names_only'].append(n)
    elif 'Benitoite.Exchange.' in n and re.search(r'\.(?:eq_[0-9]+|eq_def|else_eq|inj|injEq|sizeOf_spec|_sizeOf_[0-9]+_eq|_proof_[0-9]+|_simp_[0-9_]+)$', n):
        categories['exchange_generated'].append(n)
    elif 'Benitoite.Exchange.Refined.' in n and n.split('.')[-1].isdigit():
        categories['exchange_version_example'].append(n)
    else:
        unclassified.append(n)

expected_generated = {'Benitoite.Exchange.'+base+'.'+suffix
    for base in ('Comp.meth','CoreClause.mk','Expr.methName','Expr.opDicts','Expr.opName','SurfaceClause.mk','Val.op')
    for suffix in ('inj','injEq','sizeOf_spec')}
assert set(categories['exchange_generated']) == expected_generated
assert not categories['exchange_version_example']
assert len(categories['binder_names_only']) == 93

def axioms(path):
    source = path.read_text()
    result = dict(re.findall(r"'([^']+)' depends on axioms: \[(.*?)\]", source, re.S))
    for name in re.findall(r"'([^']+)' does not depend on any axioms", source):
        result[name] = ''
    assert 'project axioms: []' in source
    return result
old_axioms, new_axioms = axioms(args.before_log), axioms(args.after_log)
assert old_axioms == new_axioms
for name, used in new_axioms.items():
    assert set(re.findall(r'[A-Za-z_.]+', used)) <= {'propext', 'Classical.choice', 'Quot.sound'}, name
result = {'before_count':len(before), 'after_count':len(after),
    'raw_identical':len(before)-len(changed)-len(missing),
    'changed':changed, 'removed':missing, 'added':added,
    'classification':categories, 'unclassified_changes':unclassified,
    'main_axiom_comparisons':len(old_axioms), 'main_axiom_changes':[], 'project_axioms':[]}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ('changed','added','classification')}, ensure_ascii=False))
if missing or unclassified:
    raise SystemExit(1)
