# R10b.16 呼び出しの結果の閉じ方と期待型の下の検査 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `395af3fdf5e4ff69865648f909ba33a7e09a50c3`
  （`m014/r10b.16` の出発点。R10b.15L・R10b.15・R10b.14・R10b.23・L-R10b.a の取り込み後）。
- 変更したファイル（`git diff 395af3f... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/refine_ctx.rs` | +729 −2 | `close_call_result` と、スロットの構文判定（`retainable`・`retainable_at`・`integer_position`・`direct_position`）・同時置換（`replace_slots`）・スロットを除く閉じ方（`drop_slot_layers`）・スロットの sort と構成子の取得を足した。 |
| `src/typeck/context.rs` | +316 −3 | `CallResult` と `Body::call_results`、`Closing`、`close_call_results`・`call_slots`・`close_type_in` を足した。`finish_refine_obligations` の先頭で閉じる。診断に出す芯の型を `slot_bases` に記録した。 |
| `src/typeck/calls.rs` | +28 −7 | `resolve_arguments` で署名の位置ごとの値の候補を集め、閉じる前の結果型とともに `call_results` へ記録した。`bind_parameter`・`bind_result`・`argument_flow`・`ret_needs_arg_slots`・`strip_*`・`erase_parameter_refinements` を `pub(super)` にした。 |
| `src/typeck/generate.rs` | +116 −1 | パイプの適用（`x |> f`）が結果型を引数のスロットで参照するとき、`apply_dependent` で `calls::resolve_arguments` と同じ引数の文脈・スロット・義務を作る。`apply` に適用の式のノードを渡す。 |
| `src/typeck/solve.rs` | +23 −3 | 診断の表示で、`ArgSlot` を参照する型は篩を落とした芯の型を出す（利用者の書いた型ではない番号を出さない。申し送り (c)）。 |
| `src/typeck/tests/refine_check.rs` | +607 | 完了条件の 2 試験と、申し送りで足した 6 試験。 |
| `src/typeck/tests/refinement.rs` | +34 | 完了条件の `refine_outcomes_contain_no_unbound_slots`。**単位の触るファイルの外**（完了条件がこのモジュールの名前を指定しているため。共通の指示の 8 の置き場所に従った）。 |

`context.rs`・`solve.rs`・`tests/refinement.rs` は単位の「触るファイル」に無い。前者二つは
`finish_refine_obligations` の手順（`call_contexts` と同じ `Body` の欄）と診断の表示に必要で、
最後の一つは完了条件が `typeck::tests::refinement::…` を名指ししているため触った。
`expected.tsv` は変えていない（反例の台本は `now` の列で `misses=0`。第 6 節）。

## 2. 実装の概要

1. **記録**: 呼び出しの解決（`calls::resolve_arguments`）で、閉じる前の結果型
   `expected_ret`（`Bound` を `ArgSlot` に写した型）と、署名の位置ごとの値の式の候補を
   `Body::call_results` に残す。値の式でない引数は候補 `None`（項を持たない）。
2. **閉じる型**: `finish_refine_obligations` の先頭で `close_call_results` を呼ぶ。結果型が
   その呼び出しの `ArgSlot` を参照する呼び出しだけを対象に、署名の位置ごとの引数の型
   （`call_contexts` の `Arg` の節）と値の項（`.15` と同じ `value_term(candidate, 型)`）から
   `close_call_result` で閉じた型を作る。
3. **Lean の `outerValues?` の写し**: 頂上の各層を元の形のまま全スロットへ
   `retainableAt` で判定し、満たさない層を丸ごと除く。残す層は像を一度だけ同時に置き換え、
   像へ置換を再び当てない。像は `Local`・リテラル・構成子だけで `Bound` を含まないので、
   Lean の `n + 1` の持ち上げと `unshiftValue` は要らない。スロットの識別は `ArgSlot` の
   `index`（署名の位置）を使う（Lean の `n − j` は de Bruijn の都合であり、位置呼び出しでは
   同じ対応になる）。
