# R10b.16b 名前付きの引数の呼び出しの結果を期待型の位置で検査する — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `d5eb9ac9942eed34f5753cca40ae1c420702e093`
  （`m014/r10b.16b` の出発点。R10b.16 の取り込み後）。
- 変えたファイル（`git diff d5eb9ac... --stat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/calls.rs` | +41 | `PendingCall::result_may_be_refined` を足した。解決前の呼び出しの結果型が篩を持ちうるかを、基の関数型の結果型から決める。生成の時点で解決する位置引数の呼び出しも、結果が篩型になりうるなら `Body::eager_refined_results` に記録する。 |
| `src/typeck/solve.rs` | +49 | 期待型の位置の流れを、呼び出しの解決の後へ回す待ちの列（`awaiting_calls`）を足した。名前付きの呼び出しと、生成の時点で解決した位置引数の呼び出しの両方の結果を待たせる。 |
| `src/typeck/context.rs` | +147 −1 | `direct_refinement_position` を `pub(super)` にし、判定に渡す文脈を参照されるスロットの閉包へ絞る `relevant_out_context` と `collect_ty_slots`・`collect_term_slots` を足した。位置引数の呼び出しの結果の記録 `eager_refined_results` を `Body` に足した。 |
| `src/typeck/tests/refine_check.rs` | +396 | 完了条件の 4 試験、引数の数の回帰の試験、位置引数の呼び出しの 2 試験。 |
| `src/typeck/tests/refinement.rs` | +25 −6 | `.15L` の時点の期待を `.16`/`.16b` の受理へ直した（第 6 節）。単位の触るファイルの外だが、落ちた既存の試験のファイルである。 |

`crates/benitoite/src` の外は変えていない。署名・公開の型・新しいファイルは足していない。
反例の台本の `expected.tsv` も変えていない（`now` の列で `misses=0`。第 9 節）。

## 2. 原因（手順 1）

名前付きの引数の呼び出しは、生成の時点では解決せず `ctx.named_calls` に積み、
`Solver::solve` が宣言の制約・通常の制約を解いた後に解決する。
束縛の注釈（`generate::bind_stmt` の `flow_value`）と `return`（`generate::return_expr`
の `flow_value`）は `Priority::Declared` の `Flow` を作る。`solve` は宣言の制約を
通常の制約より先に解くので、次の順になる。

1. `bind y: Integer{v | 0 < v} <- pos(n: 1)` の `Flow { from: 結果の型変数, to: 注釈 }`
   を解く。`flow_pair` は行き先が篩型なので両側の篩を落とし、`flow_inner` の
   宣言の腕が結果の型変数を注釈の基の型 `Integer` へ結ぶ。
2. `prepare` が呼び出しの関数型を比べる。結果型 `Integer{v | 0 < v}` を
   `Integer` へ結んだ変数と比べるので、E0401 になる。
3. 呼び出しの解決（`resolve_arguments`）はこの後なので、結果型の篩を
   `exprAs` の形で期待型へ比べられない。

`inc(x: p)` のような依存する結果でも、`pick(a: 0, b: m)` のようなスロットを持つ結果でも、
結果の型変数が基の型へ先に結ばれる点は同じである。位置呼び出しの `inc(p)` は
生成の時点で解決して結果の制約を `Flow` より先に積むため受理され、名前付きの
呼び出しだけが E0401 になっていた。

## 3. 直し方（手順 2）

**採った案: 期待型の位置の流れを、呼び出しの解決の後へ回す。**
`solve` の分類で、`ReasonKind::BindAnnotation`・`Return`・`Resume`・`ConstValue`・
`FnBody`・`LambdaReturn`（`direct_refinement_position`）の `Flow`/`Equal` のうち、
出どころが後で解く呼び出しの結果に依存し、かつ結果が篩型になりうるものを
`awaiting_calls` に分ける。解ける呼び出しを全て解いた後（`deferred` が空になった
巡）に、まとめて解く。

- 結果型に篩が無い呼び出しは待たせない。範囲の拡大（`Scope.widenPathIn` など）は
  解決の前に注釈の型（`Scope.PathIn`）を結果の変数へ結ぶ必要があり、待たせると
  `scoped_calls::resolve` が行き先を見つけられず E0407 になる（既存の
  `typeck::scope::accept_tests` で確認した）。このため
  `PendingCall::result_may_be_refined` を足し、行き先に篩がある場合だけ待たせる。
