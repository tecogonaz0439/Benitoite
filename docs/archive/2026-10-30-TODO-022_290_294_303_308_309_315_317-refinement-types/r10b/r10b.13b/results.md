# R10b.13b 注釈の契約を結んだ変数の流れ — 結果

2026-11-15。注釈を持つ束縛の変数を生成の時点で注釈の型へ結び、`flow_pair` の
例外 (a) を無くす単位である。基準のコミット（B_WORK）は
`77c6dd3eeb181bb87ccfafffde01f9defd5a1abe`（R10b.13a の取り込み後）。作業の
ブランチは `m014/r10b.13b` である。`<repo>` はリポジトリの根を指す。

## 1. 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | 注釈を持つ束縛の一番外側の変数を、`bind_stmt` が生成の時点で注釈の既知の型へ結ぶようにした。補助の `pattern_with_annotation`（非公開）を足し、`pattern` は注釈なしでこれを呼ぶ。 |
| `crates/benitoite/src/typeck/solve.rs` | `flow_pair` の例外 (a)（出どころが注釈の契約を結んだ変数なら篩を消さない）を消した。 |
| `crates/benitoite/src/typeck/solve/provenance.rs` | 不要になった `has_binding_contract` を消した。`binding_contracts` の記録と読み取りの仕組みは残した。 |
| `crates/benitoite/src/typeck/context.rs` | `Mismatch` の報告を、その本体に型の誤り（E04 の符号）が既にあるときは出さないようにした。位置は問わない。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の二つの試験を足した。 |

`crates/benitoite/src/typeck/tests/refinement.rs` と
`docs/…/r10b/sweep/expected.tsv` は、期待の変わる行が無かったので変えていない。

## 2. 実装の概要

### 2.1 注釈を持つ束縛の変数を生成の時点で結ぶ

`bind_stmt` は、注釈 `T` に対して `target = solver.known(annotation)`（注釈を
束縛に持つ既知の型変数）を作り、値から `target` への流れと義務を積む。変更前は
この後に `pattern` が変数のための新しい型変数を作り、`Equal(target, pattern)` で
後から結んでいた。優先度が `Declared` の戻り値の流れは通常の制約より先に解かれる
ため、注釈付きの変数が未束縛のまま戻り値の流れに会うと、変数が行き先の篩型へ
結ばれ、注釈の流れの義務が自明な一致になっていた（P3 が禁じる形）。

変更後は、注釈を持つ束縛の一番外側のパターンが `Var` のとき、その変数の型を
生成の時点で注釈を指す既知の型変数にする。この変数は `solver.known` で作り、
`target` を指す。`target` は注釈を束縛に持つので、制約を解く前から `zonk` が
注釈の型を返す。変数の局所と値の文脈にはこの既知の変数を入れ、注釈の流れの
義務の `to`（`target`）を指す。注釈の流れが型の誤りになったときの誤りの印は
`target` に付き、変数の型は `target` を指すので、変数の使い先へも今までどおり
伝わる。

`Ctor`・`Record`・`List` などの入れ子のパターンは、注釈の型と構造の等号で結ぶ
従来の経路のままである。例外 (a) は一番外側が `Var` の注釈付き束縛だけの問題
だったので、その経路を無くせば足りる。

### 2.2 例外 (a) と `has_binding_contract` を消す

`flow_pair` から、出どころが `binding_contracts` に載っている変数で行き先に篩が
あるとき、篩を消さずに返す分岐を消した。例外 (a) の唯一の呼び出し元だった
`has_binding_contract` も消した。`binding_contracts` 自体は `record_binding` が
注釈付きの変数を値の由来から外すために残しており、その記録は変えない。

### 2.3 `Mismatch` を型の誤りの後に重ねない

`finish_refine_obligations` の `Mismatch` の報告で、同じ位置に誤りがあるかを
見る条件を、その本体に型の誤り（E04 の符号。02-10 の表）があるかへ広げた。
分解の不一致は、誤りから回復した型（未確定の変数が `Unit` になった形など）を
比べていることがあり、その本体に既に型の誤りがあれば、その報告を主とすれば
足りる。判定と `RefineResult` は変えない（`Mismatch` のまま記録する）ので、
受理・拒否は変わらない。エフェクトの誤り（E05）だけでは型は回復しないので、
抑制の条件に入れていない。

## 3. 完了条件の確かめ

### 3.1 `typeck::tests::refine_check::annotated_binding_flows_to_weaker_return`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::annotated_binding_flows_to_weaker_return
test typeck::tests::refine_check::annotated_binding_flows_to_weaker_return ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1836 filtered out; finished in 0.17s
```

入力は Lean が受理する形である。

```text
function f(x: Integer{v | 5 < v}) -> Integer{v | 0 < v}
  bind y: Integer{v | 5 < v} <- x
  return y
