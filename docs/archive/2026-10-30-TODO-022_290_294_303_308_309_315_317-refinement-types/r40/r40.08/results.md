# R40.08 の結果

2026-11-19。担当は Claude（Opus 5.5）である。作業場所は `<repo>` の worktree、枝は `m014/r40.08`、基準（B_WORK）は `0c5fa44b574cb9b72532d9c3641555cc133ee857` である。git の書き込み操作はしていない（変更は作業木に未コミットで残す）。外側の時間は約 55 分（17:05 頃〜18:00 頃。開始は作業の一時ファイルの時刻からの見積もり）と、取りまとめの判断を受けた続き（17:58 頃〜18:20 頃）である。

`List.map`・`filter` と非公開の `mapFrom`・`filterFrom` を、L40 の本体の字面（head と tail で残りを辿る）と signatures.md 第2.1節の精密な署名にした。完了条件の試験を足し、すべて通った。最初の報告の時点では lib の既存の試験 `typeck::tests::return_call_keeps_argument_position_diagnostics` が診断の位置の変化で落ちていた。取りまとめの判断（下の「取りまとめの判断と続き」）に従い、原因を突き止め、受理と拒否を変えずに位置を元へ戻す直しを型検査に入れた。期待は書き換えていない。

## P1 の読み取り

- Lean の実入口の参照先: `L/StandardModelComposedRows.lean` 401〜402 行の `"List.map" => some .b103`・`"List.mapFrom" => some .b101`・`"List.filter" => some .b104`・`"List.filterFrom" => some .b102`。各本体は `StandardModelListBodies.lean` の `StandardModelPreciseList`（448 行〜）の `publicDefinition filter`・`fromDefinition filter` であり（1232〜1235 行）、`list_bodies_typed_of`（1298 行）で WellTyped が示されている。
- tel（461〜470 行）: `fromTel filter` は `xs : List[T]`、`f`（又は `p`）`: .fn ["value"] [.tvar 0] (U か Boolean) (Eff.row 0)`、`rest : List[T]`、`acc : List[out]{invariant (.var 0) (.var 1) (.var 3)}`（map は `L(acc) + L(rest) = L(xs)`、filter は `<=`）、結果 `List[out]{relation (L (.var 0)) (L (.var 4))}`、効果 `Eff.row 0`。`publicTel filter` は結果 `List[out]{relation (L (.var 0)) (L (.var 2))}`。処理系の宣言（signatures.md 第2.1節と同じ字面）はこれと同じ番号の述語に写り、`list_map_filter_signatures_match_lean` が構造の等号で確かめる。
- 本体（472〜499 行）: `fromBody` は head(rest) の None で acc、Some(x) で callback を一度束縛してから tail(rest)、tail の None で acc、Some(ys) で append して再帰（filter は keep が真のときだけ append）。`publicBody` は `fromName filter` を `[xs, f, xs, []]` で呼ぶ。`List.bnt` の本体は L40 の申し送りの字面と同じであり、Lean の本体とも番号の上で一致することを読んだ。
- 交換の入口は header を `trustedFuns` として信頼する（N12）。処理系の header と Lean の宣言の一致は、`list_map_filter_signatures_match_lean` と、交換の書き出しの `named::export_refined_stdlib_header_and_builtin`・`export_refined_positions_are_covered`（Lean の `mapJson` の `fn:103` の header の字面との照合。下の追随で実際の標準の Scheme で通すようにした）で確かめる。
- 受理の行の Lean の根拠: `Exchange/StandardRefinedEntryExamples.lean` の `#guard ... checkProgramAccepted ... mapJson`（受理）・`#guard claimRejected mapBeyondJson`（拒否）、`Exchange/UserRefinedEntryExamples.lean` の `#guard rejected lengthMapJson`・`#guard rejected lengthMapLocalJson`（224〜225 行）。字面を正とし、Lean のビルドと `#guard` の実行はしていない（依頼の範囲外）。

### 標準の本体の篩の義務は処理系で検査されない（既存の設計）

`mapFrom` の head の None の腕を一時的に `[]` に変えても、共通の指示 9 の四件は通った（写しで戻した）。標準の本体は `Body::new` で `skip_provenance` が真になり（`typeck/context.rs` 301 行）、篩の層と義務を作らない（設計書 02-05「篩の義務の生成」は利用者のモジュールで義務を保存すると定める）。したがって四件は本体の芯の型付けだけを確かめ、本体が精密な署名を満たすことの保証は Lean の `list_bodies_typed_of` による。処理系の側の根拠を補うため、同じ本体の字面を利用者の定義に写して検査する試験 `list_map_filter_bodies_check_as_user_definitions` を足した（下の表）。

