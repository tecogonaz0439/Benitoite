# coding: utf-8
"""段13の定義・言明・読者・写しの監査。実際の受理はLeanの既定buildで検査する。"""
from pathlib import Path
import re, subprocess, json, hashlib, sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='db211208c'
root=Path('formal/Benitoite/Release/Refinement')
def old(p): return subprocess.check_output(['git','show',f'{base}:{p}'],cwd=repo,text=True)
def read(p): return (repo/p).read_text()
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

protected=['Typing','ProgramTyping','ProgramWellFormed','ProgramExtension','HandlerContracts','Admissible','TypeSubstContracts',
 'BuiltinResponse','ConstraintAssumptions','External','ExternalResponse','SubstitutionContracts','StateTyping','MainStatements',
 'MainEffects','HandlerGeneral','ClosureStateLeaves','MainProgress','MainStepSound','FiniteStepPreservation',
 'Surface/Rules','Surface/OpenSurface','Surface/Program','Surface/CheckInfer','Surface/CheckOpenInfer',
 'Surface/CheckInferCertificates','Surface/CheckFormation','Surface/CheckOpenFormation','Surface/CheckOpenAdmissible',
 'Surface/CheckSource','Surface/CheckSupport','Surface/CheckGuide','Surface/CheckSound','Surface/CheckOpenSound']
for n in protected:
 p=root/(n+'.lean'); assert read(p)==old(p),p
print(f'核の規則・開始・状態・保存・信頼条件・表層規則・推論/Guide/支持/形成の共有部: {len(protected)}ファイル同一')
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
modified=[];removed=[];same=added=0;out=['# 段13の定義と補題の旧・新\n\n基準 `db211208c`。新規宣言には旧の同名宣言は無い。\n']
for p in sorted(set(changed+new)):
 if not p.endswith('.lean'): continue
 before={} if p in new else declarations(old(p)); after=declarations(read(p))
 for name in before.keys()-after.keys():
  removed.append((p,name))
  out.append(f'\n## {p}: {name}（廃止）\n\n旧:\n\n```lean\n{before[name]}\n```\n\n新: メソッドの非空checkerの受理拡張により成り立たない暫定の拒否補題を廃止。CheckMethodRangeExamplesの実際の受理・不正範囲の拒否へ置き換えた。\n')
 for name,sig in after.items():
  th=bool(re.search(r'\btheorem\b',sig.split('\n')[0]))
  if name in before and sig==before[name]: same+=th
  else:
   if name in before and th: modified.append([p,name])
   if name not in before and th: added+=1
   out.append(f'\n## {p}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名の宣言なし")}\n```\n\n新:\n\n```lean\n{sig}\n```\n')
assert set(removed)=={(str(root/'Surface/RangeCheckBoundary.lean'),n) for n in ['check_methName_nonempty_ranges','checkOpen_methName_nonempty_ranges']},removed
print('段10のメソッドの暫定拒否2補題を廃止。操作と節の6補題は署名・証明とも保持')
p=root/'Surface/RangeCheckBoundary.lean'
previous=old(p);current=read(p)
for n in ['check_methName_nonempty_ranges','checkOpen_methName_nonempty_ranges']:
 previous=re.sub(r'\ntheorem '+n+r'\b.*?(?=\ntheorem)', '', previous, flags=re.S)
previous=re.sub(r'/\-.*?\-/','',previous,flags=re.S)
current=re.sub(r'/\-.*?\-/','',current,flags=re.S)
assert previous==current,'操作・節の暫定拒否の本文の変更'
expected=json.loads((record/'s13-expected-signature-changes.json').read_text())
assert sorted(modified)==sorted(expected),modified
# 許可した補助の差を具体的な置換へ限定する。
for file,name,needle,replacement in [
 ('CheckDeclarationBase','checkImplWith_sound',
  '(hn : ImplNamesComplete q id)', '(hn : ImplNamesComplete q id) (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])'),
 ('CheckDeclarations','checkImpl_ok',
  '(h : checkImpl', '(hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) (h : checkImpl'),
 ('CheckDeclarationsSound','checkImpl_sound',
  '(hn : ImplNamesComplete q id)', '(hn : ImplNamesComplete q id) (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)'),
 ('CheckDeclarations','methodsResult_unknown',
  'BodyTelStopped {q with D := q.D.withView (views m), proofSteps := q.methodSteps i m}',
  'MethodBodyTelStopped (methodInput q i m ms (views m))')]:
 p=root/'Surface'/(file+'.lean'); previous=declarations(old(p))[name];current=declarations(read(p))[name]
 assert previous.count(needle)==1,(file,name)
 assert ' '.join(previous.replace(needle,replacement).split())==' '.join(current.split()),(file,name)
