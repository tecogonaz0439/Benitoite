# R10b.25 try・or return・or die・mapError の期待型 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `ca292a65e47a03e802b288310cd3acab7f429084`
  （`m014/r10b.25` の出発点。R10b.24 の取り込み後）。
- 作業の木は `<repo>` のブランチ `m014/r10b.25` である。
- 変更（`git diff ca292a65e... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `crates/benitoite/src/typeck/solve.rs` | +124 −5 | **単位の「触るファイル」の外**。`try` の結果の変数を .16b の待ち（`awaiting_calls` の `refined_results`）へ加えた。続きの直しで、注釈の無い束縛の変数とその行き先（リストの要素型）を出どころ・行き先とする流れを待たせ、呼び出しが生成する引数の流れも待ちへ回す。 |
| `crates/benitoite/src/typeck/calls.rs` | +43 −1 | **同じく外**。構成子の結果型が型引数を含み、引数が篩型か型変数を内側に含むとき、結果を篩型になりうるものとして .16b の待ちへ含める。 |
| `crates/benitoite/src/typeck/effects/mod.rs` | +38 −1 | **同じく外**。`try_expr` が、対象の型が生成の時点で `Result`/`Option` に決まっているなら、その成功型（篩を含む）を直ちに結果の型にする（Lean の `E_TryResult` の `t`）。決まっていない形だけ新しい変数にする。 |
| `crates/benitoite/src/typeck/generate.rs` | +43 −1 | **同じく外**。注釈の無い `Pattern::Var` の束縛で右辺が `try`（又は try の束縛の変数）のとき、束縛の変数を `Body::eager_refined_bindings` へ記録する（.15L の注釈の無い束縛の扱い）。 |
| `crates/benitoite/src/typeck/context.rs` | +8 −1 | **同じく外**。`Body::eager_refined_bindings` を足し、`eager_refined_results` の説明を広げた。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | +314 −0 | 完了条件の表の試験 `typeck::tests::refine_check::try_expected_types_follow_o068`（31 行）と、行ごとの Lean の定義名のコメント。 |

- `crates/benitoite/src/typeck/effects/special.rs` は**変えていない**。理由は第 2.3 節に書く。
- 新しい探りの入力（`docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.25/probes/`）:
  `wide20_try.bnt`・`nested50_try.bnt`・`many_try.bnt`（申し送り (a) と、
  try を数百個並べた形の性能）、
  `contravariant_lambda_param.bnt`・`contravariant_try_function.bnt`・
  `invariant_reference.bnt`・`effect_range_invariant.bnt`（位置の探り）。
- `r10b/sweep/expected.tsv` は変えていない。`run.sh` は `misses=0` である（第 5 節）。
- 署名・公開の型・新しいファイル（Rust）は足していない。`crates/benitoite/src` の外で
  変えたのは、この結果と探りの入力だけである。

## 2. 原因と直し方

### 2.1 `try` の結果の変数と宣言の流れの順序

`try_expr`（`effects/mod.rs`）は対象を `ctx.expr` で読み、結果を新しい型変数
`result` にして `Constraint::Try` を積む。`solve_try` はその `result` を対象の
成功型（`Result[T, E]` の `T`）へ単一化する。Lean の `E_TryResult` の結論の型 `t` は
対象の成功型そのものであり、`t` の篩を落とさない。

`Solver::solve` は束縛の注釈と `return` の `Flow` を `Priority::Declared` として通常の
制約より先に解く。`result` が自由な変数で行き先が篩型のとき、`flow_pair` は両側の
篩を落とし、`result` を基の型（例: `Integer`）へ結ぶ。その後の `effects::solve_ready` の
`solve_try` が `ctx.unify(result, Integer{v | 0 <= v})` をすると、`Integer` と
`Integer{v | 0 <= v}` の単一化になって E0401 になる。これが、内側の `Result` の注釈を
書かなくても期待型から成功型が決まる形（`bind port: Integer{v | 0 <= v} <- try r or return`、
`or die`、`mapError` のパイプ）を落としていた原因である。

**.16b の待ちをそのまま使う。** 呼び出しの結果については、.16b が
`awaiting_calls` で同じ順序を直している（`refined_results` の変数を出どころとする
直接の流れを、解ける呼び出しを解いた後へ回す）。この単位では `try` の結果の変数も
`refined_results` に含める。解ける呼び出しを解いた後（`deferred` が空になった巡）に
直接の期待型の流れを解くと、`solve_try` が `result` を成功型（篩を含む）へ結んでいる
ので、義務の `from` は成功型になり、`Integer{v | 0 <= v} ≤ Integer{v | 0 <= v}` が
成り立つ。

新しい仕組みは足していない。`try_results` を `refined_results` に足すだけで、待ちの
条件（`direct_refinement_position`・`awaiting_calls`・`has_refinement_reachable`）は
.16b のままである。対象の型が解決前で篩を持つか分からない形（パイプ・型引数を持つ
呼び出し）があるので、`try` の結果は過大近似で待たせる。待たせすぎても、解いた後の
流れは同じで受理は広げない（.16b の「待たせすぎても受理は広げない」と同じ）。

### 2.2 誤りの型の同一と、決まらない型の注釈

- `solve_try` は既に `ctx.solver.equal(expected, error, r)` で誤り型を比べ、違いを
  E0442 にしている。比較は `refined_norm` を含む構造の等号なので、篩の違う誤り型も
  同一にならない（`reject_refined_error_identity` の行）。誤りの型の篩を忘れて比べる
  形は足していない。
- `or die` の未確定の誤り型は、Show の辞書制約が型を要求するので E0407（`or die` の
  位置。`annotate_for_die` の行）。対象の頭が最後まで型変数なら、`solve` の最後の
  `require_type` が E0407 にする（`annotate_for_unresolved_target` の行）。新しい符号は
  足していない。
- `or return` の戻り値が Result でない形は E0441、対象が Result/Option でない形は
  E0440 のままである。
- `mapError` は通常の関数である。try の成功型を保ち、誤り型を lambda の結果型に
  変える。専用の規則は足していない（`result_map_error_refined_success`・
  `argument_map_error`・`reject_map_error_identity` の行）。

### 2.3 `special.rs` を変えなかった理由（計画からのずれ）

`special.rs` の `solve_try` の単一化は正しく、問題は `result` が宣言の流れで先に
基の型へ結ばれる順序にあった。`special.rs` だけで直すには、既に結んだ型変数を結び
直すか、生成済みの義務の `from` を書き換えることになり、「同じ待ちの規則を使い、
別の作り方を足さない」という申し送りに反する。.16 も、同じ待ちの仕組みを入れる
ために「触るファイル」の外の `solve.rs`・`context.rs` を触り、第 1 節でずれとして
報告している。この単位でも同じ扱いにした。署名は変えていない。

## 3. 完了条件の確かめ

`<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の出力を写す。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_expected_types_follow_o068
test typeck::tests::refine_check::try_expected_types_follow_o068 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1919 filtered out; finished in 2.66s
```

表の行は次の 31 行である（受理 20・拒否 11）。各行の Lean の定義名は試験のコメントにも
書いた。期待は Lean の `S/Rules.lean` の規則を読んで決め、実装の出力から写していない。

| # | 行 | 入力の形 | 期待 | Lean の根拠 |
|---:|---|---|---|---|
| 1 | `result_bare_refined_success` | `r: Result[Integer{v \| 0 <= v}, Integer]` の成功型を `Integer{v \| 0 <= v}` の注釈へ（裸の try） | 受理 | `E_TryResult` の結論の型 `t` |
| 2 | `result_or_return_refined_success` | 同じ形に `or return` | 受理 | `E_TryResult` と `e1.norm = e'.norm` |
| 3 | `result_map_error_refined_success` | `try r \|> Result.mapError(...) or return` の成功型を注釈へ | 受理 | `E_TryResult` と通常の `.call` の合成 |
| 4 | `result_call_refined_success` | `try id(r) or return`（`id[T]`）の成功型を注釈へ | 受理 | `E_TryResult` と通常の `.call` の合成 |
| 5 | `option_bare_refined_success` | `r: Option[Integer{v \| 0 <= v}]` を裸の try で注釈へ | 受理 | `E_TryOption` |
| 6 | `option_or_return_refined_success` | 同じ形に `or return` | 受理 | `E_TryOption` |
| 7 | `die_refined_success` | `Result[Integer{v \| 0 <= v}, String]` を `or die` で注釈へ | 受理 | `E_TryResultDie`（戻り値型を制約しない） |
| 8 | `die_map_error_refined_success` | `mapError` のパイプを `or die` で注釈へ | 受理 | `E_TryResultDie` と `.call` の合成 |
| 9 | `generic_error_identity` | `f[E](r: Result[Integer, E]) -> Result[Unit, E]` | 受理 | `E_TryResult` の誤り型の同一 |
| 10 | `error_from_return_type` | `try Result.Ok(1) or return` の誤り型を戻り値の `String` から決める | 受理 | `E_TryResult` の `R = some (Result ...)` |
| 11 | `argument_map_error` | `mapError` を引数の位置で呼び、成功型を注釈へ | 受理 | `E_TryResult` と `.call` の合成 |
| 12 | `reject_error_identity` | 対象の誤り型 `Integer`、戻り値の誤り型 `String` | E0442 | `E_TryResult` の `e1.norm = e'.norm` を満たさない |
| 13 | `reject_refined_error_identity` | 対象の誤り型 `String{v \| v = "a"}`、戻り値の `String` | E0442 | 同上（篩も同一の対象） |
| 14 | `reject_return_not_result` | `or return` の戻り値型が `Integer` | E0441 | `E_TryResult` の `R = some (Result ...)` を満たさない |
| 15 | `reject_target_not_result` | `try 1 or return` | E0440 | `E_TryResult` の対象は `Result`/`Option` |
| 16 | `reject_map_error_identity` | `mapError` の合成で誤り型 `Integer` と `String` | E0442 | `E_TryResult` と `.call` の合成でも同一を要求する |
| 17 | `annotate_for_die` | `try Result.Ok(1) or die` の誤り型が最後まで決まらない | E0407（`add a type annotation`） | `E_TryResultDie` の `Ty.Annotation` が通らない |
| 18 | `annotate_for_unresolved_target` | ラムダの引数 `x` を裸の try の対象にする（型が最後まで決まらない） | E0407 | `E_TryResult` の対象の型が決まらない |
| 19 | `unannotated_bind_keeps_refined_success` | `bind n <- try r or return` の後に `return Result.Ok(n)`（戻り値 `Result[Integer{v \| 0 < v}, String]`） | 受理 | `E_TryResult` の `t` と `E_CallDirect`・`E_ReturnTail` |
| 20 | `unannotated_bind_keeps_refined_success_die` | `bind n <- try r or die` の後に `return n`（戻り値 `Integer{v \| 0 < v}`） | 受理 | `E_TryResultDie` と `E_ReturnTail` |
| 21 | `unannotated_bind_flows_to_annotation` | `bind n <- try r or return` の後に `bind m: Integer{v \| 0 < v} <- n` | 受理 | `E_TryResult` と `B_Bind` の注釈 |
| 22 | `unannotated_bind_flows_to_argument` | 同じ `n` を `g(n: Integer{v \| 0 < v})` の引数へ | 受理 | `E_TryResult` と `E_Call` の引数 |
| 23 | `reject_unannotated_bind_missing_refinement` | `r: Result[Integer, String]` を `bind n <- try r or return` で受け、`return Result.Ok(n)` を篩型の戻り値へ | E0474 | 成功型 `Integer` は `Integer{v \| 0 < v}` を満たさない |
| 24 | `reject_unannotated_bind_missing_refinement_die` | 同じ `r` を `or die` で受け、`return n` を `Integer{v \| 0 < v}` へ | E0474 | 同上 |
| 25 | `unannotated_bind_paren_keeps_refined_success` | `bind n <- (try r or return)` の後に `bind m: Integer{v \| 0 < v} <- n` | 受理 | 括弧を除いて `E_TryResult`・`B_Bind` |
| 26 | `unannotated_bind_list_element_keeps_refined_success` | `bind n <- try r or return` の後に `return Result.Ok([n, 1])`（戻り値 `Result[List[Integer{v \| 0 < v}], String]`） | 受理 | `E_TryResult` とリストの要素型・`E_CallDirect` |
| 27 | `reject_unannotated_bind_list_literal_element` | 同じ形で `[n, 0]` | E0474（要素 `0` の位置） | 要素 `0` は `Integer{v \| 0 < v}` を満たさない |
| 28 | `reject_named_argument_missing_refinement` | `g(k: j, n: n)`（`g(k: Integer, n: Integer{v \| v < k})`） | E0474（引数 `n` の位置。本文に内部の項を出さない） | `k` と `j` は別の値 |
| 29 | `unannotated_bind_operator_argument` | `bind n <- try r or return` の後に `return Result.Ok(n + 1)` | 受理 | `E_TryResult` の `t` と被演算子の `Base` の流れ |
| 30 | `unannotated_bind_alias_operator_argument` | `bind m <- n` を挟んで `return Result.Ok(m + 1)` | 受理 | 同上（別名も同じ順序で待つ） |
| 31 | `unannotated_bind_alias_call_argument` | `bind m <- n` を挟んで `return Result.Ok(g(m))`（`g(x: Integer)`） | 受理 | `E_TryResult` の `t` と `E_Call` の引数 |

