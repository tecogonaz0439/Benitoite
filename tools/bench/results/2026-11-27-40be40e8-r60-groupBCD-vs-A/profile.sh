#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-27-40be40e8-r60-groupBCD-vs-A/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-27-40be40e8-r60-groupBCD-vs-A/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/826a10bf1ce4635d7794a642d0ce0fea6268f59c-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-27-40be40e8-r60-groupBCD-vs-A/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/40be40e89e4970b3b94ae0239c0996a5a2cb3356-default/release/benitoite "$COMMAND" "$INPUT"
fi
