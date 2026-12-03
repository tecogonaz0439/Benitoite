#!/bin/bash
# 版ごとに応答器を測り、方式 1＋2 の応答と証明した行を比べる
for v in "x16:./wt-m12/target/release/examples/answer_proof_queries" "x4:./wt-exp/target/release/examples/answer_proof_queries" "fin2:./wt/target/release/examples/answer_proof_queries"; do
  t=${v%%:*}; a=${v#*:}
  ./tools/measure3.sh $a $t rbkeep/8 rbkeep/16 rbkeep/32 rbkeep/64 rbkeep/72 rbkeep/96 rbkeep/todo
  for n in 8 16 32 64 72 96 todo; do
    base=rbkeep/$n/answers-new.json; [ -f rbkeep/$n/answers-m12.json ] && base=rbkeep/$n/answers-m12.json
    [ -s rbkeep/$n/answers-$t.json ] && echo "  $t n=$n $(systemd-run --user --scope -q -p MemoryMax=32G python3 -I tools/compare_status.py $base rbkeep/$n/answers-$t.json | tail -2 | tr "\n" " ")"
  done
done
