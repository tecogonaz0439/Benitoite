#!/bin/bash
# 候補 C の作業木で起動する。実行先はその木の target の下に置く。
set -euo pipefail
die() { printf '%s\n' "$*" >&2; exit 2; }
safe_name() { [[ $1 =~ ^[A-Za-z0-9][A-Za-z0-9_.-]*$ ]]; }
S=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
REPO=$(cd -- "$S/../../../.." && pwd -P)
cd "$REPO"
export GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0
: "${V10_HEAD:?候補 C の完全なコミット ID が必要}"
: "${V10_HOST:?割り当てた機械の hostname -s が必要}"
: "${V10_RUN:?今回の相対出力先名が必要}"
safe_name "$V10_RUN" || die "相対出力先名が不正"
host=$(hostname -s) || die "短いホスト名が取得できない"
[[ $host == "$V10_HOST" ]] || die "短いホスト名が指定と異なる"
node=${1:?機械名が必要} action=${2:?段が必要}
shift 2
mpg=mpgz690edgew
case "$node" in m1macmini|intelmacmini|mpgz690edgew) ;; *) die "機械の指定が不正";; esac
case "$action" in
    build|pilot|worker|retry|seal-results) ;;
    prepare|pack|serial|close|report|s10-capture|s10-audit|local-controls|old)
        [[ $node == "$mpg" ]] || die "この段は mpgz690edgew だけで行う";;
    *) die "段の指定が不正";;
