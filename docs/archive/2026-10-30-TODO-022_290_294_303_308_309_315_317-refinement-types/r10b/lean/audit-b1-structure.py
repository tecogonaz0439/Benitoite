"""B1の台帳の追加、旧名の保持、推論器の不変を指定した版どうしで照合する。"""
from pathlib import Path
import argparse,json,re,subprocess
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--base',required=True);p.add_argument('--target',required=True)
p.add_argument('--report',required=True,type=Path);a=p.parse_args()
def git(*args):return subprocess.check_output(['git',*args],cwd=REPO,text=True)
base=git('rev-parse',a.base).strip();target=a.target if a.target=='WORKTREE' else git('rev-parse',a.target).strip()
def read(rev,p):return (REPO/p).read_text() if rev=='WORKTREE' else git('show',rev+':'+p)
r='formal/Benitoite/Release/Refinement/'
def section(s,name):
    match=re.search(r'^def '+re.escape(name)+r'(?=[\s(:])',s,re.M)
    assert match,name
    following=re.search(r'\n(?=\S)',s[match.end():])
    end=match.end()+following.start() if following else len(s)
    return s[match.start():end]
def equations(s,name):return dict(re.findall(r'^  \| \.(p\d+) => (.+)$',section(s,name),re.M))
old=read(base,r+'StandardModelSignatures.lean');new=read(target,r+'StandardModelSignatures.lean')
rows={}
for name in ['Primitive.name','Primitive.provider','Primitive.signature']:
    before=equations(old,name);after=equations(new,name)
    assert len(before)==392 and len(after)==458,(name,len(before),len(after))
    assert all(after.get(k)==v for k,v in before.items()),name
    assert set(after)-set(before)=={f'p{i:03}' for i in range(393,459)}
    rows[name]=after
print('旧392行の名前・署名・provider: 全件同一。新規66行だけを追加')
ks=['Integer8','Integer16','Integer32','Integer','UnsignedInteger16','UnsignedInteger32','UnsignedInteger64','Byte','Character','Float32','Float','Decimal']
expected={f'"%{k}.{o}.refined"' for k in ks for o in ['less','lessOrEqual','greater','greaterOrEqual']}
expected|={f'"%{k}.{o}.refined"' for k in ks[:7] for o in ['add','subtract']}
expected|={f'"%{k}.negate.refined"' for k in ks[:4]}
assert {v for k,v in rows['Primitive.name'].items() if int(k[1:])>=393}==expected
assert len(set(rows['Primitive.name'].values()))==458
print('新名: 比較48、add/subtract 14、negate 4。全458名の重複0')
unchanged=['StandardModelResponse','StandardModelCompletion','StandardModelGeneral','StandardModelSubstitution',
'Surface/CheckInfer','Surface/CheckOpenInfer','Surface/CheckInferCertificates','Surface/CheckOuterValues',
'Surface/Check','Surface/CheckOpen','Surface/Rules','Surface/Basic']
for f in unchanged:assert read(base,r+f+'.lean')==read(target,r+f+'.lean'),f
print('既存δの振分け・Completionの定義・置換・演算子選択・両推論器・宣言的規則: ファイル全体一致')
for f in ['StandardArithmeticResponse','StandardOrderResponse']:
    before=read(base,r+f+'.lean');after=read(target,r+f+'.lean')
    for name in ['lookup','table']:assert section(before,name)==section(after,name),(f,name)
print('旧算術・比較providerのlookupとδのtable定義: 同一')
review=read(target,r+'Surface/CheckInferExamples.lean')
assert 'theorem explicit_certificate_nonvalue_true' in review
# 01-12のtextブロックは処理系の例検査が読むため、別に一致を記録する。
doc='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda s:re.findall(r'```text\n[\s\S]*?```',s)
assert blocks(read(base,doc))==blocks(read(target,doc))
print('01-12のtext例: 開始版の全件と同一')
a.report.write_text(json.dumps({'base':base,'target':target,'oldRows':392,'newRows':66,
'aliases':[{'row':k,'name':rows['Primitive.name'][k].strip('"'),'signature':rows['Primitive.signature'][k]}
 for k in sorted(rows['Primitive.name']) if int(k[1:])>=393],
'unchangedFiles':unchanged,'textExamples':len(blocks(read(target,doc)))},ensure_ascii=False,indent=2)+'\n')
