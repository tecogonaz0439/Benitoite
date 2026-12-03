#!/usr/bin/env python3
"""既存compareのexecute/summary/probe_valuesで、用意した短い対照だけを採る。ビルドしない。"""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import sys
import time

HERE=Path(__file__).resolve().parent


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,required=True)
    parser.add_argument('--build-root',type=Path)
    parser.add_argument('--phase',choices=('pilot','controls','scale','profile'),required=True)
    parser.add_argument('--samples',type=int,choices=(1,2,3))
    parser.add_argument('--state',choices=('before','after'))
    parser.add_argument('--case',default='official-256')
    parser.add_argument('--repeats',type=int,default=8,choices=range(1,17))
    parser.add_argument('--out',type=Path,required=True)
    args=parser.parse_args()
    plan=json.loads((HERE/'plan.json').read_text())
    compare_dir=args.repo.resolve()/'tools/bench/compare'
    if sha((compare_dir/'run.py').read_bytes())!=plan['runner_sha256']:
        raise SystemExit('共通compareのrun.pyが固定した世代と異なる')
    if sha((compare_dir/'timing_probe.rs').read_bytes())!=plan['probe_source_sha256']:
        raise SystemExit('timing probeのソースが固定した世代と異なる')
    build_root=(args.build_root or Path(plan['default_build_root'])).resolve()
    builds={}
    for state,build in plan['states'].items():
        builds[state]=dict(build)
        for key in ('binary','probe'):
            path=build_root/build[key]
            if not path.is_file() or sha(path.read_bytes())!=build[key+'_sha256']:
                raise SystemExit('既存warm releaseの指紋が異なる: '+state+'/'+key)
            builds[state][key]=str(path)
    for item in plan['inputs']:
        if sha((HERE/item['file']).read_bytes())!=item['sha256']:
            raise SystemExit('事前入力の指紋が異なる: '+item['id'])
    sys.path.insert(0,str(compare_dir))
    spec=importlib.util.spec_from_file_location('benitoite_compare_run',compare_dir/'run.py')
    bench=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bench)
    args.out.mkdir(parents=True,exist_ok=False)
    phase_start=time.monotonic()
    count=0
    records=[]
    def invoke(item,state,mode,warmup=False,round_no=None):
        nonlocal count
        remaining=plan['phase_budget_seconds']-(time.monotonic()-phase_start)
        if remaining<=0:
            raise RuntimeError('短い対照の20秒の上限に達した。範囲を広げず停止する')
        input_file=(HERE/item['file']).resolve()
        command=([builds[state]['binary'],'check','--diagnostics=json',str(input_file)] if mode=='cli'
                 else [builds[state]['probe'],str(input_file),'check'])
        result=bench.execute(command,min(plan['command_timeout_seconds'],remaining))
        count+=1
        prefix=f'{count:03d}-{item["id"]}-{state}-{mode}'
        (args.out/(prefix+'.stdout')).write_text(result['stdout'])
        (args.out/(prefix+'.stderr')).write_text(result['stderr'])
        record=dict(case=item['id'],state=state,commit=builds[state]['commit'],mode=mode,
            warmup=warmup,round=round_no,command=command,seconds=result['seconds'],status=result['status'],
            stdout_file=prefix+'.stdout',stderr_file=prefix+'.stderr',verified=False)
        records.append(record)
        if result['status']!=0 or result['stderr']:
            raise RuntimeError('対照が正常に検査されなかった: '+prefix)
        if mode=='cli':
            if result['stdout']:
                raise RuntimeError('CLIの出力が固定した空出力と異なる: '+prefix)
        else:
            metrics=bench.probe_values(result,('load_parse','reparse','resolve','typeck','errors'))
            if metrics['errors']!=0:
                raise RuntimeError('probeの検査エラーが0でない: '+prefix)
            record['metrics']=metrics
        record['verified']=True
        return record
    metadata=dict(phase=args.phase,builds=builds,plan_sha256=sha((HERE/'plan.json').read_bytes()),
        os=platform.platform(),python=platform.python_version(),load_average_start=list(os.getloadavg()),
        compare_execute=str(compare_dir/'run.py'),io='BENITOITE_DEV_IO_MODE=direct',
        inherited_diagnostic_environment={k:v for k,v in os.environ.items() if k.startswith('BENITOITE_DEV_')},
        formal_benchmark=False,profile_only=args.phase=='profile',
        note='検証段の単発probeと正式CLI5標本は別。新しい対照も正式shortへ合算しない。')
    try:
        if args.phase=='profile':
            if not args.state:
                raise RuntimeError('profileには--stateが必要')
            item=next(i for i in plan['inputs'] if i['id']==args.case)
            for n in range(args.repeats):
                invoke(item,args.state,'cli',round_no=n)
        else:
            control=next(i for i in plan['inputs'] if i['id']=='official-0')
            for state in ('before','after'):
                for mode in ('cli','probe'):
                    invoke(control,state,mode,warmup=True)
            selected=[i for i in plan['inputs'] if i['phase']==args.phase]
            for n in range(args.samples or plan['rounds'][args.phase]):
                order=('before','after') if n%2==0 else ('after','before')
                for item in selected:
                    for state in order:
                        for mode in ('cli','probe'):
                            invoke(item,state,mode,round_no=n)
        metadata['status']='completed'
    except Exception as error:
        metadata['status']='failed'
        metadata['error']=str(error)
    finally:
        metadata['wall_seconds']=time.monotonic()-phase_start
        metadata['load_average_end']=list(os.getloadavg())
        metadata['records']=records
        summaries=[]
        for item in plan['inputs']:
            for state in ('before','after'):
                for mode in ('cli','probe'):
                    selected=[r for r in records if r['verified'] and not r['warmup'] and r['case']==item['id'] and r['state']==state and r['mode']==mode]
                    if not selected:
                        continue
                    entry=dict(case=item['id'],state=state,mode=mode,wall=bench.summary([r['seconds'] for r in selected]))
                    if mode=='probe':
                        entry['metrics']={key:bench.summary([r['metrics'][key] for r in selected]) for key in ('load_parse','reparse','resolve','typeck')}
                    summaries.append(entry)
        metadata['summaries']=summaries
        (args.out/'result.json').write_text(json.dumps(metadata,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(status=metadata['status'],records=len(records),wall_seconds=metadata['wall_seconds'],formal_benchmark=False),ensure_ascii=False))
    return 0 if metadata['status']=='completed' else 1


if __name__=='__main__':
    raise SystemExit(main())
