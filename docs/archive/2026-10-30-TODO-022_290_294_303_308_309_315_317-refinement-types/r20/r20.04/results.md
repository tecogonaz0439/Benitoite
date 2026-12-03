# R20.04 項の手書きの走査と `ArgSlot` の sort

2026-11-13。基準 B_WORK は `fd74913707dae40cd5d4830cb60dfce9f1e4cdee`、ブランチは `m014/r20.04`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしておらず、コミット・checkout・branch・stash・reset を行っていない。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/types/refine.rs` | `Term` の 7 つの trait と `Drop` の手書きの実装、`Term` の `shift`・`bind`・`sort`・`check_references` の積み重ね化、`Pred` の `shift`・`bind`・`check_sorts` の積み重ね化、`SortCtx::arg_slot` の既定の実装、5 件のテスト（1837 行の追加、457 行の削除。最終 4309 行） |

触ったファイルは `crates/benitoite/src/types/refine.rs` だけである。署名の変更は、単位の節が指定した `SortCtx` の `arg_slot`（既定の実装を持つ）だけである。他の公開の型・構成子・関数の引数と戻り値は変えていない。

## 実装の概要

- `Term` の `Clone`・`PartialEq`・`Eq`・`PartialOrd`・`Ord`・`Hash`・`Debug` を導出から手書きへ移した。`Clone` と `Drop` は `TermBuildTask` と `take_term_children` で子を積み重ねへ移す。等号・順序・hash・`Debug` は、それぞれ待ちの並び（`Vec`）で子を辿る。`Debug` の書式は導出と同じにした（構成子の順、`Vec<Option<Term>>` の `[Some(..), None]`、struct の欄名、`Option` の `Some`）。hash は導出と同じく、構成子の番号を `isize`、`Vec` の長さを `usize`、`Option` の有無を `isize` で書く。
- `Term::shift`・`Term::bind`（内部の `bind_opt`）・`Term::sort`（内部の `sort_checked`）・`Term::check_references` を、子の項を積み重ねで辿る形にした。`bind` の位置の中の `None` の意味（列・対応・集合・データの位置では残し、位置の外では整数の 0）は変えていない。
- `Pred::shift`・`Pred::bind`・`Pred::check_sorts` を、`And`・`Or`・`Not` のすべてを一つの積み重ねで下りる形にした。再帰専用だった非公開の補助（`ChainFrame`・`chain_children`・`map_chain`・`bind_chain`・`check_chain`）と、`Term` 専用だった `shift_slots`・`bind_slots`・`check_slot_references` を消した。
- `SortCtx` に `arg_slot(&self, call: NodeId, index: u32) -> Option<Sort>` を既定 `None` で足した。`Term::sort` の `ArgSlot` の腕と `check_references` の `ArgSlot` の腕が、この関数を読む。既定の実装者（既存の型検査の文脈）の振る舞いは変わらない。
- この単位の関数は計上器を受け取らないので、steps の使用数は条件にしていない（signatures.md 第1.4節、所見17の②）。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `types::refine::tests::term_impls_match_derived` | `cargo test -p benitoite --lib -- --exact types::refine::tests::term_impls_match_derived` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.00s` | 0 |
| 2 | `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion`（通常） | `cargo test -p benitoite --lib -- --ignored --exact types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 1.26s` | 0 |
| 2 | 同上（gc-stress） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.03s` | 0 |
| 3 | `types::refine::tests::deep_negation_binds_and_sorts_without_recursion`（通常） | `cargo test -p benitoite --lib -- --ignored --exact types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 1.33s` | 0 |
| 3 | 同上（gc-stress） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.02s` | 0 |
| 4 | `types::refine::tests::arg_slot_sort_defaults_to_none` | `cargo test -p benitoite --lib -- --exact types::refine::tests::arg_slot_sort_defaults_to_none` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.00s` | 0 |
| 5 | `types::refine::tests::arg_slot_sort_is_read_from_context` | `cargo test -p benitoite --lib -- --exact types::refine::tests::arg_slot_sort_is_read_from_context` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.00s` | 0 |

