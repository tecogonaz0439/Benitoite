#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH" GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0
unset BENITOITE_BUILD_COMMIT BENITOITE_BUILD_DIRTY PYTHONOPTIMIZE CARGO_BUILD_TARGET RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
base="$HOME/src/benitoite-m014"
repo="$base/v10rel"
out="$base/v10rel-out"
kit="$base/v10-release-ops/dist-kit"
cd "$repo"
head_id=5beeec48237a76ea28af6f566c295c8745fdfbb5
test "$(git rev-parse HEAD)" = "$head_id"
test -z "$(git status --porcelain --untracked-files=all)"
grep -qx built "$out/status"
grep -qx 'completed 10 release-stack tests' "$out/release_stack.log"
grep -qx 'selected checks passed' "$out/release_stack.log"
sha256sum -c "$out/binary.sha256"
mkdir "$out/candidate-bin"
cp -p "$repo/target/release/benitoite" "$out/candidate-bin/benitoite"
test "$(sha256sum "$out/candidate-bin/benitoite" | cut -d' ' -f1)" = "$(cut -d' ' -f1 "$out/binary.sha256")"
echo "distribution start $(date -Is)" > "$out/distribution.status"
start=$(date +%s)
trap 'rc=$?; echo "distribution $rc $(( $(date +%s) - start ))" >> "$out/distribution.status"' EXIT
python3 -B "$kit/verify_distribution.py" --repo "$repo" --binary "$out/candidate-bin/benitoite" \
    --inventory "$kit/skill-inventory.json" --out "$out/distribution" --candidate "$head_id" \
    --target x86_64-unknown-linux-gnu --build-record "$out/build.log" --install-target-dir "$repo/target"
test -z "$(git status --porcelain --untracked-files=all)"
