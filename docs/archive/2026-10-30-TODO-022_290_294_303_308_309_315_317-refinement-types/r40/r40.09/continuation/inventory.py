"""R40 の精密な署名を使う入力候補を読み、現在の CLI で静的に検査する。"""
from pathlib import Path
import argparse,collections,hashlib,json,re,subprocess,sys,tempfile,time
REPO=Path(__file__).resolve().parents[5]
OUT=Path(__file__).resolve().parent
sys.path.insert(0,str(REPO/'tools/source-migrate'))
from source_extract import snippets,Snippet
GROUPS={
 'R40.07':r'List\.(?:head|tail|append)\b',
 'R40.08':r'List\.(?:map|filter)\b',
 'R40.09':r'(?:Map|Set)\.(?:toList|fromList)\b',
 'R40.10':r'(?:Map|Set)\.(?:map|filter)\b',
 'R40.12':r'Range\.(?:minimum|maximum|value|lengthMinimum|lengthMaximum|checkedLength|lengthValues|indexValue|indexValues|get|checkInteger|checkLength|checkIndex)\b',
 'R40.14':r'NonEmptyList\b',
 'R40.F':r'(?:List\.(?:length|isEmpty|prepend|concatenate|reverse)|Bytes\.(?:fromList|toList|length)|String\.(?:byteLength|characterCount)|Map\.(?:size|set|remove|keys|values)|Set\.(?:size|add|remove|union|intersection|difference))\b',
}
RX=re.compile('|'.join('(?:'+v+')' for v in GROUPS.values()))
RISK=re.compile(r'\b(?:Reference|Set|Map|Task|Channel|Shrinker|Builder)\b|function\s*\(|\b(?:record|data)\b')
ROOTS={
 'tests':['crates/benitoite/tests','crates/benitoite/src'],
 'golden':['crates/benitoite/testdata'],
 'examples':['crates/benitoite/examples','tools/derive/examples','tools/skill-eval/tasks'],
 'docs':['docs/design','docs/reference','docs/ja'],
 'skill':['crates/benitoite/skill'],
}
def sha(b):return hashlib.sha256(b).hexdigest()
def md(data):
 text=data.decode();pattern=re.compile(r'^ {0,3}(`{3,}|~{3,})([^\n]*)\n(.*?)^ {0,3}\1\s*$',re.M|re.S)
 for m in pattern.finditer(text):
  info=m[2].strip()
  if info.split(' ')[0] not in ('benitoite','bnt','text',''):continue
  start=len(text[:m.start(3)].encode());source=m[3]
  yield Snippet(source,[start,start+len(source.encode())],'markdown:'+info)
def candidates():
 records=[]
 for category,roots in ROOTS.items():
  paths=set()
  for root in roots:
   base=REPO/root
   if base.exists():paths.update(p for p in base.rglob('*') if p.suffix in ('.bnt','.rs','.md') and p.is_file())
  for path in sorted(paths):
   rel=path.relative_to(REPO).as_posix()
   if rel.startswith('crates/benitoite/src/prelude/stdlib/'):continue
   data=(subprocess.check_output(['git','show','e289ef429417f29cd848d4305018ffa6d8efdf8e:'+rel],cwd=REPO) if rel in ('crates/benitoite/src/typeck/tests/refinement.rs','crates/benitoite/tests/refinement_domains.rs','crates/benitoite/skill/references/stdlib/Map.md','crates/benitoite/skill/references/stdlib/Set.md') else path.read_bytes())
   if not RX.search(data.decode(errors='replace')):continue
   units=md(data) if path.suffix=='.md' else snippets(rel,data,accept=lambda s: bool(RX.search(s)))
   for idx,unit in enumerate(units):
    source=unit.source
    if not RX.search(source):continue
    start=unit.boundaries[0] if unit.boundaries else 0
    row={'id':len(records),'category':category,'path':rel,'line':data[:start].count(b'\n')+1,'kind':unit.kind,'hold':unit.hold,'sha256':sha(source.encode()),'groups':[k for k,v in GROUPS.items() if re.search(v,source)],'invariant_or_function_candidate':bool(RISK.search(source)), 'source':source}
    if unit.hold:row['skip']=unit.hold
    elif path.suffix!='.bnt' and re.search(r'\bfunction\s+\w',source) and 'end function' not in source:row['skip']='function_fragment_or_signature'
    elif path.suffix!='.bnt' and not re.search(r'\b(?:function|record|data|const|type|effect)\s+\w',source):row['skip']='fragment_without_declarations'
    records.append(row)
 return records

