#!/usr/bin/env python3
"""受領したC3合成原本を索引化し、旧実原本の四欄鍵/入口との全件対応を保存する。採否は判定しない。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent
HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def read(p):
 b=p.read_bytes();return json.loads(b),hashlib.sha256(b).hexdigest()
def write(p,v):
 with p.open('x')as f:json.dump(v,f,ensure_ascii=False,indent=2);f.write('\n')
def gzread(name):
 with gzip.open(HERE/name,'rt')as f:
  for line in f:yield json.loads(line)
def locate(root,name):
 rel=Path(name);assert not rel.is_absolute()and'..'not in rel.parts
 p=root/rel;assert p.resolve()==p and p.is_file()and not p.is_symlink();return p
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--merged',type=Path,required=True);p.add_argument('--results-sha256',required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
 root=a.merged.resolve();result,sha=read(root/'results.json');assert sha==a.results_sha256 and result['head']==HEAD and result['planSha256']==PLAN
 assert not a.out.exists();a.out.mkdir();oldrows={c(x['key']):x for x in gzread('old-row-index.jsonl.gz')};oldentries={c(x['entry_key']):x for x in gzread('old-proof-entry-index.jsonl.gz')}
 rows={};entries={};inputs=set();parts=[];selected=set();counts=collections.Counter();assessments=collections.Counter()
 with (a.out/'rows.jsonl.gz').open('xb')as sink,(a.out/'proof-entries.jsonl.gz').open('xb')as esink:
  with gzip.GzipFile(filename='',fileobj=sink,mode='wb',mtime=0)as rowout,gzip.GzipFile(filename='',fileobj=esink,mode='wb',mtime=0)as entryout:
   for ref in result['parts']:
    part,digest=read(locate(root,ref['resultPath']));assert digest==ref['sha256']and part['id']==ref['id']and part['planSha256']==PLAN
    key=(ref['machine'],ref['id']);assert key not in selected;selected.add(key)
    source={'machine':ref['machine'],'part':part['id'],'part_sha256':digest,'metadata':ref['resultPath']};parts.append(dict(source,stage=part['stage']))
    if part['stage']!='surface-all':continue
    artifacts={x['path']:x for x in part['artifacts']};assert len(artifacts)==len(part['artifacts'])
    inputs.update(c(x)for x in part['keys'])
    for i,row in enumerate(part['rows']):
     assert set(row['key'])=={'group','input','kind','name'};k=c(row['key']);assert k not in rows
     item=dict(source,key=row['key'],pointer='/rows/'+str(i),**{f:row[f]for f in ('rust','lean','batch','comparison','reason','proof')},witnesses=[artifacts[x]for x in row['witnesses']]);rows[k]=item;counts[row['comparison']]+=1
     rowout.write((c(item)+'\n').encode())
    for i,run in enumerate(part['proofRuns']):
     ek={'input':[run['key']['group'],run['key']['input']],'entry':run['entry']};k=c(ek);assert k not in entries
     for stage in run['rounds']:
      for f in ('issued','queries','responses'):
       if stage[f]is not None:assert artifacts[stage[f]['path']]==stage[f]
     if run['final']is not None:assert artifacts[run['final']['path']]==run['final']
     item=dict(source,entry_key=ek,pointer='/proofRuns/'+str(i),assessment=run['assessment'],rounds=run['rounds'],final=run['final']);entries[k]=item
     assessments.update({f:run['assessment'][f]for f in ('needed','proved','used','unused','undetermined','aboveProductionLimit','comparisonLimitExceeded','rejectedCertificates')})
     entryout.write((c(item)+'\n').encode())
 shared=set(rows)&set(oldrows);changes=[];same=0
 for key in sorted(shared):
  left,right=oldrows[key],rows[key];fields=[f for f in ('rust','lean','batch','comparison','reason','proof')if left[f]!=right[f]]
  if fields:changes.append({'key':right['key'],'different_fields':fields,'old':left,'c3':right,'attribution':'pending','accepted':False})
  else:same+=1
 entrychanges=[]
 for key in sorted(set(entries)&set(oldentries)):
  left,right=oldentries[key],entries[key]
  if left['assessment']!=right['assessment']:entrychanges.append({'entry_key':right['entry_key'],'old':left,'c3':right,'attribution':'pending','accepted':False})
 write(a.out/'actual-key-correspondence.json',{'candidate':HEAD,'plan_sha256':PLAN,'results_sha256':sha,'parts':parts,'surface_inputs':len(inputs),'row_counts':dict(counts),'proof_assessment_totals':dict(assessments),'rows':{'old':len(oldrows),'c3':len(rows),'shared':len(shared),'same_judgment_fields':same,'changed_judgment_fields':changes,'old_only':[oldrows[k]for k in sorted(set(oldrows)-set(rows))],'c3_only':[rows[k]for k in sorted(set(rows)-set(oldrows))]},'proof_entries':{'old':len(oldentries),'c3':len(entries),'shared':len(set(entries)&set(oldentries)),'changed_assessments':entrychanges,'old_only':[oldentries[k]for k in sorted(set(oldentries)-set(entries))],'c3_only':[entries[k]for k in sorted(set(entries)-set(oldentries))]},'meaning_reading_complete':False,'raw_query_context_read':False,'all_differences_attributed':False,'accepted':False})
 print(c({'output':str(a.out),'parts':len(parts),'rows':len(rows),'entries':len(entries),'same_row_judgments':same,'row_changes':len(changes),'assessment_changes':len(entrychanges),'accepted':False}))
if __name__=='__main__':main()
