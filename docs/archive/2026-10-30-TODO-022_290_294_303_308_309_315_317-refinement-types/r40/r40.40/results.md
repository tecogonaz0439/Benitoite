# R40.40: 値と値でない引数が混ざる直接の呼び出し

2026-11-19。担当は Claude（Opus 5.5）。作業場所は `<repo>`、ブランチは `m014/r40.40`、基準 B_WORK は `91eb8dad067f76b0b2ecbd78d74ccc650cf39ef2` である。開始時の HEAD は B_WORK と一致し、差分は空であった。git の書き込み操作は行っていない。

## 状態と範囲

担当分の実装、完了条件の試験、途中の検査、build・clippy・fmt・lib 全件を終えた。work、独立レビューと取り込みは取りまとめが行う。

AGENTS.md の「実装の規約」「テストの運用」、依頼文の共通の指示と R40.40 の節（units-v.md の節と同じ内容であった）、R40.38・R40.39 の results.md、test-audit の SKILL.md を読んだ。Lean は `git -C <lean作業木> show m014/r40-lean:<path>` で R40-L.13d（`8f308798c`。枝の先頭は `6d06ef8d8`）の `r40/r40-l.13d/results.md`・`entry-notes.md`、`Surface/Rules.lean` の `E_CallDirect`・`E_CallDirectValues`・`E_CallExternal`・`E_CallExternalValues`、`Surface/CheckInfer.lean` の `.call` の腕と `closeCallResult`、`Surface/Desugar.lean` の `directCallee`・`Expr.valueOf?`・`Exprs.argPlan`・`callValues?`、`Surface/CheckValueBinding.lean` の `bindingAt?`、`Surface/ValueCallEntryExamples.lean`、`Surface/CheckedRangeEntryExamples.lean` を読んだ。Lean の作業木は書き換えていない。Lean のビルドと長い全比較は実行していない。

## 実装

Lean の L.13d は、直接の頭の呼び出しの引数を `Exprs.argPlan` で値（`Expr.valueOf?` の成功）と値でない式に分け、値でない式だけを書いた順に評価して束縛し（`args.evaluated`）、`argValues` で元の値と束縛を宣言の位置へ並べて依存列を具体化する。結果は評価した k 個の束縛だけを `closeCallResult` で閉じ、検査の位置では `Ty.LeQ (bindParams Γ as) … r (target.shiftV k 0)` で比べる。

処理系では、R40.38・R40.39 の `typeck/calls.rs` の `direct_value_terms` が全引数が値のときだけ元の項の列を返していた。これを、値の引数の位置に元の項、値でない引数の位置に `None` を置いた列を返す形に改めた。呼び出し側の3箇所（`instantiated_argument_parameters`・`instantiated_function_result`・引数の義務の流れ）は、既に `None` の位置をその引数の `ArgSlot` へ写す形（`bind_parameter_terms`）と通常の `argument_flow` で書かれているので、変更は `direct_value_terms` の中だけで済んだ。値でない引数のスロット、スロットの関係、結果の第三相の閉じ方、範囲・辞書・効果の検査は既存の経路のままである。

- 値の引数が一つも無い呼び出しは `None` を返し、全てをスロットへ束縛する既存の経路と同一にした（Lean でも全件 evaluate の計画は旧 `E_CallDirect` と同じ）。
- 値の候補はあるが確定した型の幅で項にできない引数（`value_term` が `None`）は、値でない引数としてスロットへ残す。R40.38 は呼び出し全体を既存の経路へ戻していた。スロットの経路は通常の義務と閉じ方を保つので、篩の検査は落ちない（Lean より狭い側の差）。
- 位置の重複・欠けは対応の検査が先に断る。`direct_value_terms` の中で見つけたら `None`（全てスロットの既存の経路）を返す。
- 値でない引数を宣言順へ並べ替えていない。実行時の評価順は脱糖の記述順のままであり、型検査の変更は脱糖に及ばない（下の実行の試験で確かめた）。欄の関係を追加の事実として補っていない。

