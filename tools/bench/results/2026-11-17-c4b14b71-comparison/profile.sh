#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-c4b14b71-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-c4b14b71-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r10b/target/bench/builds/35f7b097bb7558431b2318bb09d61988b30e250f-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r10b/tools/bench/results/2026-11-17-c4b14b71-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r10b/target/bench/builds/c4b14b71beed0fb57820c4f30f77d17ced7182bb-default/release/benitoite "$COMMAND" "$INPUT"
fi
