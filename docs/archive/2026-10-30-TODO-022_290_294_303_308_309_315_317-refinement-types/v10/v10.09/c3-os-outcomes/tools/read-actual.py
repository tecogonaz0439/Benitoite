#!/usr/bin/env python3
"""C3 closeの全outcomeを、実子・固定入力・コピーへ分けて原契約と照合する。"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path,PurePosixPath

HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
MANIFEST='02b1f9717a7903a66688dd4902c80d474d52b6d90795f108c40ce03bbb1b8871'
HERE=Path(__file__).resolve().parent
fp=lambda b:dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
read=lambda p:json.loads(p.read_bytes())


def require(value,message):
    if not value:raise ValueError(message)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--received',type=Path,required=True)
    p.add_argument('--objects',type=Path,action='append',required=True);p.add_argument('--output',type=Path,required=True)
    p.add_argument('--audit',type=Path,default=HERE/'actual-close-01')
    p.add_argument('--requests',type=Path,default=HERE)
    a=p.parse_args();require(not a.output.exists(),'出力は新規')
    require(fp((a.received/'manifest.json').read_bytes())['sha256']==MANIFEST,'正式close原manifest')
    root=a.received/'files';merged=root/'run/merged';plan=read(root/'run/prep/execution-plan.json');result=read(merged/'results.json')
    require(fp((root/'run/prep/execution-plan.json').read_bytes())['sha256']==PLAN and result['head']==HEAD,'候補・計画')
    primary={x['path']:x for x in read(a.received/'manifest.json')['files']}
    audit=read(a.audit/'summary.json');require(audit['manifest_sha256']==MANIFEST and audit['all_received_bytes_rehashed'] is True and audit['missing_evidence']==0,'先行全原本照合')
    supplements={};refs=[]
    for name in ['production-request.json','nested-request.json']:
        request=read(a.requests/name);require(request['resultsSha256']['c3']==fp((merged/'results.json').read_bytes())['sha256'],'補足と同じ選択原本')
        for row in request['files']:
            candidates=[directory/row['sha256'] for directory in a.objects if (directory/row['sha256']).is_file()]
            require(bool(candidates),'補足原本:'+row['path']);b=candidates[0].read_bytes()
            require(fp(b)=={k:row[k] for k in ['bytes','sha256']},'補足の原SHA')
            supplements[(row['part'],row['path'])]=b;refs.append(dict(part=row['part'],path=row['path'],**fp(b)))
    def data(part,name):
        if (part,name) in supplements:return supplements[(part,name)]
        return (parts[part]['path'].parent/name).read_bytes()
    parts={};selected=[];by_key={}
    for selection in result['parts']:
        path=merged/selection['resultPath'];raw=path.read_bytes();part=read(path)
        require(fp(raw)['sha256']==selection['sha256'],'選択part指紋')
        require(part['environment']['head']==HEAD and part['planSha256']==PLAN,'全157partの実候補')
        require(part['exit']=={'code':0,'signal':None,'timedOut':False},'正式部分の終了0')
        key=(selection['machine'],part['id']);require(key not in {s['key'] for s in selected},'選択の一意性')
        selected.append(dict(key=key,id=part['id'],machine=selection['machine'],stage=part['stage'],original=fp(raw)))
        by_key[key]=(selection,part)
        # 実行部分は一台だけ。複数機のbuild同名は直接配列で別に保持する。
        if part['id'] not in parts:parts[part['id']]=dict(path=path,doc=part,selection=selection)
    require(len(selected)==157 and len({s['id'] for s in selected})==149,'実C3の選択母数')
    direct=read(a.audit/'direct-outcomes.json');indirect=read(a.audit/'unjoined-outcomes.json')
    records=[];nonzero=[];lookup={};zero=dict(code=0,signal=None,timedOut=False)
    for row in direct:
        selection,part=by_key[(row['machine'],row['part'])];child=part['commandExits'][row['command_index']]
        require(child['exit']==row['monitorExit'] and row['osExit']=={k:row['monitorExit'][k] for k in ['code','signal']},'OSと監視の全構造')
        require(row['reason'] is None and row['monitorExit']['signal'] is None and row['monitorExit']['timedOut'] is False,'監視理由・signal・timeoutの不存在')
        require(row['monitorExit']['code'] in [0,1],'観測された終了値')
        rec=dict(source=row['source'],kind='direct-command',part=row['part'],machine=row['machine'],command_index=row['command_index'],
                 key=child['key'],argv=child['argv'],proofExchange=child['proofExchange'],outcome=row['original'],
                 osExit=row['osExit'],monitorExit=row['monitorExit'],reason=None,
                 classification='normal-zero' if child['exit']['code']==0 else 'pending-fixed-contract')
        records.append(rec);lookup[row['source']]=rec
        if child['exit']['code']==0:continue
        ref=child['artifact'];raw=(merged/selection['resultPath']).parent.joinpath(ref['path']).read_bytes()
        require(fp(raw)=={k:ref[k] for k in ['bytes','sha256']},'非0の実log')
        text=raw.decode();log,end=json.JSONDecoder().raw_decode(text.lstrip());require(not text.lstrip()[end:].strip(),'非0 logはJSON一件・末尾空白だけ')
        destination=(PurePosixPath(ref['path']).parent/Path(child['argv'][6]).name).as_posix();observed=json.loads(data(row['part'],destination))
        require(log==observed,'原logと実判定JSONの一致')
        evidence=dict(part=selection['resultPath'],part_sha256=selection['sha256'],command_pointer='/commandExits/'+str(row['command_index']),
                      log=dict(path=ref['path'],**fp(raw)),verdict=dict(path=destination,**fp(data(row['part'],destination))))
        if row['part']=='budget-whole-inner-0000':
            unit=next(u for u in plan['units'] if u['id']==row['part']);require(part['expected']==unit['expected'],'事前固定budget契約')
            expected=unit['expected'][0];require((expected['comparison'],expected['reason'],expected['rust']['code'],expected['lean']['code'])==('expectedRejection','budgetExceeded','E0519','E0519'),'承認された拒否')
            require(observed['result']=={'ok':False,'cover':{'key':{'definition':'fn:43','surfacePreorder':82481},'reason':'budgetExceeded'}},'budgetの実拒否位置と理由')
            verdict=part['rows'][0];require(verdict['comparison']=='expectedRejection' and verdict['reason']=='budgetExceeded' and verdict['rust']['status']==verdict['lean']['status']=='rejected','Rust/Leanの拒否契約')
            rec['classification']='fixed-budget-rejection';nonzero.append(dict(**rec,evidence=evidence,expected=expected,observed=observed['result'],final_rows=part['rows']))
        else:
            require(part['stage']=='surface-all' and child['proofExchange'] is None and len(child['argv'])==9 and Path(child['argv'][0]).name=='surfaceCheck' and child['argv'][7:]==['--proof-steps','100000'],'証明書を渡さないproduction入口')
            require(observed['result']['ok'] is False and observed['result']['error']['reason']=='type or certificate check failed','productionの失敗理由')
            require(observed['group']==child['key']['group'] and observed['input']==child['key']['input'],'productionの入力')
            run=[r for r in part['proofRuns'] if r['key']==child['key'] and r['entry']==dict(mode='program',target=None,variant='original')]
            require(len(run)==1,'後続の同じprogram入口');run=run[0]
            require(run['assessment']['status']=='complete' and run['assessment']['reason'] is None and run['assessment']['used']>0 and run['assessment']['unresolved']==0 and run['assessment']['rejectedCertificates']==0,'後続の証明交換の完了')
            final=run['final'];final_raw=data(row['part'],final['path']);require(fp(final_raw)=={k:final[k] for k in ['bytes','sha256']},'再検査原報告の指紋')
            final_doc=json.loads(final_raw);require(final_doc['result']=={'ok':True} and final_doc['proofExchange']['stage']=='rechecked','後続の実再検査')
            rows=[r for r in part['rows'] if all(r['key'].get(k)==v for k,v in child['key'].items())]
            require(bool(rows) and all(r['comparison']=='matched' and r['reason'] is None and r['rust']['status']==r['lean']['status']=='accepted' for r in rows),'関連する全比較行')
            rec['classification']='production-rejection-before-certificate-recheck'
            nonzero.append(dict(**rec,evidence=evidence,observed=observed['result'],proof_run=run,final_report=final,related_rows=len(rows),final_rows=rows))
    nested=[];copies=[];prepared=[];plan_inv={r['path']:r for r in plan['artifacts']}
    for row in indirect:
        require(row['osExit']=={'code':row['monitorExit']['code'],'signal':None} and row['monitorExit']['timedOut'] is False and row['reason'] is None,'間接outcomeのOS・監視')
        source=row['source'];raw=(root/source).read_bytes();require(fp(raw)==row['original'],'全間接outcome指紋')
        if '/data/desugar/surface-check/' in source:
            target='run/merged/'+source.split('/data/desugar/surface-check/',1)[1]
            require(target in lookup and fp((root/target).read_bytes())==row['original'] and (root/target).read_bytes()==raw,'named-finalの全6362コピー')
            copies.append(dict(source=source,kind='named-final-copy',original=row['original'],same_as=target,classification=lookup[target]['classification']))
        elif '/export-logs/' in source:
            rel='export-logs/'+source.split('/export-logs/',1)[1];require({k:plan_inv[rel][k] for k in ['bytes','sha256']}==row['original'],'事前固定束からの原バイト')
            ledger=json.loads(supplements[('p1-scope-0000','data/desugar/export-logs/exits.json')]);log_name=Path(rel).name.replace('.outcome.log','.log')
            matches=[(i,c) for i,c in enumerate(ledger) if c['artifact']['path']==log_name];require(len(matches)==1,'準備原帳へ一意に結ぶ');i,c=matches[0]
            require(c['exit']==row['monitorExit']==zero,'準備の原終了')
            prepared.append(dict(source=source,kind='prepared-input-copy',original=row['original'],prepared_path=rel,command_index=i,key=c['key'],argv=c['argv'],osExit=row['osExit'],monitorExit=row['monitorExit'],classification='prepared-normal-zero-not-new-body-launch'))
        else:
            part=row['part'];rel=source.split('run/merged/'+part+'/',1)[1];prefix=rel.split('/input-',1)[0]
            ledger=json.loads(supplements[(part,prefix+'/proof-report.json')]);name=rel[len(prefix)+1:].replace('.outcome.log','.log')
            matches=[(i,c) for i,c in enumerate(ledger['commandExits']) if c['artifact']['path']==name];require(len(matches)==1,'部内proof原帳へ一意に結ぶ');i,c=matches[0]
            require(c['exit']==row['monitorExit']==zero,'部内実子の終了')
            nested.append(dict(source=source,kind='nested-proof-command',part=part,original=row['original'],ledger=prefix+'/proof-report.json',command_index=i,key=c['key'],argv=c['argv'],proofExchange=c['proofExchange'],osExit=row['osExit'],monitorExit=row['monitorExit'],classification='normal-zero'))
    require((len(records),len(nested),len(copies),len(prepared),len(nonzero))==(6451,26,6362,24,22),'実C3の全出現を分類')
    summary=dict(candidate=HEAD,plan_sha256=PLAN,manifest_sha256=MANIFEST,selected_part_instances=157,distinct_unit_ids=149,
        direct_command_outcomes=len(records),nested_proof_outcomes=len(nested),body_command_outcomes=len(records)+len(nested),
        named_final_copied_occurrences=len(copies),prepared_copied_occurrences=len(prepared),distinct_prepared_outcome_paths=len({r['prepared_path'] for r in prepared}),
        all_outcome_occurrences=len(records)+len(indirect),direct_nonzero=22,nested_nonzero=0,copied_nonzero=sum(lookup[r['same_as']]['monitorExit']['code']!=0 for r in copies),
        nonzero_contracts=dict(Counter(r['classification'] for r in nonzero)),recorded_signals=0,recorded_timeouts=0,monitor_reasons=0,OS_monitor_differences=0,missing_evidence=0,
        unexpected_observed_outcomes=0,OS_outcome_readback_complete=True,all_processes_on_machine_observed=False,whole_formal_acceptance=False,
        scope_note='保存されたoutcomeとcommandExits/部内proof原帳の全件。台本内部の一時対照や全OSプロセスを記録したものではない。',product_or_ssh_executions=0)
    a.output.mkdir(parents=True)
    for name,obj in [('summary.json',summary),('direct-records.json',records),('nonzero-contracts.json',nonzero),('nested-records.json',nested),('copied-records.json',copies),('prepared-records.json',prepared),('supplement-references.json',refs),('selected-parts.json',selected)]:
        (a.output/name).write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(summary,ensure_ascii=False))


if __name__=='__main__':main()
