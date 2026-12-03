"""b全体の四構成子、旧392行、核・信頼条件と旧交換を直接比較する。"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
from audit_definitions import declarations, masked
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--base',required=True)
p.add_argument('--target',required=True)
p.add_argument('--report',required=True,type=Path)
a=p.parse_args()
def git(*args): return subprocess.check_output(['git',*args],cwd=REPO,text=True)
base=git('rev-parse',a.base).strip()
target=a.target if a.target=='WORKTREE' else git('rev-parse',a.target).strip()
def read(rev,f): return (REPO/f).read_text() if rev=='WORKTREE' else git('show',rev+':'+f)
def normalized(s): return re.sub(r'\s+','',masked(s))
r='formal/Benitoite/Release/Refinement/'
changed=[]
for module in ['Rules','OpenSurface']:
    f=r+'Surface/'+module+'.lean'
    old,new=(declarations(read(rev,f))[('inductive','HasTypeQ',0)] for rev in [base,target])
    def split(s):
        cases=list(re.finditer(r'^    \| (E_Binary|E_Neg) ',s,re.M))
        assert len(cases)==2
        result={}
        for m in reversed(cases):
            end=re.search(r'^    \| ',s[m.end():],re.M)
            assert end
            stop=m.end()+end.start()
            result[m[1]]=s[m.start():stop]
            s=s[:m.start()]+s[stop:]
        return s,result
    rest0,cs0=split(old);rest1,cs1=split(new)
    assert normalized(rest0)==normalized(rest1),module
    for name in ['E_Binary','E_Neg']:
        assert normalized(cs0[name])!=normalized(cs1[name])
        changed.append({'file':f,'constructor':name,'old':cs0[name],'new':cs1[name]})
print('宣言的な規則: 閉じた/開いたE_Binary・E_Negの四構成子だけ。相互の他の規則・判断の型は同一')
f=r+'Surface/Basic.lean'
assert normalized(read(base,f))==normalized(read(target,f))
print('Operator.allowed/typeArgs: コメントだけの差。演算子の選択は同一')
f=r+'StandardModelSignatures.lean'
def rows(s,name):
    match=re.search(r'^def '+re.escape(name)+r'(?=[\s(:])',s,re.M)
    assert match
    end=re.search(r'\n(?=\S)',s[match.end():])
    s=s[match.start():match.end()+end.start() if end else len(s)]
    return dict(re.findall(r'^  \| \.(p\d+) => (.+)$',s,re.M))
for name in ['Primitive.name','Primitive.provider','Primitive.signature']:
    old,new=(rows(read(rev,f),name) for rev in [base,target])
    assert len(old)==392 and len(new)==458
    assert all(new.get(k)==v for k,v in old.items())
    assert set(new)-set(old)=={f'p{i:03}' for i in range(393,459)}
print('旧392行の名前・署名・providerを全件保持し、66別名だけを追加')
unchanged=['Typing','MainTheorems','MainStatements','BuiltinResponse','SubstitutionContracts','ConstraintAssumptions',
 'StandardModelApplication','StandardModelResponse','StandardModelCompletion','StandardModelGeneral',
 'Surface/Desugar','Surface/Syntax','Surface/Theorems','Surface/CheckProgramSound','Surface/CheckInput',
 'Surface/CheckDeclarationBase','Surface/CheckTablesBase','Surface/CheckOuterValues','Surface/CheckOuterValuesSound']
protected={}
for module in unchanged:
    f=r+module+'.lean';old,new=read(base,f),read(target,f)
    assert old==new,f
    protected[f]=hashlib.sha256(new.encode()).hexdigest()
for path in (REPO/'formal/Benitoite/Exchange').glob('*.lean'):
    f=str(path.relative_to(REPO));old,new=read(base,f),read(target,f)
    assert old==new,f
    protected[f]=hashlib.sha256(new.encode()).hexdigest()
print('核・脱糖・十言明と信頼条件・aの結果の移送・Exchangeの全読者: 保護したファイル全体同一')
blocks=lambda s: re.findall(r'```text\n[\s\S]*?```',s)
doc='docs/design/01-spec/01-12-core-calculus.md'
assert blocks(read(base,doc))==blocks(read(target,doc))
print('01-12の既存text例: 全24ブロック同一')
a.report.write_text(json.dumps({'base':base,'target':target,'changedConstructors':changed,'oldRows':392,'newRows':66,
 'unchangedFiles':protected,'textExamples':len(blocks(read(target,doc)))},ensure_ascii=False,indent=2)+'\n')
