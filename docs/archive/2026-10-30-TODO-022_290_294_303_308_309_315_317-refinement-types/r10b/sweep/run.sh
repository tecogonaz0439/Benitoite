#!/bin/bash
# 篩の義務の取りこぼしの反例（R10a の台本 87 件）を check し、期待（expected.tsv）と比べる。
# 使い方: run.sh <benitoite の実行ファイル> [now|final] [first|anywhere]。
# 列を省くと now（今の期待）で照合する。三つ目を anywhere にすると、診断の符号が
# 出力のどこかに含まれることを照合する（既定は今のとおり最初の誤りの符号と比べる）。
#
# 期待の語（二列目・四列目）:
#   reject   終了 2
#   accept   終了 0
#   either   終了 3 でないこと（今は使わない。R10a の台本と同じ規則を保つため残す）
#   internal 終了 3（処理系の不具合。R10a の internal-listed と同じ）
#   未定     まだ決めていない（照合しない。件数を別に数える）
# 診断の語（三列目・五列目）:
#   E で始まる符号なら、最初の誤りの符号がそれと一致すること。anywhere なら、
#   その符号が出力のどこかに含まれること（先頭の誤りでなくてもよい）。
#   `-` なら誤りが無いこと。
#   それ以外の文は、処理系の不具合の報告にその文が含まれること。
#   未定 なら照合しない。
# 符号まで照合するのは、義務で断っていた反例が別の誤りで断られるようになったことを見落とさないためである
# （r10a/r10a-stage-fix/sweep/run.sh と同じ規則）。
set -u
bin=$1
column=${2:-now}
mode=${3:-first}
case $bin in
  /*) ;;
  *) bin=$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin") ;;
esac
here=$(cd "$(dirname "$0")" && pwd)
if [ ! -f "$here/expected.tsv" ]; then
  echo "expected.tsv が無い" >&2
  exit 2
fi
case $column in
  now|final) ;;
  *) echo "列は now か final: $column" >&2; exit 2 ;;
esac
case $mode in
  first|anywhere) ;;
  *) echo "診断の照合の口は first か anywhere: $mode" >&2; exit 2 ;;
esac
bad=0
undecided=0
while IFS=$'\t' read -r file _now _nowd _final _finald _moves _reason; do
  [ "$file" = case ] && continue
  if [ "$column" = final ]; then
    expected=$_final
    diagnostic=$_finald
  else
    expected=$_now
    diagnostic=$_nowd
  fi
  if [ "$expected" = 未定 ] || [ "$diagnostic" = 未定 ]; then
    undecided=$((undecided + 1))
    printf '%s\t%s\t未定\t未定\t%s\n' "$file" "$expected" "$_moves"
    continue
  fi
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
    internal|internal-listed) [ $code -eq 3 ] || verdict=MISS ;;
    *) verdict=MISS ;;
  esac
  case $diagnostic in
    '') ;;
    -) { [ -z "$got" ] && [ $code -ne 3 ]; } || verdict=MISS ;;
    E[0-9]*)
      if [ "$mode" = anywhere ]; then
        # 符号の前後が英数字でないことを確かめ、E0474 が E04740 などに一致しないようにする。
        printf '%s\n' "$out" |
          grep -qE "(^|[^A-Za-z0-9_])${diagnostic}([^A-Za-z0-9_]|$)" || verdict=MISS
      else
        [ "$got" = "$diagnostic" ] || verdict=MISS
      fi
      ;;
    *) printf '%s\n' "$out" | grep -qF -- "$diagnostic" || verdict=MISS ;;
  esac
  [ $verdict = MISS ] && bad=$((bad + 1))
  printf '%s\t%s\texit=%s\t%s\t%s\n' "$file" "$expected" "$code" "$verdict" "$first"
done < "$here/expected.tsv"
echo "column=$column"
[ "$mode" = anywhere ] && echo "match=anywhere"
[ $undecided -gt 0 ] && echo "undecided=$undecided"
echo "misses=$bad"
exit $bad
