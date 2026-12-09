#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-18-000a4435-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-18-000a4435-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/46f3ff1ea104039c1a1cb777f94b91e864ab0f91-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-18-000a4435-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/000a4435fd9c08ae2c2d9e85577f87f75c81f318-default/release/benitoite "$COMMAND" "$INPUT"
fi
