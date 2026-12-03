# R40.39: メソッド・外部・名前付き引数・辞書・範囲の全値の経路

2026-11-19。担当は Claude（Opus 5.5）。作業場所は `<repo>`、ブランチは `m014/r40.39`、基準 B_WORK は `20f41a6ad19912f1f980200137f9aca46aba1b41` である。開始時の HEAD は B_WORK と一致し、差分は空であった。git の書き込み操作は行っていない。

## 状態と範囲

担当分の実装と、完了条件の試験・途中の検査・build・clippy・fmt・lib 全件を終えた。work、独立レビューと取り込みは取りまとめが行う。

AGENTS.md の「実装の規約」「テストの運用」、依頼文の共通の指示と R40.39 の節（units-v.md の節と同じ内容であった）、R40.38 の結果、judgments.md の設計者の回答（J-R40-22 は案 B）を読んだ。Lean は `git show m014/r40-lean:<path>` で R40-L.13c の結果（`r40/r40-l.13c/results.md`）、`Surface/ValueCallEntryExamples.lean`、`Surface/Rules.lean` の `E_CallDirect`・`E_CallDirectValues`・`E_CallExternal`・`E_CallExternalValues`・`E_Call`・`E_PipeCallDirect`・`E_Local`・`E_Refine`・`E_Sub`、`Surface/Desugar.lean` の `directCallee`・`Expr.valueOf?`・`callValues?`、`CheckMethodRangeExamples.lean`・`CheckOperationRangeExamples.lean` を読んだ。参照した枝の先頭は `66181d52b`（R40-L.13c）である。Lean の作業木は書き換えていない。Lean のビルドと長い全比較は実行していない。

## 調べたことと変更

R40.38 の経路（`typeck/calls.rs` の `direct_value_terms`）が受ける頭を、Lean の `directCallee` と比べた。

| Lean の頭（`directCallee`） | 処理系の頭の束縛 | R40.38 の後 | この単位の後 |
|---|---|---|---|
| `funName`（範囲の列 `rs` を含む） | `BindingKind::Fn`（範囲パラメータを持つ利用者の関数を含む） | 全値の経路 | 同じ |
| `funDicts` | `BindingKind::Fn`（制約付きの型パラメータの辞書は位置の表に現れない） | 全値の経路 | 同じ |
| `externalName` | `BindingKind::Fn`（`@external` の宣言） | 全値の経路 | 同じ |
| `primName` | `BindingKind::BuiltinFn` | 全値の経路 | 同じ |
| `opName`・`opDicts` | `BindingKind::Op` | 全値の経路 | 同じ |
| `methName`（`methRanges` を含む） | `BindingKind::Method` | **今の経路（スロットへ束縛）** | 全値の経路 |

試しのプログラムを今の処理系の CLI（`benitoite check`）で検査し、名前付きの並べ替え・範囲付きの関数・辞書付きの関数と操作・外部は R40.38 の経路で既に元の値で具体化されること、メソッド（`Gate.gate(...)`）だけが逆変の位置に依存する結果を E0474 で拒否することを確かめた。そこで `direct_value_terms` の頭の条件に `BindingKind::Method { .. }` を加え、コメントに Lean の `directCallee` と同じ種類に限ることと、辞書が位置の表に現れない理由を書いた。

`BindingKind::ImplFn`（実装の本体の定義）は利用者の呼び出しの頭にならない（名前はメソッドの束縛として引かれる）ので加えていない。`Field`・`Tester`・`Ctor` は Lean の `directCallee` に無いので今の経路のままである。

範囲の具体化・許容・被覆の検査（`user_call_ranges`・`admits_indices`・効果の被覆）と辞書の解決は `direct_value_terms` の外の既存の処理がそのまま行う。値の経路を理由に省いた検査は無い。メソッドの位置の表は公開の引数だけを並べるので、Lean の `DictEv.toValList ds ++ recordFields positions.length positions vs` と同じく、辞書の後に宣言順の値が並ぶ形に当たる。