受理の行の試験は、内側の `Result` に注釈を書いていない。拒否の行は、同じ表の中で
誤りの型の同一・戻り値の形・対象の形・注釈の要否を確かめる。すべての行で
`ReportKind::Internal` が出ないことを確かめた。

## 4. 位置の探り（逆変・不変・効果の範囲）

群 C のレビューの申し送りに従い、この単位の版で次の四つを試した。どれも受理へ
移っていない。

| 入力 | 位置 | 結果 |
|---|---|---|
| `probes/contravariant_lambda_param.bnt` | ラムダの引数（逆変）。`function(x: Integer)` を要求する位置へ `lambda(x: Integer{v \| 0 < v})` を渡す | `error[E0474]: the refinement condition is not satisfied`（終了状態 2） |
| `probes/contravariant_try_function.bnt` | try の成功型が関数型で、その引数（逆変）の篩を落とす束縛 | `error[E0474]: the refinement condition is not satisfied`（終了状態 2） |
| `probes/invariant_reference.bnt` | `Reference[T]` の型引数（不変）。`Reference[Integer{v \| 0 < v}]` を `Reference[Integer]` の注釈へ | `error[E0401]: mismatched types`（終了状態 2） |
| `probes/effect_range_invariant.bnt` | 関数型の中の効果の範囲（不変）。`File.Read["/data/**"]` を `File.Read["/other/**"]` の位置へ | `error[E0519]: effect \`File.Read["/data/**"]\` is not covered by one surrounding atom (notCovered)`（終了状態 2） |

