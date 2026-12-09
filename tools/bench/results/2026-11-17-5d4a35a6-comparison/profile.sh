#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-5d4a35a6-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-5d4a35a6-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r10b/target/bench/builds/35f7b097bb7558431b2318bb09d61988b30e250f-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-5d4a35a6-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r10b/target/bench/builds/5d4a35a617c313217202fc897aa64617161bb70f-default/release/benitoite "$COMMAND" "$INPUT"
fi
