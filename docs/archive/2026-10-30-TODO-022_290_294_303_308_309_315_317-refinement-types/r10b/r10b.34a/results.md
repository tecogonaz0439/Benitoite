# R10b.34a 群 E のレビューの処置（RV-R10b.E の所見1・2・3・6）— 結果

2026-11-17。基準のコミットは `fe0f2183acdb90aae7cbc4991dca87725999af55`（ブランチ `m014/r10b.34a`）。作業ディレクトリは `<repo>` の git worktree である。結果はすべて `<repo>` の根で実行した。改造の文書に手元の絶対パスは書かない。

## 1. 変えたファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/effects/handle.rs` | 所見1。節の引数の型を、前の引数の値の項（局所、名前の無い引数は節の `ArgSlot`）へ移してから値の文脈へ積む。操作の結果型も同じ項へ移す（`resume` の義務を閉じる）。 |
| `crates/benitoite/src/typeck/refine_ctx.rs` | 所見1。`bind_param_terms`・`bind_result_terms` と `env_for_terms` を足した。所見2。`PendingArmFact` から腕ごとの除外の写しを外し、`excluded_arm_pred`（除外の試験を Vec を作らず連言へ畳む）を足した。 |
| `crates/benitoite/src/typeck/generate.rs` | 所見2。前の腕の除外を腕ごとに写さず、前の腕の除外の節を親とする鎖に積む。最後の腕の除外は作らない。事実を作れない腕の仮の節も作らない。 |
| `crates/benitoite/src/typeck/context.rs` | 所見2。義務の判定の前提を、ゴールの自由な局所・スロットから辿る閉包に絞る（`obligation_context` の `narrow`）。絞った前提で受理できないときは全節の前提で一度だけ試し直す。記録する文脈は短い鎖では全節、長い鎖（16 節超）では判定に使った閉包にする。所見3。範囲パラメータの名前を引く `range_param_names`・`range_index_suffix` を足した。 |
| `crates/benitoite/src/types/mod.rs` | 所見3。`TyNames` に `range_params` を足し、型・効果の範囲の添字を宣言の名前で表示する（`suffix_named`）。 |
| `crates/benitoite/src/types/builtin.rs` | 所見3。`RangeIndex::suffix_named` を足した（名前の無い範囲変数は従来の内部表示）。 |
| `crates/benitoite/src/typeck/effects/declarations.rs` | 所見3。E0501 などの効果の名前を `range_index_suffix` で表示する。 |
| `crates/benitoite/src/typeck/solve.rs` | 所見3。`Failure.Fail` の表示に範囲の名前を渡す。 |
| `crates/benitoite/src/ir/decision.rs` | 所見6。篩で網羅と判定した `match` の行の無い定数・長さの枝を、隣の枝ではなく「どこでも止まる枝」にする。 |
| `crates/benitoite/src/ir/decision/arena.rs` | 所見6。`Tree::Length` の辺を `Option` にしたことに合わせ、辿る辺だけを辿る。 |
| `crates/benitoite/src/ir/decision/rows.rs` | 所見6。行照合の木の `Tree::Length` の辺を `Some` で包む。 |
| `crates/benitoite/src/bytecode/codegen/emit.rs` | 所見6。腕も既定の枝も無い定数の `case` を、空の分岐表の `Switch`（`Stop::Internal`）にする。 |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | 所見6。完了条件の試験 `narrowed_unreachable_branches_stop`。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 所見1・2・3 の完了条件の四つの試験と、矛盾する腕の事実の再試行を守る試験。 |
| `crates/benitoite/src/typeck/decls.rs`・`crates/benitoite/src/typeck/traits/collect.rs`・`crates/benitoite/src/ir/desugar/decls.rs`・`crates/benitoite/src/external/check.rs`・`crates/benitoite/src/cli/tools/skill/generate.rs`・`crates/benitoite/src/types/refine.rs` | `TyNames` の欄の追加に伴う `range_params: &[]` の補い（表示の意味は変えない）。 |
| `crates/benitoite/tests/scope_annotations.rs`・`crates/benitoite/examples/derive_inventory/mod.rs`・`crates/benitoite/examples/try_actions_inventory.rs` | 同じく `TyNames` の欄の補い。 |

