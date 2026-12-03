# 独立期待の差分台帳

照合基準は `5acdc3649e4765c6a3fdd8a1fd9782a091bedf61` である。表の入力 70 件は `group="golden"`。初稿の作成は実装担当、訂正の承認の判断者は群 E のレビュー（RV-R50.E）と取りまとめである。全比較の `expected-diff.json` への反映は R50.20 が受け持つ。 [承認の根拠](../../reviews/RV-R50.E.md#3-manifest-の変更の承認r5018a)

## C14 の承認

| 対象 | 承認の範囲 | 判断者 |
|---|---|---|
| golden の追加 40 件 | 固定診断 20、受理と比較件数 10、整形用断片 10（下記の訂正 4 件を含む） | 群 E のレビュー（RV-R50.E）と取りまとめ |
| 旧外部の除外 30 件 | 一括除外の解除と個別の比較件数 | 群 E のレビュー（RV-R50.E）と取りまとめ |
| 交換の版 | corpus 19、表 10、独立の網羅性 8、プログラムの網羅性 9、manifest 1 | 群 E のレビュー（RV-R50.E）と取りまとめ |

[RV-R50.E の承認](../../reviews/RV-R50.E.md#3-manifest-の変更の承認r5018a)

## 交換の版

| 差分名 | 旧版と新版 | 理由・証拠 | 元の決定・照合 |
|---|---|---|---|
| corpus の経路 | 台帳 16 → 19 | 旧台帳 1,792 行は版 16。改造開始時の書き手は 17、改訂時点の Lean 読者は 18。標準カタログを持つ読者と書き手を版 19 で接続した。 [詳細](../detail.md#33-除外と既知の差) [切替の記録](../r50.08c/results.md) | 設計者（2026-11-21） |
| 効果の所属・差し引きの交換 | 17 と 18 の差 → 19 | 版 18 は Lean 側の中間状態であり、この台帳では採用しない。C19 の発行・操作の所属、宣言範囲、ハンドラの観測は corpus 19 の規則で読む。区間の表層が採用した版 18 は独立の経路である。 [C19](../signatures.md#c19-効果の所属範囲と差し引き) [区間](../r50.13/results.md) | 設計者（2026-11-21）、区間は取りまとめ |
| 組込み表・標準参照表 | 10 | corpus 19 の標準表識別子で二表を照合する。 [版と読者](../signatures.md#c18-バージョンと読者) | 設計者（2026-11-21） |
| 独立の網羅性 | 8 | 通常と view の固定例、および seed で生成する網羅性入力を読む。 [版追随](../../reviews/RV-R50-L.13-check.md) | 設計者 |
| プログラムの網羅性 | 8 → 9 | 照合・束縛の行に範囲変数の宣言と位置が必要である。`namedVersions.coverage` は旧読者のプログラム用の欄である。 [設計者の決定](../../README.md#進め方) [版追随](../../reviews/RV-R50-L.13-check.md) | 設計者（2026-11-24） |
| 集約用 manifest の形式 | 1 | `exchange-manifest.json` 自身の形式の版。 | 実装担当が照合 |

## 入力の増減と旧除外

両 manifest の旧 1,792 キーはすべて現存する。候補は golden 832 件と `generate_formal` の seed 0〜999 からなる 1,832 キーである。golden の発見は `testdata` の `.bnt` と `.mode` を持つディレクトリを対象とし、`.files` と `.formatted` の下を独立した入力に数えない。seed の設定と探索規則を [書き手](../../../../../crates/benitoite/tests/desugar_export.rs) と [既存の読者](../../../../../crates/benitoite/tests/desugar_export/check_named.py) で照合した。

B6 の二回目の基準 `9842ebe01` で旧 manifest から漏れた 34 件は下表の「B6」である。34 件の元ファイル・モード・既存の診断／退出の資料は基準から変更 0、廃止 0。残り 6 件が B6 の後の追加である。 [B6 の不足記録](../../r10b/lean/B6-full-comparison-run2.md#経路の表の照合)

`本体/取得/照合/束縛` はそれぞれ比較用の利用者本体、レコードの生成取得関数、明示の `match`、変数名・ワイルドカード以外を左辺に置く束縛の期待件数である。外部関数の宣言は外部表に、data の生成判定は判定関数の表に載る。実行時に外部結果の篩で失敗する二例も静的検査を通る。追加の各行は旧二表に存在しなかった。

| 入力と根拠 | 発見時期 | 理由 | 新しい期待 | 初稿の作成者 |
|---|---|---|---|---|
| [testdata/eval/range-selection-waits.bnt](../../../../../crates/benitoite/testdata/eval/range-selection-waits.bnt) [モード](../../../../../crates/benitoite/testdata/eval/range-selection-waits.mode) | B6 `003e8a596` | ソースの定義・照合・束縛 | 2/0/1/0 | 実装担当 |
| [testdata/eval/tester-outside-refinement.bnt](../../../../../crates/benitoite/testdata/eval/tester-outside-refinement.bnt) [モード](../../../../../crates/benitoite/testdata/eval/tester-outside-refinement.mode) | B6 `314247f1c` | ソースの定義・照合・束縛 | 2/0/0/0 | 実装担当 |
| [testdata/external/refinement-field-failure](../../../../../crates/benitoite/testdata/external/refinement-field-failure/main.bnt) [モード](../../../../../crates/benitoite/testdata/external/refinement-field-failure.mode) | B6 後 `40bd98a2e` | 外部結果の実行時診断。静的には受理 | 1/2/0/0 | 実装担当 |
| [testdata/external/refinement-ok](../../../../../crates/benitoite/testdata/external/refinement-ok/main.bnt) [モード](../../../../../crates/benitoite/testdata/external/refinement-ok.mode) | B6 後 `40bd98a2e` | ソースの定義・照合・束縛 | 1/0/0/0 | 実装担当 |
| [testdata/external/refinement-outer-failure](../../../../../crates/benitoite/testdata/external/refinement-outer-failure/main.bnt) [モード](../../../../../crates/benitoite/testdata/external/refinement-outer-failure.mode) | B6 後 `40bd98a2e` | 外部結果の実行時診断。静的には受理 | 1/0/0/0 | 実装担当 |
| [testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.diag.json) | B6 `4f3a8f3c6` | 固定の静的診断 | E0346 | 実装担当 |
| [testdata/names/refinement-annotation-invisible-name.bnt](../../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.diag.json) | B6 `7a59cec53` | 固定の静的診断 | E0301 | 実装担当 |
| [testdata/names/refinement-det-l06-later-parameter.bnt](../../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.diag.json) | B6 `da986a526` | 固定の静的診断 | E0342 | 実装担当 |
| [testdata/names/refinement-r1-binder-reuses-parameter.bnt](../../../../../crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.diag.json) | B6 `da986a526` | 固定の静的診断 | E0341 | 実装担当 |
| [testdata/names/refinement-r10-later-field-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-r10-later-field-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-r10-later-field-rejected.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-r10-later-field-rejected.diag.json) | B6 `91cf821c2` | 固定の静的診断 | E0343 | 実装担当 |
| [testdata/names/refinement-r5-range-parameter-on-data-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.diag.json) | B6 `4a70a1917` | 固定の静的診断 | E0345 | 実装担当 |
| [testdata/names/refinement-r9a-tester-name-collision.bnt](../../../../../crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.bnt) [モード](../../../../../crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.mode) [診断](../../../../../crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.diag.json) | B6 `60a254fc5` | 固定の静的診断 | E0306 | 実装担当 |
| [testdata/patterns/refined_initial_domain_run.bnt](../../../../../crates/benitoite/testdata/patterns/refined_initial_domain_run.bnt) [モード](../../../../../crates/benitoite/testdata/patterns/refined_initial_domain_run.mode) | B6 後 `97b7a534b` | ソースの定義・照合・束縛 | 6/0/4/1 | 実装担当 |
| [testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.mode) [診断](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.diag.json) | B6 `dc3f689e4` | 固定の静的診断 | E0222 | 実装担当 |
| [testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.mode) [診断](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.diag.json) | B6 `1de3b3cdc` | 固定の静的診断 | E0202 | 実装担当 |
| [testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.mode) [診断](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.diag.json) | B6 `1de3b3cdc` | 固定の静的診断 | E0201 | 実装担当 |
| [testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.mode) [診断](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.diag.json) | B6 `1de3b3cdc` | 固定の静的診断 | E0201、E0201、E0201、E0201、E0201 | 実装担当 |
| [testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.mode) [診断](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.diag.json) | B6 `1de3b3cdc` | 固定の静的診断 | E0802、E0802、E0802 | 実装担当 |
| [testdata/syntax/refinement-syntax-s1-brace-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s10-proof-steps-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s2-binder-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s2-binder-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s2-binder-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s3-predicate-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s3-predicate-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s3-predicate-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0469、E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s4-deciders-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s4-deciders-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s4-deciders-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0469、E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s5-record-refinement-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s5-record-refinement-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s5-record-refinement-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s6-value-parameters-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s6-value-parameters-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s6-value-parameters-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s7-value-arguments-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s7-value-arguments-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s7-value-arguments-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0414 | 実装担当 |
| [testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0332、E0304、E0332、E0332 | 実装担当 |
| [testdata/syntax/refinement-syntax-s9-range-uses-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s9-range-uses-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s9-range-uses-accepted.mode) | B6 `1de3b3cdc` | 整形用断片を通常の静的検査へ渡す | E0332、E0304、E0332、E0304、E0332、E0332 | 実装担当 |
| [testdata/types/operator_result_bindings_run.bnt](../../../../../crates/benitoite/testdata/types/operator_result_bindings_run.bnt) [モード](../../../../../crates/benitoite/testdata/types/operator_result_bindings_run.mode) | B6 後 `47567af87` | ソースの定義・照合・束縛 | 14/1/1/0 | 実装担当 |
| [testdata/types/refine-context-undetermined.bnt](../../../../../crates/benitoite/testdata/types/refine-context-undetermined.bnt) [モード](../../../../../crates/benitoite/testdata/types/refine-context-undetermined.mode) [診断](../../../../../crates/benitoite/testdata/types/refine-context-undetermined.diag.json) | B6 後 `1b6b289b3` | 固定の静的診断 | E0407 | 実装担当 |
| [testdata/types/refinement-alias-type-argument-capture.bnt](../../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.diag.json) | B6 `a9de89f37` | 固定の静的診断 | E0471 | 実装担当 |
| [testdata/types/refinement-div-product-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-div-product-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-div-product-accepted.mode) | B6 `fb41b71d5` | ソースの定義・照合・束縛 | 1/0/0/0 | 実装担当 |
| [testdata/types/refinement-div-product-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.diag.json) | B6 `fb41b71d5` | 固定の静的診断 | E0469、E0469 | 実装担当 |
| [testdata/types/refinement-nested-measure-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-accepted.mode) | B6 `fb41b71d5` | ソースの定義・照合・束縛 | 1/0/0/0 | 実装担当 |
| [testdata/types/refinement-nested-measure-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.diag.json) | B6 `fb41b71d5` | 固定の静的診断 | E0470 | 実装担当 |
| [testdata/types/refinement-pending-obligation.bnt](../../../../../crates/benitoite/testdata/types/refinement-pending-obligation.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-pending-obligation.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-pending-obligation.diag.json) | B6 `485b61306` | 固定の静的診断 | E0474 | 実装担当 |
| [testdata/types/refinement-unknown-function-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-accepted.mode) | B6 `fb41b71d5` | ソースの定義・照合・束縛 | 1/0/0/0 | 実装担当 |
| [testdata/types/refinement-unknown-function-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.diag.json) | B6 `fb41b71d5` | 固定の静的診断 | E0469 | 実装担当 |
| [testdata/types/refinement-width-implicit-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-accepted.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-accepted.mode) | B6 `fb41b71d5` | ソースの定義・照合・束縛 | 1/0/0/0 | 実装担当 |
| [testdata/types/refinement-width-implicit-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.bnt) [モード](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.mode) [診断](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.diag.json) | B6 `fb41b71d5` | 固定の静的診断 | E0401 | 実装担当 |

旧一括除外の 30 件は `external function` から比較対象へ移す。外部宣言は corpus 19 の外部表が受け持つ。下表の件数は元のソースの本体、レコードの欄、照合、束縛と import を数えた結果である。実装時の既存の 30 件の局所照合は、独立に数えた定義の計 124 件を裏付ける。 [外部書き出しの記録](../r50.10/results.md#完了条件)

| 入力と根拠 | 期待の本体/取得/照合/束縛 | 初稿の作成者 |
|---|---:|---|
| [testdata/external/adapter-lifetime](../../../../../crates/benitoite/testdata/external/adapter-lifetime/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/adapter-route](../../../../../crates/benitoite/testdata/external/adapter-route/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/aliased-result](../../../../../crates/benitoite/testdata/external/aliased-result/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/bad-character](../../../../../crates/benitoite/testdata/external/bad-character/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/bad-option](../../../../../crates/benitoite/testdata/external/bad-option/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/bad-pointer](../../../../../crates/benitoite/testdata/external/bad-pointer/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/bad-utf8](../../../../../crates/benitoite/testdata/external/bad-utf8/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/interface](../../../../../crates/benitoite/testdata/external/interface/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/large-table](../../../../../crates/benitoite/testdata/external/large-table/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/memory](../../../../../crates/benitoite/testdata/external/memory/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/records](../../../../../crates/benitoite/testdata/external/records/main.bnt) | 1/2/0/0 | 実装担当 |
| [testdata/external/resource](../../../../../crates/benitoite/testdata/external/resource/main.bnt) | 2/0/1/0 | 実装担当 |
| [testdata/external/root](../../../../../crates/benitoite/testdata/external/root/main.bnt) | 3/0/0/0 | 実装担当 |
| [testdata/external/roundtrip](../../../../../crates/benitoite/testdata/external/roundtrip/main.bnt) | 1/0/1/0 | 実装担当 |
| [testdata/external/self-package](../../../../../crates/benitoite/testdata/external/self-package/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/trap](../../../../../crates/benitoite/testdata/external/trap/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-docs-declarations](../../../../../crates/benitoite/testdata/external/wit-docs-declarations/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-docs-values](../../../../../crates/benitoite/testdata/external/wit-docs-values/main.bnt) | 1/1/0/0 | 実装担当 |
| [testdata/external/wit-flags-boundaries](../../../../../crates/benitoite/testdata/external/wit-flags-boundaries/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-generic-values](../../../../../crates/benitoite/testdata/external/wit-generic-values/main.bnt) | 1/1/0/0 | 実装担当 |
| [testdata/external/wit-map-values](../../../../../crates/benitoite/testdata/external/wit-map-values/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-numbers-lists](../../../../../crates/benitoite/testdata/external/wit-numbers-lists/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-numbers-scalar](../../../../../crates/benitoite/testdata/external/wit-numbers-scalar/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-tuple-values](../../../../../crates/benitoite/testdata/external/wit-tuple-values/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/external/wit-variant-fields](../../../../../crates/benitoite/testdata/external/wit-variant-fields/main.bnt) | 1/0/0/0 | 実装担当 |
| [testdata/packages/fuzzy-check](../../../../../crates/benitoite/testdata/packages/fuzzy-check/main.bnt) | 2/0/1/0 | 実装担当 |
| [testdata/packages/fuzzy-run](../../../../../crates/benitoite/testdata/packages/fuzzy-run/main.bnt) | 2/0/3/0 | 実装担当 |
| [testdata/packages/json-wasm-same](../../../../../crates/benitoite/testdata/packages/json-wasm-same/main.bnt) | 60/6/26/8 | 実装担当 |
| [testdata/packages/wasm-hash-same](../../../../../crates/benitoite/testdata/packages/wasm-hash-same/main.bnt) | 2/0/0/0 | 実装担当 |
| [testdata/packages/wasm-regex-same](../../../../../crates/benitoite/testdata/packages/wasm-regex-same/main.bnt) | 17/3/1/0 | 実装担当 |

依存を持つ行は、`fuzzy-*` が `Fuzzy.Distance` の 1 本体・1 照合、`wasm-hash-same` が本体なしの `WasmHash.Digest`、`wasm-regex-same` が `WasmRegex.Pattern` の 12 本体と `Raw.Found` の 3 取得、`json-wasm-same` が `PureJson` の 45 本体・6 取得・13 照合・8 束縛と `WasmJson` の 9 本体・8 照合を含む。 [依存の原本](../../../../../crates/benitoite/testdata/packages/libraries.files)

## 初稿と訂正候補

初稿は整形用の 10 断片すべてに `E0414` 単独を置いた。候補の 40 件を CLI の静的入口へ渡したところ、4 件で初稿と診断列が食い違った。元入力の訂正は 0 件である。前後の資料は下表の同一のソースとモードを参照する。診断位置・理由を規則から調べた後の静的再照合は [結果](results.md) に記録した。この節に C14 の訂正を固定する。

| 整形入力 | 初稿 | 初回の失敗（CLI 終了 2） | 訂正の理由 | 新しい承認 |
|---|---|---|---|---|
| `s3-predicate` | E0414 | E0469, E0414 | 整数の線形式に `div` を含められない。篩の宣言と実行入口の不足を検査する。 | 群 E のレビュー（RV-R50.E）と取りまとめ |
| `s4-deciders` | E0414 | E0469, E0414 | 許された分類述語の表に `Option.isSome` はない。最初の未対応の呼出しと実行入口の不足を検査する。 | 群 E のレビュー（RV-R50.E）と取りまとめ |
| `s8-range-parameter` | E0414 | E0332, E0304, E0332, E0332 | `Scope` 1 箇所と `File` 2 箇所が未 import であり、解決できない型適用内の `R` を型名としても報告する。名前解決のエラーで型検査へ進まない。`uses File.Read[R]` の `R` は効果の範囲の引数なので、`E0304` の対象にならない。 | 群 E のレビュー（RV-R50.E）と取りまとめ |
| `s9-range-uses` | E0414 | E0332, E0304, E0332, E0304, E0332, E0332 | `Scope` と `File` が各 2 箇所で未 import であり、未解決の各型適用内の `R` も報告する。診断の順はソース順である。`uses File.Read[R]` の `R` は効果の範囲の引数なので、`E0304` の対象にならない。 | 群 E のレビュー（RV-R50.E）と取りまとめ |

根拠は [篩の式の規則](../../../../../docs/design/01-spec/01-06-type-system.md)、[篩の式の変換](../../../../../crates/benitoite/src/typeck/refine_lower.rs)、[診断の順と停止](../../../../../crates/benitoite/src/pipeline.rs#L347-L367) である。

## 旧集計を使う読者への引き渡し

`programReports` には、取得関数の差 7,070 定義、末尾の補正、準備拒否、対象外、集計の旧期待が残る。件数は現行の入出力の仕様から独立に確定できない。旧の集計を現行の成功として扱う判断は未実施である。全入力の結果は、固定した入力と独立期待を C14/C16 の鍵で照合して決める。 [比較の残り](../r50.17/results.md#申し送り) [R50.20 の担当](../units.md#2-群と並行順)