### 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | `direct_value_terms` の頭の条件に `BindingKind::Method { .. }` を加え、Lean の `directCallee`・`E_CallExternalValues` との対応と、範囲・辞書の検査を外に残す理由をコメントに書いた。10行追加・2行削除。 |
| `crates/benitoite/tests/refinement_domains.rs` | `value_arguments_instantiate_dependent_calls` から呼ぶ `value_call_heads_follow_lean_entry` に33行を足した（下表）。外部の行は部品の WASM を同じ場所に置く必要があるため、`check` を追加のファイルを受け取る形にし、`run_rows` を新しい `run_rows_with(domain, &[], rows)` の包みにした（既存の呼び出しの振る舞いは変わらない）。296行追加・5行削除。 |
| `r40/r40.39/results.md` | 本記録。 |

触るファイル（R40.38 と同じ）の外は変えていない。公開の API、署名、標準のソース、生成物、既存の試験の期待は変えていない。再帰の関数に局所や欄を足していない（`direct_value_terms` は `#[inline(never)]` の補助の関数のまま）。

## 足した行と Lean の `#guard` の対応

R40-L.13c の `ValueCallEntryExamples.lean` の24個の `#guard` と同じ入力の頭の形を、表層のプログラムで書いた。表層は辞書と範囲の列を書かずに推論するので、Lean の局所の辞書は制約付きの型パラメータ、範囲の列は範囲パラメータ `[range R: path]` で書いた。受理の行の多くは、結果の関数の引数の篩 `v < n` を元の n で具体化しないと逆変の位置で E0474 になる形（R40.38 の表の "dependent function parameter in the result" と同じ判別）にした。期待は Lean の規則と `#guard` の字面から決め、処理系の出力から写していない。各行のコメントに Lean の定義名・規則名を書いた。

| Lean の `#guard` | Lean の期待 | 表の行（ラベル） | 期待 |
|---|---|---|---|
| `named [1,0]` | 受理 | named values follow the declaration order | Accept |
| `named [0,1]` | 拒否 | named values at the wrong positions | E0401 |
| `named [1,1]` | 拒否 | duplicate named value | E0452 |
| （`recordFields` の並べ替えの追加の行） | — | reordered named value instantiates the later parameter / keeps the later obligation | Accept / E0474 |
| `methodMaterials [] (.fixed .top) [.fixed .top]` | 受理 | ranged method in a closed caller | Accept |
| `methodMaterials [.path] (.rvar 0) [.rvar 0]` | 受理 | ranged method in an open caller | Accept |
| `methodMaterials [] (.fixed .top) []`（範囲の個数の誤り） | 拒否 | ranged method effect is not covered | E0519 |
| `methodMaterials [.host] (.fixed .top) [.rvar 0]`（種類の誤り） | 拒否 | ranged method with a host range variable | E0520 |
| （`CallHeadTy.meth` の追加の行） | — | method result uses the reordered original value / does not take the source-order value / method chosen by the caller's dictionary | Accept / E0474 / Accept |
| `rangeFunction` の同じ4行 | 受理・受理・拒否・拒否 | ranged function in a closed caller / in an open caller / effect is not covered / with a host range variable | Accept / Accept / E0519 / E0520 |
| （`RangesFit` の追加の行） | — | effect-only range of a call without arguments | E0519 |
| `externalMaterials (.local 0)` | 受理 | external later parameter uses the same value | Accept |
| `externalMaterials (.local 1)` | 拒否 | external later parameter rejects another value | E0474 |
| `externalMaterials (.local 0) [.path]` | 受理 | external call in an open caller | Accept |
| `externalMaterials (.local 1) [.path]` | 拒否 | external call in an open caller rejects another value | E0474 |
| `dictMaterials 1` | 受理 | dictionary function uses the original value | Accept |
| `dictMaterials 0` | 拒否 | dictionary function without an instance | E0705 |
| `acceptedOperation 1` | 受理 | dictionary operation uses the original value | Accept |
| `acceptedOperation 0` | 拒否 | dictionary operation without an instance | E0705 |
| （`Eff.Covers` の追加の行） | — | dictionary operation effect is not declared | E0501 |
| `legacy (.pipe .unit identityHead)` | 受理 | pipe stays on the legacy path | Accept |
| `legacy (.partialCall identityHead ...)` | 受理 | partial application stays on the legacy path | Accept |
| `legacy (.call (.paren identityHead) ... .unit)` | 受理 | parenthesized head stays on the legacy path | Accept |
| `legacy (.call (.paren identityHead) ... true)` | 拒否 | parenthesized head checks its argument | E0401 |
| resume の `#guard`（`E_Resume`） | 受理 | resume in an operation clause | Accept |
| （`E_Resume` の拒否の追加の行） | — | resume checks the operation result | E0401 |
| （`callValues? = none` の追加の行） | — | method with a nonvalue argument stays on the legacy path | E0474 |