esac
case "$action" in
    retry) [[ $# == 1 ]] && safe_name "$1" || die "retry は部分 ID を一つ指定する";;
    old) [[ $# == 1 ]] || { [[ $# == 2 ]] && safe_name "$2"; } || die "old は旧合成の置き場と任意の再読名を指定する";;
    report|s10-audit)
        [[ $# == 0 ]] || { [[ $# == 1 ]] && safe_name "$1"; } || die "再読名の指定が不正";;
    close) ;;
    *) [[ $# == 0 ]] || die "この段は追加の引数を取らない";;
esac
# 呼び出し元の機能・上限・共有 Lake の設定は引き継がない。
unset BENITOITE_FORMAL_MEMORY_SCOPE BENITOITE_FORMAL_LAKE_WRAPPER BENITOITE_FORMAL_PLAN
# 実行ファイルに埋め込む版の指定と Python の最適化も引き継がない。build・worker・retry の各起動で
# 同じ環境のビルドにするためである（V10.09 の部分の締めで、走り直しの起動の環境の差が応答器の指紋を変えた）。
unset PYTHONOPTIMIZE BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY
export CARGO_TARGET_DIR="${V10_CARGO_TARGET:-$REPO/target}"
[[ $CARGO_TARGET_DIR == /* ]] || die "Cargo 出力先は絶対パスが必要"
python3 -c 'import sys; sys.exit(sys.version_info < (3, 9))' || die "Python 3.9 以上が必要"
R="$REPO/target/$V10_RUN"
PREP="$R/prep"
P="$PREP/execution-plan.json"
B="$PREP/bundle"
DRAFT="$R/draft/execution-plan.json"
PACK="$R/pack-$node"
OUT="$R/results-$node"
STORE="$R/store"
MERGED="$R/merged"
LOG="$R/logs/$node"
OBS=(python3 -B "$S/observe.py")
D=(python3 -B "$S/draft.py")
RB=(python3 -B "$S/readback.py")
F=(bash scripts/check-formal.sh)
S10=(python3 -B "$S/s10.py")
RETRY=(python3 -B "$S/retry.py")
"${D[@]}" state
mkdir -p "$R" "$CARGO_TARGET_DIR"

stage() {
    local label=$1
    shift
    if [[ $node == "$mpg" ]]; then
        "${OBS[@]}" stage --scope "$LOG/$label" -- "$@"
    else
        "${OBS[@]}" stage "$LOG/$label" -- "$@"
    fi
}

part_args() {
    local host=$1 wave=$2 machine lane part_id
    PA=()
    while IFS=$'\t' read -r machine lane part_id; do
        if [[ $machine == "$host" && $lane != final && ( $wave == all || $lane == "$wave" ) ]]; then
            PA+=("--part" "$part_id")
        fi
    done < "$R/parts.tsv"
    [[ ${PA[0]+yes} == yes ]] || die "$host/$wave の割り当てが空"
}

worker() {
    local label=$1 jobs=$2
    shift 2
    stage "$label" "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs "$jobs" --output "$OUT" "$@"
}

case "$action" in
    build)
        "${OBS[@]}" stage "$LOG/identity" -- bash -euc '
            hostname -s
            printf "run.sh Bash %s\n" "$1"
            python3 --version
            uname -a
            git rev-parse HEAD HEAD^{tree}
            git branch --show-current
            git status --porcelain=v1 --untracked-files=all
            rustc -vV
            cargo -Vv
            for name in CARGO_TARGET_DIR CARGO_INCREMENTAL CARGO_BUILD_TARGET RUSTFLAGS CARGO_ENCODED_RUSTFLAGS \
                RUSTC_WRAPPER RUSTUP_TOOLCHAIN SOURCE_DATE_EPOCH BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY; do
                printf "%s=%s\n" "$name" "${!name-<unset>}"
            done
            elan --version
            (cd formal && lean --version && lake --version)
            df -h . "$2"
        ' identity "$BASH_VERSION" "$(dirname "$CARGO_TARGET_DIR")"
        "${OBS[@]}" manifest "$REPO" "$R/toolchains.tree.json" rust-toolchain.toml formal/lean-toolchain formal/lakefile.toml Cargo.toml Cargo.lock
        if [[ $(uname -s) == Linux ]]; then
            "${OBS[@]}" stage "$LOG/systemd" -- systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 -- true
        fi
        stage lake-build bash -c 'cd formal && lake build'
        stage rust-answerer env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
            cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
        stage rust-exchange-cli env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" \
            cargo build --locked -p benitoite --features formal-exchange --bin benitoite
        if [[ $node == "$mpg" ]]; then
            stage rust-product-cli cargo build --release --locked -p benitoite --bin benitoite
            "${OBS[@]}" manifest "$CARGO_TARGET_DIR" "$R/cli.tree.json" \
                release/benitoite formal-cli/debug/benitoite formal-exchange/debug/examples/answer_proof_queries
        fi
        ;;
    prepare)
        "${RB[@]}" passed "$LOG/rust-product-cli/status.json"
        stage fixed-inputs "${D[@]}" inventory
        mkdir "$R/writer"
        stage writer env BENITOITE_DESUGAR_DIFF_DIR="$R/writer" CARGO_PROFILE_TEST_OPT_LEVEL=1 \
            cargo test --locked --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
        stage draft "${D[@]}" draft "$R/writer" "$R/draft"
        stage prepare "${F[@]}" prepare --plan "$DRAFT" --output "$PREP"
        stage body-limits "${RB[@]}" body_limits "$P" "$B" "$R/body-limits.json"
        stage allocate "${D[@]}" allocate "$P" "$R/parts.tsv"
        stage prep-manifest "${OBS[@]}" manifest "$PREP" "$R/prep.tree.json"
        "${OBS[@]}" manifest "$S" "$R/scripts.tree.json"
        ;;
    pack)
        "${RB[@]}" review "$R" "$P" pilot
        "${OBS[@]}" check "$S" "$R/scripts.tree.json"
        stage prep-readback "${OBS[@]}" check "$PREP" "$R/prep.tree.json"
        for host in m1macmini intelmacmini "$mpg"; do
            part_args "$host" all
            stage "pack-$host" "${F[@]}" pack-worker --plan "$P" --input "$B" --output "$R/pack-$host" "${PA[@]}"
            stage "manifest-$host" "${OBS[@]}" manifest "$R/pack-$host" "$R/pack-$host.tree.json"
        done
        ;;
    pilot|worker|serial|retry)
        P="$PACK/execution-plan.json"
        B="$PACK/bundle"
        "${RB[@]}" passed "$LOG/rust-exchange-cli/status.json"
        "${OBS[@]}" check "$S" "$R/scripts.tree.json"
        "${OBS[@]}" check "$PACK" "$R/pack-$node.tree.json"
        if [[ $action == pilot ]]; then
            "${RB[@]}" review "$R" "$P" pilot
            part_args "$node" pilot
            worker pilot 1 "${PA[@]}"
        else
            "${RB[@]}" review "$R" "$P" worker
            if [[ $node == "$mpg" ]]; then
                "${RB[@]}" pilot_ready "$LOG/pilot/status.json"
            else
                "${RB[@]}" passed "$LOG/pilot/status.json"
            fi
            if [[ $action == retry ]]; then
                id=$1
                part_args "$node" all
                allowed=0
                for ((i=1; i<${#PA[@]}; i+=2)); do
                    if [[ $id == "${PA[i]}" ]]; then allowed=1; fi
                done
                [[ $allowed == 1 ]] || die "走り直しの ID が割り当て外"
                [[ ! -e "$OUT/$id" && ! -L "$OUT/$id" ]] || die "初回の部分を退避してから走り直す"
                [[ -f "$R/attempts/$id/part.json" && -f "$R/attempts/$id.json" ]] || die "初回の原本または走り直しの承認がない"
                [[ ! -e "$LOG/retry-$id" && ! -L "$LOG/retry-$id" ]] || die "走り直しは一回だけ"
                "${RETRY[@]}" start "$R" "$P" "$node" "$id"
                worker "retry-$id" 1 --part "$id"
                "${RETRY[@]}" finish "$R" "$P" "$node" "$id"
            elif [[ $action == serial ]]; then
                part_args "$node" serial
                worker serial 1 "${PA[@]}"
            elif [[ $node == "$mpg" ]]; then
                part_args "$node" parallel
                worker parallel 5 "${PA[@]}"
                part_args "$node" serial
                worker serial 1 "${PA[@]}"
            else
                part_args "$node" main
                worker main 1 "${PA[@]}"
            fi
        fi
        ;;
    seal-results)
        "${RETRY[@]}" seal "$R" "$node"
        "${OBS[@]}" manifest "$OUT" "$R/results-$node.tree.json"
        ;;
    close)
        "${RB[@]}" review "$R" "$P" worker
        m1="$R/incoming/results-m1macmini"
        intel="$R/incoming/results-intelmacmini"
        for received in "$m1" "$intel" "$OUT"; do
            stage "received-${received##*/}" "${OBS[@]}" check "$received" "$received.tree.json"
        done
        stage before-collect "${RB[@]}" sources "$P" "$R/parts.tsv" "$m1" "$intel" "$OUT"
        attempts=()
        approval_args=()
        seen_ids=" "
        while [[ $# != 0 ]]; do
            [[ $# -ge 6 && $1 == --attempt && $3 == --cause && $5 == --fix ]] || die "--attempt・--cause・--fix を一組で指定する"
            id=${2%%=*}
            dir=${2#*=}
            [[ $2 == *=* && ${dir##*/} == "$id" && -n $4 && -n $6 ]] && safe_name "$id" || die "--attempt の指定が不正"
            [[ $seen_ids != *" $id "* ]] || die "$id の --attempt が重複"
            seen_ids="$seen_ids$id "
            approval_args+=("$2" "$4" "$6")
            attempts+=("$1" "$2" "$3" "$4" "$5" "$6")
            shift 6
        done
        "${RETRY[@]}" collect "$R" "$P" ${approval_args[@]+"${approval_args[@]}"}
        stage collect "${F[@]}" collect --plan "$P" --output "$STORE" --source "$m1" --source "$intel" --source "$OUT" ${attempts[@]+"${attempts[@]}"}
        stage named-final "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 1 --output "$STORE" --part named-final-0000
        stage merge "${F[@]}" merge --plan "$P" --input "$B" --results "$STORE" --output "$MERGED" --final
        stage verify "${F[@]}" verify --plan "$P" --output "$MERGED" --final
        stage final-manifests "${OBS[@]}" manifest "$R" "$R/verified.tree.json" merged/manifests \
            merged/execution-plan.json merged/expected-diff.json merged/results.json retry-ledger.json
        ;;
    report)
        label=summary${1:+-$1}
        stage "$label-manifests" "${OBS[@]}" check "$R" "$R/verified.tree.json" merged/manifests \
            merged/execution-plan.json merged/expected-diff.json merged/results.json retry-ledger.json
        stage "$label" "${RB[@]}" summarize "$MERGED" "$R/$label" "$LOG/merge/status.json" "$LOG/verify/status.json" "$R/parts.tsv"
        ;;
    s10-capture)
        stage s10-capture env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" "${S10[@]}" capture "$REPO" "$R/s10-expected"
        ;;
    s10-audit)
        "${RB[@]}" passed "$LOG/summary${1:+-$1}/status.json"
        stage "s10-audit${1:+-$1}" "${S10[@]}" audit "$REPO" "$R" "$R/s10-expected" "$R/s10-audit${1:+-$1}" \
            --summary "$R/summary${1:+-$1}" \
            --worker "m1macmini=$R/incoming/results-m1macmini" --worker "intelmacmini=$R/incoming/results-intelmacmini" \
            --worker "$mpg=$OUT"
        ;;
    local-controls)
        stage constant-writer-build env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" \
            cargo build --locked -p benitoite --features formal-exchange --example binding_relation_inventory
        stage constant-controls python3 -B "$S/controls.py" constants "$P" "$R/constant-controls" \
            "$CARGO_TARGET_DIR/formal-cli/debug/benitoite" \
            "$CARGO_TARGET_DIR/formal-cli/debug/examples/binding_relation_inventory"
        mkdir "$R/p1-sample-writer"
        stage p1-sample-writer env BENITOITE_DESUGAR_DIFF_DIR="$R/p1-sample-writer" CARGO_PROFILE_TEST_OPT_LEVEL=1 \
            cargo test --locked --features formal-exchange --test desugar_export export_desugar_corpus_p1_sample -- --exact --ignored --nocapture
        stage p1-sample-surface "${F[@]}" _surface "$R/p1-sample-writer" "$R/p1-sample-surface" named-programs-
        stage hand-written-external python3 -B "$S/controls.py" hand-written "$P"
        "${OBS[@]}" manifest "$REPO" "$R/hand-written-external.tree.json" formal/Benitoite/Exchange/FormatExamples.lean
        ;;
    old)
        old_root=$1
        "${RB[@]}" passed "$LOG/summary${2:+-$2}/status.json"
        stage old-fingerprints "${RB[@]}" old "$old_root"
        rc=0
        stage compare-results "${F[@]}" compare-results --left "$old_root" --right "$MERGED" --output "$R/compare-results.json" || rc=$?
        [[ $rc -le 1 && -s "$R/compare-results.json" ]] || die "前後差の報告がないか実行に失敗"
        rc=0
        stage proof-compare python3 -B scripts/check/formal_proof_compare.py \
            --left "$old_root" --right "$MERGED" --output "$R/proof-compare.json" || rc=$?
        [[ $rc -le 1 && -s "$R/proof-compare.json" ]] || die "証明の前後差の報告がないか実行に失敗"
        ;;
    *) die "段の指定が不正";;
esac
