#!/usr/bin/env python3
"""両版の固定生成器、全scope、原partからnamed-finalの複写と序数別名を復元する。"""
import ast,gzip,hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent;HERE=Path(__file__).resolve().parent
SOURCE=R/'c3-formal-intake/observed/named-order-sources-01'
def sha(b):return hashlib.sha256(b).hexdigest()
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def load(p):return json.loads(p.read_bytes())
def ignored(path):return Path(path).name.endswith('.log')or path.startswith('reuse/')or Path(path).name in {'surface-report.json','dependencies.json','reuse-adoption.json','stage-failure.json'}
def main():
 pins=load(SOURCE/'receipt.json');trees={};snippets={}
 for pin in pins:
  b=(SOURCE/'objects'/pin['sha256']).read_bytes();assert len(b)==pin['bytes']and sha(b)==pin['sha256']and hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()==pin['gitBlob'];trees[pin['side'],pin['path']]=ast.parse(b)
 for name in('_publish_surface_reports','_SurfacePrograms'):
  nodes=[next(x for x in trees[side,'scripts/check/formal_plan.py'].body if isinstance(x,(ast.FunctionDef,ast.ClassDef))and x.name==name)for side in('old','c3')];assert ast.dump(nodes[0],include_attributes=False)==ast.dump(nodes[1],include_attributes=False);snippets[name]={'ast_sha256':sha(ast.dump(nodes[0],include_attributes=False).encode()),'old_c3_ast_identical':True}
 loops=[]
 for side in('old','c3'):
  fn=next(x for x in trees[side,'crates/benitoite/tests/desugar_export/check_named.py'].body if isinstance(x,ast.FunctionDef)and x.name=='check_programs')
  found=[x for x in ast.walk(fn)if isinstance(x,ast.For)and isinstance(x.iter,ast.Call)and isinstance(x.iter.func,ast.Name)and x.iter.func.id=='enumerate'and any(isinstance(y,ast.Attribute)and isinstance(y.value,ast.Name)and y.value.id=='originals'and y.attr=='items'for y in ast.walk(x.iter))];assert len(found)==1;loops.append(ast.dump(found[0],include_attributes=False))
 assert loops[0]==loops[1];snippets['named_program_alias_loop']={'ast_sha256':sha(loops[0].encode()),'old_c3_ast_identical':True,'serialization':'json.dumps(report) + newline; no semantic field transformation'}
 aliases={};mirror_counts={};render_counts={};outpath=HERE/'named-layout-mirrors.jsonl.gz'
 old_objects={}
 for collection in('old-limits-01','old-implementation-01'):
  root=R/'c3-formal-intake/observed'/collection
  for p in(root/'objects').iterdir():old_objects[p.name]=p
 with outpath.open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for side,metadata,scope_collection in [('old',R/'c2-formal-reading/old-source-metadata','old-named-owners-01'),('c3',R/'c3-formal-intake/observed/close-01/received/files/run/merged','current-details-01')]:
   result=load(metadata/'results.json');surface={};named=None
   for selected in result['parts']:
    if selected['id'].startswith('surface-all-')or selected['id']=='named-final-0000':
     b=(metadata/selected['resultPath']).read_bytes();assert sha(b)==selected['sha256'];p=json.loads(b)
     if p['stage']=='surface-all':surface[p['id']]=(selected,p,{x['path']:x for x in p['artifacts']})
     else:named=(selected,p,{x['path']:x for x in p['artifacts']})
   ns,np,ni=named;roots=R/'c3-formal-intake/observed'/scope_collection;request=load(roots/'request.json');scopes={}
   for ref in request['files']:
    if ref['side']==side and ref['part']=='named-final-0000'and ref['path'].endswith('/scope.json')and'surface-check/surface-all-'in ref['path']:
     b=(roots/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];scopes[ref['path']]=json.loads(b)
   mirrors=0
   for path,ref in ni.items():
    prefix='data/desugar/surface-check/'
    if not path.startswith(prefix)or ignored(path):continue
    tail=path.removeprefix(prefix);partid,sep,relative=tail.partition('/')
    if not sep or partid not in surface or not relative.startswith('input-'):continue
    ss,sp,si=surface[partid];original=si[relative];assert (ref['bytes'],ref['sha256'])==(original['bytes'],original['sha256'])
    number=int(relative.partition('/')[0].removeprefix('input-'));owner=sp['keys'][number];scopepath=prefix+partid+'/'+relative.partition('/')[0]+'/scope.json';assert scopes[scopepath]['key']==owner
    out.write((c({'side':side,'named_part_sha256':ns['sha256'],'named_path':path,'bytes':ref['bytes'],'sha256':ref['sha256'],'original_part':partid,'original_part_sha256':ss['sha256'],'original_path':relative,'owner':owner,'copytree_contract_confirmed':True,'payload_bytes_fingerprint_equal':True,'payload_meaning_attribution_delegates_to_original':True})+'\n').encode());mirrors+=1
   mirror_counts[side]=mirrors;alias=[];rendered=0
   for partid,(selected,p,inventory)in sorted(surface.items(),key=lambda kv:kv[1][1]['first']):
    original_runs={c(x['key']):x for x in p['proofRuns']if x['entry']=={'mode':'program','target':None,'variant':'original'}}
    for pos,key in enumerate(p['keys']):
     prefix='data/desugar/surface-check/'+partid+f'/input-{pos:04d}/';scope=scopes[prefix+'scope.json'];assert scope['key']==key
     if scope['original']is None:continue
     run=original_runs[c(key)];ref=run['final'];number=len(alias);target=f'data/desugar/named-program-{number:04d}-surface-report.json';actual=ni[target];source=metadata/Path(selected['resultPath']).parent/ref['path']if side=='c3'else old_objects.get(ref['sha256']);reproduced=False
     if source is not None and source.is_file():
      b=source.read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];report=json.loads(b);assert report['result']=={'ok':True};encoded=(json.dumps(report)+'\n').encode();assert len(encoded)==actual['bytes']and sha(encoded)==actual['sha256'];rendered+=1;reproduced=True
     alias.append({'number':number,'key':key,'part':'named-final-0000','target':dict(actual),'source_part':partid,'source_part_sha256':selected['sha256'],'source_final':ref,'source_proof_entry':run['entry'],'scope_original':scope['original'],'fixed_generator_role':'exact original program final JSON reserialization; ordinal from first-ordered parts and original programs','target_bytes_reproduced_and_sha_checked':reproduced,'source_payload_locally_read':reproduced,'designer_acceptance':False})
   assert len(alias)==(1390 if side=='old' else 1428);assert len([x for x in ni if __import__('re').fullmatch(r'data/desugar/named-program-\d+-surface-report.json',x)])==len(alias);aliases[side]=alias;render_counts[side]=rendered
 old_by_key={c(x['key']):x for x in aliases['old']};new_by_key={c(x['key']):x for x in aliases['c3']};assert old_by_key.keys()<=new_by_key.keys()
 correspondences=[{'key':old['key'],'old_number':old['number'],'c3_number':new_by_key[key]['number'],'old_target':old['target'],'c3_target':new_by_key[key]['target'],'old_source_final':old['source_final'],'c3_source_final':new_by_key[key]['source_final'],'old_source_part_sha256':old['source_part_sha256'],'c3_source_part_sha256':new_by_key[key]['source_part_sha256'],'role_attributed':True,'full_old_final_payload_read':old['source_payload_locally_read'],'designer_acceptance':False}for key,old in old_by_key.items()]
 extra_files=aliases['c3'][1390:];assert len(extra_files)==38 and [x['key']for x in extra_files]==[{'group':'random','input':f'random-{n}.bnt'}for n in range(962,1000)]
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','source_pins':pins,'critical_source_ast':snippets,'read_surface_exchange_difference':'C3 adds independent argument and body-limit validation; outcomes/program insertion order is unchanged. Full source blobs are pinned.','mirror_counts':mirror_counts,'mirror_journal':{'path':outpath.name,'bytes':outpath.stat().st_size,'sha256':sha(outpath.read_bytes())},'alias_counts':{side:len(v)for side,v in aliases.items()},'alias_target_bytes_reproduced':render_counts,'aliases':aliases,'all_old_alias_key_correspondences':correspondences,'new_program_keys':[x['key']for key,x in new_by_key.items()if key not in old_by_key],'extra_ordinal_1390_to_1427':extra_files,'old_alias_key_lost':0,'limitations':['Mapping roles and exact copied bytes is distinct from reading all old/new solver payload semantics.','All C3 alias bytes are recreated from received final originals and match fixed target SHA; old aliases without a locally held final remain generator-bound, not locally re-rendered.'],'all_raw_meaning_differences_attributed':False,'designer_acceptance':False}
 path=HERE/'named-layout-readback.json';path.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print(path.name,path.stat().st_size,sha(path.read_bytes()),mirror_counts,render_counts)
if __name__=='__main__':main()
