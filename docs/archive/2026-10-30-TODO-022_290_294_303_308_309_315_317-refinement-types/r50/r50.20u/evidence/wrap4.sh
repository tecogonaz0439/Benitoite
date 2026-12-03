#!/bin/bash
# surfaceCheck の包み（周回の再現用）: 起動のたびに作業の置き場を写し、引数を残して本物へ替わる
KEEP=${KEEP:?}; d=$KEEP/inv-$(date +%s%N); mkdir -p "$d"
cp -r ./* "$d/" 2>/dev/null
printf '%s\n' "$@" > "$d/args"
exec "$REAL_SURFACE" "$@"
