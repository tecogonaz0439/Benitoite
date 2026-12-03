# R20.15 閉じた評価（原子と論理）

2026-11-13。基準のコミット B_WORK は `fb59ccb14a1904e746c71c901695542c0e7e40e2`、ブランチは `m014/r20.15`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/closed.rs` | R20.14 の取りまとめの点検で見つかった位置の並びの数え方を、`WalkTask::Slots` の一組ずつの走査へ直した（`term_is_closed`・`assignment_sorts`）。文字列の値からの `Member` を `types::scope` の公開の解析（`Path::parse`・`HostTarget::parse`）で読む `string_member` を足した。完了条件の 4 件と、文字列の所属・位置の計上のテスト 2 件を足した |
| `crates/benitoite/src/proof/nnf.rs`（`#[cfg(test)]` だけ） | `proof::nnf::tests::normalize_preserves_closed_evaluation` を足した。本体のコードは変えていない |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加はしていない（`WalkTask`・`push_walk_slots`・`string_member` は非公開）。テストのための差し込み口も足していない。

## 実装の概要

- **位置の並びの計上（R20.14 の点検の処置）**: `term_is_closed` と `assignment_sorts` の `pending.extend(items.iter().flatten())` / `terms.extend(...)` をやめ、`WalkTask::Slots { items, next }` を一組ずつ進める形にした。位置を一つ（`None` を含む）訪ねるごとに `Operation::Node` をその直前に数え、位置の中の項は `WalkTask::Term` としてもう一度数える（`proof::term` の `HashTask::Slots`・`EqTask::Slots` と同じ形）。先頭の位置で変数を見つけて早く返しても、位置の並びを積む仕事は O(1) で、使用数は位置の数に依らない。`None` だけの列も位置ごとに数える。
- **文字列の値からの所属（`Member`）**: Lean の `stringMember`・`parseTargetInput` の path と host の絶対形を、`scope::Path::parse`・`scope::HostTarget::parse` で読む `string_member` を足した。字面の解析の前に読む byte を `Operation::ReadByte` で数える。範囲の種類が合わない場合と endpoint の字面は `None`（評価不能）にした。endpoint は `types::scope` に URL の authority の公開の解析が無いためで、Lean より狭い側であり受理を広げない（下の「計画からのずれと申し送り」）。
- **原子と論理**: `constructorIs`・`FloatClass`・強い Kleene の `And`・`Or`・`Not`・`closedTrue` は R20.14 の実装を変えず、Lean の `Pred.atomValue`・`Pred.evalWith`・`Pred.closedTrue` との一致を表のテストで固めた。`DecimalRepresented`・`CharactersIn`・`Member` も `normalize_preserves_closed_evaluation` の行で通した。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap`・`.clone()`・添字を使っている。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::closed::tests::constructor_is_compares_text_like_lean` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::constructor_is_compares_text_like_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 6.58 秒（直前の変更の再コンパイルを含む） |
| 2 | `proof::closed::tests::kleene_and_or_match_lean` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::kleene_and_or_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 3 | `proof::closed::tests::closed_true_requires_some_true` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::closed_true_requires_some_true` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 4 | `proof::closed::tests::float_classes_match_lean` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::float_classes_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 5 | `proof::nnf::tests::normalize_preserves_closed_evaluation` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::normalize_preserves_closed_evaluation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 0.09 秒 |

### 完了条件の表の行の一覧

- `constructor_is_compares_text_like_lean`: `empty_empty`・`declared_empty`・`declared_declared`・`noncanonical_declared`・`noncanonical_noncanonical`。Lean の宣言名は `ClosedEvaluation.Pred.atomValue` の `.constructorIs` の腕で、入口は `Pred.evalClosed`（証明書の検査器は通さない）。
- `kleene_and_or_match_lean`: `And`・`Or` の（真・偽・評価不能）×（真・偽・評価不能）の 9 行ずつと、`Not` の 3 行。Lean の `ClosedEvaluation.Pred.evalWith` の `.and`・`.or`・`.not` が入口。
- `closed_true_requires_some_true`: `true`・`falsity`・`eq_true`・`eq_false`・`string_eq_true`・`string_eq_false`・`open_comparison`・`open_or_true`・`false_and_open`・`member_string_path`。Lean の `ClosedEvaluation.Pred.closedTrue` が入口。
- `float_classes_match_lean`: `f64_finite`・`f64_finite_nan`・`f64_nan`・`f64_nan_finite`・`f64_positive_infinity`・`f64_positive_infinity_negative`・`f64_negative_infinity`・`f64_positive_zero`・`f64_positive_zero_negative`・`f64_negative_zero`・`f32_finite`・`f32_finite_nan`・`f32_nan`・`f32_positive_infinity`・`f32_negative_infinity`・`f32_positive_zero`・`f32_negative_zero`・`width_mismatch_64_as_32`・`width_mismatch_32_as_64`・`non_float_value`。Lean の `ClosedEvaluation.ieeeClass 52 11`・`23 8` と `Pred.atomValue` の `.floatClass` が入口。
- `normalize_preserves_closed_evaluation`: `truth`・`truth_negated`・`falsity`・`falsity_negated`・`eq_true`・`eq_true_negated`・`eq_false`・`eq_false_negated`・`le_true`・`le_false`・`lt_true`・`lt_false`・`compare_nan`・`compare_nan_negated`・`float_class_nan`・`decimal_represented`・`decimal_unrepresented`・`characters_in`・`characters_out`・`member_target`・`member_target_not`・`constructor_is`・`and_true`・`and_true_negated`・`or_false`・`or_false_negated`・`not_not`・`not_not_negated`。Lean の `LogicNormalizationExamples.cases28`・`CertificateSyntax.NNF.toPred` と `ClosedEvaluation.Pred.evalClosed` が入口（証明書の検査器は通さない）。

## 完了条件の外に足したテスト

| 完全名 | 内容 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---|---:|---:|
| `proof::closed::tests::member_string_values_parse_like_lean` | 文字列からの `Member` の path と host の解析、相対形・大文字の host・IP/CIDR・解析失敗、種類の不一致、endpoint の評価不能 | `cargo test -p benitoite --lib -- --exact proof::closed::tests::member_string_values_parse_like_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| `proof::closed::tests::closed_walk_counts_slots_one_at_a_time` | 先頭で早く返る長い列（長さ 1,000,000。gc-stress では 10,000）の使用数が位置の数に依らないこと、`None` だけの長い列の使用数が位置の数以上になること。`term_is_closed` と `assignment_sorts` の両方 | `cargo test -p benitoite --lib -- --exact proof::closed::tests::closed_walk_counts_slots_one_at_a_time` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.20s` | 0 | 0.29 秒 |
| 同上（gc-stress） | 長さを 10,000 に下げた同じテスト | `cargo test -p benitoite --lib --features gc-stress -- --exact proof::closed::tests::closed_walk_counts_slots_one_at_a_time` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.01s` | 0 | 32.82 秒（コンパイルを含む） |

