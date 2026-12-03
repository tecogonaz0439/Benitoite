#!/usr/bin/env bash
set -euo pipefail
base="$HOME/src/benitoite-m014"
repo="$base/v10-prepare-diag-5beeec482/candidate"
old="$base/v10ff"
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH" GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0
export V10_HEAD=5beeec48237a76ea28af6f566c295c8745fdfbb5 V10_RUN=release-c-preflight V10_HOST="$(hostname -s)"
export CARGO_TARGET_DIR="$repo/target"
unset PYTHONOPTIMIZE BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY BENITOITE_FORMAL_MEMORY_SCOPE BENITOITE_FORMAL_LAKE_WRAPPER BENITOITE_FORMAL_PLAN
cd "$repo"
out="$repo/target/$V10_RUN"
mkdir "$out"
status="$out/status"
trap 'code=$?; printf "exit %s %s\n" "$code" "$(date -Is)" >> "$status"' EXIT
s="$repo/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/f-final"
log="$out/logs/mpgz690edgew"
mkdir -p "$log"
df -h .
df -i .
git rev-parse HEAD 'HEAD^{tree}'
test "$(git rev-parse HEAD)" = "$V10_HEAD"
test -z "$(git status --porcelain --untracked-files=all)"
test "$(git -C "$old" rev-parse HEAD)" = "$V10_HEAD"
source_run="$repo/target/timeout-diagnosis"
p="$out/prep/execution-plan.json"
bundle="$out/prep/bundle"
step() {
    local label=$1 start rc=0
    shift
    start=$(date +%s)
    printf '%s start %s\n' "$label" "$(date -Is)" >> "$status"
    "$@" > "$out/$label.log" 2>&1 < /dev/null || rc=$?
    printf '%s %d %d\n' "$label" "$rc" "$(( $(date +%s)-start ))" >> "$status"
    return "$rc"
}
obs=(python3 -B "$s/observe.py")
scope=(nohup setsid --wait systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0 --)
scoped() { local name=$1; shift; step "$name" "${scope[@]}" "$@"; }
official() { local name=$1; shift; step "$name" "${obs[@]}" stage --scope "$log/$name" -- "$@"; }
copy_inputs() {
    python3 -B "$s/readback.py" passed "$source_run/observe/status.json" || return
    local item
    for item in formal/.lake target/formal-exchange target/formal-cli; do
        test ! -e "$repo/$item" || return 2
        cp -a --reflink=auto "$old/$item" "$repo/$item" || return
    done
    mkdir -p "$repo/target/release" || return
    cp --reflink=auto "$old/target/release/benitoite" "$repo/target/release/benitoite" || return
    python3 -B "$s/observe.py" check "$repo/target" "$old/target/ffd-check2/cli.tree.json" release/benitoite formal-cli/debug/benitoite formal-exchange/debug/examples/answer_proof_queries || return
    cp -a --reflink=auto "$source_run/prep" "$out/prep" || return
    cmp "$source_run/prep/execution-plan.json" "$p" || return
    sha256sum "$p"
}
step copy-inputs copy_inputs
official body-limits python3 -B "$s/readback.py" body_limits "$p" "$bundle" "$out/body-limits.json"
official allocate python3 -B "$s/draft.py" allocate "$p" "$out/parts.tsv"
official prep-manifest "${obs[@]}" manifest "$out/prep" "$out/prep.tree.json"
step script-manifest "${obs[@]}" manifest "$s" "$out/scripts.tree.json"
scoped interval python3 -B -c '
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
import readback
bundle=Path(sys.argv[2])
[interval]=sorted(bundle.rglob("manifest-interval"))
result=readback.interval_positive(bundle,interval,sys.argv[3])
print("\n".join(result["report"]))
print(result["exclusionExpectation"])
' "$s" "$bundle" "$V10_HEAD"
step s10-capture bash "$s/run.sh" mpgz690edgew s10-capture
parts=$(python3 -B "$base/ffd-above.py" "$s" parts "$p")
test -n "$parts"
printf '%s\n' "$parts" > "$out/above-parts.txt"
args=()
for part in $parts; do args+=(--part "$part"); done
scoped above-run bash scripts/check-formal.sh run-worker --plan "$p" --input "$bundle" --machine mpgz690edgew --jobs 2 --output "$out/above-probe" "${args[@]}"
scoped above-count python3 -B "$base/ffd-above.py" "$s" count "$p" "$out/above-probe"
grep -Fq '見込みとの一致 True' "$out/above-count.log"
tmp="$out/tmp"
dst="$tmp/desugar"
mkdir -p "$dst"
export TMPDIR="$tmp"
lean="$repo/formal/.lake/build/bin"
answers="$CARGO_TARGET_DIR/formal-exchange/debug/examples/answer_proof_queries"
scoped width-independent python3 -B scripts/check/formal_plan.py _width "$dst/width-independent"
for name in named extensible try; do scoped "$name-independent" python3 -I "formal/tests/test_${name}_exchange.py"; done
for name in batch2 batch3 batch4; do scoped "$name-independent" python3 -B "formal/tests/test_${name}_exchange.py"; done
scoped range-independent python3 -I formal/tests/test_range_exchange.py --output "$dst/range-exchange-comparison"
scoped certificate-scan python3 -B formal/tests/test_certificate_scan.py
scoped proof-recheck python3 -B formal/tests/test_proof_recheck.py "$lean/surfaceCheck"
scoped record-projection python3 -B formal/tests/test_record_projection.py "$lean/surfaceCheck" "$answers"
unset TMPDIR
scoped proof-rust-clippy env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings
scoped proof-rust-test env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" cargo test -p benitoite --features formal-exchange --example answer_proof_queries
test -z "$(git status --porcelain --untracked-files=all)"
printf 'done\n' >> "$status"
