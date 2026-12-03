# R10b.07a 入れ子の関数型を越える番号の移し — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.07a`、基準 B_WORK は
`0578c0c3243f24d7717687461ac0978f219597e7`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに
使った。

## 1. 読んだもの

- `r10b/units.md` の冒頭と R10b.07a の節、`r10b/detail.md` 第2.1節・第4.0節、
  `r10b/signatures.md` 第1.1節（ファイルとモジュールの宣言）。
- `reviews/RV-R10b.A.md` の所見1・2・4 と「処置」、`r10b/r10b.02/results.md` 第10節の 1・2。
- `src/typeck/calls.rs` の `bind_parameter`・`bind_result`・`bind_ity_values`、
  `src/types/mod.rs` の `Ty::bind_values`・`bind_values_raw`・`shift_values`、
  `src/types/refine.rs` の `ValueEnv`・`ValueEnv::lifted`・`Term::bind`・`Pred::bind`、
  `src/typeck/refine_ctx.rs`、`src/typeck/generate.rs` の `check_function`・`lambda`・
  `flow_with_reason_value`、`src/typeck/context.rs` の `finish_refine_obligations`、
  `src/typeck/refine_check.rs` の `check_outcome`・`failure_verdict`。
- Lean の `formal/Benitoite/Release/Refinement/Types.lean` の `Ty`、
  `Context.lean` の `Ty.rawBind`・`Ty.bind`・`SubstEnv.up`・`upValues`、
  `Typing.lean` の `bindParams`、`Tel.rawBind` の `.param` と `.done`。