`direct_value_terms` は `#[inline(never)]` の非再帰の補助の関数のままであり、再帰の関数に局所や欄を足していない。

### 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | `direct_value_terms` を混在の計画（値の位置は元の項、値でない位置は `None`）に改め、コメントを Lean の `Exprs.argPlan`・`argValues` の対応に書き直した。`instantiated_function_result` のコメントを混在の形に合わせた。34行追加・14行削除。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 既存の3件の期待を Lean の混在の規則に揃えた（下の「変えた既存の期待」）。54行追加・28行削除。 |
| `crates/benitoite/tests/refinement_domains.rs` | `value_arguments_instantiate_dependent_calls` に R40-L.13d の行を足した（新しい補助 `mixed_calls_follow_lean_entry`）。R40.38・R40.39 の行の期待を各1行変え、拒否の行を各1行足した。外部の部品と呼出し元の組み立てを `same_component`・`external_same_caller` に出して R40.39 の行と共有した（R40.39 の行の入力と期待は不変）。288行追加・20行削除。 |
| `crates/benitoite/tests/runtime_builtins.rs` | 評価の順と回数の試験 `mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once` を足した。44行追加。 |
| `r40/r40.40/results.md` | 本記録。 |

公開の API、署名、標準のソース、生成物は変えていない。標準のソースを変えていないので `gen_skill` と `stdlib_doc_examples` は対象外である。

触るファイルの扱い: units-v.md の R40.38 の「触るファイル」の字面には `refine_check.rs` と `runtime_builtins.rs` が無い。`refine_check.rs` は R40.38 の続行の指示で取りまとめが触るファイルに加えたファイルであり（r40.38/results.md）、「R40.38 と同じ」をその最終の範囲と読んで直した。`runtime_builtins.rs` は完了条件が名指しする試験の置き場である（取りまとめの補足の「試験の置き場の追加」）。`refine_check.rs` の3件は既存の試験の期待の変更なので、取りまとめの判断を仰ぐ（「止めた点と判断を仰ぐ点」）。

## 足した行と Lean の `#guard` の対応

### 一般の混在の15行（`ValueCallEntryExamples.lean`）

Lean は値でない引数を `.paren e` で作る。処理系の `refine_value::value_candidate` は括弧を外して中の値の式を値とするので（`strip_parens`）、Lean と同じ字面の `(e)` は処理系では全値の経路を通る。そこで、Lean と同じ字面の括弧の行と、両方で値でない式（条件式・呼び出し）に置き換えて混在の経路を確実に通す行を置いた。置き換えた式は括弧の式と同じ型を持ち、元の値との関係を持たない（Lean の `E_Paren` は中の式の型を返し、`bindingAt?` は `valueOf? = none` の式に関係を付けない）ので、期待は Lean の `#guard` と同じとした。期待は Lean の `#guard` の字面と規則から決め、処理系の出力から写していない。

| Lean の `#guard` | Lean の期待 | 表の行（ラベル） | 期待 |
|---|---|---|---|
| `mixedNamed [1,0]` | 受理 | named mixed arguments follow the declaration order（括弧）／named nonvalue argument follows the declaration order（条件式） | Accept／Accept |
| `mixedNamed [0,1]` | 拒否 | named mixed arguments at the wrong positions | E0401 |
| `mixedNamed [1,1]` | 拒否 | duplicate named mixed argument | E0452 |
| `mixedExternal 0` | 受理 | external nonvalue argument uses the original value | Accept |
| `mixedExternal 1` | 拒否 | external nonvalue argument rejects another value | E0474 |
| `mixedExternal 0 [.path]` | 受理 | external mixed call in an open caller | Accept |
| `mixedExternal 1 [.path]` | 拒否 | external mixed call in an open caller rejects another value | E0474 |
| `mixedDictCall 1` | 受理 | dictionary function with a parenthesized argument（括弧）／dictionary function keeps the value argument original（条件式、結果の逆変の位置が値の n を読む） | Accept／Accept |
| `mixedDictCall 0` | 拒否 | dictionary function without an instance | E0705 |
| `mixedMethod [] (.fixed .top) [.fixed .top]` | 受理 | mixed ranged method in a closed caller | Accept |
| `mixedMethod [] (.fixed .top) []` | 拒否 | mixed ranged method effect is not covered | E0519 |
| `mixedMethod [.path] (.rvar 0) [.rvar 0]` | 受理 | mixed ranged method in an open caller | Accept |
| `mixedMethod [.host] (.fixed .top) [.rvar 0]` | 拒否 | mixed ranged method with a host range variable | E0520 |
| `higherOrder (.local 1)` | 受理 | contravariant parameter keeps the original value（括弧）／… with a nonvalue（条件式） | Accept／Accept |
| `higherOrder (.literal 0)` | 拒否 | contravariant parameter rejects another value（括弧）／… with a nonvalue（条件式） | E0474／E0474 |

