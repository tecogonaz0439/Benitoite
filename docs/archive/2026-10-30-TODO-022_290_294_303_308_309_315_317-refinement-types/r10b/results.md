# R10b の段の結果

R10b（篩型の型検査）の段の終わりの集約である。各単位の結果は `r10b.NN/results.md`、Lean との対応は [r10b.39/correspondence.md](r10b.39/correspondence.md)、設計書への反映は [r10b.40/results.md](r10b.40/results.md) にある。

## 段の最後の検査（2026-11-17）

段の最後の取り込みは `5d4a35a617c313217202fc897aa64617161bb70f`（R10b.41）である。work・S-T・反例の台本・スタックの測り直しの詳細は [r10b.41/results.md](r10b.41/results.md) の「取りまとめの段の最後の確かめ」にある。

| 検査 | 結果 |
|---|---|
| 段の最後の work（detail.md 第7.2節の .41 の行。`release_stack` を含む。sandbox の外） | 終了 0（一回目は `random_differential` が CPU の取り合いで時間の上限を超えたので、tests_related 以降をやり直した） |
| S-T（第7.6節。B_STAGE は `97f6d1dfed72462185e534f446496f7c5116894b`） | 終了 0 |
| 反例の台本の `final` の列 | misses=0、undecided=5 |
| stack_probe（第7.3節の 4 形と .41 の 3 形） | 既存の 4 形は R20 の段の終わりと同じか小さい（`refined-type` の .27 からの退行を .41 で直した） |
| 確保量（`call_allocations`） | 479,637,567 バイト・253,711,548 バイト（段2 からの値と同じ） |

## 段の終わりの short（第7.5節）

| 比べた版 | 記録 | 退行の疑い |
|---|---|---|
| R10b の開始 `35f7b097b` → `5d4a35a61` | [2026-11-17-5d4a35a6-comparison](../../../../tools/bench/results/2026-11-17-5d4a35a6-comparison/results.md) | 2 件（`interval-range-256` 1.14 倍、`interval-http-256` 1.23 倍）。docs/todo の TODO-336 |
| B0 `80e8127a4` → `5d4a35a61` | [2026-11-17-5d4a35a6-b0](../../../../tools/bench/results/2026-11-17-5d4a35a6-b0/results.md) | 15 件 |

B0 との比べの 15 件を、R20 の段の終わりの B0 との比べ（[2026-11-14-13b9abef-m014-r20-stage-vs-b0](../../../../tools/bench/results/2026-11-14-13b9abef-m014-r20-stage-vs-b0/results.md)。退行の疑い 4 件）と R10b の開始の値に並べた（中央値、ミリ秒）。

| 入力 | B0 | R10b の開始 | 今 | R10b の中の比 |
|---|---:|---:|---:|---:|
| `interval-width-*-256`（7 件） | 18.0〜18.9 | 19.2〜20.6 | 20.2〜21.3 | 0.98〜1.10 |
| `interval-flow-256` | 18.3 | 19.7 | 20.4 | 1.04 |
| `interval-range-64` | 26.6 | 28.2 | 29.7 | 1.05 |
| `interval-http-64` | 25.8 | 27.5 | 29.4 | 1.07 |
| `higher-0-300` | 30.6 | 35.0 | 35.6 | 1.02 |
| `higher-1-300` | 33.9 | 37.1 | 40.1 | 1.08 |
| `classes-300` | 42.4 | 44.4 | 48.3 | 1.09 |
| `interval-range-256` | 40.7 | 43.5 | 49.7 | 1.14 |
| `interval-http-256` | 33.8 | 36.4 | 44.1 | 1.21 |

`interval-width-*` は R20 の段の終わりで既に B0 の 1.05〜1.14 倍（3 件が退行の疑い）であり、R10b の中ではほぼ変わらない。R20 の段の終わりからの件数の増加は、R10a・R20 で入った差と R10b の中の小さな増加が合わさって、しきい値を越えた入力が増えたためである。R10b の開始との比べで退行の疑いになるのは TODO-336 の 2 件だけである。取りまとめの判断（設計者の睡眠中の指示「推奨の方法で進めて」による）: 新しい対策の単位は置かず、`higher-1-300`・`classes-300`・`interval-http-64` の R10b の中の 7〜9% の増加を TODO-336 に書き足した。

