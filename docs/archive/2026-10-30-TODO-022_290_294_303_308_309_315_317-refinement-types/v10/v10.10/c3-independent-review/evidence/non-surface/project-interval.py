#!/usr/bin/env python3
"""完了済みrunの大きいJSONを原SHAに結び、全入力の意味欄を限定投影する。実行器は起動しない。"""
import argparse
import collections
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path

RESULTS={'old':'b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359',
         'c3':'5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099'}
FIELDS=('checker','counts','excluded','enumerationComplete','limits','whole','accepted','matched','comparedCount',
        'informativeCount','invalidInput','mode','kind','version','fuel','initialFuel','bodyStops','phaseStops','progress',
        'remainingDefinitions','remainingModules','unproducedBodies','after','acceptanceReasons','mismatches')
HIST=('rangeParams','effectiveProofSteps','proofSteps','outside','returnedInteger','returnedWidths',
      'productionLimit','comparisonLimit','reason','invalidInput')
def sha(raw):return hashlib.sha256(raw).hexdigest()
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
def file_hash(path):
    h=hashlib.sha256();n=0
    with path.open('rb')as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b);n+=len(b)
    return dict(bytes=n,sha256=h.hexdigest())
def fingerprint(value):
    b=canon(value).encode();return dict(canonical_bytes=len(b),canonical_sha256=sha(b))
def descriptor(value):
    out={k:v for k,v in value.items()if k in ('name','module','kind','declaration','rangeParams','params','type','header','implementation','method','effectiveProofSteps')}
    return dict(identity=out,fields={k:fingerprint(v)for k,v in value.items()})
def project(row):
    hist=collections.defaultdict(collections.Counter);stack=[row];nodes=0
    while stack:
        v=stack.pop();nodes+=1
        if isinstance(v,dict):
            for k,x in v.items():
                if k in HIST:hist[k][canon(x)]+=1
                if isinstance(x,(dict,list)):stack.append(x)
        elif isinstance(v,list):stack.extend(x for x in v if isinstance(x,(dict,list)))
    out=dict(identity={k:row[k]for k in ('group','name','input')if k in row},whole_input=fingerprint(row),
        top_fields={k:fingerprint(v)for k,v in row.items()},meaning={k:row[k]for k in FIELDS if k in row},
        semantic_value_histograms={k:[dict(value=json.loads(v),count=n)for v,n in sorted(values.items())]for k,values in hist.items()},object_array_nodes=nodes)
    if isinstance(row.get('definitions'),list):out['definitions']=[descriptor(x)for x in row['definitions']]
    if isinstance(row.get('modules'),list):
        out['modules']=[dict(identity={k:v for k,v in m.items()if k!='definitions'},definitions=[descriptor(x)for x in m.get('definitions',[])])for m in row['modules']]
    if row.get('name')in ('testdata/eval/range-selection-waits.bnt','golden:testdata/eval/range-selection-waits.bnt'):
        out['selected_full_row']=row
    return out


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--old-root',type=Path,required=True);p.add_argument('--c3-root',type=Path,required=True)
    p.add_argument('--request',type=Path,required=True);p.add_argument('--helper',type=Path,required=True);p.add_argument('--out',type=Path,required=True)
    a=p.parse_args();request=json.loads(a.request.read_bytes());assert request['resultsSha256']==RESULTS
    assert not a.out.exists();helper=a.helper.read_bytes();assert sha(helper)==request['helper_sha256']
    spec=importlib.util.spec_from_file_location('fixed_interval_reader',a.helper);reader=importlib.util.module_from_spec(spec);spec.loader.exec_module(reader)
    roots={'old':a.old_root.resolve(),'c3':a.c3_root.resolve()};catalog={}
    for side,root in roots.items():
        raw=(root/'results.json').read_bytes();assert sha(raw)==RESULTS[side];result=json.loads(raw);catalog[side]={}
        for selection in result['parts']:
            path=root/selection['resultPath'];raw=path.read_bytes();assert sha(raw)==selection['sha256'];part=json.loads(raw)
            catalog[side][part['id']]=dict(part=part,path=path.parent,machine=selection['machine'])
    a.out.mkdir(parents=True);receipts=[]
    for ref in request['files']:
        chosen=catalog[ref['side']][ref['part']];part=chosen['part'];inventory={x['path']:x for x in part['artifacts']}
        assert chosen['machine']==ref['machine']
        assert {k:ref[k]for k in ('path','bytes','sha256')}==inventory[ref['path']]
        path=chosen['path']/ref['path'];assert path.resolve().is_relative_to(chosen['path'])and path.is_file()
        before=path.stat();assert file_hash(path)=={k:ref[k]for k in ('bytes','sha256')}
        target=a.out/(ref['sha256']+'.projection.json.gz');count=0;keys=set();row_digest=hashlib.sha256()
        with target.open('xb')as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0)as stream:
            def visit(row):
                nonlocal count
                projected=project(row);key=canon(projected['identity']);assert key not in keys;keys.add(key)
                raw=(canon(dict(ordinal=count,**projected))+'\n').encode();stream.write(raw);row_digest.update(raw);count+=1
            header=reader.array_header(path,'inputs',visit)
        after=path.stat();assert (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)==(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns)
        receipts.append(dict(source=ref,rows=count,header=header,projected_rows_sha256=row_digest.hexdigest(),projection_file=target.name,
            projection=file_hash(target),original_full_bytes_hashed=True,all_original_inputs_parsed=True,
            raw_original_not_copied=True,selected_full_row='range-selection-waits',helper_sha256=sha(helper)))
    index=dict(request_sha256=sha(a.request.read_bytes()),reader_sha256=sha(Path(__file__).read_bytes()),helper_sha256=sha(helper),files=receipts,
        product_execution=False,formal_stage_execution=False,read_only_originals=True,designer_acceptance=False,
        limitation='入力全体の指紋・全意味欄/型/本体の子欄指紋と指定した実値の投影であり、全原JSONの公開コピーではない。')
    (a.out/'index.json').write_text(json.dumps(index,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(files=len(receipts),rows=sum(x['rows']for x in receipts),projection_bytes=sum(x['projection']['bytes']for x in receipts),designer_acceptance=False),ensure_ascii=False))


if __name__=='__main__':main()
