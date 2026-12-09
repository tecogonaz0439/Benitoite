#!/bin/sh
# Separate from timings; choose INPUT and STATE, then run profile_summary.py.
set -eu
: "${INPUT:?absolute input path required}"
: "${STATE:=after}"
mkdir -p /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-01cc2a1d-comparison/profiles
: "${COMMAND:=check}"
if [ "$STATE" = before ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-01cc2a1d-comparison/profiles/before.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/303cb67485ed78eeb37a66d66db215fc54962e8e-default/release/benitoite "$COMMAND" "$INPUT"
fi
if [ "$STATE" = after ]; then
 BENITOITE_DEV_IO_MODE=direct samply record --save-only --unstable-presymbolicate -o /Users/tecogonaz/src/Benitoite/tools/bench/results/2026-11-17-01cc2a1d-comparison/profiles/after.json.gz -- /Users/tecogonaz/src/Benitoite/target/bench/builds/01cc2a1d60996e964095cf05ad9a3deb08217f7a-default/release/benitoite "$COMMAND" "$INPUT"
fi
