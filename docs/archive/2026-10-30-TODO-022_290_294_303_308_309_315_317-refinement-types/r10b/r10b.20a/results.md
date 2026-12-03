# R10b.20a 群 C のレビューの処置 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `ee9f566f261cecba1333d8798b376a2405ba4df9`
  （`san_benito`。R10b.21 の取り込み後）。
- 変えたファイル（`git diff ee9f566f... --stat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/context.rs` | +792 −159 | 合流の展開を変数引き・内側からの一巡に変え、直接の流れを出どころの span で見分け、結果型の逆変・不変の位置のスロットを断り、文脈に無い局所を読む層を除く/断る。`close_type_in` を解いた後の型で辿る。 |
| `src/typeck/calls.rs` | +295 −35 | `ret_needs_arg_slots` に結果型の関数型の引数を含め、`HoleTelescope` の写しを写せない形（固定の引数・後の穴を読む穴の型、穴を読む固定式の型、写せない結果型）では諦める。 |
| `src/typeck/solve.rs` | +52 −28 | 合流の表を変数から引き、後戻りごとに全合流を回さない `decide_joins`。E0401 の表示に、スロットを参照する篩を出さない注記を足す。 |
| `src/typeck/generate.rs` | +43 −1 | `push_join` が合流の表を保つ。match の合流の文脈を腕の前の文脈にする。 |
| `src/diag/codes.rs` | +16 −1 | E0401 の注記 `hidden_refinement`・`contravariant_slot`・`inner_slot` と、部分適用の専用の誤り E0476。 |
| `src/typeck/tests/refine_check.rs` | +749 −10 | 完了条件の 5 試験、所見 7・10 の 2 試験、処置の確認の 4 試験。 |
| `src/typeck/refine_ctx.rs` | +17 −144 | 入れ子の層も値の項で置き換え、置き換えられない層を除く（`close_layers` を内側へ広げ、`drop_slot_layers` を消した）。 |
| `crates/benitoite/skill/references/diagnostics.md` | +27 | `gen_skill` の作り直し（E0474 の注記と E0476）。 |

`refine_ctx.rs` は変えていない。所見 3 の判定を `close_call_result` の呼び出し側（`context::close_call_results`）に置いたためである。`crates/benitoite/src` の外は、同梱の Skill の生成物（`crates/benitoite/skill/references/diagnostics.md`）だけを `cargo run -p benitoite --example gen_skill` で作り直した。公開の型・署名・関数の追加は無い（`Body` の非公開の欄と、非公開の補助の型・関数だけを足した）。

## 2. 所見ごとの直し方

### 2.1 所見 1・2: 部分適用の穴（`calls.rs`）

- `HoleTelescope::ty_mappable` を足し、穴の型・結果型の全ての層を穴の列へ写せるかを先に確かめる。写せない層が一つでもあれば `partial_telescope` は `None` を返し、写しを諦める（.17 までの扱い）。層を除いて受理を広げない。
- 固定した引数の宣言の型が穴を読むなら（`lt(a: _, b: 1)` の `b` の型 `Integer{v | a < v}` など）、その固定式は穴を束縛しない文脈では型付けられない。写しを諦め、利用者向けの E0474 にする。処理系の不具合（`IllSorted(UnboundVar(ArgSlot))`）にしない。
- 固定の引数が値の式で、その値で穴の型の篩を満たせる形（`take(n: _, m: 11)`）は従来どおり写す。穴の型の篩が固定の引数を読む形（`lt(b: _, a: 5)`）や後の穴を読む形（`lt(b: _, a: _)`）は、層を除かずに断る。Lean の `inferPartialFuel` は穴の型を宣言の依存列に照らし、固定の式を束縛した文脈で `ValsTel` を検査する。固定式の値の項で置き換える写しは、Lean と照らせないので入れていない（第 7 節）。

### 2.2 所見 3・8: 結果型の逆変・不変の位置（`context.rs`）

- `slot_reads_at` を足し、結果型のスロットを読む位置を、関数型の引数（逆変）・`Reference` などの不変の型引数・効果の失敗型（不変として扱う）と、共変の位置（結果型の頂上・関数の結果・`List`/`Lazy` の要素・`Map` の値・data の推論した変性）に分ける。
- 逆変・不変の位置でその呼び出しのスロットを読む結果型は、閉じる前に E0474 で断り、その呼び出しのスロットを読む義務は判定しない（既に断りを出している）。型は閉じて自由なスロットを残さない。
- 共変の位置の層は従来どおり `close_call_result` が除く（受理を狭める側）。`ret_needs_arg_slots` が結果型の関数型の引数を見るようにしたので、`mk(n: 5)` の結果 `function(x: Integer{v | n < v}) -> Unit` も閉じる対象になる。
- 所見 8: E0401 の `expected` と `found` が同じ形で表示され、内側の篩だけが違うとき、注記 `the refinement of this value depends on a call argument and is not shown` を足す。内部の番号は出さない（`q01.bnt`・`q08.bnt` の `return r`）。

### 2.3 所見 4・5: 直接の流れと閉じた型（`context.rs`・`calls.rs`）

- `Closing` に呼び出しの式の span を足し、直接の流れ（束縛の注釈・`return`・`resume`・定数・本体の末尾・ラムダの戻り）を、型の一致ではなく出どころの式のノード（呼び出し自身の span）で見分ける。呼び出しの結果を局所に束縛してから `return r` する形は、局所の型が閉じる前の型と一致しても直接の流れにしない。
- 値の項か流す型が、呼び出しの全引数の文脈に無い局所を読むときは、元の文脈と閉じた型を使う。
- `close_type_in` を解いた後の型で辿るようにした。型変数のままでは、その先の呼び出しの結果型を入れ子に持つことが分からず、`Option.Some(pick(a: x, b: m))` の結果が閉じなかった（所見 5）。

