#!/bin/bash
# surfaceCheck の包み（照会の取り出し用）: 三文書と周回 0 の出力を写し、応答器へ進ませないため 97 で終える
KEEP=${KEEP:?}; mkdir -p "$KEEP"
for f in corpus.json builtins.json stdlib.json; do [ -f "$f" ] && cp "$f" "$KEEP/$f"; done
s=$(date +%s.%N)
"$REAL_SURFACE" "$@"; c=$?
echo "lean exit=$c seconds=$(echo "$(date +%s.%N) - $s" | bc)" >> "$KEEP/lean.log"
for f in report-*.json; do [ -f "$f" ] && cp "$f" "$KEEP/"; done
for d in queries-*; do [ -e "$d" ] && cp -r "$d" "$KEEP/"; done
exit 97
