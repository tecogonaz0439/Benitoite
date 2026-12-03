# R10b.30 比較・算術・負号の結果の篩

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `3aec065a13931d0c9394e66b38672bbb22f3dff5`（R10b.29 の取り込みの後）。
- 変えたファイル:
  - `crates/benitoite/src/typeck/generate.rs`（本体）
  - `crates/benitoite/src/typeck/refine_ctx.rs`（比較の層を枝の事実へ開く補助）
  - `crates/benitoite/src/typeck/tests/refine_check.rs`（完了条件の三試験と、旧 `operator_results_carry_no_refinement_yet` の更新）
  - `crates/benitoite/src/typeck/context.rs`（`resolve_pending_facts` で比較の層を事実に使う。**単位の「触るファイル」の外**）
  - `crates/benitoite/src/typeck/consts.rs`（幅の溢れの警告に基の型を出す。**外**）
  - `crates/benitoite/src/typeck/interval/domain.rs`（`IntKind::of_type` が篩を越えて基の型を見る。**外**）
  - `crates/benitoite/src/typeck/tests/refinement.rs`（旧「演算子の結果は基の型」の二試験を L-R10b.b の範囲に更新。**外**）
  - `crates/benitoite/src/typeck/effects/tests.rs`（`Lazy[Integer]` の要素に和の篩が残ることに合わせる。**外**）
  - `crates/benitoite/src/typeck/interval/identity/tests.rs`（定数の検査を本番と同じ流れにする。**外**）
- 続きの直し（取りまとめの依頼、`4567f072a` の上）で足したファイル:
  - `crates/benitoite/src/typeck/generate.rs`（リストの要素型の合流）
  - `crates/benitoite/src/typeck/context.rs`（`JoinRecord` のリストの欄）
  - `crates/benitoite/src/typeck/solve.rs`（リストの合流の決定）
  - `crates/benitoite/src/typeck/refine_ctx.rs`（同じ型どうしの合流）
  - `crates/benitoite/src/typeck/calls.rs`（リストを引数に持つ構成子の期待型からの型引数）
  - `crates/benitoite/src/typeck/tests/refine_check.rs`（`list_element_join_follows_lean`）
  - `crates/benitoite/tests/desugar_export/exchange.rs`（交換の書き出しが演算子の関係を基の型で読む。**試験の補助**）
- 公開の signature・構成子・関数の引数と戻り値は変えていない。`signatures.md` の `branch_fact` はそのまま置き、補助に `comparison_branch_atom`・`open_branch_atom_value` を足した。
- 単位の「触るファイル」の外へ出た変更は、いずれも L-R10b.b の結果の篩を既存の検査へ通すために必要だった。理由は第6節に書く。`expected.tsv` は変えていない。

## 2. 実装の概要

### 2.1 演算子の結果の型

`generate::binary_constraints` と `unary` で、被演算子の型が確定しているときにだけ、Lean の `SP.Entry.signature`（lean/plan.md 第7.2.9節）の関係を結果の型の頂上に付ける。

| 演算子 | 対象 | 結果の型 |
|---|---|---|
| `lt`・`le`・`gt`・`ge` | 整数八種（Byte を含む） | `Boolean{v \| v = true iff P}`。`P` は整数の `Lt`・`Le`（`gt`・`ge` は引数を入れ替える） |
| `lt`・`le`・`gt`・`ge` | Character・Decimal・Float64・Float32 | `Boolean{v \| v = true iff compare sort op lhs rhs}` |
| `add` | Integer・Integer8/16/32・UnsignedInteger16/32/64 | `T{v \| v = lhs + rhs}` |
| `sub` | 同上 | `T{v \| v = lhs - rhs}`（`lhs + -rhs` の形） |
| `neg` | Integer・Integer8/16/32 | `T{v \| v = -operand}` |

対象外（Float・Decimal の算術、乗算・除算・剰余、String の大小比較、多相の `eq`・`ne`、Byte の算術、符号なしの negate）は従来どおり基の型のままである。関係は `TermVar::ArgSlot` で被演算子を指し、`refine_ctx::close_call_result` で値の式の項に置き換える。両方の被演算子が値の式（`refine_value::value_candidate`）でないときは、両方のスロットを `None` にして層を丸ごと除く（Lean の `outerValues?`・`retainableLayer`）。

### 2.2 比較から枝の事実へ

`S/CheckInfer.lean` の `branchFacts` と同じく、`PendingFact`・`branch_atoms` で枝の事実を作る。比較の結果の層は `predicateIff (boolCond (var 0) true) P` なので、`refine_ctx::comparison_branch_atom` が真なら `P`、偽なら `not P` を返し、`context::resolve_pending_facts` がそれを事実にする。形は Lean の `predicateIff` の定義（右側は `not p`）に限る。`Eq` を使う言い換え（.29 の `conditional_limit` の形）は対象にしないので、その試験の拒否は変わらない。

### 2.3 既存の検査へ通すための直し

- 幅の溢れの警告（W0402）は、結果の型が篩型になっても幅の名前だけを出す（`consts.rs` で基の型に落とす）。
- 区間解析の `IntKind::of_type` は、演算子の結果が篩型になったので基の型を見る（`interval/domain.rs`）。
- 注釈の無い `return` は、値の関係を外へ出さずに基の型で流す（`erase_return_refinements`。関数型の内側の注釈した結果は残す）。これは Lean の `E_Lam` より狭い（第5節・第6節）。

