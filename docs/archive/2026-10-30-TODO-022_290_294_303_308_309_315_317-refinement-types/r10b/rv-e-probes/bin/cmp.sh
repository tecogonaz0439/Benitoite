#!/bin/bash
# 使い方: BIN_DIR=<版ごとの実行ファイルの置き場> VERS="28b 34a" MODE=check cmp.sh file.bnt...
# 実行ファイルの名前は benitoite-<版> とする。
S=${BIN_DIR:?set BIN_DIR to the directory of benitoite-<version> binaries}
vers=${VERS:-"28b 29m 28c 30m 31a 32b 33m 34a"}
mode=${MODE:-check}
for f in "$@"; do
  line="$(basename "$f")"
  for v in $vers; do
    out=$(cd "$(dirname "$f")" && "$S/benitoite-$v" $mode "$(basename "$f")" 2>&1); c=$?
    e=$(printf '%s\n' "$out" | grep -m1 -oE 'error\[E[0-9]+\]|internal[^\n]{0,50}|need got [-0-9]+|BAD[^\n]{0,40}' | head -1)
    line="$line | $v:$c ${e}"
  done
  echo "$line"
done