end function
```

`refine_results` が空でなく、全て `Accepted` であることを確かめる。変更前は
`bind` の位置に「expected `Unit`, found `Integer{v | 5 < v}`」の E0401 と、
`return y` の位置に「expected `Integer{v | 0 < v}`, found `Integer{v | 5 < v}`」の
E0401 を出して拒否していた。同じ試験で、注釈の篩を消して受理しないことも確かめる。
出どころが `Integer{v | 0 < v}` だけで注釈が `Integer{v | 5 < v}` の形は、
Lean の `E_Refine` が `5 < x` を導けないので E0474 になる。

### 3.2 `typeck::tests::refine_check::mismatch_is_not_reported_after_type_error`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::mismatch_is_not_reported_after_type_error
test typeck::tests::refine_check::mismatch_is_not_reported_after_type_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1836 filtered out; finished in 0.07s
```

入力は、不変の位置の `Mismatch` になる束縛と同じ本体に、別の型の誤りを置いた形で
ある。

```text
function f(r: Reference[Integer{v | 0 < v}], n: Integer) -> Unit
  bind s: Reference[Integer] <- r
  bind t: String <- n
  return ()
end function
```

確かめることは三つである。誤りはちょうど一つで、その符号は E0401 である。
`bind s` の値 `r` の位置に誤りを重ねていない。そして `Mismatch::Invariant` の
判定は `refine_results` に残っている（検査を弱めていない）。変更前の同じ位置だけを
見る条件では、`bind s` の位置にも E0401 が出て誤りが二つになっていた。

### 3.3 R10b.13 の完了条件の試験

すべて `cargo test -p benitoite --lib -- --exact <名前>` で実行した。各行の
`test result` は共通で
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1836 filtered out`
である（末尾の所要時間だけが異なるので省略する）。

| # | 名前 | 出力 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::source_only_parameter_refinement_is_rejected` | `test ... ok` / `test result: ok. 1 passed; ...` |
| 2 | `typeck::tests::refine_check::list_forget_is_accepted` | 同上 |
| 3 | `typeck::tests::refine_check::reference_is_invariant` | 同上 |
| 4 | `typeck::tests::refine_check::nested_list_refinement_is_decided` | 同上 |
| 5 | `typeck::tests::refine_check::value_route_needs_base_fit` | 同上 |
| 6 | `typeck::tests::refine_check::function_argument_contravariance_is_decided` | 同上 |
| 7 | `typeck::tests::refine_check::data_covariance_is_decided` | 同上 |
| 8 | `typeck::tests::refine_check::no_pending_for_decomposition` | 同上 |
| 9 | `typeck::tests::refine_check::route_combinations_prefer_internal_failures` | 同上 |
| 10 | `typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity` | 同上 |
| 11 | `typeck::tests::refinement::sweep_counterexamples_use_lean_decisions` | 同上 |
| 12 | `typeck::tests::refine_check::results_align_with_obligations` | 同上 |
| 13 | `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot` | 同上 |
| 14 | `typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter` | 同上 |
| 15 | `typeck::tests::refinement::undecided_obligation_is_rejected_with_pending_code` | 同上 |
| 16 | `typeck::tests::refinement::external_refinements_are_rejected_by_declaration_and_caller` | 同上 |
| 17 | `typeck::tests::refinement::flow_to_unrefined_type_keeps_no_outcome` | 同上 |

### 3.4 R10b.13a の試験

| 名前 | 出力 |
|---|---|
| `typeck::tests::refine_check::dependent_binder_does_not_escape_through_type_variable` | `test ... ok` / `test result: ok. 1 passed; ...` |
| `typeck::tests::refine_check::dependent_binder_escape_to_depth_zero_is_rejected` | 同上 |
| `typeck::tests::refinement::dependent_refinements_compare_after_normalization` | 同上 |

### 3.5 反例の台本の `now` の列

```text
$ bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite now
column=now
misses=0
```

`undecided` は出ていない。`misses=0` なので `expected.tsv` の `now` の行は
変えていない。