群 C の処置（.20a）の位置ごとの規則（共変は層を除くか値の項で置き換える。逆変・不変は
E0474 で断る。推論の位置では芯がスロットを読む結果を断る）から、この単位は新しい
位置を作っていない。try の成功型は期待型の位置（直接の流れ）へ流れるだけで、位置の
規則は .20a のままである。

## 5. 局所の検査

### 5.1 局所の三つの検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.08s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.44s

$ cargo fmt --all -- --check
（出力なし、終了状態 0）
```

### 5.2 単位の終わりに別に一度実行する試験

```text
$ cargo test -p benitoite --test golden
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 85.75s

$ cargo test -p benitoite --test vm_handlers
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.81s

$ cargo test -p benitoite --test desugar_export
test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.68s

$ cargo test -p benitoite --test coverage_export
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.13s

$ cargo test -p benitoite --test scoped_calls
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.52s
```

lib 全件も、この単位の版で一度実行した。

```text
$ cargo test -p benitoite --lib
test result: ok. 1888 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 97.90s
```

### 5.3 反例の台本

```text
$ bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
column=now
misses=0
```

診断の符号が変わった行は無く、`expected.tsv` は変えていない。

## 6. 性能（申し送り (a)）

`call_contexts` の義務の前提が引数の数や入れ子の深さで育たないことを、基準の版と
この単位の版で比べた。入力は `r10b/r10b.19/cases/many_args.bnt`（20 引数・各引数が
篩付き）と `r10b/r10b.19/cases/nested_calls.bnt`（呼び出しを 50 段入れ子）に、
この単位の `probes/wide20_try.bnt`（20 引数の呼び出しと try の成功型の注釈）と
`probes/nested50_try.bnt`（50 段の入れ子と try の成功型の注釈）、
`probes/many_try.bnt`（try を 300 個並べた形）を加えた。

比較は基準のコミット `ca292a65e...` を `git archive` で `<repo>` の外の一時
ディレクトリへ写し、共有の `target` でビルドした版と、この作業の版で行った。どちらも
debug ビルドの `check`、macOS の `/usr/bin/time -l`、各 5 回（`many_try` は基準の版
5 回・この版 3 回）、メモリは maximum resident set size である。基準の版のビルドが同じ `target` の実行ファイルを置き換えた
ので、`cargo clean -p benitoite` の後にこの作業の版を再ビルドして測り直した。git の
commit・checkout・branch・stash・reset はしていない。

| 入力 | 基準の版（`ca292a65e`） | この単位の版 |
|---|---|---|
| `many_args.bnt`（20 引数） | 0.07〜0.08 秒・35,815,424〜36,061,184 バイト・受理 | 0.07〜0.08 秒・35,520,512〜35,717,120 バイト・受理 |
| `nested_calls.bnt`（50 段） | 0.07 秒・36,634,624〜36,962,304 バイト・受理 | 0.08〜0.09 秒・36,372,480〜36,765,696 バイト・受理 |
| `wide20_try.bnt`（20 引数 + try） | 0.07 秒・35,995,648〜36,192,256 バイト・**E0401** | 0.08 秒・35,520,512〜35,799,040 バイト・受理 |
| `nested50_try.bnt`（50 段 + try） | 0.07 秒・36,683,776〜37,076,992 バイト・**E0401** | 0.08 秒・36,487,168〜36,651,008 バイト・受理 |
| `many_try.bnt`（try を 300 個並べる。各成功型を篩の注釈へ） | 0.18〜0.20 秒・40,026,112〜40,517,632 バイト・**E0401** | 0.22 秒・40,861,696〜41,123,840 バイト・受理 |

- 引数を 20 から 40 へ、入れ子を 50 から 100 へ倍にする測定は、この単位では行って
  いない（`.19` の測定が同じ台本で行っている）。20 引数と 50 段の範囲では、時間は
  0.01 秒以内、メモリは 1 MB 以内の差であり、引数の数・入れ子の深さで前提や時間が
  育つ変化は見えない。
- `wide20_try`・`nested50_try` は基準の版が try の位置の E0401 で止まる。この単位の
  版は、同じ入力で 20 引数の `call_contexts` と 50 段の入れ子を通したうえで受理する。
  時間とメモリは基準の版と同じ範囲である。
- `many_try.bnt` は、try を数百個並べた形の時間が取り込み前の版の数倍以内である
  ことを確かめるための入力である（`try` 300 個、各成功型を `Integer{v | 0 <= v}` の
  注釈へ）。基準の版は 0.18〜0.20 秒・40.0〜40.5 MB、この版は 0.22 秒・40.9〜41.1 MB
  であり、時間は約 1.2 倍、メモリは約 1 MB の増加である。基準の版は最初の try で
  E0401 になり、この版は 300 個すべてを受理する。
- この単位の変更は、`try` の結果の変数を待ちの集合へ加えるだけであり、引数ごとの
  義務や前提を増やさない。

## 7. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: `try`・`or return`・`or die`・
   `Result.mapError` の期待型の型付けである。対象の成功型（篩を含む）が try の結果の
   型になり（`E_TryResult` の結論の `t`）、Result の誤り型は戻り値の誤り型と同一で
   なければならず（`e1.norm = e'.norm`）、Option は `E_TryOption`、`or die` は対象の
   型が決まることを要求し、`mapError` は通常の呼び出しとの合成として成功型を保つ。
   最後まで決まらない型は E0407（`add a type annotation`）で注釈を求める。続きの
   直しでは、注釈の無い束縛で受けた成功型（`bind n <- try r`）が、後の注釈・`return`・
   引数の位置へ篩を保って流れることを加えた。
