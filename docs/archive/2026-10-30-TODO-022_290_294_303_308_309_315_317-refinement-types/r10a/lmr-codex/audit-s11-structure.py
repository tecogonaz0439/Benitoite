# coding: utf-8
"""段11の定義・言明・信頼条件・import・写しを監査する。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='226451883'
root=Path('formal/Benitoite/Release/Refinement')
def old(path):
    return subprocess.check_output(['git','show',f'{base}:{path}'],cwd=repo,text=True)
def read(path):return (repo/path).read_text()
protected=['Typing','ProgramTyping','ProgramWellFormed','ProgramExtension','HandlerContracts',
    'Admissible','TypeSubstContracts','BuiltinResponse','ConstraintAssumptions','External',
    'ExternalResponse','StateTyping','MainStatements','MainTheorems','MainEffects',
    'Surface/CheckProgramSound','Surface/Syntax','Surface/Desugar','Surface/Check','Surface/CheckOpen',
    'Surface/CheckInfer','Surface/CheckOpenInfer']
for name in protected:
    p=root/(name+'.lean');assert read(p)==old(p),p
print(f'開始版と同一: 核の規則・暫定拒否・信頼条件・状態・主な定理・checkerなど{len(protected)}ファイル')
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
def declarations(src):
    ans={}
    pat=r'^\s*((?:(?:private|protected|noncomputable|partial)\s+)*(?:theorem|def|abbrev|inductive|structure))\s+([\w.\u0080-\uffff]+)'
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

statements=['# 段11の定義・言明の旧と新\n\n基準 `226451883`。完全な定義と構成子の変更は [差分](s11-definitions.patch)を参照する。新規宣言の旧は同名の宣言なし。\n']
count=0; added=0; sig_changes=[]
for path in sorted(set(changed+new)):
    if not path.endswith('.lean'):continue
    after=declarations(read(path));before={} if path in new else declarations(old(path))
    for name,sig in after.items():
        theorem='theorem ' in sig.split('\n')[0]
        if theorem and name in before:
            if sig==before[name]:count+=1
            else:sig_changes.append((path,name))
        elif theorem:added+=1
        if name not in before or sig!=before[name]:
            statements.append(f'\n## {path}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名の宣言なし")}\n```\n\n新:\n\n```lean\n{sig}\n```\n')
allowed={(str(root/'Surface/Program.lean'),'ImplDecl.WellTyped.desugar'),
         (str(root/'Surface/CheckDeclarationBase.lean'),'checkMethods_body')}
assert set(sig_changes)==allowed,sig_changes
p=str(root/'Surface/Program.lean')
a=declarations(old(p))['ImplDecl.WellTyped.desugar'];b=declarations(read(p))['ImplDecl.WellTyped.desugar']
removed=' (hkr : ∀ cl cd, D.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])'
assert ' '.join(a.split()).replace(removed,'')==' '.join(b.split())
p=str(root/'Surface/CheckDeclarationBase.lean')
a=declarations(old(p))['checkMethods_body'];b=declarations(read(p))['checkMethods_body']
assert ' '.join(a.split()).replace('BodyTy (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel)',
    'BodyTyR (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel) ms.rkinds')==' '.join(b.split())
print(f'既存定理の同一署名: {count}、新規定理: {added}、変更署名: {len(sig_changes)}')
for p,n in sig_changes:print('変更署名: '+p+': '+n)
files={str(p.relative_to(repo/'formal')).removesuffix('.lean').replace('/','.'):p for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
graph={m:re.findall(r'^import (\S+)',p.read_text(),re.M) for m,p in files.items()}
visiting=set();seen=set()
def visit(m):
    assert m not in visiting,'import循環: '+m
    if m in seen:return
    visiting.add(m)
    for dep in graph.get(m,[]):visit(dep)
    visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
initial=json.loads((record/'s11-imports.json').read_text())
assert set(initial['direct'])|set(initial['downstream_excluding_direct'])<=seen
for p in new:assert p.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print(f'既定8入口: 直接{len(initial["direct"])}・下流{len(initial["downstream_excluding_direct"])}・新規{len(new)}を包含、import非循環')
for p in [Path('docs/design/01-spec/01-12-core-calculus.md'),Path('docs/design/07-quality/07-04-formal-semantics.md')]:
    assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S)
    assert 'MethodRangeCheck' in read(p)
# 実装本体の一般経路から全メソッドの暫定拒否への参照を除く。
program=read(root/'Surface/Program.lean')
a=program.index('theorem ImplDecl.WellTyped.desugar ')
b=program.index('theorem ImplDecl.WellTyped.desugar_no_ranges ')
assert 'hkr' not in program[a:b]
assert 'BodyTyR (D.withView (views m)) B opPrim (QTel ms.tel) ms.rkinds' in program
assert 'body.Scoped (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length) (nr := ms.rkinds.length)' in ' '.join(read(root/'Surface/Theorems.lean').split())
for p in ['Rules','OpenSurface']:
    text=read(root/('Surface/'+p+'.lean'))
    assert '| methRanges ' in text and 'theorem CallHeadTy.meth ' in text
    assert 'meth_ranges_view' in text and 'meth_ranges_nil' in text
    # E_MethName は名前の値化にも同じ列を渡す。
    arm=text[text.index('| E_MethName '):text.index('| E_MethName ')+1200]
    assert (' ps ranges)' in arm or ' ps xs)' in arm or ' ps rs)' in arm)
assert 'MethodRows ks C Γ.length Q ms es' in read(root/'Surface/OpenSurface.lean')
spec=read(Path('docs/design/01-spec/01-12-core-calculus.md'))
for name in ['Rules','OpenSurface']:
    src=read(root/('Surface/'+name+'.lean'));a=src.index('  | methRanges ');b=src.index('\n  | ',a+4)
    block=src[a:b].split('\n  /--')[0]
    assert ' '.join(block.split()) in ' '.join(spec.split()),name+'規則の写し'
a=program.index('def ImplDecl.WellTyped ');b=program.index('\n/--',a)
assert ' '.join(program[a:b].split()) in ' '.join(spec.split()),'実装の型付けの写し'
print('範囲列の保持・呼出し元の行文脈・BodyTyR・空種類の系・写しとtext例: OK')
if '--write' in sys.argv:
    (record/'s11-statements.md').write_text(''.join(statements))
    patch=subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
    for p in new:
        r=subprocess.run(['git','diff','--no-index','--','/dev/null',p],cwd=repo,stdout=subprocess.PIPE);assert r.returncode in (0,1);patch+=r.stdout
    (record/'s11-definitions.patch').write_bytes(patch)
    manifest={p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(set(changed+new))}
    (record/'s11-final-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (record/'s11-changed-files.md').write_text('# 段11の形式化の変更ファイル\n\n'+''.join(f'- `{p}`\n' for p in sorted(set(changed+new))))
print('判定: OK')
