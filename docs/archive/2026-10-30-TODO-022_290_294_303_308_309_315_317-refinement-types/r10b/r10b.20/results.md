# R10b.20 合流の型（Flow→Equal の二箇所） — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `696b6371a3867e2dc65410e0ee93568c2ef20931`
  （`m014/r10b.20` の出発点。R10b.19 の取り込み後）。
- 変えたファイル（`git diff 696b6371... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/context.rs` | +323 −74 | `JoinRecord`・`JoinSource` と `Body::joins`、合流の出どころを出す `expand_join_obligations`、義務の文脈を、生きた `Solver` で絞る `obligation_context_with`／`out_context_entries`。`close_call_results` は閉じた型の一覧を返す。 |
| `src/typeck/solve.rs` | +322 −6 | 合流の変数（と、その変数と等しいと控えた束縛の変数）を含む `Flow`／`Equal` を解く段の後戻りまで保留し、二つの後戻りで `join_type` の型へ結ぶ。合流の含意の上限を宣言から引く。 |
| `src/typeck/refine_ctx.rs` | +121 −1 | `join_type` と、その一歩（`join_pair`・`implied`）。a ≤ b・b ≤ a・共通の core の順。核が範囲を含めて合わないときは型を決めない。 |
| `src/typeck/scoped_calls.rs` | +19 −0 | 合流の範囲の変数を共有させるための `pending_source_vars`（非公開の補助。単位の触るファイルの外。第 10 節）。 |
| `src/typeck/generate.rs` | +66 −9 | `if_expr`・`match_expr` が合流の出どころを記録する。深い入れ子の枠を増やさない補助 `push_join_pair`。`block_value_candidate`・`push_join`・`value_context_id` を `pub(super)` にした。 |
| `src/typeck/effects/handle.rs` | +26 −15 | 保護本体と節の本体の末尾の流れに値の候補を渡し、ハンドラの合流の出どころを記録する（群 A のレビューの申し送り）。 |
| `src/typeck/tests/refine_check.rs` | +398 −0 | 完了条件の 6 試験と、取りまとめが足した 2 試験（N1 の例、引数・入れ子の回帰）。 |

`crates/benitoite/src` の外は変えていない。`r10b/sweep/expected.tsv` も変えていない（第 8 節）。

## 2. 実装の概要

1. **記録**: `if_expr`・`match_expr`・ハンドラの `finish` で、結果の変数と出どころ
   （型・値の文脈・値の式の候補・理由）を `Body::joins` に積む。出どころの型は
   枝の型そのもので、値の候補は `blockAs`・`B_Last` の値の位置である。
2. **保留**: `solve` の分類で、合流の変数（`JoinRecord` の結果）を含む `Flow`・
   `Equal` は、通常の `solve_pair` で解かずに保留の列へ送る。合流の変数と束縛の
   変数を結ぶ `Equal` は、宣言の流れ（`return` など）より先に、束縛の変数を合流へ
   控える（`join_links`）。控えた変数へ流れる制約も同じ後戻りまで待つ。
3. **二つの後戻り**: 保留したハンドラの前と最後の箇所で、同じ規則により、まだ
   結んでいない合流の変数を `join_type` の型へ結ぶ。控えた束縛の変数も同じ型へ
   結び、`return` が先に返り値の型へ決めるのを防ぐ。出どころの無い合流で型が
   決まらないときは控えを解いて、保留の列が必ず進むようにする。結べない
   （合流の型が自分の変数を含むなど）ときは、変数を誤りの型にして回復し、同じ
   制約を保留し続けない。
4. **合流の型**（`refine_ctx::join_type`）: 出どころを書いた順に二つずつ畳む。a ≤ b が
   判定の手続きで `Proved` なら b、次に b ≤ a が `Proved` なら a、どちらでもなく
   篩を除いた核が範囲を含めて構造で等しければ a の核。核が合わないとき、および
   どちらの出どころにも篩が届かず型も確定しているときは、三つの腕を当てずに
   基準の版の後戻りの比較（範囲の変数の単一化と `Top` への拡大）に任せる。
   含意は `check_outcome` と同じ判定で、`JoinRecord` の値の文脈を確定した型で
   `OutCtx` へ写して問い合わせる。写せない・予算が無い・`Proved` でないときは
   その方向を失敗として次へ進む。範囲の変数は、`scoped_calls` の既定値の選択より
   先に、同じ合流へ流れるものどうしを単一化する（第 10 節）。