## 3. 完了条件の確かめ

各コマンドはリポジトリの根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の出力を写す。

### 3.1 `typeck::tests::refine_check::comparison_condition_gives_branch_fact`

```
test typeck::tests::refine_check::comparison_condition_gives_branch_fact ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1942 filtered out; finished in 0.15s
```

`if x > 0` の真の枝で `needPositive(n: x)` を受理し、事実の葉に `0 < x` があること、偽の枝で `needPositive` を E0474 で断り、事実が `not (0 < x)` であることを確かめる。

### 3.2 `typeck::tests::refine_check::arithmetic_result_relation_follows_lean`

```
test typeck::tests::refine_check::arithmetic_result_relation_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1942 filtered out; finished in 0.15s
```

行は次のとおりである。

| 行 | 入力 | 期待 |
|---|---|---|
| add | `bind y: Integer{v \| x < v} <- x + 1` | 受理 |
| sub | `bind y: Integer{v \| v < x} <- x - 1` | 受理 |
| neg | `bind y: Integer{v \| v = -x} <- -x` | 受理 |
| width | `bind y: Integer8{v \| x < v} <- x + 1s8` | 受理（正常結果の契約） |
| width stop | `bind y: Integer8{v \| 127s8 < v} <- 127s8 + 1s8` | 受理し、W0402 を出す（実行時の IntegerOverflow は型で排除しない） |
| reject | `bind y: Integer{v \| x < v} <- x - 1` | E0474 |

### 3.3 `typeck::tests::refine_check::float_comparison_follows_lean`

```
test typeck::tests::refine_check::float_comparison_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1942 filtered out; finished in 0.15s
```

真の枝の `v > 0.0` と偽の枝の `not(v > 0.0)` を受理し、偽の枝で `v <= 0.0` を E0474 で断る（NaN を除かない）。偽の枝の事実が `not (x > 0.0)` であることも確かめる。

### 3.4 更新した既存の試験

- `typeck::tests::refine_check::operator_results_carry_precise_relations`（旧 `operator_results_carry_no_refinement_yet`）: `x + 1` と `x > 0` の結果が篩を持つことを確かめる。旧試験の名前と期待は .30 の規則で変わるため更新した。
- `typeck::tests::refinement::operator_results_follow_lean_precision`（旧 `operator_results_use_base_types`）: L-R10b.b の範囲（整数の negate・加算）だけが篩を持ち、Float の除算・String の加算・Decimal の negate は基の型のままであることを確かめる。
- `typeck::tests::refinement::operator_results_flow_into_unrefined_returns`: 整数の加算は篩を持ち、`Boolean` の `and` は持たないことを確かめる。どちらも基の型の戻り値へ流れて受理される。
- `typeck::effects::tests::lazy_resources_and_taskgroup_placement`: `Lazy[Integer]` の要素に `v = 1 + 2` の篩が残ることに合わせた。
- `typeck::interval::identity::tests::embedded_constants_use_original_types_and_multiple_occurrences`: 定数の検査を本番と同じ `flow_with_reason_value` にした。
- `typeck::consts::width_tests::width_arithmetic_failures_are_errors_in_consts_and_warnings_in_functions`: W0402 が基の型を出すことに合わせた。

## 4. 局所の検査と全体の検査

