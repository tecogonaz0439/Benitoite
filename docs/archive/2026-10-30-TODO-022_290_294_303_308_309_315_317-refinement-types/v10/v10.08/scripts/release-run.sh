#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"
base="$HOME/src/benitoite-m014"
repo="$base/repo"
run="$base/v10rel"
out="$base/v10rel-out"
head_id=5beeec48237a76ea28af6f566c295c8745fdfbb5
base_id=80e8127a4f7edff946529153b2002666cc35edc1
df -h "$HOME"
test "$(git -C "$repo" bundle list-heads "$base/v10-chg.bundle" refs/heads/m014/v10)" = "$head_id refs/heads/m014/v10"
test "$(git -C "$repo" rev-parse --verify "$head_id^{commit}")" = "$head_id"
test ! -e "$run"
mkdir "$out"
git -C "$repo" worktree add --detach "$run" "$head_id" > "$out/setup.log" 2>&1
cd "$run"
test "$(git rev-parse HEAD)" = "$head_id"
test -z "$(git status --porcelain --untracked-files=all)"
export GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$run/target"
unset BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY
{
    date -Is
    hostname -s
    git rev-parse HEAD 'HEAD^{tree}'
    git status --porcelain --untracked-files=all
    rustc -Vv
    cargo -V
    (cd formal && lean --version)
    elan --version
    df -h "$HOME"
} >> "$out/setup.log"
status="$out/status"
step() {
    local name=$1 now result=0
    shift
    now=$(date +%s)
    "$@" > "$out/$name.log" 2>&1 < /dev/null || result=$?
    printf '%s %s %s\n' "$name" "$result" "$(($(date +%s) - now))" >> "$status"
    return "$result"
}
scope=(nohup setsid --wait systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0 --)
check=(scripts/check.sh --level release --base "$base_id" --only release_stack)
step dryrun "${check[@]}" --dry-run
test "$(grep -cE '^   \[[a-z_]+\] because' "$out/dryrun.log")" = 1
grep -qF '   [release_stack] because of --only' "$out/dryrun.log"
step release_stack "${scope[@]}" "${check[@]}"
grep -qx 'completed 10 release-stack tests' "$out/release_stack.log"
grep -qx 'selected checks passed' "$out/release_stack.log"
step build "${scope[@]}" cargo build --release --locked -p benitoite
sha256sum "$CARGO_TARGET_DIR/release/benitoite" > "$out/binary.sha256"
printf 'built\n' >> "$status"
