# 基準間の差分と比較の部分

旧 HEAD は [引用票](citation.md) の四組目の一回目、途中は R60 を取り込んだ `ba8fc20f72f58e14f7876b64d41ab3541223a496`、現在は R70 を取り込んだ同票の基準である。道具の枝は R60 の途中で取り込まれたので、旧 HEAD を R60 開始版と同一視しない。次表は三つの二点間の純差分を重ならない分類で数えたもので、途中で戻した変更や実行時の入力件数を表さない。

| 差分の分類 | 旧→R60 | R60→R70 | 旧→R70 | 照合先（引用票の番号） |
|---|---:|---:|---:|---|
| 設定・道具の固定 | 0 | 0 | 0 | 最終構成 |
| 型検査・設定・実 CLI・実行 | 122 | 66 | 156 | 01〜12、F4 |
| desugar の共通入口と交換器 | 26 | 5 | 26 | 01・02・04〜12、F4 |
| coverage の書き出し | 1 | 1 | 1 | 03・04・07 |
| golden 入力と期待 | 391 | 8 | 395 | 01・04〜12、F4 |
| そのほか Cargo の同梱物と検査 | 26 | 18 | 34 | 独立検査・work・short |
| Lean の独立入力と台本 | 14 | 0 | 14 | 05〜12 |
| Lean の実入口、reader、核と形式化 | 61 | 0 | 61 | 全比較と合成レビュー |
| 検査・比較・集約台本 | 2 | 0 | 2 | 全比較と再読 |
| その他の開発道具 | 155 | 212 | 366 | 主に D10/V10、個別読者を照合 |
| この改造の計画・結果・レビュー | 172 | 115 | 285 | 期待・証拠の読者だけ |
| 設計書・利用者文書・その他 | 12 | 1 | 13 | 実行例等だけ |
| 計 | 982 | 426 | 1353 | — |

旧→R70 は `git log --format=%H <旧>..<R70>` で 254 コミット（非マージ 187）。`git diff --stat <旧> <R70>` の末尾も 1353 ファイルで一致した。以下の表の道具・直接入力だけの一覧を [差分 TSV](changed-files.tsv) に置く。全件の目録は同じ二点間の `git diff --name-status --no-renames` で再現できる。

| 取り込みで変わった関係 | 関係するコミット・ファイルと読者 |
|---|---|
| 01・02・04・05・06・07・12 | R60.F1 `1aee528fa`、F1b `6db96542b` の `atom_order.rs`・`exchange.rs` と Lean `Refinement.Atom.code`、束縛付きの範囲を型引数代入前に具体化。R60.18 `a6224b9f2`、D-fix `790c846bf` の閉じた範囲群。R70.11 `a9e2df5dc` の `desugar_export.rs` と `named.rs` の入口切替。標準ソース `Trait.bnt` の位置は書き出しで確認する |
| 03・04・07・08〜11 | R70.06 `b2dac253b`、.10 `e1cc07795`、.11 `a9e2df5dc` の `pipeline/interval_inventory.rs`、`coverage_export.rs`、`desugar_export/{at_entry,interval}.rs` の入口。R60.D-fix の宣言の範囲文脈。R60.11a/b `26b59ef19`／`ca40388f3` の E0519 を `data.scope` へ移した読者 |
| 05・06・12・14 | R70.13 `e581feff6` の所有者別上限、.14 `0102178d0` と C-fix `1a3e403a0` の固定の前処理、E-fix2 `8212f61a2`／`f9fa0bef6` の前提の選言のみでの範囲試行。R70.S-fix `c1115bfa7` と S-fix2 `a70ce3c3c` の表示差は型の受理と分ける |
| 08〜11 | R70.19 `fa42d844f`、.20 `07b680bc8`、D-fix `eb87d2fba` の起点・実行上限。R60.13〜.16 の検査報告を `range-sources/report-expected.json` の読者に照合。依存や設定の上限を読まない低水準入口を対照にしない |
| 07・13、すべての指紋 | R60-L.01 `79819ee5e` のコメント、.20 `b90592a9a` の説明欄・時限の `source`、`formal_plan.py` と `formal_proof_compare.py`。四組目に既に入った tf3〜tf5 系の修正を R70 固有の差と二重計上しない。各ファイルの差は TSV を正とする |
| 05・06・12・13 の期待 | R60.21 `9be347cc0`、R60.23 と F2、R70.26 `4bca2c89c` の期待・位置・証拠。R60 の型の表示だけで VM・組込みの意味の比較へ新しい観測を足さない（R60.21 の読者照合） |

