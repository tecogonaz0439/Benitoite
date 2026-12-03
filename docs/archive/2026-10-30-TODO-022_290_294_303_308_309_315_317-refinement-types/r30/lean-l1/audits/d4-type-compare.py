from pathlib import Path
import argparse,json,hashlib,re
parser=argparse.ArgumentParser(description='Compare saved D4 theorem types, statement bodies and axioms.')
parser.add_argument('before',type=Path)
parser.add_argument('after',type=Path)
parser.add_argument('before_log',type=Path)
parser.add_argument('after_log',type=Path)
parser.add_argument('--output',type=Path,default=Path(__file__).with_suffix('.json'))
args=parser.parse_args()
def index(path):
 result={}
 decoder=json.JSONDecoder()
 for line in path.open():
  name,_=decoder.raw_decode(line.split('"name":',1)[1])
  result[name]=hashlib.sha256(line.encode()).hexdigest()
 return result
before=index(args.before);after=index(args.after)
missing=sorted(set(before)-set(after))
changed=sorted(n for n in before if n in after and before[n]!=after[n])
added=sorted(set(after)-set(before))
def axioms(path):
 result=dict(re.findall(r"'([^']+)' depends on axioms: \[(.*?)\]",path.read_text(),re.S))
 for name in re.findall(r"'([^']+)' does not depend on any axioms",path.read_text()):result[name]=''
 return result
old=axioms(args.before_log);new=axioms(args.after_log)
axiom_changes=[n for n in old if n not in new or old[n]!=new[n]]
# 定義を変えると Lean が生成する等式の右辺も変わる。手書きの定理と区別し、
# 以下の明示した六等式だけをソースの展開先の監査と組み合わせて照合する。
prefix='Benitoite.Release.Refinement.Surface.'
body_equations={prefix+n for n in [
 'CheckAccept.tableFor.eq_1','CheckAccept.acceptFn.eq_1','CheckAccept.acceptDef.eq_1',
 'CheckOpenArguments.standardRanges.eq_1','CheckOpenArguments.standardRanges.eq_2',
 'CheckOpenArguments.standardRanges.eq_def']}
alpha_equations={prefix+'CheckInfer.coerceExpr.eq_1',prefix+'CheckOpenInfer.coerceExpr.eq_1'}
assert set(changed)==body_equations | alpha_equations,changed
arity={'bvar':2,'fvar':2,'mvar':2,'sort':2,'const':3,'app':3,'lam':5,'forall':5,'let':6,'nat':2,'string':2,'proj':4}
def flatten(node,n):
 fields=[]
 for _ in range(n-1):fields.append(node[0]);node=node[1]
 return fields+[node]
def dag_hash(dag):
 root,nodes=dag;hashes=[]
 for node in nodes:
  tag=node[0];f=flatten(node,arity[tag])
  if tag in ('lam','forall'):
   f[1]='_';f[2]=hashes[f[2]];f[3]=hashes[f[3]]
  elif tag=='let':
   f[1]='_'
   for i in (2,3,4):f[i]=hashes[f[i]]
  elif tag=='app':f[1]=hashes[f[1]];f[2]=hashes[f[2]]
  elif tag=='proj':f[3]=hashes[f[3]]
  hashes.append(hashlib.sha256(json.dumps(f,ensure_ascii=False,separators=(',',':')).encode()).hexdigest())
 return hashes[root]
canonical=lambda n:n.split('.0.',1)[1] if n.startswith('_private.') and '.0.' in n else n
for name in missing:
 assert name.startswith('_private.') and re.search(r'\.match_[0-9]+\.eq_[0-9]+$',name),name
 assert any(canonical(name).startswith(prefix+n+'.') for n in
   ['Identity.preorderExprs','ScopeLower.argForm','ScopeLower.lowerArgs','ScopeLower.pick']),name
wanted={canonical(n) for n in missing}
def select(path,wanted_names,canonical_names):
 result={}
 decoder=json.JSONDecoder()
 for line in path.open():
  name,_=decoder.raw_decode(line.split('"name":',1)[1])
  if name in wanted_names or canonical(name) in canonical_names:result[name]=json.loads(line)
 return result
old_nodes=select(args.before,set(changed)|set(missing),set())
new_nodes=select(args.after,set(changed),wanted)
for name in alpha_equations:
 assert all(dag_hash(old_nodes[name][key])==dag_hash(new_nodes[name][key])
   for key in old_nodes[name] if key!='name'),name
copies={}
for name in missing:
 matches=[n for n,v in new_nodes.items() if canonical(n)==canonical(name) and
   all(old_nodes[name][key]==v[key] for key in old_nodes[name] if key!='name')]
 assert matches,('unmatched generated theorem',name)
 copies[name]=sorted(matches)[0]
assert len(old)==48,len(old)
assert not axiom_changes,axiom_changes
assert len(new)>=48,len(new)
assert 'project axioms: []' in (args.after_log).read_text()
for name,used in new.items():
 assert set(re.findall(r'[A-Za-z_.]+',used))<= {'propext','Classical.choice','Quot.sound'},(name,used)
result={'before_count':len(before),'after_count':len(after),
 'raw_identical':len(before)-len(changed)-len(missing),
 'authored_theorem_type_changes':[],'authored_theorem_missing':[],
 'definition_equation_changes':sorted(body_equations),'alpha_only_equations':sorted(alpha_equations),
 'generated_private_copies_with_identical_type':copies,'unmatched_generated_theorems':[],
 'added_count':len(added),'added_names_sha256':hashlib.sha256(('\n'.join(added)+'\n').encode()).hexdigest(),
 'main_axiom_comparisons':len(old),'main_axiom_changes':axiom_changes,'axioms_printed':len(new),'project_axioms':[],
 'note':'Every difference is classified. Private copies match the complete DAG of their type exactly; binder-only changes match modulo binder names. Six definition equations follow the explicitly audited acceptance and At admission definitions.'}
(args.output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='generated_private_copies_with_identical_type'},ensure_ascii=False))
print('generated private copies matched exactly:',len(copies))