- `src/typeck/tests/refinement.rs` の `dependent_argument_expected_type_uses_arg_slots`・
  `dependent_function_argument_does_not_capture_outer_value`、
  `src/typeck/tests/refine_check.rs` の既存の試験と補助、
  `r10b/sweep/run.sh`・`expected.tsv`・`README.md`。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff 0578c0c3243f24d7717687461ac0978f219597e7 --numstat -- crates/benitoite/src` と
`run.sh` の出力:

```text
46	28	crates/benitoite/src/typeck/calls.rs
34	7	crates/benitoite/src/typeck/refine_ctx.rs
192	2	crates/benitoite/src/typeck/tests/refine_check.rs
8	7	crates/benitoite/src/typeck/tests/refinement.rs
20	3	docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh
```

| ファイル | 変えたこと |
|---|---|
| `src/typeck/calls.rs` | `bind_ity_values` を `Ty::bind_values` と同じ形にした。入れ子の `ITy::Fn` の引数 i は環境を i 回（前の引数を越えるごとに）持ち上げ、結果と効果は引数の数だけ持ち上げる。篩の述語は束縛を一つ越えるので一回持ち上げる。`bind_parameter`・`bind_result` の像を `Tel` の数え方に合わせ、`Bound(0)` を直前（結果型では最後）の引数の `ArgSlot` へ写す形に直した。 |
| `src/typeck/refine_ctx.rs` | 本体の局所への移し `bind_values` が入れ子の `ITy::Fn` を同じ持ち上げで辿るようにした。モジュールと関数の文書コメントを「入れ子の関数型は辿らない」から「`Ty.bind`・`Tel.rawBind` と同じく辿る」に直した。 |
| `src/typeck/tests/refine_check.rs` | 完了条件の三つの試験と、その補助（`var`・`integer_ity`・`call_argument_outcome`・`result_of`・`function_param_pred`）を足した。 |
| `src/typeck/tests/refinement.rs` | `dependent_function_argument_does_not_capture_outer_value` の期待を `Local(n)` に改め、診断を E0474 に改めた（理由は第4.4節）。 |
| `r10b/sweep/run.sh` | 三つ目の引数 `first|anywhere` を足した。`anywhere` は `now_diagnostic`・`final_diagnostic` の符号が出力のどこかに含まれることを照合する。既定は今のとおり先頭の誤りの符号との一致。期待の列は変えていない。 |

署名（引数・戻り値・欄・構成子）は変えていない。`bind_parameter_for_test`・
`bind_result_for_test` は試験の補助で、振る舞いだけを上記に合わせた。

## 3. 実装した形

- `bind_parameter(call, index, param)` の像は `[ArgSlot(index−1), …, ArgSlot(0)]`。
  引数 `index` の型は `index` 個の値の束縛の下にあり、`Bound(0)` が直前の引数を指す
  （Lean の `Tel`）。像の範囲の外の番号は `shift_rest = 1` で移す（元の扱いを保つ）。
- `bind_result(call, arity, ret)` の像は `[ArgSlot(arity−1), …, ArgSlot(0)]`。
  結果型は `arity` 個の束縛の下にあり、`Bound(0)` が最後の引数を指す。
- `bind_ity_values` の `ITy::Refined` は `pred.bind(&env.lifted())`、`ITy::Fn` は
  引数ごとに `bind_ity_values(param, &current)` の後に `current = current.lifted()` とし、
  結果と効果は引数の数だけ持ち上げた `current` で写す。これは Lean の
  `Ty.rawBind` の `.refined`（`upValues`）と `Tel.rawBind` の `.param`（`θ.up`）に当たる。
- 像を `Bound(0)` から始める旧の形のまま `Refined` を持ち上げると、篩の中の
  `Bound(1)`（直前の引数）が `Bound(1)` のまま残り、既存の
  `dependent_argument_expected_type_uses_arg_slots`（`Bound(1)` → `ArgSlot`）が通らない。
  Lean の `termBind` の像に合わせて像の側も直した。これは単位の手順 (1) が名指しして
  いないが、同じ数え方にそろえるために必要だった（第8節の 1）。
- `refine_ctx::bind_values` も同じ形にした。`env_for` の像は既に `[Local(index−1), …,
  Local(0)]` で、Lean の数え方と一致していた。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力をそのまま写す。

### 4.1 `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot
test typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 0.15s
```

表の行（行ごとに Lean の定義名を書く）:

| 行 | 呼び出し | 期待される `f` の型の `b` の篩 | 今の診断 | .13 の後の診断 | Lean の定義名 |
|---|---|---|---|---|---|
| 受理 | `g(n: m, f: lambda(a, b) …)`（`m: Integer{v \| 100 < v}`） | `Lt(Bound(1), Bound(0))`（`a` を指す） | `n` の引数の義務は `Accepted`。`f` の引数は E0473 | `f` の引数は受理（`b` は `Integer` で `Integer{v \| a < v}` より広い） | `Tel.rawBind` の `.param`・`Ty.rawBind` の `.refined`・`bindParams` |
| 拒否 | `g(n: m, f: lambda(a: Integer, b: Integer{v \| 100 < v}) …)` | `Lt(Bound(1), Bound(0))`（`a` を指す） | E0473（E0474・E0401 は出ない） | `f` の引数は E0474（`a < v` から `100 < v` は導けない） | 同上 |

単位の例の「`b` の述語が `a` を指し、`n` のスロットを指さないこと」は、`b` の篩が
`Lt(Bound(1), Bound(0))` であること（`ArgSlot` を含まないこと）で確かめた。受理の行の
「受理」は、`n` の引数の義務が今も `Accepted` になることと、`f` の引数が .13 の後に
受理される形であることを指す。関数型の流れの分解が .13 まで判定へつながっていないため、
実行ファイルの全体として受理になる行はこの単位の時点では置けない（第8節の 2）。

### 4.2 `typeck::tests::refine_check::nested_function_result_is_not_mapped_to_last_slot`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::nested_function_result_is_not_mapped_to_last_slot
test typeck::tests::refine_check::nested_function_result_is_not_mapped_to_last_slot ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 0.00s
```