## 変えたファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/List.bnt` | `map`・`mapFrom`・`filter`・`filterFrom` の署名と本体（引数 `i` を `rest` に） |
| `crates/benitoite/skill/references/stdlib/List.md` | `cargo run -p benitoite --example gen_skill` で作り直した（`map`・`filter` の署名の二行）。`src/cli/tools/skill/bundle.rs` も書き出されたが差分は無い |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `list_map_filter_signatures_match_lean` と、下の 6 を守る `refined_result_calls_keep_argument_position_diagnostics` を追加 |
| `crates/benitoite/tests/runtime_builtins.rs` | `list_map_filter_callbacks_run_once_in_order` を追加 |
| `crates/benitoite/tests/refinement_domains.rs` | `o140_higher_order_contracts` に 6 行、`list_map_filter_precise_results`（10 行）と `list_map_filter_bodies_check_as_user_definitions`（5 行）を追加 |
| `crates/benitoite/src/prelude/stdlib/Map.bnt`・`Set.bnt`・`NonEmptyList.bnt` | 触るファイルの外。下の 1 |
| `crates/benitoite/src/typeck/context.rs` | 触るファイルの外。下の 2（取りまとめが受け入れた） |
| `crates/benitoite/src/typeck/solve.rs`・`calls.rs` | 触るファイルの外。下の 6（取りまとめの判断 3 による直し） |
| `crates/benitoite/testdata/names/prelude_only_hidden.diag.json` | 触るファイルの外。下の 3 |
| `crates/benitoite/tests/desugar_export/exchange.rs`・`named.rs`・`tests/desugar_export.rs` | 触るファイルの外。下の 4（取りまとめが受け入れた） |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 触るファイルの外。下の 5 |
| 本ファイル（新規） | 記録 |

### 触るファイルの外の変更（追随）

受理の規則・公開の API は変えていない。

1. **標準の本体の注釈（取りまとめの方針の「標準の本体の厳しい等しさ」）**: 宣言の変更の後、四件のうち三件が五か所の E0401（`expected List[_], found List[...]`、注記 `argument 0 must match the parameter type`）で落ちた。精密な結果を、型引数の推論のある呼び出しへ直接渡す箇所である。束縛の注釈で結果の長さの篩を忘れる形に直し、理由のコメント（設計書 02-05「制約の解決」）を置いた。落とすのは事実だけで、義務は落としていない（どの本体も長さの関係を使わない）。

   | 箇所 | 直し |
   |---|---|
   | `Map.bnt` の `map`（48 行） | `bind pairs: List[Pair[K, U]] <- List.map(...)`、`return fromList(pairs)` |
   | `Map.bnt` の `filter`（53 行） | `bind selected: List[Pair[K, V]] <- List.filter(...)`、`return fromList(selected)` |
   | `Set.bnt` の `map`（45 行） | `bind values: List[U] <- List.map(...)`、`return fromList(values)` |
   | `Set.bnt` の `filter`（50 行） | `bind selected: List[T] <- List.filter(...)`、`return fromList(selected)` |
   | `NonEmptyList.bnt` の `map`（61 行） | `bind tail: List[U] <- List.map(...)`（構成子 `NonEmptyList` の型引数のため） |

   評価の順と効果は変わらない（`List.map` の後に `fromList`）。Map・Set の本体は R40.10、NonEmptyList.map は R40.14 が書き換える予定である。

2. **`typeck/context.rs` の `finish_refine_obligations`**: golden の `testdata/handlers/f1-nofail-builtin-value.bnt` が、期待の E0515（終了 2）から処理系の内部エラー `refine obligation has an unresolved type`（終了 3）に変わった。入力は `List.map` を関数値として注釈の付いた束縛へ置く形で、効果の誤り（E0515）の後、義務の行き先が誤りの型（`Error`）になり、出どころの `List.map` の型に型変数が未確定のまま残っていた（一時的な出力で、その時点の本体の診断に E0515 があることを確かめた）。設計書 02-05「誤りの報告と検査の継続」は、誤りの型を含む制約では変数を誤りの型にしないと定めるので、この形では未確定の型変数が残りうる。直しは、未確定の型の分岐で「義務の型が誤りの型を含み、同じ本体で誤りを報告済み」のときだけ内部エラーを重ねない（23 行の差分）。この義務を判定しないのは従来どおり（従来も内部エラーの後に `continue` していた）で、受理は広がらない（誤りを報告済みのプログラムである）。誤りの無い未確定の型（下の「残った問題」の 1）は従来どおり内部エラーにする。直した後、golden は通った。**取りまとめが受け入れた**（2026-11-19。義務を判定しない点は従来と同じで、受理を広げず、誤りを報告済みのときだけ内部エラーを重ねないため）。
3. **`testdata/names/prelude_only_hidden.diag.json`**: golden の期待の `<benitoite>/List.bnt` の `mapFrom` の位置 `offset` 2600・2607 を 2642・2649 にした。`map` の行が 42 バイト伸びたためで、行と桁（71 行 10〜17 桁）と診断の内容は変わらない。直した後の `List.bnt` で `mapFrom` の位置（2642、71 行 10 桁）を数えて確かめた。
4. **交換の書き出しの試験**: `desugar_export` の全件で三件が落ちた。どれも R40.35a〜.35c が「`List.map` の標準の宣言はまだ篩を持たない」ことを前提に置いた足場である。書き出しの出力（header・組込みの表・材料）は変えていない。
   - `exchange.rs` の `named_stdlib_declarations`: `assert_eq!(core.schemes.get(d.binding), Some(scheme))` が落ちた（`named::standard_library_calls_require_named_arguments` など）。脱糖の `Program.schemes` は篩を消した型を持つ（`ir::desugar` の `erase_scheme`）ので、篩の無い標準の関数でだけ成り立っていた。篩を消した両辺の比較にした。header は従来どおり篩を持つ型検査の Scheme から書き出す。
   - `named.rs` の `export_refined_stdlib_header_and_builtin` と `desugar_export.rs` の `export_refined_positions_are_covered`: `List.map` の Scheme に Lean の述語を重ねる前の `assert_ne!(scheme.ret, refined)`（まだ精密でないことの確かめ）が落ちた。`List.head` の行と同じく、実際の Scheme が `mapJson` の述語を既に持つことを `assert_eq!` で確かめる形にし、差し込み（`decl_types`・`core.schemes` の書き換え）を除いた。照合する Lean の字面と書き出しの比較は変えていない。古くなったコメント（「検査済みの表を書き換えた写し」）を直し、使わなくなった `mut` を外した。
   - `export_refined_positions_are_covered` の区間の材料: `.mapped`（`return List.map(xs: xs, f: f)`）が `outside: ["dependent function type"]` になった。精密な `List.map` の結果が引数 `xs` を読むためで、同じ試験が `.first`（精密な `List.head`）に既に置いている、依存する関数値の型を版の外とする既存の境界（R50 に残す形。J-R40-15 の案 A）と同じ理由である。期待の列に `.mapped` を足した（R40.07 の区間の manifest の 19 → 21 と同じ種類の追随）。
   - この 4 の三つ（`erase_scheme` の両辺の比較、`assert_ne!` を `assert_eq!` へ、`.mapped` を既存の境界の行として足す）は**取りまとめが受け入れた**（2026-11-19）。
