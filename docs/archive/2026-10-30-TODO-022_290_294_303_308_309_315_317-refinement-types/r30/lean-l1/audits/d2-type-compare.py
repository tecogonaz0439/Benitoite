from pathlib import Path
import argparse,json,hashlib,re
parser=argparse.ArgumentParser(description='Compare saved D2 theorem types, statement bodies and axioms.')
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
assert not missing,missing
assert not changed,changed
assert len(old)==13,len(old)
assert not axiom_changes,axiom_changes
assert len(new)==27,len(new)
assert 'project axioms: []' in (args.after_log).read_text()
for name,used in new.items():
 assert set(re.findall(r'[A-Za-z_.]+',used))<= {'propext','Classical.choice','Quot.sound'},(name,used)
result={'before_count':len(before),'after_count':len(after),'raw_identical':len(before)-len(changed),'changed':changed,'missing':missing,'added_count':len(added),'added':added,'main_axiom_comparisons':len(old),'main_axiom_changes':axiom_changes,'axioms_printed':len(new),'project_axioms':[]}
(args.output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='added'},ensure_ascii=False))
