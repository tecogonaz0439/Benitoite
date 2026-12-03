#!/bin/bash
# surfaceCheck の包み: 交換の三文書を KEEP へ写してから本物を起動する
KEEP=${KEEP:?}
mkdir -p "$KEEP"
for f in corpus.json builtins.json stdlib.json; do [ -f "$f" ] && [ ! -f "$KEEP/$f" ] && cp "$f" "$KEEP/$f"; done
exec "$REAL_SURFACE" "$@"
