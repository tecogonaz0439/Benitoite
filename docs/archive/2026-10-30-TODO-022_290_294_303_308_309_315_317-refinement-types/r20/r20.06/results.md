# R20.06 問い合わせと結果の型

2026-11-13。基準 B_WORK は `a816037231c68beb9cade9f4e9fdc5315fde86d2`、ブランチは `m014/r20.06`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` だけを使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/query.rs`（新規 279 行） | 署名の第5節・第8節の型と関数（`LogicQuery`・`VarSorts` と `SortCtx` の実装・`QueryError`・`DEFAULT_PROOF_STEPS`・`LimitSource`・`StepLimit` と `default_limit`・`for_function`）。完了条件の 2 件のテスト |
| `crates/benitoite/src/proof/outcome.rs`（新規 361 行） | 署名の第6節・第7節の型と関数（`Decision` と `is_proved`・`Counterexample`・`Candidate`・`ProofMeasures`・`ProofOutcome`・`ProofReport`・`ReportKind`・`report`・`UnknownReason` と `from_stop`・`UnrealizedReason`）。完了条件の 4 件のテスト |
| `crates/benitoite/src/proof/mod.rs`（2 行を追加） | `pub mod outcome;` と `pub mod query;` を足した |
| `crates/benitoite/src/proof/text.rs` | 変更なし（下の「計画からのずれと申し送り」の 1） |

触ったファイルはこの 4 ファイルの中の 3 ファイルである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の項目は署名の第5〜8節にあるものだけで、署名にない公開の追加は無い。`Malformation`・`CheckFailure`・`CertificateTree` は前単位の `proof::certificate` のものをそのまま読み、再定義していない。

## 実装の概要

- `query.rs` は `crate::base` と `crate::types::refine` だけを読む。`proof` から `typeck` へは依存していない。
- `VarSorts` は `BTreeMap<TermVar, Sort>` を持ち、`insert` は同じ変数に違う sort を入れようとしたら `QueryError::ConflictingSort` を返す。同じ sort の入れ直しは答えを変えない。`SortCtx` の三つの入口（`bound`・`local`・`arg_slot`）は、それぞれ `TermVar::Bound`・`TermVar::Local`・`TermVar::ArgSlot` を引く。
- `LogicQuery` は前提の並び・結論・`VarSorts` を持ち、前提を並びの順に読むことを doc コメントに書いた。
- `DEFAULT_PROOF_STEPS` は署名のとおり `100_000` で、doc コメントに「仮の値（D44）」と、測り直しの後に設計者が決めることを書いた。
- `StepLimit::for_function` は、指定が無ければ継承した値をそのまま返し、指定があれば値と元位置（`LimitSource::Function`）で上書きし、0 は `QueryError::ZeroFunctionLimit` を返す。0 を既定値へ置き換えない。
- `outcome.rs` の `Decision` は五つ（`Proved`・`Refuted`・`Unproved`・`Unknown`・`Rejected`）で、`is_proved` は `Proved` だけを真とする。`UnknownReason` は二つ（`StepsExhausted`・`CoefficientRepresentation`）だけで、`from_stop` は `ProofStop::Malformed` を `None` に写す（拒否を打ち切りに混ぜない）。
- `ProofReport` は証明書も節の番号も持たない。`report` は使用数と上限を計上器が実行した値（`usage`）から写し、出どころを `limit.source` から写し、反例だけを `Some(&'a Counterexample)` の参照で持つ。したがって報告は O(1) で作れ、反例を複製しない。
- `UnrealizedReason` は署名の 8 構成子をそのまま置いた。各構成子の意味は Lean にも設計書にも定義が無いので、意味を推し当てた doc コメントを書かず、列挙の doc コメントだけにした（同 2）。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::outcome::tests::unknown_reasons_are_exactly_two` | `cargo test -p benitoite --lib -- --exact proof::outcome::tests::unknown_reasons_are_exactly_two` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 1.39 秒（直前の編集の再コンパイルを含む） |
| 2 | `proof::outcome::tests::only_proved_is_proved` | `cargo test -p benitoite --lib -- --exact proof::outcome::tests::only_proved_is_proved` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 3 | `proof::outcome::tests::report_has_no_certificate_indices` | `cargo test -p benitoite --lib -- --exact proof::outcome::tests::report_has_no_certificate_indices` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 4 | `proof::outcome::tests::report_borrows_without_copying` | `cargo test -p benitoite --lib -- --exact proof::outcome::tests::report_borrows_without_copying` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 5 | `proof::query::tests::var_sorts_answer_all_three_variable_forms` | `cargo test -p benitoite --lib -- --exact proof::query::tests::var_sorts_answer_all_three_variable_forms` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 6 | `proof::query::tests::function_limit_overrides_inherited` | `cargo test -p benitoite --lib -- --exact proof::query::tests::function_limit_overrides_inherited` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` | 0 | 0.09 秒 |

