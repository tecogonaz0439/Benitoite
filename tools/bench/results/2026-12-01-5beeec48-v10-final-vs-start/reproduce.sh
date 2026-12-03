#!/bin/sh
# 再現用の呼び方。公開記録の整理では実行していない。
set -eu
: "${1:?リポジトリの絶対パスを指定する}"
: "${2:?未使用の出力先の絶対パスを指定する}"
repo=$1
out=$2
test ! -e "$out"
cd "$repo"
export BENITOITE_DEV_IO_MODE=direct CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0
exec python3 tools/bench/compare/run.py --tier short \
 --state before=80e8127a4f7edff946529153b2002666cc35edc1 \
 --state after=5beeec48237a76ea28af6f566c295c8745fdfbb5 \
 --name v10-final-vs-start --out "$out"
