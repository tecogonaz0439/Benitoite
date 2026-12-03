#!/bin/bash
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
cd ~/src/benitoite-m014/k10w || exit 2
V=~/src/benitoite-m014/k10w-logs/bindvar
for f in $V/*.bnt; do n=$(basename $f .bnt)
  target/debug/benitoite check --report=json $f > $V/$n.rust.json 2>$V/$n.rust.stderr; r=$?
  target/debug/benitoite formal-check $f --lean-bin formal/.lake/build/bin/surfaceCheck > $V/$n.fc.json 2>$V/$n.fc.stderr; c=$?
  echo "$n rust=$r fc=$c" >> $V/status
done
echo done >> $V/status
