#!/usr/bin/env python3
"""351位置差を両commitのGit原バイトへ結合し、全文の変更と先頭コメントの長さ差を読む。"""
import collections,difflib,hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
ROOT=R/'c3-formal-intake/observed/diagnostic-sources-01'
def sha(b):return hashlib.sha256(b).hexdigest()
def text(b):
 try:return b.decode('utf-8')
 except UnicodeDecodeError:return None
def iscomment(line):return line.removeprefix(b'\xef\xbb\xbf').lstrip().startswith(b'//')
def preamble(b):
 pos=0
 for line in b.splitlines(keepends=True):
  z=line.removeprefix(b'\xef\xbb\xbf')
  if z.strip()and not iscomment(line)and not z.startswith(b'#!'):break
  pos+=len(line)
 return b[:pos],b[pos:]
def ends(b):return {'bom':b.startswith(b'\xef\xbb\xbf'),'crlf':b.count(b'\r\n'),'bare_cr':b.count(b'\r')-b.count(b'\r\n'),'bare_lf':b.count(b'\n')-b.count(b'\r\n'),'final_bytes_hex':b[-2:].hex(),'has_final_line_break':b.endswith((b'\n',b'\r'))}
def main():
 request=load(HERE/'diagnostic-source-01.request.json');receipt=load(ROOT/'receipt.json');assert sha((HERE/'diagnostic-source-01.request.json').read_bytes())==receipt['requestSha256']
 assert receipt['commits']==request['commits']and receipt['rows']==351 and receipt['references']==702
 refs={(x['side'],x['path']):x for x in receipt['files']};assert len(refs)==702
 assert {x.name for x in(ROOT/'objects').iterdir()}=={x['sha256']for x in refs.values()}
 full={};checked=set()
 for key,ref in refs.items():
  b=(ROOT/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256']
  assert hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()==ref['blob'];full[key]=b;checked.add(ref['blob'])
 assert len(checked)==receipt['distinctBlobs']==696
 rows=[];causes=collections.Counter();comments=collections.Counter();invalid=[];empty_spans=0
 for wanted in request['rows']:
  path=wanted['git_path'];a=full['old',path];b=full['c3',path];la=wanted['old_location'];lb=wanted['c3_location'];aa=a[la['start']:la['end']];bb=b[lb['start']:lb['end']]
  assert 0<=la['start']<=la['end']<=len(a)and 0<=lb['start']<=lb['end']<=len(b)and aa==bb
  pa,bodya=preamble(a);pb,bodyb=preamble(b)
  if la['start']<len(pa)or lb['start']<len(pb):
   assert path=='crates/benitoite/testdata/lexical/bom_at_start.bnt'and wanted['code']=='E0107'and aa==bb==b'\r'
  assert la['start']-len(pa)==lb['start']-len(pb)and la['end']-len(pa)==lb['end']-len(pb)
  comment_changes=[]
  for op,i,k,l,m in difflib.SequenceMatcher(None,pa.splitlines(keepends=True),pb.splitlines(keepends=True),autojunk=False).get_opcodes():
   if op=='equal':continue
   old=pa.splitlines(keepends=True)[i:k];new=pb.splitlines(keepends=True)[l:m];assert old and new and all(iscomment(z)for z in old+new)
   x=b''.join(old);y=b''.join(new);assert text(x)is not None and text(y)is not None;comments[(text(x),text(y))]+=1
   comment_changes.append({'old_lines':[i+1,k],'c3_lines':[l+1,m],'old':text(x),'c3':text(y),'byte_delta':len(y)-len(x)})
  assert sum(x['byte_delta']for x in comment_changes)==len(pb)-len(pa)==lb['start']-la['start']
  version=None
  if bodya==bodyb:cause='leading_design_heading_comments_only'
  else:
   assert path=='crates/benitoite/testdata/packages/header-overlap/main.bnt'
   assert bodya.replace(b'language "0.0.13"',b'language "0.0.14"',1)==bodyb
   version={'old':'language "0.0.13"','c3':'language "0.0.14"','same_byte_length':True,'diagnostic_lexeme':'language','effect_on_diagnostic_offset':0};cause='leading_design_heading_comments_and_language_version'
  causes[cause]+=1;ea,eb=ends(a),ends(b);assert {k:v for k,v in ea.items()if k!='final_bytes_hex'}=={k:v for k,v in eb.items()if k!='final_bytes_hex'}
  for side,raw in [('old',a),('c3',b)]:
   if text(raw)is None:
    try:raw.decode('utf-8')
    except UnicodeDecodeError as err:invalid.append({'side':side,'path':path,'invalid_start':err.start,'invalid_end':err.end,'invalid_hex':raw[err.start:err.end].hex()})
  if not aa:empty_spans+=1
  rows.append({'key':wanted['key'],'git_path':path,'code':wanted['code'],'old_source':refs['old',path],'c3_source':refs['c3',path],'old_location':la,'c3_location':lb,'selected_bytes_hex':aa.hex(),'selected_text':text(aa),'selected_bytes_exactly_equal':True,'old_full_source':text(a),'c3_full_source':text(b),'invalid_utf8_full_bytes_hex':{'old':a.hex(),'c3':b.hex()}if text(a)is None else None,'cause':cause,'preamble_bytes':{'old':len(pa),'c3':len(pb)},'offset_delta':lb['start']-la['start'],'old_c3_preamble_end_relative_span_equal':True,'located_role':'trailing bare CR after translated comment'if path.endswith('/lexical/bom_at_start.bnt')else'diagnostic lexeme or bytes in unchanged body','body_exactly_equal':bodya==bodyb,'version_change':version,'comment_changes':comment_changes,'line_endings_and_bom_preserved':True,'old_line_ending_facts':ea,'c3_line_ending_facts':eb,'attribution':'同じ診断対象バイトへ、先頭の見出しコメントのUTF-8バイト長の差だけ位置が移動した。header-overlapだけ同長の言語版更新も記録。','position_difference_explained':True,'designer_acceptance':False})
 assert len(rows)==351 and causes==collections.Counter({'leading_design_heading_comments_only':350,'leading_design_heading_comments_and_language_version':1})
 assert len(invalid)==2 and all(x['invalid_hex']=='ff'for x in invalid)
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','source_commits':request['commits'],'request_sha256':receipt['requestSha256'],'receipt_sha256':sha((ROOT/'receipt.json').read_bytes()),'all_702_references_rehashed':True,'distinct_git_blobs_sha1_verified':len(checked),'cause_counts':dict(causes),'empty_selected_spans':empty_spans,'non_utf8_sources':invalid,'unique_comment_changes':[{'old':k[0],'c3':k[1],'count':n}for k,n in sorted(comments.items())],'rows':rows,'all_351_position_differences_explained':True,'fixed_expected_comparison':'close-structure-readback.jsonの各旧新固定expectedとの全件一致を別途保存。','scope':'原入力全文と診断位置の差への帰属。比較器/固定期待/製品の変更なし。全形式化差・設計者受入は別。','all_formal_differences_attributed':False,'designer_acceptance':False}
 p=HERE/'diagnostic-source-readback.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({'file':p.name,'bytes':p.stat().st_size,'sha256':sha(p.read_bytes()),'rows':351,'cause_counts':dict(causes),'unique_comment_changes':len(comments),'non_utf8':invalid},ensure_ascii=False))
def load(p):return json.loads(p.read_bytes())
if __name__=='__main__':main()
