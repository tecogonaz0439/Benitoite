# coding: utf-8
"""段10の構文・旧規則・import閉包・言明・写しを照合する。"""
from pathlib import Path
import hashlib,json,re,subprocess,sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='3d438df9f'
root=Path('formal/Benitoite/Release/Refinement')
def old(path):
    return subprocess.check_output(['git','show',f'{base}:{path}'],cwd=repo,text=True)
def read(path):return (repo/path).read_text()
protected=['Typing','ProgramTyping','ProgramWellFormed','ProgramExtension','HandlerContracts',
    'Admissible','TypeSubstContracts','BuiltinResponse','ConstraintAssumptions','External',
    'ExternalResponse','StateTyping','MainStatements','MainTheorems','MainEffects',
    'Surface/Rules','Surface/OpenSurface','Surface/Program','Surface/Theorems',
    'Surface/CheckProgramSound']
for name in protected:
    p=root/(name+'.lean');assert read(p)==old(p),p
print(f'開始版と同一: 核の規則・形成・信頼条件・状態・主な定理・表層規則など{len(protected)}ファイル')
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
# Signature extraction ignores defaults inside parentheses and never interprets proof text.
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
statements=['# 段10の定義・言明の旧と新\n\n基準は `3d438df9f`。新規宣言の旧は同名の宣言なし。既存の定理の言明は全件維持する。構文と走査の定義の本体の差は [定義の差分](s10-definitions.patch)に記す。\n']
count=0;new_count=0
for path in sorted(set(changed+new)):
    if not path.endswith('.lean'):continue
    after=declarations(read(path));before={} if path in new else declarations(old(path))
    for name,sig in after.items():
        if 'theorem ' in sig.split('\n')[0]:
            if name in before:
                assert sig==before[name],f'既存定理の言明の差: {path}:{name}'
                count+=1
            else:new_count+=1
        if name not in before or sig!=before[name]:
            statements.append(f'\n## {path}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名の宣言なし")}\n```\n\n新:\n\n```lean\n{sig}\n```\n')
print(f'変更ファイル内の既存定理の同一署名: {count}。新規定理: {new_count}')
# Verify all lexical readers (including unrelated old layers) belong to the default graph.
files={str(p.relative_to(repo/'formal')).removesuffix('.lean').replace('/','.'):p for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
graph={m:re.findall(r'^import (\S+)',p.read_text(),re.M) for m,p in files.items()}
visiting=set();seen=set()
def visit(m):
    assert m not in visiting,'import循環: '+m
    if m in seen:return
    visiting.add(m)
    for dep in graph.get(m,[]):visit(dep)
    visiting.remove(m);seen.add(m)
for r in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(r)
initial=json.loads((record/'s10-imports.json').read_text())
direct=set(initial['direct']) & set(initial['imports'])
nonmodules=set(initial['direct'])-direct
assert direct | set(initial['downstream']) <= seen
for p in new:assert p.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print(f'既定8入口: 全読者{len(direct)}と下流{len(initial["downstream"])}、新規{len(new)}モジュールを包含。import非循環')
syn=read(root/'Surface/Syntax.lean');desugar=read(root/'Surface/Desugar.lean')
assert syn.count('(ranges : List RangeIx := [])')==5
assert '(dictCount : Nat := 0) (nranges : Nat := 0)' in syn
spec=read(Path('docs/design/01-spec/01-12-core-calculus.md'))
for constructor in ['methName','opName','opDicts']:
    declaration=re.search(r'\| '+constructor+r' .*?(?=\n\s*(?:/--|\|))',syn,re.S).group(0)
    assert ' '.join(declaration.split()) in ' '.join(spec.split()),constructor
assert '(DictEv.toValList us) rs)' in desugar
assert '(desugarBlock opPrim .other body) nranges ::' in desugar
assert '(mapBlock (liftRanges nranges ρ) body)' in read(root/'Surface/RangeMap.lean')
assert '(nr := nr + nranges)' in read(root/'Surface/Scoped.lean')
for name in ['Check','CheckOpen']:
    s=read(root/('Surface/'+name+'.lean'))
    assert '.cons o n ntys body rest ndicts 0, .node .Clauses_cons' in s
for name in ['CheckArguments','CheckOpenArguments']:
    s=read(root/('Surface/'+name+'.lean'))
    assert '.opName o ts [], .plain' in s
    assert '.opDicts o ts ds _names _ps [], .plain' in s
    assert '.methName d m ts es us _names _ps [], .method' in s
for name in ['CheckInfer','CheckOpenInfer']:
    assert read(root/('Surface/'+name+'.lean')).count('range-binding clauses are not checked yet')==2
assert '(← walkClauses q R (child path 1) rest) ndicts nranges' in read(Path('formal/SurfaceCheck/Walk.lean'))
exchange=read(Path('formal/Benitoite/Exchange/Syntax.lean'))
assert 'checkMethodOperationRangeFields j' in exchange
assert 'unsupported surface clause field: nranges' in exchange
for p in [Path('docs/design/01-spec/01-12-core-calculus.md'),Path('docs/design/07-quality/07-04-formal-semantics.md')]:
    assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S)
    assert 'nr + nranges' in read(p)
print('構文の範囲列・束縛数、脱糖、束縛下の写像とscope、閉開checkerの拒否、交換境界、2写しとtext例の不変性: OK')
if '--write' in sys.argv:
    (record/'s10-statements.md').write_text(''.join(statements))
    patch=subprocess.check_output(['git','diff',base,'--','formal'],cwd=repo)
    for p in new:
        r=subprocess.run(['git','diff','--no-index','--','/dev/null',p],cwd=repo,stdout=subprocess.PIPE)
        assert r.returncode in (0,1);patch+=r.stdout
    (record/'s10-definitions.patch').write_bytes(patch)
    manifest={p:{'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} for p in sorted(set(changed+new))}
    (record/'s10-final-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (record/'s10-changed-files.md').write_text('# 段10の形式化の変更ファイル\n\n'+''.join(f'- `{p}`\n' for p in sorted(set(changed+new))))
print('判定: OK')
