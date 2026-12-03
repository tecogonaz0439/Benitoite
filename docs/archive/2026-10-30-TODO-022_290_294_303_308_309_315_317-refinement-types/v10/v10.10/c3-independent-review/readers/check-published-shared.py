#!/usr/bin/env python3
"""実公開Pの共有参照を優先し、元記録と公開表示・gzip/展開の指紋を分けて再読する。"""
import argparse,gzip,hashlib,json,os
from pathlib import Path
HERE=Path(__file__).resolve().parent;READ=HERE.parent;R=READ.parent
D=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types');LOGICAL=D/'v10/v10.10/c3-independent-review';ROOT=HERE/'overlay'/LOGICAL;P=R.parents[3].with_name('Benitoite-v10')
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
def target(relative):
 logical=Path(os.path.normpath(str(LOGICAL/relative)));actual=P/logical;assert actual.resolve().is_relative_to(P.resolve())and actual.is_file(),str(logical);return actual,logical

def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();sources=load(R/'c3-acceptance/actual-before-formal/sources.json')['files'];shared=load(ROOT/'shared-evidence.json')['sources'];rows={};raw_count=0;public_count=0
 for key,pin in sources.items():
  if key=='TODO-readback':continue
  b=(R/pin['path']).read_bytes();assert len(b)==pin['bytes']and sha(b)==pin['sha256'];raw_count+=1;rows[key]={'source_record_id':key,'original_record_file_name':Path(pin['path']).name,'original_record':{'bytes':len(b),'sha256':sha(b)},'original_record_role':pin['role'],'original_record_is_not_assumed_to_be_linked_public_file':True}
 for key,pin in shared.items():
  row=rows.setdefault(key,{'source_record_id':key})
  if 'path'not in pin:continue
  relative=pin['path']
  if key=='distribution-index':
   assert relative.endswith(('evidence-index.json','evidence-index.json.gz'));relative=relative.removesuffix('.gz')+'.gz'
  actual,logical=target(relative);stored=actual.read_bytes();expanded=gzip.decompress(stored)if relative.endswith('.gz')else stored;public_count+=1
  row.update({'public_path':relative,'public_repo_path':str(logical),'published_file':{'bytes':len(stored),'sha256':sha(stored),'representation':'gzip'if relative.endswith('.gz')else'identity'},'expanded_public_file':{'bytes':len(expanded),'sha256':sha(expanded)},'public_file_is_original_record_bytes':None if 'original_record'not in row else row['original_record']=={'bytes':len(expanded),'sha256':sha(expanded)}})
  if key=='distribution-index':
   previous=R/'c3-cli-live/publication/distribution/overlay'/D/'v10/v10.08/c3-distribution/evidence-index.json';prior=previous.read_bytes();assert expanded==prior;row['prior_uncompressed_public_view']={'bytes':len(prior),'sha256':sha(prior)};row['published_gzip_expands_byte_identically_to_prior_public_json']=True
 assert len(rows)==56 and raw_count==43 and public_count==28,(len(rows),raw_count,public_count)
 additional=[]
 for name,field in [('current-published-reading.json','fixed_publication_pins'),('evidence/os-shared-reading.json','shared_publication_pins'),('evidence/response-work-reconciliation.json','shared_publication_pins')]:
  doc=load(ROOT/name);pins=doc[field];pins=pins.values()if isinstance(pins,dict)else pins
  for pin in pins:
   actual,logical=target(pin['public_path']);data=actual.read_bytes();assert len(data)==pin['bytes']and sha(data)==pin['sha256'],(name,str(logical));additional.append({'source_view':name,'public_path':pin['public_path'],'bytes':len(data),'sha256':sha(data),'published_P_exact_pin_match':True})
 result={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','public_path_base':'directory containing results.md of this independent review','resolution':'published candidate P only for external public files; working overlays never substitute for a missing P path','source_records_rehashed':raw_count,'shared_items':len(rows),'published_external_files_rehashed':public_count,'sources':rows,'additional_fixed_public_pins':additional,'missing_public_targets':[],'original_values_preserved':True,'original_and_published_are_separate_namespaces':True,'formal_acceptance':False,'designer_acceptance':False}
 a.out.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'original_records':raw_count,'shared_items':len(rows),'P_targets':public_count,'extra_pins':len(additional),'distribution_index':rows['distribution-index']},ensure_ascii=False))
if __name__=='__main__':main()