- `cargo build -p benitoite --all-targets`: `Finished dev profile [unoptimized + debuginfo] target(s) in 0.07s`
- `cargo clippy -p benitoite --all-targets -- -D warnings`: `Finished dev profile [unoptimized + debuginfo] target(s) in 28.14s`
- `cargo fmt --all -- --check`: 差なし（`FMT_OK`）。
- `cargo test -p benitoite --lib`: `test result: ok. 1912 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.34s`
- `cargo test -p benitoite --test golden`: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 73.43s`
- `cargo test -p benitoite --test desugar_export`: `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.37s`
- `cargo test -p benitoite --test reference_examples`: ok（1 passed）。
- `cargo test -p benitoite --test spec_examples`: ok（7 passed）。
- `cargo test -p benitoite --test runtime_builtins`: ok（29 passed）。
- `cargo test -p benitoite --test scoped_calls`: ok（34 passed）。
- `cargo test -p benitoite --test named_arguments`: ok（22 passed）。
- `cargo test -p benitoite --test checked_args`: ok（11 passed）。
- `cargo test -p benitoite --test coverage_export`: ok（3 passed、1 ignored）。
- 反例の台本: `bash <改造>/r10b/sweep/run.sh <repo>/target/debug/benitoite` → `misses=0`。`expected.tsv` は変えていない。

### 4.1 残った不合格（申し送り）

- `cargo test -p benitoite --test call_allocations`: `long_constant_chain_has_bounded_check_allocations` と `repeated_constant_diagnostics_share_bounded_origin_work` が不合格。基準でも不合格（R10a の段末の処置から。取りまとめが別に扱う）。`ordinary_calls_and_returns_allocate_only_for_capacity_growth` は単独では通る。
- `desugar_export` の 8 件は、続きの直しで通した（第4.2節）。

### 4.2 取りまとめの探りと直し（リストの要素型の合流）

- **原因**: 複数要素のリストの要素型が、最初の要素の演算子の結果の篩型（`Integer{v | v = n + 2}`）に決まっていた。後の要素 `n` がそれを満たさず E0474 になり、`desugar_export` の生成入力（`bind _ <- [n + 2, n, ..xs, n + 3]`）が 8 件落ちていた。演算子の結果の篩を `expr_types` に残した最初の版の退行である。
- **直し方**:
  - `generate::list` で要素の型を集め、要素に篩（又は未確定の型）があるときは `joinType` と同じ規則（`join_pair`: a ≤ b、b ≤ a、両方失敗なら共通の芯。同じ型はその型）で要素型を決める。篩を持たず確定した要素だけのリストは、従来どおり最初の要素の型を使う（`List[_]` を残さない）。
  - 要素型が全て同じ型のリストは、合流を通さずその型にする（`[p, p]` の要素の篩を、証明の失敗で基の型へ戻さない。rv-d2 の g14）。
  - リストを引数に持つ構成子（`Result.Ok([n, 1])` など）は、期待する結果の型から型引数を先に決める（`calls::resolve_arguments`。リストの引数を持つ構成子に限る）。これで `try` の成功型のリストが期待型の要素型を保つ（.25 の `unannotated_bind_list_element_keeps_refined_success`）。
  - `desugar_export` の交換の書き出し（試験の補助）は、R50 まで演算子の結果の関係を基の型で読む。宣言した篩（判定関数の結果・依存する関数型）は従来どおり版の外として記録する。
- **試験**: `typeck::tests::refine_check::list_element_join_follows_lean` を足した。行は `[n + 2, n]` の受理、`[x + 1, x]` を `List[Integer]` へ流す受理、`[n, 0]`（`n: Integer{v | 0 < v}`）の注釈の無い受理、`[n, 1]` を `List[Integer{v | 0 < v}]` へ流す受理、`[n, 0]` を同じ型へ流す E0474 である。
- **探りの比較**: `244ce60d0`（続きの直しの前）の binary と今の binary で、`r10b.25/probes/`〜`r10b.29/probes/`・`r10b.28a/probes/`・`r10b.28b/probes/`・`rv-d-probes/`・`rv-d2-probes/` の全 705 入力を `check` し、終了状態と最初の誤りの符号を比べた。変わった入力は次の二つだけで、いずれも意図した受理への移動である。
  - `r10b.25/probes/c4-g05.bnt`: E0474（終了 2）→ 受理（終了 0）。`[n, 0]`（n は篩型）の注釈の無い形。要素型の合流が n の篩を要素型へ移さず、0 を含むリストとして受理する。
  - `r10b.25/probes/c4-g17.bnt`: E0474（終了 2）→ 受理（終了 0）。同じ形（`try` の成功型の n と 0 のリスト）。
  - 他は変わらない。`rv-d-probes/e07.bnt` と `rv-d2-probes/g14.bnt` は途中の版で一時的に変わったが、最終の版では元の結果（e07 は E0401 で拒否、g14 は受理）に戻っている。

### 4.3 二回目の直し（誤りの要素を含むリストの回復）

- **原因**: `generate::list` が、要素の型に篩か未確定の型があると合流（`push_list_join`）へ入っていた。診断済みの誤りの要素（`SourceLocation.here` の `Expr::Error` と、`1(value: 2)` のような関数でない値の呼び出し E0403）の型も未確定の型として数えられ、要素型の変数が合流の決定まで自由のまま残った。そのため、後の `bind wrong: List[String] <- xs` が先に要素型を `String` にし、誤りの無い要素 `1` が E0401 になっていた（`tests/declarations.rs` の `diagnosed_recovery_preserves_partial_structure`）。
- **直し方**:
  - 誤りの要素を、合流と `record_value` の出どころにしない。判定は `Expr::Error`、要素の範囲内の診断、`contains_error`・`diagnosed_cause`、そして「呼ぶ値の型が具体の非関数（`Con`）」の四つである。最後の一つは、`1(value: 2)` の E0403 が型検査の後の段で出るため、生成の時点の診断だけでは見つからないことへの対処である。
  - 誤りの要素から要素型への流れも作らない（診断は別に残る）。
  - 要素が全て誤りなら、誤りの要素の型を `record_value` で要素型へ写す（基準の回復と同じ）。これで後の使い方は余分な E0401 を出さない。
  - 篩を持つ要素が無いリストは、基準どおり `record_value` で要素型を決める。篩を持つ要素と未確定の型の要素が混じるときは、合流を積む。
  - `pending_join` を、`Con`・`App`・`Fn`・`Refined` の内側の自由な合流の変数まで見るようにした。リストの型 `List[?]` を持つ流れが、合流の決定より先に要素型を後の使い方から決めない。
- **試験の判断（test-audit の関門）**: `declarations` の `diagnosed_recovery_preserves_partial_structure` が、誤りの要素を含むリストの回復の契約（E0403 と、後の注釈の位置の E0401。全要素が誤りなら後の誤りを増やさない）を既に守っている。同じ契約を `refine_check` に重ねるテストは足さない（関門の 3: 持ち主の境界の既存の試験が捕まえる）。
- **検査**:
  - `cargo test -p benitoite --lib`: `test result: ok. 1912 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 206.64s`
  - 取りまとめの work と同じ 10 の統合テスト（`golden`・`declarations`・`named_arguments`・`checked_args`・`scoped_calls`・`scope_annotations`・`vm_handlers`・`desugar_export`・`coverage_export`・`random_programs`）: 全て成功。内訳は `checked_args 11`・`coverage_export 3`・`declarations 33`・`desugar_export 55`・`golden 2`・`named_arguments 22`・`random_programs 7`・`scope_annotations 18`・`scoped_calls 34`・`vm_handlers 5`（不合格 0、ignored は各ファイルの指定どおり）。
  - `cargo clippy -p benitoite --all-targets -- -D warnings`: 成功。
  - `cargo fmt --all -- --check`: 差なし。
  - 反例の台本: `misses=0`。
  - 一回目の続きで通した `list_element_join_follows_lean`・`try_expected_types_follow_o068`・`c4-g05`・`c4-g17` は変わらず通る（`c4` の二つは終了状態 0）。

### 4.4 三回目の直し（`pending_join` の拡張の撤回と c5 の比較）

- **原因**: 二回目に `pending_join` を `Con`・`App`・`Fn`・`Refined` の内側まで見るようにしたため、リストの型 `List[?]` を持つ流れが合流の決定より先に解かれなくなった。その結果、`bind` の束縛の型が後の使い方から決まり、篩の違いが同じ表示の型の E0401（`expected List[Integer], found List[Integer]` など）で報告される経路ができた。
- **直し方**: `pending_join` を二回目より前の形（トップレベルの変数だけを見る）へ戻した。誤りの要素を合流と `record_value` の出どころにしない直し（第4.3節）だけで `diagnosed_recovery_preserves_partial_structure` が通ることを確かめたので、拡張は不要だった。
- **c5 の比較**: 全 21 本の終了状態と最初の診断の符号を、一回目 `094e2700a`・二回目 `f2747174`・今の版で比べた。今の版は一回目と全 21 本で一致する。

| 入力 | 一回目 094e2700a | 二回目 f2747174 | 今 |
|---|---|---|---|
| `c5-dlist400.bnt` / `c5-f05.bnt` / `c5-f14.bnt` / `c5-g02.bnt` / `c5-g05.bnt` / `c5-list400.bnt` | 受理 | 受理 | 受理 |
| `c5-f01.bnt` / `c5-f04.bnt` / `c5-f06.bnt` / `c5-f07.bnt` / `c5-f08.bnt` / `c5-f09.bnt` / `c5-f11.bnt` / `c5-f13.bnt` / `c5-g01.bnt` | E0474 | E0474 | E0474 |
| `c5-f02.bnt` | E0474 | E0401 | E0474 |
| `c5-f03.bnt` | E0401 | E0401 | E0401 |
| `c5-f10.bnt` | E0474 | E0401 | E0474 |
| `c5-f12.bnt` | E0474 | E0401 | E0474 |
| `c5-g03.bnt` | E0474 | E0401 | E0474 |
| `c5-g04.bnt` | E0214 | E0214 | E0214 |

- **Lean より狭い点（.39 への申し送り）**: `c5-f10.bnt`（`[n + 1, n + 1]`。`n` は `0 < n`）は、どちらの要素も正であり、Lean の実入口は受理すると見られる。処理系は E0474 で断る（要素の型の合流と、要素から行き先の要素型への証明が届かない）。受理へ広げるには要素の型と証明の接続を別に設計する必要があるので、.39 の一覧へ記す。`c5-g03.bnt`（`[n, idT(n)]`）は第4.5節で受理に戻した。
- **過去の探り**: 前回と同じ比べ方（`r10b.25/probes/`〜`r10b.29/probes/`・`r10b.28a/probes/`・`r10b.28b/probes/`・`rv-d-probes/`・`rv-d2-probes/` の 705 本）で、今の版と一回目 `094e2700a` の終了状態と最初の符号は全て一致した。差は 0 本である。
- **検査**:
  - `cargo test -p benitoite --lib`: `test result: ok. 1912 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.87s`
  - 10 の統合テスト: 全て成功（`checked_args 11`・`coverage_export 3`・`declarations 33`・`desugar_export 55`・`golden 2`・`named_arguments 22`・`random_programs 7`・`scope_annotations 18`・`scoped_calls 34`・`vm_handlers 5`、不合格 0）。`random_programs` は並行して走らせた一度目に 65.64 秒で 60 秒の予算を超えたが、他と重ねずに実行した二度目は 53.56 秒で通った。予算の判定は負荷に敏感である。
  - `cargo clippy -p benitoite --all-targets -- -D warnings`: 成功。
  - `cargo fmt --all -- --check`: 差なし。
  - 反例の台本: `misses=0`。

### 4.5 四回目の直し（`c5-g03` の受理）

- **原因**: `[n, idT(n)]` の `idT(n)` の型は生成の時点で未確定（型変数）である。`generate::list` はこれを未確定の要素として合流の出どころに入れた。合流は、`idT(n)` が解ける前なので `n` の `Integer{v | 0 < v}` と未確定の型の共通の芯 `Integer` に落ち、リストは `List[Integer]` になった。そのため `need(xs: xs)` が E0474 になった。取り込み前の `.28b`・`.28c` は `record_value` で両方の要素を要素型へ流し、要素型を `Integer{v | 0 < v}` にしていた。
- **直し方**: 要素が「自分の引数の型をそのまま返す形」の呼び出し（`idT[T](x: T) -> T` の形。呼ばれる関数の型の最初の引数の型と結果型が同じ）で、その引数の型が篩を持つときは、合流の出どころにしない。その要素は解けた後も同じ篩の型になるので、`record_value` の経路で要素型を `n` の型にする。`[n, idT(x)]`（`x: Integer`）は引数の型が篩を持たないので合流のまま（`c5-g01` は E0474、`c5-g02` は `List[Integer]` の戻り値で受理）。`c5-f14`・`c5-list400`・`c5-g02` は変わらない。
- **c5 の比較**: 手元の `probes/` にある `c5-*.bnt` は 21 本である（依頼の 23 本のうち 2 本は見当たらない）。三回目と今の版の全 21 本の終了状態と最初の符号を比べた。変わったのは `c5-g03` の E0474 → 受理だけで、残り 20 本は同じである。

| 入力 | 三回目 | 今 |
|---|---|---|
| `c5-dlist400.bnt` / `c5-f05.bnt` / `c5-f14.bnt` / `c5-g02.bnt` / `c5-g05.bnt` / `c5-list400.bnt` | 受理 | 受理 |
| `c5-f01.bnt` / `c5-f02.bnt` / `c5-f04.bnt` / `c5-f06.bnt` / `c5-f07.bnt` / `c5-f08.bnt` / `c5-f09.bnt` / `c5-f10.bnt` / `c5-f11.bnt` / `c5-f12.bnt` / `c5-f13.bnt` / `c5-g01.bnt` | E0474 | E0474 |
| `c5-f03.bnt` | E0401 | E0401 |
| `c5-g03.bnt` | E0474 | 受理 |
| `c5-g04.bnt` | E0214 | E0214 |

- **検査**:
  - `cargo test -p benitoite --lib`: `test result: ok. 1912 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.34s`
  - 11 の統合テスト: 全て成功（`call_allocations 3`・`checked_args 11`・`coverage_export 3`・`declarations 33`・`desugar_export 55`・`golden 2`・`named_arguments 22`・`random_programs 7`・`scope_annotations 18`・`scoped_calls 34`・`vm_handlers 5`、不合格 0）。`call_allocations` の 3 件（`repeated_constant_diagnostics_share_bounded_origin_work` を含む）も通る。`random_programs` は 52.08 秒で予算内。
  - `cargo clippy -p benitoite --all-targets -- -D warnings`: 成功。
  - `cargo fmt --all -- --check`: 差なし。
  - 反例の台本: `misses=0`。
  - `list_element_join_follows_lean`: 成功。`c4-g05`・`c4-g17` は終了状態 0。
  - 過去の探り（前回と同じ 705 本）: 一回目 `094e2700a` と差 0 本。

### 4.6 五回目の直し（恒等呼び出しの特別扱いを二要素に限る）

- **原因**: 四回目の `identity_call_with_refined_argument` は、リストの要素数を見ずに「引数の型と結果型が同じ呼び出し」を合流の出どころから外していた。`[n + 2, idT(n), n]`（k01）や `[idT(n), n + 2, n]`（k06）では、`n + 2` の関係と `idT(n)` の関係が異なるため、リスト全体を `record_value` の経路にすると要素型が狭い型に決まり、`List[Integer]` への返却が E0401 になった。
- **直し方**: 恒等呼び出しの扱いを、要素が二つのリストだけに限った。三要素以上では合流の出どころの順序を変えず、k01・k06 は一回目・三回目と同じ受理に戻した。k02（`[idT(n), n]`）と `c5-g03`（`[n, idT(n)]`）は二要素なので受理のまま。k05（`[idT(n), x]`）は引数の型が篩を持たないので E0474 のまま。
- **残る差（.39）**: k03（`[n, first(xs: ps, d: n)]`）と k04（`[n, idT(x: n), 1]`）は、要素の型が解けた後に合流を決める待ちを入れていないため E0474 のままである。解く段の途中で `first` の結果と `idT(x: n)` の型が確定する前に合流が決まり、共通の芯へ落ちる。完全な待ちは、合流の決定を解く段の最後まで遅らせ、保留した流れを解き直す設計が要る（今回の範囲では取らなかった）。
- **四回目との c5 の比較**: 手元の `probes/` の `c5-*.bnt` は 27 本（既存 21 本と k01〜k06）。四回目と今の版で比べた。変わったのは k01・k06 の E0401 → 受理だけで、他は同じである。

| 入力 | 四回目 | 今 |
|---|---|---|
| `c5-dlist400.bnt` / `c5-f05.bnt` / `c5-f14.bnt` / `c5-g02.bnt` / `c5-g03.bnt` / `c5-g05.bnt` / `c5-list400.bnt` | 受理 | 受理 |
| `c5-f01.bnt` / `c5-f02.bnt` / `c5-f04.bnt` / `c5-f06.bnt` / `c5-f07.bnt` / `c5-f08.bnt` / `c5-f09.bnt` / `c5-f10.bnt` / `c5-f11.bnt` / `c5-f12.bnt` / `c5-f13.bnt` / `c5-g01.bnt` / `c5-k03.bnt` / `c5-k04.bnt` / `c5-k05.bnt` | E0474 | E0474 |
| `c5-f03.bnt` | E0401 | E0401 |
| `c5-g04.bnt` | E0214 | E0214 |
| `c5-k01.bnt` | E0401 | 受理 |
| `c5-k02.bnt` | 受理 | 受理 |
| `c5-k06.bnt` | E0401 | 受理 |

- **検査**:
  - `cargo test -p benitoite --lib`: `test result: ok. 1912 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 90.35s`
  - 11 の統合テスト: 全て成功（`call_allocations 3`・`checked_args 11`・`coverage_export 3`・`declarations 33`・`desugar_export 55`・`golden 2`・`named_arguments 22`・`random_programs 7`・`scope_annotations 18`・`scoped_calls 34`・`vm_handlers 5`、不合格 0）。`call_allocations` の 3 件も通る。
  - `cargo clippy -p benitoite --all-targets -- -D warnings`: 成功。
  - `cargo fmt --all -- --check`: 差なし。
  - 反例の台本: `misses=0`。
  - `list_element_join_follows_lean` 成功、`c4-g05`・`c4-g17` は終了状態 0、過去の探り 705 本は一回目 `094e2700a` と差 0 本。

第4.5節の四回目の特別扱い（恒等呼び出し）は、五回目で二要素のリストに限って縮め、三要素以上では撤回した（第4.6節）。

五回目の特別扱いは取りまとめが戻した（`7877ed805`）。

### 4.7 六回目の探り（リストの合流を待たせる）

- **確かめた原因**: `c5-g03` のリストの合流を、解く段の最後（`finish_refine_obligations`）で見ると、二つの出どころはどちらも `Integer{v | 0 < v}`（同じ型）であり、`join_type` もその型を返した。しかし、その時点で要素型の変数は既に `Integer`（基の型）に結ばれていた。要素の流れとリストの流れが、合流の決定より先に要素型の変数を基の型へ結んでおり、合流はその後に走るため間に合っていない。
- **試したこと**:
  - `pending_list_join` を足し、`List[?]` を含む流れを合流の決定まで保留した。要素の流れは保留できたが、`finish_refine_obligations` で合流を決めた後に保留した流れを解き直さないため、`bind xs` の位置で E0401（`expected List[Integer{v | 0 < v}], found List[Integer]`）になった。
  - 合流の決定を解く段の最後の後戻りへ移した。`c5-f14`・`c5-list400` など、合流の出どころが関数的な型のリストが解けなくなった。
  - 呼び出しの構文で要素を見分ける特別扱い（四回目・五回目）は、依頼の 1 に沿わないので取らなかった。
- **結論**: 正しい直しは、リストの合流を、出どころの型が解けた時点で解く段の内側で決め、保留した流れをその決定の後で解き直すことである。今回の範囲では安全に閉じられなかったため、三回目の状態（`7877ed805`）をそのまま残し、`c5-g03`・k02 は E0474 のまま .39 へ回す。
- **c5 の 27 本（四回目と今）**: 四回目は恒等呼び出しの特別扱いを含む版（`efc14798b`）。今は三回目の状態（`7877ed805`）。変わったのは k01・k06 の E0401 → 受理で、k02・`c5-g03` は四回目が受理、今は E0474 である。

| 入力 | 四回目 | 今 |
|---|---|---|
| `c5-dlist400.bnt` | 受理 (0) | 受理 (0) |
| `c5-f01.bnt` | E0474 (2) | E0474 (2) |
| `c5-f02.bnt` | E0474 (2) | E0474 (2) |
| `c5-f03.bnt` | E0401 (2) | E0401 (2) |
| `c5-f04.bnt` | E0474 (2) | E0474 (2) |
| `c5-f05.bnt` | 受理 (0) | 受理 (0) |
| `c5-f06.bnt` | E0474 (2) | E0474 (2) |
| `c5-f07.bnt` | E0474 (2) | E0474 (2) |
| `c5-f08.bnt` | E0474 (2) | E0474 (2) |
| `c5-f09.bnt` | E0474 (2) | E0474 (2) |
| `c5-f10.bnt` | E0474 (2) | E0474 (2) |
| `c5-f11.bnt` | E0474 (2) | E0474 (2) |
| `c5-f12.bnt` | E0474 (2) | E0474 (2) |
| `c5-f13.bnt` | E0474 (2) | E0474 (2) |
| `c5-f14.bnt` | 受理 (0) | 受理 (0) |
| `c5-g01.bnt` | E0474 (2) | E0474 (2) |
| `c5-g02.bnt` | 受理 (0) | 受理 (0) |
| `c5-g03.bnt` | 受理 (0) | E0474 (2) |
| `c5-g04.bnt` | E0214 (2) | E0214 (2) |
| `c5-g05.bnt` | 受理 (0) | 受理 (0) |
| `c5-k01.bnt` | E0401 (2) | 受理 (0) |
| `c5-k02.bnt` | 受理 (0) | E0474 (2) |
| `c5-k03.bnt` | E0474 (2) | E0474 (2) |
| `c5-k04.bnt` | E0474 (2) | E0474 (2) |
| `c5-k05.bnt` | E0474 (2) | E0474 (2) |
| `c5-k06.bnt` | E0401 (2) | 受理 (0) |
| `c5-list400.bnt` | 受理 (0) | 受理 (0) |

- **検査**: `cargo test -p benitoite --lib` は `1912 passed; 0 failed; 32 ignored`。11 の統合テストは全て成功（`call_allocations 3`・`checked_args 11`・`coverage_export 3`・`declarations 33`・`desugar_export 55`・`golden 2`・`named_arguments 22`・`random_programs 7`・`scope_annotations 18`・`scoped_calls 34`・`vm_handlers 5`）。clippy 成功、fmt 差なし、反例の台本 `misses=0`。

## 5. test-audit の作成時の関門

1. **どの観察可能な振る舞い・不変条件・独立した契約を守るか**: 比較・算術・負号の結果の型が L-R10b.b（lean/plan.md 第7.2.9節の `SP.Entry.signature`）の範囲の関係を持ち、`branchFacts` がその比較の真偽の枝へ `P`・`not P` を置くこと。範囲外の演算子・型に篩を付けないこと。Float の偽の枝を `<=` へ強めないこと。幅の溢れの正常結果の契約と実行時の Stop を混同しないこと。
2. **どんな現実的な退行で失敗するか**: 比較の結果から枝の事実を作らなくなる、算術の関係を結果から落とす、対象外の Float・Decimal の算術や String の比較に篩を付ける、`not (x > 0.0)` を `x <= 0.0` に強める、幅の溢れを型で排除したと扱う、の各退行。
3. **既存の試験が捕まえない理由**: 既存の `operator_results_carry_no_refinement_yet`・`operator_results_use_base_types` は「結果が基の型」を固定しており、.30 の規則では逆の期待になる。比較から枝の事実を作る試験・Float の NaN の試験・幅の溢れの警告を伴う正常結果の試験は無かった。表の形の試験に行を足し、既存の二試験は .30 の規則に合わせて書き換えた（受理を狭める行は減らしていない）。
4. **本番のコードが必要としない差し込み口を要するか**: 要さない。三試験と `list_element_join_follows_lean` は公開の `check_files` と `branch_fact_leaves` だけを使い、本番のコードにテスト用のフラグ・公開の範囲・ラッパーを足していない。

## 6. 計画からのずれと申し送り

- **触るファイルの外の変更**:
  - `context.rs`: `resolve_pending_facts` が比較の層を事実に使う。`refine_ctx` だけでは `PendingFact` の使用可否を変えられないため。
  - `consts.rs`: W0402 の表示を基の型に落とす。篩型の内部名を利用者に見せないため。
  - `interval/domain.rs`: `IntKind::of_type` が篩を越える。越えないと区間解析が演算子の結果を未知として扱い、既存の区間試験が落ちる。
  - `tests/refinement.rs`・`effects/tests.rs`・`interval/identity/tests.rs`: .30 の規則に合わせた既存試験の更新。受理を減らす更新はしていない。
  - 続き: `calls.rs`（リストを引数に持つ構成子の型引数）、`context.rs`・`solve.rs`（リストの合流）、`refine_ctx.rs`（同じ型の合流）、`tests/desugar_export/exchange.rs`（R50 までの交換の書き出しが演算子の関係を基の型で読む）。いずれも第4.2節の退行を直すためである。
- **Lean より狭い点（.39 の一覧へ）**: 注釈の無い `return` は、値の関係を外へ出さず基の型で流す（`erase_return_refinements`）。関数型の内側の注釈した結果は残す。Lean の `E_Lam` は本体の型（関係を含む）を結果にするので、ラムダの結果から関係を使う形は処理系が狭い。既存の受理を守るための措置である。
- **既知の差の試料（RV-L-R10b.b 所見1・R50 まで）**: この単位が新しく受理する形は、`if x > 0 then needPositive(n: x)`（真の枝の `0 < x`）、`let y: Integer{v | x < v} = x + 1`（`v = x + 1`）、`let y: Integer{v | v = -x} = -x`（`v = -x`）、Float の `if x > 0.0` の真偽の枝（`compare float64 gt x 0` とその否定）である。旧名の書き出しではこれらの精密な関係が無いため、R50 の切り替えまでの Lean の全比較は同じソースを拒否しうる。原因は「旧名の書き出しでは精密な関係が無いこと」であり、R50 の切り替えの後の全比較で差が消えることを確かめる。
- **リストの要素型**: 第4.2節で直した。要素型は `joinType` と同じ規則で決め、同じ型の要素はその型、異なる型は両方向の含意の失敗で共通の芯にする。行き先が要素型を決める形は、構成子の期待型からの型引数と `specialize_list_slots` で従来どおり検査する。
- **性能**: 比較・算術を並べた形の時間は測っていない（取りまとめの担当）。`cargo test -p benitoite --lib` の全体は 101.34 秒で、基準の複製の同種の実行と大きくは変わらない範囲である。

## 7. 作業末の grep

`git diff <B_WORK> -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'` の出力は次の二行である。

