#!/usr/bin/env python3
"""固定原part目録の全比較対象を実入力/入口/交換参照に結ぶ。未読のpayloadを意味同一としない。"""
import argparse,ast,collections,gzip,hashlib,json,re
from pathlib import Path,PurePosixPath
HERE=Path(__file__).resolve().parent;R=HERE.parent
OLD='b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359';C3='5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099'
def c(x):return json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False)
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
def gzline(sink,v):sink.write((c(v)+'\n').encode())
def checked(p,digest,number=None):
 b=p.read_bytes();assert sha(b)==digest and(number is None or len(b)==number);return json.loads(b)
def helper():
 p=R/'c2-watch-fix/overlay/scripts/check/formal_plan.py';b=p.read_bytes();assert sha(b)=='520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd';tree=ast.parse(b)
 names={'_ADOPTION','_BUILD_OUTPUTS','_COMPARE_IGNORED'};wanted=[n for n in tree.body if(isinstance(n,ast.Assign)and any(isinstance(t,ast.Name)and t.id in names for t in n.targets))or(isinstance(n,ast.FunctionDef)and n.name in{'_is_build_stage','_compare_ignored'})]
 env={'PurePosixPath':PurePosixPath};exec(compile(ast.Module(body=wanted,type_ignores=[]),str(p),'exec'),env)
 return env,{'source_sha256':sha(b),'selected_ast_sha256':sha(ast.dump(ast.Module(body=wanted,type_ignores=[]),include_attributes=False).encode()),'functions':['pure _compare_ignored','pure _is_build_stage'],'product_module_imported':False}
def scope_objects():
 mapping={};sources=[]
 for label in['current-details-01','old-named-owners-01']:
  root=R/'c3-formal-intake/observed'/label
  if not(root/'receipt.json').exists():continue
  receipt=load(root/'receipt.json');request=load(root/'request.json');assert sha((root/'request.json').read_bytes())==receipt['requestSha256']
  for ref in request['files']:
   if ref['part']!='named-final-0000'or not ref['path'].endswith('/scope.json')or'surface-check/surface-all-'not in ref['path']:continue
   data=checked(root/'objects'/ref['sha256'],ref['sha256'],ref['bytes']);assert set(data['key'])=={'group','input'}
   mapping[ref['side'],ref['part'],ref['path'].rpartition('/')[0]]={'key':data['key'],'scope_ref':ref,'batch_report':data['batch'].get('report')if data.get('batch')else None}
  sources.append({'collection':label,'request_sha256':receipt['requestSha256'],'receipt_sha256':sha((root/'receipt.json').read_bytes())})
 return mapping,sources

