"""段18の変更範囲・核と主な言明の維持・写しを照合する。"""
from pathlib import Path
import hashlib, json, re, subprocess
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='f0beba10c'
root=Path('formal/Benitoite/Release/Refinement')
surface=root/'Surface'
def git(*args):return subprocess.check_output(['git',*args],cwd=repo,text=True)
def old(path):return git('show',base+':'+str(path))
def current(path):return (repo/path).read_text()
allowed={str(surface/(name+'.lean')) for name in [
 'CheckCompare','CheckOpen','CheckOpenCollectionSound','CheckOpenInfer','CheckOperationRangeExamples',
 'ClauseRangeExamples','ClauseRangesDesugar','OpenSurface','OpenSurfaceProperty1','OpenSurfaceScoped']}
new={str(surface/'ClauseCoverage.lean')}
assert set(git('diff','--name-only',base,'--','formal').splitlines())==allowed
assert set(git('ls-files','--others','--exclude-standard','formal').splitlines())==new
print('formal: 既存10ファイルと新規ClauseCoverageだけ。核の全定義・規則・信頼条件は不変')

def header(source,name,kind='theorem'):
 m=re.search(r'(?m)^\s*(?:(?:private|protected|noncomputable)\s+)*'+kind+r' '+re.escape(name)+r'(?=[\s{(])',source)
 assert m,name
 pos=m.end();depth=0;quoted=False
 while pos<len(source):
  c=source[pos]
  if c=='"':quoted=not quoted
  if not quoted:
   if c in '({[':depth+=1
   elif c in ')}]':depth-=1
   if depth==0 and (source.startswith(':=',pos) or re.match(r'where\b',source[pos:])):break
  pos+=1
 return source[m.start():pos].strip()
protected={
 'MainTheorems.lean':['preservation','steps_preservation','progress','step_sound','initial_typing','step_target_sound','reachable_target_sound','reachable_target_sound_event'],
 'Surface/Theorems.lean':['desugar_typed'], 'Surface/CheckProgramSound.lean':['checkProgram_sound']}
for file,names in protected.items():
 for name in names:assert header(old(root/file),name)==header(current(root/file),name)
print('主な十言明: 開始版と字面が同一')
p=surface/'OpenSurface.lean'
a=old(p);b=current(p)
def clause(source):
 i=source.index('    | consRanges {');return source[i:source.index('\n\n  inductive HasBlockQ',i)]