```
+        if solver.equal(&expected_ret, &destination, &r).is_err() {
+            .expect("the record binding resolves");
```

一行目は構成子の型引数を期待型から決める `calls.rs` の型の単一化で、失敗は後段の流れが位置つきで報告するのでここでは捨てる。二行目は試験のモジュール（`.25`・`.28a` の記録）の中である。試験のモジュールの外に `unwrap`・`expect`・数値の `as` の追加は無い。

## 8. 完了条件の状態

- 3.1〜3.3 の三試験: 済み（上のコマンドと出力）。
- 局所の検査（build・clippy・fmt）: 済み。
- 反例の台本: 済み（`misses=0`）。
- `desugar_export` の生成入力の 8 件: 済み（第4.2節。`55 passed; 0 failed; 1 ignored`）。
- 誤りの要素を含むリストの回復: 済み（第4.3節。`declarations` の `diagnosed_recovery_preserves_partial_structure`）。
- 三回目の `pending_join` の撤回と c5: 済み（第4.4節。c5 は一回目と一致）。
- 四回目の `c5-g03` の受理: 取りまとめが戻した（`7877ed805`）。今は E0474 で .39（第4.7節）。
- 五回目の特別扱い: 取りまとめが戻した（`7877ed805`）。k01・k06 は受理、k02・k03・k04・k05 は E0474（第4.7節）。
- `call_allocations` の 2 件: 基準でも不合格（R10a の段末の処置から。取りまとめが別に扱う）。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、三回目（`858c56d85`）に R10b.28c を合わせた状態（ソースは `f18cd287a` と同じ）である。四回目・五回目の特別扱い（呼び出しの構文の形で要素を見分ける）は、取りまとめが戻した（`7877ed805`）。六回目は原因を確かめて、直さずに止めた（第4.7節）。
- 差し戻しの経緯は次のとおりである。
  - 一回目の後: リストの要素型が最初の要素の演算子の篩型に決まり、`desugar_export` の 8 件が落ちた（第4.2節で直した）。
  - 一回目の続きの後: work で `declarations` の回復の試験が落ちた。誤りの要素が合流に入り、要素型が後の使い方から決まった（二回目、第4.3節）。
  - 二回目の後: `pending_join` の拡張で、篩の不成立が同じ表示の型を並べる E0401 になった。探りの 4 本で見つけた（三回目で戻した、第4.4節）。
  - 三回目の後: `[n, idT(n)]`（`c5-g03`）と `[idT(n), n]`（`c5-k02`）を、.28b・.28c は受理していたのに断るようになった。四回目・五回目の特別扱いは、`[n + 2, idT(n), n]`（`c5-k01`）を E0401 にして最初の退行を戻したので、取り込まない。
