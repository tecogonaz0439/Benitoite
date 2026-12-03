#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-f7784b5a-k10-13-vs-start/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-f7784b5a-k10-13-vs-start/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/081aec16fa1853d08e8ec08ac7ea86f7a19c33ac-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-f7784b5a-k10-13-vs-start/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/f7784b5ad4c5311dcd33dd18b0aa873941ab7777-default/release/benitoite "$COMMAND" "$INPUT"
fi