### 2.4 所見 6: 合流の時間（`context.rs`・`solve.rs`・`generate.rs`）

- `Body` に `join_index`（合流の変数 → `joins` の位置）と `join_cursor` を足し、`join_anchor` を表引きにした。
- `expand_join_obligations` は、合流の変数を出どころとし、行き先が合流の変数でない義務だけを展開する。腕から合流の変数への内部の流れを展開すると、else if の連鎖で入れ子の腕の数だけ義務が増え、二乗の義務とメモリになっていた（.20 の版で 800 段が 6.0 秒・320 MB）。入れ子の合流の展開は合流の変数ごとに一度だけ行う（`flatten_join_sources` の `cache`）。出どころにも行き先にも篩が届かない流れは展開しない。
- 解く段の二つの後戻りは `decide_joins` にまとめ、内側から一巡で決める。決まった合流を後の後戻りで回さない。

### 2.5 所見 7: match の合流の文脈（`generate.rs`）

- `match_expr` は、腕のパターンと束縛を積む前の文脈（`join_context`）を各 `JoinSource` に記録する。合流の含意を最初の腕の文脈で判定しない。

### 2.6 所見 10: ブロックの外へ出る局所（`context.rs`）

- 義務の文脈に無い局所（ブロックの外へ出た局所）を読む型は、共変の位置の層を除く。逆変・不変の位置なら E0474 で断る。値の項がその局所を読むなら値の項を落とす。文脈の `Binding`・`Arg` の型も同じ規則で直し、事実は落とす。`UnboundVar(Local)` の処理系の不具合にしない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。

