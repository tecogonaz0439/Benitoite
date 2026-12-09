#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-10-d4549640-m014-r10a-cdef/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-10-d4549640-m014-r10a-cdef/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/80e8127a4f7edff946529153b2002666cc35edc1-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-10-d4549640-m014-r10a-cdef/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/d45496400db21773da4f023bef74f74e64711f4b-default/release/benitoite "$COMMAND" "$INPUT"
fi
