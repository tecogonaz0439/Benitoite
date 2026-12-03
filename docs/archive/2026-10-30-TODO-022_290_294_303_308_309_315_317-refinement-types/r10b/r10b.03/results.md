# R10b.03 二つの問い合わせと葉の位置の型 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.03`、基準 B_WORK は
`1d9f295fd6b84bdb469fbbea1e2f00a5ca8a9214`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff` は読むだけに使った。

## 1. 読んだもの

- `r10b/detail.md` 第4.0節・第5.2節・第7節、`r10b/units.md` の冒頭と R10b.03 の節、
  `r10b/signatures.md` 第5節・第6節・第9節。
- `r20/signatures.md` 第19節、`src/typeck/refine_query.rs` の `leaf_query`・`open_facts`・
  `has_bound_var`、`src/typeck/tests/refine_query.rs` の `leaf_query` の試験の全行。
- `L/Le.lean` の `assumptions`・`Ty.LeQ.refine`・`Ty.LeQ.introduce`・`TelLe.param`、
  `L/Context.lean` の `Ctx`・`Ctx.facts`・`Ctx.extend`・`Pred.Sorted`、
  `L/VarianceSyntax.lean` の `Variance`・`Polarity`・`flip`・`compose`・`accepts`、
  `S/CheckInferCertificates.lean` の `leFuel`・`telescopeFuel`・`inferArg`、
  `S/CheckInfer.lean` の `coerceExpr`（`E_Refine` の `logicProof certs (Γ.facts ++ Φ) path 0
  (p.open t)`）。
- `src/types/mod.rs` の `Ty::shift_values`・`Ty::bind_values`・`FnTy::is_dependent`、
  `src/types/refine.rs` の `ValueEnv`・`Term::bind`・`Pred::bind`・`Pred::open`、
  `src/proof/query.rs` の `LogicQuery`・`VarSorts`・`QueryError`。

## 2. 変えたファイル

`git diff --numstat 1d9f295fd6b84bdb469fbbea1e2f00a5ca8a9214 -- crates/benitoite/src` の
出力（新規の三ファイルは未追跡なので含まれない）。

```text
1	0	crates/benitoite/src/typeck/mod.rs
207	9	crates/benitoite/src/typeck/refine_query.rs
1	0	crates/benitoite/src/typeck/tests.rs
339	9	crates/benitoite/src/typeck/tests/refine_query.rs
1	0	crates/benitoite/src/types/mod.rs
```

新規: `src/types/variance.rs`（138 行）、`src/typeck/refine_check.rs`（45 行）、
`src/typeck/tests/refine_check.rs`（90 行）。

| ファイル | 変えたこと |
|---|---|
| `src/types/variance.rs`（新） | `Variance`・`Polarity` と `flip`・`compose`・`accepts`（signatures.md 第9節）。Lean の `L/VarianceSyntax.lean` の写し。`mod tests` に完了条件の表の試験を置いた。 |
| `src/types/mod.rs` | `pub mod variance;` を一行足した。 |
| `src/typeck/refine_check.rs`（新） | `LeafKind`・`SubtypeSite`・`Mismatch` を宣言した（signatures.md 第5節）。この単位は型の宣言だけで、`decompose`・`builtin_variances` は .07 が足す。 |
| `src/typeck/mod.rs` | `pub mod refine_check;` を一行足した。 |
| `src/typeck/refine_query.rs` | `site_query` と `value_query` を足した。`open_facts` を `open_facts_within`（残してよい束縛の上限を取る）に分け、`has_bound_var` を `bound_out_of_range` の薄い入口にした。既存の `leaf_query` の振る舞いは変えていない。 |
| `src/typeck/tests/refine_query.rs` | 完了条件の四つの試験を足した。共有の試験の補助（`builtin`・`self_var`・`integer_bounds`・`refined`・`span`・`reason`・`outcome`・`local`）を兄弟の試験モジュールから使えるよう `pub(super)` にした（試験のモジュールの中だけの変更）。 |
| `src/typeck/tests/refine_check.rs`（新） | 束縛の型が入れ子の関数型を持つ行の試験 `site_query_shifts_across_nested_function_type` を置いた（第10節の 4）。 |
| `src/typeck/tests.rs` | `mod refine_check;` を一行足した。 |

署名（引数・戻り値・欄・構成子）は signatures.md 第5節・第6節・第9節のとおりで、
変えていない。非公開の補助として `open_facts_within`・`bound_out_of_range` を足した。

## 3. 実装した形

- `value_query(outcome)` は、`outcome.to` の頂上が篩型 `T{v | q}` で
  `outcome.value` が `Some(t)` のときだけ問い合わせを作る。結論は `q` の自己
  （`Bound(0)`）を `t` に置き換え、外の番号を一つ戻した述語（Lean の `Pred.open`、
  `ValueEnv { images: [Some(t)], shift_rest: 0 }`）。前提は文脈の各節の値域の事実と篩と
  `OutCtxEntry::Fact` だけで、**行き先の基の型の値域の事実（自己の上下限）は入れない**
  （Lean の `E_Refine` は `Γ.facts ++ Φ` を渡す）。sort は文脈の節の `Local`・`ArgSlot`
  だけを入れ、値の問い合わせに自己は無いので `Bound(0)` は入れない。開いた結論に
  `Bound` が残るときは `QueryError::OpenContext` で断る（本体の文脈の値を `Bound` で
  指す写しを持たないため）。
- `site_query(outcome, site)` は、`site.binders` の長さを n とし、Lean の
  `telescopeFuel` と `Ctx.extend` の規約で問い合わせを作る。
  - 自己は `Bound(0)`。`binders[i]` の値は `Bound(n − i)`（最も内側が `Bound(1)`）。
  - `binders[i]` の型は深さ i にあるので `Ty::shift_values(n − i, 0)` で移す。これは
    `Ctx.extend` の `shiftV` と同じ関数であり、入れ子の関数型の Tel の数え方も同じ。
    `.02` が疑いを残した `calls::bind_ity_values` の規約は使っていない。
  - 導入の葉は行き先の基の型 `to.base()` の事実（`assume`）を前提にし、篩の葉は元の
    篩 `p` を先に置いてから `from.base()` の事実を続ける（Lean の `refine` が
    `assumptions Γ Φ x`（x は元の基の型）を渡すため）。
  - `Γ.facts` の順は、最も内側の束縛 `binders[n−1]` から `binders[0]`、次に
    `outcome.ctx` の節の順（内側が先）。外の `Fact` は n + 1 だけ持ち上げる
    （Lean の `Φ.map Pred.lift` の n 回と `assumptions` の lift の一回）。
  - 束縛の型の中の `Bound(1..=n)` は前の束縛を指すので残してよい。外の文脈の節の型に
    残る `Bound` は本体の文脈が指せない値なので `QueryError::OpenContext` で断る。
- `site_query`・`value_query` はまだ型検査から呼んでいない。受理・診断の規則は変えて
  いない（`E0473` のまま）。`decompose`・`check_outcome` は .07・.05 の担当である。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行をそのまま写す。

```text
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::value_query_opens_goal_with_value
test typeck::tests::refine_query::value_query_opens_goal_with_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::value_query_is_none_without_value_or_refinement
test typeck::tests::refine_query::value_query_is_none_without_value_or_refinement ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::site_query_without_binders_matches_leaf_query
test typeck::tests::refine_query::site_query_without_binders_matches_leaf_query ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::site_query_binders_follow_lean_extend
test typeck::tests::refine_query::site_query_binders_follow_lean_extend ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::site_query_shifts_across_nested_function_type
test typeck::tests::refine_check::site_query_shifts_across_nested_function_type ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact types::variance::tests::polarity_and_variance_follow_lean
test types::variance::tests::polarity_and_variance_follow_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
```

### 4.1 `value_query_opens_goal_with_value` の行

| 行 | 節の値の文脈 | 行き先の頂上の篩 | 値の項 | 期待 |
|---|---|---|---|---|
| 1 | 局所 `x: Integer` | `Integer{v \| v < x}` | `3` | 前提は `x` の値域の事実だけ（自己の値域の事実は無い）。結論は `3 < x`。`Bound(0)` の sort は無い |
| 2 | 局所 `x: Integer{v \| 0 < v}` | `Integer{v \| 0 < v}` | `x` | 前提に `0 < x` があり、結論 `0 < x` が `decide` で `Proved` |

行 2 の Lean の定義は `S/CheckInfer.lean` の `coerceExpr` の `E_Refine` と
`L/Le.lean` の `Ty.LeQ.refine`（`Entails (p :: assumptions Γ Φ a) q`）。

### 4.2 `value_query_is_none_without_value_or_refinement` の行

| 行 | 義務 | 期待 |
|---|---|---|
| 1 | 行き先が篩型、`value` が `None` | `None` |
| 2 | 行き先が篩でない `Integer`、`value` が `Some(3)` | `None` |
| 3 | 行き先が `List[Integer{v \| 0 < v}]`（頂上が篩でない）、`value` が `Some(3)` | `None`（子の篩は構造の分解が扱う） |

### 4.3 `site_query_without_binders_matches_leaf_query` の行

R20 の `leaf_query` の試験の入力のうち、`Leaf` 又は `Err` を作る全行を、束縛の無い
`SubtypeSite` として同じ `LogicQuery` になることを確かめた（`NoRefinement`・
`NeedsDecomposition` の行は `LogicQuery` を作らないので含めない）。

| 行 | 出どころの試験 | `from` → `to` | 種類 | 結果 |
|---|---|---|---|---|
| annotation | `annotation_obligation_becomes_query` | `Integer8` → `Integer8{v \| v < 100}`、文脈に `Integer8{0 < v}` と `Fact(x <= 50)` | Introduce | `Leaf` が一致 |
| annotation-refine | 同上 | `Integer8{v \| v < 10}` → `Integer8{v \| v < 100}` | Refine | `Leaf` が一致 |
| carrier-wide | `carrier_facts_bound_integer8` | `Integer8` → `Integer8{v \| v < 128}` | Introduce | `Leaf` が一致 |
| carrier-narrow | 同上 | `Integer8` → `Integer8{v \| v < 127}` | Introduce | `Leaf` が一致 |
| argument-slots | `argument_slot_context_is_sorted` | `Integer8` → `Integer8{arg0 < arg1}`、文脈に二つの `Arg` | Introduce | `Leaf` が一致 |
| snapshot-slot | `function_typed_local_in_snapshot_slot_is_ill_sorted` | 同じ篩 → 同じ篩、文脈に関数型の局所 | Refine | `Leaf` が一致 |
| data | `structured_target_needs_decomposition` の基が等しい行 | `data(Integer8)` → `data(Integer8){0 < 1}` | Introduce | `Leaf` が一致 |
| open-context | `open_context_is_rejected` | `Integer8` → `Integer8{v \| v < 0}`、文脈の篩が `Bound(1)` を指す | Introduce | どちらも `Err(OpenContext)` |

### 4.4 `site_query_binders_follow_lean_extend` の行

二つの束縛 `a: Integer{v | 0 < v}`・`b: Integer` の下の葉
`Integer{v | v == b} ≤ Integer{v | 0 < v}`。`n = 2`。

| 前提の位置 | 期待 |
|---|---|
| 1 | `a` の篩（元の篩 `p`）: `Bound(0) == Bound(1)`（`b` は `Bound(1)`） |
| 2, 3 | 元の基の `Integer` の上下限（自己 `Bound(0)`） |
| 4, 5 | `b` の上下限（`Bound(1)`） |
| 6, 7 | `a` の上下限（`Bound(2)`） |
| 8 | `a` の篩: `0 < Bound(2)` |

`sorts` は `Bound(0)`・`Bound(1)`・`Bound(2)` の三つとも `Integer`。`decide` は
`Proved` を返さない（`assert!(!result.decision.is_proved())` が通る）。同じ表の対照の
行として、番号を外側から振った問い合わせ（`a` を `Bound(1)`、`b` を `Bound(2)`）を
手で組み、`decide` が `Proved` を返すことも確かめた。番号を取り違えると `Proved` に
なることを、実装の出力ではなく取り違えの帰結として示す行である。

### 4.5 `site_query_shifts_across_nested_function_type` の行

`binders[0] = Integer{v | 0 < v}`、`binders[1] = Refined(FnTy[Integer{v | v < a}] -> Integer,
0 < 1)`。葉は `Integer{v | v < a} ≤ Integer{v | 0 < v}`。`site_query` は
`binders[1]` を `shift_values(1, 0)` で移し、入れ子の関数型の引数の篩（深さ 1 の
`Bound(1)`）を `Bound(2)` へ移す。`Ty::assume` は頂上の篩だけを事実にするので、
入れ子の関数型の引数の篩は前提に入らず、`b` の事実は閉じた `0 < 1` だけになる。
`Bound(1)`（関数型の束縛 `b`）の sort は置かない。`decide` は `Proved` を返さない。

### 4.6 `polarity_and_variance_follow_lean` の行

`L/VarianceSyntax.lean` の定義と行ごとに対応させる。

| Lean の定義 | 入力 | 期待 |
|---|---|---|
| `Polarity.flip` | `.positive` | `.negative` |
| `Polarity.flip` | `.negative` | `.positive` |
| `Polarity.flip` | `.both` | `.both` |
| `Polarity.compose` | `.positive`, `.covariant` | `.positive` |
| `Polarity.compose` | `.positive`, `.contravariant` | `.negative` |
| `Polarity.compose` | `.positive`, `.invariant` | `.both` |
| `Polarity.compose` | `.negative`, `.covariant` | `.negative` |
| `Polarity.compose` | `.negative`, `.contravariant` | `.positive` |
| `Polarity.compose` | `.negative`, `.invariant` | `.both` |
| `Polarity.compose` | `.both`, `.covariant` | `.both` |
| `Polarity.compose` | `.both`, `.contravariant` | `.both` |
| `Polarity.compose` | `.both`, `.invariant` | `.both` |
| `Variance.accepts` | `.invariant`, `.positive` / `.negative` / `.both` | 真・真・真 |
| `Variance.accepts` | `.covariant`, `.positive` / `.negative` / `.both` | 真・偽・偽 |
| `Variance.accepts` | `.contravariant`, `.positive` / `.negative` / `.both` | 偽・真・偽 |

`accepts` の行は真と偽の両方を含む（受理の行だけを足していない）。

## 5. 途中の検査（単位の節）

```text
$ cargo test -p benitoite --lib typeck::tests::refine_query
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 1784 filtered out; finished in 0.17s
```

14 件は基準の 10 件と、この単位で `refine_query` に足した 4 件である。

## 6. 局所の検査

```text
$ cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.99s

$ cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s

$ cargo fmt --all -- --check
（差分なし・終了状態 0。途中で `refine_query.rs`・`tests/refine_query.rs`・
`tests/refine_check.rs` の並びの差分が出たため `cargo fmt --all` で直し、直した後に
再実行して差分なしを確かめた）
```

最初の clippy は `types/variance.rs` の `accepts` が `match_like_matches_macro` に
当たって失敗した。`matches!` に直した後、上のとおり成功した。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま答える。差し込み口は六つの試験とも「なし」
（公開の関数 `value_query`・`site_query`・`Variance`・`Polarity` と既存の試験の補助だけを
使い、本番のコードに試験のための公開・フラグ・引数を足していない）。

### 7.1 `value_query_opens_goal_with_value`

1. 守る契約: 値の項の経路の問い合わせが、行き先の篩の自己を値の項で開き、前提を
   `Γ.facts ++ Φ` だけにすること（Lean の `coerceExpr` の `E_Refine`）。また
   `x > 0 ⊢ x > 0` が `decide` で `Proved` になること。
2. 現実的な退行: 自己を開かず `Bound(0)` のまま残す、行き先の基の型の値域の事実を
   前提に足す、値の項の代わりに自己の sort を置く。前提に `assume(base)` を足す変異で
   この試験が落ちることを確かめた（第9節）。
3. 既存のテストがその失敗を捕まえない理由: `leaf_query` の試験は型の経路の問い合わせを
   見ており、値の項を持つ義務の問い合わせは新しい `value_query` だけが作る。
4. 差し込み口: なし。

### 7.2 `value_query_is_none_without_value_or_refinement`

1. 守る契約: `E_Refine` は行き先の頂上が篩型で値の項があるときだけ適用すること。
   子（リストの要素など）の篩だけでは問い合わせを作らないこと。
2. 現実的な退行: `has_refinement` で判定して子の篩でも問い合わせを作る、`value` の
   `None` を `unwrap` する（本番では panic になる）、篩のない行き先で問い合わせを作る。
3. 既存のテストがその失敗を捕まえない理由: `structured_target_needs_decomposition` は
   型の経路の形を見るが、`value_query` の `None` の条件を見ない。
4. 差し込み口: なし。

### 7.3 `site_query_without_binders_matches_leaf_query`

1. 守る契約: 束縛の無い葉の問い合わせが `leaf_query` の `Leaf` と同一であること
   （前提の順・`Fact` の lift・sort の表まで含む）。
2. 現実的な退行: `site_query` が `Fact` を落とす、sort を入れる節を違える、篩の葉で
   元の篩を先に置かない、導入の葉で `from.base()` と `to.base()` を取り違える。
3. 既存のテストがその失敗を捕まえない理由: 既存の `leaf_query` の試験は `leaf_query` だけを
   呼び、`site_query` との一致を見ない。新しい `site_query` はこの単位で初めて現れる。
4. 差し込み口: なし。行は R20 の `leaf_query` の試験の入力から取り、期待は
   `leaf_query` の出力（同じ入力に対する独立の実装）との一致である。

### 7.4 `site_query_binders_follow_lean_extend`

1. 守る契約: 束縛が n 個の葉で `binders[i]` が `Bound(n − i)`、深さ d の型の `Bound(o)`
   が `Bound(o + n − d)` になり、`decide` がその番号の下で `Proved` を返さないこと
   （Lean の `Ctx.extend`・`telescopeFuel`）。
2. 現実的な退行: 番号を外側から振る（`a` を `Bound(1)`、`b` を `Bound(2)`）、束縛の型を
   移さない、束縛の事実を逆順に並べる。外側から振る変異でこの試験が落ちることを
   確かめた（第9節）。
3. 既存のテストがその失敗を捕まえない理由: 束縛を持つ `site_query` の試験はこの単位で
   初めて現れる。R20 の試験は束縛を持たない。
4. 差し込み口: なし。対照の行は、取り違えの帰結を `decide` で確かめるもので、実装の
   出力を期待にしていない。

### 7.5 `site_query_shifts_across_nested_function_type`

1. 守る契約: `Ctx.extend` の移しが入れ子の関数型を持つ束縛の型でも問い合わせを壊さず、
   関数型の束縛に sort をでっち上げず、入れ子の関数型の引数の篩を事実にしないこと。
2. 現実的な退行: 束縛の型を移さずに `assume` する、関数型の束縛に sort を入れる、
   入れ子の関数型の中の篩を前提へ漏らす。
3. 既存のテストがその失敗を捕まえない理由: `types::refine` の
   `bind_values_shifts_under_refinement_binder` は `Ty::shift_values` の入れ子の関数型の
   移しを確かめるが、`site_query` がその移しを束縛の型に使うことは確かめない。
4. 差し込み口: なし。

### 7.6 `polarity_and_variance_follow_lean`

1. 守る契約: `flip`・`compose`・`accepts` が Lean の `L/VarianceSyntax.lean` の定義と
   全ての組で一致すること。
2. 現実的な退行: 共変と反変を取り違える、不変の `compose` を `both` でなくする、
   `accepts` を不変だけ真にする。
3. 既存のテストがその失敗を捕まえない理由: `Variance`・`Polarity` はこの単位で初めて
   現れる。
4. 差し込み口: なし。

価値の低いテストの型には当たらない（アサーションがあり、入力を写しておらず、本番の
境界の出力を見ており、同じ契約を同じ呼び出しで繰り返していない）。受理の行だけを
足した表は無い（`accepts` の表は真と偽の両方を持つ）。

## 8. 共通の指示 9 の grep

```text
$ git diff 1d9f295fd6b84bdb469fbbea1e2f00a5ca8a9214 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+    let query = value_query(&obligation).unwrap().unwrap();
+    let query = value_query(&obligation).unwrap().unwrap();
+    let result = decide(&query, StepLimit::default_limit()).unwrap();
+        value_query(&outcome(integer.clone(), target.clone(), Vec::new())).unwrap(),
+    assert_eq!(value_query(&plain).unwrap(), None);
+    assert_eq!(value_query(&nested).unwrap(), None);
+    let query = site_query(&obligation, &site).unwrap();
+    let result = decide(&query, StepLimit::default_limit()).unwrap();
+    let swapped_result = decide(&swapped, StepLimit::default_limit()).unwrap();
（終了状態 0）
```

上の行はすべて試験のモジュール（`crates/benitoite/src/typeck/tests/refine_query.rs`）の
中であり、そのファイルの `#![allow(clippy::unwrap_used, ...)]` の範囲にある。試験の
モジュールの外の行は無い。新規の三ファイルは未追跡なので上の diff に出ない。同じ式を
`git diff --no-index /dev/null <ファイル>` にも当てた。

