#!/usr/bin/env bash
set -euo pipefail
base="${CLI_OPERATION_ROOT:?}"
kit="$base/v10-release-ops/cli-kit"
reader="$base/v10-release-ops/cli-reader-v1"
input="$base/v10rel-out/fixed-cli"
out="$input/reread-v1"
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 GIT_OPTIONAL_LOCKS=0
old=f53102f76a164d98d9086eafa5f05da5143eda5f6519586e1877c578bf995b3d
new=cbb0a9fdb2fe1f59ae99f8a61a537dd4a04fb7ad12ba2f1ee93804944c1f8751
cd "$base/v10-release-ops/cli-reread-files"
echo "$new  original_compare.py" | sha256sum -c
cd "$kit"
echo "$old  original_compare.py" | sha256sum -c
test ! -e "$out"
test ! -e "$reader"
mkdir "$out"
cp -a "$kit" "$reader"
cp "$base/v10-release-ops/cli-reread-files/original_compare.py" "$reader/original_compare.py"
cd "$input"
fingerprint() {
    sha256sum expected.json capture/rows.json capture/observations.jsonl
}
fingerprint > "$out/before.sha256"
rc=0
echo "start $(date -Is)" > "$out/status"
python3 -B "$reader/compare.py" compare --expected "$input/expected.json" \
    --ledger "$reader/sha256.tsv" --observations "$input/capture/observations.jsonl" \
    --capture-rows "$input/capture/rows.json" --output "$out/report.json" > "$out/compare.log" 2>&1 || rc=$?
echo "compare $rc $(date -Is)" >> "$out/status"
test "$rc" -le 1
test -s "$out/report.json"
fingerprint > "$out/before-and-after.sha256"
cmp "$out/before.sha256" "$out/before-and-after.sha256"
sha256sum "$reader/original_compare.py" "$kit/original_compare.py" >> "$out/before-and-after.sha256"
echo "done $(date -Is)" >> "$out/status"
