# R40.all-fix 合わせた枝の交換試験の退行の調べと直し（処理系）

2026-11-20。担当は Claude Opus 5.5（サブエージェント）。作業木は `../Benitoite-r40`（枝 `m014/r40.all`）、B_WORK と開始時の HEAD は `e171e24c4fd2176eef14955adeb8cad5db7a1093` である。git の書き込み操作は行っていない（組み合わせの確認に使った一時の作業木は、コミットせずに `git merge --abort` の後 `git worktree remove` で消した）。

## 1. 結果の要約

- `unknown refinement call` の原因は、パイプの節点を呼び出しとして登録していなかったことである。書き出しの写し方の表に、パイプの左辺の閉じ方を足して直した。
- 直した後、`export_corpus_sample_with_refined_stdlib` は別の理由で失敗した。`stdlib/l40-collections.bnt` の `main` の中の部分適用が依存する関数型を持ち、交換の版の外（`dependent function type`）になる。これは書き出しの写しの不具合ではなく、R40.32 の精密な宣言によって交換の版の境界を越えたものである。取りまとめの判断（2026-11-20、案 C）に従い、関門で名前を固定した一覧の定義だけを許した（第6節）。

## 2. 原因の組み合わせ

各単位の枝のコミットで同じ試験（`cargo test -p benitoite --test desugar_export -- --exact export_corpus_sample_with_refined_stdlib`）を走らせた。合わせた版は、scratchpad の一時の作業木で `git merge --no-commit --no-ff` して作り、コミットしていない。

| 版 | 結果 |
|---|---|
| `45f8e1bb5`（`m014/r40.f` の先頭、R40.31。試験は R40.36〔`966f7783e`〕が加えた） | 成功 |
| `45f8e1bb5` ＋ `c2e31f26b`（`m014/r40.f2` の R40.32 の直前。R40.18・.19・.37 を含む） | 成功 |
| `45f8e1bb5` ＋ `c1997c92b`（R40.32 まで） | 失敗（`unknown refinement call`） |
| `e171e24c4`（B_WORK） | 失敗（同じ） |

R40.32 との合わせでは、`crates/benitoite/src/typeck/tests/refinement.rs` と `crates/benitoite/tests/refinement_domains.rs` が衝突した（両側が末尾に試験を足した）。この試験の対象でないので `r40.f` 側を採った。

原因の組み合わせは、R40.36 の関門の試験 × R40.32 の `Map.remove` の精密な結果（`Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) - 1`）である。R40.31・R40.18・.19・.37 は関わらない。`m014/r40.f2` には関門の試験が無いので、その枝だけでは現れなかった。

失敗した式は `stdlib/l40-collections.bnt` の次の行のパイプ全体（節点 31、バイト 622〜689）である。

```text
bind changed <- Map.set(m: original, k: "b", value: 20) |> Map.remove(m: _, k: "c")
```

右辺は穴のある部分適用なので、型検査器は `generate::pipe` から `apply`・`apply_dependent` へ進み、パイプの節点を呼び出しとして結果の型を `ArgSlot { call: 31, index: 0 }`（左辺）で書く。述語は次のとおりである。

```text
Or(Eq(Measure(MapSize, Var(Bound(0))), Measure(MapSize, Var(ArgSlot { call: NodeId(31), index: 0 }))),
   Eq(Measure(MapSize, Var(Bound(0))), Add(Measure(MapSize, Var(ArgSlot { call: NodeId(31), index: 0 })), Integer(-1))))
```

書き出し（`crates/benitoite/tests/desugar_export/exchange.rs`）は、`a::Expr::Call` の `prepare_refinement_call` でだけ呼び出しの閉じ方を登録し、パイプの節点を登録していなかった。`refined.rs` の `close_image` が節点 31 を表で引けず、`unknown refinement call` になった。

同じ原因の隠れた不具合がもう一つあった。穴の無い直接の呼び出しへのパイプ（`m |> Map.remove(k: "c")`）は、型検査器が右辺の呼び出しの節点で左辺を位置 0 に挿入する（`CallPlan::inserted_first`）。書き出しは明示引数だけを登録していたので、結果が左辺を参照すると `unknown refinement argument slot` で止まる。直す前の書き出しに下の探りの入力を与えて、この誤りで止まることを確かめた。

## 3. 直し

`crates/benitoite/tests/desugar_export/exchange.rs` だけを変えた。型検査器・標準のソース・Lean・受理と拒否の規則は変えていない。

