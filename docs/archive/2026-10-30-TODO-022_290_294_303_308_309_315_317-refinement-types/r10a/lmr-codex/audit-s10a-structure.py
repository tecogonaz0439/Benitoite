# coding: utf-8
"""段10a: 添字化以外の規則の不変性、読者、写しを照合する。"""
from pathlib import Path
import hashlib,json,re,subprocess
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='6ffb5751d'
path='formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean'
def old(p):return subprocess.check_output(['git','show',base+':'+p],cwd=repo,text=True)
def read(p):return (repo/p).read_text()
before=old(path);after=read(path)
def mutual(s):
    start=s.index('mutual\n  inductive HasTypeQ');end=s.index('\nend',start)+4
    return s[start:end]
a=mutual(before)
a=re.sub(r'(inductive Has\w+Q \(D : Declarations\) \(B : Builtins\)) \(ks : List Scope.Domain.Kind\) \(opPrim : OpPrim\) \(Q : NoFailCtx\) :\n      ',r'\1 :\n      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →\n      ',a)
a=re.sub(r'(    \| \w+ )\{',r'\1{ks opPrim Q ',a)
assert mutual(after)==a,'七判断の規則に添字化以外の差がある'
newpart=after[after.index('\n\n/-- 同じ範囲文脈'):after.index('\n\n/-- 元の依存列')]
option='-- 同じ文脈を使う既存規則でも、範囲文脈を固定パラメータへ戻さない。\nset_option inductive.autoPromoteIndices false in\n'
assert after.count(option)==1
assert after.replace(option,'').replace(newpart,'').replace(mutual(after),mutual(before))==before
names=['HasTypeQ','HasTypesQ','HasEachQ','HasFixedQ','HasArmsQ','HasClausesQ','HasBlockQ']
constructors=re.findall(r'^    \| (\w+)',a,re.M)
reconstructed=re.findall(r'^  \| (\w+)',newpart,re.M)
assert constructors==reconstructed
assert len(constructors)==98
assert re.findall(r'^theorem (Has\w+Q)\.rebuild',newpart,re.M)==names
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
scope='formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean'
assert sorted(changed)==sorted([path,scope]) and new==[],(changed,new)
def signatures(src):
    ans={}
    for m in re.finditer(r'^\s*(?:(?:private|protected|noncomputable)\s+)*(?:theorem|def|abbrev|inductive|structure)\s+([\w.]+)',src,re.M):
        pos=m.end();depth=0
        while pos<len(src):
            c=src[pos]
            if c in '({[':depth+=1
            elif c in ')}]':depth-=1
            if depth==0 and (src.startswith(':=',pos) or re.match(r'where\b',src[pos:]) or re.match(r'\n\s*\|',src[pos:])):break
            pos+=1
        ans[m[1]]=' '.join(src[m.start():pos].split())
    return ans
assert signatures(read(scope))==signatures(old(scope))
assert 'exact HasTypeQ.rec' in read(scope)
for i in range(1,8):assert f'(motive_{i} :=' in read(scope)
assert read(scope).count('(fun {ks ')==98
assert re.findall(r'set_option maxHeartbeats \d+',read(scope))==re.findall(r'set_option maxHeartbeats \d+',old(scope))
print('七判断: 固定パラメータD/B、添字ks/opPrim/Q。98規則の前提・結論は添字化以外同一')
print('七つのrebuildは98規則全てを同じ前提で再構成。辞書・CallHeadTy・BodyTyは本文も同一')
print('形式化の変更はOpenSurface/OpenSurfaceScopedの2ファイル。scopeの全言明と上限は同一、直接のrecと98枝を確認。性質1・checker等は本文も同一')
files={str(p.relative_to(repo/'formal')).removesuffix('.lean').replace('/','.'):p for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
graph={m:re.findall(r'^import (\S+)',p.read_text(),re.M) for m,p in files.items()}
seen=set();visiting=set()
def visit(m):
    assert m not in visiting,'import循環: '+m
    if m in seen:return
    visiting.add(m)
    for dep in graph.get(m,[]):visit(dep)
    visiting.remove(m);seen.add(m)
roots=['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']
for r in roots:visit(r)
initial=json.loads((record/'s10a-start.json').read_text())
direct={p.removeprefix('formal/').removesuffix('.lean').replace('/','.') for p in initial['files'] if p.endswith('.lean')}
assert direct<=seen, sorted(direct-seen)
source='Benitoite.Release.Refinement.Surface.OpenSurface'
downstream={source}
while True:
    more={m for m,deps in graph.items() if set(deps)&downstream}
    if more<=downstream:break
    downstream|=more
assert downstream<=seen
print(f'既定8入口: 広い読者{len(direct)}とOpenSurfaceの下流{len(downstream)-1}を包含。import非循環')
for p in ['docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md']:
    assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S)
    assert '七判断' in read(p) and '添字' in read(p) and 'rebuild' in read(p)
print('01-12/07-04の写し: 添字と再構成を記載。text例は同一')
patch=subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
(record/'s10a-definitions.patch').write_bytes(patch)
manifest={p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in changed}
(record/'s10a-final-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
(record/'s10a-imports.json').write_text(json.dumps({'direct':sorted(direct),'downstream':sorted(downstream),'roots':roots},indent=2)+'\n')
statements=['# 段10aの定義・言明の旧と新\n\n基準: `6ffb5751d`。七判断の適用の順と98構成子の前提・結論は保つ。完全な本体の差は [差分](s10a-definitions.patch) にある。\n']
for name in names:
    statements.append('\n## '+name+'\n\n旧:\n\n```lean\n'+re.search(r'  inductive '+name+r' .*?(?=\n    /--|\n    \|)',mutual(before),re.S)[0].strip()+'\n```\n\n新:\n\n```lean\n'+re.search(r'  inductive '+name+r' .*?(?=\n    /--|\n    \|)',mutual(after),re.S)[0].strip()+'\n```\n')
    sig=re.search(r'theorem '+name+r'\.rebuild.*?(?= := by)',newpart,re.S)[0]
    statements.append('\n再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:\n\n```lean\n'+sig+'\n```\n')
statements.append('\n## OpenSurfaceScopedの既存の全言明\n\n旧と新は同一である。本文だけを相互帰納子への直接の適用へ変更した。\n')
for name,sig in signatures(read(scope)).items():
    statements.append('\n```lean\n'+sig+'\n```\n')
(record/'s10a-statements.md').write_text(''.join(statements))
print('判定: OK')
