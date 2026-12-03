#!/usr/bin/env bash
# C3中央の親からの引渡し後だけ、build終了0→prepare→17段を直列で一回行う。
set -euo pipefail
base="$HOME/src/benitoite-m014"
ops="$base/v10-c3-ops"
out="$ops/farm-live-mpgz690edgew-b34f5022"
test "$(hostname -s)" = mpgz690edgew
test ! -e "$out/preparation-r2.status"
test ! -e "$out/follow-preparation-r2.sh"
cat > "$out/follow-preparation-r2.sh" <<'FOLLOW'
#!/usr/bin/env bash
set -euo pipefail
base="$HOME/src/benitoite-m014"
out="$base/v10-c3-ops/farm-live-mpgz690edgew-b34f5022"
run="$base/v10-c3-formal/target/f-final-c3-20261202"
kit="$base/v10-c3-ops/farm-kit-73bd316a807ce908/farm"
cfg="$base/v10-c3-ops/farm-config-a0c47687760c11f7.json"
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"
phase=wait-build
date -u '+waiting-for-build %Y-%m-%dT%H:%M:%SZ' > "$out/preparation-r2.status"
trap 'code=$?; printf "preparation-exit %s phase=%s " "$code" "$phase" >> "$out/preparation-r2.status"; date -u "+%Y-%m-%dT%H:%M:%SZ" >> "$out/preparation-r2.status"' EXIT
python3 -B - "$run/farm/mpgz690edgew-build.json" "$out/status" "$out/build-receipt-at-handoff-r2.json" <<'WAIT'
from pathlib import Path
import json,sys,time
receipt,status,saved=map(Path,sys.argv[1:])
assert not (receipt.parent/'mpgz690edgew-prepare.json').exists(), 'formal prepare already started'
assert not (receipt.parent/'mpgz690edgew-preflight17.json').exists(), 'formal preflight17 already started'
assert receipt.parent.parent.name=='f-final-c3-20261202'
while True:
 try: data=json.loads(receipt.read_bytes())
 except (FileNotFoundError,json.JSONDecodeError): data=None
 if data is not None and data.get('state')!='running':
  assert data['state']=='finished' and type(data['exit']) is int and data['exit']==0, 'build did not finish with exit 0'
  assert data['candidate_commit']=='b34f502269fa717c98150c05cc792f2a10e42012' and data['candidate_tree']=='498a7086df56c14e50801f92925781d4a398b79f'
  assert data['run']=='f-final-c3-20261202' and data['config_sha256']=='a0c47687760c11f798e066a7575461d413283c3049edb2440190cc8141a8eb24'
  with saved.open('xb') as f:f.write(receipt.read_bytes())
  break
 if 'build-exit ' in status.read_text():
  raise SystemExit('build shell ended without a completed successful wrapper receipt; do not prepare')
 time.sleep(15)
WAIT
phase=prepare
date -u '+prepare-start %Y-%m-%dT%H:%M:%SZ' >> "$out/preparation-r2.status"
python3 -B "$kit/run_once.py" --config "$cfg" mpgz690edgew prepare > "$out/prepare-r2.launcher.log" 2>&1
date -u '+prepare-exit-0 %Y-%m-%dT%H:%M:%SZ' >> "$out/preparation-r2.status"
phase=preflight17
date -u '+preflight17-start %Y-%m-%dT%H:%M:%SZ' >> "$out/preparation-r2.status"
python3 -B "$kit/run_once.py" --config "$cfg" mpgz690edgew preflight17 > "$out/preflight17-r2.launcher.log" 2>&1
date -u '+preflight17-exit-0 %Y-%m-%dT%H:%M:%SZ' >> "$out/preparation-r2.status"
phase=finished-stopped-before-pilot
FOLLOW
bash -n "$out/follow-preparation-r2.sh"
nohup bash "$out/follow-preparation-r2.sh" > "$out/preparation-r2.launcher.log" 2>&1 < /dev/null &
pid=$!
printf '%s\n' "$pid" > "$out/preparation-r2.pid"
printf 'preparation-follow-launched pid=%s\n' "$pid"
