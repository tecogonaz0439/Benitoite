#!/usr/bin/env bash
set -euo pipefail
# formal-check が起動する surfaceCheck も同じプロセスグループに置く。
set -m

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

[[ $# == 1 && -n $1 ]] || fail 'リポジトリの根で bash run.sh <出力ディレクトリ> を指定する。'
[[ -f Cargo.toml && -f formal/lakefile.toml ]] || fail 'リポジトリの根で実行する。'

rust=target/debug/benitoite
lean=formal/.lake/build/bin/surfaceCheck
for executable in "$rust" "$lean"; do
    [[ -f $executable && -x $executable ]] || fail "実行ファイルがない: $executable"
done
command -v python3 >/dev/null || fail 'python3 がない。'

here=${BASH_SOURCE[0]%/*}
[[ -f $here/summarize.py ]] || fail 'summarize.py がない。'
# 入口の名前はリポジトリ相対で保存する。
here=${here#"$PWD"/}
here=${here#./}

shapes=(bind-slot list branch)
entries=(file project)
budgets=(1 10 9000 default)

input_path() {
    local path="$here/inputs/$1/$2/$3"
    if [[ $2 == file ]]; then
        printf '%s/main.bnt\n' "$path"
    else
        printf '%s\n' "$path"
    fi
}

# 欠落入力があれば一件も起動しない。
for shape in "${shapes[@]}"; do
    for entry in "${entries[@]}"; do
        for budget in "${budgets[@]}"; do
            input=$(input_path "$shape" "$entry" "$budget")
            if [[ $entry == project ]]; then
                [[ -f $input/main.bnt && -f $input/package.bnt ]] || fail "入力がない: $input"
            else
                [[ -f $input ]] || fail "入力がない: $input"
            fi
        done
    done
done

out=$1
mkdir -p -- "$out"
shopt -s nullglob dotglob
existing=("$out"/*)
shopt -u nullglob dotglob
[[ ${#existing[@]} == 0 ]] || fail "出力ディレクトリが空でない: $out"

# 中断時にも、まだ起動していない行を一覧から落とさない。
printf 'shape\tentry\tbudget\tinput\n' > "$out/cases.tsv"
for shape in "${shapes[@]}"; do
    for entry in "${entries[@]}"; do
        for budget in "${budgets[@]}"; do
            input=$(input_path "$shape" "$entry" "$budget")
            printf '%s\t%s\t%s\t%s\n' "$shape" "$entry" "$budget" "$input" >> "$out/cases.tsv"
        done
    done
done

pid=
phase=
prefix=
started=0

record() {
    printf '%s\n' "$1" > "$prefix.exit"
    printf '%s\n' "$2" > "$prefix.termination"
    printf '%s\n' "$((SECONDS - started))" > "$prefix.seconds"
}

summarize() {
    python3 -I "$here/summarize.py" "$out"
}

interrupted() {
    trap '' INT TERM HUP
    if [[ -n $pid ]]; then
        kill -KILL -- "-$pid" 2>/dev/null || :
        local rc=0
        wait "$pid" 2>/dev/null || rc=$?
        record "$rc" interrupted
    fi
    summarize || :
    printf '%s\n' "中断した。起動済みの出力と summary.tsv を確認する: $out" >&2
    exit "$1"
}
trap 'interrupted 130' INT
trap 'interrupted 143' TERM
trap 'interrupted 129' HUP

run_one() {
    prefix=$1
    local stdout=$2
    shift 2
    local rc=0 termination=exited
    started=$SECONDS
    printf '%q ' "$@" > "$prefix.command"
    printf '\n' >> "$prefix.command"
    "$@" > "$stdout" 2> "$prefix.stderr" < /dev/null &
    pid=$!
    while kill -0 -- "$pid" 2>/dev/null; do
        if (( SECONDS - started >= 300 )); then
            if kill -KILL -- "-$pid" 2>/dev/null; then
                termination=timeout
            elif kill -0 -- "$pid" 2>/dev/null; then
                # グループの停止に失敗した場合も待ち続けない。
                kill -KILL -- "$pid" 2>/dev/null || :
                termination=kill-error
            fi
            break
        fi
        sleep 0.1
    done
    wait "$pid" 2>/dev/null || rc=$?
    pid=
    record "$rc" "$termination"
    printf '%s %s: 終了 %s (%s)\n' "$case_id" "$phase" "$rc" "$termination" >&2
}

# Rust の拒否も証拠なので、比較側を省かず両方の終了と出力を残す。
while IFS=$'\t' read -r shape entry budget input; do
    [[ $shape != shape ]] || continue
    case_id="$shape/$entry/$budget"
    dest="$out/$case_id"
    mkdir -p -- "$dest"
    phase=check
    run_one "$dest/rust" "$dest/rust.json" "$rust" check --report=json "$input"
    phase=formal-check
    run_one "$dest/formal" "$dest/report.json" "$rust" formal-check "$input" --lean-bin "$lean"
done < "$out/cases.tsv"

summarize
