#!/usr/bin/env python3
"""既存合成fixtureに副次ログを足し、実part/merge/verify/compare読者を使う。外部起動なし。"""
import argparse
import ast
import hashlib
import io
import json
from pathlib import Path
import runpy
import shutil
import sys
import tempfile
from contextlib import redirect_stdout
from unittest.mock import patch


def main():
    p = argparse.ArgumentParser()
    p.add_argument('--source', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    args = p.parse_args()
    if args.out.exists():
        raise SystemExit('existing output refused')
    raw = args.source.read_bytes()
    repo = next(parent for parent in args.source.resolve().parents
                if (parent / "scripts/check/formal_interval.py").is_file())
    sys.path.insert(0, str(repo/'scripts/check'))
    checks = []
    def no_process(*a, **k):
        raise AssertionError('external command is forbidden in this review')
    with patch('subprocess.Popen', side_effect=no_process), patch('subprocess.run',side_effect=no_process), \
         tempfile.TemporaryDirectory(prefix='watch-artifact-review-') as temporary:
        api = runpy.run_path(str(args.source),run_name='independent_artifact_review')
        tree = ast.parse(raw)
        fixture = next(n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='_test_merge')
        # fixture作成だけを使い、元の合成対照を実行したとは報告しない。
        cut = next(i for i,n in enumerate(fixture.body) if isinstance(n,ast.Assign)
                   and any(isinstance(t,ast.Name) and t.id=='merged' for t in n.targets))
        fixture.body = fixture.body[:cut] + [ast.Return(value=ast.Call(func=ast.Name(id='locals',ctx=ast.Load()),args=[],keywords=[]))]
        ast.fix_missing_locations(fixture)
        api['_test_generation']=lambda *a:None
        api['_test_preparation']=lambda *a:None
        exec(compile(ast.Module(body=[fixture],type_ignores=[]),'<fixture setup only>','exec'),api)
        root=Path(temporary)/'left';root.mkdir()
        with redirect_stdout(io.StringIO()):
            local=api['_test_merge'](root)
        sidecar=root/local['first']['id']/'command-0000.outcome.log'
        original=b'{"version":1,"osExit":{"code":0,"signal":null},"monitorExit":{"code":0,"signal":null,"timedOut":false},"reason":null}\n'
        sidecar.write_bytes(original)
        part=local['parts'][0]
        part['artifacts'].append(api['_reference'](sidecar.parent,sidecar))
        selection=local['write_part'](part)
        selections=[selection,local['selections'][1]]
        merge=lambda:api['_merge'](local['plan_path'],local['bundle'],root,selections,local['judgment'])
        merged=merge();api['_write'](root/'results.json',merged)
        checks.append(dict(id='part-merge-retain-sidecar-reference',matched=any(
            a['path'].endswith('/command-0000.outcome.log') and a['sha256']==hashlib.sha256(original).hexdigest()
            for a in merged['artifacts'])))
        checks.append(dict(id='verify-rereads-sidecar',matched=api['_verify'](local['plan_path'],local['bundle'],root)==merged))
        def refused(label,action):
            try:
                action()
                checks.append(dict(id=label,matched=False,error='accepted'))
            except (ValueError,OSError) as error:
                checks.append(dict(id=label,matched=True,error=str(error).replace(str(root),'<fixture>')))
        sidecar.unlink();refused('missing-sidecar-rejected',merge)
        sidecar.write_bytes(original.replace(b'"code":0',b'"code":7',1));refused('changed-sidecar-sha-rejected',merge)
        sidecar.write_bytes(original)
        extra=sidecar.with_name('unrecorded.outcome.log');extra.write_bytes(b'{}\n')
        refused('unrecorded-sidecar-rejected',merge);extra.unlink()
        # 意味の比較は既存の.log規則で除外。原指紋と合成のartifactには残す。
        right=Path(temporary)/'right';shutil.copytree(root,right)
        other=right/local['first']['id']/'command-0000.outcome.log';other.write_bytes(original.replace(b'"code":0',b'"code":7',1))
        otherpart=api['_read'](other.parent/'part.json')
        otherpart['artifacts'][-1]=api['_reference'](other.parent,other)
        api['_write'](other.parent/'part.json',otherpart)
        otherselection=json.loads(json.dumps(selection));ref=api['_reference'](right,other.parent/'part.json')
        otherselection['sha256']=ref['sha256'];otherselection['attempts'][0].update(ref)
        result=api['_merge'](right/'execution-plan.json',right/'bundle',right,[otherselection,local['selections'][1]],local['judgment'])
        api['_write'](right/'results.json',result)
        report=api['_compare_results'](root,right)
        checks.append(dict(id='semantic-compare-excludes-outcome-log',matched=not report['differences'] and not report['raw']))
        for label,raw_code,stop in [('normal-json',0,None),('watch-error',0,'process-tree RSS watch failed: permission denied')]:
            directory=Path(temporary)/label;directory.mkdir()
            def child(launcher,cwd,env,stream,timeout,limit):
                stream.write(b'{"value":1}\n')
                api['_RESOURCE_USE'].child_exit=dict(code=raw_code,signal=None)
                return (2 if stop else raw_code,None,False),None,stop
            children=[]
            with patch.dict(api['_execute'].__globals__,{'_run_child':child}):
                status=api['_execute'](directory,dict(group='fixture',input=label),['fixture'],3,children,env={})
            stdout=(directory/'command-0000.log').read_bytes()
            outcome=api['_read'](directory/'command-0000.outcome.log')
            checks.append(dict(id=label+'-stdout-and-outcome',matched=(
                stdout==(b'{"value":1}\n' if stop is None else b'{"value":1}\n\nformal plan: '+stop.encode()+b'\n')
                and outcome==dict(version=1,osExit=dict(code=raw_code,signal=None),monitorExit=dict(status),reason=stop))))
    doc=dict(source_sha256=hashlib.sha256(raw).hexdigest(),cases=checks,count=len(checks),matched=sum(x['matched'] for x in checks),
             product_or_child_or_SSH_or_Git_execution=False,scope='synthetic fixture; actual part/merge/verify/compare functions')
    args.out.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(count=doc['count'],matched=doc['matched'])))


if __name__=='__main__':
    main()
