#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p <repo>/target/release-short/quick/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o <repo>/target/release-short/quick/profiles/before.json.gz -- <repo>/target/bench/builds/80e8127a4f7edff946529153b2002666cc35edc1-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o <repo>/target/release-short/quick/profiles/after.json.gz -- <repo>/target/bench/builds/5beeec48237a76ea28af6f566c295c8745fdfbb5-default/release/benitoite "$COMMAND" "$INPUT"
fi
