# R10b.17 値の関数の呼び出し・パイプ・メソッド・演算子の形 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `ece0e6fb0730552ffb20d8779f8ddca5f33573c5`
  （`m014/r10b.17` の出発点。R10b.16b の取り込み後）。
- 変えたファイル（`git diff ece0e6fb... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/calls.rs` | +8 −4 | `prepare` と `resolve_arguments` の関数型の比較で、篩を落とした形を **解いた後の** 呼ぶ値の型から作る。解く前の変数のままでは、篩を落とした形と変数の値が食い違い、関数値の呼び出しが E0401 になっていた。 |
| `src/typeck/generate.rs` | +94 −17 | パイプの適用（`apply`）に、左辺を値の引数として積む文脈・値の式の候補・`Arg` の型と義務の `from` をそろえる `R` の処理を足した。呼ぶ値が変数のときも値の署名から関数の形を引く `function_shape`・`value_function_shape` を足し、結果型が引数のスロットを参照するなら `apply_dependent` へ渡す。`apply_dependent` の比較の `found` も、値の署名から引いた形から作る。 |
| `src/typeck/solve.rs` | +8 −4 | 診断の表示で、`ArgSlot` を参照する型かどうかを **解いた後の型** で判定する。未確定の変数が後で `ArgSlot` を含む型になると、内部の番号が診断に出ていた（申し送り (c)）。 |
| `src/typeck/tests/refine_check.rs` | +308 −0 | 完了条件の 4 試験と、診断の表示の検査。 |

`crates/benitoite/src` の外は変えていない。署名・公開の型・新しいファイルは足していない。
反例の台本の `expected.tsv` も変えていない（`now` の列で `misses=0`。第 5 節）。

`src/typeck/solve.rs` は単位の「触るファイル」に無い。申し送り (c)「内部の関係の型を
診断の表示に出さない」を満たすには、表示を作る `solve::render_failure` を直す必要が
あった。第 8 節にずれとして書く。

## 2. 原因と直し方

### 2.1 値の関数の呼び出し（`E_Call`）とメソッドの値

`S/Rules.lean` の `E_Call` は、呼ぶ値を `HasTypeQ … f (.dependentFn t)` で型付けし、
その `t` の引数と結果をそのまま `ValsTel` に渡す。`t` の引数の篩は `Ty.LeQ av a` で
確かめ、結果型の `Bound` は `ValsTel` が束縛した値で具体化する（結果型を引数のスロットで
閉じる `outerValues?` は第7.2.5節）。ところが処理系は、呼ぶ値が局所の変数のとき、
`call.callee` の **解く前の変数** に `strip_function`・`erase_parameter_refinements` を
当てていた。変数は後に篩付きの関数型へ結ばれるので、篩を落とした形（引数 `Integer`・
結果 `Integer`）と変数の値（引数 `Integer{v | 0 < v}`・結果 `Integer{v | b}`）が食い違い、
`E_Call` の前に E0401 を出していた（`bind h <- pick` の後の `h(a: 0, b: 5)`）。

直しは、篩を落とす対象を解いた後の関数の形にすることである。

- `resolve_arguments` と `prepare` は `solver.zonk` した関数の形から `strip_function`・
  `erase_parameter_refinements` を作る。
- `apply_dependent`（パイプの適用の関数値）は、`function_shape` が値の署名から引いた
  関数の形から作る。解く前の変数のままでは、同じ食い違いが残る。

引数の篩は従来どおり引数ごとの義務が `R` で確かめ、結果型は `close_call_results` が
引数の値の項で閉じる（.16）。新しい作り方は足していない。

### 2.2 パイプの右辺が名前だけの形（`E_PipeApplyDirect`・`E_PipeApply`）

`S/Rules.lean` の `E_PipeApplyDirect` は左辺を一引数として `ValsTel` に渡し、
`E_PipeApply` は左辺を最初の引数の値として渡す。どちらも左辺は値の引数の位置である
（第7.2.3節の「pipe」の行）。ところが処理系の `apply` は `flow` だけで義務を作り、
引数の `Arg` の文脈・値の式の候補・スロットの `R` を作っていなかった。このため
`1 |> needPositive`（`needPositive(n: Integer{v | 0 < v})`）の義務は、左辺の値の項を
使わずに「任意の `v` で `0 < v`」を証明しようとして E0474 になっていた。

