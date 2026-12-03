"""a全体をB_PLANと比較し、A4開始版からの差も別に照合する。"""
from pathlib import Path
import hashlib,json,re,subprocess
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
BASE='d9b7f1b47408de9facacb717a011ca811650aef9'
A1='7917665f8dfb15ecde8c17570a1058f1636bacdb'
STAGE='46c0795896c46e2cfd0bd59db26f806a125b7935'
ROOT='formal/Benitoite/Release/Refinement/'
def git(*args):return subprocess.check_output(['git',*args],cwd=REPO,text=True)
def old(p):return git('show',BASE+':'+p)
def now(p):return (REPO/p).read_text()
def sha(s):return hashlib.sha256(s.encode()).hexdigest()
assert git('diff',BASE,A1,'--','formal')==''
stage_old_root=git('show',STAGE+':formal/Benitoite.lean')
assert now('formal/Benitoite.lean')==stage_old_root+'import Benitoite.Release.Refinement.Surface.ValueBindingAcceptanceExamples\n'
stage_changed=git('diff',STAGE,'--name-only','--','formal').splitlines()
assert stage_changed==['formal/Benitoite.lean']
print('B_PLANとA1開始版のformal差0。A4の既存formal差はrootの例のimportだけ')
checks={'MainTheorems.lean':['preservation','steps_preservation','progress','step_sound','initial_typing','step_target_sound','reachable_target_sound','reachable_target_sound_event'],
    'Surface/Theorems.lean':['desugar_typed'],'Surface/CheckProgramSound.lean':['checkProgram_sound']}
protected={}
for f,names in checks.items():
    p=ROOT+f;before=old(p);assert before==now(p),p;protected[p]=sha(before)
    for n in names:
        assert re.search(r'^theorem '+n+r'(?=[ ({])',before,re.M)
        print('主な言明同一: '+f+':'+n+'（ファイル全体一致）')
allowed_old={'formal/Benitoite.lean'}|{ROOT+x+'.lean' for x in [
    'BuiltinLogic','BuiltinSchema','CertificateEntails','PreparedLeafSyntax',
    'Surface/CheckClauseExamples','Surface/CheckDeclarations','Surface/CheckDeclarationsSound',
    'Surface/CheckEntrypoints','Surface/CheckInfer','Surface/CheckInferCertificates',
    'Surface/CheckInferExamples','Surface/CheckOpenDeclarations','Surface/CheckOpenInfer',
    'Surface/CheckOperationRangeExamples','Surface/CheckPredicateProjectionExamples',
    'Surface/LogExamples','SurfaceCheckedMainExamples']}
allowed_new={ROOT+x+'.lean' for x in [
    'ValueBindingRelation','ValueTermSubstitution','ValueSlotSyntax','ValueSlotSound','ValueSlotStable',
    'Surface/CheckValueBinding','Surface/ValueBindingExamples','Surface/ValueBindingInferExamples',
    'Surface/LetBindingSource','Surface/LetBindingCompletion','Surface/LetBindingSourceSound',
    'Surface/LetBindingCases','Surface/LetBindingExamples','Surface/LetBindingProgramExamples',
    'Surface/CheckOuterValues','Surface/CheckOuterValuesFree','Surface/CheckOuterValuesSound',
    'Surface/OuterValueExamples','Surface/OuterValueCases','Surface/ValueBindingAcceptanceExamples']}
