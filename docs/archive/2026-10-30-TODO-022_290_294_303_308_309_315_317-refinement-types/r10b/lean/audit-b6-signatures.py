"""基準版と指定版（又は作業木）の全言明・主言明・信頼条件を照合する。"""
from pathlib import Path
import argparse,hashlib,json,re,subprocess
from functools import lru_cache
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--base',required=True)
p.add_argument('--target',required=True,help='commit ID/HEAD、又はWORKTREE')
p.add_argument('--report',required=True,type=Path)
p.add_argument('--details',type=Path)
p.add_argument('--scope',choices=['stage','b'],default='stage')
a=p.parse_args()
def git(*args):return subprocess.check_output(['git',*args],cwd=REPO,text=True)
base=git('rev-parse',a.base).strip()
target=a.target if a.target=='WORKTREE' else git('rev-parse',a.target).strip()
def files(rev):
    if rev=='WORKTREE':return sorted(str(x.relative_to(REPO)) for x in (REPO/'formal').rglob('*.lean') if '.lake' not in x.parts)
    return [x for x in git('ls-tree','-r','--name-only',rev,'--','formal').splitlines() if x.endswith('.lean')]
@lru_cache(None)
def read(rev,f):return (REPO/f).read_text() if rev=='WORKTREE' else git('show',rev+':'+f)
def digest(s):return hashlib.sha256(s.encode()).hexdigest()
def headers(s):
    result={}
    for m in re.finditer(r'^[ \t]*(?:@\[[^\n]*\]\s*)?(?:(?:private|protected|noncomputable) )?(?:theorem|lemma) (?P<name>[^\s({:]+)',s,re.M):
        depth=0;quoted=False;escaped=False;block=0;line=False
        for i in range(m.end(),len(s)-1):
            c=s[i];pair=s[i:i+2]
            if line:
                if c=='\n':line=False
                continue
            if block:
                if pair=='/-':block+=1
                elif pair=='-/':block-=1
                continue
            if quoted:
                if escaped:escaped=False
                elif c=='\\':escaped=True
                elif c=='"':quoted=False
                continue
            if pair=='--':line=True;continue
            if pair=='/-':block=1;continue
            if c=='"':quoted=True;continue
            if c in '({[':depth+=1
            elif c in ')}]':depth-=1
            equation = c=='|' and depth==0 and not s[s.rfind('\n',0,i)+1:i].strip()
            if (pair==':=' and depth==0) or equation:
                result.setdefault(m['name'],[]).append(re.sub(r'\s+',' ',s[m.start():i]).strip());break
        else:raise ValueError(m['name'])
    return result
root='formal/Benitoite/Release/Refinement/'
protected=['formal/Benitoite/Release/Assumptions.lean']+[root+f+'.lean' for f in [
'MainTheorems','MainStatements','ConstraintAssumptions','SubstitutionContracts','StandardModelApplication',
'Surface/Theorems','Surface/CheckProgramSound',
'Surface/CheckInput','Surface/CheckFormationBase','Surface/CheckDeclarationBase','Surface/CheckTablesBase',
'Surface/Check','Surface/Rules','Surface/OpenSurface','Surface/Basic','Surface/Desugar','LinearSyntax','BuiltinResponse','Typing']]
if a.scope == 'b':
    protected=[f for f in protected if f not in [root+'Surface/'+n+'.lean' for n in ['Rules','OpenSurface','Basic']]]
protected += [root+f+'.lean' for f in ['ExternalResponse','Surface/CheckTablesBase']]
protected=list(dict.fromkeys(protected))
protected_hash={}
for f in protected:
    before=read(base,f);after=read(target,f);assert before==after,f
    protected_hash[f]=digest(after)
