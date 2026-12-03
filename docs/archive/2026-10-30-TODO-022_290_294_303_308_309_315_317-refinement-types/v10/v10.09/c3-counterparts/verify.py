#!/usr/bin/env python3
"""公開済みの限定コピーだけで、四部分五子の参照と観測を再照合する。"""
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys

fp=lambda b:dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest())


def require(value,message):
    if not value:raise ValueError(message)


def main():
    root=Path(sys.argv[1] if len(sys.argv)>1 else '.')
    manifest=json.loads((root/'manifest.json').read_bytes());listed={r['path'] for r in manifest['files']}
    require({p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}==listed|{'manifest.json'},'公開集合')
    for row in manifest['files']:
        name=row['path'];require(not Path(name).is_absolute() and '..' not in Path(name).parts,'相対名')
        require(not (root/name).is_symlink(),'通常ファイル')
        require(fp((root/name).read_bytes())=={k:row[k] for k in ['bytes','sha256']},'公開指紋:'+name)
    index=json.loads((root/'evidence-index.json').read_bytes());decoded={}
    for row in index['entries']:
        p=row['public'];b=(root/p['path']).read_bytes();require(fp(b)=={k:p[k] for k in ['bytes','sha256']},'圧縮指紋')
        data=gzip.decompress(b);require(fp(data)==row['decoded_public'],'展開後指紋')
        if row['transformation'].endswith('identical to original'):require(fp(data)==row['original'],'無変更の原バイト')
        require(not re.search(rb'/(?:home|Users|Volumes)/|/private/tmp/|(?:^|[\s"\(])work/',data),'個人パス')
        decoded[row['id']]=data
    info=json.loads((root/'comparison-info.json').read_bytes());b=(root/info['public']['path']).read_bytes()
    require(fp(b)=={k:info['public'][k] for k in ['bytes','sha256']},'原表圧縮指紋')
    b=gzip.decompress(b);require(fp(b)==info['decoded_public'],'原表展開後指紋');report=json.loads(b)
    summary=json.loads((root/'summary.json').read_bytes());require(summary['observed_children']==5 and summary['old_OS_exit_not_inferred'] is True and summary['whole_C3_run_acceptance'] is False,'範囲')
    require(summary['source_comparison']==info['original'] and len(report['rows'])==5,'原表の由来')
    require(len(index['entries'])==28,'限定原本28件')
    for part in summary['parts']:
        before=json.loads(decoded[part['C2']['evidence']]);after=json.loads(decoded[part['C3']['evidence']])
        require(all(before[k]==after[k] for k in ['id','stage','first','last','keys','rowKeys','expected']),'部分の固定対象')
        require((after['first'],after['last'],len(after['keys']),len(after['rowKeys']))==(part['first_inclusive'],part['last_exclusive'],part['input_keys'],part['row_keys']),'対象範囲')
        for label,data in [('C2',before),('C3',after)]:
            require(data['environment']['head']==summary['old_candidate' if label=='C2' else 'candidate'],'候補')
            require(len(data['rows'])==part[label]['rows'] and dict(Counter(r['comparison'] for r in data['rows']))==part[label]['comparisons'],'全行区分')
    total=0;inputs=0
    for row in summary['rows']:
        for label in ['C2','C3']:
            cell=row[label];part=json.loads(decoded[cell['part_evidence']]);pointer=cell['command_pointer'];require(pointer.startswith('/commandExits/'),'子ポインタ')
            child=part['commandExits'][int(pointer.rsplit('/',1)[1])]
            require(child['key']==row['key'] and child.get('proofExchange')==row['phase'],'子の役割')
            require(Path(child['argv'][0]).name==row['tool'] and ('production.json' in child['argv'][6])==row['production'],'道具・production')
            inventory={a['path']:a for a in part['artifacts']}
            for ref in row['same_exchange_inputs']:require(inventory[ref['path']]==ref,'同一交換入力');inputs+=1
            rows=[r for r in part['rows'] if all(r['key'].get(k)==v for k,v in row['key'].items())]
            require(len(rows)==cell['related_rows'] and dict(Counter(r['comparison'] for r in rows))==cell['related_comparisons'],'関連する全行')
            text=decoded[cell['log_evidence']].decode();value,end=json.JSONDecoder().raw_decode(text.lstrip());tail=text.lstrip()[end:].strip()
            require(value['result']['ok'] is True,'出力JSON')
            if label=='C2':
                require(child['exit']=={'code':2,'signal':None,'timedOut':False} and tail==cell['monitor_marker'],'旧監視記録')
                require(cell['os_exit'] is None and cell['os_exit_availability']=='unknown-not-recorded','旧OS不明')
            else:
                outcome=json.loads(decoded[cell['outcome_evidence']])
                require(outcome=={'version':1,'osExit':{'code':0,'signal':None},'monitorExit':{'code':0,'signal':None,'timedOut':False},'reason':None},'実OSと監視')
                require(child['exit']==outcome['monitorExit'] and not tail,'実子終了・末尾')
                require(all(r['comparison']=='matched' and r['reason'] is None and r['rust']['status']=='accepted' and r['lean']['status']=='accepted' for r in rows),'関連全行の実比較')
                for name in cell['report_evidence']:require(json.loads(decoded[name])['result']['ok'] is True,'production/recheck報告')
                total+=len(rows)
    require(total==summary['related_comparison_rows']==210 and inputs==30,'対象件数')
    print(json.dumps(dict(public_files=len(listed)+1,limited_originals=len(decoded),parts=4,children=5,related_rows=total,equal_exchange_references=inputs//2,whole_C3_run_acceptance=False,ssh_or_product_executions=0)))


if __name__=='__main__':main()
