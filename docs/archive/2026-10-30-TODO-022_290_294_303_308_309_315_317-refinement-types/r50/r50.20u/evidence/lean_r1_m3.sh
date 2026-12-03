#!/bin/bash
# 方式 3 の CLI で formal-check の周回の置き場を残し、周回 1 を打ち切りなし（上限 900 秒）で直接走らせる
export REAL_SURFACE=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
for n in "$@"; do
  export KEEP=$PWD/lean3/$n; rm -rf $KEEP; mkdir -p $KEEP
  systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 ./wt/target/release/benitoite formal-check in/refined-bind-$n.bnt --lean-bin $PWD/tools/wrap4.sh > $KEEP/fc.out 2>/dev/null
  pkill -P $$ surfaceCheck 2>/dev/null
  d=$(ls -d $KEEP/inv-* | sort | tail -1)
  ./tools/lean_round1.sh $d $d/answers-1.json m3 900
done
