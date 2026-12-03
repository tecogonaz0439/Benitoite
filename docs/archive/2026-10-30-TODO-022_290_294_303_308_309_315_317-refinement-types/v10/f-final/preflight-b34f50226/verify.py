#!/usr/bin/env python3
"""公開されたC3の保存物をオフラインで照合する。製品・Git・通信を起動しない。"""
import argparse
import collections
import copy
import hashlib
import io
import json
from pathlib import Path
import tarfile

HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
TREE='498a7086df56c14e50801f92925781d4a398b79f'

def require(ok, message):
    if not ok: raise ValueError(message)
def sha(b): return hashlib.sha256(b).hexdigest()
def ref(b): return dict(bytes=len(b),sha256=sha(b))
def load(b): return json.loads(b)
def canon(x): return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def unique(files,suffix):
    matches=[(n,b) for n,b in files.items() if n.endswith(suffix)]
    require(len(matches)==1,'not unique: '+suffix)
    return matches[0]
def same_ref(actual,expected): return actual=={k:expected[k] for k in ('bytes','sha256')}

def inspect(root, tamper=None, check_package=True, check_ledger=True):
    if check_package:
        package=load((root/'package-manifest.json').read_bytes())
        paths={x['path'] for x in package['files']}
        require(len(paths)==len(package['files']),'duplicate package path')
        require(paths=={str(p.relative_to(root)) for p in root.rglob('*') if p.is_file() and p!=root/'package-manifest.json'},'package file set')
        for f in package['files']:
            require(same_ref(ref((root/f['path']).read_bytes()),f),'package SHA: '+f['path'])
    index=load((root/'evidence-index.json').read_bytes()); archives={}; refs={}
    for archive in index['archives']:
        path=archive['path']; b=(root/path).read_bytes()
        require(ref(b)==archive['published_archive'],'published archive SHA: '+path)
        files={}
        with tarfile.open(fileobj=io.BytesIO(b),mode='r:gz') as t:
            for m in t:
                require(m.isfile() and not Path(m.name).is_absolute() and '..' not in Path(m.name).parts,'unsafe member')
                require(m.name not in files,'duplicate member'); files[m.name]=t.extractfile(m).read()
        members=archive['members']; require(len({m['path'] for m in members})==len(members),'duplicate member index')
        require(set(files)=={m['path'] for m in members},'member set')
        for m in members: require(ref(files[m['path']])==m['published'],'published member SHA')
        require(len(files)==archive['file_count'],'archive count')
        require(sum(len(b) for b in files.values())==archive['published_file_bytes'],'archive bytes')
        require(sum(m['original']['bytes'] for m in members)==archive['original_file_bytes'],'original file bytes ledger')
        archives[Path(path).name]=files; refs[Path(path).name]={m['path']:m['original'] for m in members}
    for f in index['files']: require(ref((root/f['path']).read_bytes())==f['published'],'standalone evidence SHA')
    result=load((root/'results.json').read_bytes())
    require(result['candidate_commit']==HEAD and result['candidate_tree']==TREE,'result identity')
    require(result['candidate_acceptance'] is False and result['old_candidate_comparison_results_adopted'] is False,'acceptance boundary')
    for name,files in archives.items():
        for b in files.values():
            text=b.decode('utf-8')
            require(not any(s in text for s in ('/Users/','/home/','work/m014/')),'private path')
    if tamper=='duplicate-stage': result['preflight']['summary']['stages'][1]=copy.deepcopy(result['preflight']['summary']['stages'][0])
    if tamper=='wrong-tree': result['candidate_tree']='0'*40
    if tamper=='invent-intel-build-scope':
        intel=next(b for b in result['builds'] if b['node']=='intelmacmini')
        next(s for s in intel['stages'] if s['id']=='lake-build')['scopeMemoryMaxBytes']=64*1024**3
    require(result['candidate_commit']==HEAD and result['candidate_tree']==TREE,'candidate identity')
    counts=[]
    for prefix,node in [('m1','m1macmini'),('mpg','mpgz690edgew'),('intel','intelmacmini')]:
        files=archives[prefix+'-build-evidence.tgz']; rr=refs[prefix+'-build-evidence.tgz']
        _,b=unique(files,'/build-final-readback.json'); final=load(b); receipt=final['build_receipt']
        require(final['git_identity']==[HEAD,TREE] and final['git_status']=='','clean build identity')
        require(receipt['candidate_commit']==HEAD and receipt['candidate_tree']==TREE,'wrapper identity')
        require(receipt['node']==node and receipt['state']=='finished' and type(receipt['exit']) is int and receipt['exit']==0,'build exit')
        config_ref=next(f['original'] for f in index['files'] if f['path']=='tools/config.json')
        require(receipt['config_sha256']==config_ref['sha256'],'original common config')
        _,identity=unique(files,'/identity/stage.log')
        require(all(text.encode() in identity for text in (HEAD,TREE,'rustc 1.98.1','cargo 1.98.1','Lean (version 4.34.1','5045d0056413266e57c625dcd7c365b10e377c52')),'fixed toolchain identity')
        n,b=unique(files,'/farm/'+node+'-build.json')
        require(rr[n]['sha256']==final['build_receipt_sha256'] and load(b)==receipt,'original wrapper reference')
        require(all(a['exists'] is True and a['bytes']>0 for a in final['artifacts']),'artifact exists')
        counts.append(len(final['artifacts']))
        # Linuxであることだけからscopeを推定しない。原statusとmemoryの観測を機械別に照合。
        reported=next(b for b in result['builds'] if b['node']==node)
        statuses={n.split('/')[-2]:(n,load(b)) for n,b in files.items() if '/logs/'+node+'/' in n and n.endswith('/status.json')}
        require({s['id'] for s in reported['stages']}==set(statuses),'build stage population')
        for stage in reported['stages']:
            name,status=statuses[stage['id']]
            require(stage==dict(id=stage['id'],**status),'build stage agrees with raw status')
        heavy=['lake-build','rust-answerer','rust-exchange-cli']+(['rust-product-cli'] if node=='mpgz690edgew' else [])
        observation=reported['memory_observation']; observed=node=='mpgz690edgew'
        require(observation['heavy_stage_ids']==heavy and observation['scope_limits_observed'] is observed,'per-node build scope observation')
        require(observation['scope_memory_max_bytes']==(64*1024**3 if observed else None) and observation['scope_swap_max_bytes']==(0 if observed else None),'observed build limits')
        require(observation['separate_outer_scope_values_observed'] is False,'no separately measured outer build scope in archive')
        for stage in heavy:
            name,status=statuses[stage]; memory=load(files[name.removesuffix('status.json')+'memory.json'])
            for field in ('cgroup','scopePeakBytes','scopeMemoryMaxBytes','scopeSwapMaxBytes'):
                require(status.get(field)==memory.get(field),'build memory/status scope agreement')
                if not observed: require(status.get(field) is None,'build scope unobserved outside MPG')
            if observed:
                require(status['scopeMemoryMaxBytes']==64*1024**3 and status['scopeSwapMaxBytes']==0 and status['cgroup'] is not None,'MPG four measured build scopes')
    require(counts==[9,10,9],'artifact populations')
    prep=archives['mpg-prepare-evidence.tgz']; pr=refs['mpg-prepare-evidence.tgz']
    pn,pb=unique(prep,'/prep/execution-plan.json'); plan=load(pb)
    require(plan['head']==HEAD and plan['profile']=='full','plan identity')
    require(len(plan['units'])==149,'149 plan units')
    require(sum(u['stage'].startswith('build-') or u['stage'] in ('lean-build','proof-rust-build') for u in plan['units'])==10,'10 build units')
    _,eb=unique(prep,'/prep/export/logs/exits.json'); exits=load(eb)
    require(eb==unique(prep,'/prep/bundle/export-logs/exits.json')[1] and len(exits)==12,'12 exports')
    for x in exits:
        require(type(x['exit']['code']) is int and x['exit']['timedOut'] is False and x['exit']==dict(code=0,signal=None,timedOut=False),'export exit')
        n,b=unique(prep,'/prep/export/logs/'+Path(x['artifact']['path']).name)
        require(same_ref(pr[n],x['artifact']),'original export log reference')
    difference=load(unique(prep,'/prep/expected-diff.json')[1])
    require(difference['changes']==[] and difference['unexplained']==[],'expected difference')
    limits=load(unique(prep,'/body-limits.json')[1])
    require(limits['head']==HEAD and limits['planSha256']==pr[pn]['sha256'] and limits['differences']==[],'body limits lineage')
    require(limits['counts']==dict(goldenPending=452,rustRejected=499,compared=40778,matched=40778,notExportedAsBody=12000,methodPending=10000,superclassUnit=10000),'body limit populations')
    require(limits['inventoryVerified'] is False,'limited body inventory scope')
    before=archives['mpg-preflight-evidence.tgz']; br=refs['mpg-preflight-evidence.tgz']
    sn,sb=unique(before,'/preflight17-summary.json'); summary=load(sb)
    require(summary==result['preflight']['summary'],'summary/result agreement')
    require(summary['formal_plan_sha256']==pr[pn]['sha256'],'original plan linkage')
    require(summary['candidate_commit']==HEAD and summary['candidate_tree']==TREE,'summary identity')
    stages=summary['stages']; require(len(stages)==len({s['id'] for s in stages})==17,'17 distinct stages')
    require([s['id'] for s in stages]==['interval','s10-capture','above-run','above-count','width-independent','named-independent','extensible-independent','try-independent','batch2-independent','batch3-independent','batch4-independent','range-independent','certificate-scan','proof-recheck','record-projection','proof-rust-clippy','proof-rust-test'],'fixed stage order')
    require(summary['adopted_formal_parts']==[] and summary['official_pilot_executed'] is False,'no adopted full comparison')
    for x in stages:
        n,b=unique(before,'/observed/'+x['id']+'/status.json')
        require(br[n]['sha256']==x['status_sha256'] and load(b)==x['receipt'],'raw status linkage')
        require(x['receipt']['state']=='finished' and type(x['receipt']['exit']) is int and x['receipt']['exit']==0,'stage exit')
        if x['id']=='s10-capture':
            n,b=unique(before,'/logs/mpgz690edgew/s10-capture/status.json'); scope=load(b)
            require(br[n]['sha256']==x['scope64_sha256'] and scope==x['scope64'],'S10 scope linkage')
            require(scope['scopeMemoryMaxBytes']==64*1024**3 and scope['scopeSwapMaxBytes']==0,'S10 64GiB/swap0')
        else:
            n,b=unique(before,'/observed/'+x['id']+'/scope24.json'); scope=load(b)
            require(br[n]['sha256']==x['scope24_sha256'] and scope==x['scope24'],'scope24 linkage')
            require(scope['memory_max_bytes']==24*1024**3 and scope['swap_max_bytes']==0,'24GiB/swap0')
    surface=[u for u in plan['units'] if u['stage']=='surface-all']
    keys=[(k['group'],k['input']) for u in surface for k in u['keys']]
    require(len(surface)==68 and len(keys)==len(set(keys))==1951,'surface population')
    require(dict(collections.Counter(g for g,i in keys))==dict(golden=951,random=1000),'groups')
    roster=load((root/'evidence/exchange-manifest.json').read_bytes())
    require(set(keys)=={(p['group'],p['name']) for p in roster['programs']},'fixed roster')
    require(sum(p['definitions'] for p in roster['programs'])==74127,'named definition reference')
    require(sum(sum((p['coverage'] or {}).values()) for p in roster['programs'])==22535,'named coverage reference')
    s10=[load(b) for b in unique(before,'/s10-expected/expected.jsonl')[1].splitlines()]
    require(len(s10)==1951 and {(s['group'],s['input']) for s in s10}==set(keys),'S10 fixed input keys')
    # 全66実体を初回束だけで照合する。C2の補足束をC3へ流用しない。
    final_paths={str(Path(n).parent/run['final']['path']) for n,b in before.items() if n.endswith('/part.json') for run in load(b)['proofRuns']}
    require(len(final_paths)==66 and final_paths<=set(before),'all 66 final report entities present')
    supplementary_names={}
    zero_paths={str(Path(n).parent/run['final']['path']) for n,b in before.items() if n.endswith('/part.json') for run in load(b)['proofRuns'] if run['assessment']['aboveProductionLimit']==0}
    if tamper=='missing-zero-report': del before[sorted(zero_paths)[0]]
    found=collections.Counter(); proof_files=set(); all_files=set(); run_count=0; zero_count=0; parsed={}; selected_inputs=set(); counted_rows=[]
    for n,b in list(before.items()):
        if not n.endswith('/part.json'): continue
        p=load(b); require(p['exit']==dict(code=0,signal=None,timedOut=False),'part exit')
        require(p['planSha256']==pr[pn]['sha256'],'part plan')
        selected_inputs.update((k['group'],k['input']) for k in p['keys'])
        for run in p['proofRuns']:
            f=run['final']; path=str(Path(n).parent/f['path'])
            require(path in before,'final report missing')
            require(same_ref(br[path],f),'original report SHA')
            if path not in parsed: parsed[path]=load(before[path])
            report=parsed[path]; all_files.add(path); run_count+=1
            require(run['assessment']['status']=='complete','complete final assessment')
            if 'proofExchange' in report:
                require((report['group'],report['input'])==(run['key']['group'],run['key']['input']) and report['definition'] is None,'program report identity')
                exchange=report['proofExchange']
            else:
                require(report['version']==2 and report['inputKeys']==[run['key']] and report['preparationErrors']==[] and report['tailMatchAgrees'] is True,'batch report identity')
                candidates=[o['proofExchange'] for o in report['outcomes'] if 'proofExchange' in o and canon(o['proofExchange']['basis']['entry'])==canon(run['entry'])]
                require(len(candidates)==1,'batch entry identity'); exchange=candidates[0]
            queries=set(); columns={}
            for column in ('aboveProductionLimit','responses'):
                values=exchange.get(column,[]); above_records=0
                for row in values:
                    q=row['query']; used=row['usedOperations']
                    if used is not None and used>q['productionLimit']:
                        above_records+=1
                        queries.add((tuple(q['path']),q['index'],canon(q['candidate']),canon({k:q[k] for k in ('premises','goal','sorts','productionLimit','comparisonLimit')})))
                columns[column]=dict(records=len(values),above_records=above_records)
            require(len(queries)==run['assessment']['aboveProductionLimit'],'query recount')
            if queries: found[(run['key']['group'],run['key']['input'])]+=len(queries); proof_files.add(path)
            else: zero_count+=1
            supplementary=path in supplementary_names
            counted_rows.append(dict(part=p['id'],key=run['key'],entry=run['entry'],final=dict(archive='evidence/'+('mpg-preflight-zero-evidence.tgz' if supplementary else 'mpg-preflight-evidence.tgz'),member=supplementary_names.get(path,path),original=br[path],published=ref(before[path])),columns=columns,above_query_count=len(queries)))
    if tamper=='count-switch': found[('golden','testdata/packages/todo-handler')]-=1
    require(len(found)==5 and sum(found.values())==56 and len(proof_files)==9,'5 inputs / 56 queries / 9 files')
    require([(g,i,n) for (g,i),n in sorted(found.items())]==[(x['group'],x['input'],x['queries']) for x in result['preflight']['above_per_input']],'per-input agreement')
    require(run_count==192 and zero_count==182 and len(all_files)==66 and len(selected_inputs)==81,'all selected final reports read')
    outcomes=[]
    for part_name,part_bytes in sorted(before.items()):
        if not part_name.endswith('/part.json'): continue
        part=load(part_bytes); inventory={x['path']:x for x in part['artifacts']}
        for child in part['commandExits']:
            relative=Path(child['artifact']['path']).with_suffix('.outcome.log').as_posix()
            name=str(Path(part_name).parent/relative)
            require(name in before and relative in inventory,'process outcome missing')
            require(same_ref(br[name],inventory[relative]),'process outcome original artifact SHA')
            outcome=load(before[name])
            require(set(outcome)=={'version','osExit','monitorExit','reason'} and type(outcome['version']) is int and outcome['version']==1,'process outcome schema')
            require(outcome['monitorExit']==child['exit'],'monitor/child exit agreement')
            require(outcome['osExit'] is None or set(outcome['osExit'])=={'code','signal'},'OS exit distinct schema')
            outcomes.append(dict(part=part['id'],key=child['key'],phase=child['proofExchange'],member=name,original=br[name],osExit=outcome['osExit'],monitorExit=outcome['monitorExit'],reason=outcome['reason']))
    require(outcomes==result['preflight']['process_outcomes'] and len(outcomes)==result['preflight']['process_outcome_count'],'all process outcomes agree')
    if check_ledger:
        ledger=load((root/'proof-final-readback.json').read_bytes())
        require(ledger['candidate_commit']==HEAD and ledger['candidate_tree']==TREE and ledger['missing_final_report_references']==0,'final ledger identity')
        require(collections.Counter(map(canon,ledger['rows']))==collections.Counter(map(canon,counted_rows)),'all 192 ledger rows agree with report contents')
    return dict(process_outcomes=len(outcomes),readback_rows=counted_rows,status='passed',archives=len(archives),original_files=sum(len(v) for v in archives.values()),build_nodes=3,build_scope_limits_observed_nodes=['mpgz690edgew'],build_scope_limits_unobserved_nodes=['m1macmini','intelmacmini'],artifacts=28,exports=12,preflight_stages=17,scope24=16,scope64=1,inputs=1951,selected_inputs=81,proof_runs=192,zero_proof_runs=182,final_report_files=66,missing_final_report_references=0,above_inputs=5,above_queries=56,positive_reports=9,main_final_acceptance=False)

