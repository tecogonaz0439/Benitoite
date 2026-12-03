#!/usr/bin/env python3
"""旧/C3の全実surface part.keysから、入力所属・再配分と新入力を分ける。"""
import argparse,collections,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent

def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists();sides={};part_sets={};source_refs={}
 for side,root,expected in [('old',R/'c2-formal-reading/old-source-metadata','b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359'),('c3',R/'c3-formal-intake/observed/close-01/received/files/run/merged','5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099')]:
  b=(root/'results.json').read_bytes();assert sha(b)==expected;results=json.loads(b);source_refs[side]={'bytes':len(b),'sha256':expected};mapping={};parts={}
  for ref in results['parts']:
   if not ref['id'].startswith('surface-all-'):continue
   data=(root/ref['resultPath']).read_bytes();assert sha(data)==ref['sha256'];part=json.loads(data);assert part['last']-part['first']==len(part['keys']);parts[part['id']]={'id':part['id'],'machine':ref['machine'],'part_sha256':ref['sha256'],'first':part['first'],'last':part['last'],'inputs':len(part['keys']),'rows':len(part['rows'])}
   for position,key in enumerate(part['keys']):
    tag=c(key);assert tag not in mapping;mapping[tag]={'key':key,'part':part['id'],'machine':ref['machine'],'part_sha256':ref['sha256'],'part_pointer':'/keys/'+str(position),'input_position':position,'global_ordinal':part['first']+position,'row_keys':[x['key']for x in part['rows']if(x['key']['group'],x['key']['input'])==(key['group'],key['input'])]}
  sides[side]=mapping;part_sets[side]=parts
 assert len(sides['old'])==1832 and len(sides['c3'])==1951 and set(sides['old'])<=set(sides['c3'])
 new_parts=set(part_sets['c3'])-set(part_sets['old']);assert len(new_parts)==12;rows=[];transitions=collections.Counter();locations=collections.Counter();new_parts_old_keys=collections.Counter();new_parts_new_keys=collections.Counter()
 for key in sorted(sides['c3']):
  old=sides['old'].get(key);new=sides['c3'][key];same=old is not None
  if same:
   transitions[(old['machine'],new['machine'])]+=1;locations['same_part_and_position'if(old['part'],old['input_position'])==(new['part'],new['input_position'])else'redistributed_part_or_position']+=1;assert len(old['row_keys'])==len(new['row_keys'])
  if new['part']in new_parts:(new_parts_old_keys if same else new_parts_new_keys)[new['part']]+=1
  rows.append({'key':new['key'],'old':old,'c3':new,'new_input':not same,'physical_part_number_is_not_input_identity':True})
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','sources':source_refs,'old_inputs':1832,'c3_inputs':1951,'shared_inputs':1832,'new_inputs':119,'old_inputs_without_counterpart':0,'old_surface_parts':56,'c3_surface_parts':68,'all_old_surface_parts_still_named':set(part_sets['old'])<=set(part_sets['c3']),'new_part_ids':sorted(new_parts),'shared_input_locations':dict(locations),'machine_transitions':[{'old':x,'c3':y,'inputs':n}for(x,y),n in sorted(transitions.items())],'new_part_input_origins':{'old_existing':dict(new_parts_old_keys),'genuinely_new':dict(new_parts_new_keys)},'parts':part_sets,'all_input_correspondences':rows,'designer_acceptance':False}
 a.out.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'shared_locations':dict(locations),'new_part_origins':{'old':sum(new_parts_old_keys.values()),'new':sum(new_parts_new_keys.values())}},ensure_ascii=False))
if __name__=='__main__':main()