## 段末のレビュー

担当は ChatGPT Pro（設計者の既定、2026-11-17）。一回目は `review/r10b-stage`（`303cb6748`）を対象とし、結論は不可だった（重6件: P1 違反5件・P3 違反1件、情報1件。[回答](../reviews/RV-R10b-stage-chatgpt.md)・[依頼](../reviews/RV-R10b-stage-chatgpt-request.md)）。取りまとめが全ての所見を手元で再現し（`Map` の鍵の比較も同じ欠陥）、[処置](../reviews/RV-R10b-stage-chatgpt-handling.md)を決めた。

- [R10b.42](r10b.42/results.md)（Codex、2161 秒）: 重6件を直し、所見7を対応表の N10g に記録した。回帰試験の表 36 行、sweep の 17 行。探り 2,881 本の全比較で、受理から拒否へ移ったのは反例 9 本だけである。取りまとめが探りを 5 本足し、拒否から受理へ移る 2 本（正しく写した部分適用の穴、`Result[Unit, Pos]` の `try … or die`）に Lean の根拠を書いた。取り込み `60cd45b40`。
- [R10b.42a](r10b.42a/results.md)（取りまとめが実装、Codex がレビュー）: 段の work で、R10a.15 由来の E0520 の位置の退行（cli_process の 1 件）を見つけて直した。取り込み `01cc2a1d6`。

### 処置の後の段の検査

基準 `303cb67485ed78eeb37a66d66db215fc54962e8e`。木は取り込みの後と同じ。

| 検査 | 結果 |
|---|---|
| work（自動の選択: fmt・lint_default・lib_default・全ての統合テスト・source_rules・skill_generated・spec_tally） | 一回目は cli_process の 1 件で終了 1（R10b.42a で直した）。直した後に終了 0、外側 539 秒、最大常駐量 1.84 GB |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 92 秒 |
| S-T（`--level stage --base 97f6d1dfed72462185e534f446496f7c5116894b --only tests_related` に `declarations`・`named_arguments`・`checked_args`・`vm_handlers`・`scoped_calls`） | 終了 0、外側 52 秒 |
| r10b/sweep の `final` | 終了 0、`misses=0`（未定 5 行） |
| stack_probe の 7 形 | R10b.41 の最終の値と同じ（R10b.42 の results.md） |
| short（before=`303cb6748`、after=`01cc2a1d6`。[記録](../../../../tools/bench/results/2026-11-17-01cc2a1d-comparison/results.md)） | 終了 0、外側 247 秒。94 入力すべてが判定不能（差が計時のぶれ以下）で、退行の疑い 0 件。比の最大は `interval-flow-256` の 1.08（after のぶれ ±0.003 秒） |

二回目のレビューは、処置を含む版（`5a385979f`）で頼んだ。結論は不可だった（[回答](../reviews/RV-R10b-stage-chatgpt-2.md)・[依頼](../reviews/RV-R10b-stage-chatgpt-2-request.md)）。一回目の所見1〜7は全て「直った」と判定され、新しい所見は R1（重、P1: `try … or return` の失敗型の最終検査が頂上の篩で抜ける。芯の不一致も捨てる）と R2（中: 後から層を得る呼び出しの結果を閉じず終了 3）だった。取りまとめが全て再現し、[処置](../reviews/RV-R10b-stage-chatgpt-2-handling.md)を決めた。

- [R10b.43](r10b.43/results.md)（Codex、1906 秒）: R1・R2 を直した。回帰表 3 本 69 行、sweep の 24 行。探り 2,911 本の全比較で、差は今回の探りの 13 本だけである（受理から拒否 5 本、終了 3 から受理 3 本・通常の拒否 4 本）。取りまとめが既存の狭さを対応表の N10h に足した。取り込み `12f8eed13`。

