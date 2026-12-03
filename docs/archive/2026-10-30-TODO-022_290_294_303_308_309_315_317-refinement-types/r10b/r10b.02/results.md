# R10b.02 署名の引数の型を本体の局所へ移す — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.02`、基準 B_WORK は
`4dc00d6d62dd992a33f78b634f4b7985ce1ec59b`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff` は読むだけに使った。

## 1. 読んだもの

- `r10b/detail.md` 第4.0節・第5.2節、`r10b/units.md` の冒頭と R10b.02 の節、
  `r10b/signatures.md` 第4節・第15節。
- `L/Typing.lean` の `bindParams`・`liftMany`、`S/Program.lean` の `BodyTy`、
  `S/CheckInfer.lean` の `inferBlockExpectedFuel`、`S/CheckDeclarations.lean` の
  `bodyTelResult`、`Syntax.lean` の `signatureTel`・`Ty.shiftV`
  （`ValueShiftSyntax.lean`）、`S/Basic.lean` の `FunDecl.tel`、`Types.lean` の `Ty`。
- `r10a/r10a-e-fix/results.md` 第9.2節・第10.1節（本体の注釈の `Local` と、
  `bindParams` 相当の移しを R10b へ送った申し送り）。
- `src/typeck/calls.rs` の `bind_parameter`・`bind_result`・`bind_ity_values`、
  `src/typeck/generate.rs` の `check_function`・`lambda`・`return_expr`・`reachability`、
  `src/typeck/decls.rs` の `ValueContext`・`signature_with_file`・`function_type`・
  `ty_with_values`、`src/typeck/context.rs` の `Body::new`・`annotation`・
  `push_value_context`、`src/typeck/refine_value.rs`、`src/types/mod.rs` の
  `Ty::bind_values`・`FnTy::is_dependent`、`src/types/refine.rs` の `ValueEnv`・
  `Term::bind`・`ValueEnv::lifted`。

## 2. 変えたファイル

```text
$ git diff --numstat 4dc00d6d62dd992a33f78b634f4b7985ce1ec59b -- crates/benitoite/src
30	6	crates/benitoite/src/typeck/generate.rs
1	0	crates/benitoite/src/typeck/mod.rs
150	0	crates/benitoite/src/typeck/tests/refinement.rs
```

新規: `crates/benitoite/src/typeck/refine_ctx.rs`（73 行。未追跡なので上の numstat には
出ない）。

| ファイル | 変えたこと |
|---|---|
| `src/typeck/refine_ctx.rs`（新） | `bind_param_locals`・`bind_result_locals` と非公開の補助 `env_for`・`bind_values`。署名は signatures.md 第4節のとおりで、引数と戻り値は変えていない。 |
| `src/typeck/mod.rs` | `mod refine_ctx;` を一行足した。 |
| `src/typeck/generate.rs` | `check_function` が署名の各引数の型を `bind_param_locals(index, …)` で移してから `locals` と値の文脈へ入れ、結果型を `bind_result_locals` で移して `ctx.ret`・`body_returns`・`reachability` へ渡す。`lambda` も注釈付きの引数と結果型を同じ規約で移す。 |
| `src/typeck/tests/refinement.rs` | 完了条件の三つの試験と、義務の文脈の束縛を名前・番号で引く補助二つを足した。既存の試験は変えていない。 |

## 3. 実装した移しの規約

- `Bound(o)`（`1 ≦ o ≦ index`）を `Local(locals[index − o])` へ置き換える。
  `locals` は前の引数の束縛を宣言の順に並べたものである。`Bound(0)`（篩の自己）は
  残す。結果型は `locals.len()` を引数の数として同じ式で移す。
- 像は `ValueEnv` の `images` に新しい順で入れ、`refined` の述語は
  `Pred::bind(&env.lifted())` で移す。`lifted()` は篩の束縛を一つ越えるので、
  述語の中の `Bound(0)` が自己のまま残り、`Bound(1)` 以降が引数の局所へ写る
  （Lean の `Ty.bind` の `upValues` と同じ形。`src/types/mod.rs` の
  `bind_values_raw` を読んで合わせた）。
- **入れ子の関数型（`ITy::Fn`）の中は辿らない。** 理由は第10節の 1 に書く。
- 前の引数の束縛が揃わないときは、番号を推し量らずに元の型を返す。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行をそのまま写す。

```text
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::body_parameter_types_refer_to_local_parameters
test typeck::tests::refinement::body_parameter_types_refer_to_local_parameters ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.10s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::body_result_type_refers_to_local_parameters
test typeck::tests::refinement::body_result_type_refers_to_local_parameters ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::lambda_parameter_types_refer_to_local_parameters
test typeck::tests::refinement::lambda_parameter_types_refer_to_local_parameters ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::body_annotation_matches_signature_representation
test typeck::tests::refinement::body_annotation_matches_signature_representation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.14s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value
test typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.07s
```

足した三つの試験が見る位置と期待（表の形。行ごとに Lean の定義名を書く）。

| 試験 | 行 | 見る位置 | 期待 | Lean の定義名 |
|---|---|---|---|---|
| `body_parameter_types_refer_to_local_parameters` | 引数の型 | `f(n: Integer, xs: List[Integer{v \| v < n}])` の本体の義務の文脈の `xs` の型 | `Lt(Bound(0), Local(n))` | `bindParams`・`FunDecl.tel` |
| `body_result_type_refers_to_local_parameters` | 結果型 | `f(n: Integer, x: Integer) -> Integer{v \| v < n}` の `return x` の義務の行き先 | `Lt(Bound(0), Local(n))` | `FunDecl.tel` の `.done` |
| `lambda_parameter_types_refer_to_local_parameters` | 引数の型 | `lambda(n: Integer, xs: List[Integer{v \| v < n}])` の本体内の義務の文脈の `xs` の型 | `Lt(Bound(0), Local(n))` | `bindParams` |
| 同上 | 結果型 | 同じラムダの `return n` の義務の行き先 | `Lt(Bound(0), Local(n))` | `FunDecl.tel` の `.done` |

三つの試験とも義務の診断は `E0473` のままである（受理を主張しない）。表の行は
すべて入力の型の番号だけを変えるもので、受理の行は足していない。

移しを止めたときの失敗も確かめた（`bind_param_locals`・`bind_result_locals` を
一時的に恒等にして実行し、直後に元へ戻した）。引数の型の試験は
`left: Lt(Var(Bound(0)), Var(Bound(1)))`、結果型の試験は
`left: Lt(Var(Bound(0)), Var(Bound(2)))` で失敗した。ラムダの試験は恒等でも通った
（第10節の 3）。

## 5. 途中の検査（単位の節）

```text
$ cargo test -p benitoite --lib typeck::tests::refinement
test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 4.38s
```

99 件は基準の 96 件と足した 3 件である。

## 6. lib 全件（補足）

```text
$ cargo test -p benitoite --lib
test result: ok. 1760 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 87.47s
```

基準の 1757 件と足した 3 件である。統合試験（`golden` など）は依頼の補足のとおり
走らせていない（取りまとめの作業末の work が走らせる）。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま、三つの試験について答える。差し込み口は三つとも
「なし」（`check_files` の出力だけを使い、本番のコードに試験のための公開・フラグ・
引数を足していない）。準備は既存の `check_files`・`parameter_binding`・
`function_binding`・`outcome_with` と、足した `context_binding`・`context_type` だけを
使う。

### 7.1 `body_parameter_types_refer_to_local_parameters`

1. 守る契約: 署名の引数の型を本体へ入れたとき、前の引数への参照が本体の局所
   （`Local`）になること。義務の文脈の `xs` の型が `Lt(Bound(0), Local(n))` で
   あることで見る（Lean の `bindParams` と `FunDecl.tel` の束縛の順）。
2. 現実的な退行: `bind_param_locals` が恒等になる、像の向きを逆にする、
   `index` を 1 から数える、結果だけ移して引数を移さない。恒等にすると
   `Lt(Bound(0), Bound(1))` になり、この試験は失敗する（第4節の末尾で確認）。
3. 既存のテストがその失敗を捕まえない理由: `dependent_function_argument_does_not_capture_outer_value`
   は入れ子の関数型の中の外の値（`Bound(1)` のまま）を見ており、リストの引数の
   型の `Local` を見ない。`body_annotation_uses_local_value_ids` は本体の注釈の
   局所の項を見るが、署名の引数の型が本体の文脈へ入った形は見ない。
4. 差し込み口: なし。

### 7.2 `body_result_type_refers_to_local_parameters`

1. 守る契約: 署名の結果型を本体の `return` の行き先へ入れたとき、引数への参照が
   本体の局所になること（Lean の `FunDecl.tel` の `.done`）。
2. 現実的な退行: `check_function` が `ctx.ret` を移さず `Body::new` の
   `lift(&scheme.ret)` のままにする、`bind_result_locals` の `arity` を引数の数から
   一つずらす。移さないと行き先は `Lt(Bound(0), Bound(2))` になり、この試験は
   失敗する（第4節の末尾で確認）。
3. 既存のテストがその失敗を捕まえない理由: `refine_obligations_record_reasons_and_contexts`
   の return の行は理由の種類と文脈の有無だけを見て、行き先の述語の番号を見ない。
4. 差し込み口: なし。

### 7.3 `lambda_parameter_types_refer_to_local_parameters`

1. 守る契約: 注釈付きのラムダの引数と結果型が、ラムダの外の本体と同じく局所の
   番号で書かれること。後の引数の型が前の引数を `Local` で参照し、結果型も
   同じ番号であること。
2. 現実的な退行: ラムダの注釈を署名の文脈（`with_binding` の非局所の束縛）で
   変換する、ラムダの前の引数を注釈の値の文脈へ入れない、注釈の結果型を
   `Bound` のまま返す。このとき `xs` の述語は `Bound` になるか、束縛が引けずに
   `E0469` になる。**ただし `bind_param_locals`・`bind_result_locals` を恒等に
   してもこの試験は通る**（ラムダの注釈は既に `Local` で作られるため）。この試験は
   新しい呼び出しの退行ではなく、注釈の表現の契約を守る。
3. 既存のテストがその失敗を捕まえない理由: `body_annotation_matches_signature_representation`
   のラムダの引数は `{v | 0 < v}` で外の値を参照しないため、`Bound` と `Local` を
   区別できない。`body_annotation_uses_local_value_ids` は関数の本体の注釈だけを見る。
4. 差し込み口: なし。

価値の低いテストの型には当たらない（アサーションがあり、入力を写しておらず、
本番の境界の出力を見ており、同じ契約を同じ呼び出しで繰り返していない）。受理の行は
足していないので、共通の指示 6 の「受理の行を足したら拒否の行を足す」は当たらない。

## 8. 共通の指示 9 の grep

```text
$ git diff 4dc00d6d62dd992a33f78b634f4b7985ce1ec59b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