5. **`typeck/tests/refine_check.rs` の `list_rest_pattern_enters_context`**: 補助 `local_binding(&resolved, "rest")` が全モジュールから名前 `rest` の最初の局所を拾い、新しい `mapFrom`・`filterFrom` の引数 `rest` を拾って落ちた（標準のソースを基準に戻すと通ることを確かめた）。この試験だけ、標準のモジュール（Prelude・Stdlib）の外の束縛に限って引く形にした。期待は変えていない。
6. **`typeck/solve.rs`・`typeck/calls.rs`（取りまとめの判断 3 による直し）**: 下の「取りまとめの判断と続き」の 3。待たせた期待型の位置の流れの行き先が単純な型なら、呼び出しを解くときに引数の流れより先に結果型の芯を行き先へ合わせる。受理と拒否は変えず、診断の位置だけを基準の版の順に戻す。

## 完了条件

存在の確認（`cargo test -q -p benitoite --lib -- --list`、各統合ターゲットの `-- --list` の出力の該当行）:

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::list_map_filter_signatures_match_lean: test
list_map_filter_callbacks_run_once_in_order: test
list_map_filter_bodies_check_as_user_definitions: test
list_map_filter_precise_results: test
o140_higher_order_contracts: test
export_interval_identity: test
export_interval_manifest: test
export_refined_positions_are_covered: test
named::export_refined_stdlib_header_and_builtin: test
named::standard_library_calls_require_named_arguments: test
```

成功の確認（最後の状態で `--exact` で一件ずつ実行）:

| 項目 | コマンド | 出力 |
|---|---|---|
| 共通の指示 9 の 1 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2137 filtered out; finished in 0.47s` |
| 共通の指示 9 の 2 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2137 filtered out; finished in 0.57s` |
| 共通の指示 9 の 3 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2137 filtered out; finished in 0.07s` |
| 共通の指示 9 の 4 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2137 filtered out; finished in 0.13s` |
| b101〜b104 の tel との構造の等号 | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::list_map_filter_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2137 filtered out; finished in 0.11s` |
| 実行の順・回数・Fail・長さ 0・1・3・長さ 1,000 | `cargo test -p benitoite --test runtime_builtins -- --exact list_map_filter_callbacks_run_once_in_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 5.35s` |
| 同、gc-stress の構成（長さ 100） | `cargo test -p benitoite --features gc-stress --test runtime_builtins -- --exact list_map_filter_callbacks_run_once_in_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 0.50s`（ビルドを含む外側 38 秒） |
| 長さの受理と拒否、第10節の行14・行18 | `cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 1.38s` |
| 逆変の探り、第10節の行1・行2 | `cargo test -p benitoite --test refinement_domains -- --exact o140_higher_order_contracts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.92s` |
| 本体を利用者の定義に写した形 | `cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_bodies_check_as_user_definitions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.71s` |
| 既存の交換試験（List.map の宣言の書き出し） | `cargo test -p benitoite --test desugar_export -- --exact named::standard_library_calls_require_named_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.30s` |
| 既存の交換試験（区間、生成器の List.map） | `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 7.46s` |
| 同 | `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 12.40s` |
| 交換の書き出しの全件（共通の指示 14） | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.53s` |

`desugar_export` の ignored の 1 件は既存の `export_desugar_corpus`（`scripts/check-formal.sh` が走らせる）である。区間の二試験は manifest の件数を変えずに通った（生成器の入力の `List.map` の材料の除外は増えなかった）。

### 行の中身と Lean の根拠

`list_map_filter_precise_results`:

| 行 | 形 | 期待 | Lean |
|---|---|---|---|
| map の長さ | `return List.map(xs: xs, f: f)` を `L(r) = L(xs)` の結果型へ | 受理 | `#guard ... checkProgramAccepted ... mapJson`（同じ入力）、`E_CallDirectValues` |
| map の +1 | 同じ式を `L(r) = L(xs) + 1` へ | E0474 | `#guard claimRejected mapBeyondJson`（同じ入力） |
| filter の等号 | `return List.filter(xs: xs, p: p)` を `L(r) = L(xs)` へ | E0474 | `publicTel true`（b104）は `<=` だけ |
| filter の ≤ | 同じ式を `L(r) <= L(xs)` へ | 受理 | `publicTel true`、mapJson と同じ経路 |
| 局所を挟む map | `bind ys <- List.map(...)`、`return ys` | 受理 | `E_CallDirectValues` の結果の型の流れ。**同じ入力の Lean の `#guard` は無い**（申し送り） |
| 引数の篩が xs を参照（逆変の位置） | `k: function(ys: List[Integer]{v \| L(v) = L(xs)}) -> Integer` へ `k(ys: List.map(xs: xs, f: f))` | 受理 | 同じ述語の包含 |
| 同、filter | `k(ys: List.filter(xs: xs, p: p))` | E0474 | `<=` から `=` は出ない |
| 第10節の行14 | `bind r <- Reference.new(value: List.map(xs: xs, f: g))` の後に `Reference.set(reference: r, value: [])` | 受理 | `CheckArguments.head`・`Ty.LeQ.forget`・`TypeArgsLe.invariant_cons`（行13 と同じ） |
| 第10節の行18（値でない引数） | `bind n <- List.length(xs: List.map(xs: xs, f: f))` を `v = L(xs)` の結果型へ | E0474 | `#guard rejected lengthMapJson`（同じ入力） |
| 第10節の行18（局所を挟む） | `bind m: List[Integer]{v \| L(v) = L(xs)} <- List.map(...)`、`bind n: Integer{v \| v = L(m)} <- List.length(xs: m)`、`return n` | E0474 | `#guard rejected lengthMapLocalJson`（同じ入力。Lean の側の原因は r40-l.11c で未分析） |