5. **義務の分割**: `finish_refine_obligations` で、出どころが合流の変数の義務を、
   各出どころから同じ行き先への義務に置き換える（`blockAs`・`exprAs`）。出どころの
   義務は、値の項と、リストの要素型などの後段の書き換えを既に受けているので、
   その `from`・文脈・値の項を再利用する。呼び出しの結果の出どころは、閉じる前の
   型と全引数の文脈で検査する（.16 と同じ）。入れ子の合流は同じ規則で展開する。
   元の義務の番号は保ち、二つ目以降は末尾へ足す（`slot_values` などの番号のため）。
6. **足していないもの**: Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer`
   は判定の手続きと検査器へ足していない（RV-L-R10b.a）。新しい証明書・信頼条件・
   公開の関数は足していない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::join_of_equal_refinements_keeps_refinement` | `test typeck::tests::refine_check::join_of_equal_refinements_keeps_refinement ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.07s` |
| 2 | `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker` | `test typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.07s` |
| 3 | `typeck::tests::refine_check::join_of_incomparable_refinements_forgets` | `test typeck::tests::refine_check::join_of_incomparable_refinements_forgets ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.07s` |
| 4 | `typeck::tests::refine_check::annotated_join_checks_each_source` | `test typeck::tests::refine_check::annotated_join_checks_each_source ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.36s` |
| 5 | `typeck::tests::refine_check::join_does_not_make_first_branch_the_target` | `test typeck::tests::refine_check::join_does_not_make_first_branch_the_target ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.15s` |
| 6 | `typeck::tests::refine_check::handler_join_uses_same_rule` | `test typeck::tests::refine_check::handler_join_uses_same_rule ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.15s` |
| 7 | `typeck::tests::refine_check::join_of_completed_value_bindings`（取りまとめが足した N1 の例） | `test typeck::tests::refine_check::join_of_completed_value_bindings ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.07s` |
| 8 | `typeck::tests::refine_check::join_obligations_do_not_grow_with_arity_or_nesting`（申し送り (a) の回帰） | `test typeck::tests::refine_check::join_obligations_do_not_grow_with_arity_or_nesting ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1895 filtered out; finished in 0.24s` |
| 9 | `typeck::tests::refine_check::join_of_ranges_and_refinements_widens_ranges_to_top`（第 10 節で足した範囲と篩の合流） | `test typeck::tests::refine_check::join_of_ranges_and_refinements_widens_ranges_to_top ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1897 filtered out; finished in 0.08s` |
| 10 | `typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations`（同じく誤った受理をしないこと） | `test typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1897 filtered out; finished in 0.16s` |

`grep -rn 'join_type' src/typeck/solve.rs`（`<repo>/crates/benitoite` で実行）:

```text
src/typeck/solve.rs:2268:                            super::refine_ctx::join_type(self, ctx, &record, limit)
src/typeck/solve.rs:2374:                    if let Some(joined) = super::refine_ctx::join_type(self, ctx, &record, limit) {
```

二箇所（保留したハンドラの前の後戻りと、最後の後戻り）。