表層への写し方は R40.39 の行と同じである。名前付きの位置の誤り・重複は、表層では名前から位置を決めるので、値を誤った名前へ渡す形（E0401）と同じ名前を二度書く形（E0452）にした。辞書の誤りは実装の無い型の辞書（E0705）、範囲の個数の誤りは具体化した範囲の効果の被覆の誤り（E0519）、種類の誤りは宣言の段の E0520 にした。外部の行は、Lean の `mixedExternal` と同じく `sameValue(x: Integer) -> Integer{r | r = x}` の結果を y へ渡し、`same(y: sameValue(x), x: x)`（ソース順 `y, x`、位置 `[1,0]`）とした。メソッドの行は、Lean の `mixedMethod`（値の path と値でない flag）に当たる形として、R40.39 の範囲付きのメソッド `Paths.id` に値でない t（条件式）と値の path・n を渡す形にした。

逆変の位置の探り（共通の指示4）は、`higherOrder` の4行（x のスロットを参照する篩を関数の引数の位置に置く）、辞書付きの関数とメソッドの結果の関数の引数の篩 `v < n`、下の R40.38・R40.39 の行で行った。

### Checked Range の行（`CheckedRangeEntryExamples.lean`）

この作業木の標準の Range には、まだ精密な署名（R40.01b）と `getFrom`（R40.12）が無い（`Range.lengthValues` の結果は篩の無い `List[T]`）。完了条件の規定に従い、実際の Range の行は R40.12 の完了条件で走らせる。この単位では、同じ形を利用者の操作の精密な結果で書いた3行を置いた。

| Lean の入力 | Lean の期待 | 表の行 | 期待 |
|---|---|---|---|
| `lengthDef`（`requireLength(c: c, xs: Range.lengthValues(c))`） | 受理 | dependent length from a nonvalue argument（`requireLength(n: k, xs: fetch(k))`） | Accept |
| `lengthOtherCheckedDef`（別の検査の値の射影） | 拒否 | dependent length rejects another value（`requireLength(n: k, xs: fetch(other))`） | E0474 |
| `indexWrongDirectDef`（値でない空の List の字句を直接渡す） | 拒否 | dependent length rejects a direct empty list（`requireLength(n: k, xs: [])`） | E0474 |

`fetch` は `effect Source` の操作 `fetch(n: Integer) -> List[Integer]{ys | List.length(ys) = n}` である。R40.12 が実際の Range の行を書くときの申し送りとして、Lean の entry-notes の `discard Range.getFrom(...)` は表層では `bind _ <- Range.getFrom(...)` と書く（`discard` の文は表層に無い）。

### R40.38・R40.39 の行の変更

