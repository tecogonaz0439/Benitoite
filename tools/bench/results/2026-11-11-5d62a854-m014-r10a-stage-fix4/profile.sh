#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-5d62a854-m014-r10a-stage-fix4/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-5d62a854-m014-r10a-stage-fix4/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/d45496400db21773da4f023bef74f74e64711f4b-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-11-5d62a854-m014-r10a-stage-fix4/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/5d62a854833c273e583a19afbaf21028535bf64d-default/release/benitoite "$COMMAND" "$INPUT"
fi