単位の「触るファイル」の外へ出た変更は第 8 節に書く。

## 2. 完了条件の確かめ

### 2.1 完了条件の試験

各完全名について `<repo>` で `cargo test -p benitoite --lib -- --exact <名前>` を実行した。出力の行は次のとおり（すべて `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out`）。

| 完了条件の試験 | 実行したコマンド | 出力の行 |
|---|---|---|
| `handler_clause_dependent_parameters_are_closed` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::handler_clause_dependent_parameters_are_closed` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out; finished in 0.63s` |
| `unrelated_branch_facts_do_not_exhaust_obligations` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::unrelated_branch_facts_do_not_exhaust_obligations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out; finished in 0.21s` |
| `arm_exclusions_do_not_grow_quadratically` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::arm_exclusions_do_not_grow_quadratically` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out; finished in 0.49s` |
| `range_variables_are_shown_by_name` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::range_variables_are_shown_by_name` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out; finished in 0.24s` |
| `narrowed_unreachable_branches_stop` | `cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::narrowed_unreachable_branches_stop` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1963 filtered out; finished in 0.09s` |

表の形の試験ではないので、行の一覧は無い。`handler_clause_dependent_parameters_are_closed` は `p/h01`〜`h09`・`h22` と同じ形の 9 入力を表にして、受理・E0474・内部の不具合でないことを行ごとに確かめる。`range_variables_are_shown_by_name` は `s05`・`s08`・`s12` の 3 入力を表にし、E0501 の本文と help に `rvar` が無く `File.Read[R]` があることを行ごとに確かめる。`unrelated_branch_facts_do_not_exhaust_obligations` は 70 段の `else if` と 70 段の入れ子の `if` を、`arm_exclusions_do_not_grow_quadratically` は 400 腕の構成子の `match` を確かめる。

### 2.2 `rv-e-probes/p/` の再現の入力

実行ファイルは `<repo>/target/debug/benitoite`、コマンドは `cd <repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/rv-e-probes && <repo>/target/debug/benitoite check <入力>`。

| 入力 | 取り込み前 | この版 | Lean の規則 |
|---|---|---|---|
| `p/h01.bnt` | 終了 3 `OpenContext` | 終了 0 | 受理（`k < m` から `0 < m - k`） |
| `p/h02.bnt` | 終了 3 `OpenContext` | 終了 2 `E0474` | 拒否（`k - m > 0` を導けない） |
| `p/h03.bnt` | 終了 3 `OpenContext` | 終了 0 | 受理（位置を入れ替えても `k - m > 0`） |
| `p/h04.bnt` | 終了 3 `OpenContext` | 終了 0 | 受理（名前付き引数と節の引数の対応） |
| `p/h06.bnt` | 終了 3 `OpenContext` | 終了 2 `E0474` | 拒否（`resume(k)` は `k < v` を満たさない） |
| `p/h07.bnt` | 終了 3 `IllSorted` | 終了 0 | 受理（`resume(k + 1)`） |
| `p/h08.bnt` | 終了 3 `OpenContext` | 終了 0 | 受理（節の引数を使わない） |
| `p/h09.bnt` | 終了 3 `OpenContext` | 終了 2 `E0474` | 拒否（`k < m` から `0 < m` を導けない） |
| `p/h22.bnt` | 終了 3 `OpenContext` | 終了 0 | 受理（`m > 3` の枝） |

受理した 6 入力を `run` でも実行し、`h01`・`h03`・`h04` は `need got 4`、`h07` は `need got 2`、`h08`・`h22` は `need got 5` で終了 0 だった。

### 2.3 性能の入力

