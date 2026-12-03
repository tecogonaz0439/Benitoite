#!/bin/bash
# mpgz690edgew の新しい清浄な作業木で実行する。既存の束や結果は書き換えない。
set -euo pipefail
if [[ ${1:-} == --help || $# != 2 ]]; then
    echo "使い方: bash interval-rerun/run.sh 新しい作業木 完全なコミットID"
    [[ ${1:-} == --help ]] && exit 0
    exit 2
fi
S=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
repo=$(cd -- "$1" && pwd -P)
head=$2
machine=mpgz690edgew
die() { echo "$*" >&2; exit 1; }
[[ $(hostname -s) == bocaboca-mpgz690edgew ]] || die "mpgz690edgew で実行する"
[[ $S == "$repo/"* ]] || die "新しい作業木にある台本を起動する"
old_root="$HOME/src/benitoite-m014/k10.08"
[[ $repo != "$(cd -- "$old_root" && pwd -P)" ]] || die "前回と別の作業木を指定する"
old_prep="$old_root/target/fconn-k10.08/prep"
old_plan=${K10_OLD_PLAN:-"$HOME/src/benitoite-m014/r50q/target/fconn-r50q4/prep/execution-plan.json"}
lake_source="$old_root/formal/.lake"
export CARGO_TARGET_DIR="$HOME/src/benitoite-m014/k10w-logs/r15/work-target"
export CARGO_INCREMENTAL=0 GIT_OPTIONAL_LOCKS=0
# 既存実行の外側の scope に従う。別の Lake ラッパーで子を外に出さない。
unset BENITOITE_FORMAL_LAKE_WRAPPER
cd -- "$repo"
[[ -f "$old_prep/execution-plan.json" && -d "$old_prep/bundle" && -f "$old_plan" ]] ||
    die "前回の束・計画または四組目一回目の旧計画がない"
[[ -d "$CARGO_TARGET_DIR" && -d "$lake_source" && ! -L "$lake_source" ]] ||
    die "Cargo の出力先または .lake の写し元がない"

draft=(python3 -B "$S/../draft.py" --head "$head" --interval-rerun)
"${draft[@]}" --check-state
[[ ! -e formal/.lake && ! -L formal/.lake ]] || die "新しい作業木の formal/.lake は空けておく"
root="$repo/target/fconn-k10.08-interval-rerun-$head"
mkdir -p "$repo/target"
mkdir "$root"
observe=(python3 -B "$S/../observe.py")
formal=(bash scripts/check-formal.sh)
stage() {
    local name=$1
    shift
    "${observe[@]}" stage --scope "$root/logs/$name" -- "$@"
}

# draft.py が道具を指紋に含めるため、先に写しと新しい Rust の実行ファイルをそろえる。
stage lake-copy bash -euc '
    test ! -e formal/.lake && test ! -L formal/.lake
    cp -Rp "$1" "$2/lake-copy"
    mv "$2/lake-copy" formal/.lake
' lake-copy "$lake_source" "$root"
stage cargo-solver env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
    cargo build -p benitoite --features formal-exchange --example answer_proof_queries
stage cargo-cli env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" \
    cargo build -p benitoite --features formal-exchange --bin benitoite
mkdir "$root/draft-inputs"
stage draft-inputs env BENITOITE_DESUGAR_DIFF_DIR="$root/draft-inputs" CARGO_PROFILE_TEST_OPT_LEVEL=1 \
    cargo test --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
stage draft "${draft[@]}" --old-plan "$old_plan" --exports "$root/draft-inputs" --output "$root/draft"
stage prepare "${formal[@]}" prepare --plan "$root/draft/execution-plan.json" --output "$root/prep"
stage surface-bytes python3 -B "$S/verify.py" compare "$old_prep" "$root/prep" "$root/surface-bytes.json"
stage parts python3 -B "$S/verify.py" parts "$root/prep/execution-plan.json" "$root/parts.json"

"${draft[@]}" --check-state
parts=()
while IFS=$'\t' read -r part dependencies; do
    [[ $part == part ]] || parts+=(--part "$part")
done < "$S/parts.tsv"
status=0
stage worker "${formal[@]}" run-worker --plan "$root/prep/execution-plan.json" --input "$root/prep/bundle" \
    --machine "$machine" --jobs 1 --output "$root/results" "${parts[@]}" || status=$?
stage final-state "${draft[@]}" --check-state
exit "$status"