| 行 | 旧い期待 | 新しい期待 | Lean の根拠 |
|---|---|---|---|
| R40.38 の "one nonvalue keeps all arguments on the legacy path" → "one nonvalue keeps the other values original" | E0474 | Accept | `gate(n: n, unit: if …, choice: Choice.Red)`。`Exprs.argPlan` は n と choice を直接の値に保ち、unit だけを評価して束縛する。結果の逆変の位置の `v < n` は元の n を読み、`closeCallResult` が閉じる束縛を読まない。検査の位置の `Ty.LeQ` は `v < n ≤ v < n` で成り立つ（`higherOrder (.local 1)` と同じ判別）。 |
| （追加）"result cannot strengthen a contravariant parameter from a nonvalue" | — | E0474 | n を値でない `zero()` にした形。n の束縛は呼出し元の n と関係を持たず、`v < n ⇒ v < u` を示せない。 |
| R40.39 の "method with a nonvalue argument stays on the legacy path" → "method with a nonvalue argument keeps the other values original" | E0474 | Accept | `Gate.gate(t: if …, m: other, n: n)`。`callValues? = none` なので `E_CallDirect`（`CallHeadTy.meth`）。値の m・n は元の値で、値でない t だけを束縛する（`mixedMethod` と同じ混在）。 |
| （追加）"method result cannot strengthen a parameter from a nonvalue" | — | E0474 | n を値でない条件式 `if true then other else other end if` にした形。 |

R40.39 の申し送り（R40.38 の行の `Reject(E0474)` は L.13d の後の Lean では受理の可能性がある）は、上の規則と `higherOrder (.local 1)` の `#guard` の判別から受理と判断し、期待を Accept に変えた。Lean の `#guard` に同じ字面の入力は無いので、根拠は規則（`E_CallDirect`・`CheckInfer.lean` の `.call` の腕の `exprAs`・`closeCallResult`）の読解である。

### 変えた既存の期待（`refine_check.rs` の3件）

いずれも混在の呼び出しで値の引数を元の値にしたことによる。受理と拒否の結論が変わるのは3件目だけである。期待は Lean の規則から決めた。

| 試験（`typeck::tests::refine_check::`） | 旧い期待 | 新しい期待と残した確認 | Lean の根拠 |
|---|---|---|---|
| `slots_of_different_calls_are_distinct` | 混在の `f(n: two(), x: 1)` で x の義務の value が `None` | x の義務の value は元の `Integer(1)`・`Integer(2)`。値でない n のスロットが呼び出しごとに別であること、1<2 の受理と 2<1 の拒否は維持 | `E_CallDirect` の `argValues`。x は直接の値、n だけを束縛する |
| `nested_function_refers_to_outer_value_and_own_parameter` | `g(n: m, f: lambda …)` で `b` の篩の外の n が `ArgSlot(call, 0)` | n が値（m）なら元の局所 m の項。n を値でない `same(m)` にした行を足し、そこでは `ArgSlot(call, 0)` を確認する。`a` の `Bound(1)` と受理は両方の行で維持 | 同じ `argValues` と `Tel.rawBind` の持ち上げ |
| `call_result_scans_latent_failure_types` | `make(x: 0, cb: lambda …)` の潜在の失敗型 `Fail[Integer{v \| v = x}]` を拒否（E0474） | x が値なら受理（"dependent failure on a value"）。拒否の行は x を値でない `zero()` にして残した（"dependent failure on a nonvalue"、E0474）。"closed failure" の受理は不変 | `E_CallDirect` の `argValues`。x は元の 0 で具体化され、潜在の失敗型は評価する cb の束縛を読まないので `closeCallResult` が閉じる。x を評価して束縛すると、その束縛を読む不変の失敗型を閉じられない（`valueSlotsFree`・`FailSub.eq`） |

### 退行を捕まえることの確認

`direct_value_terms` の最後の条件を一時的に「全ての位置が値のとき」（R40.38・R40.39 の形）へ戻し、表の照合を全行の表示に一時的に変えて `value_arguments_instantiate_dependent_calls` を実行した。次の5行が `expected acceptance got [Some(E0474)]` になった。その後、コードと試験のファイルを元へ戻した（試験のファイルは作業用の写しから戻し、`PROBE` の字が0件であることを確かめた）。

```text
direct value arguments/one nonvalue keeps the other values original
value call heads/method with a nonvalue argument keeps the other values original
mixed calls/dictionary function keeps the value argument original
mixed calls/mixed ranged method in a closed caller
mixed calls/mixed ranged method in an open caller
```

ほかの混在の受理の行は、既存のスロットの経路でもスロットの関係（値の候補の関係の型）で受理される。拒否の行は混在の経路が検査を落としたときに失敗する。