release_stack: `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`
の出力の行:

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1886 filtered out; finished in 35.97s
completed 10 release-stack tests
```

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/CheckInfer.lean` の `joinType`（a ≤ b が `Proved` なら b） | `Integer{v \| 0 < v}` と `Integer{v \| 0 < v}` の合流は `{v \| 0 < v}` | 無し（型の検査） |
| 2 | 同上（a ≤ b の順） | `{v \| 1 < v}` と `{v \| 0 < v}` の合流は `{v \| 0 < v}`（`1 < v` は残さない） | 無し（型の検査） |
| 3 | 同上（両方向の失敗と `rawTyEq a.core b.core`） | 無し | `{v \| v < 5}` と `{v \| 0 < v}` の合流は `Integer`（篩を捨てる） |
| 4 | `E_If`・`E_Match` の `exprAs` と `blockAs`、`coerceBlock` | 行 1: `{v \| 1 < v}` の二枝を `{v \| 0 < v}` の注釈へ。行 2: リテラルの枝 `if c then x else 3` を `{v \| 0 < v}` へ。行 3: match の腕で同じ形 | 行 4: `{v \| 0 < v}` の枝と `2` を `{v \| 1 < v}` へ（E0474）。行 5: リテラルの枝 `0` を `{v \| 0 < v}` へ（E0474） |
| 5 | `S/CheckInfer.lean` の `joinType` と `E_List` の `exprAs`（R10a の反例） | 無し | `if c then x else -x`・`match c with … x - x` を `List[Integer{v \| 0 < v}]` の要素へ（E0474。最初の枝を合流の結果にしない） |
| 6 | `inferClauseResultFuel` の `joinType` と `coerceBlock` | 保護本体の if と節の `2` を `{v \| 0 < v}` の注釈へ | 節の本体 `0` を `{v \| 0 < v}` へ（E0474） |
| 7 | `S/LetBindingCases.join_completed_values` | 値との関係を持つ二つの束縛 `bind a <- 1`・`bind b <- 2` の合流を受理（合流は核の `Integer`） | 無し（合流の型の検査） |
| 8 | 上の不変条件（引数・入れ子で前提を増やさない） | 20 引数・40 引数の呼び出し、50 段の入れ子の呼び出しを注釈へ（E0475 を出さない） | 無し（不変条件の検査） |

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: (a) 比較できる二つの篩の
   合流は弱い方になり、比較できないときは共通の核へ忘却すること、(b) 合流の結果を
   注釈の位置へ直接流す形は、各出どころを同じ行き先へ検査すること（if・match・
   ハンドラ）、(c) リテラルの枝は値の項で篩を証明すること、(d) 最初の枝を合流の
   結果にしないこと（R10a の `b18_if_merge`・`f07_match_merge`）、(e) 合流の
   義務を引数の数・入れ子の深さで前提が育たないようにすること、(f) 値との関係を
   持つ二つの束縛の合流が核へ忘却すること。これらは別々の契約である。
2. **失敗する現実的な退行**: 出どころの型を `join_type` で畳まずに行き先へ流す
   （最初の枝が合流の結果になり、b18・f07 を受理する）、二つ目の後戻りだけを直す
   （ハンドラの合流が最初の枝の型になる）、`awaiting_calls` の前に合流の変数を
   注釈へ結ぶ（注釈付きの合流が E0401 になる）、合流の義務を各出どころへ分けない
   （注釈付きの合流で合流の核が篩を満たさず E0474 になる）、合流の含意の文脈を
   全束縛で作る（E0475）、`Proved` でない含意を新しい篩の根拠にする（受理の拡大）。
3. **既存のテストがその失敗を捕まえない理由**: `.15`・`.15L` の試験は値の式の
   スロットと注釈のない束縛を、`.16`・`.16b` の試験は呼び出しの結果の閉じ方と
   期待型の下の検査を確かめるが、if・match・ハンドラの合流の型と、合流の結果を
   注釈へ直接流す形の各出どころの検査は確かめていない。R10a の台本は拒否の件を
   持つが、受理へ移る形（比較できる枝・注釈へ直接流す形・リテラルの枝）を持たない。
4. **本番のコードが必要としない差し込み口**: 要さない。合流の記録は `Body::joins`
   と `Solver` の非公開の控えだけで、公開の範囲・フラグ・テスト専用の経路を足して
   いない。`join_type` は `pub(super)` の内部の関数である。

## 5. 途中の検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 2.45s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.66s` |

## 6. 完了条件の共通の検査（局所）

| コマンド | 出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.37s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.14s`（警告 0） |
| `cargo fmt --all -- --check` | 差分なし（`FMT_CHECK_OK`） |
| `cargo test -p benitoite --lib`（全件） | `test result: ok. 1866 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.43s` |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.96s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.73s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.84s` |
| `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.12s` |
| `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release` | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1886 filtered out; finished in 35.97s`、`completed 10 release-stack tests` |

`golden` の最初の実行で `testdata/handlers/f1-join-result-type.bnt` の E0514 の
「互いに合わない失敗型」の並びが `String` と `Integer` から `Integer` と `String` へ
変わった。型の判定は変わらず（両方向の効果の制約が同じで、最初に報告する向きだけが
入れ替わった）、表示の順は Lean の規則から決まらない。期待を書き換えず、後戻りで
比較する向きを元の `flow_inner` と同じ（出どころが先）にして、診断を変えないように
した。試験の期待は書き換えていない。

## 7. 共通の指示の 9 の grep

`git diff 696b6371a3867e2dc65410e0ee93568c2ef20931 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の各行:

