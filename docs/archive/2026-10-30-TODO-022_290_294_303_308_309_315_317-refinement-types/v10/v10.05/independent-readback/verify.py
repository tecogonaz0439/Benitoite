#!/usr/bin/env python3
"""公開原票の指紋を照合する。--repo指定時も実体の読取りだけを行う。"""
import argparse,gzip,hashlib,json,os,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
def pin(raw):return {'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}
def observed(path):
 if path.is_symlink():raw=os.readlink(path).encode();mode='120000'
 else:raw=path.read_bytes();mode='100755'if path.stat().st_mode&0o111 else '100644'
 return dict(mode=mode,git_blob=hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest(),**pin(raw))
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--repo',type=Path);a=ap.parse_args()
 manifest=json.loads((HERE/'manifest.json').read_text());seen=set()
 for item in manifest['files']:
  assert item['path']not in seen;seen.add(item['path']);assert pin((HERE/item['path']).read_bytes())=={k:item[k]for k in ['bytes','sha256']},item['path']
 result=json.loads((HERE/'results.json').read_text());unpacked={}
 for item in result['compressed_evidence']:
  compressed=(HERE/item['path']).read_bytes();assert pin(compressed)==item['compressed'];raw=gzip.decompress(compressed);assert pin(raw)==item['uncompressed'];unpacked[item['path']]=json.loads(raw)
 files=unpacked['file-comparison.json.gz'];changes=unpacked['changed-files.json.gz'];manifests=unpacked['current-manifests.json.gz']
 assert len(files)==len({x['after']for x in files})==48715;assert len(changes)==291
 markdown=[x for x in changes if 'markdown'in x];assert len(markdown)==290 and sum(x['markdown']['changed_links']for x in markdown)==6375
 assert all(x['markdown']['ok']for x in markdown);assert manifests['index_count']==19 and manifests['direct_members']==5388
 assert sum(len(x['members'])for x in manifests['indexes'])==5388
 aliases=json.loads((HERE/'immutable-and-aliases.json').read_text());assert len(aliases['immutable'])==5 and len(aliases['aliases'])==3
 assert len(result['evidence_fingerprint_changes'])==4 and not result['errors']
 count=0
 if a.repo:
  repo=a.repo.resolve()
  for item in files:
   path=repo/item['after'];assert observed(path)==item['actual'],item['after'];count+=1
  for item in manifests['indexes']:
   assert pin((repo/item['path']).read_bytes())==item['pin'],item['path']
   for member in item['members']:assert pin((repo/member['path']).read_bytes())=={k:member[k]for k in ['bytes','sha256']},member['path']
  for item in aliases['aliases']:
   path=repo/item['alias'];assert path.is_symlink()and os.readlink(path)==item['symlink_text'];assert path.resolve()==(repo/item['target']).resolve();assert pin(path.read_bytes())==item['target_pin']
  for item in aliases['immutable']:assert pin((repo/item['path']).read_bytes())=={k:item[k]for k in ['bytes','sha256']}
 print(json.dumps(dict(published_files=len(seen),original_files=48715,current_public_members=5388,actual_files_read=count,errors=0),ensure_ascii=False))
 return 0
if __name__=='__main__':sys.exit(main())