- パイプの書き出しを `Surface::pipe` に分けた。左辺を書き出した後、左辺の型と値（`closing_argument`・`refinement_value`）から閉じ方を作る。
  - 右辺が `inserted_first` の直接の呼び出しなら、閉じ方を `RefinementContext::pipe_inserted` に置き、右辺の `prepare_refinement_call` が位置 0 の引数として受け取る（Lean の `inferPipeFuel` の `.call` の枝。`closeCallResult` が `lhsTerm :: ss.terms` と `0 :: positions` を使う）。
  - それ以外（呼ぶ値への適用）は、パイプの節点を、左辺だけを位置 0 に渡す呼び出しとして登録する（同じく `E_PipeApplyDirect`・`E_PipeApply` の枝。呼ぶ値の束縛は引数の位置を持たない）。
- 閉じた像の形は既存の `close_image` のままである。左辺が値の項を持たなければ層を落とし、局所なら局所の番号へ写す。Lean の `closeCallResult` が値を持たない項で `outerType` に戻るのと同じである。
- 右辺を書き出した後に `pipe_inserted` が残っていれば止める。

新しい試験 `export_pipe_left_operand_closes_call_result`（`crates/benitoite/tests/desugar_export.rs`）で、`bind r <- m |> Map.remove(k: "c")` の束縛の型の篩が、局所 m（番号 1）へ閉じた `or` の二枝になることを確かめる。

## 4. test-audit の作成時の関門

1. **守る振る舞い**: パイプの左辺が結果の篩に現れるとき、書き出しが左辺の値で結果の層を閉じること（Lean の `closeCallResult` と同じ形）。
2. **捕まえる退行**: パイプの左辺の登録を落とす、位置を 0 以外にする、左辺の局所の番号を誤る変更で失敗する。直す前の書き出しでは `unknown refinement argument slot` で失敗した。
3. **既存の試験が捕まえない理由**: 関門の試験の標本の corpus は、穴のある部分適用へのパイプだけを含み、直接の呼び出しへのパイプで左辺を参照する結果を含まない。`map-sample.bnt` は同じ呼び出しを含むが、関門は版の内にあることだけを確かめ、閉じた述語の形を確かめない。閉じた像の形（局所の番号）は回帰の試験が受け持つ。
5. **関門の変更（案 C）**: 試験の削除・ignore はしていない。許すのは名前を固定した一覧の、理由が依存する関数型だけの定義に限る。一覧の名前が版の内に戻ったら止めるので、一覧が古くなったまま残らない。
4. **差し込み口**: 要しない。実際の `pipeline::check_text` と書き出しの入口（`named::Export::push`）を使う。

## 5. 検査の記録

最終の状態（パイプの直し・回帰の試験・案 C の関門）での記録である。

| 検査 | コマンド | 結果 |
|---|---|---|
| build | `cargo build -p benitoite` | 終了0 |
| work | `scripts/check.sh --level work --base e171e24c4fd2176eef14955adeb8cad5db7a1093 --test desugar_export --test refinement_domains` | 終了0。外側の時間は約221秒（build を含む）。fmt・lint_default（clippy）・source_rules・skill_generated・spec_tally は成功。lib_default は2125件成功・33件 ignored。tests_related は `desugar_export` が71件成功・1件 ignored（`export_desugar_corpus`、check-formal の対象）、`refinement_domains` が79件成功 |

途中の記録: 案 C の前の work（同じ指定）は、`desugar_export` の `export_corpus_sample_with_refined_stdlib` だけが第6節の理由で失敗した（終了1）。その前の work では clippy の `wildcard_enum_match_arm` が `Surface::pipe` の `match` の `_` の腕を断ったので、let の連鎖に書き換えた。

`export_desugar_corpus`（全 corpus の書き出し）は check-formal の対象であり、走らせていない。

## 6. 依存する関数型による版の外と関門の扱い（案 C）

直した後の失敗は次のとおりだった。

```text
named definitions outside scope: [... "name": "main (fn:43)", "scope": {"outOfScope": {"elements": ["dependent function type"]}} ...]
```