```text
+                                if let Err(code) = self.equal(&source, &target, &reason) {
+                            if let Err(code) = self.equal(&source, &target, &reason) {
+        if let Err(code) = self.equal(&var, &joined, &reason) {
+            if let Err(code) = self.equal(&ty, &joined, &reason) {
```

試験のモジュールの外の行の理由:

- 1・2 行目: 保留の列を強制的に解く二つの後戻りで、合流の型を結んだ後の出どころと
  行き先を比べる単一化である。向きは、効果の制約の登録順を `flow_inner` と同じに
  保つため、出どころを先にした。
- 3 行目: 合流の変数を、`join_type` が決めた型へ結ぶ単一化である。
- 4 行目: 合流の変数と等しいと控えた束縛の変数を、同じ合流の型へ結ぶ単一化である。

## 8. 取りまとめの探りの確認

### 8.1 受理へ移る形・誤った受理をしない形

| 形 | 期待 | 結果 |
|---|---|---|
| 篩の強さが比べられる二つの枝の合流（弱い方） | 受理・弱い方 | `join_of_comparable_refinements_takes_weaker`（`{v \| 1 < v}` と `{v \| 0 < v}` → `{v \| 0 < v}`） |
| 合流の結果を篩付きの注釈へ直接流す形 | 受理 | `annotated_join_checks_each_source` の行 1・3 |
| リテラルの枝（`if c then x else 3`） | 受理 | 同 行 2（`3` は値の項で `0 < 3` を証明） |
| 比べられない二つの篩の合流を、片方の篩を要する位置へ流す形 | E0474 | 同 行 4（`{0 < v}` の枝を `{1 < v}` へ） |
| 一方の枝だけが篩を満たす合流を注釈へ流す形 | E0474 | 同 行 4・5 |
| 最初の枝の篩を合流の結果にする形（`b18_if_merge`・`f07_match_merge`） | E0474 | `join_does_not_make_first_branch_the_target` |
| ハンドラの合流 | 同じ規則 | `handler_join_uses_same_rule`（受理と E0474 の行） |

反例の台本 `r10b/sweep/run.sh <repo>/target/debug/benitoite` は `misses=0` で、
`expected.tsv` を変えていない。

### 8.2 空のリスト `[]`

`bind xs: List[Integer{v | 0 < v}] <- if c then [] else [1] end if` は E0474 のままで、
受理へ移っていない（`[]` と `[1]` の二箇所）。理由: リストの式の要素型は、リスト
自身が行き先へ流れるときに `.15`・`.16` の要素のスロットで行き先の要素型へ向ける。
合流では枝が合流の変数へ流れるので、その行き先は注釈ではなく合流の核になり、要素型を
注釈から決めない。空の列の要素型は未確定の変数のままで、注釈の要素型
`Integer{v | 0 < v}` との比較が `Proved` にならない。注釈の要素型から空の列の
要素型を決めるのは、`joinType` にも `E_List` にも無い新しい規則である（Lean の
`E_ListRefined` は要素型が既に注釈の要素型と等しいときだけ選ばれる）。この単位では
受理へ広げず、リストの要素型を行き先から決める扱い（.15・.16 の残り）と、.39 の
「Lean より狭い点」へ申し送る。

### 8.3 申し送り (a): 前提の増加（時間とメモリ）

同じ機械・同じ構成（default の debug ビルド、`benitoite check`）で、3 回ずつ実行した
中央の値である。`real` は `/usr/bin/time -l` の実時間、メモリは
`maximum resident set size`。

| 形 | 取り込み前（`696b6371`） | この単位 | 差 |
|---|---|---|---|
| 20 引数の呼び出しを含む合流（両版が受理する形。`wide_measure`） | 0.07s / 35.7 MB | 0.07s / 36.1 MB | 時間 ±0、+0.4 MB |
| 50 段の入れ子の呼び出しを含む合流（両版が受理する形。`deep_measure`） | 0.07s / 37.3 MB | 0.07s / 37.5 MB | 時間 ±0、+0.2 MB |
| 20 引数の呼び出しを注釈へ流す形（`wide20`） | 0.06s / 35.7 MB、E0401 | 0.07s / 35.9 MB、受理 | 受理へ移る |
| 40 引数の同じ形（`wide40`） | 0.07s / 36.2 MB、E0401 | 0.07–0.08s / 36.5 MB、受理 | 受理へ移る |
| 50 段の入れ子を注釈へ流す形（`deep50`） | 0.07s / 36.6 MB、E0474 | 0.07s / 36.7 MB、受理 | 受理へ移る |

