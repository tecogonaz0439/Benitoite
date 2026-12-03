#!/usr/bin/env python3
"""元partから作成した全入口索引で、件数差の入口と原照会参照を独立に列挙する。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent

def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def read(path):
 out={}
 with gzip.open(path,'rt')as f:
  for line in f:
   row=json.loads(line);key=canonical(row['entry_key']);assert key not in out;out[key]=row
 return out

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--out',type=Path,required=True);a=p.parse_args();assert not a.out.exists()
 old=read(HERE/'old-proof-entry-index.jsonl.gz');new=read(HERE/'actual-c3-index/proof-entries.jsonl.gz');assert len(old)==53252 and len(new)==53399
 common=set(old)&set(new);assert len(common)==53250
 changed=[]
 for key in sorted(common):
  left,right=old[key],new[key]
  diff={field:{'old':left['assessment'].get(field),'c3':right['assessment'].get(field)}for field in set(left['assessment'])|set(right['assessment'])if left['assessment'].get(field)!=right['assessment'].get(field)}
  if diff:changed.append({'key':right['entry_key'],'differences':diff,'old':left,'c3':right})
 assert len(changed)==4 and all(set(x['differences'])=={'aboveProductionLimit'}for x in changed)
 old_only=set(old)-common;new_only=set(new)-common;assert len(old_only)==2 and len(new_only)==149
 mappings=[]
 for old_target,new_target,name in [('impl:8091','impl:8094','testdata/eval/k1-opaque'),('impl:4901','impl:4904','testdata/packages/package-visibility-root')]:
  candidates=[k for k in old_only if old[k]['entry_key']['input']==['golden',name]and old[k]['entry_key']['entry']['target']==old_target];assert len(candidates)==1;lk=candidates[0]
  entry=json.loads(canonical(old[lk]['entry_key']));entry['entry']['target']=new_target;rk=canonical(entry);assert rk in new_only
  assert old[lk]['assessment']==new[rk]['assessment'];mappings.append({'old':old[lk],'c3':new[rk],'assessment_equal':True,'meaning_source':'implementation-correspondence-readback.json; class/target/methods/empty supers independently read; no comparator key edited'})
  old_only.remove(lk);new_only.remove(rk)
 assert not old_only and len(new_only)==147
 additions=[new[k]for k in sorted(new_only)];old_sums=collections.Counter();new_sums=collections.Counter();added_sums=collections.Counter()
 for rows,total in [(old.values(),old_sums),(new.values(),new_sums),(additions,added_sums)]:
  for row in rows:
   for field,value in row['assessment'].items():
    if type(value)is int:total[field]+=value
 assert new_sums['proved']-old_sums['proved']==added_sums['proved']==274
 assert new_sums['needed']-old_sums['needed']==added_sums['needed']==311
 assert new_sums['used']-old_sums['used']==added_sums['used']==64
 assert new_sums['unused']-old_sums['unused']==added_sums['unused']==210
 assert old_sums['aboveProductionLimit']==92 and new_sums['aboveProductionLimit']==56 and added_sums['aboveProductionLimit']==28
 sources=[]
 for source in [HERE/'old-proof-entry-index.jsonl.gz',HERE/'actual-c3-index/proof-entries.jsonl.gz',HERE/'implementation-correspondence-readback.json']:
  b=source.read_bytes();sources.append({'path':str(source.relative_to(HERE)),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()})
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','sources':sources,'old_entries':len(old),'c3_entries':len(new),'literal_common_entries':len(common),'literal_common_assessment_equal':len(common)-len(changed),'literal_common_changes':changed,'explicit_two_implementation_correspondences':mappings,'true_added_entries':additions,'totals':{'old':dict(old_sums),'c3':dict(new_sums),'true_added':dict(added_sums)},'interpretation':'The +274 proved aggregate is entirely in 147 newly planned proof entries. All 53250 literal common entry assessments differ only in the four independently read aboveProductionLimit counts. Query identity/context is not inferred from aggregate equality; the official proof comparison and any gained/missing detail still require original query/response/final binding.','old_entry_without_counterpart':0,'formal_report_received':False,'all_original_query_semantics_read':False,'designer_acceptance':False}
 a.out.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'file':a.out.name,'bytes':a.out.stat().st_size,'sha256':hashlib.sha256(a.out.read_bytes()).hexdigest(),'true_added_entries':len(additions),'added':dict(added_sums),'designer_acceptance':False},ensure_ascii=False))
if __name__=='__main__':main()