def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--out',type=Path,required=True);args=ap.parse_args();assert not args.out.exists();args.out.mkdir();env,origin=helper();ignored=env['_compare_ignored'];build=env['_is_build_stage'];nested,nested_sources=scope_objects()
 layout=load(HERE/'named-layout-readback.json');alias_by_path={side:{x['target']['path']:x for x in rows}for side,rows in layout['aliases'].items()};all_role_groups={}
 catalogs={};parts={};units={};counts=collections.Counter();meta_bytes=0;all_rows=[]
 for side,root,digest in [('old',R/'c2-formal-reading/old-source-metadata',OLD),('c3',R/'c3-formal-intake/observed/close-01/received/files/run/merged',C3)]:
  res=checked(root/'results.json',digest);meta_bytes+=(root/'results.json').stat().st_size;by_part={};catalog={}
  for selection in res['parts']:
   path=root/selection['resultPath'];p=checked(path,selection['sha256']);meta_bytes+=path.stat().st_size;name=(selection['machine']+'/'if build(p['stage'])else'')+p['id'];assert name not in by_part
   record={'part':p['id'],'machine':selection['machine'],'stage':p['stage'],'metadata':selection['resultPath'],'part_sha256':selection['sha256']};inventory={x['path']:x for x in p['artifacts']};assert len(inventory)==len(p['artifacts'])
   by_part[name]={'counts':p['counts'],'rows':{c(x['key']):x for x in p['rows']},'files':{k:x for k,x in inventory.items()if not ignored(k)},'source':record};bindings=collections.defaultdict(list);prefix_owners=collections.defaultdict(set);directory_roles=collections.defaultdict(list)
   def bind(ref,kind,owner,pointer,entry=None,phase=None):
    assert inventory[ref['path']]==ref
    item={'kind':kind,'owner':owner,'pointer':pointer}
    if entry is not None:item['entry']=entry
    if phase is not None:item['phase']=phase
    bindings[ref['path']].append(item)
    match=re.match(r'^(input-\d+)/',ref['path'])
    if match:prefix_owners[match[1]].add(c(owner))
   for i,row in enumerate(p['rows']):
    owner={k:row['key'][k]for k in('group','input')}
    for n,refpath in enumerate(row['witnesses']):bind(inventory[refpath],'row_witness',owner,f'/rows/{i}/witnesses/{n}',entry={'kind':row['key']['kind'],'name':row['key']['name']})
   for i,run in enumerate(p['proofRuns']):
    owner=run['key'];entry=run['entry']
    if run['final']is not None:bind(run['final'],'proof_final',owner,f'/proofRuns/{i}/final',entry=entry)
    for j,phase in enumerate(run['rounds']):
     for field,ref in phase.items():
      if isinstance(ref,dict)and set(('path','bytes','sha256'))<=set(ref):
       bind(ref,'proof_round',owner,f'/proofRuns/{i}/rounds/{j}/{field}',entry=entry,phase={'round':phase['round'],'field':field})
       if field in('queries','certificates'):directory_roles[str(PurePosixPath(ref['path']).parent)+'/'].append({'owner':owner,'entry':entry,'phase':{'round':phase['round'],'field':field},'index_reference':ref,'pointer':f'/proofRuns/{i}/rounds/{j}/{field}'})
   child_by_prefix=collections.defaultdict(list)
   for i,cmd in enumerate(p['commandExits']):
    owner=cmd['key'];argv=cmd['argv'];child={'pointer':f'/commandExits/{i}','key':owner,'executable':Path(argv[0]).name,'switches':[x for x in argv[1:]if x.startswith('--')],'exit':cmd['exit']}
    for arg in argv:
     for match in re.finditer(r'(?:^|/)(input-\d+)(?:/|$)',arg):
      prefix=match.group(1)
      if set(owner)=={'group','input'}:prefix_owners[prefix].add(c(owner));child_by_prefix[prefix].append(child)
    for field in('artifact','stdout','stderr'):
     if isinstance(cmd.get(field),dict):bind(cmd[field],'child_'+field,owner,f'/commandExits/{i}/{field}')
   for prefix,owners in prefix_owners.items():
    assert len(owners)==1,(side,name,prefix,owners)
    if p['stage']=='surface-all':assert json.loads(next(iter(owners)))==p['keys'][int(prefix.removeprefix('input-'))]
   for directory,refs in directory_roles.items():all_role_groups[side+':'+name+':'+directory]={'side':side,**record,'directory':directory,'role_references':refs}
   for filename,ref in inventory.items():
    if ignored(filename):continue
    prefix_match=re.match(r'^(input-\d+)/(.*)$',filename);nested_match=re.match(r'^(data/desugar/surface-check/surface-all-\d+/input-\d+)/(.*)$',filename)
    owner=None;address=None;owner_basis=None;child=[]
    if p['stage']=='named-final'and filename in alias_by_path[side]:
     alias=alias_by_path[side][filename];owner=alias['key'];address=['named-program-report',owner['group'],owner['input'],'original-program-final'];owner_basis='fixed alias generator AST plus original scope and proof final in first-ordered actual parts';bindings[filename].append({'kind':'named_program_final_json_view','owner':owner,'source_part':alias['source_part'],'source_part_sha256':alias['source_part_sha256'],'final':alias['source_final'],'target_sha_reproduced':alias['target_bytes_reproduced_and_sha_checked']})
    elif p['stage']=='surface-all'and prefix_match and prefix_match[1]in prefix_owners:
     prefix,suffix=prefix_match.groups();owner=json.loads(next(iter(prefix_owners[prefix])));address=['surface-all',owner['group'],owner['input'],suffix];owner_basis='exact row/proof/child metadata binding, validated against part.keys ordinal';child=child_by_prefix[prefix]
    elif p['stage']=='named-final'and nested_match:
     prefix,suffix=nested_match.groups();binding=nested.get((side,p['id'],prefix))
     if binding:
      owner=binding['key'];address=['named-final-surface',owner['group'],owner['input'],suffix];owner_basis='raw nested scope.key and scoped batch report reference'
    elif bindings.get(filename):
     owners={c(x['owner'])for x in bindings[filename]}
     if len(owners)==1:
      owner=json.loads(next(iter(owners)));address=['specific-unit-reference',p['id'],owner['group'],owner['input'],filename];owner_basis='exact row/proof/child field reference'
    if address is None and p['stage']!='surface-all'and not nested_match:
     assert len(p['keys'])==1;owner=p['keys'][0];address=['specific-plan-unit',p['id'],filename];owner_basis='specific fixed plan unit, selected artifact inventory and stage command'
    if address is None:address=['unresolved-unit-output',p['id'],filename]
    item={'side':side,**record,'path':filename,'bytes':ref['bytes'],'sha256':ref['sha256'],'owner':owner,'owner_binding':owner_basis,'placement_address':address,'explicit_role_references':bindings.get(filename,[]),'children':child,'specific_unit':p['id']if p['stage']!='surface-all'else None,'proof_role_groups':[side+':'+name+':'+d for d in directory_roles if filename.startswith(d)],'payload_semantics_read':False}
    identifier=side+':'+name+':'+filename;catalog[identifier]=item
  catalogs[side]=catalog;parts[side]=by_part
 # named-final input trees are exact copies of the selected surface parts.
 mirror_count=collections.Counter()
 for side,catalog in catalogs.items():
  for ident,item in catalog.items():
   match=re.match(r'^data/desugar/surface-check/(surface-all-\d+)/(input-\d+/.+)$',item['path'])if item['stage']=='named-final'else None
   if match:
    original_id=side+':'+match[1]+':'+match[2];original=catalog[original_id];assert(item['bytes'],item['sha256'])==(original['bytes'],original['sha256'])
    item['mirror_of']=original_id;item['explicit_role_references']=[dict(x,source_artifact=original_id)for x in original['explicit_role_references']];item['proof_role_groups']=original['proof_role_groups'];item['children']=[dict(x,source_artifact=original_id)for x in original['children']];mirror_count[side]+=1
 # This is the independent raw candidate universe, not the final raw list after timing normalization.
 semantic={side:collections.defaultdict(list)for side in catalogs}
 for side,catalog in catalogs.items():
  for ident,item in catalog.items():semantic[side][c(item['placement_address'])].append(ident)
 status_counts=collections.Counter();role_counts=collections.Counter();representatives={};rows=0;files=0;parts_common=0;one=0;changed=0;same=0;two_bytes=0
 def endpoint(side,name,path):
  ident=side+':'+name+':'+path;item=catalogs[side][ident];other='c3'if side=='old'else'old';candidates=semantic[other].get(c(item['placement_address']),[]);equal=[k for k in candidates if (catalogs[other][k]['bytes'],catalogs[other][k]['sha256'])==(item['bytes'],item['sha256'])]
  if item['owner_binding']is None:status='unresolved_specific_unit_or_nested_owner'
  elif equal:status='exact_content_preserved_same_bound_owner_role'
  elif candidates:status='same_bound_owner_role_payload_changed_unread'
  else:status='bound_owner_role_without_counterpart'
  return {'artifact':ident,'owner':item['owner'],'owner_binding':item['owner_binding'],'placement_address':item['placement_address'],'explicit_role_reference_count':len(item['explicit_role_references']),'child_binding_count':len(item['children']),'proof_role_groups':item['proof_role_groups'],'mirror_of':item.get('mirror_of'),'counterparts':candidates,'exact_content_counterparts':equal,'status':status}
 target=args.out/'raw-candidates.jsonl.gz'
 with target.open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for name,left in parts['old'].items():
   if name not in parts['c3']:continue
   right=parts['c3'][name];parts_common+=1;rows+=len(left['rows'].keys()|right['rows'].keys())
   for path in sorted(left['files'].keys()|right['files'].keys()):
    files+=1;a=left['files'].get(path);b=right['files'].get(path)
    if a is not None and b is not None and(a['bytes'],a['sha256'])==(b['bytes'],b['sha256']):same+=1;continue
    if a is None or b is None:one+=1
    else:changed+=1;two_bytes+=a['bytes']+b['bytes']
    ends={side:endpoint(side,name,path)for side,ref in [('old',a),('c3',b)]if ref is not None};signature=tuple((side,z['status'])for side,z in ends.items());status_counts[str(signature)]+=1
    for side,z in ends.items():role_counts[z['status']]+=1
    pair={'part':name,'path':path,'left':None if a is None else[a['bytes'],a['sha256']],'right':None if b is None else[b['bytes'],b['sha256']],'endpoints':ends,'compares_different_bound_owners':len(ends)==2 and ends['old']['owner']is not None and ends['c3']['owner']is not None and ends['old']['owner']!=ends['c3']['owner'],'semantic_attribution_complete':all(z['status']=='exact_content_preserved_same_bound_owner_role'for z in ends.values()),'designer_acceptance':False}
    gzline(out,pair)
    repkey=tuple((side,z['status'],z['placement_address'][0],re.sub(r'\d+','#',PurePosixPath(path).name))for side,z in ends.items())
    if repkey not in representatives:representatives[repkey]=pair
 for side,catalog in catalogs.items():
  with(args.out/(side+'-artifact-bindings.jsonl.gz')).open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
   for ident,item in catalog.items():gzline(out,{'id':ident,**item})
 with(args.out/'proof-role-groups.jsonl.gz').open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for ident,group in all_role_groups.items():gzline(out,{'id':ident,**group})
 # Attribute every part-local row difference to its global keyed continuation.
 globalrows={side:{}for side in parts}
 for side,pp in parts.items():
  for pname,part in pp.items():
   if part['source']['stage']!='surface-all':continue
   for i,(key,row)in enumerate(part['rows'].items()):
    assert key not in globalrows[side];globalrows[side][key]={'row':row,'part':pname,'source':part['source'],'pointer':'/rows/'+str(i)}
 correspondences={}
 for inp,oldname,newname in [('testdata/eval/k1-opaque','impl:8091','impl:8094'),('testdata/packages/package-visibility-root','impl:4901','impl:4904')]:
  oldkey=c({'group':'golden','input':inp,'kind':'implementation','name':oldname});newkey=c({'group':'golden','input':inp,'kind':'implementation','name':newname});correspondences['old',oldkey]=newkey;correspondences['c3',newkey]=oldkey
 diagnosed={c(x['key'])for x in load(HERE/'diagnostic-source-readback.json')['rows']}
 limit_keys={c({'group':x['entry_key']['input'][0],'input':x['entry_key']['input'][1],'kind':'program','name':None})for x in load(HERE/'shared-limits-attribution.json')['shared_assessment_changes']}
 rowdiffs=0;delegated_rowdiffs=0;rowcauses=collections.Counter();global_changes=set()
 def row_endpoint(side,key,pname):
  if key not in globalrows[side]:
   part=parts[side][pname];return {'global_source':part['source'],'global_pointer':'/rows/'+str(list(part['rows']).index(key)),'cause':'specific_non_surface_row_delegated','changed_judgment_fields':'independent non-surface reader','responsible_reader':'release_evidence','semantic_complete':False}
  own=globalrows[side][key];other='c3'if side=='old'else'old';otherkey=correspondences.get((side,key),key);counterpart=globalrows[other].get(otherkey)
  if counterpart is None:
   assert side=='c3';cause='new_C3_planned_row';changed=[]
  else:
   changed=[f for f in('rust','lean','batch','comparison','reason','proof')if own['row'][f]!=counterpart['row'][f]]
   if not changed:cause='same_global_judgment_fields'
   elif changed==['rust']:
    assert key in diagnosed;cause='source_heading_comment_position_change';global_changes.add(key)
   elif changed==['proof']:
    assert key in limit_keys;cause='same_queries_lower_operations_above_count';global_changes.add(key)
   else:raise ValueError(('unexplained row judgment',side,key,changed))
  if otherkey!=key:cause='two_explicit_implementation_identity_correspondences'
  return {'global_source':own['source'],'global_pointer':own['pointer'],'other_global_source':None if counterpart is None else counterpart['source'],'other_global_pointer':None if counterpart is None else counterpart['pointer'],'other_key':None if counterpart is None else json.loads(otherkey),'cause':cause,'changed_judgment_fields':changed}
 with(args.out/'part-local-row-attribution.jsonl.gz').open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as out:
  for pname,left in parts['old'].items():
   if pname not in parts['c3']:continue
   right=parts['c3'][pname]
   for key in sorted(left['rows'].keys()|right['rows'].keys()):
    a,b=left['rows'].get(key),right['rows'].get(key)
    if a==b:continue
    endpoints={side:row_endpoint(side,key,pname)for side,x in [('old',a),('c3',b)]if x is not None}
    for x in endpoints.values():rowcauses[x['cause']]+=1
    gzline(out,{'part':pname,'key':json.loads(key),'left_sha256':None if a is None else sha(c(a).encode()),'right_sha256':None if b is None else sha(c(b).encode()),'endpoints':endpoints,'raw_witness_payload_attribution_separate':True,'judgment_change_attributed':not any(z['cause']=='specific_non_surface_row_delegated'for z in endpoints.values()),'designer_acceptance':False});rowdiffs+=1
    delegated_rowdiffs+=any(z['cause']=='specific_non_surface_row_delegated'for z in endpoints.values())
 assert rowdiffs==89152 and len(global_changes)==355
 shape=load(R/'c3-acceptance/comparison-input-shape.json')['counts'];assert(parts_common,rows,files,one,changed,same,two_bytes)==tuple(shape[k]for k in('parts','rows','files','oneSidedFiles','twoSidedChangedFiles','sameFileFingerprint','twoSidedReadBytes'))
 summary={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','old_results_sha256':OLD,'c3_results_sha256':C3,'source_pure_helpers':origin,'selected_part_bytes_read':meta_bytes,'shape':{'common_parts':parts_common,'part_local_rows':rows,'files':files,'same_fingerprint':same,'one_sided':one,'two_sided_changed':changed,'two_sided_bytes':two_bytes},'matches_parent_shape':True,'all_raw_candidates':one+changed,'binding_artifacts':{side:len(x)for side,x in catalogs.items()},'exact_named_tree_mirrors':dict(mirror_count),'proof_role_groups':len(all_role_groups),'named_aliases_bound':{k:len(v)for k,v in alias_by_path.items()},'nested_scope_sources':nested_sources,'nested_raw_scope_owners':dict(collections.Counter(x[0]for x in nested)),'endpoint_statuses':dict(role_counts),'pair_statuses':dict(status_counts),'representatives':list(representatives.values()),'part_local_row_differences_indexed':rowdiffs,'part_local_row_differences_attributed':rowdiffs-delegated_rowdiffs,'non_surface_row_differences_delegated':delegated_rowdiffs,'global_judgment_changes_attributed':len(global_changes),'row_endpoint_causes':dict(rowcauses),'formal_raw_received':False,'timingOnly_determined':False,'meaning_differences_unexplained':'payload changed/unbound cases remain explicitly pending; final raw subset is not received','all_semantic_differences_attributed':False,'designer_acceptance':False}
 with(args.out/'summary.json').open('x')as f:json.dump(summary,f,ensure_ascii=False,indent=2);f.write('\n')
 print(c({k:v for k,v in summary.items()if k not in('representatives','pair_statuses')}))
if __name__=='__main__':main()
