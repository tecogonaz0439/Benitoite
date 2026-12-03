#!/usr/bin/env bash
# 同じ機械の全役割で一つの確認済み bundle を使い、役割別の清浄な作業木を保つ。
set -euo pipefail
candidate=${1:?候補の完全ID}
tree=${2:?候補の木}
role=${3:?change/formal/release/short}
[[ "$candidate" =~ ^[a-f0-9]{40}$ && "$tree" =~ ^[a-f0-9]{40}$ ]]
case "$role" in change|formal|release|short) ;; *) exit 2 ;; esac
base="$HOME/src/benitoite-m014"
ops="$base/v10-c2-ops"
store="$base/repo"
packet="$ops/$candidate.bundle"
dest="$base/v10-c2-$role"
export GIT_OPTIONAL_LOCKS=0
df -h "$base"
if command -v sha256sum >/dev/null; then
    (cd "$ops" && sha256sum -c "$candidate.bundle.sha256")
else
    (cd "$ops" && shasum -a 256 -c "$candidate.bundle.sha256")
fi
git -C "$store" bundle verify "$packet"
test "$(git -C "$store" bundle list-heads "$packet")" = "$candidate refs/heads/m014/v10"
if ! git -C "$store" cat-file -e "$candidate^{commit}" 2>/dev/null; then
    git -C "$store" fetch -q --no-tags "$packet" refs/heads/m014/v10
fi
test "$(git -C "$store" rev-parse "$candidate^{tree}")" = "$tree"
git -C "$store" merge-base --is-ancestor 138d6785cb6e70880d55d47187ee5e94b04678a1 "$candidate"
if ! test -e "$dest"; then
    git -C "$store" worktree add --quiet --detach "$dest" "$candidate"
fi
test -z "$(git -C "$dest" status --porcelain --untracked-files=all)"
test "$(git -C "$dest" rev-parse HEAD)" = "$candidate"
test "$(git -C "$dest" rev-parse 'HEAD^{tree}')" = "$tree"
git -C "$dest" rev-parse HEAD 'HEAD^{tree}'
