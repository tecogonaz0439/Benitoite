# R40.41: IR の脱糖を Lean の新しい呼び出しの脱糖に揃える

2026-11-19。担当は Claude（Opus 5.5）。作業場所は `<repo>`、ブランチは `m014/r40.41`、基準 B_WORK は `1b22160d81aa0455221a8639e802b4163ad40587` である。開始時の HEAD は B_WORK と一致し、差分は空であった。git の書き込み操作は行っていない。

## 状態と範囲

担当分の実装、完了条件の試験、途中の検査、build・clippy・fmt・lib 全件を終えた。work、独立レビューと取り込みは取りまとめが行う。

AGENTS.md の「実装の規約」「テストの運用」、依頼文の共通の指示と R40.41 の節、R40.38〜R40.40 の results.md、test-audit の SKILL.md を読んだ。Lean は `git -C <lean作業木> show m014/r40-lean:<path>` で `formal/Benitoite/Release/Refinement/Surface/Desugar.lean`（枝の先頭 `6d06ef8d8`。R40-L.13d は `8f308798c`）の `ArgPlan`・`argEvals`・`argValues`・`sequenceArgs`・`directCallee`・`Expr.valueOf?`・`Exprs.argPlan`・`Exprs.compilePlan`・`callValues?`・`callComp`・`callArgs`・`desugarCall`・`desugarExpr` の `.call`・`.pipe`・`.conCall`・`.partialCall`・`desugarHoleArgs`・`MixedCallPlan.desugar` と、`MixedCallPlanProperties.lean` の定理の一覧を読んだ。L.13d に脱糖の形の `#guard` は無いので、期待は定義から書いた。Lean の作業木は書き換えていない。Lean のビルドと長い全比較は実行していない。

## 実装

Lean の `desugarCall` は、直接の頭（`directCallee f = some`）の呼び出しで、`Expr.valueOf?` が成功する引数（局所・リテラル・直接の負のリテラル・Unit・引数の無い構成子。括弧は含めない）を束縛せずに `ArgPlan.direct` で渡し、値でない引数だけを書いた順に `letChain` で束縛して、値と束縛を宣言順に並べる（全値なら let を作らない）。直接でない頭は `callComp`（頭を束縛してから全ての引数を束縛）、パイプの右辺の呼び出しは `callComp 1 [.var 0]`（全ての引数を束縛）、構成子の呼び出しは `.conCall`（全ての引数を束縛）、部分適用は `desugarHoleArgs`（穴でない式は値でも `.evaluate`）のままである。

処理系の `ir::desugar::exprs` の `call` を、この形に揃えた。

- `Callee` に `Bound(CoreVal)` を足し、`prepare` が頭を評価して束縛した場合（Lean の `directCallee = none`）をこれで表す。以前は `Callee::Value(_, vec![])` で表していた。`invoke` は `Value` と同じく `app` を作る。
- `Callee::keeps_values` は、`Value`（束縛しない名前: 関数・組込み・欄・操作・生成判定関数と辞書付きの名前）・`Refine`・`Method` で真、`Bound`・`Ctor` で偽を返す。Lean の `directCallee` のコメント「Rust prepare と同じく裸の名前だけを直接の頭にする」に従い、`prepare` が束縛しない頭を直接の頭とし、Lean で別の式になる構成子を除いた。
- `call` は、挿入値が無く（パイプでない）`keeps_values` が真のとき、各引数を `direct_argument` で処理する。そのほかは従来どおり `eval`（束縛）である。引数はソース順に一度ずつ処理するので、値でない引数の評価の順と回数は変わらない。値の評価は効果を持たない。
- `direct_argument`（`#[inline(never)]`）は引数を脱糖し、`value_expression` が真なら `Return` の値をそのまま返し、偽なら `bind` する。値の式が `Return` 以外に移ったら `InternalError` で止める（束縛へ逃がさない）。
- `value_expression` は Lean の `Expr.valueOf?` に当たる。リテラル・`()`・直接の負のリテラル（単項の `-` で `lit_values` に Integer・Integer8・Integer16・Integer32・Float・Float32・Decimal が記録された式。交換の書き出しが `literal`・`neg*` に写す範囲）・局所の名前・引数の無い構成子（脱糖が `Ctor` の値を返す構成子とレコードの名前。交換の書き出しの `nullCon`）を値とする。括弧・定数の名前（Lean の `constE`）・関数の名前（`funName`）・引数を持つ構成子（`conValue`）などは値としない。

