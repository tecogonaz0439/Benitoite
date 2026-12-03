#!/usr/bin/env bash
set -euo pipefail
base="$HOME/src/benitoite-m014"
ops="$base/v10-c2-ops"
export GIT_OPTIONAL_LOCKS=0
date -u '+%Y-%m-%dT%H:%M:%SZ'
hostname -s
uname -a
df -k "$base"
df -i "$base"
if test "$(uname -s)" = Darwin; then
    sysctl hw.memsize vm.swapusage hw.model hw.physicalcpu hw.logicalcpu
    ps -axo pid,ppid,pcpu,pmem,comm
else
    free -b
    ps -eo pid,ppid,pcpu,pmem,comm
    loginctl show-user "$(id -un)" -p Linger -p State
fi
python3 -B - "$base" <<'PY'
from pathlib import Path
import hashlib,json,os,shutil,subprocess,sys
base=Path(sys.argv[1]);ops=base/'v10-c2-ops';head='402196448c447c2a952fa4c4cf8ba919f45cec18'
facts={'available_bytes':shutil.disk_usage(base).free,'c2_formal_exists':os.path.lexists(base/'v10-c2-formal'),'lean_caches':[]}
for name,expected in [(head+'.bundle','574cfca3661f568a134f60079cad9f8ec9b31dee7f192bdc3fcff1a84347c18c'),('import.sh','245a77fa6e67886efa0684da53da6666e3b985570aaad8c609b2d79c4b2fcc29')]:
 p=ops/name;digest=hashlib.sha256(p.read_bytes()).hexdigest();assert digest==expected;facts[name]={'bytes':p.stat().st_size,'sha256':digest}
paths=[x for x in sorted(base.iterdir()) if x.is_dir()]
paths += [base/'v10-prepare-diag-5beeec482/candidate']
for parent in paths:
 p=parent/'formal/.lake'
 if p.is_dir():
  item={'worktree':str(parent.relative_to(base)),'size_kib':int(subprocess.check_output(['du','-sk',str(p)],text=True).split()[0])}
  try:item['head']=subprocess.check_output(['git','--no-optional-locks','-C',str(parent),'rev-parse','HEAD'],text=True,stderr=subprocess.DEVNULL).strip()
  except subprocess.CalledProcessError:item['head']=None
  facts['lean_caches'].append(item)
print('FARM_PREFLIGHT_JSON '+json.dumps(facts,sort_keys=True))
PY