Lean の範囲の個数・種類の誤りの行は、呼び出しの頭に範囲の列を明示する入力である。表層は範囲の列を書かずに引数の型から推論するので、同じ入力は書けない。個数の誤りに当たる形として、値の経路でも具体化した範囲の効果の被覆を検査すること（E0519）と、範囲を決める入力の無い全値の呼び出し（引数なし）を断ること（E0519）を置いた。種類の誤りに当たる形（host の範囲変数を path の位置に置く）は、表層では宣言の段で E0520 になる。

外部の行は `wat` で `same(x: s64, y: s64)` を輸出する部品を作り、`check_files` に `same.wasm` として渡す。宣言は `function same(x: Integer, y: Integer{v | v = x}) -> Unit` で、呼び出しは Lean と同じくソース順 `y, x`（位置 `[1,0]`）である。

### 今の経路に残した形とその理由

- パイプ（`() |> identity`）、穴のある部分適用（`identity(value: _)`）、括弧付きの頭（`(identity)(())`）、resume は今の経路のままである。理由: Lean の `directCallee` は `.paren` を直接の頭にせず、`callValues?` はパイプ（`E_PipeCallDirect`）・部分適用（`E_PartialCallDirect`）・resume（`E_Resume`）に使われない。処理系の `direct_value_terms` も `inserted`（パイプ）・`partial_signature`（部分適用）・`range_callee` の無い頭（括弧付き・局所の関数値）を除く。表の行は Lean の `#guard` と同じ入力だけを写した。
- 値でない引数を一つでも含む呼び出し（メソッドの行で確認）は、全ての引数を今の経路に残す。理由: Lean の `callValues? = none` の場合は `E_CallDirect` の束縛を使う。値と値でない引数の混在は R40.40（R40-L.13d）の範囲である。
- これらの形で逆変の位置の篩を強める入力（例: `n |> gate` を `function(x: Integer{v | v < n}) -> Unit` として返す）は表に入れなかった。処理系は E0474 で拒否するが、Lean の `E_Refine` は値の式に自己の等式の篩を付けられるので、Lean の `checkProgramAccepted` がこの入力を受理するかは、Lean を走らせずには決められないためである。処理系の拒否は P1（受理が Lean の範囲に収まる）を破らない。

### 原則 P1

