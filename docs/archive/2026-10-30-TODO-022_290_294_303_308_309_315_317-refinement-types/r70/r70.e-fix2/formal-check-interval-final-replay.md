# 最終版の formal-check の再採取

この手順は、R70.S-fix の最終版の `disequality-10` を既定の 100,000 steps で比較し、`formal-check-interval-final-summary.json` を作るためのものである。[絞り込み前の要約](formal-check-interval-summary.json)は書き換えない。非既定の上限の比較と本体別上限の修正は [K10 の F4](../checks.md#k10-へ渡す比較への影響)で扱う。

## 取りまとめが実行するコマンド

リポジトリの根で、受け入れ候補のソースから両実行ファイルを作る。ビルドと比較の実行時間と進み具合を見張る。ビルドが失敗したら比較へ進まない。比較が失敗した場合も終了状態と報告を残す。

```sh
(cd formal && lake build surfaceCheck)
CARGO_INCREMENTAL=0 cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange

r70_input=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24/sources/disequality-10.bnt
r70_evidence=$(mktemp -d)
r70_status=0
target/debug/benitoite formal-check "$r70_input" \
  --lean-bin formal/.lake/build/bin/surfaceCheck \
  > "$r70_evidence/report.json" 2> "$r70_evidence/stderr.txt" || r70_status=$?
printf '%s\n' "$r70_status" > "$r70_evidence/exit"

git rev-parse HEAD
rustc --version
(cd formal && lake --version)
target/debug/benitoite --version=json
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock .cargo rust-toolchain.toml crates/benitoite formal
git diff --no-ext-diff --binary HEAD -- Cargo.toml Cargo.lock .cargo rust-toolchain.toml crates/benitoite formal | shasum -a 256
git ls-files --others --exclude-standard -z -- Cargo.toml Cargo.lock .cargo rust-toolchain.toml crates/benitoite formal |
  xargs -0 sh -c 'if [ "$#" -gt 0 ]; then shasum -a 256 -- "$@"; fi' sh
shasum -a 256 "$r70_input" target/debug/benitoite formal/.lake/build/bin/surfaceCheck "$r70_evidence/report.json"
wc -c "$r70_input" target/debug/benitoite formal/.lake/build/bin/surfaceCheck "$r70_evidence/report.json"
```

## 要約に残す欄

| 項目 | 原本から残す値 |
|---|---|
| ソースと実行ファイル | Git の HEAD、未コミットのソース差分がある場合の範囲と SHA-256、未追跡の入力のパスと各ファイルの SHA-256（なければ「なし」）、比較入力のリポジトリ内パスと SHA-256、Rust と Lean の両実行ファイルのバイト数と SHA-256、ツールチェーンの版 |
| 比較の結果 | 終了状態、原本のバイト数と SHA-256、`rust.status`、`lean.status`、`lean.detail.report.result.ok` |
| 候補別の交換 | `proof.rounds[].queries` の `productionLimit` と `comparisonLimit` を別欄に残す。同じラウンドの `responseSummaries` と `path`・`index`・`candidate` で対応付け、`status` と `usedOperations` を残す。 |
| 証明書 | `lean.detail.report.proofExchange` の `stage`、`rejectedCertificates` の件数、`aboveProductionLimit` と `comparisonLimitExceeded`。 |

受理の記録には Rust・Lean とも `accepted`、終了 0、終端の `result.ok: true`、`rechecked`、証明書の拒否 0 件を求める。比較を実行できなかった場合や終端に到達しなかった場合は、理由を明記し、絞り込み前の要約から候補別の値を補わない。