評価の順の試験は、Rust の期待の `[2, 1]` を一時的に宣言順の `[1, 2]` へ変えて実行し、`main_error: Some("mixed call order or count")` で `test result: FAILED. 0 passed; 1 failed` になることを確かめてから戻した。

## 原則 P1

処理系が新しく受理するのは、直接の頭（関数・外部・組込み・操作・メソッド。辞書付き・範囲付きを含む）の呼び出しで、値の引数（局所・リテラル・符号付きリテラル・Unit・引数なし構成子のうち、確定した型の項にできるもの）が一つ以上あり、値でない引数が一つ以上あるものに限る。値の引数を元の値の項で、値でない引数をスロットで具体化した依存列の下で、既存の義務・結果の閉じ方・範囲・辞書・効果の検査が成り立つときに受理する。これは Lean の `E_CallDirect`・`E_CallExternal` の `argValues` と、実入口の `CheckInfer.lean` の `.call` の腕（`args.evaluated` の推論、`valTelInfo`、`closeCallResult`、`exprAs` の `Ty.LeQ … (target.shiftV k 0)`）が受理する範囲であり、L.13d の `ValueCallEntryExamples` の15行と同じ判断を表の行で確かめた。

括弧の扱いは Lean と差がある（次節）。この差は R40.38 より前からのものであり、この単位で広げていない。

## 止めた点と判断を仰ぐ点

1. **`refine_check.rs` の既存の3件の期待の変更**: 上の表のとおり Lean の規則に揃えて直した。取りまとめの補足の「既存の試験の期待を変える必要が出たら止めて報告する」に当たるかは、`refine_check.rs` を触るファイルに含めるか（R40.38 の続行の指示で加えたファイル）による。含めないと判断する場合は、この3件の変更を戻すと単位の変更と矛盾する（3件とも混在の呼び出しの旧い経路の形を確かめていた）ので、変更の可否を判断してほしい。
2. **括弧の式の値の扱い（P1 の疑い。この単位の外）**: Lean の `Expr.valueOf?` と `bindingAt?` は `.paren e` を値にせず、関係も付けない。処理系の `refine_value::value_candidate` は `strip_parens` で括弧を外し（コメントは「Lean の `stripParens` と同じ」とするが、Lean の `PredicateCalls.stripParens` は述語の対象にだけ使われる）、括弧の中の値の式を値として扱う。その結果、次のプログラムを今の処理系（B_WORK でも、この単位の後でも）は受理する。

   ```text
   function need(n: Integer, x: Integer{v | v < n}) -> Unit
    ()
   end function
   function caller(k: Integer) -> Unit
    need(n: (k), x: k - 1)
   end function
   ```

   Lean の規則では、`(k)` は評価して束縛し、その束縛は k との関係を持たないので、`k - 1 < u` を示せず拒否のはずである（Lean を走らせて確かめてはいない）。直すには `value_candidate` の括弧の扱い（スロットの関係・全値の経路・生成の時点の期待型の全てが使う）を変える必要があり、単位の節の外の受理の規則なので直していない。後の単位か docs/todo の項目での扱いを判断してほしい。

## 完了条件の検査

すべて `<repo>` の根で実行した。存在の確認と成功の確認を分けた。

### 存在の確認

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2139 tests, 0 benchmarks`。共通の四件と `refine_check` の3件の `: test` の行を含む |
| `cargo test -p benitoite --test refinement_domains -- --list` | `48 tests, 0 benchmarks`、`value_arguments_instantiate_dependent_calls: test` |
| `cargo test -p benitoite --test runtime_builtins -- --list` | `34 tests, 0 benchmarks`、`mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once: test` |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |

### 完全名の個別実行

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- --exact value_arguments_instantiate_dependent_calls` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 6.45s`（fmt の後に再実行） |
| `cargo test -p benitoite --test runtime_builtins -- --exact mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.37s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.41s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.07s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::slots_of_different_calls_are_distinct` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.17s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::call_result_scans_latent_failure_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2138 filtered out; finished in 0.28s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.93s`。外側の所要 20.04秒 |

