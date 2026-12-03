#!/bin/bash
# R50.20tf: 前の全比較との証明の突き合わせを F-CONN 6 どうしと F-CONN 5 と F-CONN 6 で走らせる。
cd ~/src/benitoite-m014
F6=repo/target/fconn6/merged
F5=repo/target/fconn5/merged-full
run() {
  name=$1; left=$2; right=$3
  /usr/bin/time -v systemd-run --user --scope -q -p MemoryMax=24G -p MemorySwapMax=0 \
    python3 -B r50tf/scripts/check/formal_proof_compare.py --left $left --right $right \
    --output r50tf-bin/compare-$name.json > r50tf-bin/compare-$name.out 2> r50tf-bin/compare-$name.err
  echo $? > r50tf-bin/compare-$name.exit
}
run fconn6-fconn6 $F6 $F6
run fconn5-fconn6 $F5 $F6
