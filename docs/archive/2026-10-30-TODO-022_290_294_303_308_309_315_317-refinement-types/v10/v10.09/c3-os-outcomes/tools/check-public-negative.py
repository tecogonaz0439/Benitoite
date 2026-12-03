#!/usr/bin/env python3
"""公開コピーの負の対照。共有原本は変えず、派生票の再署名だけで誤受理しないことを確かめる。"""
import argparse
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys

fp=lambda b:dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
dump=lambda x:(json.dumps(x,ensure_ascii=False,indent=2)+'\n').encode()


def main():
    p=argparse.ArgumentParser();p.add_argument('--public',type=Path,required=True);p.add_argument('--shared',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    if a.output.exists():raise ValueError('対照は新規先')
    a.output.mkdir();results=[]
    access_path=a.shared/'artifact_access.py';spec=importlib.util.spec_from_file_location('shared_artifact_access',access_path);access=importlib.util.module_from_spec(spec);spec.loader.exec_module(access)
    shared=access.Objects(a.shared.resolve(),json.loads((a.shared/'source-index.json').read_bytes()))
    def reading(root,name,change):
        index=json.loads((root/'reading-index.json').read_bytes());ref=next(r for r in index['files'] if r['path']=='reading/'+name+'.gz')
        raw=gzip.decompress((root/ref['path']).read_bytes());doc=json.loads(raw);change(doc)
        raw=dump(doc);data=gzip.compress(raw,mtime=0);(root/ref['path']).write_bytes(data);ref['normalized']=fp(raw);ref['compressed']=fp(data)
        (root/'reading-index.json').write_bytes(dump(index))
        if name=='summary.json':(root/'summary.json').write_bytes(raw)
    def seal(root):
        files=[dict(path=p.relative_to(root).as_posix(),**fp(p.read_bytes())) for p in sorted(root.rglob('*')) if p.is_file() and p.name!='manifest.json']
        (root/'manifest.json').write_bytes(dump(dict(files=files,file_count=len(files),file_bytes=sum(p['bytes'] for p in files))))
    def count(doc):doc['direct_command_outcomes']=6450
    def coverage(doc):doc.pop()
    def copied(doc):
        # 内容が同じ正常0の別記録への誤った参照でも、配置対応は一致しない。
        row=next(r for r in doc if r['classification']=='normal-zero');row['same_as']='run/merged/at-runtime-0000/command-0000.outcome.log'
    def verdict(doc):doc[0]['classification']='normal-zero'
    def acceptance(doc):doc['whole_formal_acceptance']=True
    cases=[('summary-count','summary.json',count),('missing-direct-child','direct-records.json',coverage),('wrong-copy-origin','copied-records.json',copied),('nonzero-relabelled','nonzero-contracts.json',verdict),('acceptance-expanded','summary.json',acceptance),('wrong-candidate',None,None)]
    for label,name,change in cases:
        base=a.output/label;base.mkdir();root=base/'c3-os-outcomes';shutil.copytree(a.public,root);(base/'current-readback-b34f50226').symlink_to(a.shared.resolve(),target_is_directory=True)
        if label=='wrong-candidate':
            refs=json.loads((root/'references.json').read_bytes());ref=refs['refs']['intake/manifest.json']
            raw=shared.get(ref['public'].removeprefix('../current-readback-b34f50226/'));doc=json.loads(raw);doc['candidate']='402196448c447c2a952fa4c4cf8ba919f45cec18'
            raw=dump(doc);compressed=gzip.compress(raw,mtime=0);relative='evidence/wrong-candidate.json.gz';(root/relative).write_bytes(compressed)
            ref.update(public=relative,normalized=fp(raw),compressed=fp(compressed),storage='synthetic-local')
            (root/'references.json').write_bytes(dump(refs))
        else:reading(root,name,change)
        seal(root)
        run=subprocess.run([sys.executable,'-B',str(root/'verify.py'),str(root)],capture_output=True)
        results.append(dict(case=label,expected='reject',exit=run.returncode,matched=run.returncode!=0,reason=run.stderr.decode(errors='replace').strip().splitlines()[-1] if run.stderr else ''))
    result=dict(negative_controls=len(results),all_matched=all(r['matched'] for r in results),cases=results,shared_originals_modified=False,product_or_ssh_executions=0)
    (a.output/'results.json').write_bytes(dump(result));print(json.dumps(result,ensure_ascii=False))
    shared.close()
    if not result['all_matched']:raise SystemExit(1)


if __name__=='__main__':main()
