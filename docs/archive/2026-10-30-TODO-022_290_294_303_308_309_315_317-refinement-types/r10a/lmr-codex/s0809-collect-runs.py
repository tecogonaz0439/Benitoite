"""段08/09の三担当の実行メタデータを同じ列へそろえる。"""
from pathlib import Path
import hashlib, json, re
record=Path(__file__).resolve().parent
external=record.parents[3].parent/'Benitoite'/'work'/'m014'/'lmr'/'codex-checkpoints'
rows=[]
for name in ['s0809-runs.jsonl','s0809-formation-runs.jsonl','s0809-calls-runs.jsonl']:
    for line in (record/name).read_text().splitlines():
        r=json.loads(line)
        if 'id' in r:
            r={**r,'name':r['id'],'command':r['argv'],'wall_seconds':r['seconds'],'finished':r['time']}
            r.pop('id'); r.pop('argv'); r.pop('seconds'); r.pop('time')
        raw=(external/(r['name']+'.log')).read_bytes()
        assert len(raw)==r['bytes'] and hashlib.sha256(raw).hexdigest()==r['sha256'],r['name']
        r['errors']=raw.count(b'error:')
        r['lean_diagnostics']=len(re.findall(rb'^error: .*\.lean:',raw,re.M))
        rows.append(r)
rows.sort(key=lambda r:r['finished'])
assert len({r['name'] for r in rows})==len(rows)
(record/'s0809-all-runs.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in rows))
targets=[r for r in rows if 'target-' in r['name']]
print(json.dumps({'runs':len(rows),'targets':len(targets),'target_success':sum(r['exit']==0 for r in targets),
    'target_failures':sum(r['exit']!=0 for r in targets),'target_seconds':round(sum(r['wall_seconds'] for r in targets),3),
    'target_diagnostics':sum(r['lean_diagnostics'] for r in targets),
    'longest_command_seconds':max(r['wall_seconds'] for r in rows)},ensure_ascii=False))