`placeholder`・`pipe`・構築器・構成子・レコード・リスト・補間の脱糖は変えていない。`src/ir/desugar.rs` の `bind`・`finish` は変える必要が無かったので変えていない。再帰の `call` に足した局所は真偽値一つだけであり、大きな処理は `#[inline(never)]` の `direct_argument` に分けた。

### 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/ir/desugar/exprs.rs` | 上の実装。124行追加・2行削除 |
| `crates/benitoite/src/ir/desugar/tests.rs` | 形を確かめる試験 `direct_calls_keep_value_arguments_and_bind_the_others_in_source_order` と補助 `call_shape`・`shape_comp`・`shape_val` を足した。206行追加 |
| `r40/r40.41/results.md` | 本記録 |

触るファイルの外は変えていない。公開の API、型検査の受理と診断、標準のソース、生成物は変えていない。標準のソースを変えていないので `gen_skill` と `stdlib_doc_examples` は対象外である。

## 置き換えた脱糖の試験

完了条件は「既存の脱糖の試験のうち、全値の呼び出しの let を期待する行を置き換える」である。実装を変えた後に `ir::desugar` の既存の44件を走らせたところ全て成功し（`test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 2095 filtered out`）、golden と `desugar_export` も変更なしで成功した。既存の試験に、全値の直接の呼び出しの let を期待する行は無かった。主な既存の試験が変更の後も成り立つ理由は次のとおりである。

| 既存の試験（`ir::desugar::tests::`） | 確かめている呼び出し | 変更の後も成り立つ理由 |
|---|---|---|
| `prepared_named_call_lowering_preserves_callee_then_source_order_and_argument_values` | `factory()(b: readB(), a: readA())` | 頭が呼び出し（直接でない頭）で、引数も値でない。Lean の `callComp` のとおり頭と全ての引数を束縛する形のまま |
| `direct_callees_pipe_rules_and_placeholder_lambdas` | 頭の値の種類、パイプ、部分適用 | 頭の種類と部分適用のラムダとパイプの左辺の束縛だけを見る。パイプと部分適用の脱糖は変えていない |
| `records_preserve_field_evaluation_order_and_decompose_updates` | レコードの構成、`Person.name(p)` | 構成は全て束縛のまま。欄の呼び出しは終端の頭だけを見る（`p` は束縛されなくなったが、試験は引数を見ない） |

そこで、置き換えの代わりに、Lean の定義から期待を書いた試験を一件足した（試験の前後の名前は、前が無し、後が `ir::desugar::tests::direct_calls_keep_value_arguments_and_bind_the_others_in_source_order`）。表の各行のコメントに Lean の定義名を書いた。

| 行（関数） | 入力の呼び出し | 期待（束縛の並び ／ 終端） | Lean の定義 |
|---|---|---|---|
| `allValues` | `two(b: -1, a: x)` | なし ／ `two(x, Int(-1))` | `desugarCall` の `callValues? = some`（`desugarCall_values`） |
| `otherValues` | `pick(d: -1.5, s: "s", u: (), c: Choice.Red)` | なし ／ `pick(ctor0(), Unit, Str("s"), Float(-1.5))` | `Expr.valueOf?` の `.nullCon`・`.unit`・`.literal`・`.negFloat` |
| `mixed` | `three(c: one(), a: x, b: identity(x))` | `one()`, `identity(x)` ／ `three(x, let1, let0)` | `MixedCallPlan.desugar`（値でない引数だけを書いた順に束縛し、宣言順に並べる） |
| `notValues` | `two(a: (x), b: limit)` | `return x`, `return constant` ／ `two(let0, let1)` | `Expr.valueOf?` は `.paren`・`.constE` を値にしない |
| `functionValue` | `apply(f: identity, x: x)` | `return identity` ／ `apply(let0, x)` | `.funName` を値として使う式は値でない |
| `builtin` | `List.length(xs)` | なし ／ `builtin(xs)` | `directCallee` の `.primName` |
| `operation` | `write(s)` | なし ／ `op(s)` | `directCallee` の `.opName` |
| `method` | `Trait.Show.show(x)` | なし ／ `method(x)` | `directCallee` の `.methName` |
| `apply` | `f(x)`（局所の頭） | `return f`, `return x` ／ `let0(let1)` | `directCallee = none` の `callComp` |
| `constructor` | `Choice.Blue(x)` | `return x` ／ `return ctor1(let0)` | `desugarExpr` の `.conCall` |
| `piped` | `x \|> two(b: 1)` | `return x`, `return Int(1)` ／ `two(let0, let1)` | `desugarExpr` の `.pipe` と `callComp 1 [.var 0]` |
| `partial` | `three(a: x, b: _, c: 2)` | なし ／ `return lambda`。ラムダの本体は `return x`, `return Int(2)` ／ `three(let0, hole, let1)` | `.partialCall` と `desugarHoleArgs`（穴でない式は値でも束縛） |