`member_string_values_parse_like_lean` の行は `path_member`・`path_not_member`・`path_tree_member`・`path_relative`・`host_name_case`・`host_pattern`・`host_ip`・`host_invalid`・`host_range_kind_mismatch`・`endpoint_string`。`path_member`・`path_not_member` の Lean の宣言名は `MembershipInferenceBoundary.concatenation_member_contrast` で、入口は `Pred.evalClosed`（`stringMember` の `.path` の腕）。残りの行は `TargetText.parseTargetInput` の各腕と `ClosedEvaluation.memberReady` の行であり、Lean の名前付きの例ではない。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 | 外側の時間 |
|---|---|---|---:|
| 途中の検査（closed） | `cargo test -p benitoite --lib proof::closed` | `running 11 tests`、`test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.19s`、終了 0 | 0.29 秒 |
| 途中の検査（nnf） | `cargo test -p benitoite --lib proof::nnf` | `running 13 tests`、`test result: ok. 11 passed; 0 failed; 2 ignored; 0 measured; 1609 filtered out; finished in 0.05s`、終了 0 | 0.13 秒 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 17.77s`、終了 0 | 17.83 秒 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 一度 `wildcard_enum_match_arm` で失敗した（`closed.rs` の `Member` の `match` の `_`）。`ClosedValue::Integer(_) | ClosedValue::Term(_)` に直した後の実行は出力なし、最後は `Finished dev profile [unoptimized + debuginfo] target(s) in 12.16s`、終了 0 | 12.25 秒 |
| 整形 | `cargo fmt --all -- --check` | 一度 `nnf.rs` に差が出たので `cargo fmt --all` で直し、確かめ直して出力なし、終了 0 | 計測せず |
| lib 全件（参考） | `cargo test -p benitoite --lib` | `test result: ok. 1593 passed; 0 failed; 29 ignored; 0 measured; 0 filtered out; finished in 95.12s`、終了 0 | 95.23 秒 |

20 分を超えたコマンドは無い。この単位の完了条件に「長いテスト」の指定は無い。`closed_walk_counts_slots_one_at_a_time` は 1,000,000 個の位置でも 0.20 秒なので `#[ignore = "long: ..."]` を付けず、07-03 の長い対象の扱いに合わせて `cfg!(feature = "gc-stress")` で 10,000 に下げた実行を一度確かめた。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `constructor_is_compares_text_like_lean`

