#!/usr/bin/env python3
"""元回収器を固定し、miniの不取得scope欄だけをstatus nullと区別して読む。"""
import argparse,base64,difflib,hashlib,json,sys
from pathlib import Path
from types import SimpleNamespace
HERE=Path(__file__).resolve().parent
OPS=HERE.parent/'c3-pilot-ops'
ORIGINAL=OPS/'exchange-formal-record.py'
raw=ORIGINAL.read_bytes()
assert hashlib.sha256(raw).hexdigest()=='e3c6f8d0ae92c0250220f2a3e157c4de88d97f8c91d3128127c62504c88bce36'
old='memory[k] == status[k]'
new='(memory[k] == status[k] if k in memory else node != NODES[-1] and status[k] is None)'
source=raw.decode();assert source.count(old)==1
patched=source.replace(old,new)
sys.path.insert(0,str(OPS))
namespace={'__file__':str(ORIGINAL),'__name__':'c3_compatible_reader'}
exec(compile(patched,str(ORIGINAL)+' (mini scope read supplement)','exec'),namespace)
p=argparse.ArgumentParser();p.add_argument('node',choices=['m1macmini','intelmacmini','mpgz690edgew']);p.add_argument('--offline-m1-staging',type=Path);args=p.parse_args()
proof={'original_sha256':hashlib.sha256(raw).hexdigest(),'patched_reader_sha256':hashlib.sha256(patched.encode()).hexdigest(),'change':{'old':old,'new':new},'product_reexecuted':False}
if args.offline_m1_staging:
 assert args.node=='m1macmini'
 stage=args.offline_m1_staging.resolve();assert stage.parent==OPS/'observed' and stage.name=='m1macmini-l5hqlqby'
 snapshot=sorted((HERE/args.node).glob('pilot-observe-*.json'))[-1];observed=json.loads(snapshot.read_bytes());files=observed['files']
 mapping={'wrapper.json':'farm/m1macmini-pilot.json','status.json':'logs/m1macmini/pilot/status.json','memory.json':'logs/m1macmini/pilot/memory.json','stage.log':'logs/m1macmini/pilot/stage.log'}
 metadata={}
 for local,remote in mapping.items():
  item=next(v for k,v in files.items() if k.endswith('/'+remote));value=(stage/local).read_bytes()
  assert len(value)==item['bytes'] and hashlib.sha256(value).hexdigest()==item['sha256'] and value==base64.b64decode(item['data'])
 wrapper=json.loads((stage/'wrapper.json').read_bytes())
 assert hashlib.sha256((stage/'part.json').read_bytes()).hexdigest()==wrapper['pilot_part']['sha256']
 for local,expected in [('pilot-decision.json',OPS/'receipts/pilot.json'),('stage08-receipt.json',OPS/'receipts/stage08.json')]:assert (stage/local).read_bytes()==expected.read_bytes()
 binding=json.loads((OPS/'binding.json').read_bytes());assert hashlib.sha256((stage/'parts.tsv').read_bytes()).hexdigest()==binding['partsSha256']
 names=dict(mapping,**{'part.json':'results-m1macmini/'+binding['pilots']['m1macmini']['id']+'/part.json','pilot-decision.json':'pilot-decision.json','stage08-receipt.json':'stage08-receipt.json','parts.tsv':'parts.tsv'})
 for name,remote in names.items():
  value=(stage/name).read_bytes();metadata[name]={'source':remote,'bytes':len(value),'sha256':hashlib.sha256(value).hexdigest(),'data':base64.b64encode(value).decode()}
 reply={'files':metadata,'freeBytes':observed['freeBytes']}
 def offline(node,script,argv,data):
  assert node==args.node and script==namespace['READ_PILOT'];return json.dumps(reply).encode()
 namespace['remote']=offline
 proof.update(offline_staging=str(stage.relative_to(HERE.parent)),snapshot=str(snapshot.relative_to(HERE.parent)),free_bytes_observation_utc=observed['utc'])
namespace['BINDING']=namespace['load']()
namespace['pilot'](SimpleNamespace(node=args.node,pilot_sha256='dd8a671a826430bbcaf71a53ffc4cbbe697d2818011fb90b6910d726ce6d11ae',stage08_sha256='09cb2601803dadffa491dfc82c0fa06802300240a30450e2866bf85ff0129477'))
with (HERE/args.node/'collector-read-supplement.json').open('x') as f:json.dump(proof,f,ensure_ascii=False,indent=2);f.write('\n')