2. **どんな現実的な退行があれば失敗するか**: 待ちを外す、又は `try` の結果を
   `refined_results` に入れないと、受理の行が E0401 になる（基準の版の
   `wide20_try`・`nested50_try` と、待ちを狭めた途中の版の
   `result_map_error_refined_success` で確かめた）。誤り型の比較を省く、又は基の型
   だけで比べると、`reject_error_identity`・`reject_refined_error_identity`・
   `reject_map_error_identity` が受理になる。決まらない型を勝手に決めると
   `annotate_for_die`・`annotate_for_unresolved_target` が E0407 を失う。
   `or return` の戻り値の形の検査を省くと `reject_return_not_result` が E0441 を失う。
   注釈の無い束縛の変数を待たせないと、`unannotated_bind_*` の受理の行が E0401 に
   戻る。構成子の結果を待たせないと、`unannotated_bind_keeps_refined_success` が
   E0474/E0401 に戻る。
3. **既存の試験がその失敗を捕まえない理由**: `effects::tests` の
   `try_infers_return_types_and_reports_incompatible_types` は try の種類・行動と
   E0440/E0441/E0442 の平らな形を確かめるが、束縛の注釈・`or die`・`mapError` を
   通した成功型の篩が、宣言の流れの後に保たれるかは確かめていない。
   `die_types_and_dictionaries_do_not_constrain_the_enclosing_return` と
   `try_notes_follow_lambda_and_placeholder_return_boundaries` も、辞書・効果・注記の
   境界を見る。持ち主の境界（型検査の公開の `check_files`）で、try の期待型の表を一つ置く。
   似た準備の重複は無く、既存の call の待ちの試験（.16b）とは入力の位置が違う。
   続きの `unannotated_bind_*` の行は、既存の `effects::tests` が扱わない、注釈の無い
   束縛で受けた try の成功型を、後の注釈・`return`・引数の位置へ流す形を守る。
4. **本番のコードが必要としない差し込み口を要するか**: 要しない。`awaiting_calls`・
   `refined_results` の既存の仕組みを使い、公開の範囲・フラグ・ラッパー・注入の引数を
   足していない。試験は既存の `check_files` を使う。

## 8. 共通の指示の 9 の grep

`<repo>` の根で実行した。

```text
$ git diff ca292a65e47a03e802b288310cd3acab7f429084 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            .get(span.start.0 as usize..span.end.0 as usize)
（出力 1 行、終了状態 0）
```

この行は `src/typeck/tests/refine_check.rs` の試験モジュールの中である。表の行の
診断の位置を確かめるために、バイト位置をスライスの添字へ写す。`get` を使い、
範囲外は `unwrap_or("")` にする。試験のモジュールなので、AGENTS.md の
「`#[allow]` を書いてよい箇所」のテストの範囲である。試験のモジュールの外には、
この形の追加は無い。

## 9. 計画からのずれと申し送り

### 9.1 ずれ

1. **`solve.rs` を触り、`special.rs` を触らなかった**（第 2.3 節）。単位の「触る
   ファイル」は `special.rs` と `refine_check.rs` である。原因は宣言の流れと
   `Constraint::Try` の解く順序にあり、.16b の待ちの仕組み（`solve.rs`）に `try` の
   結果の変数を加えるのが、同じ規則を使う最小の直し方である。`special.rs` の
   `solve_try` は変えていない。署名・公開の型は変えていない。
2. **探りの入力 7 本を `r10b/r10b.25/probes/` に置いた**。性能と位置の確認のためで、
   本番のコードではない。取りまとめの `c-*.bnt` も同じディレクトリにある（第 10 節）。
3. **続きの直しで `calls.rs`・`generate.rs`・`context.rs` も触った**。いずれも単位の
   「触るファイル」の外である。.16b の待ちを注釈の無い `try` の束縛へ広げるために
   必要であり、`context.rs` は待ちの集合を一つ足すだけ、`generate.rs` は .15L の
   注釈の無い束縛の判定、`calls.rs` は構成子の結果の過大近似である。署名・公開の型は
   変えていない。
4. 単位の試験は 31 行（受理 20・拒否 11）である。完了条件は「表の形。各行の受理・
   拒否と、注釈を求める行」であり、`annotate_for_die`・`annotate_for_unresolved_target`
   が注釈を求める行である。

### 9.2 申し送り

- `try` の結果の待ちは、対象の型が解決前で篩を持つか分からない形（パイプ・型引数を
  持つ呼び出し）を含めるための過大近似である。`PendingCall::result_may_be_refined` は
  型変数の結果（`Result.mapError` のパイプ）を解決前には見分けられないため、
  `try` の側は対象の型によらず待たせている。待たせすぎても受理は広げない。
  将来これを狭める場合は、`result_map_error_refined_success` の行を落とさないこと。
- 戻り値の型そのものが篩型の `Result[...]` である `or return` は、従来どおり E0441 に
  なる。Lean の `E_TryResult` は `R = some (.data d [u, e'])`（裸のデータ型）を前提に
  するので、この単位では変えていない。
- `or die` で成功型が最後まで決まらない形（例: `bind n <- try Result.Error(1) or die`）は、
  従来どおり受理する。言語仕様 01-09 の「`Result.Error` と `Option.None` を呼び出し元へ返す構文 `try`」は、
  本体の検査の終わりに対象の型が `Result` か `Option` のどちらかに決まっていること
  だけを要求しており、成功型の引数まで注釈を要求しない。この単位の注釈の行は、`or die` の誤り型（Show の辞書）と、
  対象の頭が型変数のままの形を見る。