長いテストの外側の時間は、通常の深い項が 8.06 秒（コンパイルを含む）、gc-stress の深い項が 6.74 秒（同）、通常の深い否定が 1.44 秒、gc-stress の深い否定が 0.12 秒だった。どちらも `#[ignore = "long: ..."]` を作るときに付けた。gc-stress では、深い項を 10,000 段、深い否定を 10,000 段に下げている。

「既存の `types::refine::tests` の全件が通る」は、`cargo test -p benitoite --lib types::refine` で確かめた。

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo test -p benitoite --lib types::refine` | `test result: ok. 17 passed; 0 failed; 2 ignored; 0 measured; 1554 filtered out; finished in 1.68s` | 0 | 1.79 秒 |

`term_impls_match_derived` は、書き換えの前に同じテストを走らせて `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 0.01s` を得た。書き換えの後も同じテストが通ることを上の表で確かめた。

## 表の形のテストの行

`term_impls_match_derived` の 20 行は次のとおりである。各行の `Term` の値と、同じ形を導出した `DerivedTerm` の値について、`Debug` の文字列と hash を比べた。さらに 20×20 の全対で `cmp`・`partial_cmp`・`==` を `DerivedTerm` の導出の結果と比べた。このテストは Lean の例の表ではないので、Lean の宣言名と証明書の入口は持たない。

| 行 | 構成子 | 値の要点 |
|---:|---|---|
| 1 | `Var` | `Bound(4)` |
| 2 | `Integer` | `i128::MIN` |
| 3 | `Character` | `'あ'` |
| 4 | `Float64` | NaN のビット列 `0x7ff8_0000_0000_0000` |
| 5 | `Float32` | `1.0` のビット列 `0x3f80_0000` |
| 6 | `Decimal` | `{ coefficient: 125, scale: 2 }` |
| 7 | `Boolean` | `true` |
| 8 | `Unit` | 単位 |
| 9 | `String` | `"text"` |
| 10 | `ListValue` | `[Some(Integer(1)), None]` |
| 11 | `BytesValue` | `[1, 2, 3]` |
| 12 | `MapValue` | 鍵 1 個、値 2 個（`None` を含む） |
| 13 | `SetValue` | `[Some(Integer(2)), None]` |
| 14 | `DataValue` | 束縛 `BindingId(51)`、欄 `[Some(Integer(1)), None]` |
| 15 | `TargetValue` | パス `/tmp` |
| 16 | `Field` | 射影と `Integer(1)` |
| 17 | `Measure` | `ListLength(Bound(0))` |
| 18 | `Add` | `Integer(1) + Integer(2)` |
| 19 | `Neg` | `-Integer(1)` |
| 20 | `Scale` | `7 * Integer(1)` |

`deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` は `Add` を 1,000,000 段（gc-stress では 10,000 段）入れ子にした項で、複製の一致、複製との `cmp` と `partial_cmp` の `Equal`、一段短い鎖との `Greater`、hash の一致、`Debug` の長さ（段の数以上、20 倍＋100 以下）、値の破棄を確かめる。

`deep_negation_binds_and_sorts_without_recursion` の行は次のとおりである。`Not` を 1,000,000 段（gc-stress では 10,000 段）重ね、各結果の `Not` の段数が元と同じであること、本体が期待の `Pred` と等しいこと、`check_sorts` が `Ok(())` になることを確かめる。

| 行 | 対象 | 期待の本体 |
|---:|---|---|
| 1 | 元の述語 | `Eq(Bound(0), Integer(1))` |
| 2 | `bind` の結果 | `Eq(Integer(42), Integer(1))` |
| 3 | `shift(1, 0)` の結果 | `Eq(Bound(1), Integer(1))` |

段の数の偶奇が結果の `Not` の段の数の偶奇と一致することも確かめる。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `term_impls_match_derived` | `Term` の手書きの `Clone`・等号・順序・hash・`Debug` が導出と同じ結果と書式になること | 構成子の順序や欄の順序を取り違える、`Vec<Option<Term>>` の長さ・`None`・`Some` を落とす、hash の構成子の番号や長さの書き方を変える、`Debug` の字面を変える | 既存の `handwritten_traits_agree_with_structural_order` は `Pred` の実装を浅い項で確かめるだけで、`Term` の 20 構成子を独立した導出の写しと比べていない | なし。テストの中だけに `DerivedTerm` を置き、公開の API は使うだけである |
| `deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `Add` の深い項の複製・等号・順序・hash・`Debug`・破棄が再帰せずに完遂すること | `Term` の trait を導出へ戻す、`Drop` を再帰にする、`Debug` や hash の走査で子を再帰で辿る（深い項でスタックを溢れさせる） | 既存の長いテスト `long_conjunction_is_walked_without_recursion` は `Pred` の `And` を扱うが、`Term` の `Add` の鎖と `Term` の破棄は通らない | なし。`Term` の公開の関数とテストの中の `hash_of` だけを使う |
| `deep_negation_binds_and_sorts_without_recursion` | `Not` の深い述語の `bind`・`shift`・`check_sorts` が再帰せず、段数と本体を保つこと | `Pred` の `Not` の腕を再帰へ戻す、`bind` で `Not` を落とす、`check_sorts` で `Not` を辿らない、`shift` で番号を移し違える | 既存の長いテストは `And` の連なりだけで、`Not` の鎖を通らない。`shift_then_bind_matches_lean_predbind_examples` は浅い `Not` を一件だけ確かめる | なし。`SortCtx` と `ValueEnv` の公開の契約だけを使う |
| `arg_slot_sort_defaults_to_none` | `SortCtx::arg_slot` の既定が `None` で、`Term::sort` と `check_references` の両方が `ArgSlot` を `UnboundVar` として断ること | 既定を `Some` にする、`ArgSlot` を未知の sort として受理する、`check_references` だけ古い腕を残す | `ArgSlot` の sort を確かめる既存のテストは無く、従来は常に `UnboundVar` だった | なし。既定の実装を持つ `SortCtx` を使う |
| `arg_slot_sort_is_read_from_context` | `arg_slot` を実装した文脈で、直接の `ArgSlot` と列・データの位置の中の `ArgSlot` の両方の sort を引けること | `arg_slot` を読まない、呼び出し又は位置の取り違え、位置の中の参照検査だけ読まない | 既定の `None` を確かめるテストはあるが、`Some` を返す文脈の経路は無い | なし。テストの中の `ArgSlotCtx` が trait を実装するだけで、本番の差し込み口を足していない |

