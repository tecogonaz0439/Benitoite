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
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o $REPO/target/release-short/short/profiles/after.json.gz -- $REPO/target/bench/builds/138d6785cb6e70880d55d47187ee5e94b04678a1-default/release/benitoite "$COMMAND" "$INPUT"
fi
