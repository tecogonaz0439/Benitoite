#!/bin/bash
# formal-check を MemoryMax の下で走らせ、周回ごとの Lean の時間と結果を一行で出す。残った子は PID で止める。
# usage: fc_run.sh <benitoite> <tag> <入口...>
B=$1; T=$2; shift 2
export REAL_SURFACE=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
for f in "$@"; do
  n=$(basename $f .bnt); export KEEP=$PWD/fc3/$T-$n; rm -rf $KEEP; mkdir -p $KEEP
  systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 /usr/bin/time -v -o $KEEP/time.txt $B formal-check $f --lean-bin $PWD/tools/wrap5.sh > $KEEP/out.json 2> $KEEP/err.txt
  c=$?
  for p in $(cat $KEEP/children 2>/dev/null); do kill $p 2>/dev/null && echo "  killed leftover $p"; done
  st=$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(d['rust']['status'],d['lean']['status'],'|',d['lean']['reason'])" $KEEP/out.json 2>&1 | tail -c 160)
  echo "$T $n exit=$c $(grep 'Maximum resident' $KEEP/time.txt | awk '{print $NF}')KB $(grep 'Elapsed (wall' $KEEP/time.txt | awk '{print $NF}') $st | $(tr '\n' ' ' < $KEEP/rounds 2>/dev/null)"
done