束縛しない行（受理に当たる）と束縛する行（拒否に当たる）を同じ表に置いた。最初の実行で、Lean から書いた期待のまま成功した（パイプの行は最初 `two(1)` と書いて型検査の E0449「名前付きの引数を要する」で落ちたので、入力を `two(b: 1)` に直した。期待は変えていない）。

### 退行を捕まえることの確認

`exprs.rs` を作業用の写しに控え、次の三つを一時的に入れて試験を実行し、全て落ちることを確かめてから写しから戻した（`cmp` で一致を確かめた）。

1. `keeps_values` を常に偽にする（全ての引数を束縛する旧い形）: `assertion \`left == right\` failed: allValues`、`left: (["return Int(-1)", "return x"], "two(let1, let0)")`、`right: ([], "two(x, Int(-1))")`。
2. 括弧の式を値にする: `left: (["return constant"], "two(x, let0)")`、`right: (["return x", "return constant"], "two(let0, let1)")`。
3. 値でない引数の束縛を外す（`bind` の分岐を通らなくする）: 脱糖が `value argument does not desugar to a value` の `InternalError` で止まり、試験が落ちた（`test result: FAILED. 0 passed; 1 failed`）。

## golden の結果

`cargo test -p benitoite --test golden` は `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.25s`（最後の実行。実装の直後の一回目は `finished in 125.99s` で同じく成功）。golden の期待は変えていない。実行の結果は変わらなかった。

## 完了条件の検査

すべて `<repo>` の根で実行した。存在の確認と成功の確認を分けた。

### 存在の確認

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2140 tests, 0 benchmarks`。下表の lib の7件の `: test` の行をそれぞれ1件含む |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |
| `cargo test -p benitoite --test runtime_builtins -- --list` | `mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once: test` を1件含む |

### 完全名の個別実行

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::direct_calls_keep_value_arguments_and_bind_the_others_in_source_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.21s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::prepared_named_call_lowering_preserves_callee_then_source_order_and_argument_values` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.08s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::direct_callees_pipe_rules_and_placeholder_lambdas` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.35s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.40s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2139 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.11s`（R40.40 の評価の順と回数の実行試験。脱糖の変更の後もソース順に一度ずつ評価する） |

