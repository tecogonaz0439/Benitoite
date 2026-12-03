#!/usr/bin/env python3
"""result.productionLimitの差を新38入力の元production/初回/最終報告へ戻す。"""
import argparse,ast,collections,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent;R=HERE.parent;ROOT=R/'c3-formal-intake/observed/close-01/received/files/run/merged'
def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();assert not a.out.exists()
 source=R/'c2-watch-fix/overlay/scripts/check/formal_plan.py';raw=source.read_bytes();assert sha(raw)=='520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd';tree=ast.parse(raw);nodes=[x for x in tree.body if isinstance(x,ast.Assign)and any(isinstance(t,ast.Name)and t.id=='_PRODUCTION_BUCKETS'for t in x.targets)];assert len(nodes)==1;ns={};exec(compile(ast.Module(body=nodes,type_ignores=[]),'<fixed-pure-production-buckets>','exec'),ns);buckets=ns['_PRODUCTION_BUCKETS']
 results=json.loads((ROOT/'results.json').read_bytes());selections={x['id']:x for x in results['parts']if x['id'].startswith('surface-all-')};part_cache={}
 def get(part,ref):
  originals=list((R/'c3-formal-intake/observed').glob('*/objects/'+ref['sha256']));file=originals[0]if originals else ROOT/Path(selections[part]['resultPath']).parent/ref['path'];data=file.read_bytes();assert len(data)==ref['bytes']and sha(data)==ref['sha256'];return json.loads(data),{'reference':ref,'collection':file.parent.parent.name if originals else'close-01','raw_bytes_read':True}
 deltas=json.loads((HERE/'proof-assessment-deltas.json').read_bytes());entries=[x for x in deltas['true_added_entries']if x['entry_key']['entry']=={'mode':'program','target':None,'variant':'original'}];assert len(entries)==38;counts={phase:collections.Counter()for phase in('initial','rechecked')};rows=[]
 for entry in entries:
  name=entry['part'];selection=selections[name]
  if name not in part_cache:
   data=(ROOT/selection['resultPath']).read_bytes();assert sha(data)==selection['sha256'];part_cache[name]=json.loads(data)
  part=part_cache[name];prefix=entry['final']['path'].split('/')[0];production_ref=next(x for x in part['artifacts']if x['path']==prefix+'/production.json');production,pref=get(name,production_ref);initial_ref=entry['rounds'][0].get('issued')or entry['rounds'][0]['recheck'];initial,iref=get(name,initial_ref);final,fref=get(name,entry['final'])
  for doc in(production,initial,final):assert [doc['group'],doc['input']]==entry['entry_key']['input']and doc['definition']is None
  assert 'proofExchange'not in production;prod=production['result']['ok'];before=initial['result']['ok'];after=final['result']['ok'];assert all(type(x)is bool for x in(prod,before,after));categories={'initial':buckets[before,prod],'rechecked':buckets[after,prod]}
  for phase,label in categories.items():counts[phase][label]+=1
  rows.append({'key':entry['entry_key']['input'],'part':name,'part_sha256':selection['sha256'],'production':pref,'initial':iref,'final':fref,'production_ok':prod,'comparison_initial_ok':before,'comparison_final_ok':after,'categories':categories,'production_result':production['result'],'initial_stage':initial['proofExchange']['stage'],'final_stage':final['proofExchange']['stage']})
 old=json.loads((R/'c2-formal-reading/old-source-metadata/results.json').read_bytes());official_delta={phase:{k:results['productionLimit'][phase][k]-old['productionLimit'][phase][k]for k in results['productionLimit'][phase]}for phase in('initial','rechecked')}
 for phase in counts:
  assert all(counts[phase][k]==v for k,v in official_delta[phase].items()),(phase,dict(counts[phase]),official_delta[phase])
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','new_accepted_inputs':38,'originals':rows,'new_input_relations':{k:dict(v)for k,v in counts.items()},'official_production_limit_delta':official_delta,'whole_old_relations':old['productionLimit'],'whole_c3_relations':results['productionLimit'],'net_production_relation_delta_entirely_reproduced_by_new_38_inputs':True,'scope':'Original production (multiplier1), first comparison and final comparison remain separate. New20 initially atNeither become comparisonOnly; new18 remain acceptedAtBoth. This is not a claim that production accepted certificates or that internal work counters are equal.','designer_acceptance':False}
 a.out.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'bytes':a.out.stat().st_size,'sha256':sha(a.out.read_bytes()),'new_inputs':len(rows),'relations':out['new_input_relations']}))
if __name__=='__main__':main()
