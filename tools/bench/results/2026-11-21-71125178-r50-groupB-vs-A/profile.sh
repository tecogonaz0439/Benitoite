#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-21-71125178-r50-groupB-vs-A/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-21-71125178-r50-groupB-vs-A/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/561e7da2de02e51953c7762392b5edadd6fcefee-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-21-71125178-r50-groupB-vs-A/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/71125178276ef134fe297b2d227c401a4e42368e-default/release/benitoite "$COMMAND" "$INPUT"
fi