`/usr/bin/time -l` の real と最大常駐セットの大きさ（3 回の中央値に近い回）。取り込み前の版は `fe0f2183…` の `git archive` から作った debug の実行ファイルである。

| 入力 | 取り込み前 | この版 |
|---|---|---|
| `perf/ctor1_400.bnt` | 1.93 秒・141,770,752 バイト（この版の変更前の測定） | 0.47 秒・63,569,920 バイト |
| `perf/elifp_100.bnt` | 0.34 秒・44,498,944 バイト | 0.15 秒・40,976,384 バイト |
| `perf/nestp_100.bnt` | 0.09 秒・38,453,248 バイト | 0.09 秒・37,502,976 バイト |
| `perf/else if` 70 段（`perf/elifp_70.bnt`） | 0.38 秒・40,747,008 バイト | 0.11 秒・40,484,864 バイト |
| `perf/nestp_70.bnt` | 0.09 秒・37,699,584 バイト | 0.08 秒・37,699,584 バイト |

`perf/ctor1_400.bnt` は .30 の版（0.46 秒・62 MB）と同程度になった。`elifp_70`・`elifp_100`・`nestp_70` は受理する。`perf/ctor1_400.bnt` も受理する。

### 2.4 範囲変数の表示

`s05`・`s08`・`s12` の E0501 は、この版では `File.Read[R]` を出し、`rvar` を出さない。

```text
error[E0501]: this function performs `File.Read[R]` but does not declare it
   = help: add `uses File.Read[R]` to the signature, or move this call to a function that uses `File.Read[R]`
```

`rv-e-probes/p/s01.bnt`・`s04.bnt`、`r10b.34/probes/c-s02`・`c-s06`・`c-s10`・`c-s11`、`rv-d-probes/e01`〜`e09` の診断の文も `rvar 0` から `R` に変わった（終了状態と符号は変わらない）。取込み前後の全 881 入力の `check` の出力を比べ、`rvar` を含む出力はこの版に 0 件だった。

## 3. 探りと前の単位との比較

`r10b.24/probes/`〜`r10b.34/probes/`、`rv-d-probes/`、`rv-e-probes/p/` の 881 入力について、取り込み前の版とこの版の `check` の終了状態と最初の符号を比べた。変わった入力は次の 9 件だけで、どれも所見1の終了状態 3 の解消である（第 2.2 節）。ほかの 872 入力は終了状態も最初の符号も変わらない。

```text
p/h01: 3 OpenContext -> 0
p/h02: 3 OpenContext -> 2 E0474
p/h03: 3 OpenContext -> 0
p/h04: 3 OpenContext -> 0
p/h06: 3 OpenContext -> 2 E0474
p/h07: 3 IllSorted -> 0
p/h08: 3 OpenContext -> 0
p/h09: 3 OpenContext -> 2 E0474
p/h22: 3 OpenContext -> 0
```

診断の文だけが変わった入力は 27 件である（終了状態と符号は同じ）。内訳は、上の 9 件と、範囲変数の表示が `rvar 0` から `R` になった `rv-d-probes/e01`〜`e09`（9 件）、`r10b.34/probes/c-s02`・`c-s06`・`c-s10`・`c-s11`（4 件）、`rv-e-probes/p/s01`・`s04`・`s05`・`s08`・`s12`（5 件）である。

反例の台本 `r10b/sweep/run.sh` は `column=now`・`misses=0` である。受理・拒否・符号を変える入力は台本に無いので、`expected.tsv` は変えていない。

