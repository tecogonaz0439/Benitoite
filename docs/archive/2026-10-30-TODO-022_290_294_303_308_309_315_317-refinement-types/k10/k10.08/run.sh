#!/bin/bash
# Bash 3.2 可。各機の清浄な作業木とは別の場所から起動する。
set -euo pipefail
S=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
OLD_PLAN_SHA=4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe
OLD_RESULTS_SHA=b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359
dry=0
if [[ ${1:-} == --dry-run ]]; then dry=1; shift; fi
if [[ $# != 2 || ${1:-} == --help ]]; then
    echo "使い方: bash run.sh [--dry-run] NODE build|inputs|draft|prepare|body-limits|pack|pilot|worker|close|report"
    if [[ ${1:-} == --help ]]; then exit 0; fi
    exit 2
fi
node=$1 action=$2
# SSH の別名から、実機の短いホスト名と各機の Cargo 出力先を引く。
case "$node" in
    m1macmini)
        expected_host=bocaboca-m1mac
        cargo_target="$HOME/src/benitoite-m014/r50q/target"
        ;;
    intelmacmini)
        expected_host=bocaboca-intelmacmini
        cargo_target="$HOME/src/benitoite-m014/r50q/target"
        ;;
    mpgz690edgew)
        expected_host=bocaboca-mpgz690edgew
        cargo_target="$HOME/src/benitoite-m014/k10w-logs/r15/work-target"
        ;;
    *) exit 2;;
esac
case "$action" in
    inputs|draft|prepare|body-limits|pack|close|report)
        [[ $node == mpgz690edgew ]] || { echo "この段は mpgz690edgew だけで行う" >&2; exit 2; };;
    build|pilot|worker) ;;
    *) exit 2;;
esac
REPO=${K10_REPO:-"$HOME/src/benitoite-m014/k10.08"}
# 既定の各機の旧資料。実際に回収できた置き場を引数で指定してもよい。
OLD=${K10_OLD:-"$HOME/src/benitoite-m014/r50q/target/fconn-r50q4"}
OLD_PLAN=${K10_OLD_PLAN:-"$OLD/prep/execution-plan.json"}
OLD_RESULTS=${K10_OLD_RESULTS:-"$OLD/merged-4a"}
R="$REPO/target/fconn-k10.08"
OBS=(python3 -B "$S/observe.py")
F=(bash scripts/check-formal.sh)
PREP="$R/prep"
DRAFT="$R/draft/execution-plan.json"
PACK="$R/pack-$node"
OUT="$R/results-$node"
STORE="$R/store"
MERGED="$R/merged"
P="$PREP/execution-plan.json"
B="$PREP/bundle"
MPG=mpgz690edgew
export GIT_OPTIONAL_LOCKS=0
export CARGO_TARGET_DIR="${K10_CARGO_TARGET:-$cargo_target}" CARGO_INCREMENTAL=0
LAKE_SOURCE=${K10_LAKE_SOURCE:-"$HOME/src/benitoite-m014/repo/formal/.lake"}
export K10_EXEC_HEAD=${K10_EXEC_HEAD:-}

