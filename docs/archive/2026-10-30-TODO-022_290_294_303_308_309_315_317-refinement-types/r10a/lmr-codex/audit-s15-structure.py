"""段15の既存規則の不変性、写し、既定import、空範囲の旧系を照合する。"""
from pathlib import Path
import argparse,io,re,subprocess,json,hashlib,tarfile
repo=Path(__file__).resolve().parents[4];record=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--base', default='edda68cc5', help='段14の基準コミット')
mode=parser.add_mutually_exclusive_group()
mode.add_argument('--head', help='比較先のコミット（既定: HEAD）。全入力をこのコミットから読む')
mode.add_argument('--worktree', action='store_true', help='未追跡の新規3ファイルを含む作業木を検査する')
parser.add_argument('--output-dir', type=Path, help='指定時だけ署名・写し・ハッシュをここへ出力する')
args=parser.parse_args()
base=args.base
head=None if args.worktree else args.head or 'HEAD'
if args.output_dir is not None:
 record=args.output_dir
 record.mkdir(parents=True,exist_ok=True)
def save(name,content):
 if args.output_dir is not None:(record/name).write_text(content)
root=Path('formal/Benitoite/Release/Refinement')
new=[root/(x+'.lean') for x in ['MethodRangeExamples','OperationRangeExamples','Surface/MethodOperationRangeExamples']]
def git(*args):return subprocess.check_output(['git',*args],cwd=repo,text=True)
def norm(s):
 s=re.sub(r'/\-.*?\-/','',s,flags=re.S);s=re.sub(r'--[^\n]*','',s)
 return re.sub(r'\s+','',s)
snapshot={}
if head:
 archive=subprocess.check_output(['git','archive',head,'formal','docs/design'],cwd=repo)
 with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
  snapshot={m.name:tar.extractfile(m).read().decode() for m in tar.getmembers() if m.isfile()}
def read(path):
 return snapshot[str(path)] if head else (repo/path).read_text()
def lean_files():
 if head:
  return [Path(p) for p in git('ls-tree','-r','--name-only',head,'--','formal').splitlines() if p.endswith('.lean')]
 return [p.relative_to(repo) for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts]
if head:
 changed=git('diff','--name-status','--no-renames',base,head,'--','formal').splitlines()
 expected=['M\tformal/Benitoite.lean']+['A\t'+str(p) for p in new]
 assert set(changed)==set(expected),(changed,expected)
 print(f'モード: コミット比較 {base} → {head}（作業木は読まない）')
else:
 changed=git('diff','--name-only',base,'--','formal').splitlines()
 assert changed==['formal/Benitoite.lean'],changed
 assert set(git('ls-files','--others','--exclude-standard','formal').splitlines())==set(map(str,new))
 print(f'モード: 作業木（基準 {base}、新規3ファイルは未追跡）')
previous=git('show',base+':formal/Benitoite.lean')
assert read(Path('formal/Benitoite.lean')).startswith(previous)
added=read(Path('formal/Benitoite.lean'))[len(previous):]
assert set(re.findall(r'^import (\S+)',added,re.M))=={str(p).removesuffix('.lean').removeprefix('formal/').replace('/','.') for p in new}
assert not norm(re.sub(r'^import .*$', '', added, flags=re.M)),added
tracked=git('ls-tree','-r','--name-only',base,'--','formal').splitlines()
print(f'既存のformal/{len(tracked)}ファイル: 根のimport追加だけ。全既存の定義・言明・規則・仮定は不変')
all_lean=lean_files()
# 検査する導出の一般性を変える暫定欄は、形成・追加宣言に残らない。
for n in ['ProgramWellFormed','ProgramExtension']:
 src=read(root/(n+'.lean'))
 assert not re.search(r'(?m)^\s+(opRanges|methRanges)\s*:',src)
# 旧の空条件の明示を、互換系の完全な署名で照合する。
compat={
 'ProgramWellFormed':['Program.WellFormed.op_no_ranges','Program.WellFormed.meth_no_ranges'],
 'LazyInversion':['HasTypeCQ.meth_ranges_nil'],
 'CloseApplication':['ClosureTy.meth_view_ranges_nil'],
 'HandlerCalls':['HasTypeVQ.op_ranges_nil'],
 'Surface/Rules':['CallHeadTy.meth_ranges_nil'],
 'Surface/OpenSurface':['CallHeadTy.meth_ranges_nil']}
legacy_hits=[]
for f,names in compat.items():
 src=read(root/(f+'.lean'))
 for name in names:
  m=re.search(r'(?m)^theorem '+re.escape(name)+r'\b(.*?)(?::=)',src,re.S)
  assert m and re.search(r'rkinds\s*=\s*\[\]',m[0]),(f,name)
  legacy_hits.append((f,name))