## 4. 局所の検査

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| fmt | `cargo fmt --all -- --check` | 差なし（終了 0） |
| 型検査の試験 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 142 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 7.96s` |
| ハンドラの統合試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.66s` |
| 確保の試験 | `cargo test -p benitoite --test call_allocations -- --nocapture` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.70s` |
| 領域の表 | `cargo test -p benitoite --test refinement_domains` | `test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s` |
| lib 全件 | `cargo test -p benitoite --lib` | `test result: ok. 1932 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 90.66s` |
| 統合（11 本） | `cargo test -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations --test refinement_domains` | `golden` 2・`declarations` 33・`named_arguments` 22・`checked_args` 11・`scoped_calls` 34・`scope_annotations` 18・`vm_handlers` 5・`desugar_export` 55・`coverage_export` 3・`random_programs` 7・`call_allocations` 3・`refinement_domains` 21 が passed（0 failed） |

### 4.1 確保（`call_allocations`）

`--nocapture` の出力:

```text
5000 constants, 1000 diagnostics: 1.35641175s, 267836731 allocated bytes
20000 constants: 8.803630333s, 507867670 allocated bytes
```

繰り返しの診断の試験の確保は 267,836,731 バイトで、取り込み前の 267,838,779 バイトから 2,048 バイト減った（上限 268,435,456 バイト）。篩を一つも持たない `match` にはスロットも事実も作らない。最後の腕の除外は後の腕が無いので作らない。

## 5. test-audit の作成時の関門（四つの問い）

1. **どの観察可能な振る舞い・不変条件・独立した契約を守るか。**
   - `handler_clause_dependent_parameters_are_closed`: ハンドラの節の引数の型が前の引数を読むとき、節の本体の義務が開いた番号を残さず、Lean の受理（`h01`・`h03`・`h04`・`h07`・`h08`・`h22`）と拒否（`h02`・`h06`・`h09`）を終了状態 3 にせずに返す契約（`HasClausesQ.cons` の `sg.context Γ t ε`）。
   - `unrelated_branch_facts_do_not_exhaust_obligations`: 関係の無い枝の事実を判定の前提にしない契約（証明の手数）。
   - `arm_exclusions_do_not_grow_quadratically`: 前の腕の除外を腕ごとに写さずに鎖に積む契約（腕の数に対する確保と手数）。
   - `range_variables_are_shown_by_name`: 診断の範囲変数を宣言の名前で表示する契約（02-10）。
   - `narrowed_unreachable_branches_stop`: 篩で網羅と判定した `match` の行の無い枝に値が届いたら、定数・長さの分岐でも `Stop::Internal` で止まる契約（02-08「実行の手順」の「panic 境界」）。
2. **どんな現実的な退行で失敗するか。** 節の引数を `Bound` のまま文脈へ積む変更、前提を絞らずに全ての事実を渡す変更、除外を腕ごとに写す変更、`range_variable` を表示に戻す変更、定数・長さの行の無い枝を隣の枝で埋める変更で失敗する。
3. **既存の試験がその失敗を捕まえないのはなぜか。** 既存のハンドラの試験は依存する節の引数と名前の無い引数を組み合わせていなかった。`.31` の腕の事実の試験は 2 腕で、事実の文脈を読むだけで、400 腕の手数・確保を見ていなかった。範囲変数の表示は診断の文だけを確かめる試験が無かった。判定の木の試験は行の無い枝の形だけを見て、コード生成の実行の止まり方を見ていなかった。似た契約は表の形の試験（`handler_...`・`range_...`）にまとめ、退行テストを層ごとに繰り返さない。
4. **本番のコードにテストのためだけの差し込み口を要するか。** 要さない。`check_files`・`pipeline`・`codegen` の既存の入口だけを使う。`narrowed_unreachable_branches_stop` は判定の木の段が作る止まる枝をコード生成の入力に置くが、公開の範囲は広げていない。

## 6. 共通の指示の 9（`git diff` の grep）

`git diff fe0f2183acdb90aae7cbc4991dca87725999af55 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'` の出力:

```text
+    let mut lower = crate::ir::decision::lower_program(&core).unwrap();
+        .expect("main definition");
+    let p = codegen(&lower, Arc::new(load.sources)).unwrap();
+    vm.start_main().unwrap();
```

