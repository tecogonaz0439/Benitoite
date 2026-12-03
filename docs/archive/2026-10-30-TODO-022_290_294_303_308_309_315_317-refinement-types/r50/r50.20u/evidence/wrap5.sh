#!/bin/bash
# surfaceCheck の包み（周回の時間の記録用）: 子の PID と始めと終わりの時刻を残す。
# formal-check が包みを止めたときに子が残らないよう、呼ぶ側が PID の記録で子を止める。
KEEP=${KEEP:?}; mkdir -p "$KEEP"
s=$(date +%s.%N)
"$REAL_SURFACE" "$@" &
child=$!
echo "$child" >> "$KEEP/children"
wait "$child"; c=$?
echo "round exit=$c seconds=$(echo "$(date +%s.%N) - $s" | bc)" >> "$KEEP/rounds"
exit $c