rows=[line.split('\t') for line in git('diff','--name-status',BASE,'--','formal').splitlines()]
changed_old={p for status,p in rows if status=='M'}
changed_new={p for status,p in rows if status=='A'}
assert changed_old<=allowed_old,changed_old-allowed_old
assert all(s in {'M','A'} for s,_ in rows)
untracked=git('ls-files','--others','--exclude-standard','--','formal').splitlines()
assert untracked==[ROOT+'Surface/ValueBindingAcceptanceExamples.lean']
changed_new.update(untracked)
assert changed_new==allowed_new,(changed_new-allowed_new,allowed_new-changed_new)
files=git('ls-tree','-r','--name-only',BASE,'--','formal').splitlines()
print('既存formal '+str(len(files))+'ファイル中、許可した変更'+str(len(changed_old))+'件、他の差0。新規'+str(len(changed_new))+'件')
# 判断と仮定の展開先も、定理の字面だけに限定せずファイル全体で保護する。
trust=['formal/Benitoite/Release/Assumptions.lean']+[ROOT+x+'.lean' for x in [
    'MainStatements','ConstraintAssumptions','SubstitutionContracts','StandardModelApplication',
    'Surface/CheckInput','Surface/CheckFormationBase','Surface/CheckDeclarationBase','Surface/CheckTablesBase',
    'Surface/Rules','Surface/OpenSurface','Surface/Basic','Surface/Check','Surface/CheckOpen',
    'Surface/Desugar','Surface/Theorems','LinearSyntax']]
for p in trust:
    assert old(p)==now(p),p
    protected[p]=sha(now(p))
print('宣言的判断・Input.Sound・Def/ImplSupport・CheckedUnder・ProgramGuarantees・Builtins.*Assumptionsの展開先: ファイル全体一致')
# 補助の公開言明の変化も一覧へ記録する。
def headers(s):
    result={}
    for m in re.finditer(r'^theorem (\S+)',s,re.M):
        depth=0;quoted=False;escaped=False
        for i in range(m.start(),len(s)-1):
            c=s[i]
            if quoted:
                if escaped:escaped=False
                elif c=='\\':escaped=True
                elif c=='"':quoted=False
                continue
            if c=='"':quoted=True;continue
            if c in '({[':depth+=1
            elif c in ')}]':depth-=1
            if s[i:i+2]==':=' and depth==0:
                result[m[1]]=re.sub(r'\s+',' ',s[m.start():i]).strip();break
        else:raise ValueError(m[1])
    return result
changed_headers=[];same=0
for p in sorted(changed_old):
    before=headers(old(p));after=headers(now(p))
    for n,t in before.items():
        assert n in after,(p,n)
        if t==after[n]:same+=1
        else:changed_headers.append({'file':p,'name':n,'old':t,'new':after[n]})
print('変更した既存ファイルの旧公開言明: 同一'+str(same)+'、差の一覧'+str(len(changed_headers)))
for x in changed_headers:
    migrated=re.sub(r'⟨([\w.]+\.logicCertificates)⟩',r'{logic := \1}',x['old'])
    x['constructorNotationOnly']=re.sub(r'\s+','',migrated)==re.sub(r'\s+','',x['new'])
    if x['constructorNotationOnly']:x['differenceKind']='internal Certificates constructor notation'
    else:
        assert x['file']==ROOT+'Surface/CheckInferExamples.lean' and x['name'] in {'refinement_accept_reject','nested_proof_errors'},x
        canonical=lambda t:re.sub(r'\s+','',t)
        pieces=canonical(x['old']).rsplit('(.literalone)',1)
        assert len(pieces)==2
        assert '(.literal(.integer⟨2,bydecide⟩))'.join(pieces)==canonical(x['new']),x
        x['differenceKind']='last rejected literal changed from 1 to 2; other premises/conclusions unchanged'
    print('補助言明の差: '+x['file']+':'+x['name']+'; '+x['differenceKind'])
(HERE/'A4-whole-a-signatures.json').write_text(json.dumps({'planBase':BASE,'a1Base':A1,'stageBase':STAGE,
    'mainTheorems':10,'protectedFiles':protected,'baselineFormalFiles':len(files),
    'changedExistingFormalFiles':sorted(changed_old),'addedFormalFiles':sorted(changed_new),
    'unchangedAuxiliaryStatements':same,'changedAuxiliaryStatements':changed_headers},ensure_ascii=False,indent=2)+'\n')
print('a全体の言明・信頼条件の監査: OK')