def check(row,temp):
 if row.get('skip'):return
 source=row['source'];direct=row['kind']=='bnt'
 if direct:path=REPO/row['path']
 else:
  if not re.search(r'\bfunction\s+main\s*\(',source):source+='\nfunction main() -> Unit\n  ()\nend function\n';row['wrapper']='append empty main'
  path=temp/'probe.bnt';path.write_text(source)
 start=time.monotonic()
 try:r=subprocess.run([str(REPO/'target/debug/benitoite'),'check','--report=json',str(path)],cwd=REPO,capture_output=True,text=True,timeout=15)
 except subprocess.TimeoutExpired:row.update(exit='timeout',seconds=15);return
 row.update(exit=r.returncode,seconds=round(time.monotonic()-start,4))
 try:report=json.loads(r.stdout)
 except json.JSONDecodeError:row['cli_output']=(r.stdout+r.stderr).replace(str(REPO),'<repo>').replace(str(temp),'<temporary>')[:1800];return
 errors=[d for d in report.get('diagnostics',[]) if d.get('severity')=='error']
 report=json.loads(json.dumps(report).replace(str(REPO),'<repo>').replace(str(temp),'<temporary>'))
 errors=[d for d in report.get('diagnostics',[]) if d.get('severity')=='error']
 row['diagnostics']=[{'code':d.get('code'),'message':d.get('message'),'primary':d.get('primary'),'notes':d.get('notes')} for d in errors]
 row['complete']=report.get('complete')

def summary(rows):
 groups={}
 for cat in ROOTS:
  rs=[r for r in rows if r['category']==cat];checked=[r for r in rs if 'exit'in r]
  groups[cat]={'candidates':len(rs),'files':len({r['path'] for r in rs}),'risk_candidates':sum(r['invariant_or_function_candidate'] for r in rs),'checked':len(checked),'pass':sum(r['exit']==0 for r in checked),'fail':sum(r['exit']not in(0,'timeout') for r in checked),'timeout':sum(r['exit']=='timeout' for r in checked),'skipped':len(rs)-len(checked),'error_codes':dict(collections.Counter(d['code'] for r in checked for d in r.get('diagnostics',[])))}
 return groups

def main():
 parser=argparse.ArgumentParser();parser.add_argument('--run',action='store_true');parser.add_argument('--limit',type=int);args=parser.parse_args()
 start=time.monotonic();rows=candidates();eligible=[r for r in rows if not r.get('skip')];print('candidates',len(rows),'eligible',len(eligible),flush=True)
 if args.run:
  with tempfile.TemporaryDirectory(prefix='r40-09-inventory-') as tmp:
   for i,row in enumerate(eligible[:args.limit] if args.limit else eligible):
    check(row,Path(tmp))
    if (i+1)%100==0:print('checked',i+1,'seconds',round(time.monotonic()-start,1),flush=True)
  safe=[{k:v for k,v in r.items() if k!='source'} for r in rows]
  result={'command':'python3 continuation/inventory.py --run'+(f' --limit {args.limit}'if args.limit else ''),'binary_sha256':sha((REPO/'target/debug/benitoite').read_bytes()),'elapsed_seconds':round(time.monotonic()-start,2),'summary':summary(rows),'rows':safe}
  (OUT/('inventory-pilot.json'if args.limit else'inventory.json')).write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
 print(json.dumps(summary(rows),ensure_ascii=False,indent=2))
if __name__=='__main__':main()