1. Lean の `Pred.atomValue` の `.constructorIs` が字面で比べることを守る。空の字面・宣言された `#12`・正規でない `#012` を含む。
2. 束縛の番号だけで比べる、空の字面を宣言された名前にする、`from_text` の正規化を変える、字面の比較を数値へ読み替える、といった退行で失敗する。
3. `proof::closed` の比較のテストは `Compare` を通し、`constructorIs` の真偽を通さない。`proof::nnf` の `constructor_atom` は NNF の `Literal` の保存を見るだけで、閉じた評価の真偽を見ない。持ち主の境界は `proof::closed` の公開の `eval_pred_with`（`evalClosed`）。
4. 要しない。公開の `eval_pred_with` と既にある `with_meter` だけを使う。

### `kleene_and_or_match_lean`

1. 強い Kleene の `And`・`Or`・`Not` が Lean の `Pred.evalWith` と同じ三値を返すことを守る。左右の順を両方含む。
2. 評価不能の `Or` を真にする、評価不能の `And` を偽にする、偽との連言・真との選言の優先を逆にする、`Not` の評価不能を真偽へ倒す、といった退行で失敗する。
3. `evaluation_failure_is_not_true` は 2 つの組合せ（`Or(開, True)`・`And(False, 開)`）だけを見る。すべての三値の組合せと左右の順を通すテストは無い。持ち主の境界は `proof::closed` の公開の `eval_pred`（`evalWith`）。
4. 要しない。公開の `eval_pred` と `with_meter` だけを使う。

### `closed_true_requires_some_true`

1. `closedTrue` が `evalClosed == some true` だけを成功とすること、偽と評価不能と閉性の検査を通らない述語を成功にしないことを守る。
2. `Some(false)` を成功にする、`None` を成功にする、`WF`・`Sorted` の検査を飛ばして `evalWith` の真だけを見る、といった退行で失敗する。特に `Or(開いた比較, True)` は `evalWith` が真でも `closedTrue` は偽である。
3. `evaluation_failure_is_not_true` は評価不能を真にしない契約の主のテストだが、`closedTrue` の表（真偽値・文字列の比較・所属）を持たない。`closedTrue` の契約の主のテストをこの名前に置く。持ち主の境界は `proof::closed` の公開の `closed_true`。
4. 要しない。公開の `closed_true` と `with_meter` だけを使う。

### `float_classes_match_lean`