直しは、`calls::resolve_arguments` と同じく、全ての引数を書いた順に積んだ文脈の下で
`argument_flow` により義務を作り、引数が値の式なら同じ文脈の `Arg` の型と義務の `from`
を `R` にそろえることである。左辺は `Arg { call: 適用の式, index: 0 }` になる。
結果型が引数のスロットを参照するなら、値の署名から引いた関数の形で `apply_dependent` へ
渡し、閉じ方は `.16` の `close_call_results` を使う。

### 2.3 メソッドの呼び出し

`S/Rules.lean` の `CallHeadTy.methName` はメソッドの頭を直接の呼び出しとして型付け、
引数と結果は `E_CallDirect` の `ValsTel` が扱う。直接のメソッドの呼び出しはこの単位の
前から正しく決まっていた（`Take.take(value: 1, n: 3)` の受理、`n: 0` の E0474）。メソッドの
値を局所に受けて呼ぶ形は `E_Call` であり、2.1 の E0401 を直したことで決まるようになった。

### 2.4 演算子（`E_Binary`・`E_Neg`）

J-R10b-1b により、演算子の規則の一般化は .30 が写す。この単位では `Base` の制約と、
篩の無い結果を保つ。`x + 1` の結果は `Integer`、`x > 0` の結果は `Boolean` のままで、
`v` を含む篩を付けない（`operator_results_carry_no_refinement_yet` で固定する）。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::function_value_call_is_decided` | `test typeck::tests::refine_check::function_value_call_is_decided ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1882 filtered out; finished in 0.69s` |
| 2 | `typeck::tests::refine_check::pipe_inserts_left_at_position_zero` | `test typeck::tests::refine_check::pipe_inserts_left_at_position_zero ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1882 filtered out; finished in 0.55s` |
| 3 | `typeck::tests::refine_check::method_call_arguments_are_decided` | `test typeck::tests::refine_check::method_call_arguments_are_decided ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1882 filtered out; finished in 0.35s` |
| 4 | `typeck::tests::refine_check::operator_results_carry_no_refinement_yet` | `test typeck::tests::refine_check::operator_results_carry_no_refinement_yet ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1882 filtered out; finished in 0.21s` |

R10a の反例 `e08_x_plus_1`・`t02_add1`（受理）は、`operator_results_carry_no_refinement_yet`
の後半の行と、反例の台本 `now` の列（`misses=0`）で保っている。

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `E_Call` の `ValsTel`（`Tel.shiftV (as.length + 1) 0 t`）と `Ty.LeQ`、`S/CheckInfer.lean` の `.call` の腕の `exprAs` | 注釈の無い `bind h <- pick` の後の `return h(a: 0, b: 5)`（結果 `v = 5`）／同じ呼び出しを `Integer{v \| v = 5}` の注釈へ／注釈で関数型を書いた `bind h: function(a: Integer, b: Integer) -> Integer{v \| v = b}` の後の `h(a: 0, b: 5)`／`f(h: function(a: Integer{v \| 5 < v}) -> Integer) -> Integer` の `return h(a: 6)`／`bind h <- g`（`g(a: Integer{v \| 5 < v})`）の `h(a: 6)`／同じ形を注釈付きで受けた `h(a: 6)` | `h(a: 4)`（`5 < v` を満たさない、E0474）／`h(a: 5, b: 0)` を `Integer{v \| 0 < v}` へ（結果 `v = 0`、E0474）／`h(a: 0, b: 5)` を `Integer{v \| v = 4}` へ（結果 `v = 5`、E0474）／`bind y: Boolean <- h(a: 0, b: 5)`（E0401。表示は `found Integer`） |
| 2 | `E_PipeCallDirect` の `recordFields (as.length + 1) (0 :: positions)`、`E_PipeApplyDirect`・`E_PipeApply` の `ValsTel` | `1 \|> needPositive`／`1 \|> f(n: 2)`（`f(x: Integer{v \| 0 < v}, n: Integer)`。左辺は位置 0、位置 1 は篩なし）／`6 \|> g`（`g(a: Integer{v \| 5 < v})`）／`bind h <- inc` の後の `p \|> h`（`inc(x: Integer{v \| 0 < v}) -> Integer{v \| x <= v}`） | `0 \|> needPositive`（E0474）／`0 \|> f(n: 2)`（E0474）／`4 \|> g`（E0474） |
| 3 | `CallHeadTy.methName` と `E_CallDirect` の `ValsTel`、`outerValues?`、`E_Call` | `Take.take(value: 1, n: 3)` を `Integer{v \| v = 3}` へ／`bind h <- Take.take` の後の `h(value: 1, n: 3)` を `Integer{v \| v = 3}` へ | `Take.take(value: 1, n: 0)`（E0474）／`v = 3` の結果を `Integer{v \| v = 2}` へ（E0474）／メソッドの値の `h(value: 1, n: 0)`（E0474） |
| 4 | `E_Binary`・`E_Neg`（J-R10b-1b。.30 まで今の形） | `bind a <- x + 1`（結果は `Integer`）／`bind b <- x > 0`（結果は `Boolean`）／R10a の `e08_x_plus_1`・`t02_add1` | 無し（結果の形を固定する試験。受理・拒否は変えない） |

表 1 の拒否の行は、診断に `ArgSlot` と `#`（内部の `Bound` の番号）を含まないことも
確かめる。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**:
   - 値の関数の呼び出し（`E_Call`）で、宣言された関数型の引数の篩と結果の `Bound` を
     使い、結果を引数の値の項で閉じること（受理と、閉じた結果の拒否）。
   - パイプの左辺が位置 0 の値の引数になり（`E_PipeCallDirect`）、名前だけの右辺でも
     左辺の値の項で引数の篩を決めること（`E_PipeApplyDirect`・`E_PipeApply`）。
   - メソッドの直接の呼び出しと、メソッドの値の呼び出しで、引数と結果を同じ規則で
     決めること。
   - 演算子の結果が篩を持たないこと（J-R10b-1b。.30 で変わりうる）。
   - 診断に内部の `ArgSlot` の番号を出さないこと（申し送り (c)）。
