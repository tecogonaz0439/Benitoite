#!/usr/bin/env bash
set -euo pipefail
candidate=${1:?新候補の完全ID}
tree=${2:?新候補の木のID}
repo=${3:?計測用の新作業木}
export PATH="$HOME/.cargo/bin:$HOME/.elan/bin:$PATH" GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3 PYTHONDONTWRITEBYTECODE=1
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_TARGET BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY RUSTUP_TOOLCHAIN ELAN_TOOLCHAIN
cd "$repo"
test "$(hostname -s)" = intelmacmini
test "$(git rev-parse HEAD)" = "$candidate"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git status --porcelain --untracked-files=all)"
base=80e8127a4f7edff946529153b2002666cc35edc1
out="$PWD/target/release-short"
mkdir -p target
mkdir "$out"
trap 'rc=$?; echo "exit $rc $(date -Is)" >> "$out/status"' EXIT
run=(python3 -B tools/bench/compare/run.py --tier short --state "before=$base" --state "after=$candidate" --name v10-c2-vs-start)
{
    date -Is
    hostname -s
    uname -a
    rustc -Vv
    cargo -V
    df -h .
    free -h
    uptime
    cat /proc/pressure/cpu
} > "$out/environment.txt"
step() {
    local name=$1 started rc=0
    shift
    started=$(date +%s)
    echo "$name start $(date -Is)" >> "$out/status"
    "$@" > "$out/$name.log" 2>&1 < /dev/null || rc=$?
    echo "$name $rc $(( $(date +%s)-started ))" >> "$out/status"
    return "$rc"
}
step quick "${run[@]}" --quick --out "$out/quick"
step estimate "${run[@]}" --estimate-from "$out/quick"
step short "${run[@]}" --out "$out/short"
uptime >> "$out/environment.txt"
cat /proc/pressure/cpu >> "$out/environment.txt"
df -h . >> "$out/environment.txt"