4. **対象外の閉じ方**: 頂上より内側（リストの要素・関数型の引数と結果）がスロットを読む
   型は、Lean の `outerValues?` の対象外である。処理系は `outerType` の代わりに、その
   スロットを読む層を入れ子の中でも除く。自由なスロットを残した型を受理扱いにしないためで、
   狭める側にだけ働く（第 9 節）。
5. **期待型の位置**: 義務の出どころが閉じる前の結果型で、理由が束縛の注釈・`return`・
   `resume`・定数の本体・本体の末尾（`FnBody`・`LambdaReturn`）のときは、`from` を閉じる前の
   型のまま、義務の文脈をその呼び出しの `call_contexts` にする。
6. **その他の位置**: 同じ出どころの義務は `from` を閉じた型にする。値の文脈の `Binding`・
   `Arg` の型、注釈の無い束縛の seed、義務の `to` も、閉じる前の型を入れ子に持つなら
   閉じた型にする。
7. **パイプの適用**: `x |> f`（`f` は関数の値）は `generate::apply` を通る。結果型が引数の
   スロットを参照するときは `apply_dependent` が同じ引数の文脈・スロット・義務を作り、
   閉じは同じ `close_call_results` が行う（六つの経路をそろえる）。
8. **書き出し**: 型検査の外へ出す `expr_types` は閉じる前の型のままにし、交換の書き出しへ
   閉じた型を出さない（lean/plan.md 第7.2.8節）。`desugar_export` と `coverage_export` は
   通った（第 6 節）。
9. **足していないもの**: Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer` は
   判定の手続きと検査器へ足していない（RV-L-R10b.a）。新しい証明書・信頼条件・公開の
   関数は足していない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::dependent_result_checked_under_call_context` | `test typeck::tests::refine_check::dependent_result_checked_under_call_context ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.15s` |
| 2 | `typeck::tests::refine_check::escaping_dependent_result_follows_j_r10b_1a` | `test typeck::tests::refine_check::escaping_dependent_result_follows_j_r10b_1a ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.15s` |
| 3 | `typeck::tests::refinement::refine_outcomes_contain_no_unbound_slots` | `test typeck::tests::refinement::refine_outcomes_contain_no_unbound_slots ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.08s` |
| 4 | `typeck::tests::refine_check::dependent_result_names_the_nested_call_context`（取りまとめが足した `f(x: k(m: n), n: n)` の形） | `test typeck::tests::refine_check::dependent_result_names_the_nested_call_context ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.14s` |
| 5 | `typeck::tests::refine_check::dependent_result_closes_on_every_call_route`（L-R10b.a の申し送り: 六つの経路） | `test typeck::tests::refine_check::dependent_result_closes_on_every_call_route ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.51s` |
| 6 | `typeck::tests::refine_check::dependent_result_reordering_and_non_value_arguments`（名前の並べ替え・値でない引数） | `test typeck::tests::refine_check::dependent_result_reordering_and_non_value_arguments ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.15s` |
| 7 | `typeck::tests::refine_check::dependent_result_nested_positions_drop_the_slot`（入れ子・スロットの残らない外側の型） | `test typeck::tests::refine_check::dependent_result_nested_positions_drop_the_slot ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.07s` |
| 8 | `typeck::tests::refine_check::outer_value_images_are_not_reapplied`（像への再適用をしない） | `test typeck::tests::refine_check::outer_value_images_are_not_reapplied ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.00s` |
| 9 | `typeck::tests::refine_check::close_call_result_drops_slots_inside_function_types`（入れ子の関数型の深さ） | `test typeck::tests::refine_check::close_call_result_drops_slots_inside_function_types ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1871 filtered out; finished in 0.00s` |