5 件は独立した契約を一つずつ持つ。`term_impls_match_derived` は表の形の主となるテストで、深い項の 2 件は大きさそのものの契約、`ArgSlot` の 2 件は既定と文脈からの読み出しの契約である。テストのためだけの本番の公開の範囲・フラグ・ラッパーは無い。

## 共通の指示 9 の grep

指定されたコマンドは次である。33 行が一致し、終了 0 だった。

```text
$ git diff fd74913707dae40cd5d4830cb60dfce9f1e4cdee -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+                    Term::Var(value) => terms.push(Term::Var(value.clone())),
+                    Term::TargetValue(value) => terms.push(Term::TargetValue(value.clone())),
+                    Some(term) => terms.push(Term::Field(reference.clone(), Box::new(term))),
+                    Some(term) => terms.push(Term::Measure(measure.clone(), Box::new(term))),
+                    | Term::TargetValue(_) => terms.push(term.clone()),
+                    terms.push(Term::Field(reference.clone(), Box::new(term)));
+                    terms.push(Term::Measure(measure.clone(), Box::new(term)));
+                    | Term::TargetValue(_) => results.push(Some(term.clone())),
+                    results.push(Some(Term::Field(reference.clone(), Box::new(term))));
+                    results.push(Some(Term::Measure(measure.clone(), Box::new(term))));
+                Task::Field(reference) => sorts.push(reference.result.clone()),
+                        sort: sort.clone(),
+                        op: op.clone(),
+                        width: width.clone(),
+                        class: class.clone(),
+                        range: range.clone(),
+                        sort: sort.clone(),
+                        op: op.clone(),
+                        width: width.clone(),
+                        class: class.clone(),
+                        range: range.clone(),
+                            sort: sort.clone(),
+                            op: op.clone(),
+                    left.expect_sort(sort.clone(), ctx)?;
+                    right.expect_sort(sort.clone(), ctx)?;
+            Term::Var(value) => DerivedTerm::Var(value.clone()),
+            Term::TargetValue(value) => DerivedTerm::TargetValue(value.clone()),
+                DerivedTerm::Field(reference.clone(), Box::new(derived_term(receiver)))
+                DerivedTerm::Measure(measure.clone(), Box::new(derived_term(argument)))
+            assert_eq!(term.clone().cmp(term), Ordering::Equal);
+        let cloned = original.clone();
+                Some(self.sort.clone())
+        let snapshot = Term::ListValue(vec![Some(term.clone())]);
```