行18 の二行は、処理系と Lean の判断が一致した（処理系だけが受理する形は無かったので、停止条件には当たらない）。ただし処理系が断る理由は、今の `List.length` に結果の篩が無いこと（R40.01b の範囲）であり、Lean の理由と同じとは限らない（申し送り）。

`o140_higher_order_contracts` に足した行（F3 の `TelClosure.apply`・`Ty.LeQ` の反変。`StandardModelPreciseList.callback`）:

| 行 | 形 | 期待 |
|---|---|---|
| 第10節の行1 | `xs: List[Integer]` に `g: function(value: Integer{v \| 0 <= v}) -> Integer` を `List.map(xs: xs, f: g)` | E0474 |
| 第10節の行2 | `xs: List[Integer{v \| 0 <= v}]` に同じ `g` | 受理 |
| 行1 の filter | `p: function(value: Integer{v \| 0 <= v}) -> Boolean` を `List.filter` へ | E0474 |
| 行2 の filter | 要素が `Integer{v \| 0 <= v}` | 受理 |
| スロットを参照する引数の篩 | `n: Integer`、`xs: List[Integer{v \| v < n}]`、`g: function(value: Integer{v \| v < n}) -> Integer` | 受理 |
| 同の対照 | `g: function(value: Integer{v \| v < n - 1}) -> Integer` | E0474 |

`list_map_filter_bodies_check_as_user_definitions`（`StandardModelPreciseList.fromBody`・`fromTel` の字面を `copyMapFrom`・`copyFilterFrom` として利用者のモジュールに写す）:

| 行 | 形 | 期待 | 根拠 |
|---|---|---|---|
| 二つの From の本体 | 字面どおり | 受理 | b101・b102 の WellTyped（`headPredicate`・`tailPredicate`・`appendPredicate` の事実を使う） |
| 公開の本体 | `copyMap` が `copyMapFrom(xs: xs, f: f, rest: xs, acc: [])` を呼ぶ | `Narrow`（E0474） | b103 の publicBody。Lean は List の式に長さを与えるが、今の処理系は与えない（O131 の既存の `Narrow` の行と同じ狭さ。.39） |
| tail の None で append | `case Option.None -> List.append(xs: acc, x: y)` | E0474 | tail の None は `L(rest) = 0` だけを与える |
| callback の結果を捨てる | `acc: acc` で再帰 | **E0475** | 偽の主張で Lean は断る。処理系は変えた引数の位置で反例を示せず、段数の上限で決められないとして断る |
| 要素を二度足す（filter） | `append(append(acc, x), x)` | E0474 | 不変条件 `L(acc) + L(rest) <= L(xs)` が崩れる |

head の None の腕で `rest` を返す誤りも試したが、`List[T]` と `List[U]` の違いで E0401 になり長さの検査を見ないので、行にしなかった。head の None の腕の事実は、受理の行が `acc` を返すことで使う。

### 試験が空振りでないことの確かめ

`List.bnt` を一時的に変え（ファイルの写しで戻し、git は使っていない）、次が落ちることを確かめてから戻した。

| 一時的な変更 | 落ちた試験 |
|---|---|
| `map`・`filter` の結果型を篩の無い `List[U]`・`List[T]` に戻す | `list_map_filter_signatures_match_lean`、`list_map_filter_precise_results`（`map result has the length of xs: expected acceptance`） |
| `mapFrom` で callback を二度呼ぶ | `list_map_filter_callbacks_run_once_in_order`（`count 1, Direct: ... main_error: Some("map order, count or result")`） |
| `filterFrom` で `if keep or true then` | 同（`count 3, Direct: ... Some("filter order, count or result")`） |
| `mapFrom` の head の None の腕を `[]` | 共通の指示 9 の四件は**通った**（上の「標準の本体の篩の義務は処理系で検査されない」） |

## 途中の検査と局所の検査