完了条件の 1 と 2 の関数の本体は、`Integer{v | x <= v}` を `return x` で返す形にした。
単位の例の `Integer{v | v = x + 1}` を `x + 1` で返す本体は、演算子の結果が関係を
持たないため（J-R10b-1b・L-R10b.b・.30 の担当）この単位の前は E0474 であり、E0474 は
`.30` まで解けない（第 8 節）。呼び出しの結果が引数のスロットを参照する形と、直接・
閉じるの二つの経路は同じである。

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/CheckInfer.lean` の `.call` の腕の `exprAs`（`inferLe r (target.shiftV k 0)` を全引数の `env` の下で） | `inc(p)` を `Integer{v \| 0 < v}` の注釈へ（義務の文脈に `Arg{call, 0}` があり、`from` は閉じる前の型） | 同じ呼び出しを `Integer{v \| 100 < v}` へ（E0474） |
| 2 | `S.CheckOuterValues.outerValues?`・`outerTypeWithValues`、`S/OuterValueExamples` | `bind y <- inc(p)` の後の `needPositive(n: y)`（E0474 にならない）。`y` の型は `Integer{v \| p <= v ∧ v = y}` で、スロットを持たず `p` を持つ | 0 から `0 < v` の局所を `needPositive` へ（E0474） |
| 3 | 上の不変条件 | 六経路・入れ子・再並べ・パイプを通る試料の全義務 | 無し（不変条件の検査。スロットを持たない型を検査する） |
| 4 | `E_CallDirect` の `bindParams Γ ss.types` | `f(x: k(m: n), n: n)`（`f(n: Integer, x: Integer{v \| v <= n})`、`k(m) -> Integer{v \| v <= m}`） | `k(m) -> Integer{v \| m <= v}` の同じ呼び出し（E0474。内側の結果は `v <= n` を満たさない） |
| 5 | `outerValues?` の六つの経路（直接・動的・パイプの引数付き二つ・パイプの適用二つ） | 直接 `inc(x: p)`、動的 `f(x: p)`、`0 \|> keep(n: q)`、`0 \|> f(n: q)`、`p \|> inc`、`p \|> f` | 直接 `inc(p)` を `Integer{v \| 100 < v}` へ（E0474） |
| 6 | `recordFields` の宣言順と `slots` の番号 | `f(x: q - 1, n: q)` の結果（`n <= v`）を `needAtLeast(n: q, v: y)` で使う | `needAtLeast` の行き先を `n + 1 <= q` に（E0474） |
| 7 | `CheckOuterValues.valueSlotsFree` と `outerType` | 入れ子のリストの結果を `List[Integer]` に閉じる（スロットを残さない） | 閉じた `List[Integer]` を `List[Integer{v \| 0 <= v}]` へ（E0474） |
| 8 | `S/OuterValueCases.simultaneous_original_images` | 二つのスロットの像を同時に置き換える（`v = local + slot1 + 7` を期待し、像の `slot1` へ 7 を再適用しない） | 無し（`close_call_result` の直接の検査） |
| 9 | `S/OuterValueCases.nested_fallback_and_binders` | `function(y: Integer) -> Integer{v \| v <= slot}` から内側の層を除く | 無し（同上） |

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: 呼び出しの結果型が引数のスロットを
   参照するとき、(a) 期待型の位置（束縛の注釈・`return`・`resume`・定数の本体・本体の末尾）の
   義務を全引数の文脈の下で検査すること、(b) それ以外の位置の式の型を値の項で閉じること、
   (c) 閉じた型にスロットを残さないこと、(d) 六つの呼び出しの経路で同じ閉じ方をすること、
   (e) 名前の並べ替えで署名の位置を使うこと、(f) 値でない引数の層を残さないこと、
   (g) 入れ子の内側のスロットを残さないこと、(h) 像へ再適用しないこと、(i) どの義務の型にも
   文脈に無いスロットを残さないこと。これらは別々の契約である。
2. **失敗する現実的な退行**: 閉じた型を `expr_types` に書き戻す（交換の書き出しが
   `Ty::Refined` で panic する）、期待型の位置で `from` を閉じた型にする（`inc(p)` の注釈が
   E0474 に戻る）、`call_contexts` の代わりに呼び出しの外の文脈を使う（スロットが文脈に
   無く `IllSorted(UnboundVar(ArgSlot))` になる）、スロットの番号に書いた順を使う
   （名前の並べ替えの行が E0474 になる）、値でない引数の層を残す（`f(x: q - 1, n: q)` の
   層が消えず、`needAtLeast` の行が変わる）、像へ置換を再適用する（8 の期待が
   `local + 7 + 7` になる）、入れ子の内側の層を残す（`List[Integer{v | …}]` が残り、
   `takeZero` の行と内部の不具合の不在が変わる）、診断に `ArgSlot` を出す（第 8 節 (c) の
   表示が `#32.0` に戻る）。