2. **失敗する現実的な退行**: 篩を落とす対象を解く前の変数のままにする（値の関数の
   呼び出しが E0401 に戻る）、パイプの適用で `Arg` と値の項を作らない（`1 |>
   needPositive` が E0474 に戻る）、左辺を位置 0 でなく後ろへ挿入する（`1 |> f(n: 2)`
   が型の誤りになる）、メソッドの値の呼び出しの結果を閉じない（E0474 に戻る）、
   演算子の結果に篩を付ける（受理が Lean より広がる）、`ArgSlot` の表示の判定を
   解く前の型で行う（`found Integer{v | v = #22.1}` が出る）。
3. **既存のテストがその失敗を捕まえない理由**: `.16` の六経路の試験
   （`dependent_result_closes_on_every_call_route`）は関数型の **引数** を持つパイプの
   適用を確かめるが、名前だけの右辺（左辺の値の項で引数の篩を決める形）は確かめて
   いない。`.15` の `named_reordered_literal_call_is_decided` は直接の名前付き呼び出しの
   引数のスロットを確かめるが、局所に受けた関数値の呼び出しは確かめていない。
   `.14` の `named_argument_slots_keep_nested_function_depth` は引数のスロットの深さを
   確かめるが、関数値の呼び出しの結果の閉じ方は確かめていない。演算子の結果の形を
   固定する試験は無い。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の
   `generate::function_shape`・`value_function_shape` と、`apply_dependent` の引数の
   削除だけで、公開の範囲を広げていない。試験は `check_files` と既存の補助
   （`binds`・`function_block`・`outcome_with_reason`・`ty_terms`）だけを使う。

**直す前の版での失敗**: 基準のソース（`git archive HEAD`）に同じ試験ファイルを置いて
実行した。`function_value_call_is_decided`・`pipe_inserts_left_at_position_zero`・
`method_call_arguments_are_decided` は **FAILED**（受理の行が E0401・E0474）、
`operator_results_carry_no_refinement_yet` は ok（今の形を固定する試験であり、前後で
通る）。失敗の理由は、それぞれ解く前の変数の比較・左辺の値の項の欠落・メソッドの値の
`E_Call` である。

## 5. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.10s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.98s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 2.01s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1851 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 92.78s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.99s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.27s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.53s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| 反例の台本（読むだけ） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

