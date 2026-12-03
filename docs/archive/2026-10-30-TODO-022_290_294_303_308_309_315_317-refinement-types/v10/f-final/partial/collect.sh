#!/bin/bash
# 取りまとめ機で起動し、観測した原資料を所定の置き場に保存する。Git の版は切り替えない。
set -euo pipefail

die() { printf '%s\n' "$*" >&2; exit 2; }
[[ $# == 1 || ( $# == 2 && $1 == _scope ) ]] || die "collect.sh に段を一つ指定する"
S=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
C=$(cd -- "${V10_C:?候補の作業木が必要}" && pwd -P)
F=$(cd -- "${V10_F:?F の作業木が必要}" && pwd -P)
C3=${V10_C3:?C3 の完全なコミット ID が必要}
[[ $C3 =~ ^[0-9a-f]{40}$ ]] || die "C3 の完全なコミット ID が必要"
export V10_HEAD=a1daf115c75c067dacf516e6d17eaf6e847b60bb V10_HOST=mpgz690edgew V10_RUN=ffc-a1da
fixed=bb4d01fb7cd5f41b53bf8d4180c50a4b21ee7450
# 機械の論理名（ログと出力先の名前）と `hostname -s` は異なる。run.sh と同じく、起動者が実際の短い
# ホスト名を渡し、それと一致することを確かめる。
[[ -n ${V10_SHORT_HOST:-} && $(hostname -s) == "$V10_SHORT_HOST" ]] || die "取りまとめ機のホスト名が違う"
export GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0 PATH
unset PYTHONOPTIMIZE BENITOITE_BUILD_COMMIT
unset BENITOITE_FORMAL_MEMORY_SCOPE BENITOITE_FORMAL_LAKE_WRAPPER BENITOITE_FORMAL_PLAN
export CARGO_TARGET_DIR="${V10_CARGO_TARGET:-$C/target}"
[[ $CARGO_TARGET_DIR == /* && -d $CARGO_TARGET_DIR ]] || die "元の Cargo 出力先を絶対パスで指定する"
T=$(cd -- "$CARGO_TARGET_DIR" && pwd -P)
[[ $T == "$CARGO_TARGET_DIR" && $T != / ]] || die "Cargo 出力先を物理パスで指定する"
R="$C/target/$V10_RUN"
[[ -d $R && ! -L $R ]] || die "元の比較の置き場がない"
P="$R/prep/execution-plan.json"
B="$R/prep/bundle"
L="$R/logs/$V10_HOST"
D=${S%/v10/f-final/partial}
# 改造ディレクトリの名前は台本の場所から得る。観測器は C または C3 の変更していないものを使う。
PARENT="$C/docs/${D##*/}/v10/f-final"
# 候補 C の後に直した観測器（S10 の独立目録と定数の対照の writer への渡し方）は、この台本の作業木の版を使う。
# S10 は候補の作業木を引数で受け取る。定数の対照は候補 C の draft・observe と ROOT で動かすため、台本の
# 置き場を sys.path に入れない（-P）で、候補の観測器の置き場だけを PYTHONPATH に置く。
REVISED="${S%/partial}"

if [[ $1 != _scope ]]; then
    exec nohup setsid --wait systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0 -- \
        bash "$S/collect.sh" _scope "$1"
fi
export BENITOITE_FORMAL_MEMORY_SCOPE=1
python3 -c 'import sys; sys.exit(sys.version_info < (3, 9))' || die "Python 3.9 以上が必要"
stage() {
    local out=$1
    shift
    python3 -B "$PARENT/observe.py" stage "$out" -- "$@"
}
snapshot() { python3 -B "$S/capture_state.py" "$@"; }
lean_manifest() {
    local phase=$1
    sha256sum formal/.lake/build/bin/* > "$X/tools-$phase.sha256"
    python3 -B "$PARENT/observe.py" manifest "$F" "$X/tools-$phase.json" \
        formal/.lake/build/bin/desugarDiff formal/.lake/build/bin/builtinCheck \
        formal/.lake/build/bin/coverageDiff formal/.lake/build/bin/coverageProgramDiff \
        formal/.lake/build/bin/surfaceCheck formal/.lake/build/bin/surfaceCheckAll \
        formal/.lake/build/bin/intervalDiff
}
candidate() {
    cd "$C"
    [[ $(git rev-parse HEAD) == "$V10_HEAD" ]] || die "候補 C の作業木が必要"
    [[ -z $(git status --porcelain --untracked-files=all) ]] || die "候補 C の作業木が清浄でない"
}
worker() {
    local log=$1 out=$2
    shift 2
    stage "$L/$log" bash scripts/check-formal.sh run-worker --plan "$P" --input "$B" \
        --machine "$V10_HOST" --jobs 1 --output "$out" "$@"
}
cargo_stage() {
    local log=$1 target=$2 mode=$3
    shift 3
    case $mode in
        raw) stage "$log" env -u BENITOITE_BUILD_COMMIT CARGO_INCREMENTAL=0 "CARGO_TARGET_DIR=$target" "$@" ;;
        pinned) stage "$log" env "BENITOITE_BUILD_COMMIT=$V10_HEAD" CARGO_INCREMENTAL=0 "CARGO_TARGET_DIR=$target" "$@" ;;
        *) die "埋め込み方の指定が不正" ;;
    esac
}
names=(formal-exchange formal-cli release)
clear_generated() {
    local name
    for name in "${names[@]}"; do
        if [[ -e "$T/$name" || -L "$T/$name" ]]; then rm -rf -- "$T/$name" || return $?; fi
    done
}
restore_targets() {
    local rc=$? name
    trap - EXIT
    set +e
    if [[ $parked == yes ]]; then
        clear_generated || die "作った出力を除けない。$backup に退避した元の出力を戻す"
    fi
    for name in "${names[@]}"; do
        if [[ -e "$backup/$name" ]]; then
            [[ ! -e "$T/$name" && ! -L "$T/$name" ]] || die "元の出力を戻せない。退避先は $backup"
            mv -- "$backup/$name" "$T/$name" || die "元の出力を戻せない。退避先は $backup"
        fi
    done
    rmdir -- "$backup" || die "退避先 $backup を確認する"
    exit "$rc"
}
rust_pair() {
    local label=$1 head=$2 out="$R/rust-checks/$1" mode dir name
    parked=no
    cd "$C"
    mkdir -p "$R/rust-checks"
    mkdir "$out"
    snapshot "$head" "$out/state-before.json"
    for name in "${names[@]}"; do [[ ! -L "$T/$name" ]] || die "元の Cargo 出力先にリンクがある"; done
    backup=$(mktemp -d "$T/.v10-09-original.XXXXXXXX")
    trap restore_targets EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    for name in "${names[@]}"; do
        if [[ -e "$T/$name" ]]; then mv -- "$T/$name" "$backup/$name"; fi
    done
    parked=yes
    for mode in raw pinned; do
        dir="$out/$mode"
        mkdir "$dir"
        cargo_stage "$dir/build-answerer" "$T/formal-exchange" "$mode" \
            cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
        cargo_stage "$dir/build-exchange-cli" "$T/formal-cli" "$mode" \
            cargo build --locked -p benitoite --features formal-exchange --bin benitoite
        cargo_stage "$dir/build-product-cli" "$T" "$mode" \
            cargo build --release --locked -p benitoite --bin benitoite
        python3 -B "$PARENT/observe.py" manifest "$T" "$dir/executables.json" \
            formal-exchange/debug/examples/answer_proof_queries formal-cli/debug/benitoite release/benitoite
        if [[ $label == c3 && $mode == raw ]]; then
            cargo_stage "$out/proof-rust-clippy-0000" "$T/formal-exchange" raw \
                cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings
            cargo_stage "$out/proof-rust-test-0000" "$T/formal-exchange" raw \
                cargo test -p benitoite --features formal-exchange --example answer_proof_queries
        fi
        clear_generated
    done
    snapshot "$head" "$out/state-after.json"
    # EXIT の関数が使う局所変数が有効な間に元の出力を戻す。
    restore_targets
}

case $2 in
    race1)
        candidate
        [[ ! -e "$R/results-$V10_HOST-race1" && ! -L "$R/results-$V10_HOST-race1" ]] || die "走り直しは一回だけ"
        race=()
        for n in 0003 0004 0010 0035 0040 0041 0066; do race+=(--part "surface-all-$n"); done
        worker race1 "$R/results-$V10_HOST-race1" "${race[@]}"
        ;;
    fixed)
        cd "$F"
        X="$R/fixed-tests"
        mkdir "$X"
        snapshot "$fixed" "$X/state-before.json"
        (cd formal && stage "$X/build" lake build)
        lean_manifest before
        stage "$X/batch4-independent-0000" python3 -B formal/tests/test_batch4_exchange.py
        stage "$X/extensible-independent-0000" python3 -I formal/tests/test_extensible_exchange.py
        lean_manifest after
        snapshot "$fixed" "$X/state-after.json"
        ;;
    rust-candidate) rust_pair candidate "$V10_HEAD" ;;
    rust-c3) rust_pair c3 "$C3" ;;
    prepare)
        candidate
        python3 -B "$S/close.py" prepare "$R" --c3 "$C3"
        ;;
    named)
        candidate
        worker named-final-partial "$R/partial-result/named-store" --part named-final-0000
        python3 -B "$S/close.py" named "$R"
        ;;
    s10-capture)
        candidate
        stage "$L/s10-capture" env "CARGO_TARGET_DIR=$T/formal-exchange" \
            python3 -B "$REVISED/s10.py" capture "$C" "$R/s10-expected"
        ;;
    s10-audit)
        candidate
        stage "$L/s10-audit-partial" python3 -B "$REVISED/s10.py" audit \
            "$C" "$R" "$R/s10-expected" "$R/s10-audit-partial" --summary "$R/partial-result" \
            --worker "m1macmini=$R/results-m1macmini" \
            --worker "intelmacmini=$R/results-intelmacmini" \
            --worker "mpgz690edgew=$R/partial-result/s10-mpgz690edgew"
        ;;
    local-controls)
        candidate
        python3 -c 'import sys; sys.exit(sys.version_info < (3, 11))' || die "定数の対照の -P に Python 3.11 以上が必要"
        stage "$L/constant-writer-build" env "CARGO_TARGET_DIR=$T/formal-cli" \
            cargo build --locked -p benitoite --features formal-exchange --example binding_relation_inventory
        stage "$L/constant-controls" env "PYTHONPATH=$PARENT" python3 -B -P "$REVISED/controls.py" constants "$P" "$R/constant-controls" \
            "$T/formal-cli/debug/benitoite" "$T/formal-cli/debug/examples/binding_relation_inventory"
        mkdir "$R/p1-sample-writer"
        stage "$L/p1-sample-writer" env "BENITOITE_DESUGAR_DIFF_DIR=$R/p1-sample-writer" CARGO_PROFILE_TEST_OPT_LEVEL=1 \
            cargo test --locked --features formal-exchange --test desugar_export export_desugar_corpus_p1_sample -- --exact --ignored --nocapture
        stage "$L/p1-sample-surface" bash scripts/check-formal.sh _surface \
            "$R/p1-sample-writer" "$R/p1-sample-surface" named-programs-
        stage "$L/hand-written-external" python3 -B "$PARENT/controls.py" hand-written "$P"
        python3 -B "$PARENT/observe.py" manifest "$C" "$R/hand-written-external.tree.json" \
            formal/Benitoite/Exchange/FormatExamples.lean
        python3 -B "$S/close.py" controls "$R"
        ;;
    *) die "知らない採取の段 $2" ;;
esac