| コマンド | 終了 | 結果の行 |
|---|---|---|
| `cargo test -p benitoite --test runtime_builtins` | 0 | `test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.56s` |
| `cargo test -p benitoite --lib -- typeck::tests::refinement` | 0 | `test result: ok. 128 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 8.05s` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.76s` |
| `cargo build -p benitoite --all-targets` | 0 | 警告なし（直しの後にもやり直した） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（直しの後にもやり直した） |
| `cargo fmt --all -- --check` | 0 | 一度目は `runtime_builtins.rs` に、直しの後は `refinement.rs` などに差があり、どちらも `cargo fmt --all` で直して確かめ直した |
| `cargo test -p benitoite --lib`（最初の報告の時点） | 101 | `test result: FAILED. 2104 passed; 1 failed; 33 ignored; 0 measured; 0 filtered out; finished in 255.90s`。失敗は `typeck::tests::return_call_keeps_argument_position_diagnostics` の一件だけだった |
| `cargo test -p benitoite --lib`（取りまとめの判断 3 の直しの後。最後の状態） | 0 | `test result: ok. 2106 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 125.19s`。sandbox の既知の失敗とされる `runtime::io::http::tests` の 6 件は、この環境では通った |
| `cargo test -p benitoite --test refinement_domains`（直しの後） | 0 | `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.37s` |
| `cargo test -p benitoite --test desugar_export`（直しの後） | 0 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.18s` |
| `cargo test -p benitoite --test golden`（直しの後） | 0 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 85.05s` |
| `cargo test -p benitoite --test runtime_builtins`（直しの後） | 0 | `test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.69s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refined_result_calls_keep_argument_position_diagnostics` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 1.00s`（`--list` に `typeck::tests::refinement::refined_result_calls_keep_argument_position_diagnostics: test`） |
| `cargo test -p benitoite --lib -- --exact typeck::tests::return_call_keeps_argument_position_diagnostics` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.45s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::list_rest_pattern_enters_context` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.23s` |

追随の確かめとして、`cargo test -p benitoite --no-fail-fast --test refinement_domains --test stdlib_doc_examples --test skill_examples --test skill_docs --test spec_examples --test reference_examples --test scoped_calls --test checked_args --test named_arguments --test scope_annotations --test golden --test runtime_builtins` を走らせた。golden 以外はすべて通り、golden は上の追随 2・3 の後に `cargo test -p benitoite --test golden` で `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 84.01s` になった。文書の例は変えていないので `stdlib_doc_examples` の件数の表は変えていない（`test result: ok. 1 passed`）。checks.md 第9節の台本（`r10b/sweep/`）の入力に `List.map`・`List.filter` を使うものは無かった。checks.md 第2節の work は走らせていない（取りまとめの担当）。

## 取りまとめの判断と続き

最初の報告の後、取りまとめから次の判断を受けた（2026-11-19）。

1. `context.rs` の `finish_refine_obligations` の変更（追随 2）は受け入れる。
2. 交換の書き出しの試験の追随（追随 4）も受け入れる。
3. `return_call_keeps_argument_position_diagnostics` の位置の退行は、期待の書き換えや入力の差し替えを先にしない。型検査の原因を調べ、受理と拒否を変えずに位置を戻せるなら直す（上限 60 分）。
4. 下の「残った問題」の 1 は、基準の版で再現するかだけを確かめる。

### 3 の原因

- 試験の行: `function j(xs: List[Integer]) -> List[String]` の `return List.map(xs: xs, f: lambda(value) return value + 1 end lambda)` に、E0401 を 2 行 50 桁（lambda の中の `value + 1`）に期待する。直す前は E0401 が呼び出し全体（2 行 9 桁、注記 `the returned value must match the declared return type`）に出ていた。拒否であることと符号は同じで、位置だけが変わっていた。
- 同じ位置の変化は、次の場合にも起きていた。
  - 利用者の関数に篩を持つ結果型を付けた場合（引数を参照する `L(r) = L(xs)` でも、参照しない `0 <= L(r)` でも）。
  - 束縛の注釈（`bind ys: List[String] <- List.map(...)`）。

  基準の版でも、篩を持つ結果型の利用者の関数では同じだった。既存の性質を `List.map` が受け継いだものである。
- 仕組み: `Solver::solve`（`typeck/solve.rs`）は、篩を持ちうる結果の呼び出し（`PendingCall::result_may_be_refined`）の結果を出どころとする期待型の位置の流れ（`return`・束縛の注釈）を `awaiting_calls` に回し、呼び出しを全て解いた後で解く。これは R10b.16b で入った扱いで、期待型の位置の義務に閉じる前の結果型を比べるためである。
  - 基準の版の `List.map` は篩を持たない。そのため `return` の流れが手順 1（宣言の側の制約を先に解く。設計書 02-05「制約の解決」）で結果の変数を `List[String]` に結ぶ。呼び出しを解くときに `U := String` が決まり、callback の `value + 1` の流れが lambda の中で食い違っていた。`Solver::call_return` の「宣言の側で先に決まった戻り値の型」の扱いも、この順を前提にする。
  - 精密な `List.map` では `return` の流れが待たされる。callback の流れが先に `U := Integer` を決め、最後に `return` の流れが呼び出し全体で食い違っていた。
- 待たせる条件の後半（行き先に篩が無くても、出どころが篩を持ちうる呼び出しの結果なら待たせる）を一時的に外す実験では、型検査の試験が大量に落ちた（すぐ戻した）。待たせること自体は外せない。