時間はプロセスの起動（約 0.06s）が大半で、引数の数・入れ子の深さで増えない。
メモリの増加は 0.4 MB 程度で、E0475 を出す形は無い
（`join_obligations_do_not_grow_with_arity_or_nesting` が 20・40 引数と 50 段で
E0475 を出さないことを確かめる）。

### 8.4 申し送り (b): 誤りの回復の途中

合流の変数を、型が未確定の流れや文脈の写せない流れでは結ばず、従来の型と義務を
保つ（`join_type` の含意を失敗させ、控えた等しさも最後の後戻りで解く）。lib の
全件（誤りの回復の試験を含む 1864 件）と `golden` が通り、基準の版に無い E0401 を
出していない。

### 8.5 申し送り (c): 診断の表示

関係の型 `R` は、合流の分割でも、出どころの義務の `from` をそのまま使う（`R` を
足す前の型を `slot_bases` から出す経路を保つ）。関係の型が診断に出ないことは
`typeck::tests::refine_check::relation_type_is_not_shown_in_diagnostics` が通り、
`golden` の診断の表示も変わっていない。

## 9. 計画からのずれと申し送り

- **`join_type` の引数**: units.md の「合流の判定」が「含意の判定に要る文脈と予算の
  渡し方（引数の追加）は .20 の実装で決めてよい（非公開の関数）」と定めるので、
  `join_type(solver, ctx, record, limit)` とした（signatures.md の
  `join_type(solver, sources)` から、出どころの文脈と上限を渡す形へ変えた）。
  戻り値は `Option<ITy>` のままである。
- **`Solver` の欄**: 合流と等しいと控えた変数（`join_links`）を非公開の欄として
  足した。`Body` の欄は signatures.md の `joins` だけを足した。
- **`obligation_context` の共通化**: 合流の含意を解く段で問い合わせるため、義務の
  文脈の絞りを `obligation_context_with`、`OutCtx` への写しを `out_context_entries`
  として切り出した。`Body::obligation_context` の判定は同じである。
- **後戻りの比較の向き**: E0514 の表示の並びを変えないため、強制して解く二つの
  後戻りで `equal` の引数を出どころが先にした（第 6 節）。型の判定は変えていない。
- **空のリスト**: 第 8.2 節のとおり受理へ移していない。`[]` を `List[Integer{v | 0 < v}]`
  へ流す形（注釈・定数）は基準の版と同じ E0474 のままで、合流の形では `[1]` の
  全体のリスト型の比較も E0474 になる（判定は基準の版と同じ拒否）。
- **ハンドラの値の候補**: 群 A のレビューの申し送りに従い、保護本体と節の本体の
  末尾の流れに値の候補を渡した（`effects/handle.rs`）。
- **弱め方の回避**: 合流の型は二つの後戻りの両方で同じ `join_type` により決め、
  篩を全て保つ形・最初の枝を合流の結果にする形は使っていない。合流の型は出どころの
  型かその核であり、`R` や閉じた呼び出しの結果型を新しく作らない。書き出しが読む
  `expr_types` へ `R`・閉じた型を出さないことは `desugar_export`・`coverage_export`
  の成功で確かめた。
- **範囲の合流（続きの直し）**: 合流の範囲の変数を `scoped_calls` の既定値の選択より
  先に共有させ、三つの腕は核が範囲を含めて合う場合だけ当てるようにした。原因と
  直し方は第 10 節に書いた。`src/typeck/scoped_calls.rs` に非公開の補助
  `pending_source_vars` を足した（単位の触るファイルの外）。
- **試験の追加**: 完了条件の 6 試験に加えて、N1 の例（`join_of_completed_value_bindings`）
  と、引数・入れ子の回帰（`join_obligations_do_not_grow_with_arity_or_nesting`）を
  足した。