四つとも `crates/benitoite/src/bytecode/codegen/tests.rs` の試験のモジュールの中であり、本番のコードの行は無い。`as` の数値の変換と `equal(` の追加は無い。

## 7. 計画からのずれと申し送り

1. **`TyNames` の欄の追加に伴う表示の呼び出し元の補い。** 所見3 のために `TyNames` に `range_params` を足した。`TyNames` を組み立てる 19 箇所（`src/` の表示の呼び出し元、`tests/scope_annotations.rs`、`examples/` の 2 本）に `range_params: &[]` を足した。表示の意味は変えず、範囲の名前を渡すのは `Body` の表示の経路（`show_type_qualified`・義務の不一致の診断・`solve.rs` の `Failure.Fail`）と `effect_name` だけである。単位の「触るファイル」の外へ出た。
2. **判定の木の下位のファイル。** 所見6 で `Tree::Length` の辺を `Option` にしたため、`src/ir/decision/arena.rs`（辺の走査）と `src/ir/decision/rows.rs`（行照合の木の組み立て）も直した。どちらも `src/ir/decision.rs` の下位のモジュールで、公開の signature は変えていない。
3. **記録する文脈の上限。** `RefineOutcome.ctx` は全節を記録すると腕の数の二乗で確保される。16 節以下の鎖は全節のままにし、それを超える鎖は判定に使った閉包の節だけを記録する（`RECORDED_CONTEXT_LIMIT`）。判定は記録を使わず、絞った前提で受理できないときは全節の前提で試し直す。既存の腕の事実の試験（`match_arm_facts_follow_lean` など）は 2 腕で 16 節以下なので、記録の形は変わらない。出力の文脈を読む本番の利用者は無い。この上限は .39 の二相化で見直してよい。
4. **短い文脈では絞らない。** 判定の前提を絞るのは、関係の無い事実が多いときの証明の手数の節約である。16 節以下の文脈は全節で判定する（`NARROW_CONTEXT_THRESHOLD`）。絞る前の受理を落とさず、狭い文脈を作り直す確保も払わない。
5. **最後の腕の除外を作らない。** 最後の腕の除外は後の腕の文脈に入らないので作らない。確保を減らし、受理は変えない。
6. **名前の無い節の引数の値。** 節の引数のうち名前を持たないもの（`_`）は局所に束縛できない。前の引数を読む型を閉じるために、節のノードを `call` とする `ValueCtxEntry::Arg`（`ArgSlot`）を値の項にする。`ValueCtxEntry` の構成子は変えていない（signatures.md 第2節の「構成子は変えない」を守る）。`p/h09` はこの形で E0474 になる。
7. **残る範囲変数の表示。** `Ty::show` の中の節に固有の剛な範囲変数（`RangeIndex::Clause`）は、依然として `[rvar n]` を出す。効果の名前は `range_index_suffix` で節の宣言の名前を出すが、型の表示の `TyNames` は関数の範囲パラメータだけを渡す。探りの中に節の範囲変数を型の表示に出す入力は無かった。必要なら節の範囲の名前を `TyNames` へ渡す形を .39 で足す。
8. **Lean より狭い点。** この単位で新しく狭めた受理は無い。前提の絞りは、絞った前提で受理できないときに全節で試し直すので、絞る前の受理（`rv-d-probes/p13` の矛盾する腕）を落とさない。`.39` へ回した既知の狭さ（注釈の無い束縛とパターンの変数を比べた条件の事実、`[n, idT(n)]`、型引数の中の篩付きのリストのパターン、長さの篩を満たさないリストの式など）は変えていない。
9. **性能の残り。** 群 C の後の性能の入力 `http64`・`http256`・`classes300`・`range256` はこの worktree に無いため測っていない。取りまとめの確かめに回す。`perf/ctor_400.bnt`（各腕で `a + 1`）は取り込み前 2.69 秒・この版 2.57 秒で、この単位の対象ではないが、大きくは変わっていない。
10. **解く段の順序は変えていない。** `pending_join`・`decide_joins`・`awaiting_calls` は触っていない。`r10b.25/`〜`r10b.30/` の探りの結果は、上の 9 件の終了状態の解消と範囲の表示の文以外に変わっていない。
11. **試験の追加。** 完了条件の五つに加えて、全節の再試行が矛盾する腕の事実の受理を落とさないことを `contradictory_arm_facts_preserve_acceptance` で確かめた（`rv-d-probes/p13` と同じ形）。受理の行を足した表ではないので、同じ表への拒否の行の追加は要らない。
12. **.37 と共有するもの。** `crates/benitoite/tests/refinement_domains.rs` とゴールデンの期待は触っていない。この単位で期待が変わる行は無い（881 入力の終了状態・符号の比較で、受理・拒否・符号の変化は所見1の 9 件だけで、どれも Lean の規則に沿う）。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果（`ab6b32a9e`）に、san_benito の .37・.38 を合わせたもの（`241d5dc38`。衝突は無かった）である。差し戻しは無い。
- RV-R10b.E の所見 1・2・3・6 は閉じたと判断した。処置の確認のレビューは頼まず、取りまとめの探りで閉じる（群 D の .28b と同じ扱い）。
  - 所見 1: `rv-e-probes/p/` の `h01`・`h03`・`h04`・`h07`・`h08`・`h22` は受理、`h02`・`h06`・`h09` は E0474 になり、終了状態 3 は無くなった。取りまとめの探り（[probes/](probes/) の `c-k*`）で、節の引数の名前を入れ替えた形（`case put(m, k)`。`c-k01` は E0474、`c-k02` は受理し `run` で契約を破らない）と、依存する結果型の `resume`（`resume(k)` は E0474、`resume(k + 1)` は受理。`c-k03`・`c-k05`）を確かめた。
  - 所見 2: `perf/elifp_70`・`elifp_100`・`nestp_70`・`ctor1_400` は、.34 の版の E0475 から受理に戻った。時間（debug、各 3 回の最小）は `ctor1_400` 1.855→0.481 秒、`elifp_100` 0.333→0.147 秒である。前提の絞りは、16 節を超える鎖で閉包に絞り、証明できなければ全ての節で試し直すので、受理を落とさない。矛盾から受理する `rv-d-probes/p13` は受理のままだった。
  - 所見 3: `p/s05`・`s08`・`s12` の診断は `File.Read[R]` と表示する。
  - 所見 6: `bytecode::codegen::tests::narrowed_unreachable_branches_stop` で確かめた。
