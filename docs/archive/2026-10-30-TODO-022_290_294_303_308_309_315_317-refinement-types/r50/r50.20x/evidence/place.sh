#!/bin/bash
# R50.20x: 方式 3 の CLI で formal-check を走らせ、周回 1 の置き場を r50x-lean/place/<n> に残す（r50u-impl は読むだけ）
set -u
U=$HOME/src/benitoite-m014/r50u-impl
X=$HOME/src/benitoite-m014/r50x-lean
export REAL_SURFACE=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
for n in "$@"; do
  export KEEP=$X/place/$n; rm -rf $KEEP; mkdir -p $KEEP
  cd $X
  systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 $U/wt/target/release/benitoite formal-check $U/in/refined-bind-$n.bnt --lean-bin $U/tools/wrap4.sh > $KEEP/fc.out 2>$KEEP/fc.err
  echo "n=$n exit=$? dirs=$(ls -d $KEEP/inv-* | wc -l)"
done
