#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-449c022c-r40-p12-vs-r30/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-449c022c-r40-p12-vs-r30/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-449c022c-r40-p12-vs-r30/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/449c022c82cca171be153fa39c0c02cd3ba5bd9f-default/release/benitoite "$COMMAND" "$INPUT"
fi