3. **既存のテストがその失敗を捕まえない理由**: `.15` の試験は引数・リスト・record の
   *スロット* の型と義務を確かめるが、呼び出しの結果型を閉じる処理・期待型の下の検査・
   六つの経路・入れ子・再適用の禁止は確かめていない。`.14` の試験は名前付きの引数の
   スロットの深さを確かめるが、結果型の閉じ方は確かめていない。既存の
   `dependent_refinement_equality_keeps_value_binding_identity` は結果型のスロットを
   閉じないことを `.15` の時点の期待として記録しており、この単位の受理の追加とは
   別の形（`n: n` と `value: value` の引数）を確かめている。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の `CallResult`・
   `Closing`・`Body::call_results` と非公開の補助だけで、公開の範囲を広げていない。
   `calls` の既存の非公開の補助を `pub(super)` にし、`generate::apply` に式のノードを
   渡した（同じクレートの内側だけ）。既存の `value_candidate`・`value_term`・
   `field_relation` の作り方は変えていない。

削除した試験は無い。`#[ignore]` は足していない。試験の行数は
`src/typeck/tests/refine_check.rs` が +607、`src/typeck/tests/refinement.rs` が +34、
本番のコードが +1212 −16（第 1 節）。

## 5. 共通の指示の 9 の grep

```text
$ git diff 395af3fdf5e4ff69865648f909ba33a7e09a50c3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの中にも、この形の行は無い（`unwrap_or`・`unwrap_or_else`・`try_from` を
使った）。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 22.45s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0。`cargo fmt --all` の後に再実行） |
| 単位の途中の検査 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 1.28s` |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::` | `test result: ok. 231 passed; 0 failed; 0 ignored; 0 measured; 1641 filtered out; finished in 14.86s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1840 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.48s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.13s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.31s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.64s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| 名前付きの引数の統合試験 | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s` |
| 反例の台本（読むだけ） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0`（`expected.tsv` は変えていない） |

lib の試験は 1831 件から 1840 件になった（この単位の 9 件が増えた）。ゴールデンと反例の
台本の期待は変わらず、`.diag.json` も `expected.tsv` も書き換えていない。

## 7. 性能の測定（申し送り (a)）

入力は `<tmp>/perf/` に置いた。`wide20.bnt` は 20 引数の関数を、19 個の依存する結果を
返す呼び出しと 1 個の値で呼び、注釈の無い束縛で受けて `needAtMost` へ流す形である。
`nest50.bnt` は依存する結果を返す 1 引数の関数の呼び出しを 50 段入れ子にした形、
`wide40.bnt` は 40 引数、`nest100.bnt` は 100 段にした形である。比較は基準のコミット
`395af3fdf5e4ff69865648f909ba33a7e09a50c3` を `git archive` で `<tmp>/base/` に写して
ビルドした版と、この作業の版である（どちらも debug ビルドの `check`、macOS の
`/usr/bin/time -l`、時間は定常状態の 1 回、メモリは maximum resident set size）。

| 入力 | 基準の版 | この作業 |
|---|---|---|
| `wide20.bnt`（20 引数） | 0.06 秒・35.2 MB・**終了状態 3**（`IllSorted(UnboundVar(ArgSlot { call: NodeId(135), index: 19 }))`） | 0.06 秒・35.6 MB・終了状態 0（受理） |
| `wide40.bnt`（40 引数） | 0.07 秒・36.8 MB・終了状態 3（`index: 39`） | 0.07 秒・37.0 MB・終了状態 0 |
| `nest50.bnt`（50 段） | 0.07 秒・37.1 MB・終了状態 3（`index: 0`） | 0.08 秒・37.2 MB・終了状態 0 |
| `nest100.bnt`（100 段） | 0.08 秒・39.0 MB・終了状態 3（`index: 0`） | 0.10 秒・39.1 MB・終了状態 0 |