```text
$ git diff --no-index /dev/null crates/benitoite/src/types/variance.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
$ git diff --no-index /dev/null crates/benitoite/src/typeck/refine_check.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
$ git diff --no-index /dev/null crates/benitoite/src/typeck/tests/refine_check.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+    let query = site_query(&obligation, &site).unwrap();
+    let result = decide(&query, StepLimit::default_limit()).unwrap();
（終了状態 0）
```

`tests/refine_check.rs` の二行も試験のモジュールの中である。`as` の変換と
`equal(` は、試験のモジュールの外にも中にも無い。

## 9. 退行を捕まえることの確認

二つの変異を一時的に入れて、狙った試験が落ちることを確かめ、直後に元へ戻した
（変異のままの検査は残していない）。

- `site_query` の束縛の番号を外側から振る（`let number = depth.checked_add(1)?`）と、
  `site_query_binders_follow_lean_extend` は前提の並びの `assert_eq!` で落ちた。出力は
  `left: [..., Le(Integer(-9223372036854775808), Var(Bound(2))), ...,
  Lt(Integer(0), Var(Bound(1)))]` と `right: [..., Le(...Bound(1)), ..., Lt(0, Bound(2))]`
  であった。
- `value_query` の前提に `assume(target.base())` を足すと、
  `value_query_opens_goal_with_value` は `left: [Le(Integer(-92...), Var(Bound(0))),
  Le(Var(Bound(0)), Integer(92...)), ...]` と `right: [Le(...Local(BindingId(7))), ...]`
  で落ちた。

