#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-16-0ce2765c-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-16-0ce2765c-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/35f7b097bb7558431b2318bb09d61988b30e250f-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-16-0ce2765c-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/0ce2765ccdef36308df555dd74810f6e3c8b69a7-default/release/benitoite "$COMMAND" "$INPUT"
fi
