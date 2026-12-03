"""aの全体、写し、申し送り、監査対象の網羅を照合する。"""
from pathlib import Path
import re,json,subprocess,hashlib
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
BASE='d9b7f1b47408de9facacb717a011ca811650aef9'
STAGE='46c0795896c46e2cfd0bd59db26f806a125b7935'
ROOT='formal/Benitoite/Release/Refinement/'
def git(*args):return subprocess.check_output(['git',*args],cwd=REPO,text=True)
def old(p):return git('show',BASE+':'+p)
def now(p):return (REPO/p).read_text()
# 旧十四構成子と旧十四種類の分岐を保つ。
p=ROOT+'PreparedLeafSyntax.lean'
a=now(p).split('inductive BuiltinLemma where')[1].split('deriving')[0]
a=re.sub(r'^  \| value(?:BindingRefl|SlotTransfer)[^\n]*\n','',a,flags=re.M)
assert a==old(p).split('inductive BuiltinLemma where')[1].split('deriving')[0]
p=ROOT+'BuiltinLogic.lean'
raw=lambda s:s.split('def PreparedLeaf.checkRaw')[1].split('theorem PreparedLeaf.raw_sound_at')[0]
a=re.sub(r'^  \| \.valueSlotTransfer[^\n]*\n[\s\S]*?(?=^  \| _ =>)','',raw(now(p)),flags=re.M)
assert a==raw(old(p))
p=ROOT+'BuiltinSchema.lean'
candidates=lambda s:s.split('def candidates')[1].split('end BuiltinSchema')[0]
a=re.sub(r'^  \| \.valueBindingRefl[^\n]*\n','',candidates(now(p)),flags=re.M)
assert a==candidates(old(p))
print('旧14種類の構成子・raw検査・有限の候補: 同一。内部生成用の2種類だけを追加')
new=git('diff',BASE,'--name-only','--diff-filter=A','--','formal').splitlines()+git('ls-files','--others','--exclude-standard','--','formal').splitlines()
prints=set(re.findall(r'^#print axioms (\S+)',now(str(HERE.relative_to(REPO)/'A4-axioms.lean')),re.M))
public=[]
for p in new:
    s=now(p);nss=list(re.finditer(r'^namespace (Benitoite\S+)',s,re.M))
    for m in re.finditer(r'^(?:  )?(?:@\[[^\n]*\]\s*)?(?P<private>private )?(?:def|theorem|abbrev|structure|inductive|instance) (?P<name>[^\s({:]+)',s,re.M):
        if m['private']:continue
        ns=next((n[1] for n in reversed(nss) if n.start()<m.start()),None)
        if ns:public.append(ns+'.'+m['name'])
    module=p[len('formal/'):-5].replace('/','.')
    assert 'import '+module in now('formal/Benitoite.lean'),p
assert not set(public)-prints,set(public)-prints
lmr=(HERE/'../../r10a/lmr-codex/axioms.lean').resolve().read_text()
common=set(re.findall(r'^#print axioms (\S+)',lmr,re.M))
assert common<=prints
print('新規20モジュールのroot到達、公開定義・言明'+str(len(public))+'件の監査対象化、LMR共通689件の欠落0')
# 新しい例は実入口と全プログラムの受理を通り、実装への試験用の変更はしない。
p=ROOT+'Surface/ValueBindingAcceptanceExamples.lean';s=now(p)
assert 'Check.checkExpr input' in s and 'CheckOpen.checkBlockAt input' in s and 'CheckAccept.checkProgramAccepted' in s
assert s.count('theorem ')==2 and 'native_decide' not in s
assert git('diff',STAGE,'--name-only','--','formal').splitlines()==['formal/Benitoite.lean']
print('A4の例: 二つの定理、両実入口とcheckProgramAccepted。本体の既存formalの差0')
# 例のtextブロックを変更していないため、Rustの例検査を増やさない。
p='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda s:re.findall(r'```text\n[\s\S]*?```',s)
assert blocks(old(p))==blocks(now(p))
assert blocks(git('show',STAGE+':'+p))==blocks(now(p))
print('01-12の既存text例: B_PLAN・A4開始版の24件と同一')
for p in [p,'docs/design/07-quality/07-04-formal-semantics.md']:
    section=now(p)
    # aに対応する段落へ、作業段や後のR50の予定を混ぜない。
    if '01-spec' in p:section=section.split('#### 値の束縛の観測関係と値の項置換')[1].split('#### 有限の案内と独立検査')[0]
    else:section=section.split('【決定】値の束縛の観測関係')[1].split('【決定】篩を持つコアの構成子の腕')[0]
    assert not re.search(r'R50|A[1234]|予定|予定する',section),p
print('01-12・07-04のaの写し: 作業段・R50の予定文0')
print('構造と写しの監査: OK')