`Map.remove(m: _, k: "c")` の部分適用は、R40.32 の後、結果が穴 m を参照するので依存する関数型を持つ（Lean でも `E_PartialCallDirectDep` が `.dependentFn` を与える）。書き出しの `check_expression_type` がこの節点の型を `ty_mode` で書き、`Ty::Fn` の `is_dependent()` で版の外とする（R10b B6x が決めた境界。`interval` の読者も `dependent function type` を除外の理由として扱う）。核の書き出しには `dependentLam`・`dependentFn` が無く、Lean の脱糖は依存するラムダ（`holeLam` の `.dependentLam`）を作るので、この経路だけを版の内へ入れることはしなかった。全 corpus の書き出しでも、`stdlib/l40-collections.bnt` の `main` が版の外（out of scope）の件数に一つ加わる。

取りまとめは案 C を採った（2026-11-20）。設計者の決定（区間の比較の除外。依存する関数の型の書き出しは R50 まで前倒ししない。改造の `plan.md` の 2026-11-20 の行）と同じ扱いである。検討した案は次のとおりだった。

| 案 | 内容 | 採否 |
|---|---|---|
| A | 交換の版に依存する関数型を加える（表層の `dependentFn`、部分適用の依存する形、核の `dependentLam`、`interval` の読者の除外の見直し） | R50 まで前倒ししない |
| B | 関門の標本の corpus の行を版の内に収まる形に直す | golden の入力を変え、名前付きの穴のパイプの例を失うので採らない |
| C | 関門で、理由が `dependent function type` だけの利用者の定義を、名前を固定した一覧で許す | 採る |

### 6.1 関門の変更

- `exchange::named_program_parts_allowing`（新規）は、版の外の定義を、一覧の名前（`" ("` の前の元の名前）で、`outOfScope` の理由がちょうど `["dependent function type"]` のものに限って許す。一覧の名前が版の外でなくなったら止める。`named_program_parts` は空の一覧でこれを呼ぶので、ほかの呼び出し元の要求は変わらない。
- `named::Export::push_allowing`（新規）がこれを使う。`push` は空の一覧で `push_allowing` を呼ぶ。
- `export_corpus_sample_with_refined_stdlib` は、標本ごとに一覧を持つ。一覧の外の定義が版の外なら従来どおり止める。
- 版の外の定義が参照する標準宣言は書き出されない。`l40-collections` の定義は `main` だけなので、この入力から標準宣言は出ない。そこで、標準の宣言の側の要求（`Benitoite.Map.map` の宣言の書き出し、宣言の一覧が空でないこと、篩を持つ標準の header があること）は、同じ呼び出しを版の内の形で書いた入力 `map-sample.bnt`（試験の中の `MAP_SAMPLE`）で確かめる。この入力は `Map.set(...) |> Map.remove(k: "c")`（第3節の直接の呼び出しへのパイプ）・`Map.map`・`Map.size`・`Map.keys`・`Map.values` を使い、全定義が版の内にあることも要求する。`Map.set`・`remove`・`size`・`keys`・`values` は組込みであり、`named_stdlib_declarations` の関数の一覧に入らないので、要求の名前は `Benitoite.Map.map` だけとした。
- 入力の件数の確認は 3 件から 4 件に改めた。

### 6.2 外した定義（R50 で依存する関数の型を書き出すときに戻す）

| 入力 | 定義 | 理由 | 版の外にする式 |
|---|---|---|---|
| `stdlib/l40-collections.bnt` | `main` | `dependent function type` | `Map.set(m: original, k: "b", value: 20) \|> Map.remove(m: _, k: "c")` の右辺の部分適用。R40.32 の `Map.remove` の結果の篩が穴 m を参照する |

R50 で依存する関数の型を書き出すときに、この一覧を空に戻し、`l40-collections` の標準宣言の要求（`Benitoite.Map.map`）をこの入力でも確かめる形に戻す。取りまとめが obligations.md に足す。

## 7. 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | `Surface::pipe` を加え、パイプの左辺の閉じ方を登録する。`prepare_refinement_call` が挿入された左辺を位置 0 に置く |
| `crates/benitoite/tests/desugar_export/exchange.rs`（案 C） | `named_program_parts_allowing` を加え、`named_program_parts` はこれを空の一覧で呼ぶ |
| `crates/benitoite/tests/desugar_export/named.rs` | `Export::push_allowing` を加え、`push` はこれを空の一覧で呼ぶ |
| `crates/benitoite/tests/desugar_export.rs` | 試験 `export_pipe_left_operand_closes_call_result`。`export_corpus_sample_with_refined_stdlib` に一覧と入力 `map-sample.bnt` を加えた |
| 本書 | 新規 |