lib の試験は基準の 1847 件から 1851 件になった（完了条件の 4 件）。`refine_check` は
69 件から 73 件になった。ゴールデンの `.diag.json` は書き換えていない。`desugar_export`
と `coverage_export` は、この単位の変更が書き出しへ `R` や閉じた型を出さないまま
基準と同じ件数で通った。

## 6. 申し送り (a)〜(c) の確かめ

### (a) 引数の数・入れ子の深さで前提が育たないこと

入力は `<tmp>/r10b17/` に置いた。`wideN.bnt` は `a0..aN-2: Integer` と
`n: Integer{v | 0 < v}` の N 引数の関数 `f(...) -> Integer{v | n <= v}` を
`bind h <- f` で受けた **関数値** の 20/40 引数の名前付き呼び出しで、結果を
`Integer{v | 0 < v}` の注釈へ流す。`nestN.bnt` は `pos(n: Integer) -> Integer{v | 0 < v}`
を `bind h <- pos` で受けた関数値の呼び出しを N 段入れ子にし、正値の引数へ流す。
比較は基準のコミット `ece0e6fb...` を `git archive` で写してビルドした版と、この版で
ある（どちらも debug ビルドの `check`、macOS の `/usr/bin/time -l` と `-p`、5 回の範囲、
メモリは maximum resident set size）。

| 入力 | 基準の版 | この版 |
|---|---|---|
| `wide20.bnt`（20 引数） | 0.06 秒・33.8〜34.3 MB・**終了状態 2**（E0401） | 0.06 秒・33.7〜33.8 MB・終了状態 0（受理） |
| `wide40.bnt`（40 引数） | 0.07 秒・34.4〜34.7 MB・終了状態 2（E0401） | 0.07 秒・34.1〜34.6 MB・終了状態 0 |
| `nest50.bnt`（50 段） | 0.07 秒・34.5〜34.8 MB・終了状態 0 | 0.07 秒・34.3〜34.6 MB・終了状態 0 |
| `nest100.bnt`（100 段） | 0.08 秒・35.1〜35.4 MB・終了状態 0 | 0.08 秒・35.0〜35.4 MB・終了状態 0 |

- 引数を 20 から 40、入れ子を 50 から 100 へ倍にしても、時間は 0.01 秒以内、
  メモリは 0.3 MB 以内の差である。E0475 は 4 件とも出ない。基準の版の `wide20`・
  `wide40` は、この単位が直した E0401 で止まる（受理の比較にはならない）。
- 関数値の呼び出しの結果の義務は、記録する文脈を全引数のままにし、判定には
  参照される `ArgSlot` の閉包だけを渡す（.16b の `Body::relevant_out_context`）。
  20 引数でも前提は参照されるスロットの分だけである。

### (b) 誤りの回復の途中の型を変えないこと

回復の途中の形 8 件（呼ぶ値が数値、引数の型が違う、引数の数が足りない、未知の名前、
文字列を篩付きの引数へ、関数型の引数へ文字列、数値をパイプの右辺に、引数の不足）を
基準の版とこの版で比べた。終了状態と最初の診断の符号は 8 件とも同じである
（`E0403`・`E0401`・`E0453`・`E0301`・`E0401`・`E0401`・`E0403`・`E0453`）。反例の
台本も `misses=0` で、基準に無い E0401 は出ていない。

### (c) 診断に内部の関係の型を出さないこと

`bind y: Boolean <- h(a: 0, b: 5)`（`h` は `pick` の値）の E0401 は、直す前
`found Integer{v | v = #22.1}`（`ArgSlot` の番号）を出していた。表示の判定を解いた後の
型で行うようにして、いまは `found Integer` を出す。拒否の 3 行の診断にも `ArgSlot` と
`#` は無い（試験で確かめる）。閉じた結果の型は、利用者が読める芯の型（`Integer`）として
出る。

## 7. 共通の指示の 9 の grep

