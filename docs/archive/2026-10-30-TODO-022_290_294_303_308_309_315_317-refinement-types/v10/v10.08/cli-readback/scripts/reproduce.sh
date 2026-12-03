#!/bin/sh
# 保存したCLI観測を読み直す。候補CLI・Cargo・Lean・SSHは呼ばない。
set -eu
: "${1:?候補CのGitオブジェクトを読めるrepoを指定}"
: "${2:?expected.jsonとcaptureを持つ採取原本を指定}"
: "${3:?capture-readbackとcompare-repairを持つ支援原本を指定}"
: "${4:?存在しない出力先を指定}"
repo=$1
evidence=$2
support=$3
out=$4
scripts=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
test ! -e "$out"
python3 -B "$scripts/readback.py" --evidence "$evidence" --out "$out"
python3 -B "$scripts/conditions.py" --evidence "$evidence" --repo "$repo" --out "$out"
python3 -B "$scripts/remaining_conditions.py" --evidence "$evidence" --out "$out"
if [ "$#" -ge 5 ]; then
 python3 -B "$scripts/finalize.py" --evidence "$evidence" --repo "$repo" --support "$support" --out "$out" --reread "$5"
else
 python3 -B "$scripts/finalize.py" --evidence "$evidence" --repo "$repo" --support "$support" --out "$out"
fi
python3 -B "$scripts/selftest.py" --data "$out" --out "$out/selftest.json"
