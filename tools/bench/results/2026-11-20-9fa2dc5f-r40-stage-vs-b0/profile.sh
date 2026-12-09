#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-9fa2dc5f-r40-stage-vs-b0/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-9fa2dc5f-r40-stage-vs-b0/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/80e8127a4f7edff946529153b2002666cc35edc1-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-20-9fa2dc5f-r40-stage-vs-b0/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/9fa2dc5fe3a896760feab61f025ea25b88ba25fd-default/release/benitoite "$COMMAND" "$INPUT"
fi