- **採らなかった案: 呼び出しの解決を生成の時点へ前倒しする。** .16 が試して
  `prepared_named_calls_…`・`typeck::scope::local_tests` の 4 件・
  `dependent_refinement_equality_…` の 6 件（計 11 件）が落ちた。呼び出し先の契約や
  型引数が引数・ほかの制約で決まる形では、生成の時点で解決できない。この案は採らず、
  生成の順序も変えていない。
- **採らなかった案: 注釈の流れを落とす・義務を作らない。** 受理を広げる弱め方であり、
  型の誤り（基の型が違う注釈）の E0401 も失う。採っていない。

同じ待ちを、生成の時点で解決する位置引数の呼び出しにも当てる。位置引数で書ける
呼び出しは一引数の形だけである（複数の引数の呼び出しは名前付きが必須）。位置引数の
呼び出しは `call` の中で `resolve` を呼び、結果の関数型の制約（`prepare` の
`Constraint::Equal`）を通常の優先度で積む。束縛の注釈と `return` の `Flow` は宣言の
優先度なので、先に解かれて結果の型変数を注釈の基の型へ結び、E0401 になっていた
（`pos(1)` の形）。生成の時点で解決した位置引数の呼び出しのうち結果が篩型に
なりうるものの結果の変数を `Body::eager_refined_results` に残し、`solve` の
`refined_results` に合わせて、名前付きの形と同じ待ちの規則で期待型の位置の流れを
呼び出しの解決の後へ回す。

名前付きの呼び出しの結果が期待型の位置へ流れると、呼び出しの解決後は
`call.ret` が .16 の閉じる前の結果型（`ArgSlot` を含む）に結ばれている。
`Flow` は篩を落として基の型どうしを比べ、義務は生成時の `from`（結果の変数）と
`to`（注釈）のまま残る。`close_call_results` は、期待型の位置の義務の `from` が
その呼び出しの閉じる前の型と等しいとき、`ctx` を `call_contexts` にし、`from` を
閉じる前の型のままにする（.16 の直接の流れ）。これで `inc(x: p)`・`pick(...)` は
Lean の `.call` の腕の `exprAs` と同じく、全引数の文脈の下で閉じる前の結果型を
期待型へ比べる。

## 4. 実装の概要

1. **待ちの列**: `solve` の分類で、期待型の位置の `Flow`/`Equal` のうち、
   `depends_on_pending_result` が出どころについて真で、行き先に篩があるか
   出どころが `refined_results`（`result_may_be_refined` が真の名前付き呼び出しの
   結果の変数）にあるものを `awaiting_calls` に分ける。宣言の制約の前に分類するので、
   `Priority::Declared` でも通常の優先度でも同じに待つ。
2. **解く時点**: 解ける呼び出しを全て解いた後（`deferred` が空で、これ以上
   呼び出しが進まない巡）に `awaiting_calls` を解く。解いた流れが更に待つ場合は、
   従来どおり `deferred` の強制の道へ回す。
3. **結果型の判定**: `PendingCall::result_may_be_refined` は、部分適用を除き、
   呼び出し先の関数型（基が変数なら値の署名）の結果型が篩を持つか
   `ret_needs_arg_slots` が真なら真を返す。過大近似であり、待たせすぎても
   呼び出しの解決後に解くだけなので受理は広げない。
4. **判定の文脈**: 期待型の位置の義務は全引数の文脈を持つ（Lean の
   `bindParams Γ as`）。20 引数の wide な形では、全引数の `Arg` の型を前提にすると
   証明の手数が打ち切られて E0475 になった（第 8 節）。記録する `RefineOutcome.ctx`
   は全引数のままにし、`check_outcome` へ渡す判定用の文脈だけを、義務の型・値が
   参照する `ArgSlot` の閉包（その `Arg` の型が参照するスロットも含む）へ絞る
   （`Body::relevant_out_context`）。前提を減らすことは受理を狭める側にだけ働く。