テストのモジュールの外の行（`types/refine.rs` の 315〜2625 行）の理由は次のとおりである。テストのモジュールの中の行（2922〜3895 行）は、テストの期待と準備のための複製である。

| 行 | 行の内容 | 理由 |
|---:|---|---|
| 315 | `Term::Var(value) => terms.push(Term::Var(value.clone()))` | `TermVar` は項の子を持たない葉で、複製するだけである |
| 350 | `Term::TargetValue(value) => terms.push(Term::TargetValue(value.clone()))` | `scope::Target` は項の子を持たない葉で、複製するだけである |
| 383 | `Some(term) => terms.push(Term::Field(reference.clone(), Box::new(term)))` | `FieldRef` は項の子を持たない射影の情報で、組み直しに複製が要る |
| 387 | `Some(term) => terms.push(Term::Measure(measure.clone(), Box::new(term)))` | `Measure` は項の子を持たない葉で、組み直しに複製が要る |
| 1911 | `\| Term::TargetValue(_) => terms.push(term.clone())` | `shift` が変えない葉の項をそのまま写すためである（子の項を持たない葉だけを通る） |
| 1962 | `terms.push(Term::Field(reference.clone(), Box::new(term)));` | `shift` の組み直しで `FieldRef` を写すためである |
| 1966 | `terms.push(Term::Measure(measure.clone(), Box::new(term)));` | `shift` の組み直しで `Measure` を写すためである |
| 2080 | `\| Term::TargetValue(_) => results.push(Some(term.clone()))` | `bind_opt` が変えない葉の項をそのまま写すためである |
| 2165 | `results.push(Some(Term::Field(reference.clone(), Box::new(term))));` | `bind_opt` の組み直しで `FieldRef` を写すためである |
| 2169 | `results.push(Some(Term::Measure(measure.clone(), Box::new(term))));` | `bind_opt` の組み直しで `Measure` を写すためである |
| 2305 | `Task::Field(reference) => sorts.push(reference.result.clone())` | 射影の結果の `Sort` は項の子を持たない葉で、返すために複製する |
| 2431 | `sort: sort.clone()` | `Pred::shift` の `Compare` の `Sort` は葉で、組み直しに複製する |
| 2432 | `op: op.clone()` | `Comparison` は葉で、組み直しに複製する |
| 2441 | `width: width.clone()` | `FloatWidth` は葉で、組み直しに複製する |
| 2442 | `class: class.clone()` | `FloatClass` は葉で、組み直しに複製する |
| 2456 | `range: range.clone()` | `scope::Range` は葉で、組み直しに複製する |
| 2530 | `sort: sort.clone()` | `Pred::bind` の `Compare` の `Sort` は葉で、組み直しに複製する |
| 2531 | `op: op.clone()` | `Comparison` は葉で、組み直しに複製する |
| 2540 | `width: width.clone()` | `FloatWidth` は葉で、組み直しに複製する |
| 2541 | `class: class.clone()` | `FloatClass` は葉で、組み直しに複製する |
| 2555 | `range: range.clone()` | `scope::Range` は葉で、組み直しに複製する |
| 2620 | `sort: sort.clone()` | 比較を断る `ComparisonNotAllowed` の `Sort` を写すためである |
| 2621 | `op: op.clone()` | 同じ誤りの `Comparison` を写すためである |
| 2624 | `left.expect_sort(sort.clone(), ctx)?` | 左辺の期待の `Sort` は葉で、両辺に同じ値を渡すためである |
| 2625 | `right.expect_sort(sort.clone(), ctx)?` | 右辺の期待の `Sort` は葉で、両辺に同じ値を渡すためである |

`.unwrap()`・`.expect(`・`as` の数値変換は、テストのモジュールの外にも中にも無い。

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s` | 0 | 0.20 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s` | 0 | 0.21 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | 3.12 秒 |

