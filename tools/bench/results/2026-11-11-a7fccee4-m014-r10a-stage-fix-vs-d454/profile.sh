#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-a7fccee4-m014-r10a-stage-fix-vs-d454/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-a7fccee4-m014-r10a-stage-fix-vs-d454/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/d45496400db21773da4f023bef74f74e64711f4b-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-a7fccee4-m014-r10a-stage-fix-vs-d454/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/a7fccee474d26abc456f14834c60c52b2c39f4ad-default/release/benitoite "$COMMAND" "$INPUT"
fi