結果型 `function(a: Integer, b: Integer{v | a < v}) -> Integer{v | n < v}` を
`bind_result(call, 1, …)` へ渡す表:

| 行 | 見る位置 | 期待 | Lean の定義名 |
|---|---|---|---|
| 入れ子の引数 | `b` の型の篩 | `Lt(Bound(1), Bound(0))`（`a` を指し、最後の引数のスロットでない） | `Tel.rawBind` の `.param`・`Ty.rawBind` の `.refined` |
| 結果の外の値 | 入れ子の関数型の結果型の篩 | `Lt(ArgSlot(call, 0), Bound(0))`（`n` を最後の引数のスロットへ写す） | `Tel.rawBind` の `.done`・`Ty.rawBind` の `.refined` |

### 4.3 `typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter
test typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 0.07s
```

行: `b: Integer{v | a < v and n < v}`（宣言では `a` が `Bound(1)`、`n` が `Bound(2)`）。
期待は `And(Lt(Bound(1), Bound(0)), Lt(ArgSlot(call, 0), Bound(0)))`。`a` は自身の
関数型の引数のまま、`n` は外の呼び出しの引数のスロットへ写る
（Lean の `Tel.rawBind` の `.param` と `Ty.rawBind` の `.refined`）。関数型の流れは
今も E0473 で断る（.13 で分解がつながる）。

### 4.4 `typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value
test typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 0.07s
```

旧と新の期待（`h(n: Integer, f: function(x: Integer{v | v < n}) -> Unit)` の本体の
`f(5)` の義務の行き先 `Integer{v | …}`）:

| | 行き先の述語 | 診断 | 根拠 |
|---|---|---|---|
| 旧 | `Lt(Bound(0), Bound(1))`（`n` が宣言の番号のまま） | E0473 | 番号が本体の局所へ移っておらず、問い合わせが未接続として扱われていた |
| 新 | `Lt(Bound(0), Local(n))` | E0474 | Lean の `bindParams` と `FunDecl.tel` は入れ子の関数型の中の外の引数も本体の局所へ移す。`n` は任意の整数なので `5 < n` は証明できず、Lean もこの呼び出しを断る |

E0473 → E0474 は受理を広げる変更ではなく、番号が正しくなって問い合わせが実際に走る
ようになった結果である。`r10b/sweep/expected.tsv` の「今の期待」は、この形に当たる
件が無く、`now` の列で外れ 0 のままである（第4.5節）。

### 4.5 反例の台本の `now` の列

```text
$ bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
column=now
misses=0
```

足した `anywhere` の口も同じ版で確かめた（期待は変えていない。既定は `first`）:

```text
$ bash docs/…/r10b/sweep/run.sh target/debug/benitoite now anywhere
column=now
match=anywhere
misses=0
```

`anywhere` が先頭以外の符号を拾うことは、台本の写しで `cases/a08_ref_set.bnt` の
`now_diagnostic` を `E0474`（出力の 2 番目の符号）に変えて確かめた。`first` は
`MISS`（`misses=1`）、`anywhere` は `ok`（`misses=0`）になった。写しはリポジトリの
外に置き、消した。

### 4.6 退行テストが直す前のコードで失敗すること

- `bind_ity_values` の持ち上げ（`Refined` の `lifted()` と `Fn` の `current`）を
  一時的に外すと、4.1 と 4.2 は
  `left: Lt(Var(Bound(1)), Var(ArgSlot { call: NodeId(34), index: 0 }))` で失敗した。
- `refine_ctx::bind_values` の `ITy::Fn` の中の写しを一時的に止めると、4.4 は
  `Local(n)` を期待する行で失敗した。
- `bind_parameter`・`bind_result` の像を `Bound(0)` から始める旧の形へ戻すと、4.2・4.3 と
  既存の `dependent_argument_expected_type_uses_arg_slots` が失敗した（4.1 は像の位置を
  固定していないので通った）。
- どれも直後に元へ戻し、直した版で通ることを確かめた（`cargo test` の再実行）。

## 5. 途中の検査

units.md R10b.07a の「途中の検査」:

```text
$ cargo test -p benitoite --lib typeck::tests::refine_check
running 14 tests
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 1800 filtered out; finished in 0.19s