- 探り 1,490 本（群 C〜E のレビューの探り、.24〜.34・.28a・.28c の探り）を .34 の取り込みの後の版と比べた。終了状態が変わったのは、所見 1 の 9 本だけだった。反例の台本は `misses=0` である。
- Lean より狭い点として、効果の操作の呼び出しの結果を注釈なしで束縛すると依存する結果型の事実が使えない形（`c-k04`。`get(k: 5)` の結果 `r` で `need(n: r - 5)` が E0474）を見つけた。.34 では終了 3 だった形で、退行ではない。.39 の一覧に載せる。
- 性能は、debug の実行ファイルで各 3 回の最小を .34 の取り込みの後と比べ、同程度だった（http64 0.157→0.157、http256 0.273→0.283、classes300 0.261→0.268、range256 0.284→0.283、`wide_arms` 0.211→0.186 秒）。
- `call_allocations` の繰り返しの診断の試験は 267,836,731 バイトである（第6節）。
- work は Lean の作業木で `scripts/check.sh --level work --base 2b4af626767e88a7856a49dd4014c646cc2a994e --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` に 13 の `--test`（`call_allocations`・`refinement_domains`・`skill_docs` を含む）を付けて実行し、終了 0（外側の時間 499 秒、lib 1,932 件、release_stack 10 件）だった。判定の木とコード生成を変えたので release_stack を加えた。
