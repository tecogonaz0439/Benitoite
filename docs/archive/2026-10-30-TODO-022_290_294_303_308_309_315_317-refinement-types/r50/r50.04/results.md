# R50.04 篩と照合の腕の束縛

基準 B_WORK は `b347a5c8a9f7bc81560efe31a8e15c4fd6e7f14f`、作業ブランチは `m014/r50.04` である。作業ディレクトリは `<repo>` と表記する。git は読み取りだけに使った。基準に取り込まれた [R50-L.03 の結果](../r50-l.03/results.md) で、既定 build と公理の照合、および照合値を含む腕の規則を確認した。

## 変更

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 空の選択肢列、異なる束縛を持つ選択肢、外側と同じ ID のパターン束縛を、ガードと本体の変換前に拒否する。正常な腕の表層とコアを固定期待で照合する試験と、束縛を欠く選択肢の停止を確かめる試験を加えた。 |
| `crates/benitoite/tests/desugar_export/refined.rs` | 局所を指す ID の束縛種別と、文脈での出現の一意性を照合する。述語と項の既存試験に、欄の関係の構造、Float のビット、構成子の欄順、係数の保存幅、局所の写しの失敗の行を加えた。 |
| 本ファイル | 結果と引き渡しを記録した。 |

## 完了条件

Cargo は `CARGO_NET_OFFLINE=true` で実行した。表の時間はコマンドの外側の経過時間である。最大常駐量は計画上の非採取である。

| 条件 | コマンドと出力 |
|---|---|
| L70 #5。腕の選択肢、照合値、ガード、本体の束縛、型注釈 | `cargo test -p benitoite --test desugar_export exchange_match_`。終了0、0.21秒。 `test exchange::exchange_match_arms_preserve_value_bindings ... ok`、`test exchange::exchange_match_rejects_invalid_alternative_bindings - should panic ... ok`、`test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 73 filtered out; finished in 0.07s`。 |
| L70 #10、O128、O129、O144 の篩の書き出し。Float の二幅・七原子、Decimal、文字、String の二測度、data の構成子・欄の順、係数の両端とその外側 | `cargo test -p benitoite --test desugar_export export_refinement_predicates_match_lean_json`。終了0、2.68秒。 `test export_refinement_predicates_match_lean_json ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 0.10s`。 |
| 捕捉と未写像項の停止。重複する局所、局所でない束縛、未登録の局所と呼び出し | `cargo test -p benitoite --test desugar_export export_refinement_mapping_failure_stops`。終了0、0.20秒。 `test export_refinement_mapping_failure_stops ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 0.06s`。 |
| 分解する型の六位置 | `cargo test -p benitoite --test desugar_export export_refined_types_in_destructured_positions`。終了0、0.93秒。 `test export_refined_types_in_destructured_positions ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 0.80s`。 |
| 共用の交換器の lib の入口 | `cargo test -p benitoite --lib exchange_tests`。終了0、23.68秒。 `test exchange_tests::refinement_exchange_contracts_match_lean ... ok`、`test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 1.89s`。 |

正常な腕の試験は、`UserRefinedEntryExamples.guardInput` の値文脈に整数の外側の局所を一つ加えた入力を使う。選択肢の対応は `[0,1]` と `[1,0]` である。照合値はコアで `letIn` に束縛され、`matchC` の対象は `var 0` となる。外側の Boolean を読むガードは表層で `local 4`、コアで `var 5` である。本体の束縛注釈は自己を `var 0`、外側の整数を `var 4` とし、束縛後の本体はパターン変数を `local 2` で読む。コアでも束縛後の本体は同じパターン変数を `var 2` で読む。パターン束縛を持たない腕の結果は同じ外側の整数を表層で `local 1`、コアで `var 2` として読む。

篩の固定期待は Lean の `FieldRelationSyntax` と `RefinedJson` に従った。Float は比較と両辺の NaN を含む先頭の節、有限・NaN・正無限大・負無限大・正のゼロ・負のゼロの順に並ぶ。Float64 の NaN のペイロードと Float32 の負のゼロをビットで照合した。String の順は比較、バイト数、文字数である。文字は比較に続けて符号位置の等号を持つ。data は宣言順の Zed、Alpha を使い、record の二つの欄は異なる値で順を確かめた。Decimal の係数と scale は正確な JSON の数を照合した。i128 の直上と直下はそれぞれ `number too large to fit` と `number too small to fit` で失敗した。

