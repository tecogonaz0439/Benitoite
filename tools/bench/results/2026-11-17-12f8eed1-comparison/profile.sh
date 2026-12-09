#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-12f8eed1-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-12f8eed1-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/01cc2a1d60996e964095cf05ad9a3deb08217f7a-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-12f8eed1-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/12f8eed13de6744a5e6d7df8d0a7a226c88d43ff-default/release/benitoite "$COMMAND" "$INPUT"
fi
