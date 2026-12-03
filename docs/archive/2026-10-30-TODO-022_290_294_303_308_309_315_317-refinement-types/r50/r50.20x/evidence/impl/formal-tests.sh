#!/bin/bash
# R50.20x: 交換の報告を読む形式化の試験を、作業の clone の実行ファイルで一つずつ走らせる
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
W=$HOME/src/benitoite-m014/r50x-impl/wt
L=$W/formal/.lake/build/bin
R=$W
cd $W
run() { name=$1; shift; s=$(date +%s); ( cd ${DIR:-$W} && systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0 "$@" ) > ../tests-$name.log 2>&1; echo "$name exit=$? $(( $(date +%s)-s ))s"; }
run certificate-scan python3 -B formal/tests/test_certificate_scan.py
run record-projection python3 -B formal/tests/test_record_projection.py $L/surfaceCheck $R/target/debug/examples/answer_proof_queries
for n in named extensible try; do run $n-independent python3 -I formal/tests/test_${n}_exchange.py; done
for n in batch2 batch3 batch4 batch5; do run $n-independent python3 -B formal/tests/test_${n}_exchange.py; done
DIR=$W/formal run certificate-scan-axioms lake env lean -M 12288 tests/CertificateScan.lean
DIR=$W/formal run fixed-proof-collection lake env lean -M 12288 tests/CheckFixedProofCollection.lean
DIR=$W/formal run record-projection-axioms lake env lean -M 12288 tests/RecordProjection.lean
