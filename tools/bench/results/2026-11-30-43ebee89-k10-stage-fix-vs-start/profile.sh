#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-30-43ebee89-k10-stage-fix-vs-start/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-30-43ebee89-k10-stage-fix-vs-start/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/081aec16fa1853d08e8ec08ac7ea86f7a19c33ac-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-30-43ebee89-k10-stage-fix-vs-start/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/43ebee89538d0aa9cb88aae2233a40eded95fd76-default/release/benitoite "$COMMAND" "$INPUT"
fi