5. **位置引数の呼び出し**: `call` の生成時の解決の直前に `PendingCall::result_may_be_refined`
   を見て、真なら結果の変数を `Body::eager_refined_results` に積む。`solve` は
   `refined_results` にこの集合を合わせ、期待型の位置の `Flow`/`Equal` の
   出どころがその変数なら待ちの列へ回す。結果型に篩の無い位置引数の呼び出し
   （範囲の拡大など）は待たせない。
6. **足していないもの**: Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer`
   は判定の手続きと検査器へ足していない（RV-L-R10b.a）。新しい証明書・信頼条件・
   公開の関数は足していない。

## 5. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::named_call_result_flows_to_annotation` | `test typeck::tests::refine_check::named_call_result_flows_to_annotation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.14s` |
| 2 | `typeck::tests::refine_check::named_dependent_result_flows_to_annotation` | `test typeck::tests::refine_check::named_dependent_result_flows_to_annotation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.14s` |
| 3 | `typeck::tests::refine_check::named_dependent_result_slot_order` | `test typeck::tests::refine_check::named_dependent_result_slot_order ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.47s` |
| 4 | `typeck::tests::refine_check::named_call_result_group_a_annotation` | `test typeck::tests::refine_check::named_call_result_group_a_annotation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.27s` |
| 5 | `typeck::tests::refine_check::named_call_result_proof_steps_do_not_grow_with_arity`（申し送り (a) の回帰） | `test typeck::tests::refine_check::named_call_result_proof_steps_do_not_grow_with_arity ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.16s` |
| 6 | `typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity`（直した既存の試験。第 6 節） | `test typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.34s` |
| 7 | `typeck::tests::refine_check::positional_call_result_flows_to_annotation`（位置引数の `pos(1)`） | `test typeck::tests::refine_check::positional_call_result_flows_to_annotation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.20s` |
| 8 | `typeck::tests::refine_check::positional_dependent_result_is_kept`（位置引数の `inc(p)`） | `test typeck::tests::refine_check::positional_dependent_result_is_kept ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.14s` |

### 5.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/CheckInfer.lean` の `.call` の腕の `exprAs`（`inferLe r (target.shiftV k 0)` を全引数の `env` の下で） | `pos(n: 1)` を `Integer{v \| 0 < v}` の注釈と `return` へ | `pos(n: 1)` を `Integer{v \| 1 < v}` へ（E0474） |
| 2 | 同上（閉じる前の型が `ArgSlot` を読む） | `inc(x: p)` を `Integer{v \| 0 < v}` へ | `inc(x: p)` を `Integer{v \| 1 < v}` へ（E0474） |
| 3 | `recordFields` の宣言順と `slots` の番号 | `pick(a: 0, b: m)`・`pick(b: m, a: 0)`（`m: Integer{v \| 0 < v}`）を `return` へ | `pick(a: 1, b: m)`・`pick(b: m, a: 1)`（`m: Integer`）、`pick(a: 5, b: 0)`・`pick(b: 0, a: 5)`、`pick(a: 5, b: g())`（E0474） |
| 4 | `E_CallDirect` の `bindParams Γ ss.types` と `Ty.LeQ.forget` | `f(n: Integer{v \| 100 < v}) -> Integer{v \| n < v}` を `bind x: Integer <- f(n: m)`（`m: Integer{v \| 100 < v}`）へ | 同じ呼び出しで `m: Integer`（E0474。E0401 に戻らない） |
| 5 | 上の不変条件（引数の数で前提を増やさない） | 20 引数・40 引数の `f(...)` を `Integer{v \| 0 < v}` の注釈へ（E0475 を出さない） | 無し（不変条件の検査） |
| 6 | 上の `exprAs`（一引数の位置呼び出し） | `pos(1)` を `Integer{v \| 0 < v}` の注釈と `return` へ | `pos(1)` を `Integer{v \| 1 < v}` へ（E0474）、`String` の注釈へ（E0401） |
| 7 | `.16` の直接の流れ（位置引数の依存する結果） | `inc(p)` を `Integer{v \| 0 < v}` へ | `inc(p)` を `Integer{v \| 1 < v}` へ（E0474） |

`pos(n: 1)` の `return` は、`main` ではなく `Integer{v | 0 < v}` を返す関数の
`return pos(n: 1)` で確かめた。`main` の戻り値は `Unit` に限られるためである。

### 5.2 単位の例のうち、この単位で扱わない位置

