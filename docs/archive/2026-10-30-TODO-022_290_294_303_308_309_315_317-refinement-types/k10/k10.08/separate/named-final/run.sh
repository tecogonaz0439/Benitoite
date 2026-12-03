#!/bin/bash
# K10.08: named-final の固定件数の直しを、新しい版の作業木で、今の結果の写しに対して別に確かめる
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
L=~/src/benitoite-m014/k10.08-launch; O=~/src/benitoite-m014/k10.08-nfv-out
cd ~/src/benitoite-m014/k10.08-b3 && git fetch -q ../k1008-nf.bundle m014/k10.08 && git checkout -q --detach 62f80a8e3ceaf2667e8d4eb908f574f08ec6c557 || exit 1
mkdir -p $O target
rm -rf target/k1008-nfv && cp -a ~/src/benitoite-m014/k10.08/target/fconn-k10.08/store-nf/named-final-0000/data target/k1008-nfv
s=$(date +%s); python3 -B scripts/check/formal_plan.py _named target/k1008-nfv/desugar target/k1008-nfv/coverage target/k1008-nfv/batch2 > $O/named.log 2>&1
echo "named $? $(( $(date +%s)-s ))" > $O/status
s=$(date +%s); python3 -B scripts/check/formal_plan.py --self-test > $O/selftest.log 2>&1
echo "plan-selftest $? $(( $(date +%s)-s ))" >> $O/status
echo "dirty=$(git status --short | wc -l)" >> $O/status
echo done >> $O/status