### 3 の直し

- 記録: 待たせた流れのうち、次の条件を満たすものについて、結果の変数の根と行き先を `Solver::awaiting_destinations` に記録する（`note_awaiting_destination`）。
  - 宣言の側の理由（`Priority::Declared`）である。
  - 行き先が、篩・関数型・型構成子の変数の適用・Top でない範囲・未確定の変数を持たない。
- 芯を先に合わせる: `calls::resolve_arguments` で、引数の流れより先に `Solver::hint_awaiting_destination` を呼ぶ。宣言の結果型（`expected_ret`）の芯（篩を消した形）を、記録した行き先と `core_equal` で等しくする。
  - 結果の変数そのものは結ばない（篩を持つ結果は従来どおり後で結ぶ）。
  - 食い違いはここで報告せず、待たせた流れが後で同じ両側を比べて報告する（失敗の出どころの記録は `clear_escape` で消す）。
- 受理と拒否を変えない理由:
  - 待たせた流れは、後で第一相で両側の篩を消した芯どうしの `flow` を課す。上の条件の行き先（型構成子と型パラメータだけでできた、範囲が Top の型）への流れの芯は、等しさと同じである。したがって先に等しさを課しても、待たせた流れが課す条件を越えない。
  - 関数型（効果の包含）と範囲（拡大）を持つ行き先は、等しさより広い関係で比べうるので除いた。
  - 基準の版の `call_return` も、宣言の側の型と呼び出し先の結果型を等しさで比べていた。
  - 篩の層と義務は、従来どおり待たせた流れと第三相が扱う。
- 直す前後の比較（同じ作業木で、直しの二か所を一時的に外した版と比べた）:

  | 入力 | 直す前 | 直した後 |
  |---|---|---|
  | `return List.map(...)` を `List[String]` へ（callback が Integer） | E0401、呼び出し全体 | E0401、lambda の中 |
  | 束縛の注釈 `bind ys: List[String] <- List.map(...)` | E0401、呼び出し全体 | E0401、lambda の中 |
  | 篩を持つ結果型の利用者の関数（引数を参照する・しない） | E0401、呼び出し全体 | E0401、lambda の中 |
  | `return List.map(...)` を `Option[String]` へ | E0401、呼び出し全体 | 同じ |
  | 正しい callback（`Integer.toString`） | 受理 | 受理 |
  | `Reference[Integer{v \| 0 < v}]` を返す関数を `Reference[Integer]` へ返す | E0401 | 同じ |

- 新しい試験 `typeck::tests::refinement::refined_result_calls_keep_argument_position_diagnostics` を足した。行は上の表と同じ形の七行で、位置の期待は、指すべき字面（`value + 1` 又は返す式）の開始から試験の中で求める。記録の `insert` を一時的に外すと、この試験と `return_call_keeps_argument_position_diagnostics` の二件が落ちることを確かめてから戻した。

### 4 の結果

`function need[U](xs: List[Integer], acc: List[U]{a | List.length(a) = 0})` に `need(xs: xs, acc: [])` を渡す入力と、`= 1` の入力は、基準の版でも同じ処理系の内部エラー `refine obligation has an unresolved type`（終了 3）になった。直していない。

確かめ方:

1. 作業木の変更のうち関係しうる 5 ファイル（`List.bnt`・`Map.bnt`・`Set.bnt`・`NonEmptyList.bnt`・`typeck/context.rs`）を、`git show 0c5fa44b5:<path>` の写しで一時的に置き換えた（置き換え中の差分が空であることを確かめた）。
2. ビルドして `benitoite check` を実行した。
3. 元に戻した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `list_map_filter_signatures_match_lean` は、標準の実宣言から型検査が作る四つの Scheme が Lean の `publicTel`・`fromTel`（b101〜b104）と構造で一致するという独立の契約を守る。`list_map_filter_callbacks_run_once_in_order` は、callback を先頭から一度ずつ呼び、その結果を使い、keep が偽の要素を落とし、Fail の後に残りを読まないという実行の契約（設計書 03-06「関数を引数にとる関数の共通の規則」）を、二つの実行の方式と長さ 0・1・3・1,000 で守る。`list_map_filter_precise_results` と `o140` の行は、精密な結果の篩が呼び出し側の事実になること、篩が言わない事実を推論しないこと、逆変の位置の受理と拒否、第10節の行1・2・14・18 の判断を守る。`list_map_filter_bodies_check_as_user_definitions` は、Lean の本体の字面が処理系の篩の検査でも精密な署名を満たし、典型的な本体の誤りが断られることを守る。`refined_result_calls_keep_argument_position_diagnostics` は、篩を持ちうる結果の呼び出しを期待型の位置で使うとき、callback の中の誤りを callback の中で報告する診断の位置（設計原則4）と、その直しが受理と拒否を変えないこと（対照の三行）を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言の述語の向き・関係（`=` と `<=`）・引数の番号の誤り、宣言を基の型へ戻すこと（二つが落ちることを確かめた）、本体が callback を二度呼ぶ・keep を無視する（落ちることを確かめた）・Fail の後に進む・結果を捨てる、精密な結果の閉じ方が値でない引数の層を残す退行（行18 の拒否が受理に変わる）、関数型の引数の変性の取り違え（行1・2 と filter の行）。期待型の位置の流れを待たせる順の変更で、行き先の型が引数より先に決まらなくなる退行（記録を外すと落ちることを確かめた）と、先に芯を合わせる範囲を広げすぎて不変の位置の篩を落とす退行（Reference の行）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 共通の指示 9 の四件は標準の本体の芯だけを検査し、篩の義務を作らない（誤った本体でも通ることを確かめた）。既存の `typeck` の Scheme の試験は組込みの表と `List.append` だけを見る。`runtime_builtins` の既存の試験は Map・Set・NonEmptyList の順を見るが、`List.map`・`filter` の Fail の後の停止と filter の keep を直接は見ない（NonEmptyList.map は先頭を別に呼ぶ）。交換の試験は header の字面だけを見て、受理の範囲と実行を見ない。`return_call_keeps_argument_position_diagnostics` は標準の `List.map` の `return` の一行だけで、束縛の注釈と利用者の篩を持つ結果型の関数、直しが受理と拒否を変えない対照を持たない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。公開の入口 `pipeline::check_files`・`check_text`・`run::run_program` と、既存の試験の補助（`check_files`・`list_ty`・`refined_ty`・`var`・`compile`・`environment`・`run_rows`）だけを使う。非公開の `mapFrom` は既存の束縛の表から名前とモジュールで引く。