## 10. 計画からのずれと申し送り

1. **`site_query` の形の食い違いは `QueryError::OpenContext` で断る。** `SubtypeSite`
   の `kind` と `from`/`to` の形が合わない（導入の葉で `from` が篩型、篩の葉で `from` が
   篩でない、行き先の頂上が篩でない）ときの専用の `QueryError` は無く、`QueryError` は
   触るファイルの外（`src/proof/query.rs`）にある。番号の桁あふれと同じく「この写しでは
   問い合わせを作れない」として `OpenContext` を返す。.07 で `decompose` が形を保証する
   ので、この経路は本番では届かない見込みである。専用の分類が要るなら取りまとめの判断を
   仰ぎたい。
2. **`value_query` は開いた結論に残る `Bound` を `OpenContext` で断る。** Lean の
   `E_Refine` の番号では、`p.open t` の後に残る番号は文脈の値（`Γ` の位置）を指す。
   この処理系の本体の文脈は `Local`・`ArgSlot` で表すので、`Bound` が残るのは写しの
   持たない外の値である。勝手に `Local` へ読み替えずに断る（受理を広げない側）。
3. **入れ子の関数型を越える移しの行の、観測できる範囲。** 補足の指示に従い、束縛の型が
   入れ子の関数型を持つ行を `tests/refine_check.rs` に置いた。ただし Lean の `Ty.assume`
   は頂上の篩だけを事実にするので、入れ子の関数型の引数の篩は問い合わせの前提に現れない。
   そのため試験が直接見るのは、頂上の事実の番号・事実の順・sort の有無・`decide` の結果で
   ある。移し自体は `Ctx.extend` と同じ `Ty::shift_values` を使っており、その入れ子の
   関数型の番号の規約は `types::refine::tests::bind_values_shifts_under_refinement_binder`
   が行ごとに確かめている。入れ子の内部の番号を `site_query` の公開の出力から直接
   確かめることはできない（確かめるには試験のためだけの公開を足すことになり、
   test-audit の関門 4 に当たる）。