### 3.1 完了条件の試験（完全名と出力の行）

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::<名前>`

| 試験 | 出力の行 |
|---|---|
| `partial_hole_refinement_reading_fixed_argument_is_checked` | `test typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.21s` |
| `partial_fixed_refinement_reading_hole_is_not_internal` | `test typeck::tests::refine_check::partial_fixed_refinement_reading_hole_is_not_internal ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.14s` |
| `contravariant_slot_in_closed_result_is_not_dropped` | `test typeck::tests::refine_check::contravariant_slot_in_closed_result_is_not_dropped ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.20s` |
| `bound_dependent_result_flows_to_expected_type` | `test typeck::tests::refine_check::bound_dependent_result_flows_to_expected_type ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.28s` |
| `generic_constructor_with_dependent_call_under_expected_type` | `test typeck::tests::refine_check::generic_constructor_with_dependent_call_under_expected_type ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.14s` |
| `block_local_in_closed_result_is_not_internal`（所見 10） | `test typeck::tests::refine_check::block_local_in_closed_result_is_not_internal ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.14s` |
| `match_join_uses_the_context_before_the_arms`（所見 7） | `test typeck::tests::refine_check::match_join_uses_the_context_before_the_arms ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.07s` |

### 3.2 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| `partial_hole_refinement_reading_fixed_argument_is_checked` | `S/CheckInfer.lean` の `inferPartialFuel`（`valTelInfo`・`Ty.dependentFn (holeTel …)`）、`S/Rules.lean` の `E_PartialCallDirect` の `HasFixedQ`・`ValsTel` | `take(n: _, m: 11)` の後 `g(n: 3)` を `Integer{v \| 0 < v}` へ（固定の `11` は `10 < v` を満たし、穴の型は固定の引数を読まない） | `lt(b: _, a: 5)` の後 `h(b: 1)`（E0476）／`lt(b: _, a: g())` の後 `h(b: 1)`（E0476） |
| `partial_fixed_refinement_reading_hole_is_not_internal` | `E_PartialCallDirect` の `HasFixedQ`・`ValsTel`、`E_CallDirect` の `ValsTel` | `posfst(a: _, b: 1)` の後 `h(a: 5)`（固定の `1` の型は `Integer` で穴を読まない） | `lt(a: _, b: 1)` の後 `h(a: 5)`（固定の `1` の型が穴 `a` を読む。E0476） |
| `contravariant_slot_in_closed_result_is_not_dropped` | `S/CheckOuterValues.lean` の `outerValues?`・`ValueSlot.retainableAt`、`S/Rules.lean` の `Ty.LeQ.fn` の引数の反変 | `mk_plain(n: 5)` の後 `h(x: 1)`（引数の型は `Integer`） | `mk(n: 5)` の後 `h(x: 1)`（E0474）／`mk(n: 5)(x: 1)`（E0474） |
| `bound_dependent_result_flows_to_expected_type` | `S/CheckInfer.lean` の `.call` の腕の `exprAs`・`coerceExpr`、`outerValues?` | `bind r <- pick(a: 0, b: m)` の後 `return r`（`m > 0`）／`bind s: Integer{v \| 0 < v} <- r` | `bind r <- pick(a: 1, b: 0)` の後 `return r`（E0474） |
| `generic_constructor_with_dependent_call_under_expected_type` | `E_CallDirect` の `ValsTel`、`outerValues?`、`E_Refine` | `Option.Some(pick(a: x, b: m))` を `Option[Integer{v \| 0 < v}]` へ（`m > 0`） | `Option.Some(pick(a: x, b: 0))` を同じ注釈へ（E0474） |
| `block_local_in_closed_result_is_not_internal` | `outerValues?` の `valueSlotsFree` | 無し（拒否の行だけの表） | `bind r <- block bind x <- g(); pick(a: 0, b: x) end block` の後 `needPositive(n: r)`（E0474）／二つのブロックの `idf` の結果を `needEq` へ（E0474） |
| `match_join_uses_the_context_before_the_arms` | `S/CheckInfer.lean` の `inferArmsFuel`・`joinType` | 無し（型の検査） | 腕の前の文脈で比べられない `{v = y}` と `{v = 1}` の合流は `Integer` へ忘却する（`expr_types` が `Con`） |

診断を伴う拒否の行では、`ReportKind::Internal` を含まないことを同じ試験で確かめる。

### 3.3 所見 6 の性能（`.19` の版との比較）

`<repo>/target/debug/benitoite` と参照用の `benitoite-19`（`.19` の取り込みの debug）で、`r10b/rv-c-probes/` の三つを 5 回ずつ走らせた（macOS の `/usr/bin/time -l`。5 回の中央値。メモリは maximum resident set size）。

| 入力 | `.19` の版 | この版 | 比 |
|---|---|---|---|
| `perfu800.bnt`（篩なしの else if 800 段） | 0.10 秒・49.9 MB（終了 0） | 0.11 秒・51.3 MB（終了 0） | 時間 1.1 倍・メモリ 1.03 倍 |
| `perfv400.bnt`（篩付きの else if 400 段） | 0.08 秒・40.2 MB（終了 0） | 0.08 秒・40.7 MB（終了 0） | 時間 1.0 倍・メモリ 1.01 倍 |
| `perfm400.bnt`（match 400 腕） | 0.15 秒・46.0 MB（**終了 2**、E0401） | 0.20 秒・46.9 MB（終了 0） | 時間 1.33 倍・メモリ 1.02 倍 |

`.19` は `perfm400` を E0401 で断るので、同じ受理の比較ではない。`.20` の版で 6.0 秒・320 MB だった `perfu800` は、この版で `.19` と同じ水準に戻った。

### 3.4 局所の検査と全体の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.08s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 4.27s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 2.93s` |
| lib の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1880 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 91.95s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.32s` |
| ハンドラの VM | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.45s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.44s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.08s` |
| 反例の台本 | `bash docs/.../r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

`desugar_export`・`coverage_export` は基準と同じ件数で通り、書き出しは変わっていない（.15L の 6 件のような `R` の混入は無い）。

### 3.5 P5（部分適用の穴でない式の評価の回数）

`run` で次を走らせ、この版と `.21` の版の出力が同じであることを確かめた。固定式 `mark(n: 1)` は生成ラムダの呼び出しごとに評価され、呼び出しの引数 `mark(n: 2)`・`mark(n: 3)` の後に評価される（書いた順・呼び出しごとの回数を変えない）。

```text
$ benitoite-21 run <tmp>/p5.bnt   # 2, 1, 3, 1（終了 0）
$ benitoite-20a run <tmp>/p5.bnt  # 2, 1, 3, 1（終了 0）
```

`x01.bnt`・`y01.bnt`・`y03.bnt` は `run` で終了 2 になり、`5 < 1` を出力しない（`violated_contract=no`）。

### 3.6 所見 8 の表示

`q01.bnt`（`return r`）の診断は、この版で次の注記を出す（内部の番号は出さない）。

```text
= note: the refinement of this value depends on a call argument and is not shown
= note: the returned value must match the declared return type
```

`q08.bnt` も同じ注記を出す。

### 3.7 群 C の探り 292 本の比較

`r10b/rv-c-probes/run.sh` で、群 C の前（`benitoite-23`）・基準（`benitoite-21`）・この版（`benitoite-20a`）を並べた。

- 292 本のうち、この版が終了状態 3 なのは 6 本（`l13`〜`l18`）だけである。どれも群 C の前から同じ処理系の不具合（`record refinement obligation reached type checking`、`.26` の担当）で、この単位の所見ではない。所見 2・4・5・10 の終了状態 3 は 0 本になった（`a03`・`a04`・`a07`・`a11`・`n04`・`r05`・`r23`・`d13`・`d17`・`d21`・`h06`・`h09`・`h11`・`m03`・`perfk*` などは受理か E0474・E0401 に決まった）。
- 群 C の前が断り、この版が受理する形は 64 本ある。どれも `.15`〜`.20` が Lean の規則を写して受理へ移した形（部分適用の依存する結果、値の局所の関係、値の関数の呼び出し、依存する結果の束縛、構成子の型引数、合流）である。所見 1 の形は、`b01`〜`b08`・`b10`〜`b12`・`b18`・`a12`・`x01` がこの版で E0476、`b09` が E0454 になり、`b13`・`b16`・`b17` は前から E0474 である。`b14`・`b15` は Lean が受理する部分適用の依存する結果なので、受理のままである。所見 3 の `y01`〜`y03`・`y06` は E0474 になった。所見 2 の `a11` も E0476 になった。
- 群 C の前が受理し、この版が断る形は 4 本（`y07`・`y08`・`y10`・`y11`）だけである。どれも結果型の中で関数の引数が呼び出しの引数を読む形、またはその関数値を弱い引数の関数型へ渡す形である。`y07`・`y10`・`y11` は Lean の `Ty.LeQ.fn` の逆変と `outerValues?` が受理しない。`y08` は、束縛の型を書き出せば Lean の `B_Bind` の `exprAs` で受理しうる（Lean より狭い側。処置の確認の所見 F）。
- 群 C の各単位の取りまとめの受理の形（`.15`・`.15L`・`.16`・`.16b`・`.17`・`.18`・`.19`・`.20` の results.md）は、対応する lib の試験（`cargo test -p benitoite --lib` の 1880 件）がすべて通ることで保っている。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: (a) 部分適用の穴の型が固定の引数や後の穴を読むとき、層を除いて受理しないこと、(b) 固定式の型が穴を読むとき、処理系の不具合にせず利用者向けの誤りで断ること、(c) 結果型の関数型の引数（逆変）がスロットを読むとき、閉じた型で層を落とさないこと、(d) 呼び出しの結果を束縛してから期待型へ流す形が、その呼び出しの文脈を使わずに検査できること、(e) 構成子の型引数を期待型から決めて、依存する呼び出しの結果を閉じること、(f) ブロックの外に無い局所を読む閉じた型が、共変なら層を除き、逆変・不変なら断ること。どれも独立した契約であり、受理の行と拒否の行を同じ表に置いた。
2. **失敗する現実的な退行**: 穴の型の層を除く（所見 1 の受理が戻る）、固定式の穴への参照を `IllSorted` のままにする（所見 2 の終了状態 3 が戻る）、`drop_slot_layers` が関数の引数の層も除く（所見 3 の `5 < 1` が戻る）、直接の流れを型の一致で見分ける（所見 4 の `UnboundVar(Local(r))` が戻る）、`close_type_in` が型変数を辿らない（所見 5 の終了状態 3 が戻る）、`expand_join_obligations` が内部の流れまで展開する（所見 6 の二乗の義務が戻る）、`match` の合流を最初の腕の文脈で判定する（所見 7 の差が .29 で表に出る）、閉じた型の局所をそのまま問い合わせる（所見 10 の終了状態 3 が戻る）。
3. **既存のテストがその失敗を捕まえない理由**: `.18` の `partial_application_dependent_result`・`partial_application_fixed_argument_is_checked` は、穴の型が固定の引数や後の穴を読む形と、固定式が穴を読む形を確かめていない。`.16` の六経路の試験は、結果型の関数型の **引数** がスロットを読む形を確かめていない。`.16b` の試験は、呼び出しの結果を束縛してから `return` する形と、構成子の型引数を期待型から決める形を確かめていない。`.20` の試験は、腕の前の文脈での合流の判定と、内部の流れの展開の費用を確かめていない。`refinement` の `partial_application_keeps_the_callers_range_in_type_arguments` は範囲付きの部分適用を確かめるが、参照の閉じ方と終了状態 3 は確かめていない。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の `JoinLeaf`・`JoinTables`・`flatten_join_sources`・`slot_reads_at`・`strip_absent_locals`・`decide_joins`・`ty_mappable`・`ty_reads_hole`・`predicate_reads_hole` と、`Body` の非公開の欄 `join_index`・`join_cursor`・`rejected_slot_calls` だけである。試験は `check_files`・`function_block`・`visit_block` と既存の補助だけを使う。

**直す前の版での失敗**: 群 C の前の版（`a32267da5` の debug）で `b01`・`b02`・`b03`・`b05`・`b12`・`a11`・`a12` と `y01`・`y02`・`y03`・`y06` が E0474（所見 1・3 の形を断る）、`.21` の版で `a11`・`a03`・`a04`・`a07`・`n04` が終了状態 3 だった。この版では、所見 1・2 の断るべき形と所見 3 の形が E0474、所見 4・5・10 の形が受理か E0474 になる。

## 5. 共通の指示の 9 の grep

```text
$ git diff ee9f566f261cecba1333d8798b376a2405ba4df9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。新しい本番のコードは `u32::try_from`・`saturating_add`・`saturating_sub`・`get`・`if let` を使っている。

