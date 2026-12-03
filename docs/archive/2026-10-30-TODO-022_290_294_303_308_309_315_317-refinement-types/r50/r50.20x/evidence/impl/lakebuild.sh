#!/bin/bash
# R50.20x: 作業の clone で既定の lake build を走らせ、時間と最大常駐量を残す
export PATH=$HOME/.elan/bin:$PATH
cd $HOME/src/benitoite-m014/r50x-impl/wt/formal
systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0 /usr/bin/time -v -o ../../lake-build.time lake build > ../../lake-build.log 2>&1
echo "exit=$?" >> ../../lake-build.log