- **関数型の効果の合流**: Lean の `joinType` は、両方向の含意が失敗し、核が異なる
  関数型について潜在効果を `effectUnion` で合わせる腕を持つ。units.md の .20 の
  規則は篩の三つの腕（a ≤ b・b ≤ a・共通の core への忘却）だけを定めるので、この
  単位では写していない。効果だけが違う二つの関数値の合流は、従来どおり値の流れの
  比較が効果を比べる（Lean より狭い側）。`.39` の「Lean より狭い点」の候補として
  申し送る。
- **値との関係の完成の時点**: `.15L` の関係は解く段の後で局所の型に足すので、
  合流の型を決める時点の出どころは完成前の seed の型である。値との関係を持つ
  二つの束縛の合流の観測結果（核の `Integer` へ忘却する）は Lean の N1 の例と
  同じであるが、合流の型そのものに `R` の関係を残す形は `.15L` の完了の時点に
  依存する。この単位では受理・拒否・診断を変えていない。
- **作業末の work**: 共通の指示の 10 の第 7 節の work は取りまとめが行う。この
  単位では、途中の検査・完了条件の個別の実行・局所の検査（build・clippy・fmt）・
  lib 全件・golden・vm_handlers・desugar_export・coverage_export・release_stack を
  実行した。

## 10. 取りまとめの work の失敗と直し

### 10.1 失敗

取りまとめの work で、統合試験 `scoped_calls` の
`unannotated_checks_use_top_when_projection_or_join_requires_it`（`tests/scoped_calls.rs` 132 行）が落ちた。入力は注釈の無い
`bind checked <- if flag then Scope.checkPathIn(pattern: "/data/a", path: path) else Scope.checkPathIn(pattern: "/data/b", path: path) end if`。
この単位の版は `E0401 expected Result[Scope.PathIn["/data/a"], ScopeError], found Result[Scope.PathIn["/data/b"], ScopeError]`
（「the branches of `if` must have compatible types」）を出した。基準の版（`696b6371a`）は、
合流で範囲を `Top` へ広げて受理した（試験の名前のとおり）。

### 10.2 原因

二つある。

1. 合流の変数を含む `Flow` を、解く段の二つの後戻りまで保留した。このため
   `scoped_calls::resolve` の既定値の選択が、二つの検査の範囲の変数 e1・e2 が
   まだ別々のまま実行された。基準の版は枝の流れを生成の直後に解き、二番目の枝の
   流れで e1・e2 を単一化していた。同じ未確定の変数を共有する検査は、既定値の
   食い違いで `Top` を選ぶ（`scoped_calls::resolve_selected` の `defaults`）。
   この単位の版では e1・e2 が別々に `/data/a`・`/data/b` へ決まった後に合流を
   比べたので、範囲の違う二つの型として E0401 になった。
2. `join_type` の第三の腕（共通の核への忘却）が、篩を除いた核の違いに範囲を含めて
   いた。範囲が合わない核を「合わない」として先の出どころの型へ倒すだけで、
   基準の版の後戻りの比較（範囲の変数の単一化と `Top` への拡大）へ戻していなかった。

### 10.3 直し方

1. **範囲の変数の共有**（`solve::unify_join_cores`・`scoped_calls::pending_source_vars`）:
   解く段の各巡の先頭で、合流の出どころの型を同じ位置で比べ、両方が
   `scoped_calls` の既定値の対象（`pending.source`）である型変数のときだけ単一化する。
   構築子・適用・関数型・篩型の同じ位置だけを辿る。篩を持つ型引数、呼び出しの結果の
   変数、入れ子の合流の変数は結ばない。これで二つの検査が同じ変数を共有し、
   既定値の衝突で `Top` へ広がる（範囲は R10a の決定のまま変えない）。
2. **三つの腕を当てる条件**: `join_pair` は、a ≤ b と b ≤ a が `Proved` でなく、
   篩を除いた核が範囲を含めて構造で等しいときだけ核を返す。核が合わないときは
   `None` を返し、合流の型を決めない。`solve::join_needs_decision` は、どちらの
   出どころにも篩が届かず、型も確定している合流を、基準の版の後戻りの比較に任せる。
3. **保留した等しさの強制**: 後戻りで保留した `Equal` を `solve_pair` へ戻すと、
   合流の型を決めない選択のときに同じ制約を保留し続けて解く段が進まない。
   後戻りの箇所で `equal` を直接呼んで解く（基準の版の後戻りと同じ）。

採らなかった案:

- 合流の `Flow` をすべて生成の時点で解く。篩の三つの腕が使えず、最初の枝が
  合流の型になる（R10a の反例の原因に戻る）。