長いテストは無い。表の形のテストは `only_proved_is_proved` の 5 行（`Proved`→真、`Refuted`→偽、`Unproved`→偽、`Unknown`→偽、`Rejected`→偽）と `unknown_reasons_are_exactly_two` の 2 行（`StepsExhausted`・`CoefficientRepresentation`）である。どちらも表をテストの中で組み立て、行ごとに期待を持つ。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `unknown_reasons_are_exactly_two` | 打ち切りの理由が二つだけであり、三つの停止のうち二つがその二つへ写り、不正な証明書の停止は写らないという契約（`UnknownReason`・`from_stop`） | 構成子を足す（深さ・枝の数などの独立の上限の理由を足す）、`Malformed` を打ち切りへ写す、二つの理由を取り違える、写さない理由を増やす | この単位の前に `UnknownReason` も `from_stop` も無く、打ち切りの理由の集合を確かめるテストは存在しない | なし。公開の `UnknownReason` と `from_stop` だけを使う |
| `only_proved_is_proved` | 五つの結果のうち検査器の受理だけが型付けの根拠になるという契約（`Decision::is_proved`） | `Refuted`・`Unproved`・`Unknown`・`Rejected` のどれかを真にする、`Proved` を偽にする、構成子を足して腕を落とす | この単位の前に `Decision` が無く、受理の判定を確かめるテストは存在しない | なし。公開の `Decision` と構成子だけを使う |
| `report_has_no_certificate_indices` | 人向けの報告が証明書と節の番号を持たず、証明書の中身によって変わらないという契約（`ProofReport`・`report`） | 報告に証明書か `CertIx` の欄を足す、`Proved` の報告に証明書の節の数を写す、`kind` を結果と取り違える | この単位の前に `ProofReport` が無い。証明書の型のテストは木の規則だけを見て、報告を読まない | なし。証明書は公開の `CertificateTree::from_parts` と `new` で組み立てる |
| `report_borrows_without_copying` | 報告の反例の欄が結果の中の反例と同じ場所を指し、複製を持たないという契約（J-R20-12。`std::ptr::eq`） | 報告が反例を複製して持つ、`Option<&Counterexample>` を別の反例へ差し替える、報告を `Copy` でなくする | 反例を持つ結果はこの単位で新しく、報告との同一性を確かめるテストは無い | なし。公開の `report`・`Decision::Refuted`・`ProofOutcome` だけを使う |
| `var_sorts_answer_all_three_variable_forms` | 三つの変数の形（`Bound`・`Local`・`ArgSlot`）の sort を `SortCtx` の三つの入口と `get` が同じように答え、同じ変数の sort の食い違いを `insert` が断るという契約 | `arg_slot` が `None` を返す、`local` と `bound` を取り違える、食い違いを上書きして `Ok` を返す、別の変数の形を同じ変数として扱う | この単位の前に `VarSorts` も `SortCtx` の三つ目の入口を実装する型も無い。`types::refine` のテストは `Term::sort` と `check_references` の側を見る | なし。公開の `VarSorts` と `SortCtx` を使う |
| `function_limit_overrides_inherited` | 関数の指定が継承した上限より優先され、指定が無ければ継承した値が残り、0 の指定は断られるという契約（`StepLimit::for_function`） | 0 を既定値へ置き換える、指定を無視して継承した値を返す、出どころを `CommandLine` のままにする、0 を `Ok` で返す | この単位の前に `StepLimit` が無く、上限の上書きを確かめるテストは存在しない | なし。公開の `StepLimit` と `Span` だけを使う |