### 修正前の対照

- 実装前の変換器に試験を加えて `cargo test -p benitoite --test desugar_export --no-fail-fast exchange_match_` を実行した。終了101で、正常な腕は `ok`、不正な選択肢は `test did not panic as expected` で失敗した。修正後の停止理由は `invalid surface match alternative bindings` である。
- 実装前の `cargo test -p benitoite --test desugar_export export_refinement_mapping_failure_stops` は終了101だった。重複する局所の参照を `Ok(Kept(…index: 1…))` として返し、期待した `duplicate refinement local binding in scope` と一致しなかった。

## test-audit の作成時の関門

| 試験 | 観察できる契約 | 検出する退行 | 既存の試験で届かない箇所 | 本番への差し込み口 |
|---|---|---|---|---|
| `exchange::exchange_match_arms_preserve_value_bindings` | 複数選択肢の対応と、表層・コアでのガード、本体、篩の値番号 | 照合値の let の欠落、パターン順の取り違え、外側の局所からパターン変数への捕捉 | 既存の型の分解と閉じ方の試験は、同じ腕の表層とコアの番号を照合しない。 | 実際の型検査、脱糖、名前付きの交換を使う。 |
| `exchange::exchange_match_rejects_invalid_alternative_bindings` | 束縛の不足を検出した地点で腕の書き出しを止める | 空の対応表を作ってガードと本体の変換へ進む | 正常なソースは解決と型検査を先に通るため、不正な対応を交換器へ渡さない。 | 型検査済みの AST の第二選択肢から変数一つを取り除き、既存の定義の書き出しを呼ぶ。 |
| `export_refinement_predicates_match_lean_json` の追加行 | 述語の連言の入れ子と順、特殊値のビットと係数の幅、構成子・欄の順 | 自己と相手の番号の入替え、分類や測度の並替え、ビットの丸め、表現外の係数の受理 | 既存の原子単体の JSON と証明の述語構造の試験では、生成した複合述語を実際に JSON へ変換した結果を照合しない。 | 実際の欄の関係、解決済みの宣言、既存の述語・項・JSON の書き出しを使う。 |
| `export_refinement_mapping_failure_stops` の追加行 | 局所を一意に写せない参照を失敗として返す | 二重に写せる局所から近い方を採る、局所でない既知の ID を文脈外の局所と扱う | 既存の未登録 ID と引数位置の行は、登録済み ID の種別と重複を調べない。 | 実際の名前解決の表と既存の項の交換入口を使う。 |

## ビルド・静的検査・lib 全件

| コマンド | 出力と終了 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.08s``。終了0、11.17秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.42s``。終了0、7.52秒。 |
| `cargo fmt --all -- --check` | 出力0行。終了0、3.76秒。 |
| `cargo test -p benitoite --lib` | 終了101、114.91秒。 `running 2161 tests`、`test result: FAILED. 2122 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.69s`。係数表現外の既存試験は `test proof::arith::tests::large_coefficients_stop_as_representation ... ok`。 |
| `git diff --check` | 出力0行。終了0。 |

失敗6件はすべて sandbox の既知の失敗である。 `127.0.0.1` への待受けの作成が拒否された。

| 完全名 | エラーの出力 |
|---|---|
| `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once` | `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }` |
| `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit` | 同じ `Failure`。 |
| `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write` | 同じ `Failure`。 |
| `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry` | 同じ `Failure`。 |
| `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes` | `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` |
| `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` | 同じ `Os`。 |

指定の差分抽出は出力0行であった。パイプの終了は `git diff=0`、`grep=1` である。

```sh
git diff b347a5c8a9f7bc81560efe31a8e15c4fd6e7f14f -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と引き渡し

指定済みのフィルタに加え、腕の番号と不正な写しの停止を確かめる二つの局所フィルタを実行した。交換には v17 の既存の署名と形式を用いた。照合の事実で使う鍵と証明書の接続は後続単位が担当する。

処理系の `src/` の差分は0行である。交換器とその試験の差分は292行追加、23行削除である。

作業末の work（`desugar_export`・`refinement_domains`）、sandbox の外の HTTP、別機、全比較、群 B の独立レビューは未実施である。
