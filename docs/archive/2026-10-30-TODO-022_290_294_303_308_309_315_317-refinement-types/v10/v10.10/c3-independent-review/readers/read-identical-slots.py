#!/usr/bin/env python3
"""原比較器が同指紋として省く62499同名slotについても、実入力ownerを別に読む。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--roles',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args();assert not a.out.exists();a.out.mkdir();old={}
 with gzip.open(a.roles/'old-artifact-bindings.jsonl.gz','rt')as f:
  for line in f:
   x=json.loads(line);old[x['id'].removeprefix('old:')]={k:x[k]for k in('id','bytes','sha256','owner','placement_address','part_sha256')}
 counts=collections.Counter();total=0
 path=a.out/'same-fingerprint-slots.jsonl.gz'
 with gzip.open(a.roles/'c3-artifact-bindings.jsonl.gz','rt')as src,path.open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as target:
  for line in src:
   new=json.loads(line);previous=old.get(new['id'].removeprefix('c3:'))
   if previous is None or(previous['bytes'],previous['sha256'])!=(new['bytes'],new['sha256']):continue
   same_owner=previous['owner']==new['owner'];same_address=previous['placement_address']==new['placement_address'];counts['same_owner'if same_owner else'owner_changed']+=1;total+=1
   target.write((c({'old':previous,'c3':{k:new[k]for k in('id','bytes','sha256','owner','placement_address','part_sha256')},'physical_bytes_identical':True,'logical_owner_equal':same_owner,'logical_address_equal':same_address,'interpretation':'identical payload bytes are not by themselves a same-input verdict; global keyed continuation and index/certificate consumer are checked separately','designer_acceptance':False})+'\n').encode())
 assert total==62499
 out={'raw_role_origin':{'path':a.roles.name,'summary_sha256':hashlib.sha256((a.roles/'summary.json').read_bytes()).hexdigest()},'same_fingerprint_slots':total,'owner_counts':dict(counts),'all_checked':True,'same_bytes_are_not_same_input_assumed':True,'all_raw_meaning_differences_attributed':False,'designer_acceptance':False};(a.out/'summary.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps(out,ensure_ascii=False))
if __name__=='__main__':main()