処理系が新しく受理するのは、全引数が `Expr.valueOf?` の値（局所・リテラル・符号付きリテラル・Unit・引数なしの構成子）であるメソッドの直接の呼び出しで、元の値で依存列を具体化した結果の包含が成り立つものに限る。これは Lean の `directCallee` の `.methName` の行と `E_CallDirectValues`（`CallHeadTy.meth`・`methRanges` の `RangesFit` を含む）が受理する範囲であり、R40-L.13c の実入口の `methodMaterials` の受理の行と同じ形である。値の候補の判定は R40.38 の `refine_value::value_term` をそのまま使い、値でない式へ広げていない。逆変の位置の探りとして、スロット（引数の値）を参照する篩を結果の関数の引数の位置に置く形を、メソッド・範囲付きのメソッド・範囲付きの関数・辞書付きの関数・辞書付きの操作の受理の行に入れ、メソッドではソース順の値を取り違えると拒否になる行（"method result does not take the source-order value"）を置いた。

## 完了条件の検査

すべて `<repo>` の根で実行した。存在の確認と成功の確認を分けた。

### 存在の確認

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2136 tests, 0 benchmarks`。共通の四件の `: test` の行を含む |
| `cargo test -p benitoite --test refinement_domains -- --list` | `44 tests, 0 benchmarks`、`value_arguments_instantiate_dependent_calls: test` |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |

### 完全名の個別実行

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- --exact value_arguments_instantiate_dependent_calls` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 43 filtered out; finished in 3.00s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2135 filtered out; finished in 0.34s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2135 filtered out; finished in 0.39s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2135 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2135 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.24s` |

`desugar_export` の ignored 1件は既定の長い試験であり、変えていない。標準のソースは変えていないので、`gen_skill` と `stdlib_doc_examples` は対象外である。

退行を捕まえることの確認として、`direct_value_terms` の条件から `BindingKind::Method { .. }` を一時的に外して同じ `--exact` を実行し、`value call heads/method result uses the reordered original value: expected acceptance` で `test result: FAILED. 0 passed; 1 failed` になることを確かめた。その後、元の変更へ戻した（`git diff --numstat` の値は下記）。

### 途中の検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.62s` |
| `cargo test -p benitoite --lib -- typeck::tests::refine` | `test result: ok. 306 passed; 0 failed; 1 ignored; 0 measured; 1829 filtered out; finished in 20.13s` |

途中の検査の `typeck::tests::refinement` は、R40.38 と同じく refine_check を含む `typeck::tests::refine` の集合へ広げて走らせた。

## 局所の検査

| コマンド | 結果と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.70s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.93s``。警告なし |
| `cargo fmt --all -- --check` | 終了0。出力なし |
| `cargo test -p benitoite --lib` | 終了0。`test result: ok. 2103 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 122.28s`。外側の所要123秒 |

最初の fmt の確認で、試験の closure の書式に差があった。`cargo fmt --all` で直し、変えた二つのファイルの時刻を更新してから build・clippy・fmt と対象の試験を確かめ直した（上表はやり直した後の出力）。

lib の全件は 2136件（2103件成功・33件 ignored）で、失敗は0件であった。今回の環境ではソケットの操作が断られず、sandbox の既知の失敗（`runtime::io::http::tests` の6件）も成功した。

追加の確認として `cargo test -p benitoite --test golden` を一度走らせた（work とは別。メソッドの受理の変更が golden の期待に及ばないかを見るため）。終了0、`test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.81s`、外側の所要72秒であった。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   公開の型検査の入口（`pipeline::check_files`）が返す受理と拒否の診断を守る。全引数が値の直接の呼び出しで、メソッド・外部・名前付き・辞書付きの関数と操作・範囲付きの関数とメソッドの依存列を元の値で宣言順に具体化する契約と、その経路でも位置・重複・辞書・範囲の被覆・効果・後続の篩の義務を検査する契約、パイプ・部分適用・括弧付きの頭・resume が今の判断を保つ契約である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   メソッドを全値の経路から外す変更（実際に一時的に外して失敗を確かめた）、名前付きの値をソース順のまま具体化する変更（メソッドと関数の並べ替えの受理・拒否の対で失敗する）、範囲の被覆や範囲の決定を値の経路で省く変更（E0519 の行）、辞書の解決や操作の効果の検査を省く変更（E0705・E0501 の行）、外部の後続の篩の義務を落とす変更（外部の拒否の行）、値でない引数を含む呼び出しを値の経路へ広げる変更（混在のメソッドの行）で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   R40.38 の表は名前の付いた関数の頭だけを扱い、メソッド・範囲・辞書・外部の頭を持たない。新しい試験は作らず、完了条件の指定どおり同じ `value_arguments_instantiate_dependent_calls` に行を足した。外部の部品を渡すために既存の `run_rows` を `run_rows_with` の包みにし、準備の処理を共有した。宣言の前置きは行ごとに複製せず、表の中の共有の文字列と closure で組み立てた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の公開の `pipeline::check_files` を使い、本番のコードに試験のための口を足していない。

