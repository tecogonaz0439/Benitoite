#!/bin/bash
# Lean の証明、脱糖・宣言表・網羅性の差分検査と型検査済みの全定義の検査。
# 出力は target/{desugar,coverage,interval}-diff/ に保持する。macOS /bin/bash 3.2 で動く。
# 引数なしは BENITOITE_FORMAL_PLAN の計画（既定は scripts/check/formal-execution-plan.json）を実行する。
# 形式化の内側では、処理系より先に定義・証明・01-12 の写しをそろえ、sorry のない既定の
# lake build と定義・言明・仮定のレビューを完了する。本スクリプトの全比較は、Rust と Lean の
# 接続を閉じる区切りと最終の関係状態に割り当て、同じ状態への成功は引用できる。
# check.sh の formal_build は既定のビルドだけで、全比較の代わりにはならない。
# 検査時期と引用は設計書 07-03「Implementation conventions and static checks」、先行条件は 07-04 に従う。
# このファイルの変更は formal に分類する。説明だけなら計画で --only 等を名指しする。
set -euo pipefail
repo_root="$(cd -- "$(dirname -- "$BASH_SOURCE")/.." && pwd)"
cd "$repo_root"
exec python3 -B scripts/check/formal_plan.py "$@"
