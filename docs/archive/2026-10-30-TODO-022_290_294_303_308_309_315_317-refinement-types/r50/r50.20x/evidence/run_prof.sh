#!/bin/bash
# R50.20x: 周回 1 の置き場を写し、計測用の driver（または元の surfaceCheck）を打ち切り付きで直接起動する
# usage: run_prof.sh <周回 1 の置き場> <tag> <prof|orig> <timeout 秒> [環境変数=値 ...]
D=$1; T=$2; B=$3; L=$4; shift 4
X=$HOME/src/benitoite-m014/r50x-lean
case $B in
  prof) BIN=$X/build/prof ;;
  orig) BIN=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck ;;
esac
W=$X/runs/$T; rm -rf $W; mkdir -p $X/runs; cp -r $D $W
mapfile -t ARGS < $W/args
for i in "${!ARGS[@]}"; do [[ "${ARGS[$i]}" == /tmp/benitoite-formal-*/answers.json ]] && ARGS[$i]=answers.json; done
rm -rf $W/certificates-1 $W/queries-1 $W/report-1.json
cd $W && env "$@" R50X_PROF_OUT=$W/prof.tsv systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0 /usr/bin/time -v -o time.txt timeout $L $BIN "${ARGS[@]}" > out.txt 2> err.txt
c=$?
r=$(python3 -c "import json;d=json.load(open('report-1.json'));e=d.get('proofExchange',{});print('result',d.get('result'),'stage',e.get('stage'),'rejected',len(e.get('rejectedCertificates') or []),'reason',e.get('reason'),'prep',d.get('preparationNanos'),'check',d.get('checkNanos'))" 2>&1 | tail -c 300)
echo "$T exit=$c rss=$(grep 'Maximum resident' time.txt | awk '{print $NF}')KB wall=$(grep 'Elapsed (wall' time.txt | awk '{print $NF}') $r $(tail -c 200 err.txt | tr '\n' ' ')"