### 二回目の処置の後の段の検査

基準 `01cc2a1d60996e964095cf05ad9a3deb08217f7a`。

| 検査 | 結果 |
|---|---|
| work（自動の選択: fmt・lint_default・lib_default・全ての統合テスト・source_rules・skill_generated・spec_tally） | 終了 0、外側 631 秒、最大常駐量 6.03 GB |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 88 秒 |
| S-T（前と同じ指定） | 終了 0、外側 53 秒 |
| r10b/sweep の `final` | 終了 0、`misses=0`（未定 5 行） |
| stack_probe の 7 形 | R10b.41 の最終の値と同じ（R10b.43 の results.md） |
| short（before=`01cc2a1d6`、after=`12f8eed13`。[記録](../../../../tools/bench/results/2026-11-17-12f8eed1-comparison/results.md)） | 終了 0、外側 224 秒。94 入力すべてが判定不能で、退行の疑い 0 件。比の最大は `interval-flow-256` の 1.026 |

三回目のレビューは、この版で `review/r10b-stage` を進めて頼む。push は設計者の指示を待つ。

三回目のレビューは `f32018533` で頼んだ。結論は条件付き可だった（[回答](../reviews/RV-R10b-stage-chatgpt-3.md)・[依頼](../reviews/RV-R10b-stage-chatgpt-3-request.md)）。R1 は「直った」、R2 は「一部」と判定され、新しい所見は R3（中: 生成の時点で署名を読めない関数の部分適用で、穴のスロットが結果型に残り終了 3）だった。取りまとめが再現して[処置](../reviews/RV-R10b-stage-chatgpt-3-handling.md)を決めた。設計者の指示で、R3 を直した後は取りまとめ（Claude）のレビューで締め、四回目の ChatGPT Pro のレビューは頼まない。

- [R10b.44](r10b.44/results.md)（Codex、2386 秒）: R3 を直した。回帰表 2 本 64 行、sweep の 8 行。探り 2,920 本の全比較で、受理から拒否へ移った入力は 0 本で、差は今回の探り 6 本（終了 3 から受理 3 本・E0474 3 本）と既存の 1 本（E0474 から専用の E0476）だけである。注釈した関数値の部分適用の狭さを対応表の N10i に足した。取りまとめがレビューし、型の構文の再帰と呼び出しの入れ子のスタックの増加を直した（stack_probe の 13 形とも基準以下）。取り込み `c159abd6c`・`a07e4cc7c`・`633592aaf`。

### 三回目の処置の後の段の検査

基準 `7328876728f88c50dab990009db48b345c17dd1c`。work・release_stack・S-T・sweep は作業ツリー（ブランチ `m014/r10b.44`。木は `633592aaf` と同じ）で走らせた。

| 検査 | 結果 |
|---|---|
| work（自動の選択: fmt・lint_default・lib_default・全ての統合テスト・source_rules・skill_generated・spec_tally） | 一回目は lib の `stages_fit_the_measured_stack_through_deep_operators` のスタックの溢れで終了 1（外側 87 秒）、二回目は `equal_sites_are_classified` で終了 1（外側 170 秒）。どちらも直した（R10b.44 の results.md）。三回目は終了 0、外側 643 秒、最大常駐量 5.99 GB |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 95 秒 |
| S-T（前と同じ指定） | 終了 0、5 本とも成功、外側 59 秒 |
| r10b/sweep の `final` | 終了 0、`misses=0`（未定 5 行） |
| r10b.44 の探り 9 本 | R10b.44 の results.md の期待どおり |
| stack_probe の 13 形 | どれも基準以下（R10b.44 の results.md） |
| short（before=`732887672`、after=`633592aaf`。[記録](../../../../tools/bench/results/2026-11-17-633592aa-comparison/results.md)） | 終了 0、外側 236 秒。94 入力のうち 93 が判定不能、1 が達成で、退行の疑い 0 件。比の最大は `existing-loop` の 1.022 |

段末レビューはこれで締める。
