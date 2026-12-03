#!/bin/sh
# R50-L.15: surfaceCheck・surfaceCheckAll を呼ぶ formal/tests の試験を順に走らせる。出力先は OUT。
# test_proof_recheck は surfaceCheck を引数に取り、処理系の example（answer_proof_queries）のビルドを要する。
cd "$(git rev-parse --show-toplevel)"
export PATH=$HOME/.elan/bin:$PATH
for t in test_batch2_exchange test_batch3_exchange test_batch4_exchange test_batch5_exchange test_extensible_exchange test_named_exchange test_range_exchange test_try_exchange test_width_exchange test_certificate_scan; do
  s=$(date +%s.%N)
  python3 -B formal/tests/$t.py > "${OUT:?}"/$t.log 2>&1
  c=$?
  e=$(date +%s.%N)
  echo "$t exit=$c seconds=$(echo "$e - $s" | bc)"
done
s=$(date +%s.%N)
python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck > "${OUT:?}"/test_proof_recheck.log 2>&1
c=$?
e=$(date +%s.%N)
echo "test_proof_recheck exit=$c seconds=$(echo "$e - $s" | bc)"