## 6. 層を除く位置ごとの規則

「層を除くのは受理を狭める側」は共変の位置でだけ正しい。この単位で入れた規則を位置ごとにまとめる。

| 位置 | 型の例 | 層を除くと | この単位の規則 |
|---|---|---|---|
| 共変（値の型の頂上、関数の結果、`List`/`Lazy` の要素、`Map` の値、data の推論した共変引数） | `Integer{v \| ...}`、`function(x: Integer) -> Integer{v \| n < v}` の結果 | 値の項があれば置き換え、無ければ層を除く（どちらも受理を狭める側） | `close_call_result` が値の項で置き換え、値の項の無い層を除く（二回目の処置の確認で内側にも広げた） |
| 逆変（関数型の引数） | `function(x: Integer{v \| n < v}) -> Unit` の `x` | 前提が消えて受理が広がる | 層を除かず、呼び出しの時点で E0474 |
| 不変（`Reference`・`Set` の型引数、`App` の型引数、表に無い data の型引数、効果の失敗型） | `Reference[Integer{v \| n < v}]` | 受理が広がる | 層を除かず、E0474 |
| 値の文脈に無い局所（ブロックの外へ出た局所）の共変の位置 | `Integer{v = Local(x)}` | 受理が狭まる | 層を除く |
| 値の文脈に無い局所の逆変・不変の位置、および行き先の型の層 | `function(x: Integer{v = Local(x)}) -> Unit` | 受理が広がる | E0474 |
| 結果型の頂上の層（`outerType` の対象） | `Integer{v \| x < v}` | Lean の `dropBound` と同じく層を除く | `close_call_result` が層を除く |

## 7. 計画からのずれと申し送り