引数を 20 から 40、入れ子を 50 から 100 へ倍にしても、時間は 0.01〜0.02 秒、メモリは
1.4〜1.9 MB しか増えない（基準の版も同じ入力の間で 1.6〜1.9 MB 増えており、増分は
処理系全体の型と表の大きさによるもので、閉じ方だけの増加ではない）。呼び出しの文脈で
作る義務の前提は引数の数に比例し、入れ子の深さでは積み上がらない（入れ子の各呼び出しの
文脈はその呼び出しの引数だけを持つ）。E0475（手数の打ち切り）はどの入力でも出ない。
基準の版はどれも `UnboundVar(ArgSlot)` で終了状態 3 になっており、この単位がその不具合を
受理へ変え、時間とメモリを増やしていないことを同じ入力で比べた。

## 8. 申し送りの確かめ

### (a) 前提の育ちと二乗の時間

第 7 節。20 引数・50 段で基準の版と同じ時間・メモリで、倍にしても増分は小さい。E0475 は
出ない。`obligation_context` の絞り込み（.15L）はそのままで、呼び出しの文脈の `Arg` の
節は引数の数だけ残る。

### (b) 誤りの回復の途中の流れ

閉じるのは、閉じる前の型と全スロットの型が確定していて誤りを含まない呼び出しだけである
（`close_call_results` の `unresolved_type`・`contains_error` の判定と `call_slots` の
`None`）。型が未確定・誤りの流れには関係も閉じた型も足さず、従来の型と義務を保つ。
`close_type_in` も、確定した型が閉じる前の型と構造で等しいときだけ置き換える。反例の
台本（87 件）は `misses=0` で、終了状態 3 の行は増えていない。

### (c) 診断の表示

- 閉じた型・期待型の位置の義務の診断は、`slot_bases` に記録した *閉じる前の型の芯*
  （例: `Integer`）を出す（`finish_refine_obligations` の E0401 の表示）。`.15` の
  `finish_slot_values`・`finish_binding_values` は `slot_bases` を上書きせず、閉じる
  段が記録した芯を残す（`entry().or_insert_with`）。
- 閉じた型そのもの（`Local` の項を含む）は診断に出さない。`Ty` の表示は `Local` を
  `#<番号>` と書くため、そのままでは利用者に読めない。閉じた型が入るのは義務の `from`・
  値の文脈・注釈の無い束縛の seed であり、`to` は署名の型（`Bound`）である。この単位の
  試験と反例の台本で確かめた範囲では、診断に `#` は出ない。
- 制約の段で `ArgSlot` を参照する型が出る診断（下の E0401 の申し送り）は、`ArgSlot` を
  含む型の篩を落として表示する（`solve.rs` の `render_failure`）。この変更の前は
  `Integer{v | #32.0 <= v}` と内部の番号を出していた。いまは `Integer` と `Integer` に
  なり、番号は出ないが、型の違いが見えない診断になる（下の E0401 が直れば消える）。

### 前の群のレビューと取りまとめの申し送り

- **群 A の前からある E0401**（`f(n: Integer{v | 100 < v}) -> Integer{v | n < v}` を
  `bind x <- f(n: m)` と呼ぶ形）: **受理へ移らない。** `f(n: m)` は名前付きの引数なので
  呼び出しの解決が後回しになり、束縛の注釈の流れ（優先度 Declared）が、結果の制約より先に
  呼び出しの結果の型変数を注釈の *基の型* へ結ぶ。閉じるのは解いた後（`finish`）なので、
  この順序を変えられない。位置呼び出しの 1 引数の形（`inc(p)`）と、注釈の無い束縛
  （`bind y <- f(n: m)`）は受理する。名前付きの引数の呼び出しを、呼び出し先の契約が
  決まっていれば生成の時点で解決する変更を試すと、`prepared_named_calls_…`・
  `typeck::scope::local_tests` の 4 件・`dependent_refinement_equality_…` の 6 件が落ちた
  ので、この単位では採らずに戻した。同じ形は依存しない結果型（`pos(n: 1)`）でも E0401 に
  なる（前からある）。直す単位は取りまとめが決める。
