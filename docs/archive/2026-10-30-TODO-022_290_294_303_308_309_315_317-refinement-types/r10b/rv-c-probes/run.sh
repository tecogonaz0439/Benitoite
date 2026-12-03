#!/bin/bash
# 群 C のレビュー（RV-R10b.C）の探りの入力を、複数の版の実行ファイルで並べて走らせる。
# 使い方: BIN_DIR=<実行ファイルの置き場> VERS="23 20" run.sh file.bnt...
# 置き場には benitoite-<版> の名で debug の実行ファイルを置く（例: benitoite-23 は a32267da5、benitoite-20 は 517192433）。
: "${BIN_DIR:?BIN_DIR を指定する}"
vers=${VERS:-"23 20"}
for f in "$@"; do
  line="$(basename "$f")"
  for v in $vers; do
    out=$(cd "$(dirname "$f")" && "$BIN_DIR/benitoite-$v" check "$(basename "$f")" 2>&1); c=$?
    e=$(printf '%s\n' "$out" | grep -m1 -oE 'error\[E[0-9]+\]|internal[^\n]{0,60}' | head -1)
    line="$line | $v:$c ${e}"
  done
  echo "$line"
done