```text
$ git diff ece0e6fb0730552ffb20d8779f8ddca5f33573c5 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。新しい本番のコードは `u32::try_from`・
`get`・`if let` を使っている。

## 8. 計画からのずれと申し送り

| ずれ | 内容と理由 |
|---|---|
| `src/typeck/solve.rs` を触った | 単位の「触るファイル」に無い。申し送り (c) の診断の表示（`ArgSlot` を解いた後の型で判定する）に必要だった。表示だけの変更で、受理・拒否は変えない。取りまとめの判断を仰ぐ。 |
| `apply` に `function_shape`・`value_function_shape` を足し、`apply_dependent` の `callee` の引数を消した | 非公開の補助である。呼ぶ値が変数のときも値の署名から関数の形を引くため。`apply_dependent` は値の署名の形だけを使うので、未使用の引数を残さない。 |
| `prepare`・`resolve_arguments`・`apply_dependent` の `found` を解いた後の形から作る | 関数値の呼び出しの E0401 の原因である。公開の署名は変えていない。 |
| 演算子を変えない | J-R10b-1b により .30 が写す。`E_Binary`・`E_Neg` の結果に篩を付けないことを試験で固定した。 |

申し送り:

1. `id[T](x: T) -> T` の型引数を関数型へ推論して関数値を得る形は、`.16` の申し送り 2 の
   とおり E0474 のままである（型引数の推論が `R` より先）。この単位では変えていない。
2. 戻り値が依存する関数型のラムダ・呼び出し（`return lambda(a: Integer, b: Integer) ->
   Integer{v | v = b} …`）は、基準の版もこの版も
   `IllSorted(UnboundVar(Local(...)))` の処理系の不具合で止まる。この単位の変更で
   新しく出たものではない（両版で同じ）。.16 の閉じ方とラムダの結果型の担当へ送る。
3. パイプの適用の `apply` は、呼ぶ値が変数のとき値の署名から関数の形を引く。値の署名が
   未確定のまま残る形（型引数の推論に依存する形）は `apply_dependent` へ渡らず、
   従来の `apply` の型付けになる。受理を広げる側ではない（結果のスロットを閉じない）。
4. 反例の台本の `expected.tsv` は変えていない。`now` の列で `misses=0` である。
5. 診断の表示で、閉じた型の `Local` を局所の名前にする改善（.16 の申し送り 4）は
   していない。この単位の診断は芯の型（`Integer`）を出すので、内部の番号は出ない。

## 9. 取りまとめの確かめ（2026-11-15）

- 第8節のずれを読んだ。どれも受け入れる。
  - `src/typeck/solve.rs` は単位の触るファイルの外である。診断の表示だけの変更で受理・拒否を変えないので、この単位の範囲に含める。
  - 申し送り 2（戻り値が依存する関数型のラムダの終了状態 3）は、取り込み前の版にもあった。取りまとめの申し送りに書いて .18 の依頼に付けた。
- 受理を広げる変更なので、取りまとめが取り込み前（`ece0e6fb0`、R10b.16b の取り込み）とこの単位の debug の実行ファイルで、探りの入力 14 本を走らせて比べた。
  - 受理へ移った形（取り込み前は E0401 か E0474）は二つである。
    - `bind h <- pick` の後の `h(a: 0, b: 5)` を篩付きの引数へ渡す形。
    - `1 |> needPositive`。
  - E0474 の形。
    - `h(a: 5, b: 0)` を篩付きの引数へ渡す形。取り込み前は E0401 だった。
    - `bind h <- g`（`g(a: Integer{v | 5 < v})`）の後の `h(a: 4)`。取り込み前は E0401 だった。
    - その別名を経た `k(a: 4)`。取り込み前は E0401 だった。
    - 名前を並べ替えて偽になる `h(b: 0, a: 5)`。取り込み前は E0401 だった。
    - `0 |> needPositive`。
    - `bind x <- 0` の後の `x |> needPositive`。
  - 逆変の形（篩の強い関数 `g` を、篩の無い引数の関数型 `function(a: Integer) -> Integer` の注釈や引数へ渡す形）は、取り込み前もこの版も E0474 で断る。
  - 篩の無い関数を、結果に篩を求める関数型へ渡す形も E0474 で断る。
  - 篩の無い関数 `plain` を篩付きの引数の関数型へ渡す形（共変の正しい形）は、両版とも受理する。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work: `scripts/check.sh --level work --base ece0e6fb0730552ffb20d8779f8ddca5f33573c5 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、約 290 秒。lib 1,851 件（ignored 32）。
