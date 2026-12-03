#!/bin/bash
# R50.20x: 計測用の driver を、全比較の作業木のビルド済みの成果物を読むだけで作る
set -e
DIR=$HOME/src/benitoite-m014/r50x-lean
REPO=$HOME/src/benitoite-m014/repo/formal
TC=$HOME/.elan/toolchains/leanprover--lean4---v4.34.1
cd $DIR
mkdir -p build
python3 - <<'PY'
import json, os
repo = os.path.expanduser('~/src/benitoite-m014/repo/formal')
d = json.load(open(f'{repo}/.lake/build/ir/SurfaceCheck/Main.setup.json'))
d['name'] = 'R50xProf.Main'
json.dump(d, open('build/setup.json', 'w'))
rsp = open(f'{repo}/.lake/build/bin/surfaceCheck.rsp').read()
old = f'"{repo}/.lake/build/ir/SurfaceCheck/Main.c.o.export"'
assert old in rsp
open('build/prof.rsp', 'w').write(rsp.replace(old, '"' + os.getcwd() + '/build/Main.c.o"'))
PY
s=$(date +%s)
systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0 $TC/bin/lean -M 12288 --setup build/setup.json R50xProf/Main.lean -o build/Main.olean -c build/Main.c
echo "lean $(( $(date +%s) - s ))s"
s=$(date +%s)
$TC/bin/clang -c -o build/Main.c.o build/Main.c -I $TC/include -fstack-clash-protection -ffp-contract=off -fdata-sections -ffunction-sections -fPIC -fvisibility=hidden -Wno-unused-command-line-argument --sysroot $TC -nostdinc -isystem $TC/include/clang -O3 -DNDEBUG -DLEAN_EXPORTING
echo "clang $(( $(date +%s) - s ))s"
s=$(date +%s)
$TC/bin/clang -o build/prof @build/prof.rsp
echo "link $(( $(date +%s) - s ))s"
ls -la build/prof