- 名前付きの呼び出しを注釈の無い束縛で受け、その変数を引数の位置で使う形は、
  .16b から残る狭さである（第 10.5 節。基準の版もこの版も E0401）。名前付きの
  呼び出しの束縛も待たせると `bound_dependent_result_flows_to_expected_type`（.16b が
  記録した狭さの試験）の期待が変わるので、この単位では直していない。直すときは、
  その試験の期待を Lean の `B_Bind` と `.call` の `exprAs` で説明し直す作業が要る。
- 群 C の位置の規則（共変・逆変・不変）は第 4 節で確認した。新しい位置は作って
  いない。`close_call_result` の値の項の作り方も変えていない。

## 10. 取りまとめの探りと直し

### 10.1 原因

取りまとめの探り `c-t16`・`c-t17`・`c-t18`・`c-t20` は、注釈の無い束縛
`bind n <- try r or return`（又は `or die`）で try の結果を受けた後、その `n` を
注釈・`return`・引数の位置で使う形である。どれも try の位置で
`expected Integer, found Integer{v | 0 < v}` の E0401 になった。

一時の記録（ビルド後に消した）で、原因は次の順序であった。

1. `try_expr` は対象の成功型をまだ解かず、結果を新しい型変数 `R` にする。
   `bind n <- try r` の注釈の無い束縛は、パターンの変数 `P` を `R` と生成の時点で
   等しくする（`P` が根になる）。`n` の型は `P` であり、`R` とは別の番号である。
2. `c-t16` の `return Result.Ok(n)` は、構成子の結果の変数 `V` から宣言の戻り値型
   `Result[Integer{v | 0 < v}, String]` への `Flow`（`Priority::Declared`）を持つ。
   この流れは通常の制約より先に解かれ、`flow_pair` が両側の篩を落として `V` を
   `Result[Integer, String]` へ結ぶ。続く `CallArg` の流れが `P` を `Integer` へ結ぶ。
   その後の `solve_try` は `R`（= `P`）が `Integer` になっているので、成功型
   `Integer{v | 0 < v}` との単一化で E0401 になる。
3. `c-t17` の `return n` は、`P` から `Integer{v | 0 < v}` への宣言の流れを持つ。
   `refined_results` には try の結果の変数 `R` だけを入れていたので、出どころが
   `P` のこの流れは待たせられず、初期の宣言の段で `P` を `Integer` へ結んだ。
   `c-t18`（`bind m: Integer{v | 0 < v} <- n`）と `c-t20`（`g(n)` の引数）も、
   `P` を出どころとする流れが `P` を基の型へ結んでから try を解いていた。
4. `.15L` の注釈の無い束縛は、右辺が値の式のときだけ関係の型を補完する。`try` は
   値の式ではないので、`n` の型は `P`（未確定の変数）のまま `Constraint::Try` を
   待つ。宣言の流れが先に `P` を決めるのが狭さの原因である。

### 10.2 直し方

新しい仕組みは足さず、.16b の待ちと .15L の注釈の無い束縛の扱いを広げた。

1. **注釈の無い `try` の束縛を待たせる**（`generate.rs`・`solve.rs`・`context.rs`）。
   注釈の無い `Pattern::Var` の束縛で右辺が `try`（括弧を含む）のとき、パターンの変数を
   `Body::eager_refined_bindings` へ記録する。`solve` はこの集合を
   `awaiting_calls` の判定に使い、この変数を出どころとする流れと等しさを、行き先が
   篩型になりうるときに、呼び出しの解決と `Constraint::Try` の後へ回す。注釈の位置
   （`c-t17`・`c-t18`）と引数の位置（`c-t20`）の両方に同じ待ちを使う。
2. **構成子の結果を待たせる**（`calls.rs`）。結果型が型引数を含む構成子
   （`Result.Ok(n)` など）で、引数が篩型か未確定のとき、結果を篩型になりうるものと
   して .16b の `refined_results` に含める。構成子の型引数が引数の実際の型で決まる
   前に、宣言の戻り値の流れが結果を基の型へ結ぶのを防ぐ（`c-t16`）。
3. **待ちの範囲を絞る**。最初に `result_may_be_refined` を全ての呼び出しへ広げ、
   非直接の位置の流れも全て `refined_results` で待たせたところ、既存の試験が落ちた。
   - 範囲の拡大の流れを待たせて `range_sources::export_range_sources` が E0407 に
     なった（`Http.RequestIn` の注釈が解決前に要る）。
   - 述語の呼び出しの条件の流れを待たせて `tester-outside-refinement.bnt` が
     「expected `Boolean`, found `Boolean`」の E0401 になった。
   - 型引数を持つ関数呼び出しを待たせて
     `numbering_limit_requires_top_for_every_rule_including_literal_checks`・
     `return_call_keeps_argument_position_diagnostics`・
     `try_error_type_escape_does_not_annotate_a_deferred_return_mismatch` が落ちた。
   そこで、非直接の位置の待ちは**注釈の無い `try` の束縛の変数だけ**にし、構成子の
   待ちは**引数が篩型か未確定の構成子だけ**にした。上の 5 試験と
   `desugar_export`・`coverage_export` は通る。群 C の位置ごとの規則、交換の書き出しが
   読む型（R や閉じた型を出さない）、診断の利用者の型の表示は変えていない。
4. **位置の規則と経路**。`c-t05`（関数型の誤り型の不一致）は E0442、`c-t06`
   （`Reference` の不変の型引数）は E0401、`c-t02`・`c-t03r`・`c-t04r`・`c-t09`・
   `c-t10`・`c-t10r`・`c-t11`・`c-t11p`・`c-t12`・`c-t13`・`c-t14r`・`c-t15`・
   `c-t16r`・`c-t17r` は E0474 のままである。`c-t16r`・`c-t17r` は、対象の成功型が
   `Integer`（篩なし）なので、注釈の無い束縛で受けても `Integer{v | 0 < v}` の位置を
   満たさない。

### 10.3 直した後の `c-*.bnt` の全件

`<repo>` の根で `target/debug/benitoite check <入力>` を実行した結果である。

