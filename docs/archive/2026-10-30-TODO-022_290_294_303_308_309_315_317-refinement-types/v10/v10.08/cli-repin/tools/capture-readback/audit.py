#!/usr/bin/env python3
"""既存観測だけを読み直す。製品・ビルド・ネットワークを起動しない。"""
import base64
import collections
import hashlib
import json
from pathlib import Path
import os

HERE = Path(__file__).resolve().parent
BASE = Path(os.environ['CLI_OBSERVATIONS'])
CAP = BASE / 'capture'
REPO = Path(os.environ['CLI_CANDIDATE_REPO'])
DOC = REPO / 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/cli-expectations.md'
C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'

def sha(b): return hashlib.sha256(b).hexdigest()
def read(p): return json.loads(p.read_bytes())
def save(name, value):
    (HERE / name).write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')
def walk(v):
    yield v
    if isinstance(v, dict):
        for x in v.values(): yield from walk(x)
    elif isinstance(v, list):
        for x in v: yield from walk(x)
def norm_files(v, fn):
    if isinstance(v,list): return [norm_files(x,fn) for x in v]
    if isinstance(v,dict): return {k: fn(x) if k=='file' else norm_files(x,fn) for k,x in v.items()}
    return v
def values(raw):
    out=[]
    for line in raw.splitlines():
        try: out.append(json.loads(line))
        except (ValueError,UnicodeDecodeError): pass
    return out
def source_path(s): return (DOC.parent if s.startswith('cli-inputs/') else REPO)/s

