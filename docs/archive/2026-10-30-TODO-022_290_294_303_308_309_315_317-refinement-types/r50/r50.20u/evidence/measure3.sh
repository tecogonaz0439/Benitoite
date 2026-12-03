#!/bin/bash
# 応答器を MemoryMax の下で走らせ、最大常駐量・時間・応答の大きさと SHA-256 を一行で出す（応答は読み込まない）
# usage: measure3.sh <answer_proof_queries> <tag> <dir...>
A=$1; T=$2; shift 2
for d in "$@"; do
  o=$d/answers-$T.json
  systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 \
    /usr/bin/time -v -o $d/time-$T.txt $A $d/corpus.json $d/builtins.json $d/stdlib.json $d/queries-0/queries.json $o 2> $d/err-$T.txt
  c=$?
  rss=$(grep "Maximum resident" $d/time-$T.txt | awk "{print \$NF}")
  wall=$(grep "Elapsed (wall" $d/time-$T.txt | awk "{print \$NF}")
  echo "$T $d exit=$c maxRssKB=$rss wall=$wall bytes=$(stat -c %s $o 2>/dev/null) sha256=$(sha256sum $o 2>/dev/null | cut -c1-16) $(tail -c 120 $d/err-$T.txt | tr "\n" " ")"
done