`cargo fmt --all -- --check` は、途中で `cargo fmt --all` を一度実行して整形した後に実行した。追加の確認として `cargo test -p benitoite --lib` を走らせ、`test result: ok. 1549 passed; 0 failed; 24 ignored; 0 measured; 0 filtered out; finished in 85.26s`（外側 85.38 秒）を得た。この全件の実行は単位の完了条件ではない。

## 計画からのずれと申し送り

1. 単位の節の完了条件と手順はそのまま満たした。`Term` の trait の実装は `Pred` の実装と同じファイルに置き、非公開の補助（待ちの型と関数）だけを足した。公開の型・構成子・関数の署名は、単位の節が指定した `SortCtx::arg_slot` 以外は変えていない。
2. `Pred` の再帰専用の補助（`ChainFrame`・`chain_children`・`map_chain`・`bind_chain`・`check_chain`）と、`Term` 専用の補助（`shift_slots`・`bind_slots`・`check_slot_references`）を消した。これは `refine.rs` の中の非公開の整理で、触るファイルの範囲を出ていない。
3. `deep_negation_binds_and_sorts_without_recursion` の `check_sorts` は、`shift(1, 0)` の結果が `Bound(1)` を持つため、文脈に二つの整数の束縛を置いた。段数と本体の期待は変えていない。
4. 深い項と深い否定は、通常の 1,000,000 段と gc-stress の 10,000 段の両方で、数十秒以内に終わった。通常の深い項の外側の時間は 8.06 秒、gc-stress は 6.74 秒（どちらもコンパイルを含む）だった。計画の見込み（60〜90 分）を超えていない。
5. 共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）は取りまとめが行う。この単位では実行していない。取り込みの前に、`cargo test -p benitoite --lib types::refine` と上の完全名、`cargo build`・`cargo clippy`・`cargo fmt --check` を再実行してほしい。
6. 申し送り: `Term` に `Drop` を足したので、`Term` の欄を値で取り出すコードはコンパイルできなくなる。この作業ディレクトリの lib 全件（1549 passed）と全ターゲットのビルドは通っており、`refine.rs` の外にその形は無かった。後の単位で `Term` を分解するコードを足すときは、参照で読む形にする必要がある。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 1,160 秒。
- 点検: `term_impls_match_derived` は、書き換える前の導出を持つ写しの型 `DerivedTerm`（構成子の並びは `Term` と同じ）をテストの中に置き、20 構成子の全ての組で等号・順序・hash・`Debug` の文字列を比べる。期待を実装の出力に合わせた形ではない。`SortCtx::arg_slot` は既定 `None` で、`Term::sort` と `check_references` の両方の経路が読む。既定の文脈の振る舞いは変わらない。
- 完了条件: 3 件を `--exact` で、長いテスト 2 件を `--ignored --exact`（1.24 秒・1.31 秒）と gc-stress の構成（0.02 秒・0.01 秒）で実行し直し、各 `test result: ok. 1 passed` を得た。`cargo test -p benitoite --lib types::refine` は `17 passed; 0 failed; 2 ignored`。
- work: `scripts/check.sh --level work --base fd74913707dae40cd5d4830cb60dfce9f1e4cdee --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`。終了 0、外側の時間 408.93 秒。lib は `1549 passed; 0 failed; 24 ignored`、統合テスト 5 本は全て通過、release_stack は `10 passed`。
- stack_probe（`--release`、`measure <形> max all`）: `list-type,all,997,819200,1622016,1608`、`function-type,all,997,491520,983040,985`、`refinement-predicate,all,993,49152,81920,65`。基準 `fd7491370` でも同じ値だった。`refined-type` は検査の段で E0208（型の入れ子の上限 1000）で終了 2 になる。基準 `fd7491370` でも同じく終了 2 なので、この単位の退行ではない。R10a.12 で測ったのは `parse` の段だけで、形 `refined-type` の深さの式 `n + 3` が検査の段の型の入れ子の数え方と合っていない。形の直しは .43（段の最後の stack_probe）の取りまとめへ申し送る。
- 反例の台本（`r10a/r10a-stage-fix/sweep/run.sh`、87 件）: `misses=0`。
