"""A3の実行ログと控えの大きさ・SHA-256・計時を集める。"""
from pathlib import Path
import argparse
import hashlib
import json
import re
from datetime import datetime, timezone
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--checkpoints',required=True)
args=parser.parse_args()
cp=Path(args.checkpoints)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def clean(x):
    if isinstance(x,str):return x.replace(str(cp),'<checkpoints>').replace(str(REPO),'<repo>')
    if isinstance(x,list):return [clean(y) for y in x]
    if isinstance(x,dict):return {k:clean(v) for k,v in x.items()}
    return x
logs=[]
for p in sorted(list(cp.glob('A3*.log'))+list(HERE.glob('A3*.log'))):
    if p.parent==HERE and p.name in {"A3-final-build-summary.log","A3-acceptance-audit.log"}:continue
    text=p.read_text()
    ms=re.findall(r'^A1_MEASUREMENT (.*)$',text,re.M)
    if not ms:continue
    m=json.loads(ms[-1]);m['file']=p.name
    m['bytes']=p.stat().st_size;m['sha256']=sha(p)
    m['error_lines']=len(re.findall(r'^(?:error:|[^\n]*?\.lean:\d+:\d+: error:)',text,re.M))
    m['location']='checkpoints' if p.parent==cp else 'r10b/lean'
    logs.append(clean(m))
patches=[{'file':p.name,'bytes':p.stat().st_size,'sha256':sha(p)} for p in sorted(cp.glob('A3-*.patch'))]
(HERE/'A3-command-evidence.json').write_text(json.dumps({'stageBase':'f6708d194482150cb9ce4ead6659d793a9f5e106',
    'logs':logs,'measuredWallTotalSeconds':round(sum(x['wall_seconds'] for x in logs),3),
    'timeoutCount':sum(x['timeout'] for x in logs)},ensure_ascii=False,indent=2)+'\n')
(HERE/'A3-checkpoints.json').write_text(json.dumps({'stageBase':'f6708d194482150cb9ce4ead6659d793a9f5e106','patches':patches},indent=2)+'\n')
print('計時付きログ:',len(logs),'累計秒:',round(sum(x['wall_seconds'] for x in logs),3),'timeout:',sum(x['timeout'] for x in logs))
print('控え:',len(patches))