4. **`calls.rs` の `bind_ity_values` は触っていない。** 触るファイルの外であり、.02 の
   申し送り 2（入れ子の関数型の束縛を越えるときに環境を持ち上げない疑い）はそのまま
   残る。この単位の移しは `Ty::shift_values`（Lean の `Ctx.extend` の `shiftV` と同じ
   関数）を使い、`bind_ity_values` の規約を写していない。
5. **`src/typeck/tests/refine_query.rs` の試験の補助を `pub(super)` にした。** 新しい
   `tests/refine_check.rs` から同じ補助（`builtin`・`refined`・`outcome` など）を使う
   ためで、`#[cfg(test)]` のモジュールの中だけの変更である。本番の公開は変えていない。
   同じ準備の処理を二重に書かないための変更である（test-audit「作成時の関門」の 3）。
6. **`Mismatch`・`LeafKind` はまだ本番から使われない。** 型の宣言だけを置く単位の指定
   （units.md の「新 `src/typeck/refine_check.rs`（型の宣言だけ）」）どおりで、`decompose`
   と `check_outcome` は .07・.05 が使う。`pub` なので未使用の警告は出ていない。
7. **`tests/refine_check.rs` の試験は完了条件の名前には無い。** 補足の指示の
   「入れ子の関数型を越える移しの行」を置く場所として、共通の指示 8 の「型検査の新しい
   試験は `src/typeck/tests/refine_check.rs`」に従った。完了条件の六つの完全名はすべて
   別に通している（第4節）。
