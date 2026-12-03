#!/bin/bash
# K10.08: 直した独立照合を新しい版の作業木で、失敗した部分の Rust 書き出しに対して別に走らせる
set -e
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
L=~/src/benitoite-m014/k10.08-launch
cd ~/src/benitoite-m014/repo
git fetch -q ../k1008-b3.bundle m014/k10.08
git worktree add -q --detach ~/src/benitoite-m014/k10.08-b3 FETCH_HEAD
cd ~/src/benitoite-m014/k10.08-b3
git rev-parse HEAD
cp -a ~/src/benitoite-m014/k10.08/formal/.lake formal/
D=~/src/benitoite-m014/k10.08/target/fconn-k10.08/results-mpgz690edgew/batch-profile-b3-0000/data/desugar/batch3/b3
O=~/src/benitoite-m014/k10.08-b3-out; mkdir -p $O
s=$(date +%s); set +e
(cd formal && lake build surfaceCheck surfaceCheckAll desugarDiff builtinCheck coverageDiff intervalDiff) > $O/lake.log 2>&1; echo "lake $? $(( $(date +%s)-s ))" > $O/status
s=$(date +%s); python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir $D --self-test > $O/self.log 2>&1; echo "selftest $? $(( $(date +%s)-s ))" >> $O/status
s=$(date +%s); python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir $D --report $O/b3-exchange-results.json > $O/check.log 2>&1; echo "check $? $(( $(date +%s)-s ))" >> $O/status
echo "dirty=$(git status --short | wc -l)" >> $O/status
echo done >> $O/status