- `c5-g03`・`c5-k02` の狭さは、この単位で受理を狭めた形である。原因（第4.7節）は、要素型の変数が合流の決定より先に要素とリストの流れで基の型へ結ばれることである。直すには、解く段の中で合流を決め、保留した流れをその後で解き直す必要がある。これは群 D のレビュー（RV-R10b.D）の解く段を二段に分ける案と同じ問題なので、その単位（群 E の後に決める）か .39 で直す。.39 の一覧へ、`c5-g03`・`c5-k02`・`c5-k03`・`c5-k04`・`c5-f10` を Lean より狭い点として載せる。
- 受理を広げる単位なので、取りまとめは取り込み前の版（`.28b`・`.28c`）と、探りを比べた。
  - 自前の探り 27 本（[probes/](probes/) の `c5-*`）を比べた。逆変の位置（関数の引数）と不変の位置（`Reference`）のリストの合流、行き先の篩を満たさない構成子（引数・戻り値・束縛の位置）、演算子の結果を並べた長いリスト、総称の恒等関数を含むリストを確かめた。
  - 群 C・D のレビューの探りと .24〜.29・.28a・.28c の探り、計 1,168 本を比べた。変わったのは次の入力である。
    - 受理へ移った: `c4-g05`・`c4-g17`（`[n, 0]` の注釈の無い形）、`rv-c-probes/l11`（`pick(a: x, b: m)` の結果は `m` と等しいので要素は正）、`y23`・`k28`（演算子の結果の関係で証明できる）、`c5-dlist400`・`c5-f14`・`c5-g02`。
    - 誤りの符号が変わった: `rv-c-probes/l12`（E0401→E0474。篩を持たない `x` を正の要素へ。診断が読めるようになった）、`rv-d2-probes/h06`（E0474→E0401。演算子の関係で篩が証明でき、本当の誤り `String` と `Integer` の食い違いを報告する）。
    - 受理から断るへ移った: `c5-g03`（上の狭さ）。
  - 断るべき形のうち、関数のリストを総称の高階関数で呼ぶ形（`c5-f01`）と `Reference` のリストに書く形（`c5-f03`）は、どちらも断る。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 性能は、取り込み前（`.28c`）と同じ程度である（3 回の最小）。
  - `http64` 0.16→0.17 秒、`http256` 0.28→0.29 秒、`classes300` 0.27→0.28 秒、`range256` 0.28→0.29 秒。
  - 演算子の結果を 400 個並べたリスト（`c5-list400`）は 0.08→0.16 秒である。100・200・400 個で要素の数にほぼ比例する。
- `call_allocations` の繰り返しの診断の試験は、268,088,597 バイトである（上限 268,435,456 バイト。この単位で約 34 万バイト増えた）。
- 作業末の work（R10b.28c を合わせた後）
  - コマンド: `scripts/check.sh --level work --base 63060557beab23326049c801bce437ef2ef4d3f0 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、11 の `--test`（`call_allocations` を含む）
  - 結果: 終了 0、約 5 分、lib 1,912 件（ignored 32）
