#!/usr/bin/env python3
"""非表層の実argv・終了・行・道具と、その起動台本の旧新Git原本を読む。"""
import ast
import collections
import hashlib
import json
import os
from pathlib import Path
import subprocess

HERE=Path(__file__).resolve().parent
REPO=Path.cwd()
OLD='e8e88b8d6462f0cf34307f69dd199d6bb4b3d150'
C3='b34f502269fa717c98150c05cc792f2a10e42012'

def sha(raw):return hashlib.sha256(raw).hexdigest()
def save(path,doc):path.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n')
def git(*args):return subprocess.check_output(['git','--no-optional-locks','-C',str(REPO),*args],env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
def build(stage):return stage.startswith('build-') or stage in ('lean-build','proof-rust-build')
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def differences(a,b,path=''):
    if type(a)!=type(b):return [dict(pointer=path,old=a,c3=b)]
    if isinstance(a,dict):
        out=[]
        for k in sorted(a.keys()|b.keys()):
            if k not in a or k not in b:out.append(dict(pointer=path+'/'+k,old=a.get(k),c3=b.get(k),presence_changed=True))
            else:out.extend(differences(a[k],b[k],path+'/'+k))
        return out
    if isinstance(a,list):
        if len(a)!=len(b):return [dict(pointer=path,old=a,c3=b)]
        return [r for i,(x,y)in enumerate(zip(a,b)) for r in differences(x,y,path+'/'+str(i))]
    return [] if a==b else [dict(pointer=path,old=a,c3=b)]


def normalize(argv,part):
    replacements={}
    outer=part['command']
    for flag,token in [('--output','$PART'),('--input','$BUNDLE'),('--plan','$PLAN')]:
        if flag in outer:replacements[outer[outer.index(flag)+1]]=token
    # 実票の入力先から同じcheckoutの根を確定する。内部のtarget-dirの差は消さない。
    source=outer[outer.index('--input')+1]
    root=source.split('/target/',1)[0]
    replacements[root]='$REPO'
    normalized=[]
    for arg in argv:
        for old,token in sorted(replacements.items(),key=lambda x:len(x[0]),reverse=True):
            if arg==old or arg.startswith(old+'/'):
                arg=token+arg[len(old):];break
        normalized.append(arg)
    return normalized


def main():
    parts=json.loads((HERE/'parts.json').read_bytes()); rows=[];script_names=set();binding=[];machine_counts={}
    for side,catalog in parts.items():
        machine_counts[side]=dict(collections.Counter((x['machine']+' / '+('build'if build(x['part']['stage'])else'comparison'))for x in catalog.values()))
        producers={}
        for name,item in catalog.items():
            p=item['part']
            if build(p['stage']):
                producer='answer_proof_queries'if p['stage']=='proof-rust-build'else'benitoite'if p['stage']=='build-cli'else p['stage'].removeprefix('build-')
                for tool in p['toolArtifacts']:
                    if p['stage']=='lean-build' and tool['name']not in ('lake','python3','cargo','rustc') or tool['name']==producer:
                        producers[item['machine'],tool['name']]=dict(part=name,sha256=tool['sha256'])
        for name,item in catalog.items():
            p=item['part']
            if build(p['stage']):continue
            for tool in p['toolArtifacts']:
                key=item['machine'],tool['name']
                if key in producers:
                    assert tool['sha256']==producers[key]['sha256']
                    binding.append(dict(side=side,part=name,machine=item['machine'],tool=tool['name'],producer=producers[key]['part'],sha256=tool['sha256']))
    for name in sorted(parts['old'].keys()|parts['c3'].keys()):
        pair={s:parts[s].get(name)for s in parts}
        if any(v is None for v in pair.values()):
            item=pair['old'];rows.append(dict(part=name,category='old-only machine build',old=dict(machine=item['machine'],stage=item['part']['stage'],part_sha256=item['part_sha256'],commands=item['part']['commandExits']),c3=None,semantic_complete=False));continue
        old,new=[pair[s]['part']for s in ['old','c3']]
        assert old['id']==new['id'] and old['stage']==new['stage']
        argv={s:[normalize(x['argv'],pair[s]['part'])for x in pair[s]['part']['commandExits']]for s in pair}
        source=[]
        for side,p in [('old',old),('c3',new)]:
            for cmd in p['commandExits']:
                script_names.update(x for x in cmd['argv']if x.startswith(('formal/','scripts/'))and x.endswith(('.py','.sh')))
        rows.append(dict(part=name,category='machine build'if build(old['stage'])else'comparison',old_machine=pair['old']['machine'],c3_machine=pair['c3']['machine'],
            old_part_sha256=pair['old']['part_sha256'],c3_part_sha256=pair['c3']['part_sha256'],
            fixed_unit_fields_equal=all(old[k]==new[k]for k in ['id','stage','first','last','keys','rowKeys','expected']),
            actual_argv_after_exact_recorded_root_substitution=argv,argv_contract_equal=argv['old']==argv['c3'],
            part_exit_equal=old['exit']==new['exit'],child_exits_equal=[x['exit']for x in old['commandExits']]==[x['exit']for x in new['commandExits']],
            counts_equal=old['counts']==new['counts'],row_differences=differences(old['rows'],new['rows']),
            old_artifacts=len(old['artifacts']),c3_artifacts=len(new['artifacts']),semantic_complete=False))
    script_names.add('scripts/check/formal_plan.py');sources=[]
    for path in sorted(script_names):
        values={}
        for side,commit in [('old',OLD),('c3',C3)]:
            try:raw=git('show',commit+':'+path)
            except subprocess.CalledProcessError:values[side]=None;continue
            text=raw.decode();parsed=ast.parse(text)if path.endswith('.py')else None
            functions={x.name:sha(ast.dump(x,include_attributes=False).encode())for x in parsed.body if isinstance(x,(ast.FunctionDef,ast.AsyncFunctionDef))}if parsed else {}
            values[side]=dict(commit=commit,bytes=len(raw),sha256=sha(raw),functions=functions)
        changed=[]
        if values['old']and values['c3']:
            changed=[x for x in sorted(values['old']['functions'].keys()|values['c3']['functions'].keys())if values['old']['functions'].get(x)!=values['c3']['functions'].get(x)]
        sources.append(dict(path=path,sides=values,changed_top_level_AST_functions=changed))
    result=dict(candidate=C3,old_head=OLD,scope='surface-all/named-final以外の原partと起動契約。raw本文の差は別途実読する。',parts=rows,machine_counts=machine_counts,
        producer_bindings=binding,source_contracts=sources,comparison_units=70,build_parts=dict(old=28,c3=18),common_parts=88,
        argv_contract_changes=[x['part']for x in rows if x.get('argv_contract_equal')is False],fixed_unit_changes=[x['part']for x in rows if x.get('fixed_unit_fields_equal')is False],
        non_surface_row_changes=[dict(part=x['part'],differences=x['row_differences'])for x in rows if x.get('row_differences')],
        all_raw_semantics_attributed=False,designer_acceptance=False,product_or_remote_execution=False)
    save(HERE/'contracts.json',result)
    print(json.dumps({k:v for k,v in result.items()if k not in ['parts','source_contracts','producer_bindings','non_surface_row_changes']},ensure_ascii=False))


if __name__=='__main__':main()