### 全件

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- ir::desugar` | `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 2095 filtered out; finished in 3.55s`。外側の所要 4秒 |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.25s`。外側の所要 71秒 |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.29s`。外側の所要 18秒 |

`desugar_export` の ignored 1件は既定の長い試験であり、変えていない。core の定義の形を固定の期待と比べる交換の試験は無く（`core_definition` の出力は R50 の F-CONN が Lean と比べる）、期待を変えた交換の試験は無い。core の書き出し（`tests/desugar_export/exchange.rs` の `Core::value`）は呼び出しの引数の `Var`・`Const`・`Ctor` をそのまま写すので、値を直接渡す形で版の外へ落ちる定義は増えない（`ConstRef` は値の式にしないので引数に現れない）。

## 局所の検査

| コマンド | 結果と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。外側の所要 31.27秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.04s``。警告なし |
| `cargo fmt --all -- --check` | 終了0。出力なし |
| `cargo test -p benitoite --lib` | 終了0。`test result: ok. 2107 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 124.59s`。外側の所要 125秒 |

最初の fmt の確認で `tests.rs` に書式の差があった。比べ方を簡単にした上で `cargo fmt --all` で直し、`--check` が終了0になることを確かめてから、clippy・build・完全名・全件を走らせた（上表は直した後の出力）。

lib の全件は 2140件（2107件成功・33件 ignored）で、失敗は0件であった。今回の環境ではソケットの操作が断られず、sandbox の既知の失敗（`runtime::io::http::tests` の6件）も成功した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   公開の脱糖の入口（`desugar_files` が通す型検査と `desugar`）の出力のコア計算が、Lean の `desugarCall` と同じ形を持つ契約を守る。直接の頭の呼び出しは、値の引数を束縛せずに元の値で渡し、値でない引数だけを書いた順に一度ずつ束縛して宣言順に並べる。束縛した頭・パイプ・構成子・部分適用は全ての引数（部分適用は穴でない引数）を束縛する。出力はコアの検査器（`check::check_program`）も通る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   全ての引数を束縛する旧い形へ戻す変更、括弧の式や定数・関数の名前を値として束縛を外す変更、値でない引数の束縛まで外す変更（三つとも一時的に入れて落ちることを確かめた）、値でない引数を宣言順へ並べ替える変更（`mixed` の行）、パイプ・構成子・部分適用・直接でない頭にまで値の計画を広げる変更（`piped`・`constructor`・`partial`・`apply` の行）で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の脱糖の試験は、直接でない頭の呼び出しの評価順（`prepared_named_call_...`）、頭の値の種類とパイプ・部分適用のラムダ（`direct_callees_...`）だけを見て、直接の頭の引数の束縛の有無を見ない（実装を変えても44件が全て成功したことで確かめた）。契約の持ち主は脱糖であり、脱糖のモジュールの試験に表の形の一件を置いた。評価の順と回数の実行の層の試験は R40.40 の `mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once` が既にあるので足さず、走らせて確かめた。形の補助は新しい試験だけが使う。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の試験の補助（`compile`・`def`）と公開のコア IR の型だけを使う。

足した試験は約0.2秒である。深い入れ子・長いリストの試験ではないので、gc-stress の構成で規模を下げる必要は無く、長い試験にもしない。

## 共通の指示10 の grep

`git diff 1b22160d81aa0455221a8639e802b4163ad40587 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` の出力は次の4行である。

```text
+            Callee::Value(..) | Callee::Refine(_) | Callee::Method(..) => true,
+            ast::Expr::Lit(_) | ast::Expr::Unit(_) => true,
+                BindingKind::Local(_) => true,
+            p.name.clone().unwrap_or_else(|| "hole".into())
```

- 1行目（`exprs.rs` の `keeps_values`）: 事実も義務も落とさない。脱糖の形を選ぶ分類（値の引数を束縛しない頭か）であり、型検査の受理・篩の検査に関わらない。真を返す頭でも値でない引数は束縛し、値の評価は効果を持たないので、実行の意味は変わらない。全ての構成子を列挙し、既定の腕を置いていない。
- 2・3行目（`exprs.rs` の `value_expression`）: 事実も義務も落とさない。Lean の `Expr.valueOf?` の成功の範囲を列挙したものであり、真の式は脱糖が `Return` を返すことを確かめ、違えば `InternalError` で止める（束縛へ逃がさない）。篩の検査は型検査と、脱糖が別に挿入する検査（`Refinement.check`）が行い、この分類は変えない。
- 4行目: 試験のモジュール（`ir/desugar/tests.rs` の `shape_val`）の行であり、プレースホルダの引数の名前の無い変数を表示するための既定値である。

## 原則 P1

受理を変えない。変更は型検査の後の脱糖だけであり、型検査の受理と診断、標準の宣言と本体、公開の名前は変えていない。lib 全件と、標準の本体を全て検査する共通の四件が変更なしで成功した。脱糖の形は Lean の `desugarCall` に揃えたので、設計書 07-04 の性質1（脱糖の型の保存）の Rust と Lean の対応を保つ側の変更である。

## 計画からのずれと申し送り

1. **置き換える既存の試験が無かった**: 上の「置き換えた脱糖の試験」のとおり、全値の呼び出しの let を期待する既存の行は無く、Lean の定義から期待を書いた試験を一件足した。
2. **設計書 01-12「呼び出し」の記述が古い（触るファイルの外）**: `docs/design/01-spec/01-12-core-calculus.md` の「呼び出し」は、全値の分岐を `directCallee f = some (.app func dicts)` だけとし、「非値を含む呼び出し、メソッド、外部、間接呼び出しは次の表の束縛を使う」と書く。表の「トップレベルの関数の名前か prelude の関数の名前を直接呼ぶ」行も全ての引数を束縛する形である。L.13d の後の Lean の `desugarCall` は、全ての直接の頭（メソッド・外部・操作を含む）で全値なら束縛せず、混在なら値でない引数だけを束縛する。同じ節の「現在のRustの脱糖は、この位置にも `let x ⇐ return pi` を作る」（部分適用の穴の位置）も、処理系の `placeholder` が穴を `ArgPlan::Direct` で渡す今の実装と合わない。どちらもこの単位の触るファイルの外なので直していない。設計書へ反映する単位を決めてほしい。
3. **直接の頭の種類の型検査との差（受理に影響しない）**: 脱糖は Lean の `directCallee` と交換の書き出しの写し（制約の無い欄の関数は `funName`）に従い、欄の関数（`BindingKind::Field`）と生成判定関数（`Tester`）の呼び出しでも値の引数を束縛しない。型検査の `typeck/calls.rs` の `direct_value_terms` は、直接の頭を `Fn`・`BuiltinFn`・`Op`・`Method` に限り、欄と生成判定関数の呼び出しを全てスロットで検査する。型検査が狭い側の差であり、受理と実行の意味は変わらない。生成判定関数は交換の版の外（書き出しの `outside("generated tester")`）である。型検査の側を揃えるかは後の単位の判断とする。
4. **外部の関数**: 処理系は外部の関数を `BindingKind::Fn` の包みの定義（本体が `ValKind::External` を呼ぶ。`ir/desugar/decls.rs`）に移し、呼び出し側は包みを `prepare` で束縛しない頭（`Callee::Value` の `TopFn`）として呼ぶので、Lean の `.externalName` と同じく値の引数を束縛しない。包みの本体の `External` の呼び出しは、交換の core の書き出しでは `unsupported("external function")` であり、比較の対象に現れない。

## 取りまとめの work（2026-11-19。R40.39・.07・.08・.40・.41 をまとめて検査）

基準は取り込みの追随の後の `20f41a6ad19912f1f980200137f9aca46aba1b41`（work 済み）である。

| 回 | HEAD | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|---|
| 1（m1macmini） | `d50cf19be` | `scripts/check.sh --level work --base 20f41a6ad…` | 1 | 599 秒 |
| 2（m1macmini） | `7e28e3e1c` | 同じ基準で `--only tests_related,source_rules,skill_generated,spec_tally` に、`property_library` 以降の直下の統合テスト15件（`random_programs` を除く）を `--test` で名指し | 0 | 226 秒 |
| 3（手元） | `7e28e3e1c` | `cargo test -p benitoite --test random_programs -- --skip random_differential` | 0（6 passed） | — |

2026-11-25 に、上の表の機械の欄を、生の記録の 1 行目の `host=` に合わせて直した（それまでの符号は機械を取り違えていた）。

一回目は fmt・lint_default・lib_default を通り、tests_related の `property_library` の `refined_generator_shapes_typecheck` で止まった。行「ordinary append step」が「標準の `List.append` はまだ精密でないので断る」を期待していた。R40.07 で `List.append` が Lean の `StandardHeadTail.appendSignature`（p255）と同じ精密な署名になったので受理が正しい。取りまとめが期待を受理へ直し、行の名前を「standard append step」に改めた（`7e28e3e1c`。R40.07 の担当がこの試験を走らせていなかった）。`random_differential` は別機で予算を超える既知の試験なので、二回目から外して三回目で残りを確かめた。生の記録は一回目 225850 バイト（SHA-256 `650aadb3428faa7fb7351e2c81ec0177277ee45696a3e1f2b78f1385d80695b0`）、二回目 28592 バイト（SHA-256 `9788d00187dae01a1beb45d9e9d0ad747469711937c9c04a71fef03a81a4abcb`）である。
