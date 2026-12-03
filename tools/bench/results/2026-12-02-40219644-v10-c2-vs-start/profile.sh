#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p $REPO/target/release-short/short/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o $REPO/target/release-short/short/profiles/before.json.gz -- $REPO/target/bench/builds/80e8127a4f7edff946529153b2002666cc35edc1-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o $REPO/target/release-short/short/profiles/after.json.gz -- $REPO/target/bench/builds/402196448c447c2a952fa4c4cf8ba919f45cec18-default/release/benitoite "$COMMAND" "$INPUT"
fi