- **`id[T](x: T) -> T` を篩型の局所で呼ぶ形**: **受理へ移らない。** 実引数の関係
  `R(a, t)` は `finish` で作るため、解く段で型引数 `T` は実引数の *関係の前* の型
  （リテラルなら基の型 `Integer`）と単一化され、結果型は `Integer` になる。注釈
  `Integer{v | 0 < v}` を満たせず E0474 である（`bind q: Integer{v | 0 < v} <- id(x: p)`）。
  `T` を篩型に推論するには、関係の型を解く前に作る（.15 の作り直し）か、型引数の推論を
  やり直す必要がある。この単位の閉じ方は、結果型がすでに `ArgSlot` を持つ形だけを扱う。
- **群 B のレビュー（RV-R10b.B）の深さの試験**: `.14` の
  `typeck::tests::refine_check::named_argument_slots_keep_nested_function_depth`
  （入れ子の関数型の引数 `b` の篩が前の引数 `a` を指し、外の呼び出しの `ArgSlot` と
  取り違えない形）が lib 全件の中で通っている。この単位の閉じ方は `Bound` の番号を
  移さず（像は `Local`・リテラルだけ）、`ArgSlot` の `index` を署名の位置として使う。
  入れ子の関数型・リストの内側のスロットは層を除く（第 3.1 節の 7・9）。

## 9. 計画からのずれと申し送り

| ずれ | 内容と理由 |
|---|---|
| `close_call_result` に `&AdtTable` を足した | Lean の `outerValues?` は宣言表 `D`（`dataConstructors`）を受ける。データのスロットの構成子の列を引くのに要る。署名の下書きには無い引数だが、lean/plan.md 第7.2.5節の Lean の形に合わせた。 |
| `generate::apply` に適用の式の `NodeId` を足し、`apply_dependent` を足した | 六つの経路のうちパイプの適用（`x |> f`）は `calls::generate` を通らない。結果型が引数のスロットを参照するときだけ、`calls::resolve_arguments` と同じ文脈・スロット・義務を作る。それ以外のパイプの適用の型付けは変えていない。 |
| `src/typeck/context.rs`・`solve.rs`・`tests/refinement.rs` を触った | 第 1 節。`finish_refine_obligations` の手順、診断の表示、完了条件の試験の置き場所に必要だった。 |
| 完了条件の 1・2 の本体を `Integer{v \| x <= v}`・`return x` にした | `Integer{v \| v = x + 1}` を `x + 1` で返す本体は、演算子の結果が関係を持たないため `.30`（J-R10b-1b・L-R10b.b）まで E0474 である。呼び出しの結果が引数のスロットを参照する形と、直接・閉じるの二つの経路を同じに保った。 |
| 期待型の位置の種類 | 束縛の注釈・`return`・`resume`・定数の本体・本体の末尾（`FnBody`・`LambdaReturn`）を直接の位置とした。`if`・`match` の枝（`IfBranches`・`MatchArms`）は、Rust が合流の変数を経由して期待型を後から受けるため、閉じる側にした。Lean の期待型の無い `if` は枝を閉じた型で合わせるので整合するが、期待型のある `if` の枝では Lean より狭い可能性が残る（`.20` の合流の担当）。 |
| 入れ子の内側の閉じ方 | Lean の `outerValues?` は頂上の層だけを除き、内側の自由スロットを残しうる（`S.OuterValueCases.nested_fallback_and_binders`）。処理系は内側の層も除き、自由なスロットを残した型を検査に使わない（狭める側）。受理は Lean の範囲を超えない。 |
| 診断の表示 | `ArgSlot` を含む型は篩を落として表示する（第 8 節 (c)）。名前付きの引数の E0401 の表示が `Integer` と `Integer` になるのは、その E0401 自体が上の申し送りの不具合であるため。 |

