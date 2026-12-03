#!/bin/bash
# 周回 1 の置き場で、応答を差し替えて Lean を打ち切りなし（上限 timeout 秒）で直接起動する
# usage: lean_round1.sh <周回 1 の置き場> <応答の文書> <tag> <timeout 秒>
D=$1; A=$2; T=$3; L=${4:-900}
LEAN=$HOME/src/benitoite-m014/repo/formal/.lake/build/bin/surfaceCheck
W=$D-$T; rm -rf $W; cp -r $D $W
cp $A $W/answers-1.json
python3 - "$W" <<'PY'
import hashlib, json, os, sys
w = sys.argv[1]
index = json.load(open(f"{w}/answers.json"))
data = open(f"{w}/answers-1.json", "rb").read()
for run in index["runs"]:
    for r in run["rounds"]:
        if r["responses"]["path"] == "answers-1.json":
            r["responses"]["bytes"] = len(data)
            r["responses"]["sha256"] = hashlib.sha256(data).hexdigest()
json.dump(index, open(f"{w}/answers.json", "w"), separators=(",", ":"))
PY
mapfile -t ARGS < $W/args
for i in "${!ARGS[@]}"; do [[ "${ARGS[$i]}" == /tmp/benitoite-formal-*/answers.json ]] && ARGS[$i]=answers.json; done
rm -rf $W/certificates-1 $W/queries-1 $W/report-1.json
cd $W && systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 /usr/bin/time -v -o time.txt timeout $L $LEAN "${ARGS[@]}" > out.txt 2> err.txt
c=$?
r=$(python3 -c "import json;d=json.load(open('report-1.json'));e=d.get('proofExchange',{});print('result',d.get('result'),'stage',e.get('stage'),'rejected',len(e.get('rejectedCertificates') or []),'reason',e.get('reason'))" 2>&1 | tail -c 200)
echo "$T $(basename $D) exit=$c $(grep 'Maximum resident' time.txt | awk '{print $NF}')KB $(grep 'Elapsed (wall' time.txt | awk '{print $NF}') answers=$(stat -c %s answers-1.json) $r $(tail -c 150 err.txt | tr '\n' ' ')"
