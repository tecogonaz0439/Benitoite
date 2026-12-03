# R10b.24 値の位置の Equal を流れへ — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `686979785ce3d7605da06d13f0cd83f679a6c966`。
- 依存の .23（`a32267da5`）は B_WORK に入っている（`git merge-base --is-ancestor a32267da5 686979785` が終了 0）。
- 作業の木は `<repo>` のブランチ `m014/r10b.24` である。
- 取りまとめの探りの入力は `r10b/r10b.24/probes/`（`r01`〜`r06`）にある。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/records.rs` | 更新の元の値を `flow` で流し、結果の型引数を元の値の解いた型引数（篩を含む）にした。生成の時点で同じ record の型引数を結ぶ。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `record_update_base_flow_keeps_obligation`（P3）を新しい契約に更新し、`record_update_keeps_the_base_type_arguments`（探り `r01`〜`r06`）を足した。 |
| `crates/benitoite/src/typeck/generate.rs` | **単位の「触るファイル」の外**。使われなくなった `add_refine_obligation` を消した（第10節のずれ 1）。 |

`r10b/sweep/expected.tsv` は変えていない。`bash …/r10b/sweep/run.sh <repo>/target/debug/benitoite` は `misses=0` である（第6節）。

## 2. 実装の概要

`records::expr` の更新の元は、次の形にした。

1. `let t = ctx.expr(base)` で元の値の型を付ける。評価の順と診断の位置は変えていない。
2. `let core = strip_top_refinement(&t)` で先頭の篩の層だけを剥がす。型引数の中の篩は剥がさない。Lean の `E_RecordUpdate` の `ts` は元の値の型引数であり、`ValsTys` は欄の値をその型引数で具体化した欄の型で検査する。
3. 結果 `ret` と `core` が同じ record の構成子と同じ引数の数を持つ `Con` のとき、`ctx.solver.equal(&ret, core, &reason)` で結果の型引数をその場で元の値の型引数へ結ぶ。結果の型引数は、解いた元の値の型引数（篩を含む）になる。欄の型 `params` は `instantiate` の同じ変数を共有するので、欄の値はその型引数で具体化した欄の型への義務で検査する。
4. `flow(ctx, t, ret.clone(), base, ReasonKind::RecordBase, None, false)` で、元の値そのものを値の流れとして結果の型へ流す。義務の `from` は元の値の型、`to` は元の値の型引数を持つ結果の型、`value` は `None` である。先頭の篩の層はこの義務が判定する。

3 の結びを生成の時点で行うのは、`bind` の注釈の流れが `Priority::Declared` で通常の流れより先に解かれるためである。注釈の流れを先にすると、注釈の型引数（例: `Pair[Integer]` の `Integer`）が結果の型引数を決めてしまい、元の値の型引数の篩が失われ、欄の値の検査も弱くなる。注釈の篩は `flow` の義務で判定し、元の値の型へ移さない（P3）。

元の値の型が解く前で型引数が決まらないとき（型変数や同じ record の `Con` でないとき）は、3 の結びをせず 4 の `flow` に任せる。`flow` は解いた後に型変数を共有する。芯へ落とす扱い（前の版）は Lean より狭く、正しい更新を落としたので採らない。

`generate.rs` から消した `add_refine_obligation` は、.01 が `flow_with_reason`・`add_refine_obligation_value` を足した後も records.rs だけが使っていた薄い入口である。標準ライブラリの値の流れを義務にしない不変条件は `add_refine_obligation_value` の `is_user_module` の検査が保つ。振る舞いは変えていない。

### 2.1 受理の変わる形

- `b: Pair[Integer{v | 0 < v}]` に `Pair(..b, second: 1)` とすると、結果は `Pair[Integer{v | 0 < v}]` になり、`Pair.first` は `Integer{v | 0 < v}` である（探り `r01`）。
- `F[A]` の欄 `f: function(x: A) -> Unit` のような逆変の型引数でも、更新は元の値の型引数を保つ（探り `r06` の受理、`r03` の `h(x: 0)` の E0474）。
- 更新の欄の値は、元の値の型引数で具体化した欄の型で検査する。`b: Pair[Integer{v | 0 < v}]` に `second: 0` とすると E0474 になる（探り `r02`）。前の版は、注釈を `Pair[Integer]` にした弱い形を受理していた（第9.3節の補足）。
- 注釈が弱い形（`bind c: Pair[Integer] <- Pair(..b, second: 0)`）も、欄の値が元の値の型引数の篩を満たさないので E0474 になる。
- 反例の台本の `c08_record_update`・`c08b_record_update_ref` は、欄の値の E0474 で `reject E0474` のままである。

## 3. 完了条件の確かめ

### 3.1 完了条件の試験

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_update_base_flow_keeps_obligation` の出力:

```text
test typeck::tests::refine_check::record_update_base_flow_keeps_obligation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1918 filtered out; finished in 0.24s
```

試験の行は次のとおりである。Lean の定義名は行ごとにコメントへ書いた。

| 行 | ソース | 期待 | Lean の根拠 |
|---|---|---|---|
| 受理 | `record Pair[A]` の `b: Pair[Integer{v \| 0 < v}]` に `Pair(..b, second: 1)` | 誤りなし。`RecordBase` の `from` と `to` は `Pair[Integer{v \| 0 < v}]`、判定は `Accepted`、値の項は `None`。元の値の式と更新の式の型も篩を保つ | `E_RecordUpdate` の `ts = Integer{v \| 0 < v}` と `ValsTys` |
| P3 | 同じ `b` に `Pair(..b, second: 6)` を `Pair[Integer{v \| 5 < v}]` の注釈へ流す | E0474。更新の式と元の値の型は `0 < v` のままで、注釈の `5 < v` が移らない | 注釈の篩は `Flow` の義務で判定し、出どころへ移さない（P3） |
| 拒否 | `b: Pair[Integer]` の更新を `Pair[Integer{v \| 0 < v}]` の引数へ渡す | E0474、`ReportKind::Internal` なし | 値の式でない結果に `E_Refine` の導入は無い |

探り `r01`〜`r06` の試験は `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_update_keeps_the_base_type_arguments` で確かめた。

```text
test typeck::tests::refine_check::record_update_keeps_the_base_type_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1918 filtered out; finished in 0.44s
```

### 3.2 直す前のコードで失敗すること

- 生成の時点の型引数の結び（第2節の 3）を外すと、P3 の試験は
  `the argument 0 is not refined: Con(Adt(…), [Con(Builtin(Integer), [], …)], …)`
  で失敗する。注釈の流れが先に解かれ、更新の結果の型引数から元の値の `0 < v` が失われることを捕まえている。
- 前の版（結果の型引数を芯にする）では、探りの試験の `r01`・`r06` が E0474 で失敗する。

### 3.3 棚卸しの表（P3）

`grep -rn 'equal(' src/typeck` の生成の段の呼び出しと、解く段の値の単一化を並べる。列は「値の位置か」「篩が行き先から出どころへ移りうるか」「処置」である。

| # | 箇所 | 値の位置か | 行き先から出どころへ移りうるか | 処置 |
|---:|---|---|---|---|
| 1 | `records.rs` 128 行（更新の元の型引数の結び） | いいえ（型引数の同一化。値そのものは直後の `flow`） | いいえ（元の値の型引数を結果の型引数へ写す向きだけであり、行き先の層は写さない） | この単位の変更（生成時の `solver.equal`） |
| 2 | `records.rs` 247 行（record のパターン） | いいえ（パターン） | いいえ（スクルーティニーと欄の型を結ぶ） | `Equal` のまま |
| 3 | `generate.rs` 339 行（関数の本体の末尾） | はい（本体の値） | いいえ（行き先は篩を持たない `Unit`） | `Equal` のまま |
| 4 | `generate.rs` 738 行（パイプの適用の呼ぶ値の関数の形） | いいえ（関数の形の比較） | いいえ（関数型の形だけを結び、引数の流れは別に義務にする） | `Equal` のまま |
| 5 | `generate.rs` 1024 行（`and`・`or` の被演算子） | はい（被演算子） | いいえ（行き先は篩を持たない `Boolean`） | `Equal` のまま。演算子は J-R10b-1b により .30 まで今の形 |
| 6 | `generate.rs` 1052 行（`else` の無い `if` の枝） | はい（枝の値） | いいえ（行き先は `Unit`） | `Equal` のまま |
| 7 | `generate.rs` 1556 行（ラムダの本体の末尾） | はい（本体の値） | いいえ（行き先は `Unit`） | `Equal` のまま |
| 8 | `generate.rs` 1666 行（式の文の値） | はい（捨てる値） | いいえ（行き先は `Unit`） | `Equal` のまま |
| 9 | `generate.rs` 2279 行（`not` の被演算子） | はい（被演算子） | いいえ（行き先は `Boolean`） | `Equal` のまま。演算子は .30 まで今の形 |
| 10 | `generate.rs` 2353 行（`match` の対象とパターン） | いいえ（パターン） | いいえ | `Equal` のまま |
| 11 | `generate.rs` 2429 行（構成子パターンの引数） | いいえ（パターン） | いいえ | `Equal` のまま |
| 12 | `generate.rs` 2470 行（誤りの構成子パターン） | いいえ（誤りの回復） | いいえ | `Equal` のまま |
| 13 | `generate.rs` 2539 行（束縛のパターン） | いいえ（束縛のパターン。値の流れは `flow` が別に作る） | いいえ | `Equal` のまま |
| 14 | `pattern_ext.rs` 68 行（リストのパターンの要素） | いいえ（パターン） | いいえ | `Equal` のまま |
| 15 | `pattern_ext.rs` 174 行（パターンの別名） | いいえ（パターン） | いいえ | `Equal` のまま |
| 16 | `pattern_ext.rs` 189 行（`match` のガード） | はい（ガードの値） | いいえ（行き先は `Boolean`） | `Equal` のまま |
| 17 | `solve.rs` の `flow_inner` の `_` の腕（`Flow` の芯が具体型に届いたとき） | いいえ（解く段） | いいえ（`flow_pair` が篩を消した後の形だけを結ぶ） | `Equal` のまま |
| 18 | `calls.rs` 817 行・`effects/special.rs` 261・297 行・`context.rs` 715 行（誤りの回復と `try` の結果） | いいえ（回復と試行の単一化） | いいえ | `Equal` のまま |

