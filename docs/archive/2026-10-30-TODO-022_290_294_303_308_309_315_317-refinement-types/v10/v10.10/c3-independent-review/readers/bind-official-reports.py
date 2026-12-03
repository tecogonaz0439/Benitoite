#!/usr/bin/env python3
"""受領old原束の全10/11欄・全配列を保存し、raw全件を事前role台帳へ結ぶ。意味の一括受理はしない。"""
import argparse,gzip,hashlib,importlib.util,json
from pathlib import Path
HERE=Path(__file__).resolve().parent
COMPARE={'version','parts','rows','files','timingOnly','differences','raw','buildsOnly','attemptP1Violations','excludedReferences'}
PROOF={'version','left','right','failures','totals','proved','proofUsage','entryChanges','preparation','stops','rows'}
def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def unique(pairs):
 result={}
 for key,value in pairs:
  if key in result:raise ValueError('duplicate JSON key '+key)
  result[key]=value
 return result
def load(p):return json.loads(p.read_bytes(),object_pairs_hook=unique)
def imp(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
def write(path,obj):
 with path.open('x')as f:json.dump(obj,f,ensure_ascii=False,indent=2);f.write('\n')
def main():
 a=argparse.ArgumentParser(description=__doc__);a.add_argument('--intake',type=Path,required=True);a.add_argument('--roles',type=Path,required=True);a.add_argument('--out',type=Path,required=True);p=a.parse_args();assert not p.out.exists();p.out.mkdir()
 audit=imp('independent_intake_reader',HERE/'read-intake.py').audit(p.intake);assert audit['phase']=='old'
 write(p.out/'intake-readback.json',audit);run=p.intake.resolve()/'files/run';compare=load(run/'compare-results.json');proof=load(run/'proof-compare.json');assert set(compare)==COMPARE and set(proof)==PROOF
 assert compare['version']==proof['version']==1
 assert proof['left'].endswith('/r50q/target/fconn-r50q4/merged-4a')and proof['right'].endswith('/v10-c3-formal/target/f-final-c3-20261202/merged')
 roles=load(p.roles/'summary.json');assert roles['old_results_sha256']=='b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359'and roles['c3_results_sha256']=='5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099'
 for official,key in [('parts','common_parts'),('rows','part_local_rows'),('files','files')]:assert compare[official]==roles['shape'][key]
 candidate={}
 with gzip.open(p.roles/'raw-candidates.jsonl.gz','rt')as f:
  for line in f:
   item=json.loads(line);key=item['part'],item['path'];assert key not in candidate;candidate[key]=item
 seen=set();deferred=0
 with(p.out/'official-raw-role-bindings.jsonl.gz').open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for i,row in enumerate(compare['raw']):
   key=row['part'],row['path'];assert key in candidate and key not in seen;seen.add(key);basis=candidate[key];assert(row['left'],row['right'])==(basis['left'],basis['right']);deferred+=not basis['semantic_attribution_complete']
   out.write((c({'official_pointer':'/raw/'+str(i),'raw_value':row,'roles':basis,'non_surface_meaning_reader':'non-surface-independent','full_meaning_attribution':'complete exact-content placement'if basis['semantic_attribution_complete']else'pending role-specific semantic evidence','accepted':False})+'\n').encode())
 omitted=set(candidate)-seen;assert all(candidate[k]['left']is not None and candidate[k]['right']is not None for k in omitted);assert len(omitted)==compare['timingOnly']
 work=imp('independent_full_field_worklist',HERE/'difference-worklist.py');field_counts={};sources={}
 with(p.out/'all-report-fields.jsonl.gz').open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for report,doc,name in [('compare-results',compare,'compare-results.json'),('proof-compare',proof,'proof-compare.json')]:
   b=(run/name).read_bytes();source={'bytes':len(b),'sha256':sha(b)};sources[report]=source;records=work.build(report,doc,source);field_counts[report]=len(records)
   for item in records:out.write((c(item)+'\n').encode())
 result={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','intake':audit,'sources':sources,'all_report_root_fields':{'compare-results':sorted(compare),'proof-compare':sorted(proof)},'all_scalar_array_empty_fields_preserved':field_counts,'official_differences':len(compare['differences']),'official_raw_rows':len(seen),'raw_role_candidate_universe':len(candidate),'omitted_two_sided_candidates_as_timingOnly':len(omitted),'raw_payload_meaning_still_pending':deferred,'whole_proof_meaning_still_pending':True,'unexplained_meaning_differences':None,'all_meaning_differences_attributed':False,'designer_acceptance':False}
 write(p.out/'binding.json',result);print(c({k:v for k,v in result.items()if k not in('intake','all_report_root_fields')}))
if __name__=='__main__':main()