8. **`RefineOutcome.from`・`to` は `site_query` が読まない。** 署名のとおり、葉の型は
   `SubtypeSite` が持ち、`RefineOutcome` からは文脈（`ctx`）だけを読む。`value_query` は
   `to`・`value`・`ctx` を読む。.05 の `check_outcome` が義務と葉を対応させる。
9. **統合試験・lib 全件・作業末の work は走らせていない。** 依頼の補足のとおり、
   完了条件・途中の検査・局所の検査（build・clippy・fmt）だけを走らせた。受理と診断の
   規則は変えていない（新しい問い合わせは型検査から呼ばない）ので、反例の台本の外れは
   0 になる見込みである。取りまとめの作業末の work が確かめる。
10. **見込みと時間。** 見込みは 60〜90 分だった。外側の時間は測っていない。見込みの
    上端の 2 倍には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第10節のずれを読んだ。どれも受け入れる（1・2 は受理を広げない側に倒した。4 は .02 の申し送りのまま残す）。
- R10a の反例の台本 87 件: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 1d9f295fd6b84bdb469fbbea1e2f00a5ca8a9214 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。**終了 1**、外側の時間 363 秒。lib 1,766 件（ignored 32）は通った。`tests_related` の `random_programs` の `random_differential` だけが落ちた（300 件、反例 0 件、所要 61.1 秒で試験の上限 60 秒を超えた）。
- 原因: 同じ機械で Lean の既定の build（段 A1）が並行して走っていた（load average 9〜26）。この単位は篩の義務の問い合わせの内部（`refine_query.rs`・新しい `refine_check.rs`・`types/variance.rs`）だけを変え、篩を書かない乱数のプログラムの経路を変えない。同じ負荷のもとで取りまとめが `BENITOITE_RANDOM_PROGRAMS=300 cargo test -p benitoite --test random_programs random_differential -- --nocapture` を測ると、取り込み前の版 `1d9f295fd` は 89.4 秒、この単位の版は 88.0 秒で、どちらも上限を超えた。負荷による失敗と判断して取り込み、Lean の build が止まった時に `random_programs` を走らせ直して結果をここに足す。