値の位置の `Equal`（前の版の `equal(ret, t)` と `add_refine_obligation`）は無くなった。更新の元の値は `flow` が運び、残る `equal(` は型引数の同一化（1 行目）と、値の位置でない比較（2〜18 行目）だけである。行き先が篩を持たない型（`Unit`・`Boolean`）の値の位置は、行き先から出どころへ層が移りえない。

## 4. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか**: 更新の結果の型引数が元の値の解いた型引数（篩を含む）になり、欄の値がその型引数で具体化した欄の型で検査されること（`E_RecordUpdate` の `ts` と `ValsTys`）。元の値から結果への値の流れが `flow` であり、先頭の篩の層を義務で判定すること。行き先の注釈の篩が元の値の型へ移らないこと（P3）。共変（`r01`）・逆変（`r03`・`r06`）の型引数で同じ契約が成り立つこと。三つは独立した契約である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか**: 生成の時点の型引数の結びを外すと、注釈の流れが先に解かれて結果の型引数が注釈の型になり、P3 の試験が「the argument 0 is not refined」で失敗する。結果の型引数を芯へ落とす前の版では、`r01`・`r06` の受理の行が E0474 で失敗する。第 3.2 節で実際に失敗することを確かめた。
3. **既存のテストがその失敗を捕まえないのはなぜか**: 一つの契約には、最も適した境界に主となるテストを一つ置く。`record_field_literals_are_related` は欄の値の受理・拒否を確かめるが、更新の結果の型引数と欄の型の関係を見ない。`record_fields_do_not_grow_later_contexts` は後の文脈だけを見る。`record_errors_and_alias_spelling` は `Box(..b, value: "x")` の E0401 の位置を見るが、元の値の型引数を保つかを見ない。更新の元は型検査の段の `records::expr` が持ち主であり、二つの試験がそこで守る。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか**: 要しない。`ctx.solver.equal`・`flow`・`strip_top_refinement` は本番の経路で使う。新しい公開の型・関数を足していない。

試験は表の形であり、受理の行と同じ表に拒否の行（`b: Pair[Integer]` の更新を `Pair[Integer{v | 0 < v}]` へ渡す行）を置いた。この単位で消したテストは無い。本番のコードは `generate.rs` の 11 行を消し、`records.rs` は 46 行の差し替え（+38・−8）である。試験は `refine_check.rs` に 332 行を足した（表のコメントと補助を含む）。

## 5. 共通の指示の 9 の grep

```text
$ git diff 686979785 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            let _tied = ctx.solver.equal(&ret, core, &r).is_ok();
+        .expect("the RecordBase obligation is in the output");
+        .expect("the RecordBase obligation is in the output");
```

