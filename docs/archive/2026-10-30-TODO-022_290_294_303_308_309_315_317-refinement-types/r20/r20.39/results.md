# R20.39 葉の問い合わせの写しの結果

## 基準

- 基準のコミット（B_WORK）: `6d7374092e45f946cb7779d14f5f5194abfe01ed`
- 作業ブランチ: `m014/r20.39`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff`・`git show` を使った。
- 変えたファイル:
  - `crates/benitoite/src/typeck/refine_query.rs`（77 行 → 290 行）
  - `crates/benitoite/src/typeck/tests/refine_query.rs`（136 行 → 469 行）
  - `crates/benitoite/examples/wit_transfer_cost.rs`（+2 行。触るファイルの外。ずれ 1 を見よ）
- 変えたファイルの SHA-256（作業末）:
  - `src/typeck/refine_query.rs`: `e4475427530702dfcd467a087780507a3b0048d677289915983b39ed42c297e6`
  - `src/typeck/tests/refine_query.rs`: `a1856d5f46dfd11c0bbe8a384af66263e15bff6bda1a6888b95ae6f1c07bd336`
  - `examples/wit_transfer_cost.rs`: `b665a3c210409ccbc5de1a0f9065c23cfb56af46125e4dc4c6f3d6094486338a`
- 触っていないファイル: `src/proof/`（群 F の処置の確認が並行しているため読むだけ）、`src/typeck/mod.rs`、`src/typeck/decls.rs`、`src/types/refine.rs`。

## 実装の概要

`typeck::refine_query` に `QueryShape` と `leaf_query` を足した。`carrier_facts`・`assume` は .38 のまま変えていない。

- `leaf_query` は `RefineOutcome.to` が `Ty::Refined(T{v | q})` のときだけ葉を作る。`to` が篩型でなければ `NoRefinement` を返す。
- 値の型 `from` が基の型 `T` と構造まで等しければ導入（Lean の `introduce`）の葉、`from` が同じ基 `T` の篩型 `T{v | p}` なら篩どうしの含意（Lean の `refine`）の葉である。それ以外は頂上の構成子だけを比べず `NeedsDecomposition` を返す。基の型の比較は `Ty` 全体の等号で行う（型引数・関数型・データ型の中まで比べる）。
- 前提は Lean の `assumptions Γ Φ a = a.assume ++ (Γ.facts ++ Φ).map Pred.lift` に合わせる。`introduce` は `assume(a)`、`refine` は `p :: assume(a)`。その後に文脈の節を内側から順に、各節の型の `assume` の自己（番号 0）をその節の値の変数（`Binding` は `TermVar::Local(binding)`、`Arg` は `TermVar::ArgSlot { call, index }`）へ開いたものを並べ、最後に事実の節 `Fact` を `Pred::lift`（`shift(1, 0)`）して並べる。文脈の型の値域の事実と篩は一つも捨てない。
- sort の表には、値の自己 `Bound(0)`（基の型の sort）、各 `Binding` の `Local(binding)`、各 `Arg` の `ArgSlot { call, index }` を入れる。`ArgSlot` の sort はこれで `SortCtx::arg_slot` から引ける（.04 の既定の実装ではなく、`VarSorts` の表が答える）。
- 文脈の型の自己を開いた後に `TermVar::Bound` が残る形は、その型の外側の値（型の中の束縛の番号）を指す。この写しは文脈の節と型の中の番号の対応を持たないので、別の値へ読み替えず `QueryError::OpenContext` を返す（署名の `OpenContext` の説明と同じ条件）。
- `has_bound_var` は述語と項を明示の積み重ねで辿る。`push_slots` は位置の並びを先頭から辿り、`None` の位置も飛ばさずに次へ進む。

## 完了条件

### 1. `typeck::tests::refine_query::annotation_obligation_becomes_query`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::annotation_obligation_becomes_query

running 1 test
test typeck::tests::refine_query::annotation_obligation_becomes_query ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

導入の行では、前提の完全な並び（値域の事実 → 文脈の型の値域の事実 → 文脈の型の篩 → 事実の節）と、結論と、`Bound(0)`・`Local(binding)` の sort を比べる。篩どうしの含意の行では、内側の篩が前提の先頭に来ることを比べる。

### 2. `typeck::tests::refine_query::carrier_facts_bound_integer8`（O137）

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::carrier_facts_bound_integer8

running 1 test
test typeck::tests::refine_query::carrier_facts_bound_integer8 ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

表の行は二行である。各行は Lean の宣言と比べ、入口は `decide`（`crate::proof::decide`）である。`Certificate.check`・`CertificateKernel.check` はこの段では呼ばない（問い合わせの sort の検査と探索は `decide` が行う）。

| # | 値の型 | 結論 | 期待 | 比べる Lean の宣言 | 入口 |
|---:|---|---|---|---|---|
| 1 | `Integer8` | `v < 128` | `Proved` | `Ty.carrierFacts`（`R/Context.lean`）と `Ty.LeQ.introduce`（`R/Le.lean`） | `decide` |
| 2 | `Integer8` | `v < 127` | `Refuted`（反例 `127`） | 同上 | `decide` |

### 3. `typeck::tests::refine_query::argument_slot_context_is_sorted`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::argument_slot_context_is_sorted

running 1 test
test typeck::tests::refine_query::argument_slot_context_is_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

二つの `OutCtxEntry::Arg` の sort を `VarSorts` から引き、結論 `arg0 < arg1` を `decide` が `Proved` にすることまで確かめる。`arg_slot` の sort を入れなければ `decide` は `QueryError::IllSorted` を返す。

### 4. `typeck::tests::refine_query::structured_target_needs_decomposition`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::structured_target_needs_decomposition

running 1 test
test typeck::tests::refine_query::structured_target_needs_decomposition ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

四行の表である。(1) `List[Integer8{v | 0 < v}]` から `List[Integer8]` の篩へ、(2) データ型の型引数が違う形、(3) 関数型の引数が違う形は `NeedsDecomposition`。(4) 対照として、基の型が構造まで等しいデータ型は `Leaf`（`introduce`）。

### 5. `typeck::tests::refine_query::unrefined_target_is_not_a_query`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::unrefined_target_is_not_a_query

running 1 test
test typeck::tests::refine_query::unrefined_target_is_not_a_query ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

三行の表（`Integer`→`Integer`、`Integer`→`List[Integer]`、`Integer{v | p}`→`Integer`）で `NoRefinement` を返すことを確かめる。

### 追加したテスト（完了条件の一覧には無い）

- `typeck::tests::refine_query::typeck_outcome_becomes_query`。`TypeckOutput.refine_obligations` の実際の義務（`function f(x: Integer) -> Integer{v | 0 < v}` の `return x`）を読み、`leaf_query` が `Leaf` を返し、前提が値域の事実・文脈の値の値域の事実・`True` の順になることを確かめる。detail.md 第2.3節の「`TypeckOutput.refine_obligations` を読むテストから呼ぶ」に合わせた。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::typeck_outcome_becomes_query

running 1 test
test typeck::tests::refine_query::typeck_outcome_becomes_query ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.07s
```

