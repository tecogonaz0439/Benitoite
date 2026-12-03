#!/usr/bin/env bash
# C3専用の新しい木とrun。旧C2の結果は実行証拠として採用しない。
set -euo pipefail
node=${1:?node}
case "$node" in
 m1macmini) expected=m1macmini ;;
 intelmacmini) expected=intelmacmini ;;
 mpgz690edgew) expected=mpgz690edgew ;;
 *) exit 2 ;;
esac
test "$(hostname -s)" = "$expected"
base="$HOME/src/benitoite-m014"
ops="$base/v10-c3-ops"
repo="$base/v10-c3-formal"
store="$base/repo"
out="$ops/farm-live-$node-b34f5022"
kit="$ops/farm-kit-73bd316a807ce908/farm"
cfg="$ops/farm-config-a0c47687760c11f7.json"
head=b34f502269fa717c98150c05cc792f2a10e42012
tree=498a7086df56c14e50801f92925781d4a398b79f
cache_source="$base/v10-c2-formal"
test ! -e "$repo"; test ! -L "$repo"; test ! -e "$out"; test ! -L "$out"
python3 -B - "$ops/$head.bundle" "$kit/package-manifest.json" "$cfg" "$kit" <<'PIN'
from pathlib import Path
import hashlib,json,sys
pins=['e8aac4b69f8864f44d25382178d1d947e6a1a700cdfe1c8e2ac304fe66cd5a12','73bd316a807ce90852b481a8039259bd970135d6ae18e3ec693ce1aa51c3106d','a0c47687760c11f798e066a7575461d413283c3049edb2440190cc8141a8eb24']
for name,pin in zip(sys.argv[1:4],pins):assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==pin
kit=Path(sys.argv[4]);j=json.loads((kit/'package-manifest.json').read_bytes())
for row in j['operational_files']:
 b=(kit/row['path']).read_bytes();assert len(b)==row['bytes'] and hashlib.sha256(b).hexdigest()==row['sha256']
PIN
export GIT_OPTIONAL_LOCKS=0
test "$(git -C "$store" rev-parse "$head^{tree}")" = "$tree"
git -C "$store" merge-base --is-ancestor 402196448c447c2a952fa4c4cf8ba919f45cec18 "$head"
mkdir "$out"
date -u '+import-start %Y-%m-%dT%H:%M:%SZ' > "$out/status"
trap 'code=$?; printf "import-launcher-exit %s " "$code" >> "$out/status"; date -u "+%Y-%m-%dT%H:%M:%SZ" >> "$out/status"' EXIT
cp "$cfg" "$out/config.json"
git -C "$store" worktree add --quiet --detach "$repo" "$head" > "$out/import.log" 2>&1
test "$(git -C "$repo" rev-parse HEAD)" = "$head"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git -C "$repo" status --porcelain=v1 --untracked-files=all)"
test "$(git -C "$cache_source" rev-parse HEAD)" = 402196448c447c2a952fa4c4cf8ba919f45cec18
git -C "$store" diff --name-status 402196448c447c2a952fa4c4cf8ba919f45cec18 "$head" -- formal > "$out/formal-cache-source-changes.tsv"
python3 -B - "$cache_source" "$repo" "$out" "$kit/reviewed-sources.json" <<'CACHE'
from pathlib import Path
from datetime import datetime,timezone
import hashlib,json,shutil,subprocess,sys
source,repo,out,reviewed=map(Path,sys.argv[1:]);cache=source/'formal/.lake'
assert cache.is_dir() and not (repo/'formal/.lake').exists()
for row in json.loads(reviewed.read_bytes())['files']:
 b=(repo/row['path']).read_bytes();assert len(b)==row['bytes'] and hashlib.sha256(b).hexdigest()==row['sha256']
record=dict(time_utc=datetime.now(timezone.utc).isoformat(),source_worktree=source.name,source_head='402196448c447c2a952fa4c4cf8ba919f45cec18',source_cache_size_kib=int(subprocess.check_output(['du','-sk',str(cache)],text=True).split()[0]),available_bytes_before_copy=shutil.disk_usage(repo).free,symlinks=[dict(path=str(p.relative_to(cache)),target=str(p.readlink())) for p in sorted(cache.rglob('*')) if p.is_symlink()],operation='independent cp -a of C2 Lean cache; run C3 lake build; no Rust target or comparison-output copy')
with (out/'lean-cache-origin.json').open('x') as f:f.write(json.dumps(record,ensure_ascii=False,indent=2)+'\n')
PIN=json.loads(reviewed.read_bytes());(out/'operator-check.log').write_text('C3 candidate sources: '+str(len(PIN['files']))+' / 22 match; package and config SHA verified\n')
CACHE
cp -a "$cache_source/formal/.lake" "$repo/formal/.lake"
df -k "$base" > "$out/space-after-copy.log"
test -z "$(git -C "$repo" status --porcelain=v1 --untracked-files=all)"
cat > "$out/build.sh" <<'BUILD'
#!/usr/bin/env bash
set -euo pipefail
node=${1:?node}
base="$HOME/src/benitoite-m014"
out="$base/v10-c3-ops/farm-live-$node-b34f5022"
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"
date -u '+build-start %Y-%m-%dT%H:%M:%SZ' >> "$out/status"
trap 'code=$?; printf "build-exit %s " "$code" >> "$out/status"; date -u "+%Y-%m-%dT%H:%M:%SZ" >> "$out/status"' EXIT
python3 -B "$base/v10-c3-ops/farm-kit-73bd316a807ce908/farm/run_once.py" --config "$base/v10-c3-ops/farm-config-a0c47687760c11f7.json" "$node" build
BUILD
bash -n "$out/build.sh"
nohup bash "$out/build.sh" "$node" > "$out/build.launcher.log" 2>&1 < /dev/null &
launch_pid=$!
printf '%s\n' "$launch_pid" > "$out/build.pid"
printf 'build-launched pid=%s\n' "$launch_pid" >> "$out/status"
cat "$out/status"