単位の目的に挙げられた「定数の本体」と「本体の末尾」は、呼び出しの結果が届く形が
無い。定数の本体に呼び出しを書くと E0433（定数で使えない式）で、関数の本体の末尾に
値を書くと E0416（`return` を書く）である。名前付きの呼び出しの結果が期待型へ
流れる残りの位置として、`return`・`resume`・ラムダの `return` を同じ
`direct_refinement_position` で扱う。ラムダの `return pos(n: 1)` は受理を確かめた
（`lambda_pos.bnt`）。`const` の位置は値の式だけを受け、呼び出しは対象外である。

## 6. 落ちた既存の試験と、Lean の規則による説明

変えた既存の試験は `typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity`
の 1 件だけである。それ以外の既存の試験は落ちていない。試験は消しておらず、
`#[ignore]` も足していない。

この試験の `result` の形:

```
function f(n: Integer, value: Integer{r | r < n}) -> Integer{r | r < n}
  return value
end function
function g(n: Integer, value: Integer{r | r < n}) -> Integer{r | r < n}
  return f(n: n, value: value)
end function
```

`.15L` の時点では「結果型の `ArgSlot` を呼出し元の `n` へ閉じないので、結果の位置には
型の誤りが残る」として誤りを期待していた。`.16` の閉じ方とこの単位の待ちを入れると、
`f(n: n, value: value)` の結果の閉じる前の型 `Integer{r | r < ArgSlot(value)}` を、
全引数の文脈（`value: Integer{r | r < n}`）の下で `Integer{r | r < n}` へ比べられる。
Lean の `.call` の腕の `exprAs` は `inferLe r (target.shiftV k 0)` を `bindParams Γ as`
の下で検査するので、`ArgSlot(value) < n` と `r < ArgSlot(value)` から `r < n` を導いて
受理する。処理系の受理は Lean の規則に一致する。閉じた結果から導けない行き先
（`Integer{r | 0 < r}`）は E0474 のままであることを、同じ試験に拒否の行として足した。
処理系の不具合（`ReportKind::Internal`）は出ない。

## 7. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: 名前付きの引数の呼び出しの
   結果を期待型の位置（束縛の注釈・`return`・`resume`・ラムダの `return`）へ流す形を、
   Lean の `E_CallDirect` と `.call` の腕の `exprAs` と同じに決めること。依存する
   結果（`inc(x: p)`）では閉じる前の型を全引数の文脈で比べ、名前の並べ替えでは
   宣言の位置のスロットを読み、結果が引数に依存しない形（`pos(n: 1)`）でも受理すること。
   基の型が違う注釈は E0401 のままであること。引数の数で証明の前提が育たないこと。
2. **失敗する現実的な退行**: 期待型の位置の流れを待たせない（E0401 に戻る）、
   行き先に篩が無い範囲の拡大まで待たせる（E0407）、結果の位置に書いた順を使う
   （名前の並べ替えが E0474 になる）、スロットの値の無い引数（`g()`）を整数 0 にする
   （誤って受理する）、全引数の前提を判定に渡す（20 引数で E0475）、注釈の流れを
   落とす（型の誤りが受理になる）。
3. **既存のテストがその失敗を捕まえない理由**: `.16` の
   `dependent_result_checked_under_call_context`・`escaping_dependent_result_follows_j_r10b_1a`
   は位置呼び出しの 1 引数の形を確かめ、名前付きの引数の呼び出しの結果は確かめていない。
   `.15` の `named_reordered_literal_call_is_decided` は引数のスロットの判定を確かめるが、
   結果型を期待型の位置へ流す形は確かめていない。`named_argument_obligations_see_all_arguments`
   は引数の義務の文脈を確かめるが、結果の義務の前提の大きさは確かめていない。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の
   `PendingCall::result_may_be_refined`・`Body::relevant_out_context`・
   `collect_ty_slots`・`collect_term_slots` と、`solve` の非公開の待ちの列だけで、
   公開の範囲を広げていない。`direct_refinement_position` は同じモジュールの
   `solve` から使うために `pub(super)` にした（クレートの外へは出ない）。