- `typeck::tests::refine_query::open_context_is_rejected`。文脈の型の篩が自身以外の束縛の番号（`Bound(1)`）を指すとき、`QueryError::OpenContext` を返すことを確かめる。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::open_context_is_rejected

running 1 test
test typeck::tests::refine_query::open_context_is_rejected ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1733 filtered out; finished in 0.00s
```

## 途中の検査

```text
$ cargo test -p benitoite --lib typeck::tests::refine_query

running 9 tests
test typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves ... ok
test typeck::tests::refine_query::carrier_facts_match_lean ... ok
test typeck::tests::refine_query::unrefined_target_is_not_a_query ... ok
test typeck::tests::refine_query::structured_target_needs_decomposition ... ok
test typeck::tests::refine_query::annotation_obligation_becomes_query ... ok
test typeck::tests::refine_query::open_context_is_rejected ... ok
test typeck::tests::refine_query::argument_slot_context_is_sorted ... ok
test typeck::tests::refine_query::carrier_facts_bound_integer8 ... ok
test typeck::tests::refine_query::typeck_outcome_becomes_query ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1725 filtered out; finished in 0.07s
```

長いテスト（`#[ignore = "long: ..."]`）は作っていない。`gc-stress` の構成で大きさを下げるテストも無い。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.13s
exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
exit=0
```

```text
$ cargo fmt --all -- --check
（出力なし）
fmt_exit=0
```

作業末の work（detail.md 第7節）は取りまとめが行う。この単位では、変更が他の lib のテストを壊していないことを確かめるために `cargo test -p benitoite --lib` を一度だけ追加で走らせた（作業末の work の代わりではない）。

```text
$ cargo test -p benitoite --lib
test result: ok. 1702 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 86.88s
```

## test-audit の作成時の関門

問いは `.claude/skills/test-audit/SKILL.md` の「作成時の関門」の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `annotation_obligation_becomes_query`: `leaf_query` が `assumptions Γ Φ a` の並び（値域の事実 → 文脈の型の値域の事実と篩 → 事実の節）と結論を作る契約。`refine` の葉では内側の篩が先頭に来る契約。
   - `carrier_facts_bound_integer8`: `Integer8` の値域の事実を前提に入れたときに `v < 128` が証明でき、`v < 127` が反例 `127` を持つ契約（Lean の `Ty.carrierFacts` と `Ty.LeQ.introduce`）。
   - `argument_slot_context_is_sorted`: 文脈の `Arg` の型の sort が `SortCtx::arg_slot` から引ける契約。引けなければ `decide` は `IllSorted` で断る。
   - `structured_target_needs_decomposition`: 基の型が違う構造（型引数の中の篩・データ型・関数型）を、頂上の構成子だけを比べて受理しない契約。
   - `unrefined_target_is_not_a_query`: 行き先が篩型でない義務は問い合わせにしない契約。
   - `typeck_outcome_becomes_query`: `TypeckOutput.refine_obligations` の実際の義務が問い合わせになる契約。
   - `open_context_is_rejected`: 文脈の型の篩に自身以外の束縛の番号が残る形を、読み替えずに断る契約。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 文脈の型の値域の事実・篩を前提から落とす、`Fact` を `Pred::lift` しない、前提の順を入れ替える（1・追加の統合テスト）。
   - `carrier_facts` を前提に足さない、`Integer8` の上下端を取り違える（2）。
   - `Arg` の sort を `VarSorts` に入れない、`arg_slot` の引き当てを `Local` へ取り違える（3）。
   - 基の型を頂上の構成子だけで比べる、`from` の篩を前提から落とす（1・4）。
   - 行き先の篩の有無の判定を逆にする（5）。
   - `Bound` の残りを別の値へ読み替える（追加の `open_context_is_rejected`）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** .38 のテストは `carrier_facts`・`assume` の出力だけを比べ、`leaf_query` は存在しなかった。型検査の統合テストは E0473 の診断だけを見ており、問い合わせの前提・結論・sort の形は見ない。同じ契約を同じ呼び出しで繰り返すテストは無く、五つの完了条件はそれぞれ別の契約（並び、値域の事実、sort、分解、篩の有無）に対応する。追加の統合テストは、手作りの `RefineOutcome` と実際の `TypeckOutput.refine_obligations` の二つの境界を持ち、片方だけでは届かない危険（型検査の写しが実際の義務で崩れる）を確かめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要しない。テストは `leaf_query`・`decide`・`SortCtx` の既存の公開の入口だけを使い、フラグ・ラッパー・テスト専用の引数を足していない。`check_files` は既存のテスト補助である。

## 共通の指示の 9 の grep

```text
$ git diff 6d7374092e45f946cb7779d14f5f5194abfe01ed -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+        premises.push(pred.clone());
+                open_facts(ty, &Term::Var(var.clone()), &mut premises)?;
+                open_facts(ty, &Term::Var(var.clone()), &mut premises)?;
+        goal: goal.clone(),
+            images: vec![Some(var.clone())],
+        base.clone(),
+        refined(base.clone(), goal.clone()),
+    .unwrap();
+        refined(base.clone(), inner.clone()),
+        refined(base.clone(), goal.clone()),
+    .unwrap();
+            base.clone(),
+            refined(base.clone(), goal.clone()),
+        .unwrap();
+        let result = decide(&query, StepLimit::default_limit()).unwrap();
+        base.clone(),
+        refined(base.clone(), Pred::Lt(first.clone(), second.clone())),
+                ty: refined(builtin(B::INTEGER8), Pred::Lt(self_var(), second.clone())),
+    .unwrap();
+    let result = decide(&query, StepLimit::default_limit()).unwrap();
+            refined(list(builtin(B::INTEGER8)), pred.clone()),
+            refined(data(BindingId(3), vec![builtin(B::INTEGER)]), pred.clone()),
+                pred.clone(),
+        match leaf_query(&outcome(from.clone(), to, Vec::new())) {
+            leaf_query(&outcome(from, to, Vec::new())).unwrap(),
+            base.clone(),
+        refined(base.clone(), Pred::Lt(Term::Integer(0), self_var()))
+    let shape = leaf_query(outcome).unwrap();
```

`as` の数値の変換と `.expect()` は 0 行である。テストのモジュールの外の行は次の五つで、いずれも `&RefineOutcome` から所有の `LogicQuery` を作るための複製である。`leaf_query` は型検査の側にあり、署名の第1.3節の計上の規則は `proof` の関数に当たる。問い合わせを作る仕事は判定の手続きの外で steps に数えない（signatures.md 第19節）。

- `src/typeck/refine_query.rs:143` `premises.push(pred.clone())`: `from` の篩 `p` は共有の参照の先にあり、`LogicQuery.premises` は所有の値を要する。
- `src/typeck/refine_query.rs:158`・`:170` `Term::Var(var.clone())`: 節の値の変数を、開く自己の項と `VarSorts` の鍵の両方に使う。
- `src/typeck/refine_query.rs:191` `goal: goal.clone()`: `LogicQuery.goal` は所有の値を要する。
- `src/typeck/refine_query.rs:208` `Some(var.clone())`: `ValueEnv` の像に変数の項を渡す。

## 計画からのずれと申し送り

1. **触るファイルの外の変更（`examples/wit_transfer_cost.rs`）**: 署名が `leaf_query` の戻り値を `crate::proof::query::QueryError`、`QueryShape::Leaf` の欄を `LogicQuery` に固定したため、`typeck` が `crate::proof` に依存するようになった。この例は `#[path]` で `typeck/mod.rs` を読み込むが `proof` を読み込んでいなかったので、`#[path = "../src/proof/mod.rs"] pub mod proof;` の 2 行を足した。この例の挙動は変えていない（モジュールをコンパイルするだけ）。他の例・テストで `typeck` を単独に読み込むものは無い（`grep` で確かめた）。取りまとめで不要なら戻してよいが、戻すと `cargo build --all-targets` が `cannot find proof in crate` で落ちる。
2. **`#[allow(clippy::large_enum_variant)]` を `QueryShape` に足した**: `QueryShape::Leaf(LogicQuery)` は 208 バイトで、他の二つの構成子はデータを持たないため、clippy が `large_enum_variant` を出す。署名の構成子と欄を変えずに通すには、この許可しかなかった。AGENTS.md の「`#[allow]` を書いてよい箇所」の表には無いので、取りまとめの判断が要る。案は (a) 表にこの行を足す、(b) 署名を `Leaf(Box<LogicQuery>)` へ変える、(c) `LogicQuery` の `VarSorts` を箱に入れて小さくする、の三つである。この単位では署名を変えない規則に従い、許可を置いた。
3. **文書の食い違い（detail.md 第2.1節の行 21）**: detail.md は「写しは頂上が篩を持たない・基の型が一致しない形を `QueryShape::NeedsDecomposition` で返し」と書くが、signatures.md 第19節は `NoRefinement` を「行き先が篩を持たない（義務ではない）」と定義し、units.md の完了条件 `unrefined_target_is_not_a_query` もその名のとおりである。units.md・signatures.md を正とし、`to` が篩型でなければ `NoRefinement` を返した。detail.md の処置を取りまとめへ申し送る。
4. **文脈の変数の対応（設計判断）**: `OutCtxEntry` は本体の局所と関数の引数を区別せず、`Ty` の述語は本体の注釈では `TermVar::Local`、呼び出しの具体化では `TermVar::ArgSlot` で値を指す。そこで、文脈の型の自己は節の値の変数（`Local(binding)`・`ArgSlot`）へ開き、残った `Bound` は `OpenContext` として断る。Lean の `Ctx.facts` のように文脈の位置 `i` を `Bound(i)` へ開く形は、`Ty` の束縛の番号が型レベルの値（局所を数えない）であるため、この写しだけでは対応を復元できない。この判断により、文脈の型の篩が外側の型レベルの値を `Bound` で指す義務（依存する引数の型など）は `leaf_query` では扱えず、`OpenContext` になる。R10b が呼ぶ前に記号の変数へ置き換えるか、`RefineOutcome.ctx` に区別を足す必要がある。申し送る。
5. **`Fact` の `Pred.lift`**: Lean の `assumptions` に合わせて `shift(1, 0)` した。現在の型検査は `Fact(True)` しか作らないので結果は変わらない。`Bound` を含む事実を R10b が作る場合、その番号の sort はこの写しが持たないため `decide` が `IllSorted` で断る（受理しない）。申し送る。
6. **篩どうしの含意の葉**: `from` が同じ基の篩型のとき、Lean の `refine` に合わせて内側の篩 `p` を前提の先頭に置いた。detail.md の「どの葉を `introduce`・`refine` にするかの選択」は R10b の仕事であり、R10b が `p` を別に扱うならこの並びを見直すことになる。申し送る。
7. **構造が等しい基の受理**: 基の型が構造まで等しいデータ型・関数型は `Leaf` にした（`introduce` の `a ≤ a` は反射）。「頂上だけを比べて受理する」ことはしていない。`structured_target_needs_decomposition` の対照の行で境界を固定した。
8. **`function_limit` は未実装**: 署名の第19節にあるが、units.md の並びでは単位 .40 が完成させる。この単位では触っていない。
9. **`src/proof/` は変えていない**: 群 F の処置の確認が並行しているため。
10. **`cargo fmt`**: `cargo fmt --all` を実行した。差分が出たのはこの単位で変えた二つのファイルだけだった（`git status` で確かめた）。

## 処置（2026-11-14）

ずれ 2 を、`#[allow(clippy::large_enum_variant)]` を置かずに通す形へ直した。ずれ 3（detail.md の食い違い）は取りまとめが直したので触っていない。

- `crates/benitoite/src/typeck/refine_query.rs`: `QueryShape::Leaf` の欄を `Leaf(Box<LogicQuery>)` に変え、`#[allow(clippy::large_enum_variant)]` とその理由のコメントを消した。`leaf_query` は `QueryShape::Leaf(Box::new(LogicQuery { ... }))` を返す。箱の確保は、問い合わせという要素を作る仕事の一部として既存の計上の扱い（作る要素の生成を数える。signatures.md 第1.3節の 4）に従う。この写しは判定の手続きの外にあり steps を数えない（モジュールの冒頭）。
- `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md` 第19節: `Leaf(crate::proof::query::LogicQuery)` を `Leaf(Box<crate::proof::query::LogicQuery>)` に直し、その行の後に「2026-11-14、R20.39 のずれ 2 の取りまとめの判断: clippy の large_enum_variant を許可せずに通すため箱に入れた」の注記を足した。
- テストと呼ぶ側: `crates/benitoite/src/typeck/tests/refine_query.rs` の `QueryShape::Leaf(query)` の `query` は `Box<LogicQuery>` になった。`decide` へ渡す二箇所を `decide(query.as_ref(), ...)` にして、箱の中の `LogicQuery` を明示して渡す。`query.premises`・`query.goal`・`query.sorts` の読みは箱の自動の参照外しでそのまま通る。`leaf_query`・`QueryShape` を呼ぶ・作る箇所はこのテストの外に無い（`git grep` で確かめた）。
- 変えたファイルの SHA-256（処置の後）:
  - `crates/benitoite/src/typeck/refine_query.rs`: `aee9648b75a940a036b62aa010f9ddabdaabf96d8da10c60c22253f29f6cf375`
  - `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md`: `f1cf1bfae636cb1f2300e7531ad00496b9c74b9e75348393d238de9364c6b809`

### 各コマンドの出力

```text
$ cargo test -p benitoite --lib typeck::tests::refine_query

   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 10.84s
     Running unittests src/lib.rs (target/debug/deps/benitoite-d363d81c5cb1e143)

running 9 tests
test typeck::tests::refine_query::unrefined_target_is_not_a_query ... ok
test typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves ... ok
test typeck::tests::refine_query::carrier_facts_match_lean ... ok
test typeck::tests::refine_query::annotation_obligation_becomes_query ... ok
test typeck::tests::refine_query::structured_target_needs_decomposition ... ok
test typeck::tests::refine_query::open_context_is_rejected ... ok
test typeck::tests::refine_query::argument_slot_context_is_sorted ... ok
test typeck::tests::refine_query::carrier_facts_bound_integer8 ... ok
test typeck::tests::refine_query::typeck_outcome_becomes_query ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1725 filtered out; finished in 0.10s
test_exit=0
```

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
build_exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.18s
clippy_exit=0
```

```text
$ cargo fmt --all -- --check
（出力なし）
fmt_exit=0
```

```text
$ git grep -n 'large_enum_variant' crates/
（0 件。終了状態 1）
```


## 取りまとめの判断と作業末の検査

- ずれ 2: `AGENTS.md` の許可の表を広げず、`QueryShape::Leaf` を箱に入れて許可を消した（上の「処置」の節）。ずれ 3: signatures.md 第19節を正とし、detail.md の R10b の行の文を直した（設計者の不在中の委任により推す案で決めた）。ずれ 4（外側の型レベルの値を `Bound` で指す義務）は R10b へ申し送る。
- work: `scripts/check.sh --level work --base 6d7374092e45f946cb7779d14f5f5194abfe01ed --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 本体 1,203 秒（出力 111,262）、処置 179 秒（出力 16,014）。
