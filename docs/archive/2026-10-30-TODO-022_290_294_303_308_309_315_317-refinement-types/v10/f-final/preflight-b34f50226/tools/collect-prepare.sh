#!/usr/bin/env bash
# 終了済みprepareを回収する。writer本体やbundleの大きな全出力は複写せず目録を保つ。
set -euo pipefail
base="$HOME/src/benitoite-m014"
repo="$base/v10-c3-formal"
run=f-final-c3-20261202
root="$repo/target/$run"
out="$base/v10-c3-ops/farm-live-mpgz690edgew-b34f5022"
S="$repo/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/f-final"
export GIT_OPTIONAL_LOCKS=0
test "$(hostname -s)" = mpgz690edgew
test "$(git -C "$repo" rev-parse HEAD)" = b34f502269fa717c98150c05cc792f2a10e42012
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = 498a7086df56c14e50801f92925781d4a398b79f
python3 -B - "$root/farm/mpgz690edgew-prepare.json" <<'CHECK'
from pathlib import Path
import json,sys
d=json.loads(Path(sys.argv[1]).read_bytes());assert d['state']=='finished' and d['exit']==0
CHECK
# 正式launch.mdのprepare後の別操作。出力は新規作成し、既存なら全件照合する。
if ! test -e "$root/writer.tree.json"; then
    python3 -B "$S/observe.py" manifest "$root/writer" "$root/writer.tree.json" > "$out/writer-manifest.log" 2>&1
else
    python3 -B "$S/observe.py" check "$root/writer" "$root/writer.tree.json" > "$out/writer-manifest-check.log" 2>&1
fi
python3 -B - "$root" "$out" <<'SUMMARY'
from pathlib import Path
from datetime import datetime,timezone
import hashlib,json,sys
root,out=map(Path,sys.argv[1:]);paths=['writer.tree.json','draft/execution-plan.json','draft/expected-diff.json','prep/execution-plan.json','prep/expected-diff.json','body-limits.json','parts.tsv','allocations.json','prep.tree.json','scripts.tree.json']
files=[]
for name in paths:
 p=root/name;b=p.read_bytes();files.append(dict(path=name,bytes=len(b),sha256=hashlib.sha256(b).hexdigest()))
exports=[]
for name in ['prep/export/logs/exits.json','prep/bundle/export-logs/exits.json']:
 p=root/name
 if p.is_file():
  b=p.read_bytes();exports.append(dict(path=name,bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),records=json.loads(b)))
assert exports,'missing internal export exits'
record={'schema_version':1,'observed_at_utc':datetime.now(timezone.utc).isoformat(),'candidate_commit':'b34f502269fa717c98150c05cc792f2a10e42012','candidate_tree':'498a7086df56c14e50801f92925781d4a398b79f','metadata':files,'internal_exports':exports,'large_writer_and_bundle_copied':False,'pilot_executed':False,'candidate_acceptance':False}
with (out/'prepare-readback.json').open('x') as f:f.write(json.dumps(record,ensure_ascii=False,indent=2)+'\n')
SUMMARY
args=(
    -C "$base/v10-c3-ops"
    farm-live-mpgz690edgew-b34f5022/prepare-readback.json
    farm-live-mpgz690edgew-b34f5022/prepare-r2.launcher.log
    -C "$repo"
    "target/$run/farm/mpgz690edgew-prepare.json"
    "target/$run/writer.tree.json"
    "target/$run/draft"
    "target/$run/prep/execution-plan.json"
    "target/$run/prep/expected-diff.json"
    "target/$run/body-limits.json"
    "target/$run/parts.tsv"
    "target/$run/allocations.json"
    "target/$run/prep.tree.json"
    "target/$run/scripts.tree.json"
)
for label in fixed-inputs writer draft prepare body-limits allocate prep-manifest; do
    args+=("target/$run/logs/mpgz690edgew/$label")
done
for relative in prep/export/logs prep/bundle/export-logs; do
    if test -d "$root/$relative"; then args+=("target/$run/$relative"); fi
done
tar -czf - "${args[@]}"