新規の `refine_ctx.rs` は未追跡なのでこの diff に出ない。同じ式を
`git diff --no-index /dev/null crates/benitoite/src/typeck/refine_ctx.rs` にも当てた。

```text
$ git diff --no-index /dev/null crates/benitoite/src/typeck/refine_ctx.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。理由を書く行は無い。

## 9. 局所の検査

```text
$ cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.52s

$ cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.45s

$ cargo fmt --all -- --check
（差分なし・終了状態 0。初回に `refine_ctx.rs` の並びの差分が出たため `cargo fmt --all` で
直し、直した後に再実行して差分なしを確かめた）
```

## 10. 計画からのずれと申し送り

1. **入れ子の関数型の中を移さない（手順 (4) と完了条件の食い違い）。** 手順 (4) は
   `bind_ity_values` の入れ子の関数型の束縛の扱いを読んで「同じ規約」にすることを
   求める。しかし完了条件は既存の
   `dependent_function_argument_does_not_capture_outer_value` が変わらず通ることを
   求め、この試験は入れ子の関数型の中の外の値が `Bound(1)` のままであることを
   確かめる。本体の移しが入れ子の関数型の中まで `Local` にすると、この試験は
   `Lt(Bound(0), Local(n))` になって落ちる。完了条件を優先し、外側の層
   （`Refined` の基・`Con`・`App` の引数）だけを移す。このため
   `bind_ity_values` の規約とは入れ子の関数型の扱いが食い違う。**直さずに報告する。**
2. **`bind_ity_values` の入れ子の関数型の番号の移しは Lean と食い違う。**
   `calls.rs` の `bind_ity_values` は、入れ子の関数型の引数を越えても環境を
   持ち上げず、`images` の生の番号で `Bound` を移す。Lean の `Ty.bind` と
   `Ty::bind_values` は `Tel` の引数と篩の束縛を越えるごとに環境を持ち上げる
   （`lifted()`）ので、入れ子の関数型の中で前の引数を参照すると、`bind_parameter`・
   `bind_result` は別のスロットへ写しうる。`calls.rs` は触るファイルの外なので
   直していない。後の単位で `bind_ity_values` を `Ty::bind_values` の形
   （引数と篩の束縛ごとの `lifted()`）に合わせ、そのうえでこの試験の期待を
   `Local` にできるかを判断してほしい。新しい移しは、関数型の外側では
   `lifted()` を使い、関数型の中は変えない。
3. **ラムダの移しは今の注釈では恒等である。** `ctx.annotation` は本体の局所を既に
   `Local` で作るため、`bind_param_locals`・`bind_result_locals` はラムダの注釈の
   番号を変えない（恒等にしても第7.3節の試験は通る）。手順 (3) のとおり呼び出しは
   入れたが、効果があるのは将来、ラムダの注釈を署名の文脈で作る形へ変えたときである。
4. **ラムダの結果型が篩型のときに、複数行の明示のラムダが構文解析で断られる。**
   `lambda(...) -> Integer{v | v < n}` のように結果型が篩型で始まり、本体を次の行に
   置くと、`src/syntax/lambda_bounds.rs` の先読みの `Cursor::ty` が `{…}` を読まず、
   短い本体と誤って分類して `E0201`（expected an expression, found a newline）に
   なる。試験では結果型を括弧で囲む（`-> (Integer{v | v < n})`）ことで避けた。
   構文解析はこの単位の触るファイルの外なので直していない。取りまとめへ報告する。
5. **前の引数の束縛が揃わないときは移さない。** `ctx.decls.binding` が `None` の
   引数があると、`locals` の並びが宣言の順とずれる。番号を推し量って別の局所へ
   写すと意味が変わるため、その場合は元の型を返す（受理を広げない側）。
6. **関数の結果型の行き先を一箇所にまとめた。** `check_function` は
   `Body::new` が `lift(&scheme.ret)` で置いた `ctx.ret` を、引数を登録した後に
   `bind_result_locals` の結果で置き換える。`body_returns` と `reachability` も
   同じ型を使う。`ctx.scheme.ret`（宣言の署名）は de Bruijn のまま変えていない。
   触るファイルに挙がっていた `src/typeck/context.rs` は、`Body::new` が引数の
   束縛を知らないため変えていない（`generate.rs` で置き換える形にした）。
7. **統合試験は走らせていない。** 依頼の補足のとおり、完了条件・途中の検査・
   局所の検査（build・clippy・fmt）と lib 全件だけを走らせた。`golden` などの
   統合試験と反例の台本は取りまとめの作業末の work が走らせる。受理と診断の
   規則は変えていない（`E0473` のまま）ので、外れは 0 になる見込みである。
8. **見込みと時間。** 見込みは 60〜90 分だった。外側の時間は測っていない。
   見込みの上端の 2 倍には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第10節のずれを読んだ。3・5・6・7 は受け入れる。1・2（`calls.rs` の `bind_ity_values` が入れ子の関数型の束縛を越えるときに持ち上げない疑いと、.02 の移しを外側の層に限ったこと）と 4（篩型を結果型に書いた複数行のラムダの構文解析）は、群 A の独立レビューに渡して直す単位を決める。
- R10a の反例の台本 87 件: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 4dc00d6d62dd992a33f78b634f4b7985ce1ec59b --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 305 秒（ビルドと台本を含む）、lib 1,760 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
