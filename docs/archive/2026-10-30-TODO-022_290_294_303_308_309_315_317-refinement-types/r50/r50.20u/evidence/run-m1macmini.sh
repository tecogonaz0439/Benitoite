#!/bin/bash
# usage: run.sh <bin> <tag> <inputs...>
B=$1; T=$2; shift 2
export REAL_SURFACE=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
for f in "$@"; do
  n=$(basename $f .bnt); export KEEP=$PWD/keep/$T/$n; rm -rf $KEEP
  s=$(date +%s.%N 2>/dev/null || date +%s)
  out=$($B formal-check $f --lean-bin $PWD/wrap.sh 2>/dev/null); c=$?
  e=$(date +%s)
  rs=$(echo "$out" | python3 -c "import sys,json; d=json.loads(sys.stdin.read() or \"{}\"); print(d.get(\"rust\",{}).get(\"status\"), d.get(\"lean\",{}).get(\"status\"), \"|\", d.get(\"lean\",{}).get(\"reason\"), \"| rounds=\", len(d.get(\"proof\",{}).get(\"rounds\",[])))" 2>/dev/null)
  dep=$( [ -f $KEEP/corpus.json ] && python3 depth.py brief $KEEP/corpus.json | cut -f2,3 )
  echo "$T $n exit=$c $rs $dep"
done