`desugar_export` の ignored 1件は既定の長い試験であり、変えていない。標準のソースの写しは置かず、作業木の実際の標準を用いた（標準のソースは変えていない）。Range の行は上記のとおり R40.12 の完了条件で走らせる（この単位では未実施）。

### 途中の検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.45s` |
| `cargo test -p benitoite --lib -- typeck::tests::refine` | `test result: ok. 309 passed; 0 failed; 1 ignored; 0 measured; 1829 filtered out; finished in 35.97s` |

途中の検査の `typeck::tests::refinement` は、R40.38・R40.39 と同じく refine_check を含む `typeck::tests::refine` の集合へ広げて走らせた。変更の直後の同じ集合は、`test result: FAILED. 306 passed; 3 failed` と `refinement_domains` の `47 passed; 1 failed` であり、失敗は上の「変えた既存の期待」の3件と R40.38 の行だけであった（変更前の記録であり、上の成功の記録と混ぜない）。

## 局所の検査

| コマンド | 結果と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.42s``。外側の所要 22.57秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.07s``。警告なし。外側の所要 10.27秒 |
| `cargo fmt --all -- --check` | 終了0。出力なし |
| `cargo test -p benitoite --lib` | 終了0。`test result: ok. 2106 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 152.08s`。外側の所要 153.65秒 |

最初の fmt の確認で、`refine_check.rs` と `refinement_domains.rs` に書式の差があった。`cargo fmt --all` で直し、`--check` が終了0になることを確かめてから、build・clippy・`value_arguments_instantiate_dependent_calls`・lib 全件を走らせた（上表は直した後の出力）。

lib の全件は 2139件（2106件成功・33件 ignored）で、失敗は0件であった。今回の環境ではソケットの操作が断られず、sandbox の既知の失敗（`runtime::io::http::tests` の6件）も成功した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型検査の公開の入口（`pipeline::check_files`）の受理と拒否の診断で、値と値でない引数が混ざる直接の呼び出し（名前付き・外部・辞書付き・範囲付きのメソッド・逆変の位置）が、値の引数を元の値で、値でない引数を束縛で依存列を具体化する契約と、その経路でも位置・重複・辞書・範囲の被覆・効果・後続の篩の義務を検査する契約を守る。実行の試験は、そのような呼び出しで値でない引数がソースの順に一度ずつ評価される契約を守る。`refine_check` の3件は、義務の value・依存列の像・潜在の失敗型の閉じ方が、値の引数では元の値、値でない引数ではスロットになることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   混在の呼び出しを全てスロットへ戻す変更（一時的に戻して5行の失敗を確かめた）、値でない引数を元の式で具体化する変更や、値でない引数の束縛を呼出し元の値と取り違える変更（"from a nonvalue" の拒否の行と `fetch(other)`・`[]` の行）、範囲・辞書・効果の検査を混在の経路で省く変更（E0519・E0520・E0705 の行）、外部の後続の篩の義務を落とす変更（外部の拒否の行）、脱糖で値でない引数を宣言順へ並べ替える・二度評価する変更（実行の試験。期待を宣言順に変えると落ちることを確かめた）で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   R40.38・R40.39 の表は全値の呼び出しと、値でない引数を含む呼び出しを旧い経路に残す判断だけを持ち、混在の具体化を確かめない。新しい試験関数は作らず、完了条件の指定どおり同じ `value_arguments_instantiate_dependent_calls` から呼ぶ表に行を足した。外部の部品と呼出し元は R40.39 と共有の補助へまとめた。評価の順と回数は型検査の試験では観測できない（型検査は脱糖に及ばない）ので、実行の層に一件を置いた。既存の `list_map_filter_callbacks_run_once_in_order` は組込みの callback の順を見るもので、呼び出しの引数の評価順を見ない。`refine_check` の3件は新しい試験を足さず、既存の表の形の試験に値でない引数の行を足した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の公開の `pipeline::check_files`・`check_text`・`run_program` と、既存の試験の補助を使い、本番のコードに試験のための口を足していない。

