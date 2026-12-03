#!/usr/bin/env bash
set -euo pipefail
base="$HOME/src/benitoite-m014"
src="$base/v10-release-inputs/interval-diagnosis"
builds="$base/v10-release-c/target/bench/builds"
perf_root="$src/profiler/extracted"
out="$src/function-profile-cpu"
mkdir "$out"
cd "$src"
perf_tool() { LD_LIBRARY_PATH="$perf_root/usr/lib64" "$perf_root/usr/bin/perf" "$@"; }
perf_tool version > "$out/environment.txt"
cat /proc/sys/kernel/perf_event_paranoid >> "$out/environment.txt"
cat profiler/checksums.log >> "$out/environment.txt"
uname -smr >> "$out/environment.txt"
input=$(python3 -B -c 'import json; print(next(r["file"] for r in json.load(open("plan.json"))["inputs"] if r["id"]=="official-256"))')
echo "e3563b1d4a41ef4576e03be8a9ef507f7445a4eefc3417db50f8bf09448d2611  $input" | sha256sum -c -
for state in before after; do
    path_sha=$(python3 -B -c 'import json,sys; s=json.load(open("plan.json"))["states"][sys.argv[1]]; print(s["binary"],s["binary_sha256"])' "$state")
    read -r path expected <<< "$path_sha"
    bin="$builds/$path"
    echo "$expected  $bin" | sha256sum -c -
    date -Is >> "$out/environment.txt"
    perf_tool record --quiet --all-user --user-callchains -e cpu-clock:u -F 997 --call-graph dwarf,16384 \
        -o "$out/$state.data" -- env -u LD_LIBRARY_PATH BENITOITE_DEV_IO_MODE=direct \
        bash -c 'set -eu; for i in 1 2 3 4 5 6 7 8; do "$1" check "$2"; done' _ "$bin" "$src/$input" \
        > "$out/$state.stdout" 2> "$out/$state.stderr"
    for scope in self children; do
        columns=--no-children
        if test "$scope" = children; then columns=--children; fi
        perf_tool report --stdio --percentage relative "$columns" --call-graph none \
            --percent-limit 0.0 --sort dso,symbol -i "$out/$state.data" > "$out/$state-$scope.txt" 2> "$out/$state-$scope.stderr"
    done
    perf_tool report --stdio --no-children --call-graph none --sort comm -i "$out/$state.data" > "$out/$state-threads.txt"
    sha256sum "$out/$state.data" >> "$out/raw-sha256.txt"
    wc -c "$out/$state.data" >> "$out/raw-bytes.txt"
done
date -Is >> "$out/environment.txt"
echo done > "$out/status"