申し送り:

1. 名前付きの引数の呼び出し（複数引数の呼び出しは名前付きが必須）で、依存する結果型を
   注釈へ流す形は E0401 のままである。呼び出しの解決を生成の時点へ前倒しするか、
   注釈の流れを呼び出しの解決の後へ回す設計が要る（`.14`・`solve` の担当。第 8 節）。
2. `id[T](x: T) -> T` の型引数を実引数の関係の型へ推論する形は E0474 のままである。
   `.15` の `R(a, t)` を解く前に作るか、型引数の推論をやり直す必要がある。
3. `if`・`match` の枝を期待型の下で直接に検査する形（Lean の `inferBlockExpectedFuel` の
   `exprAs`）は `.20` の合流と合わせて扱う。この単位では枝を閉じた型で合わせている。
4. 診断の表示で、`Local` の項を局所の名前にする改善（`Ty::show` の側）はしていない。
   閉じた型を診断に出す必要が生じたら、`TyNames` を使う表示の変更が要る（`types/mod.rs`）。
5. 反例の台本の `expected.tsv` は変えていない。`now` の列で `misses=0`。
6. 引数の位置の一部が不正で、その呼び出しのスロットの型を揃えられないときは、閉じずに
   従来の型と義務を保つ（`call_slots` が `None` を返す）。誤りの回復の途中の型に閉じた型を
   足さない側に倒している。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読んだ。どれも受け入れる。
  - `close_call_result` に宣言表を足したのは、Lean の `outerValues?` の形に合わせたものである。
  - パイプの適用の経路を足したのは、六つの経路をそろえるためである。
  - 入れ子の内側の層も除くのは、Lean より狭い側の選択である。
  - `if`・`match` の枝を閉じた型で合わせるのは .20 の合流の担当とした。これも Lean より狭い側の差である。
- 受理を広げる変更なので、取りまとめが取り込み前（`395af3fdf`、R10b.15L の取り込み）とこの単位の debug の実行ファイルで、依存する結果型の呼び出しの探りを 24 本走らせて比べた。取り込み前は、結果型が引数のスロットを参照する呼び出しの多くが処理系の不具合（終了状態 3）だった。
  - 受理:
    - `pick(a: Integer, b: Integer) -> Integer{v | v = b}` を `pick(a: 0, b: 5)`・`pick(b: 5, a: 0)` と呼んで注釈の無い束縛を経て、または直接に篩付きの引数へ渡す形。
    - 位置引数の `inc(p)` を篩付きの注釈へ流す形。
    - `bind y <- inc(x: 1)` の後に篩付きの引数へ渡す形。
  - E0474:
    - スロットを取り違えると偽になる `pick(a: 5, b: 0)`・`pick(b: 0, a: 5)`。
    - 値でない引数 `pick(a: 5, b: g())`。
    - 入れ子の `pick(a: 1, b: pick(…))`。内側の呼び出しは値の式でないので、外側の層を除く。
    - `pick(a: m, b: m)`（`m: Integer`）。
    - リストの要素の呼び出し。
    - `inc(p)` を `1 < v` の注釈へ流す形。
- 名前付きの引数の呼び出しの結果を、期待型の位置（束縛の注釈・`return`）へ流す形は E0401 のままである。例は `bind y: Integer{v | 0 < v} <- inc(x: p)` と `return pick(a: 0, b: m)` である。
  - 結果型が引数に依存しない `pos(n: 1)` でも同じで、.23 の版からある狭さである。
  - Lean は受理するので、処理系の方が狭い。
  - 取りまとめは、これを新しい単位 .16b で直すことにした（units.md・plan.md）。
- 関数値の呼び出し `bind h <- pick` の後の `h(a: 0, b: 5)` は E0401 である。.17 の担当である。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work: `scripts/check.sh --level work --base 395af3fdf5e4ff69865648f909ba33a7e09a50c3 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`（前の単位と同じ）。
  - 終了 0、約 290 秒。
  - lib 1,840 件（ignored 32）。
  - `desugar_export` 54 件。
