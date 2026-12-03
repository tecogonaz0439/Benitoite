#!/bin/bash
# 使い方: work.sh <名前> <base の完全 ID> [check.sh への追加の引数...]
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
export CARGO_BUILD_JOBS=4
n=$1; base=$2; shift 2
L=~/src/benitoite-m014/k10r-logs/$n; mkdir -p $L
cd ~/src/benitoite-m014/k10r || exit 2
git rev-parse HEAD > $L/head
s=$(date +%s); bash scripts/check.sh --level work --base $base "$@" > $L/work.log 2>&1; e=$?; echo "work $e $(( $(date +%s)-s ))" > $L/status
grep -E "^test result:" $L/work.log | awk "{p+=\$4; f+=\$6} END {print \"passed\", p, \"failed\", f}" >> $L/status
echo done >> $L/status
