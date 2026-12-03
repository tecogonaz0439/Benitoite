#!/usr/bin/env bash
set -euo pipefail
node=${1:?node}
case "$node" in m1macmini|mpgz690edgew|intelmacmini) ;; *) exit 2;; esac
base="$HOME/src/benitoite-m014"
ops="$base/v10-c2-ops"
kit="$base/v10-c1-ops/toolset-4bd6c5144ce0df92"
repo="$base/v10-c2-formal"
out="$ops/farm-live-$node-40219644"
head=402196448c447c2a952fa4c4cf8ba919f45cec18
tree=d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2
cfg="$ops/farm-config-c09c49bf8481d7db.json"
case "$node" in
 m1macmini) expected=m1macmini; cache_source="$base/v10-c1-formal" ;;
 mpgz690edgew) expected=mpgz690edgew; cache_source="$base/v10ff" ;;
 intelmacmini) expected=intelmacmini; cache_source="$base/v10ff" ;;
esac
test "$(hostname -s)" = "$expected"
test ! -e "$repo"
test ! -L "$repo"
test ! -e "$out"
mkdir "$out"
date -u '+import-start %Y-%m-%dT%H:%M:%SZ' > "$out/status"
trap 'code=$?; printf "launcher-exit %s " "$code" >> "$out/status"; date -u "+%Y-%m-%dT%H:%M:%SZ" >> "$out/status"' EXIT
export GIT_OPTIONAL_LOCKS=0
python3 -B - "$ops" <<'VERIFY'
from pathlib import Path
import hashlib,sys
ops=Path(sys.argv[1])
for name,expected in [('402196448c447c2a952fa4c4cf8ba919f45cec18.bundle','574cfca3661f568a134f60079cad9f8ec9b31dee7f192bdc3fcff1a84347c18c'),('import.sh','245a77fa6e67886efa0684da53da6666e3b985570aaad8c609b2d79c4b2fcc29')]:
 assert hashlib.sha256((ops/name).read_bytes()).hexdigest()==expected
VERIFY
if ! test -e "$cfg"; then
 (set -C; cat > "$cfg" <<'CONFIG'
{
  "version": 1,
  "candidate_commit": "402196448c447c2a952fa4c4cf8ba919f45cec18",
  "candidate_tree": "d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2",
  "run": "f-final-c2-20261202",
  "cargo_build_jobs": 3,
  "old_merged": "~/src/benitoite-m014/r50q/target/fconn-r50q4/merged-4a",
  "nodes": {
    "m1macmini": {
      "worktree": "~/src/benitoite-m014/v10-c2-formal",
      "hostname_short": "m1macmini",
      "minimum_free_bytes": 64424509440
    },
    "intelmacmini": {
      "worktree": "~/src/benitoite-m014/v10-c2-formal",
      "hostname_short": "intelmacmini",
      "minimum_free_bytes": 64424509440
    },
    "mpgz690edgew": {
      "worktree": "~/src/benitoite-m014/v10-c2-formal",
      "hostname_short": "mpgz690edgew",
      "minimum_free_bytes": 171798691840
    }
  }
}
CONFIG
 )
fi
python3 -B - "$cfg" <<'VERIFYCONFIG'
from pathlib import Path
import hashlib,sys
assert hashlib.sha256(Path(sys.argv[1]).read_bytes()).hexdigest()=='c09c49bf8481d7db482023956860b6e6690485420c60751fdf0d0fe81d9d5190'
VERIFYCONFIG
cp "$cfg" "$out/config.json"
bash "$ops/import.sh" "$head" "$tree" formal > "$out/import.log" 2>&1
test "$(git -C "$repo" rev-parse HEAD)" = "$head"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git -C "$repo" status --porcelain=v1 --untracked-files=all)"
(cd "$kit"; if command -v sha256sum >/dev/null; then sha256sum -c SHA256SUMS; else shasum -a 256 -c SHA256SUMS; fi) > "$out/operator-check.log"
test ! -e "$repo/formal/.lake"
test -d "$cache_source/formal/.lake"
cache_head=$(git -C "$cache_source" rev-parse HEAD)
git -C "$base/repo" diff --name-status "$cache_head" "$head" -- formal > "$out/formal-cache-source-changes.tsv"
python3 -B - "$cache_source" "$repo" "$out" <<'CACHE'
from pathlib import Path
from datetime import datetime,timezone
import json,subprocess,sys
source,dest,out=map(Path,sys.argv[1:]);cache=source/'formal/.lake'
record={'time_utc':datetime.now(timezone.utc).isoformat(),'source_worktree':source.name,'source_head':subprocess.check_output(['git','--no-optional-locks','-C',str(source),'rev-parse','HEAD'],text=True).strip(),'source_cache_size_kib':int(subprocess.check_output(['du','-sk',str(cache)],text=True).split()[0]),'symlinks':[{'path':str(p.relative_to(cache)),'target':str(p.readlink())} for p in sorted(cache.rglob('*')) if p.is_symlink()],'operation':'independent cp -a of Lean cache; run C2 lake build; copy no Rust target or comparison outputs'}
with (out/'lean-cache-origin.json').open('x') as f:f.write(json.dumps(record,ensure_ascii=False,indent=2)+'\n')
CACHE
cp -a "$cache_source/formal/.lake" "$repo/formal/.lake"
df -k "$base" > "$out/space-after-copy.log"
test -z "$(git -C "$repo" status --porcelain=v1 --untracked-files=all)"
cat > "$out/build.sh" <<'BUILD'
#!/usr/bin/env bash
set -euo pipefail
node=${1:?node}
base="$HOME/src/benitoite-m014"
out="$base/v10-c2-ops/farm-live-$node-40219644"
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"
date -u '+build-start %Y-%m-%dT%H:%M:%SZ' >> "$out/status"
trap 'code=$?; printf "build-exit %s " "$code" >> "$out/status"; date -u "+%Y-%m-%dT%H:%M:%SZ" >> "$out/status"' EXIT
python3 -B "$base/v10-c1-ops/toolset-4bd6c5144ce0df92/farm/run_once.py" --config "$base/v10-c2-ops/farm-config-c09c49bf8481d7db.json" "$node" build
BUILD
bash -n "$out/build.sh"
nohup bash "$out/build.sh" "$node" > "$out/build.launcher.log" 2>&1 < /dev/null &
launch_pid=$!
printf '%s\n' "$launch_pid" > "$out/build.pid"
printf 'build-launched pid=%s\n' "$launch_pid" >> "$out/status"
cat "$out/status"
