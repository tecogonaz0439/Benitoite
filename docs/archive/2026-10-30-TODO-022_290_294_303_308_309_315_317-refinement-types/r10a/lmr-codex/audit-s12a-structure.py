# coding: utf-8
"""段12aの定義・言明・仮定・読者・写しを監査する。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='1c3bb83a0'
root=Path('formal/Benitoite/Release/Refinement')
def old(path):return subprocess.check_output(['git','show',f'{base}:{path}'],cwd=repo,text=True)
def read(path):return (repo/path).read_text()
protected=['Typing','ProgramTyping','ProgramWellFormed','ProgramExtension','HandlerContracts',
 'Admissible','TypeSubstContracts','BuiltinResponse','ConstraintAssumptions','External',
 'ExternalResponse','StateTyping','MainStatements','MainTheorems','MainEffects',
 'Surface/CheckProgramSound','Surface/Syntax','Surface/Desugar','Surface/Check','Surface/CheckOpen',
 'Surface/CheckInfer','Surface/CheckOpenInfer']
for name in protected:
 p=root/(name+'.lean');assert read(p)==old(p),p
print(f'核の暫定拒否・規則・信頼条件・状態・主な定理・checker: {len(protected)}ファイルが開始版と同一')
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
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

statements=['# 段12aの定義と補題の旧・新\n\n基準 `1c3bb83a0`。新規宣言には旧の同名宣言は無い。規則の本文は [差分](s12a-definitions.patch)に保存する。\n']
same=added=0;modified=[]
for p in sorted(set(changed+new)):
 if not p.endswith('.lean'):continue
 before={} if p in new else declarations(old(p));after=declarations(read(p))
 for name,sig in after.items():
  istheorem='theorem ' in sig.split('\n')[0]
  if name in before and sig==before[name]:same+=istheorem
  else:
   if name in before and istheorem:modified.append([p,name])
   if name not in before and istheorem:added+=1
   statements.append(f'\n## {p}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名の宣言なし")}\n```\n\n新:\n\n```lean\n{sig}\n```\n')
print(f'同一の既存定理署名 {same}、新規定理 {added}、変更した補助署名 {len(modified)}')
for p,n in modified:print('補助署名の変更: '+p+': '+n)
assert set(tuple(x) for x in modified)=={(str(root/'Surface/Program.lean'),n) for n in ['bodyTyR_nil','ImplDecl.wellTyped_no_ranges','Def.wellTyped_no_ranges']},modified
graph={str(p.relative_to(repo/'formal'))[:-5].replace('/','.'):re.findall(r'^import (\S+)',p.read_text(),re.M) for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
seen=set();visiting=set()
def visit(m):
 assert m not in visiting,'循環: '+m
 if m in seen:return
 visiting.add(m)
 for x in graph.get(m,[]):visit(x)
 visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
initial=json.loads((record/'s12a-imports.json').read_text())
assert set(initial['direct'])|set(initial['downstream'])<=seen
for p in new:assert p.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print(f'既定8入口が直接{len(initial["direct"])}、下流{len(initial["downstream"])}、全新規を包含、import非循環')
for n in ['Rules','OpenSurface']:
 s=read(root/('Surface/'+n+'.lean'))
 assert '| opRanges ' in s and '| opDictsRanges ' in s
 assert 'theorem CallHeadTy.op ' in s and 'theorem CallHeadTy.opDicts ' in s
 arm=s[s.index('| E_Op '):s.index('| E_Op ')+1500]
 assert 'o ts xs)' in arm
s=read(root/'Surface/OpenSurface.lean')
assert '| consRanges ' in s and 'HasBlockQ D B (od.rkinds ++ ks)' in s
assert 'ClauseRangesDesugar' in read(root/'Surface/OpenSurfaceProperty1.lean')
assert '| .consRanges ' in read(root/'Surface/OpenSurfaceProperty1.lean')
assert 'sorry' not in read(root/'Surface/ClauseRangesDesugar.lean')
for p in [Path('docs/design/01-spec/01-12-core-calculus.md'),Path('docs/design/07-quality/07-04-formal-semantics.md')]:
 assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S)
 assert 'clause_ranges_desugar' in read(p),p
spec=read(Path('docs/design/01-spec/01-12-core-calculus.md'))
for n in ['Rules','OpenSurface']:
 src=read(root/('Surface/'+n+'.lean'))
 for ctor in ['opRanges','opDictsRanges']:
  a=src.index('  | '+ctor+' ');b=src.index('\n  | ',a+4)
  block=src[a:b].split('\n  /--')[0]
  assert ' '.join(block.split()) in ' '.join(spec.split()),n+': '+ctor
src=read(root/'Surface/OpenSurface.lean');a=src.index('    | consRanges ');b=src.index('\n  inductive HasBlockQ',a)
assert ' '.join(src[a:b].split()) in ' '.join(spec.split()),'consRanges写し'
src=read(root/'Surface/Program.lean');a=src.index('def BodyTyR ');b=src.index('\n/--',a)
assert ' '.join(src[a:b].split()) in ' '.join(spec.split()),'BodyTyR写し'
print('操作の範囲列・節の内外文脈・性質1の新腕・text例の同一性: OK')
if '--write' in sys.argv:
 (record/'s12a-statements.md').write_text(''.join(statements))
 patch=subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
 for p in new:
  q=subprocess.run(['git','diff','--no-index','--','/dev/null',p],cwd=repo,stdout=subprocess.PIPE);assert q.returncode in (0,1);patch+=q.stdout
 if len(patch)<=200000:(record/'s12a-definitions.patch').write_bytes(patch)
 else:print('完全差分は200 KB超。外部控えだけに保管する')
 (record/'s12a-final-manifest.json').write_text(json.dumps({p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(set(changed+new))},indent=2)+'\n')
 (record/'s12a-changed-files.md').write_text('# 段12aの形式化の変更ファイル\n\n'+''.join(f'- `{p}`\n' for p in sorted(set(changed+new))))
print('判定: OK')