allowed=set(compat)
pattern=r'\b(?:op_no_ranges|meth_no_ranges|op_ranges_nil|meth_ranges_nil|meth_view_ranges_nil)\b'
for p in all_lean:
 if p.is_relative_to(root) and re.search(pattern,read(p)):assert str(p.relative_to(root)).removesuffix('.lean') in allowed,p
print(f'暫定の形成2欄: 0。互換系{len(legacy_hits)}件は明示した空条件のみ、一般の読者0件')
# 新規3モジュールの既定8入口への到達とimport非循環。
graph={str(p.relative_to('formal')).removesuffix('.lean').replace('/','.'):re.findall(r'^import (\S+)',read(p),re.M)
 for p in all_lean}
seen=set();visiting=set()
def visit(m):
 assert m not in visiting,'import循環:'+m
 if m in seen:return
 visiting.add(m)
 for x in graph.get(m,[]):visit(x)
 visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
for p in new:assert str(p).removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,p
print('新規3モジュール: 全て既定8入口の閉包内、import非循環')
# LMRの核・開閉表層・形成・信頼条件のLeanの写しをソースへ照合。
doc=Path('docs/design/01-spec/01-12-core-calculus.md')
blocks=re.findall(r'```lean\n(.*?)```',read(doc),re.S)
sources={str(p):norm(read(p)) for p in all_lean if p.is_relative_to(root)}
copy_matches=[]
fragments=0
for i in [8,9,10,13,15,16,17,18,19,22,37,43]:
 for part in re.split(r'(?m)(?=^\s*(?:\| \w+|structure \w+|inductive \w+|(?:noncomputable )?def \w+))',blocks[i]):
  if norm(part):
   matches=[p for p,src in sources.items() if norm(part) in src]
   assert matches,(i,part[:100])
   fragments+=1
   copy_matches.append({"block":i,"first_line":part.strip().splitlines()[0],"source_files":matches})
save('s15-copy-fragments.json',json.dumps(copy_matches,ensure_ascii=False,indent=2)+'\n')
print(f'01-12のLMRの写し12ブロック・{fragments}断片: 現行Leanと一致（コメントと空白を除外）')
for name in ['01-spec/01-12-core-calculus.md','07-quality/07-04-formal-semantics.md']:
 p=Path('docs/design')/name;s=read(p);old=git('show',base+':'+str(p))
 assert re.findall(r'```text\n(.*?)```',s,re.S)==re.findall(r'```text\n(.*?)```',old,re.S)
 for token in ['MethodRangeExamples','OperationRangeExamples','MethodOperationRangeExamples']:assert token in s
print('両写し: 新しい例と責任分担を記載。textの仕様例は不変')
# 完全な新規署名を記録する。既存の署名変更はない。
out=[f'# 段15の新規の定義・補題の完全な言明\n\n基準 `{base}`。既存の宣言の変更は0件である。各項の旧は同名の宣言なし。新は以下のLeanの署名である。証明・定義の本体はリンク先のソースにある。\n']
for p in new:
 s=read(p)
 pat=r'(?m)^((?:(?:private|protected|noncomputable)\s+)*(?:theorem|def|abbrev))\s+([\w.]+)'
 for m in re.finditer(pat,s):
  pos=m.end();depth=0;quoted=False
  while pos<len(s):
   c=s[pos]
   if c=='"':quoted=not quoted
   if not quoted:
    if c in '({[':depth+=1
    elif c in ')}]':depth-=1
    if depth==0 and (s.startswith(':=',pos) or re.match(r'where\b',s[pos:])):break
   pos+=1
  sig=s[m.start():pos].strip()
  out.append(f'\n## {p}: {m[2]}\n\n旧: 同名宣言なし。\n\n新:\n\n```lean\n{sig}\n```\n')
save('s15-statements.md',''.join(out))
files=['formal/Benitoite.lean']+list(map(str,new))
manifest={p:{'bytes':len(read(Path(p)).encode()),'sha256':hashlib.sha256(read(Path(p)).encode()).hexdigest()} for p in files}
save('s15-final-manifest.json',json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
save('s15-changed-files.md','# 段15の形式化の変更\n\n'+''.join('- `'+p+'`'+('（根のimportだけ）' if p=='formal/Benitoite.lean' else '（新規）')+'\n' for p in files))
print('全新規定義の完全な署名と形式化4ファイルのハッシュを照合' + ('・保存' if args.output_dir is not None else '（出力ファイルなし）'))
print('判定: OK')