6 件はそれぞれ独立した契約を一つ持つ。似た契約のテストを分けて足しておらず、本番のコードが必要としない差し込み口も足していない。

## 共通の指示 9 の grep

指定されたコマンドは次である。**0 行**で、終了は 1 だった。この単位の新しい 2 ファイルはまだ追跡されていないので `git diff` の出力に現れない。そこで、同じ正規表現を新しい 2 ファイルへ直接当てた結果も写す。

```text
$ git diff a816037231c68beb9cade9f4e9fdc5315fde86d2 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
$ echo $?
1
```

```text
$ grep -nE '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\)' crates/benitoite/src/proof/query.rs crates/benitoite/src/proof/outcome.rs
crates/benitoite/src/proof/query.rs:252:        let overridden = StepLimit::for_function(Some((25, span())), inherited).unwrap();
crates/benitoite/src/proof/query.rs:261:        let untouched = StepLimit::for_function(None, inherited).unwrap();
crates/benitoite/src/proof/query.rs:272:            StepLimit::for_function(None, default).unwrap(),
crates/benitoite/src/proof/outcome.rs:236:            .unwrap()
crates/benitoite/src/proof/outcome.rs:237:            .unwrap()
crates/benitoite/src/proof/outcome.rs:350:        let borrowed = report.counterexample.unwrap();
crates/benitoite/src/proof/outcome.rs:359:        assert!(std::ptr::eq(copy.counterexample.unwrap(), owned));
```

7 行は全てテストのモジュール（`query.rs` は 156 行目からの `#[cfg(test)] mod tests`、`outcome.rs` は 190 行目から）の中である。テストのモジュールの外の行は無いので、理由を書く行も無い。`.expect(`・`as` の数値変換・`.clone()` は、テストのモジュールの中にも外にも無い（`Option::cloned` は上の正規表現に一致しない）。テストの中の `unwrap` の理由は次のとおりである。

| 行 | 行の内容 | 理由 |
|---:|---|---|
| `query.rs` 252・261・272 | `for_function(...).unwrap()` | 期待する `Ok` を取り出す（失敗すればテストが落ちる） |
| `outcome.rs` 236・237 | `from_parts(...).unwrap().unwrap()` | 木の規則を通る入力で、計上器の停止と拒否が無いことを確かめてから証明書を取り出す |
| `outcome.rs` 350・359 | `report.counterexample.unwrap()` | 反例の結果から作った報告の `Some` を取り出す |

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.07s` | 0 | 0.13 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.14s` | 0 | 0.23 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | 3.26 秒 |

上の表は、最後の編集（doc コメントの一行）の後の、ビルドの生成物が揃った状態での実行である。実装を入れた直後の実行は、build が `Finished ... in 13.59s`（外側 13.66 秒）、clippy が `Finished ... in 6.79s`（外側 6.88 秒）で、終了はいずれも 0 だった。`cargo fmt --all -- --check` は、途中で `cargo fmt --all` を一度実行して整形した後に実行した。整形の前に 3 か所の差（`outcome.rs` の `report` の腕と `only_proved_is_proved` の行、`query.rs` の `assert_eq!` の改行）が出た。lint の許可はテストのモジュールの `#![allow(...)]` だけで、本番のコードには置いていない。

## 途中の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | （上の局所の検査と同じ） | 0 | — |
| `cargo test -p benitoite --lib proof::outcome` | `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| `cargo test -p benitoite --lib proof::query` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 0.00s` | 0 | 0.08 秒 |