- **ずれ 1（触るファイル）**: `src/diag/codes.rs` を触った。単位の「診断の表示を直すなら `src/diag/` の該当の箇所も触る」に従う。`refine_ctx.rs` は触っていない（所見 3 の判定を `close_call_result` の呼び出し側に置いた）。
- **ずれ 2（所見 3 の断り方）**: 逆変・不変の位置でスロットを読む結果型は、`close_call_result` の中で層を除くのではなく、閉じる前に E0474 で断り、その呼び出しのスロットを読む義務は判定しない。`close_call_result` の署名（`signatures.md` 第 4 節）を変えないためである。
- **ずれ 3（所見 7 の試験）**: 現在の言語では、腕の型がパターンの束縛を参照できない（注釈からパターン変数を参照すると E0469）。そのため、最初の腕の文脈を変えても合流の型は変わらず、`match_join_uses_the_context_before_the_arms` は「腕の前の文脈で比べられない合流は `Integer` へ忘却する」ことを確かめるに留まる。.29 で guard の事実が入ったときに、文脈の違いが表に出る。
- **ずれ 4（受理を狭めた形）**: 群 C の前が受理していた `y07`・`y10`・`y11` は、Lean の `Ty.LeQ.fn` の逆変と `outerValues?` が受理しないので断る。`y08` は Lean の `B_Bind` の `exprAs` で受理しうるので、断るのは Lean より狭い側である（処置の確認の所見 F）。`a04`（ブロックの局所が 5 を指す形）も、閉じた型を文脈で説明できないので E0474 にした（群 C の前もこの単位の基準も終了状態 3）。`y06` は群 C の前も E0474 で、受理は狭めていない。
- **申し送り 1**: `l13`〜`l18` の終了状態 3（`record refinement obligation reached type checking`）は `.26` の担当で、この単位の所見ではない。反例の台本の `c09` の `now` の列も同じ処理系の不具合を期待している。
- **申し送り 2**: 固定の引数が値の式で、その値で穴の型の篩を満たせる形は写しているが、固定式の値の項で穴の型の篩を置き換える写しは入れていない。Lean の `inferPartialFuel` と照らせていないためである。受理を広げない側（E0474）に倒している。
- **申し送り 3**: `perfm400` は `.19` の版が E0401 で断るため、時間の比は同じ受理の比較ではない。
- **申し送り 4**: `close_type_in` を解いた後の型で辿る変更と、`ret_needs_arg_slots` に結果型の関数型の引数を含める変更は、閉じる対象を広げる。広げた対象は、共変なら層を除き、逆変・不変なら E0474 で断るので、受理を広げない。

## 8. 処置の確認の所見と直し

取りまとめの work と処置の確認（Claude Opus）で見つかった残りの指摘を、`r10b/rv-c2-probes/` の入力 97 本と `lean/Inner.lean`・`lean/Partial.lean` の評価に従って直した。

### 8.1 所見ごとの直し方

- **A（pipe の呼び出しが所見 3 を素通りする）**: `generate::pipe` が内側の呼び出しの `c.id` の位置を `expr_spans` に記録する。`context::close_call_results` の断りは `reject_slot_call` にまとめ、位置があれば必ず E0474 を出し、位置が引けないときは、その呼び出しのスロットを読む義務を飛ばす位置で出す（`rejected_slot_reported`）。診断を出さずに義務だけを捨てない。`c10`・`c10r`・`p06`・`p08`・`p09`・`p10` は終了 2 で E0474 になり、`run` で `5 < 1` を出さない。
- **B（結果型の内側の共変のスロットを推論の位置で受理する）**: `Body::expected_calls` を足し、束縛の右辺と `return` の値（括弧を通す）の呼び出しを期待型の位置として記録する。`close_call_results` は、芯（頂上より内側）がその呼び出しのスロットを読み、かつ期待型の位置でない呼び出しを、E0474（注記 `inner_slot`）で断る。期待型の位置と束縛は、Lean の `exprAs` と同じく従来どおり閉じる。`k06`・`k08`・`k09` は E0474、注釈つきの束縛・`return`・注釈なしの束縛は受理する。
- **C（型引数が決まらない呼び出しで終了状態 3）**: 逆変・不変の位置のスロットの判定を、`unresolved_type` の早期 `continue` より前に移した。`c11`・`c11g` は E0474 になり、終了状態 3 にならない。`call_slots` は、結果型が読まないスロットの型が未確定でも閉じられるようにした（`ITy::Error` のスロットは `retainable` が層を落とす）。これで `c11e` は受理になる。
- **D（所見 1 の戻し方が正しい受理を落とす）**: `HoleTelescope::result` を足し、結果型の頂上の層が固定の引数を読むだけなら、その層を除いて写す（Lean の `outerType` と同じ。共変の頂上なので受理を狭める側）。頂上より内側を写せないときだけ、.17 までの扱いに戻す。`h09` は受理、`h03`・`h04` は `needPositive` の E0474 になった。`b01`・`h13` のような穴の型（逆変）が固定の引数を読む形は、従来どおり写さない。
- **E（診断の注記）**: 部分適用を関数型に写せないときは、専用の誤り E0476「this partial application cannot be given a function type」を出す（診断の組み立ては `#[cold] #[inline(never)]` の補助へ出し、深い呼び出しのスタックを増やさない）。E0474 には注記 `contravariant_slot`（結果の関数型の引数の篩が呼び出しの引数を読む）と `inner_slot`（内側のスロットを推論の位置で閉じる）を足した。文言は `diag::codes` の表に置き、`gen_skill` で同梱の Skill を作り直した。
- **F（y08 の記述）**: `results.md` 第 3.7 節と第 7 節の「Lean が受理しない」を、`y08` については「Lean より狭い側」と直した。

