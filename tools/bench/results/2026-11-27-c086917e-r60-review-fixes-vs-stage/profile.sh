#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r60i/tools/bench/results/2026-11-27-c086917e-r60-review-fixes-vs-stage/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r60i/tools/bench/results/2026-11-27-c086917e-r60-review-fixes-vs-stage/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r60i/target/bench/builds/19a0b88a4f98c98182df38709fe191c9cee495f2-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r60i/tools/bench/results/2026-11-27-c086917e-r60-review-fixes-vs-stage/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r60i/target/bench/builds/c086917ec53b2579b979f35e7cc9a996b1f0ae34-default/release/benitoite "$COMMAND" "$INPUT"
fi
