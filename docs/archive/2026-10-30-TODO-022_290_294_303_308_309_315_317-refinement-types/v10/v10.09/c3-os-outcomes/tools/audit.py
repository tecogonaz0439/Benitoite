#!/usr/bin/env python3
"""close受領原本からOS/monitor/正式部分の三層を結ぶ。原因の受理は代行しない。"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path,PurePosixPath
import sys

HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
TREE='498a7086df56c14e50801f92925781d4a398b79f'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
WORKER='e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676'


def require(value,message):
    if not value:raise ValueError(message)


def fp(data):return dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())


def read(path):
    def pairs(items):
        result={}
        for key,value in items:
            require(key not in result,'JSONの重複鍵');result[key]=value
        return result
    def constant(value):raise ValueError('非有限数:'+value)
    return json.loads(path.read_bytes(),object_pairs_hook=pairs,parse_constant=constant)


def safe(root,name):
    relative=PurePosixPath(name)
    require(not relative.is_absolute() and '..' not in relative.parts and '\\' not in name,'原本の相対パス')
    target=root/name
    require(not target.is_symlink() and target.is_file() and target.resolve().is_relative_to(root.resolve()),'原本の通常ファイル:'+name)
    return target


def outcome(value):
    require(set(value)=={'version','osExit','monitorExit','reason'} and type(value['version']) is int and value['version']==1,'outcome version/欄')
    observed=value['osExit'];monitor=value['monitorExit'];reason=value['reason']
    require(reason is None or isinstance(reason,str),'monitor理由の型')
    require(set(monitor)=={'code','signal','timedOut'} and type(monitor['timedOut']) is bool,'monitor終了の形')
    for record in [monitor]+([observed] if observed is not None else []):
        if record is observed:require(set(record)=={'code','signal'},'OS終了の形')
        require(record['code'] is None or type(record['code']) is int,'終了codeはint/null')
        require(record['signal'] is None or (type(record['signal']) is int and record['signal']>0),'signalは正のint/null')
        require(record['code'] is None or record['signal'] is None,'codeとsignalを混同しない')
    tags=[]
    if monitor['timedOut']:tags.append('timeoutRecorded')
    if reason and reason.startswith('process-tree RSS watch failed:'):tags.append('monitorReadFailureRecorded')
    elif reason and reason.startswith('child exit wait failed:'):tags.append('waitFailureRecorded')
    elif reason and reason.startswith('stopped at the memory limit of '):tags.append('memoryStopReasonRecorded')
    elif reason is not None:tags.append('otherMonitorReasonNeedsReading')
    if observed is None:tags.append('osExitUnavailableNeedsCause')
    else:
        if observed['code'] is None and observed['signal'] is None:tags.append('osExitUnavailableNeedsCause')
        elif observed['signal'] is not None:tags.append('signalNeedsFixedContract')
        elif observed['code']!=0:tags.append('nonzeroNeedsFixedContract')
    if monitor['code'] is None and monitor['signal'] is None and not monitor['timedOut']:tags.append('monitorExitUnavailableNeedsCause')
    if monitor['signal'] is not None and 'signalNeedsFixedContract' not in tags:tags.append('signalNeedsFixedContract')
    if monitor['code'] not in [0,None] and 'nonzeroNeedsFixedContract' not in tags:tags.append('nonzeroNeedsFixedContract')
    if not tags:tags.append('normalZero')
    return dict(osExit=observed,monitorExit=monitor,reason=reason,tags=tags,
        requires_cause_reading=tags!=['normalZero'],signal_is_not_automatically_OOM=True,
        expected_CLI_diagnostic_not_inferred_from_stderr=True)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--received',type=Path,required=True)
    parser.add_argument('--manifest-sha256',required=True)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    require(not args.output.exists() and not args.output.is_symlink(),'出力先は未存在')
    manifest_path=args.received/'manifest.json';manifest=read(manifest_path)
    require(fp(manifest_path.read_bytes())['sha256']==args.manifest_sha256,'受領manifestの外部指紋')
    require((manifest['candidate'],manifest['candidate_tree'],manifest['plan_sha256'],manifest['worker_decision_sha256'])==(HEAD,TREE,PLAN,WORKER),'C3の実close原本')
    require(manifest['phase']=='close' and manifest['fixture_mode'] is False,'本番closeの受領だけを実結果として読む')
    require(manifest['phase_exit']==0 and manifest['metadata_complete_for_requested_phase'] is True,'全件読解はclose成功・必要原本完備後。失敗/不足は合格にしない')
    files=args.received/'files';entries={x['path']:x for x in manifest['files']}
    require(len(entries)==len(manifest['files']),'受領名の重複')
    require({p.relative_to(files).as_posix() for p in files.rglob('*') if p.is_file()}==set(entries),'受領全ファイル集合')
    for name,item in entries.items():require(fp(safe(files,name).read_bytes())=={k:item[k] for k in ['bytes','sha256']},'受領全bytes/SHA:'+name)
    root=files/'run';merged=root/'merged'
    require(fp((root/'worker-decision.json').read_bytes())['sha256']==WORKER and read(root/'worker-decision.json')['retryPolicy']=='none','今回の再試行なしの原判断')
    require(read(root/'retry-ledger.json')=={},'noneの実行でretryを採用しない')
    plan=read(root/'prep/execution-plan.json');result=read(merged/'results.json')
    require(fp((root/'prep/execution-plan.json').read_bytes())['sha256']==PLAN,'実計画')
    require(result['head']==HEAD and result['planSha256']==PLAN,'合成の候補と計画')
    stages={u['id']:u['stage'] for u in plan['units']}
    selections=[];seen=set();records=[];pending=[];missing=[];unjoined=[]
    for selected in result['parts']:
        identifier=selected['id'];stage=stages[identifier]
        build=stage.startswith('build-') or stage in ['lean-build','proof-rust-build']
        key=(selected['machine'],identifier) if build else identifier
        require(key not in seen,'選択部分の重複');seen.add(key)
        name=selected['resultPath'];path=safe(merged,name);raw=path.read_bytes()
        require(fp(raw)['sha256']==selected['sha256'],'合成が選んだpart指紋')
        part=read(path);require(part['id']==identifier and part['planSha256']==PLAN,'選択partのid/plan')
        inventory={a['path']:a for a in part.get('artifacts',[])}
        require(len(inventory)==len(part.get('artifacts',[])),'part artifactの重複')
        direct=set();selection=dict(id=identifier,machine=selected['machine'],stage=stage,part=fp(raw),exit=part['exit'],command_count=len(part.get('commandExits',[])))
        selections.append(selection)
        for index,child in enumerate(part.get('commandExits',[])):
            reference=child.get('artifact')
            base=dict(part=identifier,machine=selected['machine'],stage=stage,command_index=index,
                command_pointer='/commandExits/'+str(index),argv=child.get('argv'),child_exit=child.get('exit'),part_exit=part['exit'])
            if not isinstance(reference,dict) or not isinstance(reference.get('path'),str):
                missing.append(dict(base,reason='直接のcommandログ参照がない。欄の役割を別途読む。'));continue
            log=PurePosixPath(reference['path']);sidecar=str(log.with_name(log.stem+'.outcome.log'))
            if sidecar not in inventory:
                missing.append(dict(base,requested_artifact=sidecar,reason='OS/monitor副次ログがpart目録にない'));continue
            ref=inventory[sidecar];source_name='run/merged/'+str(PurePosixPath(name).parent/sidecar)
            if source_name not in entries:
                missing.append(dict(base,requested_artifact=sidecar,expected=ref,reason='受領集合にない。固定results/part/artifact指紋で追加回収する'));continue
            data=safe(files,source_name).read_bytes();require(fp(data)=={k:ref[k] for k in ['bytes','sha256']},'副次ログの原指紋')
            parsed=outcome(read(files/source_name))
            require(json.dumps(parsed['monitorExit'],sort_keys=True)==json.dumps(child['exit'],sort_keys=True),'monitor終了とcommandExitsの不一致')
            row=dict(base,source=source_name,original=fp(data),**parsed);records.append(row);direct.add(sidecar)
            if parsed['requires_cause_reading']:pending.append(dict(row,review_state='pending',classification=None,fixed_contract_sources=[],source_output_evidence=[],reason_reading=''))
        for name_,ref in inventory.items():
            if not name_.endswith('.outcome.log') or name_ in direct:continue
            source_name='run/merged/'+str(PurePosixPath(name).parent/name_)
            if source_name not in entries:
                missing.append(dict(part=identifier,machine=selected['machine'],requested_artifact=name_,expected=ref,reason='間接/対照のoutcomeが未受領'));continue
            data=safe(files,source_name).read_bytes();require(fp(data)=={k:ref[k] for k in ['bytes','sha256']},'間接outcomeの原指紋')
            row=dict(part=identifier,machine=selected['machine'],source=source_name,original=fp(data),**outcome(read(files/source_name)))
            unjoined.append(row)
            if row['requires_cause_reading']:pending.append(dict(row,review_state='pending',classification=None,fixed_contract_sources=[],source_output_evidence=[],reason_reading='対照内部の終了かを元の固定sourceで読む。'))
    summary=dict(candidate=HEAD,tree=TREE,plan_sha256=PLAN,worker_decision_sha256=WORKER,
        manifest_sha256=args.manifest_sha256,selected_part_instances=len(selections),distinct_unit_ids=len({s['id'] for s in selections}),
        direct_command_outcomes=len(records),unjoined_outcomes=len(unjoined),tags=dict(Counter(t for x in records for t in x['tags'])),
        cause_reading_pending=len(pending),missing_evidence=len(missing),formal_acceptance=False,
        product_or_ssh_executions=0,all_received_bytes_rehashed=True)
    args.output.mkdir(parents=True)
    for name,doc in [('summary.json',summary),('selected-parts.json',selections),('direct-outcomes.json',records),
                     ('unjoined-outcomes.json',unjoined),('cause-reading-pending.json',pending),('missing-evidence.json',missing)]:
        with (args.output/name).open('x') as stream:json.dump(doc,stream,ensure_ascii=False,indent=2);stream.write('\n')
    print(json.dumps(summary,ensure_ascii=False))


if __name__=='__main__':main()
