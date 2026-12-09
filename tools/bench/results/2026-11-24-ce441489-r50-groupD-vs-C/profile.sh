#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/ce4414891dad501f0a2ac951b96eb0ce79b4f5b9-default/release/benitoite "$COMMAND" "$INPUT"
fi