| 入力 | 終了状態 | 診断 | 判定 |
|---|---:|---|---|
| `c-t01` | 0 | なし | 受理 |
| `c-t02` | 2 | E0474 | 拒否 |
| `c-t03` | 0 | なし | 受理 |
| `c-t03r` | 2 | E0474 | 拒否 |
| `c-t04` | 0 | なし | 受理 |
| `c-t04r` | 2 | E0474 | 拒否 |
| `c-t05` | 2 | E0442 | 拒否 |
| `c-t06` | 2 | E0401 | 拒否 |
| `c-t07` | 0 | なし | 受理 |
| `c-t08` | 0 | なし | 受理 |
| `c-t09` | 2 | E0474 | 拒否 |
| `c-t10` | 2 | E0474 | 拒否 |
| `c-t10r` | 2 | E0474 | 拒否 |
| `c-t11` | 2 | E0474 | 拒否 |
| `c-t11p` | 2 | E0474 | 拒否 |
| `c-t12` | 2 | E0474 | 拒否 |
| `c-t13` | 2 | E0474 | 拒否 |
| `c-t14` | 0 | なし | 受理 |
| `c-t14r` | 2 | E0474 | 拒否 |
| `c-t15` | 2 | E0474 | 拒否 |
| `c-t16` | 0 | なし | 受理（直した） |
| `c-t16r` | 2 | E0474 | 拒否 |
| `c-t17` | 0 | なし | 受理（直した） |
| `c-t17r` | 2 | E0474 | 拒否 |
| `c-t18` | 0 | なし | 受理（直した） |
| `c-t19` | 0 | なし | 受理 |
| `c-t20` | 0 | なし | 受理（直した） |

### 10.4 `c-t10`・`c-t11p` の Lean の規則

`c-t10` は `bind n: Integer{v | 0 < v} <- try wrap(x: 5) or return`
（`wrap[T](x: T) -> Result[T, String]`）、`c-t11p` は
`bind n: Integer{v | 0 < v} <- try Result.Ok(5) or return` である。どちらも両方の版で
E0474 であり、この単位では直していない。

`S/CheckInfer.lean` の `.tryResult` は、対象を推論して `se.type.core` の成功型を
try の型にする。`wrap(x: 5)` の成功型は `Integer`、`Result.Ok(5)` の成功型も
`Integer` であり、篩は付かない。束縛の注釈 `Integer{v | 0 < v}` への検査は
`coerceExpr` が行う。`try ...` は `Expr.valueOf?` を通らない（値の式ではない）ので、
`coerceExpr` の値の項による `E_Refine` の腕ではなく、`E_Sub` の腕になる。
`Ty.LeQ.introduce` は `Entails (assumptions Γ Φ Integer) (0 < v)` を要求するが、
リテラル `5` は呼び出しと try の内側にあり、篩の自己値と結び付いていない。事実
`0 < v` は文脈に無いので、Lean はこの形を受理しない。処理系の E0474 は Lean の
拒否と一致する。`c-t10r`・`c-t11`（`-5`）も同じである。

### 10.5 注釈の無い束縛で受けた呼び出しの結果

「`bind n <- h()`、`h` の結果型が篩型」の形を、基準の版とこの版で比べた。

- 位置引数の呼び出し（`h()`）: `bind n <- h()` の後に `g(n)` を呼ぶ形は、基準の版も
  この版も受理する。`h()` の結果が篩型になりうる位置引数の呼び出しは、.16b が生成の
  時点で解決するので、`n` の型はすでに篩型である。
- 位置引数の呼び出しで `Result.Ok(n)` を返す形（`bind n <- h()` の後に
  `return Result.Ok(n)`）は、基準の版が E0474、この版が受理する。構成子の結果を
  待たせる直しが、try だけでなくこの形にも効いている。
- 名前付きの呼び出し（`h(a: 1)`）: `bind n <- h(a: 1)` の後に `return Result.Ok(n)` を
  返す形は、基準の版もこの版も受理する。同じ `n` を `g(n)` の引数へ渡す形は、基準の
  版もこの版も、`h(a: 1)` の位置で
  「expected `function(a: Integer) -> Integer`, found `function(a: Integer) -> Integer{v | 0 < v}`」
  の E0401 になる。名前付きの呼び出しは解く段で解決するので、`n` を出どころとする
  引数の流れが先に基の型へ結ぶ（.16b の既知の狭さ）。

したがって、try だけが違うのは、try の結果の変数が `Constraint::Try` でしか決まらず、
位置引数の呼び出しのように生成の時点で解決されないためである。名前付きの呼び出しの
引数の位置の狭さは .16b から残る別の形であり、注釈の無い束縛を名前付きの呼び出しにも
待たせると `bound_dependent_result_flows_to_expected_type`（.16b が記録した狭さの試験）が
変わるので、この単位では直していない。

### 10.6 二回目: リストの要素と名前付きの引数

#### 原因

- **`c2-d14`・`c2-d14r`**。`return Result.Ok([n, 1])` の構成子の結果は、
  `contains_unresolved_var` を入れる前は引数 `List[Var]` を「型変数を内側に含む」と
  見ておらず、待ちへ入っていなかった。入れた後も、リストの要素の流れが残った。
  要素の流れは `n → 要素の型変数` と `1 → 要素の型変数` の二つで、前者の行き先は
  型変数であり、`has_refinement_reachable` が偽なので待たなかった。`1` の流れが
  要素の型変数を `Integer` に結び、その後の `n → Integer` の流れが `n` を基の型へ
  結んだ。そのため try の単一化が E0401 になり、戻り値の義務も
  `Result[List[Integer], String]` から `Integer{v | 0 < v}` を証明できず E0474 になった。
- **`c2-d13`**。名前付きの呼び出し `g(k: j, n: n)` の引数の流れは、初期の制約の列には
  無く、`calls::resolve` が解く段で生成される。初期の `awaiting_calls` の分類はこの
  流れを見ないので、通常の段で `n` を `Integer` へ結んだ。その後の try の単一化が
  E0401 になり、対象の成功型の `Integer{v | v < #564}` が内部の項のまま本文に出た
  （`#564` は `k` を指す `Local` の番号）。

#### 直し方

1. **構成子の引数の判定を内側の型変数へ広げる**（`calls.rs` の
   `contains_unresolved_var`）。引数が `List[?]` のように未確定の型変数を内側に持つ
   ときも、構成子の結果が引数の型で篩を得る可能性があるので待たせる。剛な型パラメータ
   （`Param`）はこれ以上決まらないので含めない。
2. **束縛の変数の行き先も待たせる**（`solve.rs`）。注釈の無い try の束縛の変数を
   出どころとし、行き先が型変数の流れの行き先を `refined_bind_destinations` に集める。
   次の三つを `awaiting_calls` へ回す。
   - 出どころが束縛の変数の流れ（行き先を問わない。`n → 要素の型変数`）。
   - 出どころが束縛の行き先の流れ（`1 → 要素の型変数`）。
   - 行き先が束縛の行き先の流れ。
   これで要素の型変数は try の制約まで未確定のまま残り、try の後にソース順
   （`n`、次にリテラル）で解かれる。`n` が要素型を `Integer{v | 0 < v}` にし、リテラル
   `1` はその篩を満たし、`0` は要素の位置で E0474 になる。
