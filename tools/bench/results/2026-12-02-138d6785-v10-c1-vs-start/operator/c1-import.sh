#!/usr/bin/env bash
# 新しい差分 bundle の参照と木を確認し、用途ごとの清浄な作業木を用意する。
set -euo pipefail
base="$HOME/src/benitoite-m014"
repo="$base/repo"
candidate=${1:?新候補の完全ID}
tree=${2:?新候補の木のID}
role=${3:?change/release/farm/short}
packet="$base/v10-c1-ops/$candidate.bundle"
case "$role" in change|release|farm|short) ;; *) exit 2;; esac
original=5beeec48237a76ea28af6f566c295c8745fdfbb5
test "$candidate" != "$original"
df -h "$base"
git -C "$repo" bundle verify "$packet"
test "$(git -C "$repo" bundle list-heads "$packet" refs/heads/m014/v10)" = "$candidate refs/heads/m014/v10"
git -C "$repo" fetch -q "$packet" refs/heads/m014/v10
test "$(git -C "$repo" rev-parse FETCH_HEAD)" = "$candidate"
test "$(git -C "$repo" rev-parse "$candidate^{tree}")" = "$tree"
git -C "$repo" merge-base --is-ancestor "$original" "$candidate"
dest="$base/v10-c1-$role"
if test "$role" = farm; then
    dest="$base/v10-c1-formal"
fi
if test "$role" = change; then
    # 旧版で赤になったテストを確認した後に、この専用木だけを新候補へ進める。
    test -f "$base/v10-c1-ops/red-checked"
    test -z "$(git -C "$dest" status --porcelain --untracked-files=all)"
    test "$(git -C "$dest" rev-parse HEAD)" = "$original"
    git -C "$dest" checkout -q --detach "$candidate"
elif ! test -e "$dest"; then
    git -C "$repo" worktree add -q --detach "$dest" "$candidate"
fi
test -z "$(git -C "$dest" status --porcelain --untracked-files=all)"
test "$(git -C "$dest" rev-parse HEAD)" = "$candidate"
test "$(git -C "$dest" rev-parse 'HEAD^{tree}')" = "$tree"
git -C "$dest" rev-parse HEAD 'HEAD^{tree}'
