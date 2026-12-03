#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-23-6db168c6-r50-groupC-vs-B/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-23-6db168c6-r50-groupC-vs-B/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/29802d4a83ec95c40c7e43c067919c91b6da0174-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-r50u/tools/bench/results/2026-11-23-6db168c6-r50-groupC-vs-B/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-r50u/target/bench/builds/6db168c60083ffdfd012f184eb6ec117a1fbbec7-default/release/benitoite "$COMMAND" "$INPUT"
fi
