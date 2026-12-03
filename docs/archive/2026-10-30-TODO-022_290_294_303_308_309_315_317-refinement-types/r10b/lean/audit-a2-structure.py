"""A2の指定位置・読出側・既存の公開言明の差を監査する。"""
from pathlib import Path
import re
import subprocess
HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
BASE = '0127cd868a9cf35daa38374a63b9aec9523bfcdb'
ROOT = REPO / 'formal/Benitoite/Release/Refinement/Surface'
for name in ['CheckInfer', 'CheckOpenInfer']:
    s = (ROOT / (name + '.lean')).read_text()
    assert s.count('inferExprsFuel fuel .ordinary') == 4, name
    assert s.count('inferExprsFuel fuel .related') == 8, name
    assert 'let sl := (bindValue .related' in s
    assert 'u :: ss.terms' in s and 'none :: ss.terms' in s
    assert 'let (se,u) := bindValue mode' in s
    assert 'certs.bindingMode == .ordinary' in s
    assert 'inferBlockExpected_legacy' in s
    print(name + ': ordinary4箇所、related8箇所とpipe左辺、元の項と型の同時生成')
s = (ROOT / 'CheckValueBinding.lean').read_text()
assert 'let cs := match a.core with | .data d _ => D.dataConstructors d | _ => []' in s
assert 'bindingValueGuide_isSome' in s and 'bindingValue_type' in s and 'preferChecked_legacy' in s
print('dataの列: 所有元の全件・宣言順。型と案内の成功分岐・一致の補題あり')
changed = subprocess.check_output(['git','diff',BASE,'--name-only','--','formal'],cwd=REPO,text=True).splitlines()
count = 0
for p in changed:
    before = subprocess.check_output(['git','show',BASE+':'+p],cwd=REPO,text=True)
    after = (REPO / p).read_text()
    # Certificatesに内部欄を加えたため、旧い一欄の構築記法だけを正規化する。
    before = re.sub(r'⟨([A-Za-z_][A-Za-z_0-9.]*\.logicCertificates)⟩',r'{logic := \1}',before)
    pattern = r'^theorem\s+(\w+)([\s\S]*?):='
    old = dict(re.findall(pattern,before,re.M)); new = dict(re.findall(pattern,after,re.M))
    for name, statement in old.items():
        assert new.get(name) == statement, (p,name)
        count += 1
print(f'変更ファイルの既存公開theorem: {count}言明の前提・結論を保持（構築記法だけ正規化）')
print('判定: OK')
