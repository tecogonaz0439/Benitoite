#!/usr/bin/env bash
# C2の終了済みbuildだけを採取する。製品を起動せず、進行中のprepare出力は含めない。
set -euo pipefail
node=${1:?node}
base="$HOME/src/benitoite-m014"
repo="$base/v10-c2-formal"
out="$base/v10-c2-ops/farm-live-$node-40219644"
run=f-final-c2-20261202
export GIT_OPTIONAL_LOCKS=0
python3 -B - "$repo" "$out" "$run" "$node" <<'PY'
from pathlib import Path
from datetime import datetime,timezone
import hashlib,json,shutil,subprocess,sys
repo,out=map(Path,sys.argv[1:3]);run=repo/'target'/sys.argv[3];node=sys.argv[4]
receipt_path=run/('farm/'+node+'-build.json');receipt=json.loads(receipt_path.read_bytes())
assert receipt['state']!='running','build still running'
assert receipt['candidate_commit']=='402196448c447c2a952fa4c4cf8ba919f45cec18' and receipt['candidate_tree']=='d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2'
files=[*['formal/.lake/build/bin/'+n for n in ['desugarDiff','builtinCheck','coverageDiff','coverageProgramDiff','surfaceCheck','surfaceCheckAll','intervalDiff']], 'target/formal-exchange/debug/examples/answer_proof_queries','target/formal-cli/debug/benitoite']
if node=='mpgz690edgew':files.append('target/release/benitoite')
inventory=[]
for name in files:
 p=repo/name;i={'path':name,'exists':p.is_file()}
 if p.is_file():
  h=hashlib.sha256()
  with p.open('rb') as s:
   while b:=s.read(1024*1024):h.update(b)
  i.update(bytes=p.stat().st_size,sha256=h.hexdigest())
 inventory.append(i)
d={'schema_version':1,'observed_at_utc':datetime.now(timezone.utc).isoformat(),'node':node,
 'git_identity':subprocess.check_output(['git','--no-optional-locks','rev-parse','HEAD','HEAD^{tree}'],cwd=repo,text=True).splitlines(),
 'git_status':subprocess.check_output(['git','--no-optional-locks','status','--porcelain=v1','--untracked-files=all'],cwd=repo,text=True),
 'available_bytes':shutil.disk_usage(repo).free,'build_receipt':receipt,
 'build_receipt_sha256':hashlib.sha256(receipt_path.read_bytes()).hexdigest(),'artifacts':inventory,
 'pilot_executed':False,'final_executed':False,'candidate_acceptance':False}
with (out/'build-final-readback.json').open('x') as f:f.write(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
PY
args=(
    -C "$base/v10-c2-ops"
    "farm-live-$node-40219644/status"
    "farm-live-$node-40219644/import.log"
    "farm-live-$node-40219644/config.json"
    "farm-live-$node-40219644/operator-check.log"
    "farm-live-$node-40219644/formal-cache-source-changes.tsv"
    "farm-live-$node-40219644/lean-cache-origin.json"
    "farm-live-$node-40219644/space-after-copy.log"
    "farm-live-$node-40219644/build.sh"
    "farm-live-$node-40219644/build.pid"
    "farm-live-$node-40219644/build.launcher.log"
    "farm-live-$node-40219644/build-final-readback.json"
    -C "$repo"
    "target/$run/farm/$node-build.json"
    "target/$run/logs/$node/identity"
    "target/$run/logs/$node/lake-build"
    "target/$run/logs/$node/rust-answerer"
    "target/$run/logs/$node/rust-exchange-cli"
    "target/$run/toolchains.tree.json"
)
if test "$node" = mpgz690edgew; then
    args+=("target/$run/logs/$node/systemd" "target/$run/logs/$node/rust-product-cli" "target/$run/cli.tree.json")
fi
tar -czf - "${args[@]}"
