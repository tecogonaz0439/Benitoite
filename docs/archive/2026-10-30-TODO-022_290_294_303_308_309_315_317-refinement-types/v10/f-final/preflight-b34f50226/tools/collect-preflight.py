#!/usr/bin/env python3
"""終了済みC3 .06の狭い原本集合をstdoutへ圧縮する。再実行/中央一時tarなし。"""
from datetime import datetime,timezone
import hashlib
import io
import json
from pathlib import Path
import sys
import tarfile

head='b34f502269fa717c98150c05cc792f2a10e42012'
tree='498a7086df56c14e50801f92925781d4a398b79f'
base=Path.home()/'src/benitoite-m014'
repo=base/'v10-c3-formal';root=repo/'target/f-final-c3-20261202'
before=repo/'target/f-final-c3-20261202-preflight17'
out=base/'v10-c3-ops/farm-live-mpgz690edgew-b34f5022'
def read(p):return json.loads(p.read_bytes())
def sha(b):return hashlib.sha256(b).hexdigest()
summary=read(before/'preflight17-summary.json')
assert (summary['candidate_commit'],summary['candidate_tree'],summary['state'],summary['exit'])==(head,tree,'finished',0)
assert len(summary['stages'])==17 and summary['adopted_formal_parts']==[] and summary['official_pilot_executed'] is False
plan=(root/'prep/execution-plan.json').read_bytes();assert sha(plan)==summary['formal_plan_sha256']
files={}
def take(path):
    assert path.is_file() and not path.is_symlink(),str(path)
    name=str(path.relative_to(base));data=path.read_bytes()
    if name in files:assert files[name]==data
    files[name]=data
    return data
take(root/'farm/mpgz690edgew-preflight17.json')
for name in ['preparation.status','preparation.pid','preparation.launcher.log','follow-preparation.sh','follow-preparation-r2.sh','preparation-r2.status','preparation-r2.pid','preflight17-r2.launcher.log','preflight-independent-readback.json']:
    take(out/name)
for name in ['preflight17-summary.json','above-parts.json','s10-expected/capture.json','s10-expected/expected.jsonl']:
    take(before/name)
for path in sorted((before/'observed').rglob('*')):
    if path.is_file():take(path)
for path in sorted((before/'logs/mpgz690edgew/s10-capture').glob('*')):
    if path.is_file():take(path)
identifiers=read(before/'above-parts.json');assert len(identifiers)==len(set(identifiers))==3
all_runs=0;all_inputs=0;reports={}
for identifier in identifiers:
    part_path=before/'above-probe'/identifier/'part.json';part=read(part_path);take(part_path)
    assert part['planSha256']==sha(plan) and part['exit']==dict(code=0,signal=None,timedOut=False)
    all_inputs+=len(part['keys'])
    for run in part['proofRuns']:
        all_runs+=1;ref=run['final'];path=part_path.parent/ref['path']
        assert not Path(ref['path']).is_absolute() and '..' not in Path(ref['path']).parts
        data=take(path);assert len(data)==ref['bytes'] and sha(data)==ref['sha256']
        reports[str(path.relative_to(base))]=dict(bytes=len(data),sha256=sha(data))
    # OS終了と監視結果の小さい副次ログだけも保持し、巨大なcommand.logを無条件に足さない。
    for path in sorted(part_path.parent.rglob('*.outcome.log')):take(path)
assert all_inputs==81 and all_runs==192 and len(reports)==66
expected=files[str((before/'s10-expected/expected.jsonl').relative_to(base))]
assert len(expected.splitlines())==1951
manifest=dict(version=1,candidate_commit=head,candidate_tree=tree,run=root.name,collected_at_utc=datetime.now(timezone.utc).isoformat(),
              selection='17 status/scope/logs; three part.json; all final proof reports; S10 expected1951; small OS outcome logs',
              observed_parts=3,observed_inputs=all_inputs,proof_runs=all_runs,distinct_final_reports=len(reports),
              final_reports=reports,files=[dict(path=n,bytes=len(b),sha256=sha(b)) for n,b in sorted(files.items())],
              all1951_inputs_proof_excess_zero_claimed=False,product_or_SSH_or_Git_execution=False)
metadata=(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n').encode()
with tarfile.open(fileobj=sys.stdout.buffer,mode='w|gz') as tar:
    for name,data in [('collection.json',metadata),*sorted(files.items())]:
        info=tarfile.TarInfo(name);info.size=len(data);info.mode=0o644;tar.addfile(info,io.BytesIO(data))