### 8.2 追加した試験（`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::<名前>`）

| 試験 | 出力の行 |
|---|---|
| `pipe_call_result_cannot_move_a_contravariant_slot` | `test typeck::tests::refine_check::pipe_call_result_cannot_move_a_contravariant_slot ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.35s` |
| `inner_covariant_slot_is_rejected_at_inference_positions` | `test typeck::tests::refine_check::inner_covariant_slot_is_rejected_at_inference_positions ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.42s` |
| `unresolved_type_argument_does_not_become_internal` | `test typeck::tests::refine_check::unresolved_type_argument_does_not_become_internal ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.28s` |
| `partial_application_drops_a_top_result_layer_reading_a_fixed_argument` | `test typeck::tests::refine_check::partial_application_drops_a_top_result_layer_reading_a_fixed_argument ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.21s` |
| `partial_hole_refinement_reading_fixed_argument_is_checked`（E0476 へ更新） | `test typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.21s` |
| `partial_fixed_refinement_reading_hole_is_not_internal`（E0476 へ更新） | `test typeck::tests::refine_check::partial_fixed_refinement_reading_hole_is_not_internal ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1911 filtered out; finished in 0.14s` |

表の形の試験は、A が `c10`・`p08`・`p10` の受理（`mk_plain`）と拒否、B が `k06`・`k08`・`k09` の拒否と注釈つき束縛・`return`・注釈なし束縛の受理、C が `c11`・`c11g` の拒否と `c11d`・`c11e` の受理、D が `h09` の受理と `h03`・`h04` の拒否を含む。どの拒否の行も `ReportKind::Internal` を含まない。E0474 から E0476 への更新は、拒否を弱めず、専用の文言に変えたものである。

### 8.3 処置の確認の探り 97 本（`r10b/rv-c2-probes/`）

三つの版（`23`＝群 C の前、`21`＝.21 の取り込み、`new`＝この版）で並べた。

- 終了状態 3 は 2 本（`c07b`・`c07c`）。どれも三つの版で同じ `refined type reached type checking`（効果の失敗型の篩）であり、この単位の所見ではない。A・B・C の所見の終了状態 3 は 0 本になった（`c11`・`c11g` は E0474、`c11e` は受理）。
- 群 C の前と比べて受理が広がった形は 14 本: `c11e`（終了状態 3 から受理）、`g02`・`h09`・`i04`・`i05`・`j01`〜`j04`・`k01`〜`k03`・`k11`・`k12`（`.15`〜`.20` の受理）。
- 群 C の前と比べて狭まった形は 12 本: `c03`・`c04`・`c08`・`c09`（`Sink` などの不変・逆変の型引数のスロットを束縛で受ける形）、`c10`・`c11`・`c11b`（A・C の断り）、`c11c`（型引数が決まらない束縛）、`h13`（部分適用の穴の型が固定の引数を読む形。専用の E0476）、`k08`（推論の位置の関数の結果）、`k10`（リストの要素の位置）、`l08`（入れ子の位置）。
- このうち Lean より狭い側なのは、束縛の `exprAs` で受理しうる `c11c` と、リストの要素の位置の `k10` である。`c03`・`c04`・`c08`・`c09` は `n = 5` で `f(x: 1)` を呼ぶので Lean もプログラムを断る。狭いのは `x: 6` に変えた形である（Lean は受理しうる。二回目の処置の確認で直した）。`h13`（穴の型が固定の引数を読む形）は受理から E0476 に変わった。Lean は、穴の型を `function(x: Integer) -> Unit` と書いた `h13` を受理する（`rv-c3-probes/lean/Partial3.lean`）。処理系の方が狭い。A・B・C の断る形（`c10`・`c11`・`c11b`・`k08`・`l08`）は Lean もプログラムを断る。

### 8.4 本レビューの探り 292 本（`r10b/rv-c-probes/`）

- 終了状態 3 は 6 本（`l13`〜`l18`）。すべて三つの版で同じ `record refinement obligation reached type checking`（`.26` の担当）である。
- 群 C の前と比べて受理が広がった形は 64 本: `a02`・`b14`・`b15`・`d01`・`d02`・`d06`・`d08`・`d10`・`d11`・`d13`・`d17`・`d19`・`d21`・`d23`・`d25`・`d28`・`d30`・`h02`・`h04`・`h06`・`h09`・`h11`・`l01`・`m01b`・`m03`・`n01`・`n02`・`n04`〜`n08`・`n10`・`perfb100`・`perfb200`・`perfd20`・`perfd40`・`perfd80`・`perfe50`・`perfe100`・`perfe200`・`perfe400`・`perfh20`・`perfh40`・`perfh80`・`perfk100`・`perfk200`・`perfk400`・`perfm100`・`perfm200`・`perfm400`・`q02`〜`q06`・`q10`・`r05`・`r23`・`s04`・`u02`・`u10`・`w14`・`w16`。
- 狭まった形は 4 本（`y07`・`y08`・`y10`・`y11`）。`y08` は Lean の `B_Bind` の `exprAs` で受理しうるので、Lean より狭い側である（第 3.7 節と第 7 節を直した）。`y07`・`y10`・`y11` は Lean も断る。
- この続きの変更で、292 本の受理・拒否は変わっていない（`h09` は前の単位で受理済み）。

### 8.5 検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 20.88s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.13s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| lib の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1880 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 91.95s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.32s` |
| 名前付き引数 | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s` |
| 範囲付き呼び出し | `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.14s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.44s` |
| 反例の台本 | `bash docs/.../r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