def main():
    manifest=read(CAP/'manifest.json'); rows=read(CAP/'rows.json'); expected=read(BASE/'expected.json')
    observations=[json.loads(line) for line in (CAP/'observations.jsonl').read_bytes().splitlines()]
    expected_by={x['id']:x for x in expected['rows']}; plan={x['id']:x for x in rows if x['kind']=='execute'}
    obs_by={x['id']:x for x in observations}; issues=[]; checks=collections.Counter(); refs=[]; summaries=[]
    def check(what, ok, detail=None):
        checks[what]+=1
        if not ok: issues.append({'check':what,'detail':detail})
    check('568対象と観測ID一致',set(plan)==set(obs_by) and len(observations)==568 and len(obs_by)==568)
    check('全821台帳ID一致',set(expected_by)=={x['id'] for x in rows} and len(rows)==821)
    check('PID重複なし',len({x.get('pid') for x in observations})==568)
    check('固定binary開始終了指紋',manifest['binary_sha256']==manifest['binary_final_sha256'])
    for path,expected_sha in expected['input_hashes'].items():
        data=source_path(path).read_bytes()
        check('718固定書類の再ハッシュ',sha(data)==expected_sha,path)
    file_inventory=[]
    for p in sorted(BASE.rglob('*')):
        if p.is_file():
            data=p.read_bytes();file_inventory.append(dict(path=str(p.relative_to(BASE)),bytes=len(data),sha256=sha(data)))
    def file_check(path,n,h,context):
        p=CAP/path;data=p.read_bytes();refs.append(path)
        check('参照生ファイルbytes/SHA',len(data)==n and sha(data)==h,context)
        return data
    primitive=[]; continuations=[]; producers=collections.Counter(); preflights=[]; prior_finished=0; side_effects=[]
    for o in observations:
        i=o['id'];r=plan[i];e=expected_by[i]; context={'id':i}
        check('status captured・非timeout・整数終了',o['status']=='captured' and o['timed_out'] is False and isinstance(o['exit_code'],int),i)
        check('開始終了時刻・PID',o['pid']>0 and o['finished_monotonic_ns']>o['started_monotonic_ns'],i)
        check('行を順次起動',o['started_monotonic_ns']>=prior_finished,i)
        prior_finished=o['finished_monotonic_ns']
        check('各起動binary指紋',o['binary_sha256']==manifest['binary_sha256'],i)
        check('行別result原本一致',read(CAP/'cases'/o['section']/o['case']/'result.json')==o,i)
        check('argv原票一致',o['argv']==r['argv']==e['argv'],i)
        check('cwd配置',str(Path(o['root'])/r['cwd_relative'])==o['cwd'] or str(Path(o['root'])/r['cwd_relative']).rstrip('/.')==o['cwd'],i)
        env={'HOME':o['root']+'/home','LC_ALL':'C','TZ':'UTC'};instr=r['environment_instruction']
        if instr=='HOME 未設定': env.pop('HOME')
        elif instr.startswith('HOME='): env['HOME']=instr[5:].replace('<root>',o['root'])
        elif instr=='BENITOITE_DEV_PROOF_ATTEMPTS=1':env['BENITOITE_DEV_PROOF_ATTEMPTS']='1'
        if instr.startswith('PATH='):env['PATH']=str(Path(manifest['binary']).parent)
        check('固定環境',o['environment']==env,i)
        check('開発用変数の削除',set(o['unset_environment'])=={'BENITOITE_DEV_PANIC','BENITOITE_DEV_IO_MODE','BENITOITE_DEV_PROOF_ATTEMPTS','NO_COLOR'}-set(env),i)
        if '0444' in instr:
            f=o['before_files']['main.bnt'];check('0444と非root所有者',f['mode']=='0o444' and f['uid']!=0,i)
        if '0755' in instr:
            target='main.bnt' if instr.startswith('main.bnt') else str(Path(r['cwd_relative'])/r['argv'][0])
            import posixpath
            target=posixpath.normpath(target)
            check('実行スクリプト0755',o['before_files'][target]['mode']=='0o755',i)
        check('応答入力を送っていない',o['stdin']=='EOF' and o['response_input_sent'] is False,i)
        args=[]
        for a in r['argv']:
            if isinstance(a,dict):args.append(a['bytesHex'])
            else:
                for old,new in o['substitutions'].items():a=a.replace(old,new)
                args.append(a.encode().hex())
        if not instr.startswith('PATH='):args.insert(0,manifest['binary'].encode().hex())
        check('OSへ渡したargv生バイト',o['actual_argv_hex']==args,i)
        check('入力コピー台帳一致',[(x['destination'],x['source']) for x in o['input_files']]==[(x['destination'],x['source']) for x in r['copies']],i)
        for f in o['input_files']:
            data=source_path(f['source']).read_bytes();check('入力原本SHA',sha(data)==f['source_sha256']==expected['input_hashes'][f['source']],{'id':i,'source':f['source']})
            applied={}
            for a,b in o['substitutions'].items():
                if a.encode() in data:data=data.replace(a.encode(),b.encode());applied[a]=b
            check('入力置換と配置SHA',sha(data)==f['sha256'] and len(data)==f['bytes'] and applied==f['substitutions'] and o['before_files'][f['destination']]['sha256']==sha(data),{'id':i,'file':f['destination']})
        for phase in ['before_files','after_files']:
            for name,f in o[phase].items():
                if f['kind']=='file':file_check(f['content_file'],f['bytes'],f['sha256'],{'id':i,'phase':phase,'file':name})
        if o.get('continue_from'):
            prior=obs_by[o['continue_from']]; diffs=[]; overwrites={x['destination'] for x in r['copies']}
            for name,old in prior['after_files'].items():
                new=o['before_files'].get(name)
                if old['kind']=='file' and name not in overwrites:
                    keys=['kind','bytes','sha256','mode','mtime_ns','uid','gid']
                    if instr.startswith('main.bnt を') and name=='main.bnt':keys.remove('mode')
                    if any(old.get(k)!=new.get(k) for k in keys):diffs.append(name)
            ok=not diffs and o['root']==prior['root'] and prior['exit_code']==0
            check('継続状態を前行afterから保存',ok,{'id':i,'from':prior['id'],'differences':diffs})
            continuations.append(dict(id=i,prior=prior['id'],copied=sorted(overwrites),equal_other_file_content_and_mode=ok))
        raw={s:file_check(o[s+'_file'],o[s+'_bytes'],o[s+'_sha256'],{'id':i,'stream':s}) for s in ['stdout','stderr']}
        for s,data in raw.items():
            check('埋込テキストと生バイト',data.decode('utf-8',errors='replace')==o[s],{'id':i,'stream':s})
            expected_offset=0
            for event in [x for x in o['stream_events'] if x['stream']==s]:
                check('ストリームイベント範囲',0<=event['offset']<=len(data) and event['offset']+event['bytes']<=len(data),{'id':i,'stream':s})
                check('ストリームイベント連続',event['offset']==expected_offset,{'id':i,'stream':s})
                expected_offset+=event['bytes']
            check('ストリームイベント全バイト',expected_offset==len(data),{'id':i,'stream':s})
        parsed={s:values(v) for s,v in raw.items()}
        ds=[];seen=set()
        for d in walk(parsed):
            if isinstance(d,dict) and 'code' in d and 'severity' in d:
                key=json.dumps(d,sort_keys=True)
                if key not in seen:ds.append(d);seen.add(key)
            if isinstance(d,dict) and isinstance(d.get('producer'),dict):producers[json.dumps(d['producer'],sort_keys=True)]+=1
        for a in e.get('assertions',[]):
            op=a['op'];ok=True;actual=None
            if op=='exit':ok=o['exit_code']==a['value'];actual=o['exit_code']
            elif op=='bytes':
                actual=raw[a['stream']].replace(o['root'].encode(),b'<root>');ok=actual==base64.b64decode(a['base64']);actual=actual.decode(errors='replace')
            elif op=='diagnostic':ok=any(d['code']==a['code'] for d in ds) or a['code'].encode() in raw['stderr'];actual=[d['code'] for d in ds]
            elif op=='position' and ds:
                ok=any((not a['code'] or d['code']==a['code']) and (not a['file'] or d.get('primary',{}).get('file','').endswith(a['file'])) and d.get('primary',{}).get('start',{}).get('offset')==a['start'] and d.get('primary',{}).get('end',{}).get('offset')==a['end'] for d in ds);actual=[d.get('primary') for d in ds]
            elif op=='golden':
                actual=norm_files(ds,lambda s:Path(s).name);ok=actual==norm_files(a['diagnostics'],lambda s:Path(s).name)
            if not ok:primitive.append(dict(id=i,line=o['line'],assertion=a,actual=actual))
        pfs=[x for x in parsed['stderr'] if isinstance(x,dict) and x.get('kind')=='runPreflight']
        for event in o['stream_events']:
            if event.get('preflight'):
                preflights.append(dict(id=i,event=event,finished=o['finished_monotonic_ns']))
                check('子完了前preflight読取',event['monotonic_ns']<o['finished_monotonic_ns'] and event['preflight']==dict(child_alive=True,child_poll=None,stdin='EOF',response_input_sent=False),i)
        if o['section']=='O096' and o['case'].endswith('-run'):
            target_expected=b'cwd target+' if o['case'].startswith('append') else b'new' if o['case'].startswith('write') else b'cwd target'
            details={}
            for name,wanted in [('data/a',target_expected),('a',b'root decoy'),('decoy/a',b'io decoy')]:
                actual=(CAP/o['after_files'][name]['content_file']).read_bytes()
                check('O096実行後ファイル契約',actual==wanted,{'id':i,'file':name});details[name]=dict(bytes=len(actual),sha256=sha(actual),hex=actual.hex())
            side_effects.append(dict(id=i,exit_code=o['exit_code'],files=details))
        if i=='O095/unchanged':
            strip=lambda d:{k:{a:b for a,b in v.items() if a!='content_file'} for k,v in d.items()}
            check('unchanged操作の全snapshot不変',strip(o['before_files'])==strip(o['after_files']))
        summaries.append(dict(id=i,line=o['line'],exit_code=o['exit_code'],status=o['status'],timed_out=o['timed_out'],duration_ns=o['finished_monotonic_ns']-o['started_monotonic_ns'],stdout_file=o['stdout_file'],stdout_bytes=o['stdout_bytes'],stdout_sha256=o['stdout_sha256'],stderr_file=o['stderr_file'],stderr_bytes=o['stderr_bytes'],stderr_sha256=o['stderr_sha256'],diagnostics=[dict(code=d['code'],severity=d['severity'],primary=d.get('primary')) for d in ds],preflight_count=len(pfs)))
    diag=[]
    for case in read(HERE.parent/'repin/diagnostic-expectations.json')['cases']:
        o=obs_by[case['id']];actual=json.loads((CAP/o['stdout_file']).read_bytes())['diagnostics'];allowed={case['placement'],o['root']+'/'+case['placement']};bad=[]
        def normalize(s):
            if s not in allowed:bad.append(s)
            return case['placement'] if s in allowed else s
        normalized=norm_files(actual,normalize);ok=not bad and normalized==case['expected_diagnostics']
        check('承認3行5診断全構造',ok,case['id'])
        diag.append(dict(id=case['id'],line=case['line'],diagnostic_count=len(actual),equal=ok,actual=actual,expected=case['expected_diagnostics'],unexpected_files=bad))
    producer_values=[json.loads(x) for x in producers]
    for p in producer_values:check('producer候補版とtarget',p.get('version')=='0.0.14' and p.get('build',{}).get('commit')==C and p.get('build',{}).get('target')=='x86_64-unknown-linux-gnu',p)
    http=obs_by['O096/http-retained'];request=(CAP/http['http']['connections'][0]['file']).read_bytes()
    for cn in http['http']['connections']:file_check(cn['file'],cn['bytes'],cn['sha256'],'HTTP受信')
    check('HTTP要求固定契約',request.startswith(b'POST /retained?q=%2F HTTP/1.1\r\n') and request.lower().count(b'x-probe: one\r\n')==1 and request.lower().count(b'x-probe: two\r\n')==1 and request.split(b'\r\n\r\n',1)[1]=='posted猫'.encode() and http['http']['retained_connections']==1 and http['http']['decoy_connections']==0 and not http['http']['errors'])
    save('file-inventory.json',file_inventory);save('rows.json',summaries);save('machine-assertion-differences.json',primitive);save('refrozen-diagnostics.json',diag);save('side-effects.json',side_effects)
    save('summary.json',dict(candidate=C,expected_sha256=sha((BASE/'expected.json').read_bytes()),manifest_sha256=sha((CAP/'manifest.json').read_bytes()),observations_sha256=sha((CAP/'observations.jsonl').read_bytes()),targets=len(plan),observations=len(observations),unique_pids=len({o['pid'] for o in observations}),statuses=dict(collections.Counter(o['status'] for o in observations)),exits=dict(collections.Counter(o['exit_code'] for o in observations)),timeouts=sum(o['timed_out'] for o in observations),blocked=sum(o['status']=='blocked' for o in observations),files=len(file_inventory),file_bytes=sum(x['bytes'] for x in file_inventory),referenced_file_checks=len(refs),unique_referenced_files=len(set(refs)),checks=dict(checks),integrity_issues=issues,machine_assertion_difference_count=len(primitive),machine_assertion_difference_rows=sorted({x['id'] for x in primitive}),continuations=continuations,producers=[dict(value=json.loads(x),occurrences=n) for x,n in producers.items()],preflight_events=preflights,http_request_hex=request.hex(),http=http['http']))
    print(json.dumps(dict(rows=len(observations),files=len(file_inventory),integrity_issues=issues,machine_differences=len(primitive),different_rows=len({x['id'] for x in primitive}),diagnostics=diag and [(x['id'],x['equal']) for x in diag]),ensure_ascii=False))

if __name__=='__main__':main()