## 四組目の一回目の部分別実績

155 部分の [計測表](../r50/r50.20-acceptance/peak-rss-4a.tsv) から末尾の 4 桁の部分番号を外し、同じ段の最大値を採った。時間は部分一つの外側の秒、メモリは測れた最大 GiB（Linux scope と Darwin の計測は同一量ではない）。空欄を 0 にしない。次の版の初回試行までに使う実績であり、所要の上限ではない。

| 旧の段 | 部分 | 最大秒 | 最大 GiB | 上限 GiB（記録あり） |
|---|---:|---:|---:|---:|
| `at-entry` | 1 | 31.80 | 0.43 | 10.00 |
| `at-runtime` | 1 | 1.30 | 0.30 | 10.00 |
| `batch-profile-b3` | 1 | 12.10 | 0.35 | 10.00 |
| `batch-profile-blocks` | 1 | 4.30 | 0.31 | 10.00 |
| `batch-profile-g2` | 1 | 5.20 | 0.32 | 10.00 |
| `batch-profile-g3` | 1 | 6.00 | 0.36 | 10.00 |
| `batch-profile-k3` | 1 | 9.10 | 0.35 | 10.00 |
| `batch-profile-k4` | 1 | 4.70 | 0.32 | 10.00 |
| `batch-profile-m1` | 1 | 5.50 | 0.32 | 10.00 |
| `batch-profile-t3` | 1 | 34.80 | 0.32 | 10.00 |
| `batch2-independent` | 1 | 34.50 | 0.32 | 10.00 |
| `batch3-independent` | 1 | 52.70 | 0.32 | 10.00 |
| `batch4-independent` | 1 | 95.80 | 0.32 | 10.00 |
| `batch5` | 1 | 91.60 | 0.31 | 10.00 |
| `budget-whole-inner` | 1 | 46.90 | 0.58 | 8.00 |
| `certificate-scan` | 1 | 21.50 | 0.32 | 10.00 |
| `certificate-scan-axioms` | 1 | 3.80 | 未取得 | 未取得 |
| `check-axioms` | 1 | 0.30 | 未取得 | 未取得 |
| `coverage-total` | 1 | 5.20 | 0.40 | 8.00 |
| `coverage-view-total` | 1 | 5.90 | 0.41 | 8.00 |
| `entry-acceptance` | 1 | 21.60 | 0.37 | 10.00 |
| `extensible-independent` | 1 | 139.20 | 0.31 | 10.00 |
| `formal-check-test` | 1 | 5.10 | 未取得 | 未取得 |
| `interval` | 1 | 336.90 | 1.06 | 10.00 |
| `interval-collect` | 1 | 63.30 | 0.13 | 10.00 |
| `interval-manifest` | 1 | 185.70 | 5.82 | 10.00 |
| `build-builtinCheck` | 3 | 1.50 | 0.09 | 未取得 |
| `build-coverageDiff` | 3 | 1.40 | 0.08 | 未取得 |
| `build-coverageProgramDiff` | 3 | 1.50 | 0.08 | 未取得 |
| `build-desugarDiff` | 3 | 1.70 | 0.09 | 未取得 |
| `build-intervalDiff` | 3 | 1.50 | 0.08 | 未取得 |
| `build-surfaceCheck` | 3 | 1.70 | 0.09 | 未取得 |
| `build-surfaceCheckAll` | 3 | 1.60 | 0.09 | 未取得 |
| `lean-build` | 3 | 6.60 | 0.10 | 未取得 |
| `proof-rust-build` | 3 | 2.10 | 0.07 | 未取得 |
| `build-cli` | 1 | 0.80 | 未取得 | 未取得 |
| `named-accessor-range` | 1 | 5.10 | 0.32 | 10.00 |
| `named-final` | 1 | 625.80 | 0.94 | 10.00 |
| `named-independent` | 1 | 101.60 | 0.31 | 10.00 |
| `named-input-checked-index-replay` | 1 | 11.20 | 0.45 | 10.00 |
| `named-input-extensible-package` | 1 | 81.40 | 0.38 | 10.00 |
| `named-input-generated-record-property` | 1 | 12.50 | 0.57 | 10.00 |
| `named-input-independent-program` | 1 | 3.80 | 0.31 | 10.00 |
| `named-input-named-annotation-only` | 1 | 3.80 | 0.31 | 10.00 |
| `named-input-named-calls` | 1 | 3.80 | 0.31 | 10.00 |
| `named-input-named-declarations` | 1 | 3.90 | 0.31 | 10.00 |
| `named-input-named-positional-holes` | 1 | 3.80 | 0.31 | 10.00 |
| `named-input-named-static-calls` | 1 | 3.80 | 0.31 | 10.00 |
| `named-input-named-types` | 1 | 4.30 | 0.31 | 10.00 |
| `p1-scope` | 1 | 19.70 | 未取得 | 未取得 |
| `program-builtins` | 1 | 373.10 | 4.70 | 8.00 |
| `program-coverage` | 1 | 56.40 | 0.24 | 8.00 |
| `program-desugar` | 1 | 355.40 | 7.41 | 8.00 |
| `proof-recheck` | 1 | 42.90 | 0.37 | 10.00 |
| `proof-rust-clippy` | 1 | 0.60 | 未取得 | 未取得 |
| `proof-rust-test` | 1 | 1.20 | 未取得 | 未取得 |
| `range-budget` | 1 | 6.40 | 0.32 | 10.00 |
| `range-independent` | 1 | 23.40 | 0.36 | 10.00 |
| `range-known-differences` | 1 | 1.30 | 0.06 | 10.00 |
| `range-sources` | 1 | 79.60 | 0.37 | 10.00 |
| `record-projection` | 1 | 6.20 | 0.34 | 10.00 |
| `record-projection-axioms` | 1 | 1.20 | 未取得 | 未取得 |
| `refinement-axioms` | 1 | 3.10 | 未取得 | 未取得 |
| `refinement-plain` | 1 | 4.90 | 0.30 | 10.00 |
| `resource-compare` | 1 | 0.70 | 未取得 | 未取得 |
| `resource-preparation` | 1 | 5.40 | 未取得 | 未取得 |
| `result-annotations` | 1 | 18.00 | 0.32 | 10.00 |
| `standard-bundle-retry` | 1 | 0.40 | 未取得 | 未取得 |
| `standard-check-1` | 1 | 93.00 | 未取得 | 未取得 |
| `standard-check-2` | 1 | 14.60 | 未取得 | 未取得 |
| `standard-check-3` | 1 | 36.80 | 未取得 | 未取得 |
| `standard-check-4` | 1 | 64.40 | 未取得 | 未取得 |
| `standard-check-5` | 1 | 18.30 | 未取得 | 未取得 |
| `standard-check-6` | 1 | 30.80 | 未取得 | 未取得 |
| `standard-check-7` | 1 | 12.10 | 未取得 | 未取得 |
| `standard-check-8` | 1 | 18.90 | 未取得 | 未取得 |
| `standard-list-contrast-3` | 1 | 10.70 | 未取得 | 未取得 |
| `standard-preparation` | 1 | 15.90 | 未取得 | 未取得 |
| `standard-refinement-contrast-4` | 1 | 32.10 | 未取得 | 未取得 |
| `surface-all` | 56 | 907.40 | 0.91 | 8.00 |
| `try-independent` | 1 | 120.50 | 0.31 | 10.00 |
| `width-independent` | 1 | 42.30 | 0.37 | 10.00 |