- 範囲の違いを `join_type` で `Top` とみなす。Lean の `joinType` に無い規則であり、
  固定の狭い範囲の注釈へ `Top` を流す誤った受理になる。

### 10.4 足した試験

`src/typeck/tests/refine_check.rs` に二つ足した。

| 試験 | Lean の規則・契約 | 確かめること |
|---|---|---|
| `join_of_ranges_and_refinements_widens_ranges_to_top` | `joinType` の三つの腕と、R10a の「範囲が一つに決まらないときは `Top`」 | 範囲の違う二つの `Scope.checkPathIn` の結果に篩付きの値を組にした合流が受理され、`call_ranges` の二つが `Top`、合流の型の `PathIn` が `Top`、篩は弱い方の `{v \| 0 < v}`（`{v \| 1 < v}` は残らない） |
| `join_of_ranges_and_refinements_does_not_accept_wrong_annotations` | 同上（拒否の行） | 注釈の篩を `{v \| 1 < v}` にすると E0474、注釈の範囲を `"/data/a"` にすると E0401。どちらも処理系の不具合を出さない |

出力の行:

```text
test typeck::tests::refine_check::join_of_ranges_and_refinements_widens_ranges_to_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1897 filtered out; finished in 0.08s
test typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1897 filtered out; finished in 0.16s
```

### 10.5 この続きの検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.40s` |
| 落ちた試験（`--exact`） | `test unannotated_checks_use_top_when_projection_or_join_requires_it ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.37s` |
| `cargo test -p benitoite --test scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s` |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.96s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.66s` |
| `cargo test -p benitoite --lib` | `test result: ok. 1866 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.43s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.68s`（警告 0） |
| `cargo fmt --all -- --check` | 差分なし（`FMT_OK`） |
| `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now`、`misses=0` |

この続きで `src/typeck/scoped_calls.rs` に非公開の補助 `pending_source_vars` を
足した。単位の「触るファイル」の外だが、範囲の変数を `scoped_calls` の外から
識別するために必要であり、公開の範囲と規則は変えていない。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読み、受け入れる。
  - `join_type` の引数の形と `Solver` の欄は、非公開の関数の選択である。
  - 関数型の効果の合流（Lean の `effectUnion` の腕）は写していない。空のリストは E0474 のままである。どちらも Lean より狭い側の差なので、取りまとめの申し送りに書いて .39 の一覧へ回した。
- 受理を広げる変更なので、取りまとめが取り込み前（`696b6371a`、R10b.19 の取り込み）とこの単位の debug の実行ファイルで、合流の探りの入力 11 本を走らせて比べた。
  - 受理（取り込み前は E0474）
    - `1 < v` と `0 < v` の if の合流を `0 < v` を要する引数へ渡す形
    - `if c then x else 3`（`x: Integer{v | 0 < v}`）を `0 < v` の注釈へ流す形
  - E0474（取り込み前と同じ）
    - 同じ合流を `1 < v` を要する引数や注釈へ流す形
    - 比べられない `v < 5` と `0 < v` の合流を、片方の篩を要する引数へ渡す形
    - `if c then x else 0` を `0 < v` の注釈へ流す形
    - 篩の無い枝を含む合流
    - リテラルだけの if（`if c then 1 else 2`）の結果を篩付きの引数へ渡す形。if は値の式でないので、関係を持たない。
- 取りまとめの work の一回目で、統合試験 `scoped_calls` の `unannotated_checks_use_top_when_projection_or_join_requires_it` が落ちた（第10節）。範囲の違う二つの `Scope.checkPathIn` の結果の if の合流が E0401 になっていた。
  - 同じ会話で差し戻した。直し方は二つである。
    - 範囲の変数を合流の出どころで共有する。
    - 篩の届かない合流は、基準の版の後戻りの解き方に任せる。
  - 直した後も、上の探りの結果は同じである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work（直した後）
  - コマンド: `scripts/check.sh --level work --base 696b6371a3867e2dc65410e0ee93568c2ef20931 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` と、Rust の単位の 10 の `--test`
  - 群 C の最後の単位なので、最適化したビルドでの深い再帰の試験（release_stack）を加えた。
  - 結果: 終了 0、約 7 分。lib 1,866 件（ignored 32）、release_stack 10 件。
