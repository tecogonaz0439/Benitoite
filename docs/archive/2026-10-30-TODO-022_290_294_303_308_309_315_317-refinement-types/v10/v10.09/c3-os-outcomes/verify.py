#!/usr/bin/env python3
"""公開物から全OS読解を独立に再導出する。製品・SSH起動なし。"""
from collections import Counter
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path,PurePosixPath
import sys

fp=lambda b:dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'


def require(value,message):
    if not value:raise ValueError(message)


def main():
    root=Path(sys.argv[1] if len(sys.argv)>1 else '.')
    manifest=json.loads((root/'manifest.json').read_bytes());names={r['path'] for r in manifest['files']}
    require({p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}==names|{'manifest.json'},'公開集合')
    for r in manifest['files']:
        require(not (root/r['path']).is_symlink(),'公開原本は通常ファイル')
        require(fp((root/r['path']).read_bytes())=={k:r[k] for k in ['bytes','sha256']},'公開ファイル指紋')
    reference_index=json.loads((root/'references.json').read_bytes());refs=reference_index['refs'];cache={}
    shared_root=(root/'../current-readback-b34f50226').resolve()
    access_path=shared_root/'artifact_access.py';require(fp(access_path.read_bytes())==reference_index['shared_access']['original'],'共有読出し台本の指紋')
    spec=importlib.util.spec_from_file_location('shared_artifact_access',access_path);access=importlib.util.module_from_spec(spec);spec.loader.exec_module(access)
    shared_index=json.loads((shared_root/'source-index.json').read_bytes());require(shared_index['candidate']==HEAD,'共有側も同じC3')
    shared=access.Objects(shared_root,shared_index)
    def raw(name):
        ref=refs[name];require(ref['public'].startswith(('evidence/','../current-readback-b34f50226/')),'公開の相対参照だけを読む')
        if ref['public'].startswith('../current-readback-b34f50226/'):
            logical=ref['public'].removeprefix('../current-readback-b34f50226/');item=shared.by_path[logical]
            require(item['original']==ref['original'] and item['compressed']==ref['compressed'] and item['normalized']==ref['normalized'],'共有元の三指紋が不変')
            b=shared.get(logical);require(fp(b)==ref['normalized'],'共有展開後指紋');return b
        target=root/ref['public'];compressed=target.read_bytes()
        require(fp(compressed)==ref['compressed'],'参照先gzip指紋:'+name)
        b=gzip.decompress(compressed);require(fp(b)==ref['normalized'],'参照先展開後指紋:'+name);return b
    def doc(name):
        if name not in cache:cache[name]=json.loads(raw(name))
        return cache[name]
    readings={}
    for ref in json.loads((root/'reading-index.json').read_bytes())['files']:
        compressed=(root/ref['path']).read_bytes();require(fp(compressed)==ref['compressed'],'派生票gzip')
        b=gzip.decompress(compressed);require(fp(b)==ref['normalized'],'派生票展開後')
        readings[Path(ref['path']).name.removesuffix('.gz')]=json.loads(b)
    summary=json.loads((root/'summary.json').read_bytes());require(summary==readings['summary.json'],'要約の一致')
    result=doc('run/merged/results.json');plan=doc('run/prep/execution-plan.json');received=doc('intake/manifest.json')
    require((received['candidate'],received['candidate_tree'],received['plan_sha256'],received['worker_decision_sha256'])==
        (HEAD,'498a7086df56c14e50801f92925781d4a398b79f',PLAN,'e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676'),'正式原束の候補・木・計画・承認')
    require(received['phase']=='close' and type(received['phase_exit']) is int and received['phase_exit']==0,'実際のclose成功原束')
    require(result['head']==plan['head']==HEAD and result['planSha256']==PLAN,'実C3の候補と計画')
    require(refs['run/prep/execution-plan.json']['original']['sha256']==PLAN,'原計画指紋')
    require(received['file_count']==16147 and received['file_bytes']==1033304451 and received['metadata_complete_for_requested_phase'] is True and received['fixture_mode'] is False,'正式原束')
    selected={};parts={};originals={p['path']:p for p in received['files']}
    for selection in result['parts']:
        key=(selection['machine'],selection['id']);require(key not in selected,'part一意')
        name='run/merged/'+selection['resultPath'];part=doc(name)
        require(refs[name]['original']['sha256']==selection['sha256'],'resultsが指すpart')
        require(part['environment']['head']==HEAD and part['planSha256']==PLAN and part['exit']=={'code':0,'signal':None,'timedOut':False},'全partの実候補と終了')
        selected[key]=(selection,part);parts[part['id']]=(selection,part)
    require(len(selected)==157 and len({i for m,i in selected})==149,'選択と単位の母数')
    require({i for m,i in selected}=={u['id'] for u in plan['units']},'全計画単位の集合')
    def outcome(ref):
        data=raw('outcome/'+ref['sha256']);require(fp(data)==ref,'原outcome本文の全バイト')
        o=json.loads(data);require(type(o['version']) is int and o['version']==1 and o['reason'] is None,'outcome版と監視理由')
        require(type(o['monitorExit']['code']) is int and o['monitorExit']['code'] in [0,1] and o['monitorExit']['signal'] is None and o['monitorExit']['timedOut'] is False,'監視終了型・signal・timeout')
        require(o['osExit']=={k:o['monitorExit'][k] for k in ['code','signal']} and type(o['osExit']['code']) is int,'OS終了と監視終了')
        return o
    direct=readings['direct-records.json'];direct_index={};expected_children={(m,i,n) for (m,i),(s,p) in selected.items() for n,c in enumerate(p['commandExits'])}
    seen=set();all_sources=set();nonzero={};zeros=0
    for row in direct:
        key=(row['machine'],row['part'],row['command_index']);require(key not in seen,'直接子の重複');seen.add(key)
        selection,part=selected[key[:2]];child=part['commandExits'][key[2]]
        require(child['key']==row['key'] and child['proofExchange']==row['proofExchange'],'子の鍵・phase')
        relative=PurePosixPath(child['artifact']['path']);sidecar=str(relative.with_name(relative.stem+'.outcome.log'))
        source='run/merged/'+str(PurePosixPath(selection['resultPath']).parent/sidecar)
        require(source==row['source'],'副次ログの対応')
        inv={r['path']:r for r in part['artifacts']};require({k:inv[sidecar][k] for k in ['bytes','sha256']}==row['outcome'],'part原artifact指紋')
        require({k:originals[source][k] for k in ['bytes','sha256']}==row['outcome'],'受領manifestと原SHA')
        o=outcome(row['outcome']);require(child['exit']==o['monitorExit']==row['monitorExit'] and o['osExit']==row['osExit'],'子とOS/監視の全構造')
        all_sources.add(source);direct_index[source]=row
        if child['exit']['code']==0:require(row['classification']=='normal-zero','正常0の分類');zeros+=1
        else:nonzero[source]=(selection,part,child)
    require(seen==expected_children and len(seen)==6451,'全直接子を一対一に照合')
    classified=readings['nonzero-contracts.json'];require({r['source'] for r in classified}==set(nonzero) and len(classified)==22,'全非0の範囲')
    classes=Counter()
    for row in classified:
        selection,part,child=nonzero[row['source']];prefix='run/merged/'+str(PurePosixPath(selection['resultPath']).parent)
        log=raw(prefix+'/'+row['evidence']['log']['path']).decode();value,end=json.JSONDecoder().raw_decode(log.lstrip());require(not log.lstrip()[end:].strip(),'非0 stdout JSON以外の末尾なし')
        produced=doc(prefix+'/'+row['evidence']['verdict']['path']);require(value==produced,'実stdoutと実判定JSON')
        require(produced['result']==row['observed'],'非0の実理由')
        if part['id']=='budget-whole-inner-0000':
            unit=next(u for u in plan['units'] if u['id']==part['id']);require(unit['expected']==part['expected'],'事前固定の拒否')
            expected=unit['expected'][0];require((expected['comparison'],expected['reason'],expected['rust']['code'],expected['lean']['code'])==('expectedRejection','budgetExceeded','E0519','E0519'),'承認済みのbudget契約')
            require(produced['result']=={'ok':False,'cover':{'key':{'definition':'fn:43','surfacePreorder':82481},'reason':'budgetExceeded'}},'budget拒否と位置')
            require(row['classification']=='fixed-budget-rejection','budget分類')
        else:
            require(part['stage']=='surface-all' and child['proofExchange'] is None and len(child['argv'])==9 and Path(child['argv'][0]).name=='surfaceCheck' and child['argv'][7:]==['--proof-steps','100000'],'production実argv契約')
            require(produced['result']['ok'] is False and produced['result']['error']['reason']=='type or certificate check failed','production拒否')
            runs=[r for r in part['proofRuns'] if r['key']==child['key'] and r['entry']=={'mode':'program','target':None,'variant':'original'}];require(len(runs)==1,'同じprogramの後続原帳');run=runs[0]
            require(run==row['proof_run'] and run['assessment']['status']=='complete' and run['assessment']['used']>0 and run['assessment']['reason'] is None and run['assessment']['unresolved']==run['assessment']['rejectedCertificates']==0,'証明交換の完了')
            final=doc(prefix+'/'+run['final']['path']);require(final['result']=={'ok':True} and final['proofExchange']['stage']=='rechecked','同じprogramの実再検査')
            rows=[r for r in part['rows'] if all(r['key'].get(k)==v for k,v in child['key'].items())]
            require(rows==row['final_rows'] and len(rows)==row['related_rows'] and all(r['comparison']=='matched' and r['reason'] is None and r['rust']['status']==r['lean']['status']=='accepted' for r in rows),'関連全行の実比較')
            require(row['classification']=='production-rejection-before-certificate-recheck','production分類')
        classes[row['classification']]+=1
    nested_seen=set();nested_expected=set()
    for row in readings['nested-records.json']:
        selection,part=parts[row['part']];prefix='run/merged/'+str(PurePosixPath(selection['resultPath']).parent)
        ledger=doc(prefix+'/'+row['ledger']);child=ledger['commandExits'][row['command_index']]
        require(child['key']==row['key'] and child['proofExchange']==row['proofExchange'] and child['exit']==outcome(row['original'])['monitorExit']=={'code':0,'signal':None,'timedOut':False},'部内実子の原帳とOS')
        parent=PurePosixPath(row['ledger']).parent;childlog=PurePosixPath(child['artifact']['path'])
        sidecar=str(parent/childlog.with_name(childlog.stem+'.outcome.log'))
        require(row['source']==prefix+'/'+sidecar,'部内原帳の副次ログの対応')
        require({k:originals[row['source']][k] for k in ['bytes','sha256']}==row['original'],'部内子の原指紋')
        nested_seen.add((row['part'],row['ledger'],row['command_index']))
        nested_expected.update((row['part'],row['ledger'],i) for i in range(len(ledger['commandExits'])))
        require(row['source'] not in all_sources,'部内子の一意性');all_sources.add(row['source'])
    require(nested_seen==nested_expected and len(nested_seen)==26,'部内原帳の全子')
    for row in readings['copied-records.json']:
        require(row['same_as'] in direct_index and row['original']==direct_index[row['same_as']]['outcome'],'コピーの原指紋')
        require(row['source']=='run/merged/named-final-0000/data/desugar/surface-check/'+row['same_as'].removeprefix('run/merged/'),'コピー元と配置先')
        require({k:originals[row['source']][k] for k in ['bytes','sha256']}==row['original'],'コピー配置先の原指紋')
        require(row['classification']==direct_index[row['same_as']]['classification'],'コピーは元の判断')
        require(row['source'] not in all_sources,'コピーの一意性');all_sources.add(row['source'])
    prep=doc('run/merged/p1-scope-0000/data/desugar/export-logs/exits.json');plan_inv={r['path']:r for r in plan['artifacts']}
    for row in readings['prepared-records.json']:
        c=prep[row['command_index']];require(c['key']==row['key'] and c['exit']==outcome(row['original'])['monitorExit']=={'code':0,'signal':None,'timedOut':False},'準備原帳の正常0')
        log=PurePosixPath(c['artifact']['path']);require(row['prepared_path']=='export-logs/'+str(log.with_name(log.stem+'.outcome.log')),'準備原帳の副次ログの対応')
        require(row['source'].endswith('/data/desugar/'+row['prepared_path']),'準備コピーの配置先')
        require({k:originals[row['source']][k] for k in ['bytes','sha256']}==row['original'],'準備コピー配置先の原指紋')
        require({k:plan_inv[row['prepared_path']][k] for k in ['bytes','sha256']}==row['original'],'準備の事前固定原指紋')
        require(row['source'] not in all_sources,'準備コピーの一意性');all_sources.add(row['source'])
    require(all_sources=={n for n in originals if n.endswith('.outcome.log')} and len(all_sources)==12863,'全保存outcomeの集合')
    require((len(readings['nested-records.json']),len(readings['copied-records.json']),len(readings['prepared-records.json']))==(26,6362,24),'コピーと追加子の区分')
    require(classes=={'fixed-budget-rejection':1,'production-rejection-before-certificate-recheck':21},'非0の個別契約')
    computed=dict(selected_part_instances=len(selected),distinct_unit_ids=len({i for m,i in selected}),direct_command_outcomes=len(direct),nested_proof_outcomes=len(nested_seen),
        body_command_outcomes=len(direct)+len(nested_seen),named_final_copied_occurrences=len(readings['copied-records.json']),prepared_copied_occurrences=len(readings['prepared-records.json']),
        distinct_prepared_outcome_paths=len({r['prepared_path'] for r in readings['prepared-records.json']}),all_outcome_occurrences=len(all_sources),direct_nonzero=len(nonzero),nested_nonzero=0,
        copied_nonzero=sum(direct_index[r['same_as']]['monitorExit']['code']!=0 for r in readings['copied-records.json']),nonzero_contracts=dict(classes),recorded_signals=0,recorded_timeouts=0,
        monitor_reasons=0,OS_monitor_differences=0,missing_evidence=0,unexpected_observed_outcomes=0)
    require(all(summary[k]==v for k,v in computed.items()),'全要約値を原本から再導出')
    require(summary['OS_outcome_readback_complete'] is True and summary['candidate']==HEAD and summary['plan_sha256']==PLAN,'要約の候補・完了範囲')
    require(summary['manifest_sha256']==refs['intake/manifest.json']['original']['sha256'],'要約の原束')
    require(summary['whole_formal_acceptance'] is False and summary['all_processes_on_machine_observed'] is False,'受入と観測範囲を広げない')
    print(json.dumps(dict(public_OS_readback_verified=True,part_instances=157,units=149,direct=6451,nested=26,copied=6362,prepared_copies=24,all_occurrences=12863,
        fixed_budget_rejections=1,production_rejections_then_rechecked=21,unexpected=0,monitor_failures=0,recorded_timeouts=0,recorded_signals=0,whole_formal_acceptance=False,product_or_ssh_executions=0)))
    shared.close()


if __name__=='__main__':main()