print('主な10言明・信頼条件・核・脱糖: 保護したファイル全体一致')
oldfiles=set(files(base));newfiles=set(files(target));assert oldfiles<=newfiles,oldfiles-newfiles
changed=[];added=[];same=0;private=0
for f in sorted(oldfiles):
    before=headers(read(base,f));after=headers(read(target,f))
    for name,items in before.items():
        assert name in after,(f,name)
        assert len(items)<=len(after[name]),(f,name)
        for i,h in enumerate(items):
            if h==after[name][i]:same+=1
            else:changed.append({'file':f,'name':name,'occurrence':i,'old':h,'new':after[name][i]})
            private+=bool(re.search(r'\bprivate (?:theorem|lemma)\b',h))
    for name,items in after.items():
        for h in items[len(before.get(name,[])):]:added.append({'file':f,'name':name,'statement':h})
for f in sorted(newfiles-oldfiles):
    for name,items in headers(read(target,f)).items():
        for h in items:added.append({'file':f,'name':name,'statement':h})
if a.scope == 'stage': assert not changed,changed
else:
    assert {(x['file'],x['name']) for x in changed} <= {(root+'Surface/OpenSurfaceCallExpr.lean',n) for n in ['binary_core','neg_core']},changed
print(f'全既存言明（privateを含む）: 同一{same}件、うちprivate {private}件、差{len(changed)}件。追加{len(added)}件')
new_axioms=[];holes=[]
for f in sorted(newfiles):
    s=read(target,f)
    if re.search(r'\b(?:sorry|admit)\b',re.sub(r'/\-[\s\S]*?\-/|--[^\n]*','',s)):
        holes.append(f)
    old=read(base,f) if f in oldfiles else ''
    ax=lambda x:re.findall(r'^\s*(?:private )?axiom\s+[^\n]+',x,re.M)
    for x in ax(s):
        if x not in ax(old):new_axioms.append({'file':f,'axiom':x})
assert not holes,holes
assert not new_axioms,new_axioms
print('sorry・admit 0、新しいaxiom 0')
from audit_definitions import compare_definitions
definitions = compare_definitions(oldfiles,newfiles,lambda f:read(base,f),lambda f:read(target,f))
expected_definitions={(root+'Surface/OperatorInferenceExamples.lean','opened')}
if a.scope == 'stage':
    assert not definitions['changed'] and not definitions['added'],definitions
else:
    expected_bodies={
        ('StandardModelOperatorRows','Primitive.operator'),
        *[('StandardModelSignatures',n) for n in ['Primitive.name','Primitive.provider','Primitive.signature','primitiveTree','Primitive']],
        ('StandardOrderResponse','<command>'),
        *[('Surface/CheckInfer',n) for n in ['inferBlock','inferBlockExpected','inferExpr','inferExprFuel']],
        ('Surface/CheckInferCertificates','Certificates'),
        ('Surface/CheckNoRangeClauses','checkExprAt'),('Surface/CheckOpen','checkExprAt'),
        ('Surface/CheckOpenInfer','inferBlockExpected'),('Surface/CheckOpenInfer','inferExprFuel'),
        ('Surface/OpenSurface','HasTypeQ'),('Surface/Rules','HasTypeQ')}
    assert {(x['file'][len(root):-5],x['name']) for x in definitions['changed']} <= expected_bodies,definitions['changed']
print('定義本体: 変更'+str(len(definitions['changed']))+'件、追加'+str(len(definitions['added']))+'件、削除'+str(len(definitions['removed']))+'件')
assert not definitions['removed'],definitions['removed']
result={'base':base,'target':target,'mainTheorems':10,'protectedFiles':protected_hash,
'unchangedStatements':same,'privateStatements':private,'changedStatements':changed,'addedStatements':added,
'holes':holes,'newAxioms':new_axioms,'definitions':definitions}
result['scope']=a.scope
if a.details:
    raw=json.dumps(result,ensure_ascii=False,indent=2)+'\n'
    a.details.write_text(raw)
    result['details']={'name':a.details.name,'size':len(raw.encode()),'sha256':digest(raw)}
    result['addedStatements']=[{k:v for k,v in row.items() if k!='statement'} | {'statement_sha256':digest(row['statement'])} for row in added]
    result['definitions']={key:([{k:v for k,v in row.items() if k not in ['body','diff']} for row in val] if isinstance(val,list) else val) for key,val in definitions.items()}
a.report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
