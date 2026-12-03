#!/usr/bin/env python3
"""正式differences全89224要素を事前の入力key/行差帰属へ結ぶ。raw意味の一括受理はしない。"""
import argparse,collections,gzip,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent

def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();a.out.mkdir()
 path=R/'c3-formal-intake/observed/old-01/received/files/run/compare-results.json';raw=path.read_bytes();assert sha(raw)=='7c5ffb18112dc2a1e6516344ac9d575db0cb7577ea7c43b7cf43e34ed8a0df98';doc=json.loads(raw)
 bindings={}
 with gzip.open(HERE/'raw-preparation-04/part-local-row-attribution.jsonl.gz','rt')as f:
  for line in f:
   row=json.loads(line);key=row['part']+' '+c(row['key']);assert key not in bindings;bindings[key]=row
 assert len(bindings)==89152
 counts=collections.Counter();causes=collections.Counter();used=set();small=[];budget=None
 with(a.out/'row-differences.jsonl.gz').open('xb')as raw_sink,gzip.GzipFile(filename='',mode='wb',fileobj=raw_sink,mtime=0)as sink:
  for i,row in enumerate(doc['differences']):
   counts[row['kind']]+=1
   if row['kind']!='row':small.append({'official_pointer':'/differences/'+str(i),'value':row,'meaning':'fixed candidate/plan identity; actual row repartition and newly planned rows; exact counts retained'});continue
   prior=bindings[row['where']];assert row['where']not in used;used.add(row['where'])
   for side,field in [('left','left_sha256'),('right','right_sha256')]:
    value=row[side];assert(sha(c(value).encode())if value is not None else None)==prior[field]
   for ep in prior['endpoints'].values():causes[ep['cause']]+=1
   if not prior['judgment_change_attributed']:
    assert prior['part']=='budget-whole-inner-0000';budget={'official_pointer':'/differences/'+str(i),'row':row,'source':'non-surface-independent/contracts.json; eight exact diagnostic leaf changes','interpretation':'E0519, rejection, limits65536 and legacy49159, preorder82481 unchanged; structured scope data and human diagnostic wording changed, not merely a timestamp'}
   sink.write((c({'official_pointer':'/differences/'+str(i),'where':row['where'],'left_canonical_sha256':prior['left_sha256'],'right_canonical_sha256':prior['right_sha256'],'meaning_binding':prior,'non_surface_diagnostic':budget if prior['part']=='budget-whole-inner-0000'else None,'designer_acceptance':False})+'\n').encode())
 assert used==set(bindings)and dict(counts)=={'result':4,'counts':56,'row':89152,'part':12}and budget is not None
 payload={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','official_original':{'bytes':len(raw),'sha256':sha(raw)},'all_differences':len(doc['differences']),'kinds':dict(counts),'row_differences_bound':len(used),'row_endpoint_causes':dict(causes),'non_row_values':small,'specific_non_surface_diagnostic':budget,'row_judgment_attribution_complete':True,'raw_meaning_attribution_separate':True,'designer_acceptance':False}
 (a.out/'reading.json').write_text(json.dumps(payload,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'differences':len(doc['differences']),'kinds':dict(counts),'row_differences_bound':len(used),'reading_bytes':(a.out/'reading.json').stat().st_size,'reading_sha256':sha((a.out/'reading.json').read_bytes())}))
if __name__=='__main__':main()