## 4. 局所の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.36s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 14.01s`（警告なし） |
| `cargo fmt --all -- --check` | 差分なし（終了 0） |
| `cargo test -p benitoite --lib`（全体） | `test result: ok. 1805 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 90.88s` |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.51s` |
| `cargo test -p benitoite --test declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 22.01s` |

lib 全体・golden・`declarations` は、注釈付きの束縛の型と診断の変更が他の試験へ
及ばないことの確認として実行した（単位の「途中の検査」と、`.13` の work で落ちた
`declarations` の回帰の確認）。作業末の `scripts/check.sh --level work` と
`check-formal.sh` は、依頼の補足のとおり走らせていない。1 コマンドが 20 分を
超えたものは無い。

## 5. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `annotated_binding_flows_to_weaker_return` は、注釈を持つ束縛の変数が生成の
   時点で注釈の型に確定し、優先度の高い戻り値の流れに先に結ばれないという不変条件
   を守る。観察できる契約は、Lean が受理する形（`5 < v` の注釈と `0 < v` の
   戻り値）が受理され、`refine_results` が全て `Accepted` になることと、注釈より
   弱い `0 < v` の出どころを `5 < v` の注釈で受ける形が E0474 で拒否されること
   である。後者の拒否の行は、注釈の篩を消して受理する退行を捕まえる。
   `mismatch_is_not_reported_after_type_error` は、本体に型の誤りがあるときに
   回復した型から作った `Mismatch` の E0401 を重ねないという診断の契約を守る。
   同時に、`Mismatch` の判定と `RefineResult` は残ることを確かめ、検査そのものを
   弱めていないことを観察する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   `bind_stmt` が注釈付きの変数に新しい型変数を作る形へ戻す（または `flow_pair` の
   例外 (a) を戻す）と、`annotated_binding_flows_to_weaker_return` は変更前の
   E0401 で失敗する。注釈の変数を戻り値の型へ先に結ぶ退行でも失敗する。注釈の篩を
   消して流れを通す退行では、同じ試験の拒否の行（E0474）が失敗する。
   `Mismatch` の抑制を同じ位置だけに戻すと `mismatch_is_not_reported_after_type_error`
   は誤り二つで失敗する。`Mismatch` を無条件に黙らせると `reference_is_invariant`
   と、この試験の `Mismatch::Invariant` の確認が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の `annotation_with_matching_refinement_is_accepted` は戻り値が `Unit` で、
   注釈の流れと戻り値の流れが競合しない。`reference_is_invariant` は `Mismatch` の
   報告を確かめるが、同じ本体に別の型の誤りを置いていない。反例の台本にも、注釈の
   契約を結んだ変数を弱い戻り値へ流す形と、型の誤りの後の `Mismatch` の行が無い。
   境界は型検査の入口（`check_files`）なので、そこへ二つを置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。`pattern_with_annotation` は本番の `bind_stmt` が使う非公開の補助で
   あり、試験のための分岐ではない。`has_binding_contract` は不要になったので
   消した。試験は既存の `check_files` と `accepted` だけを使っている。

## 6. 共通の指示の 9 の grep

```text
$ git diff 77c6dd3eeb181bb87ccfafffde01f9defd5a1abe -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了 1 は一致が無いこと）
```

試験のモジュールの外に、この grep に当たる追加の行は無い。`unwrap()`・
`expect()`・`as` の数値の変換・`equal(` の新しい行は、今回の変更には無い
（`u32::try_from` と `unwrap_or` を使った）。

## 7. 計画からのずれと申し送り

1. **注釈付きの変数は、注釈の型そのものではなく、注釈を指す既知の型変数へ
   結んだ。** `bind_stmt` が注釈の流れの行き先に使う `target` を指す変数を、
   パターンの生成の時点で `solver.known` で作っている。生の注釈の型を変数の型に
   すると、注釈の流れが失敗したときの誤りの印が変数の使い先へ伝わらない。
   `target` を指す既知の変数にすれば、誤りの印と型の同一性を今までどおり保てる。
   署名は変えていない。
2. **`Mismatch` の抑制の条件を「本体の型の誤り（E04 の符号）」にした。** 単位の
   文面の「型の誤り」を、`diag/codes.rs` の E04（型）の区分で読んだ。エフェクトの
   誤り（E05）だけの本体では抑制しない。同じ位置だけを見る変更前の条件より広いが、
   本体に型の誤りがあるときだけであり、`Mismatch` の判定と `RefineResult` は
   残るので受理・拒否は変えない。もし「本体のどの誤りでも抑える」の意図なら、
   条件を `diagnostic.is_error()` に広げる（試験の入力は E0401 なので、どちらでも
   通る）。
3. **`has_binding_contract` を消した。** 例外 (a) の撤去で読み手が無くなった。
   `binding_contracts` の記録の仕組みは残しており、`record_binding` の呼び出しと
   既存の読み取り（`known_value_part`・`refresh_diagnosed`・`record_value`・
   `build_value`・`pending_closure`）は変えていない。単位の「不要になれば消す」に
   従った。
4. **`tests/refinement.rs` と `sweep/expected.tsv` を変えていない。** R10b.13 の
   完了条件の試験と R10b.13a の試験は期待を変えずに通った。反例の台本も
   `misses=0` で、変わる行が無かった。
5. **変更前の再現と、抑制の回帰の確認。** 注釈付きの束縛の再現（`x` の
   `Integer{v | 5 < v}` を `bind y: Integer{v | 5 < v}` で受けて `-> Integer{v | 0 < v}`
   を返す形）は、変更前の実行ファイルで `bind` の位置に
   `expected \`Unit\`, found \`Integer{v | 5 < v}\`` の E0401 を出し、変更後は
   終了 0 で受理した。`Mismatch` の試験の入力は、抑制を変更前の同じ位置だけの
   条件へ一時に戻すと `bind s` の位置の E0401 が加わって誤りが二つになり、
   現在の条件では一つになることを確かめた（一時の変更は残していない）。
6. **R10b.13a の申し送りとの関係。** `bind` の `sanitize_value_scope`（型変数へ
   結ぶ前の `Bound` の除去）と `flow_pair` の例外 (b) の制限は変えていない。
   例外 (a) を消したことで、注釈付きの変数が `binding_contracts` を通って
   行き先の篩へ結ばれる経路は無くなった。これにより「深さの違う同じ番号の
   `Bound` を `(Refined, Refined)` の等号へ渡さない」という .13a の前提は、
   この単位の経路では `bind` の除去だけに頼る。新しい経路を足すときは、
   このことを確かめる必要がある。
7. **走らせていない検査**: 作業末の `scripts/check.sh --level work`（固定集合の
   全体）と `check-formal.sh` は、依頼の補足のとおり走らせていない。Lean の定義は
   変えていない。`release_stack` も、この単位の完了条件に無いので走らせていない
   （R10b.13 の完了条件には含まれるが、変更は型検査の生成・解く段と診断だけで、
   スタックの深さを変えない）。取りまとめが work で確かめること。
8. **見込みと時間**: 見込みは 45〜90 分だった。原因の特定（優先度 `Declared` の
   戻り値の流れがパターンの等号より先に解かれ、変数が行き先の型へ結ばれること）に
   時間を使ったが、見込みの範囲に収まった。1 コマンドが 20 分を超えたものは無い
   （lib 全体が 90.88 秒、golden が 65.51 秒、`declarations` が 22.01 秒）。

## 取りまとめの確かめ（2026-11-15）

- 第7節のずれを読んだ。どれも受け入れる。変数を注釈の型そのものでなく注釈を指す既知の型変数へ結んだのは、注釈の流れの誤りの印を変数の使い先へ伝えるためで、注釈の型は解く前に確定する。`Mismatch` の抑制を本体の型の誤り（E04）に広げても、抑えるのは既に誤りがある本体だけなので受理は変わらない。
- 受理を広げる変更なので、取りまとめが取り込み前（`77c6dd3ee`）とこの単位の debug の実行ファイルで同じ探りの入力を走らせて比べた。受理へ移ったのは、Lean が受理する二つの形だけだった。
  - `x: Integer{v | 5 < v}` を `bind y: Integer{v | 5 < v}` で受けて `-> Integer{v | 0 < v}` を返す形。
  - `List[Integer{v | 5 < v}]` を同じ注釈で受けて `List[Integer{v | 0 < v}]` を返す形。
- 次の形は、どちらの版でも拒否のままだった。取り込み前の E0401 の多くが E0474 に変わった。
  - 注釈より強い戻り値（`10 < v`）や引数へ流す形。
  - 注釈が篩を忘れた後に強い戻り値へ返す形（`0 < v` の注釈から `5 < v` の戻り値）。リストの形と、注釈を二段に重ねた形も同じである。
  - 依存する篩 `n < v` の注釈から `0 < v` へ返す形。
  - 篩の無い出どころを篩付きの注釈で受ける形。
  - `Reference` の不変の位置で篩の違う注釈を付ける形（E0401）。
  - 関数型の注釈の反変に反する形。
- 対照の、依存する篩をそのまま返す形と、`id[T]` の中の注釈付きの束縛は、どちらの版でも受理した。処理系の不具合（終了 3）は出ていない。
- 前からある狭さ: 篩付きの引数を持つ関数の値を呼ぶ形（引数の `h: function(a: Integer{v | 5 < v}) -> Integer` を `h(a: 6)` と呼ぶ形、関数を `bind h <- g` で受けて呼ぶ形）は、取り込み前から E0474（と E0401）で断る。この単位の変更とは関わらない。値の関数の呼び出しを扱う .17 へ申し送る。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 77c6dd3eeb181bb87ccfafffde01f9defd5a1abe --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（golden・declarations・named_arguments・checked_args・scoped_calls・scope_annotations・vm_handlers・desugar_export・coverage_export・random_programs）。終了 0、394 秒。lib 1,805 件（ignored 32）。