- `ctx.solver.equal` の行は `records.rs` の本番のコードである。値ではなく、更新の結果の型引数を元の値の型引数へ結ぶ同一化であり、値そのものは直後の `flow` が運ぶ（第2節）。
- `.expect(` の二行は `tests/refine_check.rs` の試験のモジュールの中にあり、テストの失敗を panic で表すためのものである（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 13.27s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.92s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 完了条件の試験（P3） | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_update_base_flow_keeps_obligation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1918 filtered out; finished in 0.24s` |
| 探りの試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_update_keeps_the_base_type_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1918 filtered out; finished in 0.44s` |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::` | `test result: ok. 278 passed; 0 failed; 0 ignored; 0 measured; 1641 filtered out; finished in 17.25s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1887 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 94.50s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 66.50s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.80s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.63s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.12s` |
| 反例の台本（読むだけ） | `bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now` / `misses=0`（`expected.tsv` は変えていない） |
| 別の record を元にした更新の診断 | `benitoite check <tmp>/base_mismatch.bnt` | E0401 が 1 件だけ（`A(..b, v: 1)` の `b: B`）。二重の報告は無い |
| 弱い注釈の欄の検査 | `benitoite check <tmp>/weak_annotation.bnt` | 終了 2 `error[E0474]`（`Pair(..b, second: 0)` の欄の値。注釈の `Pair[Integer]` に引かれない） |

診断の期待は書き換えていない。`record_errors_and_alias_spelling` の `Box(..b, value: "x")` の E0401 の位置は直す前と同じ `5:28` である（`cargo test -p benitoite --lib -- --exact typeck::tests::record_errors_and_alias_spelling` が通る）。交換の書き出しが読む型の経路へ `R` や閉じた型を出していない（`desugar_export` と `coverage_export` が通る）。

## 7. 性能（申し送り (a)）

取りまとめの補足 (a) の 20 引数の呼び出しと 50 段の入れ子を、最終の版で測り直した。入力は `<tmp>` に置き、`wide20.bnt` は 20 引数の依存する篩付きの関数を 1 回呼ぶ形、`nest50.bnt` は依存する結果を返す 1 引数の関数の呼び出しを 50 段入れ子にした形である。比較は B_WORK を `git archive` で別のディレクトリへ写してビルドした版と、この作業の版である（どちらも debug ビルドの `check`、macOS の `/usr/bin/time -l`、時間は定常状態の 3 回の中央値、メモリは maximum resident set size の中央値）。

| 入力 | B_WORK の版 | この作業 |
|---|---|---|
| `wide20.bnt`（20 引数） | 0.07 秒・35,110,912 バイト | 0.07 秒・35,274,752 バイト |
| `nest50.bnt`（50 段） | 0.07 秒・36,143,104 バイト | 0.07 秒・36,454,400 バイト |

差は 0.01 秒未満と約 0.2〜0.3 MB であり、実行ごとのばらつきの範囲にある。E0475（手数の打ち切り）はどちらでも出ていない。この単位は `call_contexts` と引数の義務の作り方を変えていない。更新の元は 1 回の更新について `Flow` と義務を一つずつ積み、型引数の同一化を一つ行うだけで、引数の数や入れ子の深さで前提を増やさない。record の欄の文脈も .20b の形を保つ。

## 8. 逆変・不変の位置の探り

群 C のレビューの申し送りに従い、次の位置を CLI の `check` で試した。この単位はこれらの位置の型付けを変えていない。

| 位置・入力 | 期待 | 結果 |
|---|---|---|
| ラムダの引数（逆変）で層を足す: `take(f: function(x: Integer) -> Unit)` へ `lambda(x: Integer{v \| 0 < v}) -> Unit` を渡す | 値の項の無い層を逆変の位置で足すので E0474 | 終了 2 `error[E0474]` |
| ラムダの引数（逆変）で層を落とす: `take(f: function(x: Integer{v \| 0 < v}) -> Unit)` へ `lambda(x: Integer) -> Unit` を渡す（受理の対照） | `Integer{v \| 0 < v} ≤ Integer` の向きで層を落とすので受理 | 終了 0 |
| 効果の失敗型（不変）: `function() -> Unit uses Failure.Fail[Integer]` を `Failure.Fail[Integer{v \| 0 < v}]` の位置へ渡す | 不変の位置で層を消さないので拒否 | 終了 2 `error[E0514]`・`error[E0401]`（`ReportKind::Internal` なし） |
| record の逆変の型引数: `r03`・`r06`（`F[A]` の欄 `f` の引数が `A`） | 更新は元の値の型引数を保ち、`f` の引数の型もその型引数になる | `r03` は `h(x: 0)` で E0474、`r06` は受理（第9節の表） |
| record の欄の文脈: `Pair(first: p, second: 1)` の後の `bind y: Integer{v \| 0 < v} <- 3` | 後の義務の文脈に欄の `Arg` が残らない | `record_fields_do_not_grow_later_contexts` が ok |

## 9. 取りまとめの探りと直し

### 9.1 原因

前の版は、更新の結果の型引数を元の値の型から篩を除いた芯の型引数にしていた（`strip_top_refinement` の前の `erase_refinements` と、芯への `equal`）。そのため次の二つが起きた。

- 共変の型引数で篩が失われた。`Pair.first(c)` の型が `Integer` になり、`needPositive` が E0474 になった（`r01`）。
- 逆変・不変の型引数では、元の値から芯への流れ（`F[Integer{v | 0 < v}]` から `F[Integer]`）そのものが断られた（`r06` の E0474、`r05` の E0401）。

Lean の `E_RecordUpdate` の `ts` は、元の値を `HasTypeQ … base (.data cd.data ts)` で型付けられる値である。元の値の型引数をそのまま `ts` にすれば（篩を含む）、`r01`・`r06` は受理される。芯を `ts` にする選び方は健全だが Lean より狭い。

### 9.2 直し方

1. `ts` を元の値の解いた型引数（篩を含む）にした。`strip_top_refinement` は先頭の篩の層だけを剥がし、型引数の篩は残す。
2. 結果の型引数は、生成の時点で元の値の型引数へ結ぶ（`ctx.solver.equal`）。`bind` の注釈の `Declared` の流れに型引数を決めさせないためである。結べないとき（元の値の型が型変数など）は `flow` が解いた後に変数を共有する。
3. 元の値から結果への値の流れは `Equal` ではなく `flow` のままにした。先頭の篩の層は義務で判定する。注釈の篩は注釈の `flow` の義務で判定し、元の値の型へ移さない（P3）。
4. 欄の値は、`instantiate` の同じ変数を共有する欄の型への義務で検査する。型引数を結ぶと、欄の型も元の値の型引数で具体化される。

### 9.3 探りの結果（直した後の版）

| 入力 | 取り込み前 | 前の版 | 直した後 | 正しい結果との一致 |
|---|---|---|---|---|
| `r01`（`Pair.first(c)` を `needPositive` へ） | 受理 | E0474 | 受理（終了 0） | 一致 |
| `r06`（`F` の逆変の型引数の更新の後 `h(x: 1)`） | 受理 | E0474 | 受理（終了 0） | 一致 |
| `r05`（`R[A]` の `Reference[A]` の更新） | E0501 | E0401（更新で） | 更新は受理。後で `Reference.set(value: 0)` の E0474 と、`State` を宣言しない E0501 | 一致（更新そのものは受理、後の誤りは別） |
| `r02`（`Pair` を `second: 0` で更新して注釈へ） | E0401 | E0474 | E0474（`18` 行の欄の値） | 一致 |
| `r03`（`F` の更新の後 `h(x: 0)`） | E0474 | E0474 | E0474（`20:8`） | 一致 |
| `r04`（`F` の更新を `F[Integer]` の注釈へ流す） | E0474 | E0474 | E0474（`18` 行。逆変の型引数の層を落とせない） | 一致 |

補足の探り:

- 弱い注釈 `bind c: Pair[Integer] <- Pair(..b, second: 0)` は、前の版は受理したが、直した後は欄の値の E0474 になる（`ts` が元の値の型引数であるため）。
- 別の record を元にした更新（`A(..b, v: 1)`、`b: B`）は E0401 を 1 件だけ報告する。
- P3 の注釈の例（`Pair[Integer{v | 5 < v}]`）は E0474 になり、更新の式と元の値の型は `0 < v` のままである。

### 9.4 群 C の位置ごとの規則との照合

`r10b/r10b.20a/results.md` 第6節の位置ごとの規則と食い違わないことを確かめた。この単位は新しい型の位置を作らず、更新の型引数と、従来の `Flow` の注釈・欄の義務だけを扱う。

| 位置 | `.20a` 第6節の規則 | この単位の扱い |
|---|---|---|
| 共変（record の共変の型引数、値の頂上） | 層を除くか、値の項で置き換える | 元の値の型引数（篩を含む）をそのまま保つ。層を除かない。`r01` は受理する |
| 逆変（`F[A]` の欄 `f` の引数の `A`） | 層を除かず E0474 で断る | 更新は元の値の型引数を保ち、元の値から結果への流れは自分自身になるので層を消さない。`r06` は受理、`r03` の `h(x: 0)` は E0474、`r04` の注釈は E0474 |
| 不変（`R[A]` の `Reference[A]`） | 層を除かず E0474 で断る | 更新は型引数を保つ。後の `Reference.set(value: 0)` の引数で E0474。`r05` の更新そのものは受理 |
| 推論の位置（引数・呼び出しの対象・パイプの左辺） | 芯がスロットを読む結果を断る | この単位はその位置の型付けを変えない。注釈は従来の `Flow` で判定する |

## 10. 計画からのずれと申し送り

- **ずれ 1（触るファイル）**: `src/typeck/generate.rs` を触った。`add_refine_obligation` が records.rs の変更で未使用になり、`dead_code` の警告が `-D warnings` でビルドを止めたためである。消したのは records.rs 専用の薄い入口だけで、振る舞いは変えていない。`signatures.md` 第0節・第2節は `add_refine_obligation` を義務の作る箇所として名指ししているので、文書の名前を `add_refine_obligation_value` 又は `flow_with_reason_value` へ直すことを取りまとめへ申し送る。
- **ずれ 2（生成の時点の型引数の同一化）**: 結果の型引数を元の値の型引数へ結ぶために `ctx.solver.equal` を生成の時に一度呼ぶ。値の流れは `flow` のままであり、`Equal` の制約を値の位置に積むのではない。注釈の `Declared` の流れより先に型引数を決める必要があるためである。代わりに更新の元の流れを `Priority::Declared` にする案は、優先度の意味（宣言された型か）を変え、由来と診断に及ぶので採らない。
- **ずれ 3（解く前で型引数が決まらないとき）**: 元の値の型が型変数のときは生成の時に結ばず、`flow` が解いた後に変数を共有する。この場合、後から来る注釈の型引数が結果の型引数を決めうる（前の版からの動き）。探りには無い形であり、芯へ落とす扱い（Lean より狭い）は採らない。
- **申し送り 1（.26 への前提）**: .26 が全体の篩を持つ record の更新を扱うとき、更新の元は Lean と同じく「全体の篩を持たない `data` の型」へ流すこと。この単位の型引数の結びは元の値の型引数（篩を含む）を結果へ写す。全体の篩は別の層として義務にする。
- **申し送り 2（性能 short）**: この単位の変更は record の更新のたびに `Flow` と義務を一つずつ積み、型引数の同一化を一つ行う。取りまとめが取り込み前に `classes-300`・`interval-http-256` などで .20b の版との時間を比べる。手元の 20 引数・50 段の比較では退行は無い（第7節）。
- **申し送り 3（受理の広がり）**: 前の版が受理していた弱い注釈の形（`bind c: Pair[Integer] <- Pair(..b, second: 0)`）は E0474 に戻った。Lean の `ts` を元の値の型引数にする選び方に合わせたものであり、受理を広げていない。

## 取りまとめの確かめ（2026-11-15）

- 第1節の、触るファイルの外の `generate.rs`（使われなくなった `add_refine_obligation` の削除）は受け入れる。
- 受理を変える単位なので、取りまとめは取り込み前（`686979785`、R10b.20b の取り込み）とこの単位の debug の実行ファイルで、record の更新の探り 6 本を走らせて比べた。入力は [probes/](probes/) にある。逆変（関数型の欄）と不変（`Reference` の欄）の型引数を含めた。
- 最初の版は、結果の型引数を、篩を除いた芯にしていた。そのため、正しい更新（`r01`・`r06`）を断っていた。同じ会話で差し戻した（第9節）。
- 直した後の結果は次のとおりである。
  - `r01`・`r06` は受理する。
  - `r02`・`r03`・`r04` は E0474 である。`r03`・`r04` は `run` でも E0474 で止まる。
  - `r05` の更新そのものは受理する。後の誤りは別である。
  - 弱い注釈へ流す更新（`bind c: Pair[Integer] <- Pair(..b, second: 0)`）は E0474 である。Lean より狭い側なので、取りまとめの申し送りに書いて .39 の一覧へ回した。
- 群 C のレビューの探り 425 本の終了状態と最初の診断の符号は、取り込み前の版と一つも違わない。性能の入力 `http256` は 0.29 秒のままである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（直した後）
  - コマンド: `scripts/check.sh --level work --base 686979785ce3d7605da06d13f0cd83f679a6c966 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 5 分、lib 1,887 件（ignored 32）
