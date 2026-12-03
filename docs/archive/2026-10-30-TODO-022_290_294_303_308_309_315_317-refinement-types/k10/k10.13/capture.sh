#!/bin/sh
set -eu
# Rust が渡した原本を別に残し、実 reader への引数は変えない。
if test -f "$CAPTURE/corpus.json"; then
    cmp "$1" "$CAPTURE/corpus.json"
    cmp "$2" "$CAPTURE/builtins.json"
    cmp "$3" "$CAPTURE/stdlib.json"
else
    cp "$1" "$2" "$3" "$CAPTURE"
fi
if test -z "${SURFACE_CHECK:-}"; then
    printf '%s\n' 'Rust の書き出しだけを採取した。' >&2
    exit 2
fi
status=0
"$SURFACE_CHECK" "$@" || status=$?
if test -f "$6"; then
    cp "$6" "$CAPTURE/"
fi
round=${6#report-}
round=${round%.json}
for artifact in "queries-$round" "certificates-$round" "answers-$round.json"; do
    if test -e "$artifact"; then
        cp -R "$artifact" "$CAPTURE/"
    fi
done
if test -f answers.json; then
    cp answers.json "$CAPTURE/answer-index-$round.json"
fi
exit "$status"