`cargo test -p benitoite --lib typeck::tests::refine_check` は `test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 2.93s`。

### 8.6 計画からのずれと申し送り（続き）

- **ずれ 5（E0476 の追加）**: 部分適用を関数型に写せない形に専用の誤り E0476 を足し、前の単位の 2 試験の期待を E0474 から E0476 に変えた。拒否は弱めていない。同梱の Skill の生成物を作り直した。
- **ずれ 6（スタック）**: E0476 の診断の組み立てを `call` の枠に置くと、深い呼び出しの段の試験（`stages_fit_the_measured_stack_through_deep_operators` の `call`）が 16 MiB を超えた。`#[cold] #[inline(never)]` の補助へ出し、`stack_probe measure call max check` で 16,449,536 バイト（上限 16,777,216）に収めた。
- **申し送り 5**: `c07b`・`c07c` の `refined type reached type checking`（効果の失敗型の篩）は、三つの版で同じ処理系の不具合で、この単位の所見ではない。効果の失敗型を扱う単位へ申し送る。
- **申し送り 6**: `c11c`（束縛で逆変・不変の型引数のスロットを受ける形）と `k10`（リストの要素）は Lean より狭い側に倒した。`c03`・`c04`・`c08`・`c09` は `n = 5` で `f(x: 1)` を呼ぶため Lean も断り、`x: 6` に変えた形だけが Lean より狭い。受理を広げるかは `outerValues?` の扱いとあわせて取りまとめが決める。
- **申し送り 7**: `c11e`（型引数が決まらないが、結果型の頂上の層がそのスロットを読まない形）は、三つの版の終了状態 3 から受理へ移した。頂上の層は他の引数の値で閉じられ、実際の値（`b: 5`）で篩を満たす。

## 9. 二回目の処置の確認の直し

Claude Opus の二回目の確認（契約を破る受理は試した範囲で無し。A・C の直しは十分）の残りを直した。この節の数値は、第 3.4 節・第 8.5 節の数値を置き換える。

### 9.1 所見ごとの直し方

- **期待型の位置で受理した束縛の局所の型に、内側のスロットが残る（`e12`・`e06`・`e15`・`e17`・`b03`・`e05`）**:
  - `refine_ctx::close_call_result` の `close_layers` を、頂上だけでなく入れ子の層にも当てる。値の引数を読む層は値の項で置き換え、値の項の無い引数（値の式でない引数）を読む層は丸ごと除く。`drop_slot_layers` は消した。共変の位置だけを対象にし、逆変・不変の位置は従来の E0474 のままである。
  - `context::collect_part_closings` を足し、呼び出しの結果型の部分（関数の結果・構成子の型引数・リストの要素）を閉じた型の同じ位置へ対応づける。射影した型（`k(x: 1)` の結果・`match` で取り出した要素）も閉じられる。部分の対応は `Closing.part` で区別し、行き先の型（引数の宣言の型など）は部分の対応で書き換えない。
  - これで 6 本は終了状態 3 にならない。`e12`・`e06`・`e15`・`e17`・`b03`・`e05`（`n: 0`）は `needPositive` の E0474、`n: 4`・`n: 5` の形は受理する（値の項で閉じるため）。
  - 交換の書き出し（`desugar_export`）は旧い型（書き出しが読む `expr_types`）を読むままで、55 件が通る。閉じた型の値の項は書き出しへ出していない。
- **E0476 の文言を三つに分ける**:
  - E0476: 穴の型が固定の引数か後の穴を読む（`b01`・`x01`）。
  - E0477: 固定した式の型が穴を読む（`a11`）。
  - E0478: 結果型の内側（関数の引数・構成器の型引数）が固定の引数を読む（`d01`・`d06`）。
  - `PartialFailure` で理由を持ち、`#[cold] #[inline(never)]` の `report_unmappable_partial` が理由ごとの符号を出す。`gen_skill` で同梱の Skill を作り直した。
- **記述の直し（第 8.3 節）**: `h13` は Lean が（穴の型を `function(x: Integer) -> Unit` と書けば）受理するので、Lean より狭い側と直した（`rv-c3-probes/lean/Partial3.lean`）。`c03`・`c04`・`c08`・`c09` は `n = 5` で `f(x: 1)` を呼ぶので Lean もプログラムを断り、狭いのは `x: 6` に変えた形であると直した。
- **スタックの枠**: 部分適用の写しと生成ラムダの戻り値の結びを、`#[inline(never)]` の `prepare_partial` へ出し、`PartialPreparation { mapped, unmappable }` を返す形にした。`calls::generate` の枠から、`partial_telescope`・`partial_function_shape` の一時の値と閉包を外した。

### 9.2 試験

| 試験 | 出力の行 |
|---|---|
| `bound_call_result_type_is_closed_at_expected_positions`（新規。`e12`・`e06`・`e15`・`e17`・`b03`・`e05`） | `test typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1912 filtered out; finished in 0.42s` |
| `dependent_result_nested_positions_drop_the_slot`（閉じた型を値の項で置き換える形に更新） | `test typeck::tests::refine_check::dependent_result_nested_positions_drop_the_slot ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1912 filtered out; finished in 0.07s` |
| `close_call_result_drops_slots_inside_function_types`（内側の層を値の項で置き換える形に更新） | `test typeck::tests::refine_check::close_call_result_drops_slots_inside_function_types ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1912 filtered out; finished in 0.00s` |
| `partial_fixed_refinement_reading_hole_is_not_internal`（E0477 へ更新） | `test typeck::tests::refine_check::partial_fixed_refinement_reading_hole_is_not_internal ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1912 filtered out; finished in 0.14s` |
| `partial_hole_refinement_reading_fixed_argument_is_checked`（E0476 のまま） | `test typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1912 filtered out; finished in 0.21s` |

