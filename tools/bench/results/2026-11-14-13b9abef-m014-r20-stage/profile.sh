#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-14-13b9abef-m014-r20-stage/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-14-13b9abef-m014-r20-stage/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/7b84a72f6ddea0a7143e28fefa4197163ffd8294-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-14-13b9abef-m014-r20-stage/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/13b9abefc7194bf11470df4926f83566403cf9de-default/release/benitoite "$COMMAND" "$INPUT"
fi
