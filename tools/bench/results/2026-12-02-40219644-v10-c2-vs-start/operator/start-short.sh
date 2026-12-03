#!/usr/bin/env bash
# 指定のC2 importと既存shortを一度起動し、切断後も終了を原記録へ残す。
set -euo pipefail
head=${1:?C2 commit}
tree=${2:?C2 tree}
bundle_sha=${3:?C2 bundle SHA}
[[ $head =~ ^[a-f0-9]{40}$ && $tree =~ ^[a-f0-9]{40}$ && $bundle_sha =~ ^[a-f0-9]{64}$ ]]
test "$(hostname -s)" = intelmacmini
base="$HOME/src/benitoite-m014"
ops="$base/v10-c2-ops"
kit="$base/v10-c1-ops/toolset-4bd6c5144ce0df92"
control="$ops/short-$head"
mkdir "$control"
{
    date -Is
    hostname -s
    uname -a
    uptime
    free -h
    df -h "$base"
    cat /proc/pressure/cpu
    ps -eo pid,ppid,comm,pcpu,pmem,etime,args
} > "$control/before.log"
if ps -eo comm= | grep -Ex 'cargo|rustc|benitoite|lean|lake|perf'; then
    echo '別の重い処理があるため測定を起動しない' > "$control/blocked"
    exit 4
fi
( cd "$kit"; sha256sum -c SHA256SUMS ) > "$control/toolset-check.log"
printf '%s  %s\n' "$bundle_sha" "$ops/$head.bundle" | sha256sum -c - > "$control/bundle-check.log"
bash "$ops/import.sh" "$head" "$tree" short > "$control/import.log" 2>&1
repo="$base/v10-c2-short"
test ! -e "$repo/target/release-short"
test ! -L "$repo/target/release-short"
sha256sum "$ops/import.sh" "$ops/short.sh" > "$control/operator-sources.sha256"
nohup setsid --wait bash -c '
    script=$1 head=$2 tree=$3 repo=$4 control=$5
    printf "start %s\n" "$(date -Is)" > "$control/driver-status"
    code=0
    bash "$script" "$head" "$tree" "$repo" || code=$?
    printf "exit %s %s\n" "$code" "$(date -Is)" >> "$control/driver-status"
    ps -eo pid,ppid,comm,pcpu,pmem,etime,args > "$control/after-processes.log"
    exit "$code"
' c2-short-driver "$ops/short.sh" "$head" "$tree" "$repo" "$control" \
    > "$control/launcher.log" 2>&1 < /dev/null &
pid=$!
printf '%s\n' "$pid" > "$control/launcher.pid"
printf 'started C2=%s tree=%s pid=%s control=%s\n' "$head" "$tree" "$pid" "$control"