新しい行は33行で、`--exact` の実行は約3秒である。深い入れ子・長いリストの試験ではないので、gc-stress の構成で規模を下げる必要は無く、長い試験にもしない。

## 共通の指示10の grep と差分

```sh
git diff 20f41a6ad19912f1f980200137f9aca46aba1b41 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行（grep の終了1）であった。本番のコードに該当行は無い。

試験の側（`crates/benitoite/tests`）の同じ形の行は、`wat::parse_str(...)` の結果を受ける `.unwrap();` の1行だけである。試験の部品の WAT が解析できないことを panic で報告するもので、事実も義務も落とさない（ファイルの先頭の `#![allow(clippy::unwrap_used, ...)]` の範囲）。

`git diff --numstat` の出力は次である。`git diff --check` は終了0、出力なしであった。

```text
10	2	crates/benitoite/src/typeck/calls.rs
296	5	crates/benitoite/tests/refinement_domains.rs
```

## 計画からのずれと申し送り

- 処理系の変更は、メソッドの頭を全値の経路へ加える1箇所だけで済んだ。名前付きの並べ替え・範囲付きの関数・辞書付きの関数と操作・外部の関数は、R40.38 の経路（`BindingKind::Fn`・`Op` の条件と、位置の表 `positions` による宣言順の配置）で既に元の値で具体化されていた。見込み（90〜150分）の範囲で終えた。
- 外部の行のために、試験の補助 `check` が追加のファイルを受け取るようにし、`run_rows_with` を足した。既存の行の入力と期待は変えていない。
- 表層では、Lean の範囲の個数の誤り（頭に明示する範囲の列）と同じ入力を書けない。代わりに被覆の不足と範囲の決まらない引数なしの呼び出し（E0519）、種類の誤りは宣言の段の E0520 を置いた（上記）。
- 旧経路の形（パイプ・括弧付きの頭・部分適用）で逆変の位置の篩を強める入力は、処理系が E0474 で拒否する。Lean の `E_Refine` で値の式に自己の等式を付けられるため、Lean の実入口がこれを受理する可能性があり、表には入れなかった。同じ理由で、R40.38 の表の "one nonvalue keeps all arguments on the legacy path" の `Reject(E0474)` も、Lean の実入口では受理（処理系が狭い `Narrow`）である可能性がある。R40.40（R40-L.13d）で混在の呼び出しを扱うときに、Lean の `#guard` の字面で確かめるのがよい。
- この作業木の設計書 `docs/design/01-spec/01-12-core-calculus.md`（第423行の「非値を含む呼び出し、メソッド、外部、間接呼び出しは次の表の束縛を使う」と第1201行の「頭が `.app` であり」）は R40-L.13c の前の記述のままである。R40-L.13c の結果によれば Lean の枝で 01-12 を同じ変更で直しているので、Lean の枝の取り込みで揃う。この単位は触るファイルの外なので直していない。`docs/design/02-impl/` には全値の経路の記述が無い（R40.38 でも足していない）。
- `scripts/check.sh --level work`、長い全比較、Lean のビルド、独立レビュー、受け入れと取り込みは担当の範囲では実行していない。20分を超えたコマンドは無い。
