#!/bin/bash
# 新旧の `benitoite check` を、リポジトリの追跡下の全 `.bnt` に掛ける。
# ファイルごとに「終了状態・標準出力と標準エラーの SHA-256・パス」を一行で出し、
# 新旧の出力を diff で比べる。使い方: sweep.sh <benitoite> <出力> [リポジトリの根]
set -u
bin="$1"
out="$2"
root="${3:-$(git rev-parse --show-toplevel)}"
: > "$out"
cd "$root" || exit 1
git ls-files '*.bnt' | while IFS= read -r f; do
  tmp=$(mktemp)
  "$bin" check "$f" >"$tmp" 2>&1
  code=$?
  hash=$(shasum -a 256 "$tmp" | awk '{print $1}')
  printf '%s\t%s\t%s\n' "$code" "$hash" "$f" >> "$out"
  rm -f "$tmp"
done
wc -l "$out"
