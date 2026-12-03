# R40.01a の実装と検査の結果

2026-11-19。Checked* の宣言案3件から得る `record_refinements` は、Lean の対応する述語と、連言の順序・入れ子・等号の向きを含めて構造で一致した。同じ表の逆転した端点の構築は E0474 で拒否された。標準のソースと処理系本体は変更していない。

## 基準と変更したファイル

作業場所は `<repo>`、B_WORK は `bdd0c1ce86991e3f89a051eec4794dcd01bf6962` である。開始時の `git log -1 --format="%H %s"` の出力は次のとおりで、`git diff --stat` の出力は空であった。`private/AGENTS.md` は存在しなかった。

```text
bdd0c1ce86991e3f89a051eec4794dcd01bf6962 R40-plan: revise the unit plan for the independent Claude review
```

先に `../r40.01/results.md`・`../r40.02/results.md`・`../r40.03/results.md`・`../r40.06a/results.md` を読んだ。R40.03 の実装はこの枝に入っていない。依頼文の写しと `../units.md` の共通指示・R40.01a の節に食い違いはなかった。work の実行を取りまとめへ委ねる依頼の補足を優先した。

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `crates/benitoite/src/typeck/tests/refinement.rs` | 指定の `range_checked_records_match_lean_predicates` を追加した。試験用ソースに署名第1.1節の3宣言を置き、3件の述語比較と1件の拒否を同じ表で確かめる |
| 本ファイル | 基準・期待の根拠・検査・test-audit・申し送りを記録した |

Rust の差分は試験の追加140行・削除0行、本番のコードの増減は0行である。既存の試験の削除・変更はない。git の書き込み操作は行っていない。

## 期待の根拠と P1

期待は `formal/Benitoite/Release/Refinement/StandardSafeContracts.lean` の `InternalContracts.checkedIntegerType`・`checkedLengthType`・`checkedIndexType`（32〜43行）を読んで `Pred` で組んだ。各行のコメントに定義名を記した。`field` は期待の欄参照を作る試験内の補助であり、実装が返す述語を期待の生成に使っていない。

`fN` は全体の値 `Bound(0)` の位置 N の欄、`L` は `Measure::ListLength` とする。

| 行 | Lean から定めた期待 | 判定 |
|---|---|---|
| CheckedInteger | `(f0 <= f2) and (f2 <= f1)` | 構造で一致 |
| CheckedLength | `(f2 = L(f3)) and ((f0 <= f2) and (f2 <= f1))` | 構造で一致。等号の左右も保持 |
| CheckedIndex | `(0 <= f1) and (f1 < L(f0))` | 構造で一致。element と values の関係は追加しない |
| 逆転した端点 | 同じモジュールで `CheckedInteger(minimum: 1, maximum: 0, value: 0)` を構築すると `1 <= 0` を満たさない | 診断が空でなく、すべて E0474 |

比較は `TypeckOutput::record_refinements` の値との `assert_eq!` で行い、意味の同値による比較や期待の正規化は行わない。本物の読み込み・構文解析・名前解決・型検査を既存の `check_files` で通している。標準の宣言と受理の規則は変更していないため、P1 の受理の範囲は変わらない。checks.md 第10節に R40.01a の担当行はない。Lean の実入口を実行した結果としては扱わない。

## 完全名の存在の確認と完了条件の実行

以下の Cargo コマンドは `rtk proxy` 経由で実行した。長くなり得る Cargo コマンドは Python の `subprocess.run` で1,200秒の上限を設定した。上限に達したコマンドはない。

存在の確認は成功の確認と分けて行った。

```text
cargo test -p benitoite --lib -- --list
typeck::tests::refinement::range_checked_records_match_lean_predicates: test
2114 tests, 0 benchmarks
```