$ cargo test -p benitoite --lib typeck::tests::refinement
running 99 tests
test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 1715 filtered out; finished in 4.59s
```

`refine_check` は基準の 11 件と足した 3 件、`refinement` は基準の 99 件のままである。
依頼の範囲外だが、`bind_param_locals` が全ての関数の本体へ作用するため、
`cargo test -p benitoite --lib typeck::` も一度走らせた:

```text
$ cargo test -p benitoite --lib typeck::
test result: ok. 364 passed; 0 failed; 1 ignored; 0 measured; 1449 filtered out; finished in 139.84s
```

## 6. test-audit の作成時の関門の四つの問い

SKILL.md の文のままの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `nested_function_parameter_is_not_mapped_to_outer_slot` は、呼び出しの引数の型を
     期待の型へ写すときに、入れ子の関数型の中の参照が外の呼び出しの引数のスロットへ
     写らないことを守る。受理の行では `n` の引数の義務が `Accepted` になることと、
     `b` の篩が `a` を指すことを見る。拒否の行では、`a < v` を満たさない実引数が
     今は E0473、.13 の後は E0474 で断られることを見る。
   - `nested_function_result_is_not_mapped_to_last_slot` は、結果型が関数型のときの
     `bind_result` が、入れ子の関数型自身の引数を最後の引数のスロットへ写さず、外の
     引数だけを `ArgSlot` へ写す契約を守る。
   - `nested_function_refers_to_outer_value_and_own_parameter` は、外の値と自身の引数の
     両方を参照する入れ子の関数型で、二つの参照が別の項へ写ることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - `bind_ity_values` の `Refined` の持ち上げを落とす、`Fn` の引数・結果・効果の
     持ち上げを落とす、像を `Bound(0)` から始める旧の形へ戻す、のいずれか。4.6 の
     とおり、持ち上げを外すと 4.1・4.2 が失敗し、像を戻すと 4.2・4.3 と
     `dependent_argument_expected_type_uses_arg_slots` が失敗する。
   - `refine_ctx::bind_values` が入れ子の `Fn` を辿らない、または引数・結果の
     持ち上げを落とす。4.6 のとおり、辿るのを止めると 4.4 が失敗する。
   - `bind_result` の像の向きを逆にする、`arity` を引数の数でなく位置で数える、など。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険があるときに
   限る。**
   - 既存の `dependent_argument_expected_type_uses_arg_slots` は、`Refined` の直下の
     `Bound(1)` が `ArgSlot` になることだけを見ており、入れ子の `Fn` の中の参照や
     結果型の入れ子を見ない。
   - 既存の `dependent_function_argument_does_not_capture_outer_value` は、入れ子の
     関数型の中の外の値が `Bound(1)` のままであることを期待していた（本体の局所への
     移しが入れ子を辿らない実装に合わせていた）。この単位で期待を `Local(n)` に改めた。
   - 入れ子の関数型の引数どうしの参照、結果型が関数型の場合、外の値と自身の引数の
     両方の参照は、`bind_parameter`・`bind_result` の持ち主の境界でしか観察できない。
     そのため `typeck::tests::refine_check` に三つ置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   - 要しない。試験は既存の `check_files` と、既にあった試験用の
     `bind_result_for_test` だけを使う。本番に試験のためのフラグ・引数・公開を
     足していない。`call_argument_outcome` などの補助は試験のモジュールの中だけにある。

## 7. 共通の指示の 9 の grep

`git diff 0578c0c3243f24d7717687461ac0978f219597e7 -- crates/benitoite/src` に対する
`grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の出力:

```text
（該当なし）
```