`named_call_result_proof_steps_do_not_grow_with_arity` は完了条件の 4 試験には無いが、
申し送り (a) の「前提が引数の数に比例して育たないこと」を独立に守る回帰である。
直す前の版（`d5eb9ac`）の実行ファイルでは、同じ 20 引数の入力が E0401 と E0475 を
出した（第 8 節）。試験はその形を受理で確かめる。

## 8. 性能と 20 引数・50 段の入れ子（申し送り (a)）

入力は `<tmp>/r10b16b/` に置いた（`wide20.bnt`・`wide40.bnt`・`nestpos50.bnt`・
`nestpos100.bnt`）。`wideN.bnt` は `a0..aN-2: Integer` と `n: Integer{v | 0 < v}` の
N 引数の関数 `f(...) -> Integer{v | n <= v}` を、20/40 個の名前付きの引数で呼び、
結果を `Integer{v | 0 < v}` の注釈へ流す形である。`nestposN.bnt` は
`pos(x: Integer) -> Integer{v | 0 < v}` の名前付きの呼び出しを N 段入れ子にし、
注釈の無い束縛で受けて正値の引数へ流す形である。比較は基準のコミット
`d5eb9ac...` を `git archive` で写してビルドした版と、この作業の版である（どちらも
debug ビルドの `check`、macOS の `/usr/bin/time -l`、5 回の範囲、メモリは maximum
resident set size）。

| 入力 | 基準の版 | この作業 |
|---|---|---|
| `wide20.bnt`（20 引数） | 0.07〜0.08 秒・35.6〜36.1 MB・**終了状態 2**（E0401 と E0475） | 0.06 秒・35.5〜35.9 MB・終了状態 0（受理） |
| `wide40.bnt`（40 引数） | 0.07〜0.08 秒・36.3〜36.8 MB・終了状態 2（E0401 と E0475） | 0.07 秒・36.3〜36.6 MB・終了状態 0 |
| `nestpos50.bnt`（50 段） | 0.06〜0.07 秒・36.1〜36.7 MB・終了状態 0 | 0.06〜0.07 秒・36.2〜36.7 MB・終了状態 0 |
| `nestpos100.bnt`（100 段） | 0.07 秒・37.7〜38.3 MB・終了状態 0 | 0.07 秒・38.1〜38.5 MB・終了状態 0 |

- 引数を 20 から 40、入れ子を 50 から 100 へ倍にしても、時間は 0.01 秒以内、
  メモリは 0.5〜1.2 MB の増加である。E0475 は `wide20`・`wide40` で出ない。
- この待ちを入れた直後、`wide20`・`wide40` は E0475 になった。原因は、期待型の位置の
  義務の判定に全引数の `Arg` の型を前提として渡していたことである（基準の版でも
  20 引数以上で E0475 が出ていた）。`Body::relevant_out_context` で、記録は全引数の
  まま、判定だけ参照されるスロットの閉包へ絞り、E0475 を解消した。第 4 節の 4。
- 依存する結果を返す `inc` の入れ子は、3 段以上で E0474 のままである
  （`nest3_plain.bnt` は基準の版もこの版も E0474）。2 段目で内側の呼び出しの結果を
  引数へ渡すとき、内側の結果は閉じた型になり、3 段目ではその閉じた型が
  `Integer{v | p <= v}` の関係を保たない（.16 の `close_call_result` は値の式でない
  引数のスロットを値の項で置き換えない。Lean の `outerValues?` の同じ制限）。
  受理へ移す形ではないので、この単位では変えていない。50 段の測定は、結果が引数に
  依存しない `pos` で行った（上の表）。
- 単位の途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check` は
  `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 1.53s`、
  `cargo test -p benitoite --test named_arguments` は
  `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.80s`。

## 9. 共通の指示の 9 の grep

```text
$ git diff d5eb9ac9942eed34f5753cca40ae1c420702e093 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。新しい本番のコードは
`get`・`matches!`・`usize::try_from` を使っている。