1. `ieeeClass` の 6 分類が倍精度と単精度で Lean と同じになることと、幅・値の sort が合わないときに評価不能になることを守る。
2. 有限が NaN・無限を受け入れる、0 の分類で符号を落とす、幅の違う値を分類する、値へ変換して分類する、といった退行で失敗する。
3. `float_comparison_reads_bits` は比較（`ieeeCompare`）を見るが、分類（`ieeeClass`）を通さない。`proof::nnf` の `category_atom` は NNF の `Literal` の保存だけを見る。持ち主の境界は `proof::closed` の公開の `eval_pred_with` の `FloatClass` の腕。
4. 要しない。公開の `eval_pred_with` と `with_meter` だけを使う。

### `member_string_values_parse_like_lean`

1. 文字列の値からの所属が Lean の `stringMember` と同じになることを守る。path と host の絶対形、相対形・大文字・IP/CIDR・解析失敗、種類の不一致、endpoint の評価不能を含む。
2. 相対形を所属させる、host を小文字化しない、解析失敗を真にする、範囲の種類の不一致を受理する、endpoint を別の解析で読む、といった退行で失敗する。
3. `proof::closed` の既存のテストは対象の値（`TargetValue`）からの所属だけで、文字列からの解析を通さない。`proof::nnf` の `membership_atom` は開いた変数の NNF の保存だけを見る。持ち主の境界は `proof::closed` の公開の `eval_pred_with` の `Member` の腕。
4. 要しない。公開の `eval_pred_with` と `with_meter` だけを使う。解析は非公開の `string_member` に閉じ、公開の範囲を広げていない。

### `closed_walk_counts_slots_one_at_a_time`

1. 閉性と代入の sort の走査が、位置の並びを一組ずつ進め、位置（`None` を含む）を `Operation::Node` で数えることを守る。先頭で早く返る長い列の使用数が位置の数に依らず、`None` だけの列の使用数が位置の数以上になることを含む。
2. `extend(items.iter().flatten())` に戻す、位置を全て先に積んでから数える、`None` の位置を数えない、先頭で早く返さず全部を訪ねる、といった退行で失敗する。
3. `evaluation_counts_work_before_work` は項と述語の評価の計上を見るが、`term_is_closed` と `assignment_sorts` の位置の走査を通さない。`proof::term` の `counted_ops_match_uncounted` は同じ形を `term_eq` で確かめるが、`proof::closed` の走査は別の関数である。持ち主の境界は `proof::closed` の非公開の `term_is_closed` と、公開の `eval_pred_with` の入口。
4. 要しない。同じモジュールの非公開の `term_is_closed` と公開の `eval_pred_with`、既にある `with_meter` だけを使う。

### `normalize_preserves_closed_evaluation`

1. `normalize` と `NNF.toPred` の往復が Lean の `Pred.evalClosed` の三値を保つことを守る。定数・Eq/Le/Lt の線形化・6 原子・And/Or/Not・二重否定・負の正規化を含む。
2. NNF の極性を逆にする、`Literal` の否定を落とす、`Lt`/`Le` の上端をずらす、De Morgan の左右を入れ替える、線形化の係数の符号を変える、といった退行で失敗する。
3. `normalize_matches_lean_examples` は NNF の木の形を見るが、閉じた評価の真偽を見ない。`normalize_then_to_pred_matches_lean_shape` は写しの形だけを見る。`proof::closed` のテストは正規化を通さない。持ち主の境界は `proof::nnf` の公開の `normalize`・`nnf_to_pred` と `proof::closed` の公開の `eval_pred_with`。
4. 要しない。公開の `normalize`・`nnf_to_pred`・`eval_pred_with` と既にある `with_meter` だけを使う。

## 共通の指示の 9 の grep