`u32::try_from(...).unwrap_or(u32::MAX)` と `u32::try_from(index).unwrap_or(u32::MAX)` は
`Option::unwrap_or` であり、lint の対象の `unwrap()` ではない。`as` の数値の変換と
`equal(` も足していない。試験のモジュールの中の `unwrap_or_else` も同じである。

## 8. 計画からのずれと申し送り

1. **像の側も直した。** 単位の手順 (1) は `bind_ity_values` の持ち上げを求めるが、
   像を `Bound(0)` から始める旧の形のままでは、`Refined` を持ち上げたときに
   `Bound(1)` が `ArgSlot` へ写らず、既存の
   `dependent_argument_expected_type_uses_arg_slots` が通らない。Lean の `termBind` と
   `Ty.bind_values` の数え方に合わせて、`bind_parameter`・`bind_result` の像を
   `[ArgSlot(index−1), …, ArgSlot(0)]` に直した。署名は変えていない。
2. **受理の行の意味。** 関数型の引数の流れは .13 まで分解へつながらないため、
   単位の例そのものは今も E0473 で断られる。試験の受理の行は、`n` の引数の義務が
   今も `Accepted` になることと、`f` の引数が .13 の後に受理される形（実引数の `b` を
   注釈しない形）を置いた。拒否の行は、.13 の後に E0474 になる形（`b: Integer{v | 100 < v}`）
   を今は E0473 で断ることを確かめる。実行ファイル全体が受理になる行は、この単位の
   時点では置けない。
3. **既存の試験の診断を E0473 から E0474 へ変えた。**
   `dependent_function_argument_does_not_capture_outer_value` は、番号が `Local(n)` に
   なって問い合わせが実際に走るため、`5 < n` が証明できず Lean と同じく拒否になる。
   期待の述語を `Local(n)` に改め、診断を E0474 に改めた。受理を広げる変更ではない。
4. **反例の台本の期待は変えていない。** 受理・拒否・符号の変わる件が無く、`now` の列は
   `misses=0` のままである。`anywhere` の口は既定の照合を変えない。
5. **`shift_rest = 1` は元の扱いを保った。** 像の範囲の外の番号（宣言した関数の引数より
   外の値）は、`Bound(j − 像の長さ + 1)` へ移す。閉じた署名では現れないが、番号を
   落とさずに移す扱いを変えていない。
6. **申し送り（.13）。** 関数型の流れの分解をつなぐと、4.1 の受理の行は受理へ、
   拒否の行は E0474 へ移る見込みである。`nested_function_result_is_not_mapped_to_last_slot`
   の形（結果型が関数型で、その内側が外の値を参照する形）は、`ret_needs_arg_slots` が
   真になるときだけ期待の結果型が制約に載ることに注意する。
7. **申し送り（.14）。** 4.4 の形は E0474 で止まるので、RV-R10b.A の所見2 が懸念した
   「`OpenContext`・`UnboundVar` を `QueryFailed` へ戻すと終了状態 3 になる」形ではなく
   なった。ただし `.14` の指示（未接続の二つの失敗を `QueryFailed` へ戻す）はそのまま
   従う。
8. **時間。** 見込みは 45〜75 分だった。外側の時間は測っていない。見込みの上端の 2 倍には
   当たっていない。

## 9. 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.30s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.47s

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

作業の途中で `cargo fmt --all` を一度実行し、その後の編集（clippy の
`needless_lifetimes` の指摘の修正）の後に `--check` で差分なしを確かめた。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。1（像の数え方を `Ty::bind_values` に合わせた）は差分で確かめ、受け入れる（篩の束縛と関数型の引数を越えるたびに持ち上げ、自己の `Bound(0)` は持ち上げた環境が残す）。3（既存の試験の期待を E0474 へ）は Lean と同じ拒否なので受け入れる。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 0578c0c3243f24d7717687461ac0978f219597e7 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 369 秒（ビルドと台本を含む）、lib 1,782 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