## 10. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.77s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.87s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 1.53s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1847 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.59s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.30s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.34s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.60s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| 名前付きの引数の統合試験 | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.80s` |
| 反例の台本（読むだけ） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0`（`expected.tsv` は変えていない） |

lib の試験は基準の 1840 件から 1847 件になった（完了条件の 4 件、回帰の 1 件、位置引数の 2 件）。
`typeck::tests::refine_check` は 62 件から 69 件になった。`desugar_export` と
`coverage_export` は R や閉じた型を書き出さず、基準と同じ件数で通った。
ゴールデンの `.diag.json` は書き換えていない。

## 11. 取りまとめの確かめ（受理・拒否・型の誤り）

基準の版とこの版の debug の実行ファイルで、`<tmp>/r10b16b/` の入力を比べた。

- **受理へ移る形**:
  - `bind y: Integer{v | 0 < v} <- pos(n: 1)`（結果が引数に依存しない名前付きの呼び出し）。
    基準は E0401、この版は受理。
  - `bind y: Integer{v | 0 < v} <- inc(x: p)`（依存する結果）。基準は E0401、この版は受理。
  - `return pick(a: 0, b: m)`・`return pick(b: m, a: 0)`（`m: Integer{v | 0 < v}`）。
    基準は E0401、この版は受理。
  - 群 A の形 `f(n: Integer{v | 100 < v}) -> Integer{v | n < v}` を
    `bind x: Integer <- f(n: m)`（`m: Integer{v | 100 < v}`）で呼ぶ形。基準は E0401、
    この版は受理（本体の再帰呼び出しで関数の型を満たす）。
  - 上と同じで `bind x <- f(n: m)`（注釈の無い束縛）も、基準は E0401（と E0474）、
    この版は受理。
- **誤った受理をしないこと（E0474 のまま）**:
  - `bind y: Integer{v | 0 < v} <- pick(a: 5, b: 0)`、`pick(b: 0, a: 5)`。
  - `pick(a: 5, b: g())`（値でない引数）。
  - `bind y: Integer{v | 1 < v} <- inc(x: p)`。
  - `return pick(a: 1, b: m)`・`return pick(b: m, a: 1)`（`m: Integer`）。
  - `bind x: Integer <- f(n: m)`（`m: Integer`）。E0474 だけで、E0401 は出ない。
- **型の誤り（基の型が違う注釈）**: `bind y: Boolean <- pos(n: 1)` は E0401 のままである。
- **位置呼び出しの `pos(1)`**: この単位の最初の版では基準と同じ E0401 だった。
  取りまとめの探りで残った差として挙げられ、同じ待ちの規則を位置引数の呼び出しへ
  広げた（第 13 節）。いまは `bind y: Integer{v | 0 < v} <- pos(1)` と
  `return pos(1)` を受理し、`1 < v` の注釈は E0474、`String` の注釈は E0401 である。

## 12. 計画からのずれと申し送り

| ずれ | 内容と理由 |
|---|---|
| `src/typeck/context.rs` の `direct_refinement_position` を `pub(super)` にした | `solve` の分類から同じ定義を使うため。クレートの外へは出ない。 |
| `Body::relevant_out_context` を足した | 20 引数の期待型の義務が E0475 になった。記録する文脈は Lean の全引数のままにし、判定だけ参照されるスロットの閉包へ絞る（受理を狭める側）。基準の版でも 20 引数以上で E0475 が出ていた。 |
| `PendingCall::result_may_be_refined` を足した | 結果型に篩が無い範囲の拡大まで待たせると、E0407 になる。篩を持ちうる結果だけを待たせる。 |
| `tests/refinement.rs` を触った | 落ちた既存の試験のファイルである（第 6 節）。完了条件の 4 試験は `tests/refine_check.rs` に置いた。 |
| 完了条件に無い回帰の試験を 1 件足した | 申し送り (a) の 20 引数・40 引数の E0475 を守る。 |
| `Body::eager_refined_results` を足した | 生成の時点で解決する位置引数の呼び出しも、結果が篩型になりうるなら期待型の位置の流れを待たせる（第 13 節）。 |
| 位置引数の呼び出しの試験を 2 件足した | 取りまとめの探りで残った `pos(1)` の E0401 を受理へ移し、`inc(p)` の受理を保つ。 |
| 単位の目的の「定数の本体・本体の末尾」 | 呼び出しの結果が届く形が無い（定数は E0433、本体の末尾の値は E0416）。`return`・`resume`・ラムダの `return` を同じ規則で扱う。 |

申し送り:

1. 位置引数の呼び出しの、結果が引数に依存しない篩型（`pos(1)`）も、同じ待ちの
   規則で受理へ移した（第 13 節）。位置引数で書けるのは一引数の呼び出しだけで、
   複数の引数の呼び出しは名前付きが必須である。
2. 依存する結果を返す呼び出しを 3 段以上入れ子にした形は E0474 のままである
   （第 8 節）。.16 の `close_call_result` が値の式でない引数のスロットを閉じない
   ためで、Lean の `outerValues?` の同じ制限である。受理へ広げるには、閉じた型の
   関係を値の項なしで移送する規則（`valueSlotTransfer` の外側の形）が要る。
3. `if`・`match` の枝を期待型の下で直接に検査する形は `.20` の担当のままである。
4. 判定の文脈を参照されるスロットへ絞る変更は、Lean の `exprAs` の全引数の `env`
   より狭い。証明に要る事実だけを落とす（`Arg` の型はスロットの事実だけを足す）ので
   受理は Lean を超えないが、`relevant_out_context` の前提は、記録する `ctx` と
   判定に使う `ctx` が同じでない点である。診断・出力の読者は `RefineOutcome.ctx`
   （全引数）を見る。
5. 反例の台本の `expected.tsv` は変えていない。`now` の列で `misses=0`。

## 13. 取りまとめの探りと直し（位置引数の呼び出し）

### 13.1 原因

位置引数で書ける呼び出しは一引数だけである（複数の引数の呼び出しは名前付きが
必須）。一引数の位置呼び出しは `calls::call` の中で `resolve` を呼び、生成の
時点で解決する。このとき、結果の関数型の制約（`prepare` の `Constraint::Equal`。
非依存の結果では `expected.ret` が結果の型変数）を通常の優先度で `ctx` に積む。
一方、`bind` の注釈と `return` の `Flow` は `Priority::Declared` なので、
`solve` で先に解かれる。`flow_pair` は行き先の注釈が篩型なので両側の篩を落とし、
`flow_inner` の宣言の腕が結果の型変数を注釈の基の型 `Integer` へ結ぶ。その後に
通常の制約として結果の関数型を比べると、結果型 `Integer{v | 0 < v}` と、基の型に
結ばれた変数が食い違い、E0401 になる。

`pos(1)` の形がこれである。`inc(p)` のような依存する結果は、`resolve_arguments` が
結果の型変数と閉じる前の結果型を `Priority::Declared` で結ぶ制約を
（生成時の `resolve` の中で）先に積むため、この順序でも受理されていた。

### 13.2 直した箇所

名前付きの形と同じ待ちの規則を当てた。

1. `calls::call` の生成時の解決の直前に `PendingCall::result_may_be_refined` を見る。
   真なら、結果の変数を `Body::eager_refined_results` に積む（`calls.rs`）。
2. `Solver::solve` は `ctx.eager_refined_results` を `std::mem::take` で取り、
   名前付きの呼び出しの `refined_results` に合わせる。期待型の位置
   （`direct_refinement_position`）の `Flow`/`Equal` の出どころがその変数なら、
   `awaiting_calls` に回し、解ける呼び出しを解いた後に解く（`solve.rs`）。
   出どころが直接その変数でなくても、`depends_on_pending_result` の閉包で
   待つ名前付きの形はそのままである。
3. `Body` に `eager_refined_results: BTreeSet<u32>` を足した（`context.rs`）。
   生成の時点で解決しなかった位置呼び出しは従来どおり `named_calls` に積まれ、
   `pending_result` の印と `refined_results` の両方で待たされる。

結果型に篩の無い位置呼び出し（範囲の拡大など）は `result_may_be_refined` が偽なので
待たせない。範囲の拡大は解決の前に注釈の型（`Scope.PathIn` など）を結果の変数へ
結ぶ必要があり、待たせると E0407 になる（第 3 節と同じ理由）。

### 13.3 結果

`<tmp>/r10b16b/` の入力で、基準の版（`d5eb9ac...`）とこの版の debug の実行ファイルを
比べた。

| 入力 | 基準の版 | この版 |
|---|---|---|
| `bind y: Integer{v \| 0 < v} <- pos(1)` | E0401 | 受理 |
| `return pos(1)`（戻り値 `Integer{v \| 0 < v}`） | E0401 | 受理 |
| `bind y: Integer{v \| 1 < v} <- pos(1)` | E0401 | E0474 |
| `bind y: String <- pos(1)` | E0401 | E0401 |
| `bind y: Integer{v \| 0 < v} <- inc(p)` | 受理 | 受理（保つ） |
| `bind y: Integer{v \| 1 < v} <- inc(p)` | E0474 | E0474（保つ） |

名前付きの形（`pos(n: 1)`・`return pick(a: 0, b: m)`・名前の並べ替え・群 A・
誤った受理をしない形）は、第 11 節の結果から変わっていない。

### 13.4 試験と検査

足した試験は `typeck::tests::refine_check` の 2 件である。`pos(1)` の試験は
基準の版の入力で E0401 になり、この版で通る。`inc(p)` の試験は基準の版でも
受理されており（.16 の位置引数の依存する形）、この版でその受理を保つ回帰である。

| 試験（完全名） | 出力の行 |
|---|---|
| `typeck::tests::refine_check::positional_call_result_flows_to_annotation` | `test typeck::tests::refine_check::positional_call_result_flows_to_annotation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.20s` |
| `typeck::tests::refine_check::positional_dependent_result_is_kept` | `test typeck::tests::refine_check::positional_dependent_result_is_kept ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1878 filtered out; finished in 0.14s` |

- `cargo test -p benitoite --lib typeck::tests::refine_check`:
  `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 1.53s`
- `cargo test -p benitoite --test named_arguments`:
  `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.80s`
- `cargo test -p benitoite --test golden`:
  `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.30s`
- `cargo test -p benitoite --test desugar_export`:
  `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.60s`
- `cargo test -p benitoite --lib`:
  `test result: ok. 1847 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.59s`
- `cargo clippy -p benitoite --all-targets -- -D warnings`:
  `Finished`（`dev` profile、6.87s）
- `cargo fmt --all -- --check`: 出力なし（終了 0）
- 反例の台本: `column=now` / `misses=0`（`expected.tsv` は変えていない）

既存の試験は落ちていない。`desugar_export` と `coverage_export` も、位置引数の
呼び出しの結果として R や閉じた型を書き出さない（`expr_types` は変えていない）。

## 取りまとめの確かめ（2026-11-15）

- 第12節のずれを読んだ。どれも受け入れる。判定の文脈を参照されるスロットの閉包へ絞った変更（`relevant_out_context`）は、Lean の `exprAs` の全引数の文脈より狭い側の選択であり、取りまとめの申し送りに書いて .39 の一覧へ回した。
- 受理を広げる変更なので、取りまとめが取り込み前（`d5eb9ac99`）とこの単位の debug の実行ファイルで、探りの入力 38 本を走らせて比べた。最初の版では、位置引数の `pos(1)` を篩付きの注釈へ流す形が E0401 のままだった。単位の目的の範囲なので、同じ会話で位置引数へ広げるよう差し戻した（第13節）。直した後の結果は次のとおりである。
  - 受理（取り込み前は E0401）:
    - `pos(n: 1)`・`pos(1)` を篩付きの注釈へ流す形
    - `return pick(a: 0, b: m)`（`m: Integer{v | 0 < v}`）と名前を並べ替えた形
    - `bind y: Integer{v | 0 < v} <- inc(x: p)`
    - `pick(a: 0, b: 5)` を注釈へ流す形
  - E0474:
    - `neg(n: 1)` を `0 < v` の注釈へ流す形
    - スロットを取り違えると偽になる `pick(a: 5, b: 0)`・`pick(b: 0, a: 5)`
    - 値でない引数 `pick(a: 5, b: g())`
    - `return pick(a: 1, b: m)`（`m: Integer`）
    - `1 < v` の注釈
    - `Integer` の注釈を経た後に篩付きの注釈へ流す形
  - E0401 のまま: 基の型の違う `String` の注釈。
  - 関数値の呼び出し `h(a: 0, b: 5)` は E0401 のままである。.17 の担当で、.17 の依頼に付けた。
  - .16 の探りの入力 24 本は、.16 の結果を保つか、上の受理へ移った。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work（直した後）は、次のコマンドで実行した。
  - `scripts/check.sh --level work --base d5eb9ac9942eed34f5753cca40ae1c420702e093 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally`
  - Rust の単位の 10 の `--test`（前の単位と同じ）
- 結果は終了 0、約 290 秒、lib 1,847 件（ignored 32）だった。
