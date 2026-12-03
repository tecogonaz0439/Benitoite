#!/bin/bash
# usage: run.sh <bin> <tag> <inputs...>
B=$1; T=$2; shift 2
export REAL_SURFACE=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
for f in "$@"; do
  n=$(basename $f .bnt); export KEEP=$PWD/keep/$T/$n; rm -rf $KEEP
  s=$(date +%s.%N)
  out=$(ulimit -v 16000000; $B formal-check $f --lean-bin $PWD/wrap2.sh 2>/dev/null); c=$?
  e=$(date +%s.%N)
  rs=$(echo "$out" | python3 -c "import sys,json; d=json.loads(sys.stdin.read() or \"{}\"); r=d.get(\"proof\",{}).get(\"rounds\",[]); print(d.get(\"rust\",{}).get(\"status\"), d.get(\"lean\",{}).get(\"status\"), \"|\", d.get(\"lean\",{}).get(\"reason\"), \"| rounds=\", len(r))" 2>/dev/null)
  dep=$( [ -f $KEEP/corpus.json ] && ./jdepth $KEEP/corpus.json | cut -f2,3 )
  echo "$out" > $KEEP.out 2>/dev/null || true
  printf "%s %s exit=%s %s %s %.1fs\n" $T $n $c "$rs" "$dep" $(echo "$e - $s" | bc)
done