新しい行は 22行（`mixed calls` の18行と外部の4行）と R40.38・R40.39 の表の追加の拒否の2行である。`value_arguments_instantiate_dependent_calls` の `--exact` は約5〜6秒、実行の試験は約0.1秒である。深い入れ子・長いリストの試験ではないので、gc-stress の構成で規模を下げる必要は無く、長い試験にもしない（実行の試験の環境は既存の `environment` のとおり `HeapConfig { stress: true, .. }` である）。

## 共通の指示10の grep と差分

```sh
git diff 91eb8dad067f76b0b2ecbd78d74ccc650cf39ef2 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行（grep の終了1）であった。本番のコードと `src/` の試験のモジュールに該当行は無い。

試験の側（`crates/benitoite/tests`）の同じ形の行は、`same_component` の `wat::parse_str(...)` の結果を受ける `.unwrap()` の1行だけである。R40.39 の既存の行を共有の補助へ移したもので、試験の部品の WAT が解析できないことを panic で報告する。事実も義務も落とさない（ファイルの先頭の `#![allow(clippy::unwrap_used, ...)]` の範囲）。

`git diff --numstat` の出力は次である。`git diff --check` は終了0、出力なしであった。

```text
34	14	crates/benitoite/src/typeck/calls.rs
54	28	crates/benitoite/src/typeck/tests/refine_check.rs
288	20	crates/benitoite/tests/refinement_domains.rs
44	0	crates/benitoite/tests/runtime_builtins.rs
```

## 計画からのずれと申し送り

- 処理系の変更は `direct_value_terms` の1箇所で済んだ。呼び出し側は R40.38 の時点で `None` の位置をスロットへ写す形で書かれていた。見込み（90〜150分）の範囲で終えた。
- 既存の期待の変更は、R40.38 の行1件、R40.39 の行1件（どちらも拒否の行を1件ずつ足した）、`refine_check.rs` の3件である。`refine_check.rs` の扱いは「止めた点と判断を仰ぐ点」の1。
- 括弧の式の値の扱いの差（P1 の疑い）は「止めた点と判断を仰ぐ点」の2。この単位の行は、Lean と同じ字面の括弧の行と、両方で値でない式に置き換えた行を併置して扱った。
- Checked Range の実際の行（`Range.lengthValues`・`Range.getFrom` の直接の形と、`lengthOtherCheckedDef`・`indexOtherCheckedDef`・`indexWrongDirectDef` の拒否）は、この作業木の標準に精密な署名と `getFrom` が無いので、R40.12 の完了条件で走らせる。O143 の完了の判定（obligations.md）は R40.12 の行がそろうまで閉じない。表層では Lean の `discard e` を `bind _ <- e` と書く。
- この単位で足した行と変えた行には `Narrow` の期待を置いていない。L.13d の15行のうち Lean が受理する行は、処理系でも全て受理した。
- 設計書 `docs/design/01-spec/01-12-core-calculus.md` の混在の呼び出しの記述は、R40-L.13d の結果によれば Lean の枝で直しており、Lean の枝の取り込みで揃う。この単位は触るファイルの外なので直していない。`docs/design/02-impl/` には全値・混在の経路の記述が無い（R40.38・R40.39 でも足していない）。
- `scripts/check.sh --level work`、長い全比較、Lean のビルド、独立レビュー、受け入れと取り込みは担当の範囲では実行していない。20分を超えたコマンドは無い。

## 取りまとめの判断（2026-11-19）

- `refine_check.rs` の3件の期待の変更は受け入れる。どれも混在の呼び出しの旧い形を確かめていた行で、Lean の `Exprs.argPlan`・`E_CallDirect` から決まる変更であり、各件に値でない引数の拒否の行を残した。
- 括弧の式の値の扱い（処理系は `need(n: (k), x: k - 1)` を受理し、Lean の `Expr.valueOf?`・`bindingAt?` は `.paren` を値にしない）は、Lean の実入口で判定を確かめてから扱いを決める（P1 の疑い。基準の版から在る振る舞い）。