長さ 1,000 の部分を含めて `list_map_filter_callbacks_run_once_in_order` は 5.35 秒（gc-stress で 0.50 秒）であり、10 秒を超えないので長い試験にしていない。

## 共通の指示 10 の grep

`git diff 0c5fa44b574cb9b72532d9c3641555cc133ee857 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` の出力:

```text
+        let core = super::generate::erase_refinements(&declared).unwrap_or(declared);
+        .unwrap();
+    let map = resolved.stdlib("Benitoite.List.map").unwrap();
+    let list_module = resolved.bindings.get(map).unwrap().module;
+            .unwrap()
+                let span = diagnostic.primary.as_ref().unwrap().span;
+                let position = load.sources.get(span.file).unwrap().line_col(span.start);
+                let offset = source.find(needle).unwrap();
+                    u32::try_from(line).unwrap(),
+                    u32::try_from(column).unwrap(),
```

一行目だけが本番のコード（`typeck/solve.rs` の `hint_awaiting_destination`）である。`erase_refinements` は消す篩が無いときに `None` を返すので、その場合に元の型を使うのは同じ型であり、事実も義務も落とさない（`flow_pair` と同じ書き方）。残りの行は、`src/typeck/tests/refine_check.rs`（追随 5）と `src/typeck/tests/refinement.rs` の試験のモジュールの中にある。`typeck/context.rs` の差分の `continue;` は既存の行で、追加の行ではない。

## 計画からのずれと申し送り

- **触るファイルの外の変更**: 上の 1〜6。2 と 4 は取りまとめが受け入れた。6 は取りまとめの判断 3 による型検査の直しである。
- **位置の直しの範囲**: 先に芯を合わせるのは、`solve` で解く名前付きの引数の呼び出しだけである。生成の時点で解く位置引数の呼び出し（`resolve_eager`）は、待たせた流れの記録より前に解くので、従来どおり呼び出し全体の位置になる。標準の関数は名前付きの引数を要するので、標準の呼び出しには当たらない。行き先が関数型・範囲を持つ形も従来どおりである。
- **行18 の処理系の理由**: 処理系が行18 の二行を断るのは `List.length` に結果の篩が無いため（R40.01b の範囲）である。R40.01b が `List.length` を精密にすると、局所を挟む形（`lengthMapLocalJson` と同じ入力）が処理系だけで受理になる見込みがある（`bind n: Integer{v | v = L(m)} <- List.length(xs: m)` の後に `L(m) = L(xs)` と合わせて推移で導ける）。Lean の `lengthMapLocalJson` の拒否の原因は未分析で、手書きの入力に推移の含意の証明書が無いことが原因である可能性を読んだ（`mapJson`・`appendValueJson` は同一の述語の包含で証明書を要さない）が、確かめていない。R40.01b で行18 の停止条件として確かめることを申し送る。
- **局所を挟む map の受理の行**: `bind ys <- List.map(...)` の後に `return ys` の受理は、Lean の同じ入力の `#guard` が無い（読みによる期待）。`lengthMapLocalJson` の原因が分かるまで、Lean の単位で `#guard` を足して確かめることを申し送る。
- **標準の本体の篩の義務**: 処理系は標準の本体の篩の義務を作らないので、`List.map`・`filter` の本体が精密な署名を満たすことの処理系の側の確かめは、利用者の定義に写した試験だけである。公開の本体の写しは List の式の長さの狭さ（.39）で `Narrow` になる。
- **設計書**: 03-06「List」の表の `List.map`・`List.filter` の型は篩の無い型のままである。設計書の反映は取りまとめの担当なので触っていない。
- **性能**: 本体を `get` による添字の走査から head と tail の走査に変えた。性能の short と確保の回数は取りまとめが群 B の後に測る。

## 残った問題

1. **誤りの無い入力での既存の内部エラー**: `function need[U](xs: List[Integer], acc: List[U]{a | List.length(a) = 1}) -> Unit` に `need(xs: xs, acc: [])` を渡すと（`= 0` でも）、`refine obligation has an unresolved type` の処理系の内部エラーになる（`[]` の要素型 `U` が決まらない）。
   - 基準の版 `0c5fa44b5` でも同じく再現した（上の「4 の結果」）。
   - この単位では直していない（取りまとめは docs/todo の TODO-337 と同じ系統と見ている）。
   - 追随 2 はこの形を黙らせない（誤りを報告済みの本体に限る）。

