#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-551db9c4-r50-groupE-vs-D/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-551db9c4-r50-groupE-vs-D/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/8cfa96f4326542dfc0a6030a11f73c2702348afb-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-551db9c4-r50-groupE-vs-D/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/551db9c4fbff60e6da70fe4de0266308d26c98d7-default/release/benitoite "$COMMAND" "$INPUT"
fi
