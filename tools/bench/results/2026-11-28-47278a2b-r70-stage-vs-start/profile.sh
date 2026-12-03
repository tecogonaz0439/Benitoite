#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-47278a2b-r70-stage-vs-start/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-47278a2b-r70-stage-vs-start/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/6bb207274fdf4302982bb3c5d21e5b4db018cc83-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-28-47278a2b-r70-stage-vs-start/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/47278a2b916b1cebbfdfbcfb3a03ee4fcdd1c274-default/release/benitoite "$COMMAND" "$INPUT"
fi