for name in ['bodyResult_sound','bodyResult_unknown']:
 p=root/'Surface/CheckOpenDeclarations.lean'
 assert declarations(old(p))[name].removeprefix('private ')==declarations(read(p))[name]
p=root/'Surface/CheckDeclarationBase.lean'
previous=declarations(old(p))['checkMethods_body'];current=declarations(read(p))['checkMethods_body']
expected=previous.replace('(hs : BlockCheckerSound check)', '(hs : RangeBodyCheckerSound check)').replace(
 '(hcd : q.D.classes id.cls = some cd)',
 '(hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames) (hcd : q.D.classes id.cls = some cd)')
assert ' '.join(expected.split())==' '.join(current.split()),'checkMethods_body: 許可した本体の健全性と完全性以外の署名差'
# 主なプログラムの二言明と、全ての頭の健全性の署名は同一。
for file,names in [('CheckProgramSound',['checkPreparedProgram_sound','checkProgram_sound']),
 ('CheckArguments',['head_sound','head_result_support']),('CheckOpenArguments',['head_sound','head_result_support']),
 ('CheckExprHeadSound',['methName_step']),('CheckOpenExprHeadSound',['methName_step'])]:
 p=root/'Surface'/(file+'.lean')
 for name in names: assert declarations(old(p))[name]==declarations(read(p))[name],(file,name)
print(f'既存署名同一{same}、新規定理{added}、補助署名の変更{len(modified)}（うち公開化だけ2）')
# 操作・節のcheckerの腕は段14まで保つ。
for file in ['Check','CheckOpen']:
 p=root/'Surface'/(file+'.lean');prev=old(p);cur=read(p)
 assert prev.replace('e@(.methName _ _ _ _ ds names ps [])','e@(.methName _ _ _ _ ds names ps _)')==cur,p
for file in ['CheckArguments','CheckOpenArguments']:
 p=root/'Surface'/(file+'.lean')
 def remove_methods(s):
  s=re.sub(r'  \| \.methName d m ts es us _names _ps .*?(?=  \| \.externalName)', '', s, flags=re.S)
  return re.sub(r'  case methName.method .*?(?=  case externalName.plain)', '', s, flags=re.S)
 assert remove_methods(old(p))==remove_methods(read(p)),p
print('操作・節の検査の維持、主な二言明・メソッドの頭の署名維持: OK')
graph={str(p.relative_to(repo/'formal'))[:-5].replace('/','.'):re.findall(r'^import (\S+)',p.read_text(),re.M) for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
seen=set();visiting=set()
def visit(m):
 assert m not in visiting,'循環: '+m
 if m in seen:return
 visiting.add(m)
 for x in graph.get(m,[]):visit(x)
 visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
initial=json.loads((record/'s13-imports.json').read_text())
assert set(initial['direct'])|set(initial['downstream'])<=seen
for p in new:assert p.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print(f'開始時の直接{len(initial["direct"])}・下流{len(initial["downstream"])}と新規モジュールは全て既定8入口内、import非循環')
for file in ['docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md']:
 p=Path(file)
 assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S),p
 for token in ['methodInput','ms.rkinds','BodyTyR','checkImpl_no_ranges_sound']:
  assert token in read(p),(p,token)
print('両章のcheckerの範囲条件・有限導出・空種類の系とtext例の不変性: OK')
if '--write' in sys.argv:
 (record/'s13-statements.md').write_text(''.join(out))
 (record/'s13-changed-files.md').write_text('# 段13の形式化の変更ファイル\n\n'+''.join(f'- `{p}`\n' for p in sorted(set(changed+new))))
 (record/'s13-final-manifest.json').write_text(json.dumps({p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(set(changed+new))},indent=2)+'\n')
print('判定: OK')