die() { echo "$*" >&2; exit 1; }
do_cmd() {
    if [[ $dry == 1 ]]; then
        LC_ALL=C bash -c 'printf "%q " "$@"; printf "\n"' dry "$@"
    else
        "$@"
    fi
}
stage() {
    local label=$1
    shift
    if [[ $node == "$MPG" ]]; then
        do_cmd "${OBS[@]}" stage --scope "$R/logs/$node/$label" -- "$@"
    else
        do_cmd "${OBS[@]}" stage "$R/logs/$node/$label" -- "$@"
    fi
}
part_args() {
    local host=$1 wave=$2
    PA=()
    while IFS=$'\t' read -r machine lane id; do
        if [[ $machine == "$host" && ( $wave == all || $lane == "$wave" ) && $lane != final ]]; then
            PA+=("--part" "$id")
        fi
    done < "$S/parts.tsv"
    [[ ${#PA[@]} -gt 0 ]] || die "割り当てが空"
}
actual_host=$expected_host
if [[ $dry == 0 ]]; then
    actual_host=$(hostname -s) || die "短いホスト名を取得できない"
    [[ $actual_host == "$expected_host" ]] ||
        die "機械名 $node の hostname -s は $expected_host を期待したが、実際は $actual_host"
    [[ $(cd "$REPO" && pwd -P) == "$REPO" ]] || die "作業木はリンクを含まない絶対パスで指定する"
    cd "$REPO"
    [[ ${CARGO_TARGET_DIR:0:1} == / ]] || die "Cargo の出力先には絶対パスを指定する"
    [[ -n $K10_EXEC_HEAD ]] || die "K10_EXEC_HEAD に実行 HEAD の完全 ID を指定する"
fi
do_cmd python3 -B "$S/draft.py" --head "$K10_EXEC_HEAD" --check-state

case "$action" in
    build)
        stage identity bash -euc '
            printf "machine=%s\nhostnameShort=%s\n" "$1" "$2"
            shift 2
            hostname
            git rev-parse HEAD
            git diff --binary HEAD
            git status --porcelain --untracked-files=all
            uname -a
            rustc --version
            cargo --version
            elan --version
            python3 --version
            (cd formal && lean --version)
            df -h .
            printf "CARGO_TARGET_DIR=%s\n" "$CARGO_TARGET_DIR"
            if [[ $(uname -s) == Darwin ]]; then shasum -a 256 "$@"; else sha256sum "$@"; fi
        ' identity "$node" "$actual_host" "$S/run.sh" "$S/relay.sh" "$S/draft.py" "$S/observe.py" "$S/readback.py" "$S/parts.tsv"
        if [[ $node != m1macmini ]]; then
            # 利用者の systemd の試行自体は外側の scope に入れない。
            do_cmd "${OBS[@]}" stage "$R/logs/$node/systemd-check" -- \
                systemd-run --user --scope -q -p MemoryMax=2G -p MemorySwapMax=0 -- true
        fi
        stage lake-seed bash -euc '
            if [[ -d formal/.lake && ! -L formal/.lake ]]; then
                echo "作業木にある .lake を使う"
            elif [[ -e formal/.lake || -L formal/.lake ]]; then
                echo "formal/.lake は通常のディレクトリでなければならない" >&2
                exit 1
            elif [[ $1 == none ]]; then
                echo "冷えた Lean ビルドを指定"
            else
                [[ $1 == /* && -d $1 && ! -L $1 ]]
                test ! -e formal/.lake.k10-copy
                cp -Rp "$1" formal/.lake.k10-copy
                mv formal/.lake.k10-copy formal/.lake
            fi
        ' lake-seed "$LAKE_SOURCE"
        stage lean-build bash -c 'cd formal && lake build'
        stage cargo-solver env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" cargo build -p benitoite --features formal-exchange --example answer_proof_queries
        if [[ $node == "$MPG" ]]; then
            stage cargo-cli env CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" cargo build -p benitoite --features formal-exchange --bin benitoite
        fi
        ;;
    inputs)
        if [[ $dry == 0 ]]; then mkdir "$R/draft-inputs"; fi
        stage draft-inputs env BENITOITE_DESUGAR_DIFF_DIR="$R/draft-inputs" CARGO_PROFILE_TEST_OPT_LEVEL=1 \
            cargo test --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
        ;;
    draft)
        stage draft python3 -B "$S/draft.py" --head "$K10_EXEC_HEAD" --old-plan "$OLD_PLAN" --exports "$R/draft-inputs" --output "$R/draft"
        ;;
    prepare)
        stage prepare "${F[@]}" prepare --plan "$DRAFT" --output "$PREP"
        stage prep-manifest "${OBS[@]}" manifest "$PREP" "$R/prep.tree.json" execution-plan.json expected-diff.json bundle
        ;;
    body-limits)
        stage body-limits python3 -B "$S/readback.py" body_limits "$P" "$B" "$R/body-limits.json"
        ;;
    pack)
        stage launch-review python3 -B "$S/readback.py" review "$R" "$P"
        stage prep-readback "${OBS[@]}" check "$PREP" "$R/prep.tree.json" execution-plan.json expected-diff.json bundle
        for host in m1macmini intelmacmini "$MPG"; do
            part_args "$host" all
            stage "pack-$host" "${F[@]}" pack-worker --plan "$P" --input "$B" --output "$R/pack-$host" "${PA[@]}"
            stage "manifest-$host" "${OBS[@]}" manifest "$R/pack-$host" "$R/pack-$host.tree.json"
        done
        ;;
    pilot|worker)
        P="$PACK/execution-plan.json"
        B="$PACK/bundle"
        stage "gate-$action" python3 -B "$S/readback.py" gate "$R" "$P" "$PACK" "$node"
        if [[ $action == pilot ]]; then
            part_args "$node" pilot
            stage pilot "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 1 --output "$OUT" "${PA[@]}"
        else
            if [[ $node == "$MPG" ]]; then
                stage pilot-readback python3 -B "$S/readback.py" pilot_ready "$R/logs/$node/pilot/status.json"
                part_args "$node" parallel
                stage parallel "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 5 --output "$OUT" "${PA[@]}"
                part_args "$node" serial
                stage serial "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 1 --output "$OUT" "${PA[@]}"
            else
                do_cmd python3 -B "$S/readback.py" passed "$R/logs/$node/pilot/status.json"
                part_args "$node" main
                stage main "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 1 --output "$OUT" "${PA[@]}"
            fi
            stage results-manifest "${OBS[@]}" manifest "$OUT" "$R/results-$node.tree.json"
        fi
        ;;
    close)
        incoming="$R/incoming"
        stage received-m1 "${OBS[@]}" check "$incoming/results-m1macmini" "$incoming/results-m1macmini.tree.json"
        stage received-intel "${OBS[@]}" check "$incoming/results-intelmacmini" "$incoming/results-intelmacmini.tree.json"
        stage received-mpg "${OBS[@]}" check "$OUT" "$R/results-$node.tree.json"
        stage before-collect python3 -B "$S/readback.py" sources "$P" "$incoming/results-m1macmini" "$incoming/results-intelmacmini" "$OUT"
        stage collect "${F[@]}" collect --plan "$P" --output "$STORE" \
            --source "$incoming/results-m1macmini" --source "$incoming/results-intelmacmini" --source "$OUT"
        stage named-final "${F[@]}" run-worker --plan "$P" --input "$B" --machine "$node" --jobs 1 \
            --output "$STORE" --part named-final-0000
        stage merge "${F[@]}" merge --plan "$P" --input "$B" --results "$STORE" --output "$MERGED" --final
        stage verify "${F[@]}" verify --plan "$P" --output "$MERGED" --final
        stage final-manifests "${OBS[@]}" manifest "$MERGED" "$R/manifests.tree.json" manifests
        ;;
    report)
        do_cmd python3 -B "$S/readback.py" passed "$R/logs/$node/verify/status.json"
        stage summary python3 -B "$S/readback.py" summarize "$MERGED" "$R/summary"
        stage old-fingerprints python3 -B "$S/readback.py" old "$OLD_PLAN" "$OLD_RESULTS" "$OLD_PLAN_SHA" "$OLD_RESULTS_SHA"
        rc=0
        stage compare-results "${F[@]}" compare-results --left "$OLD_RESULTS" --right "$MERGED" \
            --output "$R/compare-results.json" || rc=$?
        if [[ $dry == 0 ]]; then
            [[ $rc == 0 || $rc == 1 ]] && [[ -s "$R/compare-results.json" ]] ||
                die "前後比較の報告がない、または起動が失敗"
        fi
        rc=0
        stage proof-compare python3 -B scripts/check/formal_proof_compare.py --left "$OLD_RESULTS" \
            --right "$MERGED" --output "$R/proof-compare.json" || rc=$?
        if [[ $dry == 0 ]]; then
            [[ $rc == 0 || $rc == 1 ]] && [[ -s "$R/proof-compare.json" ]] ||
                die "証明の前後差の報告がない、または起動が失敗"
        fi
        ;;
esac