lib のテストの件数は、変更の後で `cargo test -p benitoite --lib -- --list` が `1588 tests, 0 benchmarks` である。前単位の結果（`1582 tests`）から 6 件増え、完了条件の 6 件と一致する。

## 計画からのずれと申し送り

1. **`proof/text.rs` を変更していない。** 単位の「触るファイル」に挙げられているが、この単位のコードは英語の文を一つも出さない（報告はデータであり、文言は R60 が作る）。使われない定数を置くと `dead_code` の警告で `-D warnings` が止まるので、足さなかった。報告の種類・打ち切りの理由・実現できなかった理由の文言を足すのは R60 で、そのときに `proof::text` へ置くのが規約に合う。
2. **`UnrealizedReason` の構成子の意味を doc コメントにしていない。** 署名は 8 つの名前だけを定め、Lean（`formal/Benitoite/`）にも設計書にも定義が無い（`grep` で 0 件）。意味を推し当てて書くと、確認していない事実を本番のコメントに残すことになるため、列挙の doc コメントだけにした。意味を定めるのは候補の実現の段であり、そのときに各構成子の doc コメントを足すのがよい。
3. **`report` の上限の値は `usage.limit` から写す。** `StepLimit.value` と `StepUsage.limit` は通常は同じ値だが、`ProofOutcome` の欄は公開なので食い違いうる。報告は計上器が実行した値を出す方が診断に忠実なので `usage.limit` を選び、出どころだけ `limit.source` から写すことを doc コメントに書いた。両者が食い違うのは作った側の不具合であり、`report` で panic にしない。
4. **`VarSorts::insert` が計上器を受け取らない理由。** 署名（第5節）が計上器を取らない形を固定しており、問い合わせを作る仕事は判定の手続きの外で steps に数えない（signatures.md 第1.3節の 2 と第19節。数えるのは判定の入口の入力の走査）。`BTreeMap` の鍵の比較は `TermVar` の手書きの `Ord` を使う。この判断は署名の「確度: 未確定（第21節の 4）」のままである。
5. **`report_has_no_certificate_indices` の確かめ方。** 報告の欄を全て名指しした値で期待を書いた。報告に証明書か節の番号の欄を足すと、このテストはコンパイルの誤りになる。加えて、節の数が違う二つの証明書を持つ `Proved` の報告が等しいことを確かめ、報告が証明書の中身を写さないことを見ている。
6. **未実施。** 作業末の `scripts/check.sh --level work`（取りまとめが行う）、群 A の契約の確認（署名のとおりのコンパイル・別の計上器の予約・反例の台本 87 件・`release_stack` 10 件・性能 short。取りまとめの担当）、`check-heap.sh`、形式化の検査は実行していない。変更はデータの型と小さな関数の追加だけで、ヒープの確保・回収・ポインタの生存の不変条件は変えていない。
7. **`git diff` の grep の限界。** 共通の指示 9 のコマンドは、追跡されていない新しい 2 ファイルを見ない（0 行、終了 1）。新しいファイルへの直接の grep の結果を上の節に写した。取り込みの前に同じコマンドを再実行するときは、`git add -N` などで新しいファイルを diff に含めるか、ファイルへ直接 grep してほしい。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 415 秒。
- 点検: 型と欄は signatures.md 第5〜8節のとおり。`Decision` は五分類、`is_proved` は `Proved` だけを真とし、`UnknownReason` は二つで `Malformed` を写さない。`ProofReport` は証明書と節の番号を持たず、反例を結果への参照で持つ。`StepLimit::for_function` は 0 を `ZeroFunctionLimit` で断り、既定値へ置き換えない。
- 完了条件の 6 件を取りまとめが実行し直し、各 `test result: ok. 1 passed` を得た。
- work: `scripts/check.sh --level work --base a816037231c68beb9cade9f4e9fdc5315fde86d2 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 111.16 秒。lib は `1563 passed; 0 failed; 25 ignored`。`tests_related` は第7.1節の理由で外した。
