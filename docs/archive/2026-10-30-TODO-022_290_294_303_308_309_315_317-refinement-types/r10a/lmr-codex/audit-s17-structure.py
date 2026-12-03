"""段17の追加範囲、既存定義の不変性、監査入力の保持を照合する。"""
from pathlib import Path
import hashlib, json, re, subprocess
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='8b187486f'
path=Path('formal/Benitoite/Release/Refinement/OperationRangeExamples.lean')
def git(*args):return subprocess.check_output(['git',*args],cwd=repo,text=True)
old=git('show',base+':'+str(path))
source=(repo/path).read_text()
tail='\n\nend\nend Benitoite.Release.Refinement.OperationRangeExamples\n'
assert old.endswith(tail)
assert source.startswith(old[:-len(tail)]) and source.endswith(tail)
added=source[len(old)-len(tail):-len(tail)]
assert added.count('namespace Execution\n')==1 and added.endswith('end Execution\n')
assert git('diff','--name-only',base,'--','formal').splitlines()==[str(path)]
assert not git('ls-files','--others','--exclude-standard','formal').splitlines()
assert not re.search(r'(?m)^\s*(?:axiom|structure|inductive)\b',added)
print('formal差分: OperationRangeExamplesのExecution名前空間の追記だけ。既存定義・言明・規則・信頼条件は全て同一')
public=re.findall(r'^theorem (\w+)',added,re.M)
assert len(public)==15,public
axioms=(record/'axioms.lean').read_text()
previous=git('show',base+':'+str((record/'axioms.lean').relative_to(repo)))
assert axioms.startswith(previous)
expected=['Benitoite.Release.Refinement.OperationRangeExamples.Execution.'+n for n in public]
assert re.findall(r'^#print axioms (\S+)',axioms[len(previous):],re.M)==expected
assert len(re.findall(r'^#print axioms ',previous,re.M))==664
print('共通監査入力: 旧664件をそのまま保持、新規公開定理15件を追加（計679件）')
doc=Path('docs/design/07-quality/07-04-formal-semantics.md')
a='現行の表層の規則は空列・束縛数0に固定され、閉じた・開いたcheckerも非空の場合を拒否する。'
b='表層の規則と Lean の閉じた・開いた検査器は、非空の範囲実引数と範囲を束縛する節を扱う。'
assert (repo/doc).read_text()==git('show',base+':'+str(doc)).replace(a,b)
print('07-04: 所見1の一文だけを修正。交換形式とRust未接続の境界を保持')
# 旧の言明は全て上のバイト比較で維持する。追加した署名は括弧の深さで取り出す。
statements=['# 段17の追加宣言の言明\n\n基準 `8b187486f`。旧は全て同名宣言なし。既存宣言はバイト単位で不変である。\n']
pat=r'(?m)^((?:(?:private|protected|noncomputable)\s+)*(?:theorem|def|abbrev))\s+([\w.]+)'
for m in re.finditer(pat,added):
 pos=m.end();depth=0;quoted=False
 while pos<len(added):
  c=added[pos]
  if c=='"':quoted=not quoted
  if not quoted:
   if c in '({[':depth+=1
   elif c in ')}]':depth-=1
   if depth==0 and (added.startswith(':=',pos) or re.match(r'where\b',added[pos:])):break
  pos+=1
 statements.append('\n## Execution.'+m[2]+'\n\n```lean\n'+added[m.start():pos].strip()+'\n```\n')
(record/'s17-statements.md').write_text(''.join(statements))
manifest={str(path):{'bytes':(repo/path).stat().st_size,'sha256':hashlib.sha256((repo/path).read_bytes()).hexdigest()}}
(record/'s17-formal-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('追加宣言の完全な署名と形式化の最終ハッシュを保存')
print('判定: OK')