`cargo test -p benitoite --lib typeck::tests::refine_check` は `test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 3.02s`。表の拒否の行は、どれも `ReportKind::Internal` を含まない。E0474 から E0477 への更新は、拒否を弱めず、専用の文言に変えたものである。

### 9.3 スタックの測り

`stack_probe measure call max check`（深さは構文の上限 996。上限は 16 MiB = 16,777,216 バイト）:

| 版 | 最小 | 最大 |
|---|---:|---:|
| 基準 `ee9f566f2` | 8,241,152 バイト | 16,400,384 バイト（97.8%） |
| 直した後 | 7,798,784 バイト | 15,548,416 バイト（92.7%） |

基準は `git archive ee9f566f261cecba1333d8798b376a2405ba4df9` を別のディレクトリへ写して測った。直した後は約 85 万バイト減り、上限に対する余裕が増えた。

### 9.4 探りの結果

- **`rv-c3-probes/` 36 本**: 終了状態 3 は 0 本。群 C の前と比べて受理が広がった形は `a02`・`b01`・`e03` の 3 本、狭まった形は `a03` の 1 本（いずれも前の単位までの差）。
- **`rv-c2-probes/` 97 本**: 終了状態 3 は 2 本（`c07b`・`c07c`。効果の失敗型の篩で、三つの版で同じ）。群 C の前と比べて受理が広がった形は 11 本、狭まった形は 12 本。
  - 二回目の処置の確認の版（第 8.3 節）から狭まったのは `j01`・`j02`・`j03` の 3 本（空のリストを、`n` を読む `List[Integer{v | n < v}]` の引数へ渡す形）。閉じた引数の型が結果型と同じ形になり、空のリストの要素型の比較が `v = 5` に対して行われるためである。Lean は受理しうる（空のリストの要素型は期待型から決まる）ので、Lean より狭い側である。
- **`rv-c-probes/` 292 本**: 終了状態 3 は 6 本（`l13`〜`l18`、`.26` の担当）。群 C の前と比べて受理が広がった形は 64 本、狭まった形は 4 本（`y07`・`y08`・`y10`・`y11`。`y08` は Lean より狭い側）。この続きで受理・拒否は変わっていない。

### 9.5 検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 12.83s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.13s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| lib の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1881 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 91.41s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.53s` |
| 名前付き引数 | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.87s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.21s` |
| 反例の台本 | `bash docs/.../r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

### 9.6 申し送り（続き）

- **申し送り 8**: `j01`・`j02`・`j03`（空のリストを、依存する要素型の引数へ渡す形）は、この続きで受理から E0474 に変わった。Lean は受理しうるので Lean より狭い側である。空のリストの要素型を期待型から決める扱いを入れるかは、取りまとめが決める。
- **申し送り 9**: `c07b`・`c07c` の `refined type reached type checking`（効果の失敗型の篩）は、三つの版で同じ処理系の不具合で、この単位の所見ではない。

## 取りまとめの確かめ（2026-11-15）

- 群 C のレビュー（RV-R10b.C）の処置として、一回の起動と三回の差し戻しを同じ会話で行った。
  - 一回目の後と二回目の後に、Claude Opus のサブエージェントに処置の確認を頼んだ。結果は [RV-R10b.C](../../reviews/RV-R10b.C.md) の「処置の確認」の節にある。
  - 三回目の差し戻しは、二回目の確認の残り（【中】一点と【軽】三点）とスタックの枠の直しである。三回目の後は確認を頼まず、取りまとめの探りで閉じた。
- 三回目の後に、取りまとめは三つの探りの集まり（本レビューの 292 本、確認の 97 本・36 本）を、群 C の前（`a32267da5`）・この単位の基準（`ee9f566f2`）・この単位の版で並べた。結果は第9.4節のとおりである。
  - 終了状態 3 は、群 C の前からある不具合の 8 本だけである。内訳は record の篩が 6 本（.26 の担当）、効果の失敗型の篩が 2 本である。
  - 断るべき形を `run` で実行し、どれも E0474 か E0476 で止まり、契約を破る出力が出ないことを確かめた。該当の入力は `x01`・`y01`・`y03`・`p06`・`p08`・`p09`・`p10`・`c10r`・`c11f`・`c11g` である。
  - 群 C の前と比べて狭まった形のうち、Lean より狭い形は、取りまとめの申し送りに書いて .39 の一覧へ回した。該当の入力は `y08`・`h13`・`c03` 系の `x: 6` の形・`c11c`・`k10`・`j01`〜`j03` である。
- 新しい誤りの符号 E0476・E0477・E0478 を足した。同梱の Skill の生成物は作り直した。設計書の診断の章への反映は .40 の担当とした。
- スタック: `stack_probe measure call max check` は、基準の版で既に 16,400,384 バイト（上限の 97.8%）だった。この単位で 15,548,416 バイト（92.7%）へ減った。どこで育ったかは段の終わりまでに確かめる（取りまとめの申し送り）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（三回目の後）
  - コマンド: `scripts/check.sh --level work --base ee9f566f261cecba1333d8798b376a2405ba4df9 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 7 分。lib 1,881 件（ignored 32）、release_stack 10 件。