3. **呼び出しが生成する引数の流れを待たせる**（`solve.rs` の
   `waits_for_refined_binding_flow`）。`calls::resolve` が返す `Flow`・`Equal` のうち、
   出どころが束縛の変数で行き先が篩型のものを、`solve_pair` で直ちに解かず
   `awaiting_calls` へ回す。try の制約の後に引数の検査が走るので、`c2-d13` は引数 `n`
   の位置で E0474 になる。行き先が型変数の引数（型引数を引数から決める呼び出し）は
   待たせない（呼び出しの解決が止まらないようにする）。
4. 前回の第 10.2 節の 3 で落ちた試験（`range_sources::export_range_sources`・
   `tester-outside-refinement.bnt`・`numbering_limit_requires_top_for_every_rule_including_literal_checks`・
   `return_call_keeps_argument_position_diagnostics`・
   `try_error_type_escape_does_not_annotate_a_deferred_return_mismatch`）は、
   この直しの後も通る。構成子の待ちは引数が篩型・型変数を含むものに限り、束縛の待ちは
   注釈の無い try の束縛に限るためである。位置ごとの規則・交換の書き出し・診断の
   利用者の型の表示も変えていない。

#### `c2-*.bnt` の直した後の結果

`<repo>` の根で `target/debug/benitoite check <入力>` を実行した結果である。

| 入力 | 終了状態 | 診断 | 判定 |
|---|---:|---|---|
| `c2-d01` | 2 | E0474 | 拒否（正しい） |
| `c2-d02` | 2 | E0401 | 拒否（正しい） |
| `c2-d03` | 2 | E0474 | 拒否（正しい） |
| `c2-d04` | 2 | E0401 | 拒否（正しい） |
| `c2-d05` | 0 | なし | 受理（正しい） |
| `c2-d05r` | 2 | E0474 | 拒否 |
| `c2-d06` | 2 | E0474 | 拒否（正しい） |
| `c2-d07` | 2 | E0401 | 拒否（正しい） |
| `c2-d08` | 2 | E0474 | 拒否（正しい） |
| `c2-d09` | 2 | E0401 | 拒否（正しい） |
| `c2-d09p` | 2 | E0474 | 拒否（正しい） |
| `c2-d10` | 2 | E0401 | 拒否（正しい） |
| `c2-d11` | 2 | E0474 | 拒否（正しい） |
| `c2-d12` | 0 | なし | 受理（正しい） |
| `c2-d13` | 2 | E0474（引数 `n` の位置） | 拒否（直した） |
| `c2-d14` | 0 | なし | 受理（直した） |
| `c2-d14r` | 2 | E0474（要素 `0` の位置） | 拒否（直した） |
| `c2-d15` | 0 | なし | 受理（正しい） |

`c2-run1`・`c2-run2` は `run` で検査に止まる（どちらも `f(Result.Ok(...))` の
呼び出しの位置の E0474。`c2-run2` の `Result.Ok(-3)` は契約を満たさない）。

#### `c-*.bnt` の直した後の結果

全件を再実行した。結果は第 10.3 節の表と同じである（`c-t16`・`c-t17`・`c-t18`・
`c-t20` は受理、`c-t16r`・`c-t17r` は E0474、`c-t05` は E0442、`c-t06` は E0401、
残りは E0474）。

### 10.7 三回目: try の結果を生成の時点で成功型にする

#### 原因

二回目の版は、`try` の結果を常に新しい型変数にして、`Constraint::Try` の解く段で
成功型へ結んでいた。この順序では、注釈の無い束縛 `bind n <- try r or return` の
**パターンの等しさ**（`Equal { expected: 成功型, found: パターンの変数 }`）が通常の
制約として解かれ、`n` を使う流れ（`n + 1` の被演算子の `Base`、`bind m <- n` の
等しさ、`g(m)` の引数）が先にパターンの変数を基の型へ結ぶことがあった。

`c3-e10` は `return Result.Ok(n + 1)` の `n + 1` で、被演算子の `Base` が
`n`（パターンの変数）を `Integer` へ結んだ後に、パターンの等しさが
`expected Integer{v | 0 < v}, found Integer` で E0401 になった。`c3-e09` は
`bind m <- n` を挟むことで、`m` の等しさと `m + 1` の `Base` が同じように先に
走った。`c3-e11` は `m` を `g(m)` の引数へ渡す形で、同じ順序の狭さが .24 から残って
いたものである。

#### 直し方

**第一の案（採った）: `try_expr` が成功型を直ちに結果の型にする。**
対象の型が生成の時点で `Result`/`Option` に決まっている形（引数、注釈のある束縛、
生成の時点で解決した位置引数の呼び出しの結果など）では、`try_expr` が対象の成功型
（篩を含む）をそのまま結果の型にする。対象の型の頂上の篩は成功型を変えないので落とす。
`Constraint::Try` は残し、誤り型の同一（E0442）・`or return` の戻り値の形（E0441）・
`or die` の Show の検査は今の `solve_try` に任せる。結果が成功型そのものなので、
`solve_try` の `ctx.unify(result, value)` は同じ型の確認になる。

対象の型が決まっていない形（パイプ・型引数を持つ名前付きの呼び出しなど）だけ、
今までどおり新しい変数にして `Constraint::Try` の解く段で決める。この形の待ち
（`try_results`）は残した。名前付きの呼び出し `try h(r: r, a: 1) or return` を
`Integer{v | 0 < v}` の注釈で受ける探りは、`try_results` を外すと E0401 になり、
残すと受理する（`probes/probe_named_refined_try.bnt` で確認）。

**残した待ちと、その理由。**

- `eager_refined_bindings`（一回目）: 対象が決まっている形でも、パターンの等しさが
  通常の制約なので、`n` を使う流れが先にパターンの変数を基の型へ結ぶ。束縛の変数を
  出どころとする流れを、パターンの等しさの後へ回すために要る。`bind m <- n` の
  ような別名の束縛にも同じ待ちを広げた（`c3-e09`・`c3-e11`）。
- `refined_bind_destinations`（二回目）: リストの要素型を共有する流れ（リテラルの
  要素）を待たせるために要る。外すと `c2-d14` が E0474 になる（実験で確認）。
- `waits_for_refined_binding_flow`（二回目）: 名前付きの呼び出しの引数の流れを
  try の後へ回すために要る。外すと `c2-d13` が引数 `n` の E0474 ではなく E0401 に
  なる（実験で確認）。
