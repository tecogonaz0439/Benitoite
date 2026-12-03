#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite-perf-fix/tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-perf-fix/tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite-perf-fix/target/bench/builds/00afbf01e334c946b10ac6c6810338078ff770fc-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite-perf-fix/tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite-perf-fix/target/bench/builds/b74e0dc6918890b5867955f1cd7a459a6451b916-default/release/benitoite "$COMMAND" "$INPUT"
fi