終了0。続いて完全名で実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_checked_records_match_lean_predicates
test typeck::tests::refinement::range_checked_records_match_lean_predicates ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2113 filtered out; finished in 0.28s
```

終了0。次の完了条件の各項目は、この完全名の同じ実行で確かめた。

| 完了条件 | 実行したコマンドと出力 |
|---|---|
| CheckedInteger と `InternalContracts.checkedIntegerType` の一致 | 上記 `cargo test ... --exact typeck::tests::refinement::range_checked_records_match_lean_predicates`。`test result: ok. 1 passed` |
| CheckedLength と `InternalContracts.checkedLengthType` の一致 | 同じ完全名の実行。`test result: ok. 1 passed` |
| CheckedIndex と `InternalContracts.checkedIndexType` の一致 | 同じ完全名の実行。`test result: ok. 1 passed` |
| 同じ表の逆転した端点の E0474 | 同じ完全名の実行。`test result: ok. 1 passed` |

## 途中の検査と試験の修正

最初の `cargo test -p benitoite --lib -- typeck::tests::refinement` は次の結果だった。

```text
test typeck::tests::refinement::range_checked_records_match_lean_predicates ... FAILED
test result: FAILED. 113 passed; 1 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 5.81s
```

三つの述語の比較を通過した後、拒否行で独自に置いた `diagnostics.len() = 1` の検査が失敗した。出力は E0474 が2件で、失敗したアサーションは `left: 2`・`right: 1` だった。指定の契約は E0474 による拒否であり診断件数ではない。欄の篩と全体の篩にそれぞれ義務があるため、件数の固定を除き、診断が空でないことと全診断の符号が E0474 であることを確認する形にした。述語の期待、拒否の符号、入力、処理系本体は変更していない。既存の試験の期待を変えたものではない。

再実行は終了0であった。

```text
cargo test -p benitoite --lib -- typeck::tests::refinement
test typeck::tests::refinement::range_checked_records_match_lean_predicates ... ok
test result: ok. 114 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 6.14s
```

指定のフィルタは `typeck::tests::refinement_check_*` も含む。114件はコマンドの実際の出力の件数である。

## 局所の検査と最後の lib 全件

`cargo fmt --all -- --check` の最初の実行は、新しい `assert_eq!` の折り返しだけを指摘して終了1だった。`cargo fmt --all`（終了0）で整えた後、完全名の存在と成功を確認し、次の局所の検査を順に実行した。

| コマンド | 出力の行と結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.94s``。終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.98s``。終了0 |
| `cargo fmt --all -- --check` | 出力なし。終了0 |

局所の検査の最後に `cargo test -p benitoite --lib` を一度実行した。外側の実行時間は110.82秒、Cargo の終了値は101だった。

```text
running 2114 tests
test result: FAILED. 2075 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.60s
error: test failed, to rerun pass `-p benitoite --lib`
```

失敗は次の6件だけであり、すべて **sandbox の既知の失敗** である。それ以外の失敗は0件だった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

原因の出力は次の二種類である。前者は上の最初の4件、後者は最後の2件に出た。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

先行の R40.02・R40.06a の記録（2,074件成功・6件失敗・33件 ignored）に対し、指定の試験1件を追加した分だけ成功件数が増えた。33件の ignored は既存の指定であり、今回追加していない。lib 全件の結果を全件成功とは扱わない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   型検査の公開出力である `record_refinements` が三つの Checked* の Lean の独立した契約と構造で一致すること、および同じ宣言の不正な構築を E0474 で拒否することを守る。連言の入れ子・順序・等号の向きも交換の比較に必要な契約として確かめる。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   欄の束縛の番号や sort の取り違え、長さの観測先や等号の左右の変更、連言の順序・入れ子の変更、構築の篩の義務の欠落で失敗する。今回は不具合の修正ではなく宣言案の適合の確認であり、本番の修正前後を比べる退行テストは追加していない。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の `record_refinement_matches_lean_field_env` は二欄の Span の依存を確かめる。三つの宣言案について、三・四欄の位置、長さの等号、複数の比較の右入れ子が Lean の契約と一致することは確かめない。指定の1試験に3件の一致と1件の拒否をまとめ、宣言・読み込み・期待の欄参照の準備を共有した。他の層への試験は追加していない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の `check_files` と公開出力を使い、本番の公開範囲・フラグ・引数・型は増やしていない。`field` と `Expected` は新しい試験の中だけに置いた。

新規試験の単独実行は0.28秒であり、10秒を超えない。深い入れ子や長いリストは追加しておらず、長い試験の指定や gc-stress での大きさの調整は不要である。削除した試験、候補として監査した試験、本番の簡素化はいずれもない。

## 共通指示10の grep と差分の確認

次を実行した（生の diff を得るため `git diff` の先頭に `rtk proxy` を付けた）。

```sh
git diff bdd0c1ce86991e3f89a051eec4794dcd01bf6962 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の1行、終了0であった。

```diff
+                    .unwrap_or_else(|| panic!("record {name} が無い"));
```

この行は試験のモジュールの中で、必要な record の宣言が無ければ試験を失敗させる。事実も義務も落としていない。本番のコードの該当行は0行である。

`git diff --check` は出力なし・終了0であった。`git diff --numstat` は `140 0 crates/benitoite/src/typeck/tests/refinement.rs` の1行だった。本ファイルは新規ファイルであるため、この通常の diff の集計には含まれない。

## 計画からのずれと申し送り

R40.01a の範囲の変更はない。署名の形・標準の宣言・受理の規則・再帰の関数は変更していない。試験の作成途中に診断の件数を過剰に固定した点は上記のとおり修正した。J-R40-3 へ不一致を返す停止条件には該当しなかった。

取りまとめには、A1 の三つの宣言案が `record_refinements` の実際の出力で Lean の述語に一致したことを返す。signatures.md の未確定の欄の更新は取りまとめが行う。公開の検査関数が篩付きの結果を返すことや、その本体が構築の義務を満たすことは今回確かめていない。R40.01b の開始・取り込みの条件は変更しない。

`scripts/check.sh --level work`、統合試験、生成 Skill の再生成、標準を変えた場合の4件の個別実行、gc-stress、Lean のビルド、形式化の全比較、長い検査は未実施である。golden の network/ の10入力も実行していない。work・レビュー・受け入れは取りまとめが行う。

## 取りまとめの work（2026-11-19）

別機で `scripts/check.sh --level work --base bdd0c1ce86991e3f89a051eec4794dcd01bf6962`（版 `3df6b0b13`、自動の選択）を走らせ、外側 585 秒、終了 1 だった。fmt・lint_default・lib_default は成功した。tests_related は `random_programs::random_differential` の 60 秒の予算の超過で失敗した（反例 0 件、300 本、71.6 秒。別機で R30 から続く既知の超過）。check.sh は最初に失敗した単位で止まるので、`random_programs` より後の統合テスト14本と source_rules・skill_generated・spec_tally を `--only` と `--test` で名指しして走らせ、外側 200 秒、終了 0、250 件成功・失敗 0 だった。
