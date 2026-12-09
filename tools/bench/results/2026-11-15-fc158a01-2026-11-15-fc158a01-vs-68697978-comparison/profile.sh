#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-15-fc158a01-2026-11-15-fc158a01-vs-68697978-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-15-fc158a01-2026-11-15-fc158a01-vs-68697978-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/686979785ce3d7605da06d13f0cd83f679a6c966-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-15-fc158a01-2026-11-15-fc158a01-vs-68697978-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/fc158a011f00ca0ede9abd55787f5b5054621563-default/release/benitoite "$COMMAND" "$INPUT"
fi