def main():
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('--root',type=Path,default=Path(__file__).resolve().parent); p.add_argument('--self-test',action='store_true'); p.add_argument('--make-ledger',type=Path); a=p.parse_args()
    if a.make_ledger:
        require(not a.make_ledger.exists(),'ledger output exists')
        result=inspect(a.root,check_package=False,check_ledger=False)
        ledger=dict(schema_version=1,candidate_commit=HEAD,candidate_tree=TREE,missing_final_report_references=0,rows=result.pop('readback_rows'))
        with a.make_ledger.open('x') as out: out.write(json.dumps(ledger,ensure_ascii=False,indent=2)+'\n')
        print(json.dumps(dict(rows=len(ledger['rows']),files=result['final_report_files']),ensure_ascii=False)); return
    result=inspect(a.root)
    result.pop('readback_rows')
    if a.self_test:
        rejected=[]
        for mode in ('wrong-tree','duplicate-stage','count-switch','missing-zero-report','invent-intel-build-scope'):
            try: inspect(a.root,tamper=mode,check_package=False)
            except ValueError: rejected.append(mode)
            else: raise ValueError('negative control was accepted: '+mode)
        result['negative_controls_rejected']=rejected
    print(json.dumps(result,ensure_ascii=False,indent=2))

if __name__=='__main__': main()
