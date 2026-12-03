# V10.02 テスト監査・候補 CLI の期待の固定 — 結果

2026-11-30。取りまとめは Claude、実装は Codex（GPT-6.2-Sol、high）、Lean は別機で直接ビルドする Claude（Opus 5.5）、レビューは Claude（Opus 5.5）。

## 候補 CLI の入力と期待の固定

[固定票](../cli-expectations.md)と [入力](../cli-inputs/)（[SHA-256 台帳](../cli-inputs/sha256.tsv)）を固定した。137 件（原本の 136 件に O070 を加えた）のうち、固定 132、未固定 1（O120。.03・.04 の取り込みの後に固定する）、CLI 対象外 4。独立レビューと処置は [RV-V10.02-cli](../../reviews/RV-V10.02-cli.md) と [処置の記録](../../reviews/RV-V10.02-cli-handling.md)。

設計者の決定（2026-11-30、[README](../../README.md#設計者の決定)）を二つ受けた。

- 書けない形を禁じる制限（DET-L14・DET-R14）では、禁じた形を書いた箇所を主位置とする構文・名前の解決・制約の検査の拒否を、その制限の拒否として数える。
- 処理系のソースを読んで決めた期待の 6 行は「実装の読み取り」と明記して残し、利用者に見える規則は V10.04 で設計書に書き足す（[一覧](design-gaps.md)）。

O087・O157 の WASM の部品（`x.wasm`・`y.wasm`、554 バイト、SHA-256 `6e9352d7b3762e1fc9b0cc1297d0d4a52165eab23a3fddbf47382395e5772cd2`）は、取りまとめが mpgz690edgew で、テストと同じ `wat` 1.261.0・`wast` 261.0.0 の `wat::parse_str` で `external-deep.wat` から作った。

## テストの監査

[棚卸しと候補](audit.md)。取りまとめが判断点 4 つを次のとおり決めた。

1. 実装メソッドの 5 ケースの二重実行を統合した（`golden.rs` の局所ルートの登録を外す。局所入力・一致の試験・証拠は残す）。
2. A1（依存する引数を持つコールバックの受理）と A2（到達しない枝でも効果の宣言を検査する正負の対）を `refinement_domains.rs` の既存の表に足した。A3（外部型の値に内部の構成子のパターンを使う入力の拒否）は Lean の `FormatExamples.lean` に正負の一組を足した。O118 は一括置換をせず、見つけた問題だけを処置した。
3. Lean の軽-2: 二例は上限 100,000 で打ち切りにならず、本体の同じ位置で拒否された。期待を拒否だけに絞った（[Lean の記録](lean-results.md)）。
4. DET-L28 / O081: 現行の Cargo 構成に除外の機能がないので、未確認のまま .08・.10 へ渡し、成功に数えない。

単純に削除したテストはない。本番のコードは変えていない。

## 検査

いずれも mpgz690edgew（rustc 1.98.1、作業木は清浄）。記録は [logs/](logs/)。

| 検査 | 版 | コマンド | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 統合の前のゴールデン（`method-proof-steps` 9 件、`trait-proof-steps` 2 件） | `7589076f60dfe82bd51dbf2eabdc486d444302e0` | `BENITOITE_GOLDEN_FILTER=<名前> cargo test --locked -p benitoite --test golden golden_suite -- --nocapture` | 0・0 | 86 秒・0 秒 |
| 統合の後のゴールデン（4 件、1 件） | `e40bf2345dbc14f1b0af6fea004ae85b745cae6d` | 同上 | 0・0 | 6 秒・0 秒 |
| A1・A2 の局所 | 同上 | `cargo test --locked -p benitoite --test refinement_domains -- o138_branch_and_short_circuit_facts o140_higher_order_contracts` | 0 | 2 秒 |
| gc-stress の対照（81 件） | 同上 | `scripts/check.sh --level work --only stress_local --test refinement_domains`（先に `--dry-run`） | 0 | 50 秒 |
| Lean（軽-2 の観測、A3、ビルド、公理の監査） | 作業の途中の木 | [Lean の記録](lean-results.md) | 0 | 観測 57 秒、ビルド 58 秒、監査 31 秒 |
| 作業末（一回目） | `c115486ba6d99768a8f7dda360a37656652de98b` | 下と同じ | 1 | 8 秒 |
| 作業末 | `9c14b0e76364f4ec0b933ef40e04c19f3c636fbe` | `scripts/check.sh --level work --base 55ac59164e4d9adad6fed1f73693b2188fa6aa39 --test golden --test refinement_domains --test cli_process --test desugar_export`（先に同じ引数の `--dry-run`） | 0 | 453 秒 |

作業末で選ばれたのは、fmt、既定の clippy、既定の lib 全件（2,211 件成功、34 件 ignored）、関係する統合テスト 4 本、規約、同梱 Skill の生成物、仕様の印、見出しの参照（Lean を含む）、Lean の既定のビルドの 9 単位である。最大常駐量は 6,502,700 KiB。

一回目の作業末は fmt で止まった。統合で一行減った `GOLDEN_ROOTS` の配列を、rustfmt が一行にまとめる形を求めた。直してから全体を走らせ直した。基準 `55ac59164` は V10 の開始の版で、V10.01 の記録（Python の写しを含む）も差分に入る。

## 申し送り

- O120 は .03・.04 の取り込みの後に固定し、該当行だけ再レビューする。
- [design-gaps.md](design-gaps.md) の規則は V10.04 で設計書に書き足す。
- DET-L28 / O081 は未確認のまま .08・.10 へ渡す。
