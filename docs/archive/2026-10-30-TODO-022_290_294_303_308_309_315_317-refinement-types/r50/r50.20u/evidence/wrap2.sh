#!/bin/bash
# surfaceCheck の包み: 三文書を写し、起動と終了を記録し、報告と照会も写す
KEEP=${KEEP:?}; mkdir -p "$KEEP"
for f in corpus.json builtins.json stdlib.json; do [ -f "$f" ] && [ ! -f "$KEEP/$f" ] && cp "$f" "$KEEP/$f"; done
echo "start $(date +%T.%N) $*" >> "$KEEP/lean.log"
"$REAL_SURFACE" "$@"; c=$?
echo "end $(date +%T.%N) exit=$c" >> "$KEEP/lean.log"
for f in report-*.json; do [ -f "$f" ] && cp "$f" "$KEEP/"; done
for d in queries-* certificates-*; do [ -e "$d" ] && cp -r "$d" "$KEEP/"; done
exit $c
