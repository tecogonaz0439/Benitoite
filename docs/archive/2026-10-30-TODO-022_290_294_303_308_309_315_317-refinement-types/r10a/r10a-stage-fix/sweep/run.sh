#!/bin/bash
# 篩の義務の取りこぼしの反例を全て check し、期待（expected.tsv）と比べる。
# 使い方: run.sh <benitoite の実行ファイル>。結果を標準出力へ書き、期待に外れた件数を終了状態にする。
# 終了状態の期待（二列目）: reject は終了 2、accept は終了 0、either は終了 3 でないこと、
# internal-listed は終了 3（後の段への一覧に載った処理系の不具合）。
# 診断の期待（三列目）: E で始まる符号なら、最初の誤りの符号がそれと一致すること。
# `-` なら誤りが無いこと。それ以外の文は、処理系の不具合の報告にその文が含まれること。
# 符号まで照合するのは、義務で断っていた反例が別の誤りで断られるようになったことを見落とさないためである。
set -u
bin=$1
here=$(cd "$(dirname "$0")" && pwd)
bad=0
while IFS=$'\t' read -r file expected diagnostic; do
  [ "$file" = case ] && continue
  dir=$(dirname "$here/$file")
  out=$(cd "$dir" && "$bin" check "$(basename "$file")" 2>&1)
  code=$?
  first=$(printf '%s\n' "$out" | grep -m1 -E 'error\[E[0-9]+\]|internal' || true)
  got=$(printf '%s\n' "$first" | grep -oE 'E[0-9]+' | head -1 || true)
  verdict=ok
  case $expected in
    reject) [ $code -eq 2 ] || verdict=MISS ;;
    accept) [ $code -eq 0 ] || verdict=MISS ;;
    either) [ $code -ne 3 ] || verdict=MISS ;;
    internal-listed) [ $code -eq 3 ] || verdict=MISS ;;
  esac
  case $diagnostic in
    '') ;;
    -) { [ -z "$got" ] && [ $code -ne 3 ]; } || verdict=MISS ;;
    E[0-9]*) [ "$got" = "$diagnostic" ] || verdict=MISS ;;
    *) printf '%s\n' "$out" | grep -qF -- "$diagnostic" || verdict=MISS ;;
  esac
  [ $verdict = MISS ] && bad=$((bad + 1))
  printf '%s\t%s\texit=%s\t%s\t%s\n' "$file" "$expected" "$code" "$verdict" "$first"
done < "$here/expected.tsv"
echo "misses=$bad"
exit $bad