`git diff fb59ccb14a1904e746c71c901695542c0e7e40e2 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 20 行である。

```text
+                let and = Pred::And(Box::new(left.clone()), Box::new(right.clone()));
+                let or = Pred::Or(Box::new(left.clone()), Box::new(right.clone()));
+            ("open_comparison", open.clone(), false),
+                Pred::Or(Box::new(open.clone()), Box::new(Pred::True)),
+                .unwrap();
+            .unwrap(),
+            long_usage.used >= u64::try_from(long).unwrap(),
+        assert!(short_usage.used >= u64::try_from(short).unwrap());
+            long_usage.used >= u64::try_from(long).unwrap(),
+        assert!(short_usage.used >= u64::try_from(short).unwrap());
+            .unwrap()
+        let target = Term::TargetValue(scope::Target::Path(scope::Path::parse("/a").unwrap()));
+            Term::TargetValue(scope::Target::Path(scope::Path::parse("/b").unwrap()));
+                    left: nan.clone(),
+                    right: nan.clone(),
+                    left: nan.clone(),
+                    right: nan.clone(),
+                    range: scope::Range::Path(scope::PathPattern::parse("/a").unwrap()),
+                    range: scope::Range::Path(scope::PathPattern::parse("/a").unwrap()),
+                run_closed_eval(&negate(pred.clone()))
```

20 行はすべて `proof::closed` と `proof::nnf` の `#[cfg(test)] mod tests` の中である。テストのモジュールの外の行は無い。

## 計画からのずれと申し送り

- **`R/ClosedEvaluation.lean` の例**: このファイルには表の形の例が無い（定義と定理だけである）。文字列の `stringMember` の名前付きの例は `R/MembershipInferenceBoundary.lean` の `concatenation_member_contrast`（`"/a"` は真、`"/b"` は偽）と `length_model` にあり、その 2 行を表の行にした。依頼文の「`R/ClosedEvaluation.lean` の該当の例」と文書の食い違いとして報告する。
- **文字列からの `Member` の endpoint**: Lean の `parseTargetInput .endpoint` は `parseUrlTarget`（`urlAuthority`・`parseAuthority`）を要する。`types::scope` の既存の公開の解析には URL の authority を読む入口が無く、足すと `types::scope` の変更になるので、endpoint の字面は `None`（評価不能）のままにした。path と host は `scope::Path::parse`・`scope::HostTarget::parse` で Lean と同じ結果になることを確かめて実装した。endpoint の `None` は Lean より狭い側であり、受理を広げない。
- **位置の走査の順**: `assignment_sorts` の位置の並びは、処置の前は「後ろの Some の位置から」辿っていた。`WalkTask::Slots` は左から一組ずつ進むので訪問の順が変わる。代入は一つの変数に一つの項を対応させるので、`sorts.entries` の順が変わっても引く結果は変わらない。計上の記録の順は変わるが、この関数の使用数を条件にするテストは無い。
- **`same_closed_observation`**: `R/BuiltinSchema.lean` の定義は R20.14 の実装と一致しており、この単位では変えていない。R20.14 のテストが閉性・Float のビット列・符号の違う 0 を確かめている。
- **段**: 署名に段の指定が無いため、R20.14 と同じ `Phase::Search` のままである（signatures.md 第21節の 4 の申し送りを維持）。
- **残る仕事**: `eval_term_in` の位置の並び（`push_slot_tasks`）は、`Element` を位置ごとに組み立ての直前に数える別の形で、位置を先に積む点は残っている。R20.14 の点検が名指しした `extend(items.iter().flatten())` の形ではないため、この単位では変えていない。同じ計上の省略として直すかは、群 D・E の前に取りまとめが決めるのがよい。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 691 秒。
- 点検: R20.14 の点検で見つけた位置の数えずの積み（`pending.extend(...flatten())`）は、テストの外の `closed.rs` に残っていない。決まらない `Or` や評価できない範囲を真にする腕は無い。
- 取りまとめの判断（委任）: 文字列から対象を読む `Member` は、path と host を `scope::Path::parse`・`scope::HostTarget::parse` で読み、endpoint は `None`（Lean より狭い側）とした形を受け入れる。`types::scope` の解析が Lean の `parseTargetInput`（`TargetText.lean` 202 行目）と同じ集合を受けるかは、受理を広げうる点なので群 C の本レビューの重点に入れる。
- 完了条件の 5 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。`proof::closed` は `11 passed`。
- work: `scripts/check.sh --level work --base fb59ccb14a1904e746c71c901695542c0e7e40e2 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 155.85 秒（Lean の build と重なった）。lib は `1593 passed; 0 failed; 29 ignored`。
