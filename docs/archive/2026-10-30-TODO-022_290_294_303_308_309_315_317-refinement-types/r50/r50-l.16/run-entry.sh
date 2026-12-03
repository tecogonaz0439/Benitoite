#!/bin/bash
# R50-L.16 の実入口の確認。budget-whole-inner・上限を変えた試行・F-CONN の三段の新旧の比較。
# 置き場は環境変数で与える。W: 出力先、R: 作業木の根、F: F-CONN の採取の結果、
# B: F-CONN の束の budget-whole-inner、P: 上限を変えた corpus の置き場、OLD: 基の実行ファイルの置き場。
: "${W:?}" "${R:?}" "${F:?}" "${B:?}" "${P:?}" "${OLD:?}"
C=$R/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50-l.16/compare.py
NEW=$R/formal/.lake/build/bin
mkdir -p $W/bwi
cd $W/bwi
run1() { # side bin corpus tag
  ( s=$(date +%s.%N); /usr/bin/time -v -o time-$1-$4.txt "$2/surfaceCheck" "$3" $B/named-programs-builtins.json $B/named-programs-stdlib.json golden budget-whole-inner surface-$1-$4.json > log-$1-$4.txt 2>&1; echo "exit=$? secs=$(echo "$(date +%s.%N) - $s" | bc)" >> log-$1-$4.txt ) &
}
run1 new $NEW $F/budget-whole-inner-0000/corpus.json orig
run1 old $OLD $F/budget-whole-inner-0000/corpus.json orig
for w in 1000000 60000 40000 10; do run1 new $NEW $P/corpus-whole$w.json w$w; done
wait
echo bwi-done > $W/entry.status
export OLD_BIN=$OLD NEW_BIN=$NEW
rm -rf $W/cmp-at-entry $W/cmp-calls $W/cmp-budget
python3 -B $C $W/cmp-at-entry at-entry $F/at-entry-0000/data/desugar/at-entry > $W/cmp-at-entry.log 2>&1; echo "at-entry exit=$?" >> $W/entry.status
python3 -B $C $W/cmp-calls calls $F/range-independent-0000/data/desugar/range-exchange-comparison > $W/cmp-calls.log 2>&1; echo "calls exit=$?" >> $W/entry.status
python3 -B $C $W/cmp-budget budget $F/range-budget-0000/data/desugar/range-budget $F/range-budget-0000/data/desugar/range-budget-comparison > $W/cmp-budget.log 2>&1; echo "budget exit=$?" >> $W/entry.status
echo all-done >> $W/entry.status
