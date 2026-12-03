# coding: utf-8
"""段12bの欄の撤去・互換系・言明・読者・写しを検査する。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='1b2fd636c'
root=Path('formal/Benitoite/Release/Refinement')
def old(path):return subprocess.check_output(['git','show',f'{base}:{path}'],cwd=repo,text=True)
def read(path):return (repo/path).read_text()
def declarations(src):
    ans={}
    pat=r'^\s*(?:@\[[^\]]*\]\s*)?((?:(?:private|protected|noncomputable|partial)\s+)*(?:theorem|def|abbrev|inductive|structure))\s+([\w.\u0080-\uffff]+)'
    for m in re.finditer(pat,src,re.M):
        pos=m.end();depth=0;quoted=False
        while pos<len(src):
            c=src[pos]
            if c=='"':quoted=not quoted
            if not quoted:
                if c in '({[':depth+=1
                elif c in ')}]':depth-=1
                if depth==0 and (src.startswith(':=',pos) or re.match(r'where\b',src[pos:]) or re.match(r'\n\s*\|',src[pos:])):break
            pos+=1
        ans[m[2]]=src[m.start():pos].strip()
    return ans

protected=['Typing','ProgramTyping','HandlerContracts','Admissible','TypeSubstContracts',
 'BuiltinResponse','ConstraintAssumptions','External','ExternalResponse','SubstitutionContracts',
 'StateTyping','MainStatements','MainEffects','HandlerGeneral','ClosureStateLeaves','MainProgress',
 'MainStepSound','FiniteStepPreservation','Surface/Rules','Surface/OpenSurface','Surface/Program',
 'Surface/CheckProgramSound','Surface/Check','Surface/CheckOpen','Surface/CheckInfer','Surface/CheckOpenInfer']
for name in protected:
 p=root/(name+'.lean'); assert read(p)==old(p),p
print(f'一般の規則・保存・進行・信頼条件・状態・checker: {len(protected)}ファイルが開始版と同一')
for filename,name in [('ProgramWellFormed','Program.WellFormed'),('ProgramExtension','Program.Additions')]:
 p=root/(filename+'.lean')
 def block(src):
  a=src.index('structure '+name);b=src.index('\n/--',a);return src[a:b]
 before=block(old(p));after=block(read(p))
 before=re.sub(r'/\-.*?\-/','',before,flags=re.S)
 before=re.sub(r'^  (opRanges|methRanges).*?(?=\n[^ \n]|\n  \w|\Z)','',before,flags=re.S|re.M)
 assert ' '.join(before.split())==' '.join(after.split()),name+': 二欄以外の変更'
 assert not re.search(r'^  (opRanges|methRanges)\b',after,re.M),name
for p in (repo/root).rglob('*.lean'):
 if 'Surface' in p.parts:continue
 src=p.read_text()
 assert not re.search(r'\.(?:opRanges|methRanges)\b',src),p
 assert not re.search(r'case (?:opRanges|methRanges)\b',src),p
print('核の暫定2欄と全読者: 0件')
allowed={'op_no_ranges':{'ProgramWellFormed.lean'},'meth_no_ranges':{'ProgramWellFormed.lean'},
 'op_ranges_nil':{'HandlerCalls.lean'},'meth_ranges_nil':{'LazyInversion.lean','CloseApplication.lean'},
 'meth_view_ranges_nil':{'CloseApplication.lean'},
 'findClause_body_of_wellFormed':{'TypeSubstCallSites.lean'}}
for name,paths in allowed.items():
 found={str(p.relative_to(repo/root)) for p in (repo/root).rglob('*.lean')
   if 'Surface' not in p.parts and re.search(r'\b'+name+r'\b',p.read_text())}
 assert found<=paths,(name,found)
print('旧空列専用系: 自身と旧の互換系内だけ、一般経路の読者0件')
for n in ['TypeSubstCallSites','TypeSubstCalls','TypeSubstCasesMethods']:
 p=root/(n+'.lean')
 if (repo/p).exists(): assert not re.search(r'\.(opRanges|methRanges|op_no_ranges|meth_no_ranges)\b',read(p)),p
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
statements=['# 段12bの定義と補題の旧・新\n\n基準 `1b2fd636c`。新規宣言には旧の同名宣言は無い。\n']
modified=[];added=same=0
for p in sorted(set(changed+new)):
 if not p.endswith('.lean'):continue
 before={} if p in new else declarations(old(p));after=declarations(read(p))
 for name,sig in after.items():
  istheorem=bool(re.search(r'\btheorem\b',sig.split('\n')[0]))
  if name in before and sig==before[name]:same+=istheorem
  else:
   if name in before and istheorem:modified.append((p,name))
   if name not in before and istheorem:added+=1
   statements.append(f'\n## {p}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名の宣言なし")}\n```\n\n新:\n\n```lean\n{sig}\n```\n')
expected={(str(root/'ProgramWellFormed.lean'),'Program.WellFormed.'+n) for n in ['op_no_ranges','meth_no_ranges']}
expected|={(str(root/'CloseApplication.lean'),'ClosureTy.meth_view_ranges_nil'),(str(root/'TypeSubstCallSites.lean'),'HasTypeClausesQ.findClause_body_of_wellFormed')}
assert set(modified)==expected,modified
for filename,name,before,after in [
 ('ProgramWellFormed.lean','Program.WellFormed.op_no_ranges',
  '(hl : P.ops o = some od)', '(hl : P.ops o = some od) (hk : od.rkinds = [])'),
 ('ProgramWellFormed.lean','Program.WellFormed.meth_no_ranges',
  '(hm : cd.methods m = some ms)', '(hm : cd.methods m = some ms) (hk : ms.rkinds = [])'),
 ('CloseApplication.lean','ClosureTy.meth_view_ranges_nil',
  '(hP : P.WellFormed)', '(hk : ∀ cl cd, P.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])'),
 ('TypeSubstCallSites.lean','HasTypeClausesQ.findClause_body_of_wellFormed',
  '(hp : P.WellFormed)', '(_hp : P.WellFormed) (hkinds : ∀ name od, o = .user name → P.ops name = some od → od.rkinds = [])')]:
 p=root/filename
 previous=declarations(old(p))[name];current=declarations(read(p))[name]
 assert previous.count(before)==1,name
 assert ' '.join(previous.replace(before,after,1).split())==' '.join(current.split()),name+': 許可した局所条件以外の署名差'
print(f'既存署名同一{same}、局所空条件の変更{len(modified)}、新規定理{added}')
graph={str(p.relative_to(repo/'formal'))[:-5].replace('/','.'):re.findall(r'^import (\S+)',p.read_text(),re.M) for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
seen=set();visiting=set()
def visit(m):
 assert m not in visiting,'循環: '+m
 if m in seen:return
 visiting.add(m)
 for x in graph.get(m,[]):visit(x)
 visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
initial=json.loads((record/'s12b-imports.json').read_text())
assert set(initial['direct'])|set(initial['downstream'])<=seen
for p in new:assert p.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print(f'開始時の直接{len(initial["direct"])}・下流{len(initial["downstream"])}と新規は全て既定8入口内、import非循環')
spec=read(Path('docs/design/01-spec/01-12-core-calculus.md'))
src=read(root/'ProgramWellFormed.lean');a=src.index('structure Program.WellFormed');b=src.index('/--',a)
assert ' '.join(src[a:b].split()) in ' '.join(spec.split()),'WellFormedの写し'
for p in [Path('docs/design/01-spec/01-12-core-calculus.md'),Path('docs/design/07-quality/07-04-formal-semantics.md')]:
 assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S)
print('形成の写しとtext例の不変性: OK')
if '--write' in sys.argv:
 (record/'s12b-statements.md').write_text(''.join(statements))
 (record/'s12b-final-manifest.json').write_text(json.dumps({p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(set(changed+new))},indent=2)+'\n')
 (record/'s12b-changed-files.md').write_text('# 段12bの形式化の変更ファイル\n\n'+''.join(f'- `{p}`\n' for p in sorted(set(changed+new))))
print('判定: OK')
