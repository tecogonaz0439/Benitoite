#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-633592aa-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-633592aa-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/7328876728f88c50dab990009db48b345c17dd1c-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-633592aa-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/633592aaf5cffa83baf68602ee667a75c2f6bcfe-default/release/benitoite "$COMMAND" "$INPUT"
fi