## 群のレビューの後

2026-11-20、RV-R40.B 軽-1〜3 の処置である。以下は B_WORK `66fdae636b2649fcfe57deedd422aa3517b6c05a` のソースを読んだ判断であり、型検査器の規則は変えていない。

### 局所を挟む List の入力と Lean の例

| 処理系の試験の入力 | 現在の Lean の例 | 対応と限界 |
|---|---|---|
| `bind ys <- List.map(...)` の後に `return ys`（`list_map_filter_precise_results`） | Lean に同じ入力なし | `Exchange/UserRefinedEntryExamples.lean` と `Release/Refinement/Surface/` の例を検索した。`lengthMapLocalCertJson` は map の結果を m に束縛してから `List.length(m)` の結果を返す別の入力である。同じ入力の確認済みとは扱わない |
| map の結果 m を局所へ束縛し、`List.length(m)` の結果を返す | `UserRefinedEntryExamples.lengthMapLocalCertJson` / `lengthMapLocalJson` | R40-L.11e 後は証明書付きで受理、なしで拒否。以前の「拒否の原因は未分析」という申し送りを更新する |
| append の結果を局所へ束縛してから tail を呼び、Some の欄を `same` に渡す | `tailAppendLocalCertJson` / `tailAppendLocalJson` | 証明書付きで受理、なしで拒否。ただし Lean は `same` の呼び出しの代わりに、Some の腕で篩付き `bind u` を置く。近い入力の確認であり、同じ入力の #guard ではない |

最初の行のコメントには「Lean に同じ入力なし」を明記した。後の二行のコメントには確認済みの定義名と形の差、証明書の書き出しは R50 であることを記した。同じ入力のない行の P1 の実入口による確認は残る。

### 失敗した単一化の残りと、由来の記録

`solve.rs::hint_awaiting_destination` の `core_equal` はロールバックをしない。`equal_after_zonk` が型引数を順に比べる途中で結んだ変数は、後の型引数で失敗しても残る。`clear_escape` が消すのは脱出した範囲の診断用の情報だけであり、途中の束縛と由来の情報を取り消す処理ではない。この点で、以前の「失敗の出どころの記録を消す」という説明は広すぎた。

ただし、先に結ぶ各部分は、後で課す同じ宣言の芯どうしの等しさが必要とする部分である。行き先は `plain_destination` が許す、型構成子（範囲は Top）・型パラメータだけの閉じた型である。宣言の結果の芯をその部分へ結べなければ、後の宣言の流れも同じ芯の不一致を持つ。途中の束縛を残して成功する別の型へ選び直す経路はなく、失敗の位置や付随する診断に影響しうることと、誤ったプログラムを受理することは分ける。`core_equal` の根の呼び出しは成功時だけ `record_provenance` を呼ぶが、成功した部分の呼び出しと `bind` の変数の結合は、全体が失敗しても由来を残す。

由来は「診断だけにしか使わない」とは一括りにできない。`solve/provenance.rs::record_provenance` は辺・shape・理由を保持し、`origin_shape`・`origin_declaration` と診断の抑制で読む。一方、層の決定が欄の出どころを読む `solve/layers.rs::finish` の欄の処理が呼ぶ `value_shape` は `value_origin` を通り、値側の記録 `values/value_bindings` と単一化の束縛を辿る。`record_provenance` の `shapes` を値の事実として取り込む処理ではない。成功時にも `hint_awaiting_destination` は `equal` の `layer_state().equal_pair` を呼ばず、消した篩から新しい層・義務・値の文脈を作らない。元の呼び出しと待たせた流れの層の記録・第三相の義務は残る。ソースのこの経路から、由来の追加を根拠に篩の証明を省く問題は認めなかった。あらゆるエラー回復時の診断の個数まで不変と証明したものではない。

### 結果の範囲変数と、引数の関数型の反変の位置

宣言の範囲変数（`RangeIndex::var`）は、通常の型変数 `ITy::Var` と別である。`core_equal` は `ITy::Con` の範囲の添字を `ix == iy` で比較し、範囲変数そのものを Top へ単一化する機能を持たない。

利用者の範囲付きの関数では、`calls.rs::collect_user_ranges` が宣言の引数と実引数を先に照合する。`collect_range_indices` は引数の関数型の引数・結果・効果の中も辿るので、反変の位置に現れる範囲変数も候補に含む。未解決の引数から候補が来る間は `range_input_pending` が結果の期待型による固定を待たせる。`user_call_ranges` が許容性を検査し、`user_instantiated_function` が同じ候補を引数と結果へ具体化した後で、`resolve_arguments` が `hint_awaiting_destination` を呼ぶ。準備の判定も `collect_user_ranges` の解決を条件とする。

したがって、指摘された共有の範囲変数を、このヒントが引数の関数型の検査より先に結果だけから Top へ決める経路はない。具体化後の結果の添字が Top と異なればヒントの芯の比較は失敗し、添字を変更しない。型変数を Top の添字を持つ構築型へ結ぶ場合は、後で同じ宣言の結果へ課す芯の等しさを先に行う場合に限る。関数型の行き先は引き続き `plain_destination` で除く。この所見について必要と確定した修正はなく、本番のコードや新しい対照の試験は加えていない。
