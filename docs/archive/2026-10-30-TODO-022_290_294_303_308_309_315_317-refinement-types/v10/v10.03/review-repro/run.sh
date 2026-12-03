#!/bin/bash
# 使い方: run.sh <名前> <実行ファイル>。このディレクトリの入力ごとに check --report=json を実行し、
# m3 の入力は --deny-warnings と既定の check も実行する。結果は out-<名前>/ に置く。
# 実行した版は入力の場所を <remote>/v10-probe/v1003 に固定していた。ここではこのディレクトリを使う。
N=$1; B=$2
D=$(cd "$(dirname "$0")" && pwd)
O=$D/out-$N; mkdir -p "$O"
echo running > "$O/status"
sha256sum "$B" > "$O/binary.sha256"
cd "$D"
for f in *.bnt; do
  b=${f%.bnt}
  "$B" check --report=json "$f" > "$O/$b.json.stdout" 2> "$O/$b.json.stderr"; echo $? > "$O/$b.json.exit"
  case $b in m3-*)
    "$B" check --deny-warnings "$f" > "$O/$b.deny.stdout" 2> "$O/$b.deny.stderr"; echo $? > "$O/$b.deny.exit"
    "$B" check "$f" > "$O/$b.plain.stdout" 2> "$O/$b.plain.stderr"; echo $? > "$O/$b.plain.exit";;
  esac
done
echo done > "$O/status"
