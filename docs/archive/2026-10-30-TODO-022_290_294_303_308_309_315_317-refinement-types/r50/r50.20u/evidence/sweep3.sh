#!/bin/bash
# 本番の版で応答器を測り、方式 1＋2 の応答と証明した行を比べ、formal-check を通す
t=fin3; a=./wt/target/release/examples/answer_proof_queries
./tools/measure3.sh $a $t rbkeep/8 rbkeep/16 rbkeep/32 rbkeep/64 rbkeep/72 rbkeep/96 rbkeep/todo
for n in 8 16 32 64 72 96 todo; do
  base=rbkeep/$n/answers-new.json; [ -f rbkeep/$n/answers-m12.json ] && base=rbkeep/$n/answers-m12.json
  [ -s rbkeep/$n/answers-$t.json ] && echo "  $t n=$n $(systemd-run --user --scope -q -p MemoryMax=32G python3 -I tools/compare_status.py $base rbkeep/$n/answers-$t.json | tail -2 | tr "\n" " ")"
done
./tools/fc_run.sh ./wt/target/release/benitoite fin3 in/refined-bind-8.bnt in/refined-bind-16.bnt in/refined-bind-32.bnt in/refined-bind-64.bnt in/refined-bind-72.bnt in/refined-bind-96.bnt
