"""A3の構造と、変更しない既存契約を開始版に照合する。"""
from pathlib import Path
import re
import subprocess
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
BASE='f6708d194482150cb9ce4ead6659d793a9f5e106'
ROOT='formal/Benitoite/Release/Refinement/'
def old(p): return subprocess.check_output(['git','show',BASE+':'+p],cwd=REPO,text=True)
def now(p): return (REPO/p).read_text()
def headers(s):
    return {m[1]:re.sub(r'\s+',' ',m[0].split(':=')[0]).strip()
        for m in re.finditer(r'^theorem (\S+)[\s\S]*?:=',s,re.M)}
for f in ['BuiltinLogic.lean','CertificateEntails.lean','Surface/CheckInfer.lean','Surface/CheckOpenInfer.lean']:
    p=ROOT+f; before=headers(old(p)); after=headers(now(p))
    assert all(after.get(n)==h for n,h in before.items()),f
    print(f+': 旧公開定理の言明 '+str(len(before))+'件同一')
p=ROOT+'PreparedLeafSyntax.lean'
b=old(p).split('inductive BuiltinLemma where')[1].split('deriving')[0]
a=now(p).split('inductive BuiltinLemma where')[1].split('deriving')[0]
a=re.sub(r'^  \| valueSlotTransfer[^\n]*\n','',a,flags=re.M)
assert a==b
print('BuiltinLemma: 旧15構成子の形と順序は同一、新規は末尾のvalueSlotTransferだけ')
p=ROOT+'BuiltinLogic.lean'
def raw(s): return s.split('def PreparedLeaf.checkRaw')[1].split('theorem PreparedLeaf.raw_sound_at')[0]
a=re.sub(r'^  \| \.valueSlotTransfer[^\n]*\n[\s\S]*?(?=^  \| _ =>)', '', raw(now(p)),flags=re.M)
assert a==raw(old(p))
print('PreparedLeaf.checkRaw: 旧15種類の検査分岐は同一')
for f in ['Surface/CheckInfer.lean','Surface/CheckOpenInfer.lean']:
    p=ROOT+f;a=now(p);b=old(p)
    assert a.count(':= closeCallResult q certs')==6
    for start,end in [('      | .binary op t lhs rhs =>','      | .not e =>'),
                      ('  def inferFixedFuel','  def inferValTysFuel')]:
        if end not in a or end not in b: continue
        assert a.split(start)[1].split(end)[0]==b.split(start)[1].split(end)[0],(f,start)
    for line in b.splitlines():
        if 'with exprAs := some' in line and ('E_Call' in line or 'E_Pipe' in line or 'pure {node result ef rule' in line):
            assert line.split(' with exprAs := ')[1] in a
    print(f+': 六呼び出し経路、演算子とexprAsの契約の保存を確認')
p=ROOT+'Surface/CheckOuterValues.lean';a=now(p)
assert 'def retainableLayer' in a and 'slots.all (fun slot => slot.retainable p)' in a
assert 'def replaceLayer' in a and 'predBind (simultaneousImage slots) p' in a
assert 'slot.index == i' in a and 'i+1' in a and 'j+n+1' in a
assert 'if retainableLayer slots p then' in a and 'else (b, .trans (.forget a p) inner)' in a
assert 'logicCertificates' not in a
for f in ['ValueSlotSyntax.lean','ValueSlotSound.lean','ValueSlotStable.lean',
          'Surface/CheckOuterValues.lean','Surface/CheckOuterValuesFree.lean','Surface/CheckOuterValuesSound.lean',
          'Surface/OuterValueExamples.lean','Surface/OuterValueCases.lean']:
    t=now(ROOT+f)
    assert not re.search(r'\b(sorry|admit|axiom)\b',t),f
    assert 'import Benitoite.Release.Refinement.'+f[:-5].replace('/','.') in now('formal/Benitoite.lean'),f
print('新規8モジュール: rootから到達、穴・公理宣言0')
for p in ['docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md']:
    if '01-spec' in p:
        blocks=lambda s: re.findall(r'```text\n[\s\S]*?```',s)
        assert blocks(old(p))==blocks(now(p))
        print('01-12: 既存text例 '+str(len(blocks(now(p))))+'件同一')
    assert 'valueSlotTransfer' in now(p) or 'ValueSlotSyntax' in now(p)
print('構造監査: OK; 基準='+BASE)
