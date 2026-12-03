#!/bin/bash
export PATH=$HOME/.elan/bin:$HOME/.cargo/bin:$PATH
L=~/src/benitoite-m014/k10w-logs/c03; mkdir -p $L; : > $L/status
cd ~/src/benitoite-m014/k10w || exit 2
git checkout -q -f --detach 01970f4751a9fa0c655da488a824081cfaa28b26 && git clean -fdq formal crates scripts
git rev-parse HEAD > $L/head
s=$(date +%s); (cd formal && lake build surfaceCheck surfaceCheckAll) > $L/lake.log 2>&1; echo "lake $? $(( $(date +%s)-s ))" >> $L/status
s=$(date +%s); CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange > $L/cargo.log 2>&1; echo "cargo $? $(( $(date +%s)-s ))" >> $L/status
for f in crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt crates/benitoite/tests/desugar_export/refined-constant.bnt; do n=$(basename $f .bnt)
  target/debug/benitoite formal-check $f --lean-bin formal/.lake/build/bin/surfaceCheck > $L/$n.json 2> $L/$n.stderr; e=$?
  python3 -c "import json,sys;r=json.load(open(sys.argv[1]));print(sys.argv[2], \"exit\", sys.argv[3], \"rust\", (r.get(\"rust\") or {}).get(\"status\"), \"lean\", (r.get(\"lean\") or {}).get(\"status\"))" $L/$n.json $n $e >> $L/status 2>&1
done
echo done >> $L/status