## 比較の責任ごとの直接差分

次は各責任が直接読む代表のファイルとディレクトリで絞った純差分である。共有ファイルは複数の行へ現れる。直接差分が 0 でも入口・設定・依存や共通の実行ファイルが変われば古くなる。数は段や入力の件数ではない。上流の影響を除くために使わない。

| 引用票の番号 | 旧→R60 | R60→R70 | 旧→R70 | 照合したパス（リポジトリ相対） |
|---|---:|---:|---:|---|
| 01 | 3 | 1 | 3 | `formal/DesugarDiff/`, `crates/benitoite/tests/desugar_export/atom_order.rs`, `crates/benitoite/tests/desugar_export/exchange.rs`, `crates/benitoite/tests/desugar_export.rs` |
| 02 | 2 | 1 | 2 | `formal/BuiltinCheck/`, `crates/benitoite/tests/desugar_export/builtins.rs`, `crates/benitoite/tests/desugar_export/named.rs`, `formal/Benitoite/Exchange/StandardCatalog.lean` |
| 03 | 1 | 1 | 1 | `formal/CoverageDiff/`, `crates/benitoite/tests/coverage_export.rs` |
| 04 | 2 | 2 | 2 | `formal/CoverageProgramDiff/`, `crates/benitoite/tests/desugar_export.rs`, `crates/benitoite/tests/coverage_export.rs` |
| 05 | 8 | 1 | 9 | `formal/SurfaceCheck/Main.lean`, `formal/Benitoite/Exchange/`, `crates/benitoite/src/cli/formal_check.rs`, `crates/benitoite/src/cli/formal_check/`, `crates/benitoite/tests/desugar_export/exchange.rs` |
| 06 | 8 | 0 | 8 | `formal/SurfaceCheck/Batch.lean`, `formal/Benitoite/Exchange/`, `crates/benitoite/tests/desugar_export/proof_queries.rs` |
| 07 | 16 | 0 | 16 | `formal/tests/`, `crates/benitoite/tests/desugar_export/batch5.rs`, `crates/benitoite/tests/desugar_export/check_batch3.py` |
| 08 | 2 | 1 | 2 | `crates/benitoite/tests/desugar_export/interval.rs`, `crates/benitoite/tests/desugar_export/interval/source.rs`, `formal/IntervalDiff/` |
| 09 | 1 | 0 | 1 | `scripts/check/formal_interval.py`, `scripts/check/interval_artifacts.py`, `crates/benitoite/tests/desugar_export/interval/manifest.rs`, `crates/benitoite/tests/desugar_export/interval/check-manifest.py` |
| 10 | 7 | 1 | 7 | `crates/benitoite/tests/desugar_export/range_sources.rs`, `crates/benitoite/tests/desugar_export/range_budget.rs`, `crates/benitoite/tests/desugar_export/interval/`, `formal/tests/test_range_sources.py` |
| 11 | 4 | 4 | 7 | `crates/benitoite/tests/desugar_export/interval/vm.rs`, `crates/benitoite/src/cli/preflight.rs`, `crates/benitoite/src/pipeline/interval_inventory.rs`, `crates/benitoite/src/runtime/` |
| 12 | 1 | 0 | 1 | `crates/benitoite/tests/desugar_export/check_named.py`, `formal/tests/p1_scope.py`, `crates/benitoite/tests/desugar_export/exchange-manifest.json`, `crates/benitoite/tests/desugar_export/routing-manifest.json` |
| 13 | 2 | 0 | 2 | `scripts/check-formal.sh`, `scripts/check/formal_plan.py`, `scripts/check/formal_proof_compare.py` |
| 14 | 52 | 21 | 57 | `crates/benitoite/src/typeck/`, `crates/benitoite/src/proof/`, `crates/benitoite/src/pipeline.rs`, `crates/benitoite/src/cli/formal_check.rs` |

### Corpus 19 の直接の参照

版の変更で見直す最初の候補は、`V19.readCorpus` 又は同じ行に corpus と 19 を書く Lean のファイル 10、`"version":19` 又は `"corpus":19` の JSON 形を持つ Rust・Python・JSON・Lean のファイル 16 である。二集合は重なり、網羅を意味しない。名前空間 `V19` は stdlib 等も共有するため、すべての参照を機械的に版 20 としない。L.01/.03 では既定 import と六入口の起動を実際に辿って追加・除外の理由を記録する。

K10.07 で非 Top 一箇所の負例を検出できなければ、固定期待の照合を追加する。影響段は 07 と 12 を確認対象とし、`_check_gate` や集約の判定も変える場合は 13 を含める。実際に再実行する段は変更後の読者を辿って .07 の結果に記す。