normalized=b.replace('import Benitoite.Release.Refinement.Surface.ClauseCoverage\n','').replace(clause(b),clause(a))
normalized=re.sub(r'(?m)^(.*(?:\| consRanges |exact \.consRanges ).*) h14( =>)?$',r'\1\2',normalized)
assert normalized==a
print('OpenSurface: consRangesと、その再構成の証明以外の既存規則はバイト単位で不変')
# 既存の例の本体を変えずに、新しい境界の例だけを追記する。
p=surface/'CheckOperationRangeExamples.lean'
tail='end\nend Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples\n'
a=old(p);b=current(p)
assert a.endswith(tail) and b.startswith(a[:-len(tail)]) and b.endswith(tail)
assert 'namespace ClauseTopCoverage' in b[len(a)-len(tail):]
print('受理拒否例: 既存例は同一。節のTop・固定・外R・結果の漏れと対照例を追加')
doc=current(Path('docs/design/01-spec/01-12-core-calculus.md'))
assert clause(current(surface/'OpenSurface.lean')) in doc
coverage=current(surface/'ClauseCoverage.lean')
i=coverage.index('def AtomCovers');j=coverage.index('\ntheorem of_covers',i)
assert coverage[i:j].strip() in doc
assert re.findall(r'```text\n(.*?)```',doc,re.S)==re.findall(r'```text\n(.*?)```',old(Path('docs/design/01-spec/01-12-core-calculus.md')),re.S)
assert '| Surface.ClauseCoverage |' in current(Path('docs/design/07-quality/07-04-formal-semantics.md'))
print('写し: consRanges・AtomCovers・Coversがソースと一致。07-04の行を追加。text例は不変')
axioms=current((record/'axioms.lean').relative_to(repo))
previous=old((record/'axioms.lean').relative_to(repo))
assert axioms.startswith(previous)
assert len(re.findall(r'^#print axioms ',previous,re.M))==679
added=re.findall(r'^#print axioms (\S+)',axioms[len(previous):],re.M)
assert len(added)==10
assert len(set(re.findall(r'^#print axioms (\S+)',axioms,re.M)))==689
print('公理入力: 旧679対象を全て保持し、新規10対象を追加（計689）')
# 完全な旧・新の言明。定義本体の差は同じディレクトリの完全差分に保存する。
statements=['# 段18の定義と補題の旧・新の言明\n\n基準 `f0beba10c`。省略した文脈の前提はない。新規は「旧: 同名宣言なし」である。定義の本体と証明の差は [全差分](s18-definitions.patch) に保存する。\n']
entries={
 'ClauseCoverage': [('AtomCovers','def'),('Covers','def'),('of_covers','theorem'),('atom_map','theorem'),('mapRanges','theorem'),('instR','theorem')],
 'CheckCompare':[(n,k) for n,k in [('clauseAtomCovers','def'),('clauseAtomCovers_sound','theorem'),('clauseEffCovers','def'),('clauseEffCovers_sound','theorem')]],
 'ClauseRangesDesugar':[('clause_ranges_desugar','theorem')],
 'OpenSurfaceProperty1':[('HasClausesQ.desugar','theorem')],
 'OpenSurfaceScoped':[('HasTypeQ.scoped','theorem'),('HasClausesQ.scoped','theorem')],
 'OpenSurface':[('HasClausesQ.rebuild','theorem')],
 'ClauseRangeExamples':[(n,'theorem') for n in ['clauses_typed','closed_clauses_typed','closed_clauses_with_return']],
 'CheckOpenCollectionSound':[('checkClausesAt_step','theorem')],
 'CheckOpen':[('checkClausesAt','def')],
 'CheckOpenInfer':[('inferClausesFuel','def')],
 'CheckOperationRangeExamples':[(n,'def') for n in ['readEffect','fixedPath','readDecl','input','fixedInput','outerInput','readCall','clause','caller','resultCaller']]+[(n,'theorem') for n in ['top_checked','fixed_rejected','outer_rejected','outer_same_checked','result_escape_rejected']]}
for file,items in entries.items():
 path=surface/(file+'.lean');before='' if str(path) in new else old(path);after=current(path)
 if file=='CheckOperationRangeExamples':before='';after=after[after.index('namespace ClauseTopCoverage'): ]
 for name,kind in items:
  statements.append('\n## '+file+'.'+name+'\n\n')
  if re.search(r'(?m)^\s*(?:(?:private|protected|noncomputable)\s+)*'+kind+' '+re.escape(name)+r'(?=[\s{(])',before):
   statements.append('旧:\n\n```lean\n'+header(before,name,kind)+'\n```\n')
  else:statements.append('旧: 同名宣言なし。\n')
  statements.append('\n新:\n\n```lean\n'+header(after,name,kind)+'\n```\n')
statements.append('\n## OpenSurface.HasClausesQ.consRanges\n\n旧:\n\n```lean\n'+clause(old(surface/'OpenSurface.lean'))+'\n```\n\n新:\n\n```lean\n'+clause(current(surface/'OpenSurface.lean'))+'\n```\n')
(record/'s18-statements.md').write_text(''.join(statements))
patch=git('diff',base,'--','formal')
for path in sorted(new):
 result=subprocess.run(['git','diff','--no-index','--','/dev/null',path],cwd=repo,text=True,stdout=subprocess.PIPE)
 assert result.returncode==1
 patch+=result.stdout
(record/'s18-definitions.patch').write_text(patch)
manifest={p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(allowed|new)}
(record/'s18-formal-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('完全な旧・新の言明、形式化の差分、11ファイルのハッシュを保存')
print('判定: OK')