- `Base` の待ち（三回目）: 被演算子 `n + 1`・`m + 1` の `Base` がパターンの変数を
  先に基の型へ結ぶのを防ぐ。外すと `c3-e09`・`c3-e10` が E0401 になる。
- 構成子の待ち（`calls.rs`）: `Result.Ok(n)`・`Result.Ok([n, 1])` の結果を戻り値の
  流れの前に閉じないために要る（`c-t16`・`c2-d14`）。

**やめた案。** `try` の結果を常に新しい変数のまま、待つ流れの集合をさらに広げる案は、
二回目までに順序の副作用（範囲の拡大の E0407、述語の E0401、ほかの診断の変化）を
出しており、採用しなかった。位置引数の呼び出しが .16b で生成の時点に解決するのと
同じ向きに、`try` も生成の時点で結果を決める。

#### `c3-*.bnt` の直した後の結果

| 入力 | 終了状態 | 診断 | 判定 |
|---|---:|---|---|
| `c3-e01` | 2 | E0474 | 拒否（正しい） |
| `c3-e02` | 2 | E0474 | 拒否（正しい） |
| `c3-e03` | 2 | E0474 | 拒否（正しい） |
| `c3-e04` | 2 | E0474 | 拒否（正しい） |
| `c3-e05` | 2 | E0401 | 拒否（正しい） |
| `c3-e06` | 2 | E0401 | 拒否（正しい） |
| `c3-e07` | 2 | E0474 | 拒否（正しい） |
| `c3-e08` | 0 | なし | 受理（正しい） |
| `c3-e09` | 0 | なし | 受理（直した） |
| `c3-e10` | 0 | なし | 受理（直した） |
| `c3-e11` | 0 | なし | 受理（直した） |
| `c3-e12` | 0 | なし | 受理（正しい） |

#### `c-*.bnt` の直した後の結果

全件を再実行した。第 10.3 節の表と同じである（`c-t16`・`c-t17`・`c-t18`・`c-t20` は
受理、`c-t16r`・`c-t17r` は E0474、`c-t05` は E0442、`c-t06` は E0401、残りは E0474）。

#### `c2-*.bnt` の直した後の結果

全件を再実行した。第 10.6 節の表とほぼ同じだが、`c2-d09` だけ診断の符号が
E0401 から E0474 に変わった。`c2-d09` は `apply(h: n)` で、逆変の位置（関数型の
引数）に篩の狭い関数を渡す形である。群 C の処置（.20a）の「逆変・不変の位置は
E0474 で断る」に合わせたもので、受理へは移っていない。それ以外は、`c2-d05`・
`c2-d12`・`c2-d14`・`c2-d15` が受理、`c2-d13` は引数 `n` の位置の E0474、
`c2-d14r` は要素 `0` の位置の E0474、`c2-d01`〜`c2-d04`・`c2-d06`〜`c2-d11` は
拒否のままである。

## 取りまとめの確かめ（2026-11-15）

- 第1節と第10節の、触るファイルの外の `solve.rs`・`calls.rs`・`context.rs`・`generate.rs`・`effects/mod.rs` の変更を受け入れる。`special.rs` の `solve_try` を変えずに、try の結果の型を決める順序を直す変更である。
- 受理を変える単位なので、取りまとめは取り込み前（`ca292a65e`、R10b.24 の取り込み）とこの単位の debug の実行ファイルで、try の探りを走らせて比べた。入力は [probes/](probes/) の `c-*`・`c2-*`・`c3-*`・`c4-*` にある。
  - 逆変・不変の位置の形を含めた。関数型の成功型を逆変の位置へ流す形、`Reference` の型引数、関数型の誤り型、型引数が逆変・不変の位置にある構成子（`Sink[T]`・`Cell[T]`）である。
  - `run` で契約を破る形（`c2-run2`、`Result.Ok(-3)` を篩型の引数へ渡す）も含めた。
- 差し戻しは三回である。
  - 一回目: 最初の版は、注釈の無い束縛 `bind n <- try r or return` で成功型の篩を落とし、E0401 にしていた（第10.1節）。
  - 二回目: リストを包む構成子の形と、診断に内部の項（`#564`）が出る形が残った（第10.6節）。
  - 三回目: 二回目の直しで `bind n <- try r or return` の後の `n + 1` が受理から外れた。直し方の向きとして、対象の型が決まっている try は生成の時点で成功型を結果にする案を添えて差し戻し、その案が採られた（第10.7節）。
- 直した後の結果は次のとおりである。
  - 群 C のレビューの探りと .24・.25 の探り、計 510 本を比べた。取り込み前の版から終了状態か最初の診断の符号が変わったのは、try の入力 40 本だけである。
  - そのうち 23 本は受理へ移った。どれも Lean の `E_TryResult`・`E_TryOption`・`E_TryResultDie` の成功型をそのまま受ける形である。
  - 残りの 17 本は、拒否のまま符号が E0401 から E0474 に変わった。
  - 受理から拒否へ移った入力は無い。
  - 終了 3 の 8 本（`l13`〜`l18`・`c07b`・`c07c`）は、取り込み前と同じである（控えの既知の形）。
- 取り込み前の版で受理していた try の普通の使い方を足して確かめた（`c4-*`）。比較 `n < 3`、`n + m`、ラムダでの捕捉、`-n` の形である。どれも受理のままである。
- 篩型の値を、注釈の無いリスト `[n, 0]` に入れる形と、`match n with case 1 -> …` の形は、拒否である。篩型の引数でも取り込み前から同じなので、この単位の範囲の外として、取りまとめの申し送りで合流・照合の単位（.29〜.31）か .39 へ回した（`c4-g05`・`c4-g16`・`c4-g17`）。
- 性能
  - try を 300 個並べた入力 `many_try` は 0.19 秒で、取り込み前（最初の try で止まる）は 0.18 秒である。
  - `wide20_try`・`nested50_try` は 0.07 秒で同じである。
  - 群 C の後の性能の入力 4 本（`http64`・`http256`・`classes300`・`range256`）は、0.16・0.29・0.34・0.33 秒で、取り込み前と同じである。
  - 時間は、どれも 3 回の最小である。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（三回目の直しの後）
  - コマンド: `scripts/check.sh --level work --base ca292a65e47a03e802b288310cd3acab7f429084 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 5 分半、lib 1,888 件（ignored 32）
- 待つ流れの集合は、三回の差し戻しで積み重なった（第10.7節）。群 D のレビューで、待ちを型の側の一つの規則へまとめられるかを観点に入れる。
