# R50.06 依存する関数型とラムダの交換

基準 B_WORK と HEAD は `813e55b7fdcb12b5074fc909a43eb1525ba129ff`、ブランチは `m014/r50.06` である。穴の型の束縛規約を変更する必要があるため、依頼の停止条件に従って実装着手前に止めた。変更したファイルは本書だけである。

## 複数の穴を持つ部分適用

次のソースで Rust の型検査と脱糖は成功した。`make` が返す式の型を `pipeline::check_text` の `expr_types` で調べたところ、`FnTy::is_dependent()` は `true` であった。引数名は `["n", "x"]`、二番目の引数の述語は `Eq(Var(Bound(0)), Var(Bound(1)))` である。番号 0 は篩の自己、番号 1 は最初の穴 `n` を指す。結果は `Integer`、潜在効果は空である。

```benitoite
function target(n: Integer, x: Integer{v | v = n}) -> Integer
  return x
end function
function make() -> function(n: Integer, x: Integer{v | v = n}) -> Integer
  return target(n: _, x: _)
end function
function main() -> Unit
  bind f <- make()
  bind answer <- f(n: 7, x: 7)
  ()
end function
```

[Lean の `holeLam`](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean#L370) は結果・効果の依存だけを判定する。この例では両方とも穴を参照しないため、核は `lam` になる。[表層の `inferPartialFuel`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L1084) も同じ判定を使う。依存すると判定する別の入力でも、[脱糖の `holeTel`](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean#L364) は各穴の型を外側の文脈で読み、先行する穴の数だけずらす。二番目の穴の型で篩の自己の次の番号 1 を入力すると、ずらした後は番号 2 となる。したがって、現行の `partialCall.args[].hole.ty` の読み方では、二番目の穴から最初の穴を指す型を表現できない。

## 明示ラムダでも生じる差

次の `make` を使い、`main` で `f(n: 7)` を呼ぶ入力でも、Rust の型検査と脱糖は成功した。明示ラムダの `FnTy::is_dependent()` は `true`、結果の述語は自己 0 と引数 `n` の番号 1 の等式であった。

```benitoite
function make() -> function(n: Integer) -> Integer{v | v = n}
  return lambda(n: Integer) -> Integer{v | v = n}
    return n
  end lambda
end function
function main() -> Unit
  bind f <- make()
  bind answer <- f(n: 7)
  ()
end function
```

[Lean の明示ラムダの型検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L729) は結果注釈を外側の文脈で読み、引数の個数だけずらして本体に渡す。[脱糖](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean#L540) は `lam` を生成する。この経路で引数への依存を保持するには、表層にも依存する署名の読み方が要る。

## 実入口での再現

Rust では `target/debug/benitoite check <tmp>/explicit.bnt` と `target/debug/benitoite check <tmp>/two-holes.bnt` が終了 0 であった。別の一時プログラムを `rustc --edition=2024 -L dependency=target/debug/deps --extern benitoite=<rlib> <tmp>/typed.rs -o <tmp>/typed` で作り、`<tmp>/typed <tmp>/two-holes.bnt <tmp>/explicit.bnt` で、前述の式の型と `pipeline::desugar_checked` を確認した。出力は `two-holes.bnt: dependent=true FnTy { … }` と `explicit.bnt: dependent=true FnTy { … }`、終了 0 であった。

Lean への入力は Rust の書き出しを使わず、[先行の固定入力](../../../../../formal/Benitoite/Exchange/UserRefinedEntryExamples.lean#L322) の `entryInput`、`entryHeader`、`entryDef` と同じ構成で組み立てた。篩の自己と値の番号はソースの束縛から指定した。三入力とも `group: golden` とした。

| 入力 | 表層の式と独立に指定した核 |
|---|---|
| `single-hole-control` | L.03 の `partialInput` を使用した。穴が一つあり、結果と潜在 Fail が穴を読む。固定式は外側の変数、整数 7 の順であり、核の実引数は宣言順の番号 `[2,0,1]` である。 |
| `two-holes` | `target (fn:0)` の署名は `n, x`、本体は `ret(var 0)`。 `make (fn:1)` の表層は `partialCall(funName("fn:0"), ["n","x"], [hole("n",0,Integer), hole("x",1,Integer{v \\| v = var 1})], Integer, [])`。核は `dependentLam`、署名は `dependentFn`、本体は `app(fnRef("fn:0"), [var 1,var 0])`。 `lambdaEffects` は `[[]]`。 |
| `explicit` | `make (fn:0)` の表層は `lam(["n"], [Integer], Integer{v \\| v = var 1}, [], last(local 0))`。核は `dependentLam`、署名は `dependentFn`、本体は `ret(var 0)`。 `lambdaEffects` は `[[]]`。 |

`formal/` で `lake env lean -M 12288 --run <tmp>/WriteProbes.lean` を実行し、上の三つの corpus を版 18 で書いた。終了 0 である。最初に既存の `#guard` も含めて一時ファイルを評価したところ、Lean のインタープリタが `List.mapM.loop._at_.Benitoite.Exchange.Input.operationProgram.spec_4` を見つけられず終了 1 となった。この試行は判定に使わず、入力を組み立てる定義だけを使って実行ファイルへ渡した。

```sh
formal/.lake/build/bin/desugarDiff <tmp>/<入力>-corpus.json <tmp>/<入力>-desugar.json
formal/.lake/build/bin/surfaceCheck <tmp>/<入力>-corpus-v17.json \
  <tmp>/<入力>-builtins.json <tmp>/<入力>-stdlib.json golden <入力> <tmp>/<入力>-surface.json
```

手元の `surfaceCheck` は版 17 の読者であり、版 18 を渡すと `unsupported corpus exchange version: 18; regenerate with version 17` で終了 2 となった。表層の補足確認には、同じ局所入力を版 17 で組み立てた。版 18 固有の `issuerEffects` と `handlerObservations` はともに空で、型・式・定義を保った。補助表は L.03 で使った `localJson` と同じ空の表を版 8 で渡した。現行の版 18 での表層実行は未実施である。

| 入力 | 版 18 の独立脱糖 | 版 17 の表層検査 |
|---|---|---|
| `single-hole-control` | 終了 0。 `golden functions: matched=2 mismatched=0 outOfScope=0 excluded(check error)=0` | 終了 0。 `"definitions":2`、`"result":{"ok":true}`。 |
| `two-holes` | 終了 1。 `golden functions: matched=1 mismatched=1 outOfScope=0 excluded(check error)=0`。 `mismatch: golden/two-holes: make (fn:1): definition.body.ret.value` | 終了 1。 `"path":[0,1,1],"reason":"type or certificate check failed"`。 |
| `explicit` | 終了 1。 `golden functions: matched=0 mismatched=1 outOfScope=0 excluded(check error)=0`。 `mismatch: golden/explicit: make (fn:0): definition.body.ret.value` | 終了 1。 `"path":[0,0,1],"reason":"type or certificate check failed"`。 |

不一致の二件では、Lean 側で脱糖した核のタグが `lam`、独立期待が `dependentLam` であった。二件ともラムダ本体は一致し、`two-holes` の本体は宣言順の `[var 1,var 0]` を渡していた。

## 完了条件

| 条件 | 結果 |
|---|---|
| C5 の `dependentFn/dependentLam` を書き、宣言順・名前・効果・値の番号を照合する | Rust の書き出しは未実施。版 18 の独立脱糖と版 17 の表層で、上記の二入力に関する現行規約の差を確認した。 |
| L70 #4 の穴の下の結果・効果と、固定式を呼出しごとにソース順で評価する核を比較する | L.03 の固定入力の独立比較は上記のとおり成功した。Rust が書き出した依存する部分適用での比較は未実施。 |
| `l40-collections::main` を比較に戻し、`Benitoite.Map.map` を確認する | 未実施。基準の標本試験は `main` の一時許可と別入力 `MAP_SAMPLE` で通る。 |
| 逆変の部分型と、入れ子を含む一入力を検査する | 基準の `refinement_domains` で `o140_higher_order_contracts` と `generic_type_arguments_from_dependent_function_results` が成功した。R50.06 の入れ子の交換入力と逆変の比較は未実施。 |

## 基準版の局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。下表は基準版の結果である。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.76s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.46s`` |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `cargo test -p benitoite --lib exchange_tests` | 0。 `7 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out` |
| `cargo test -p benitoite --test desugar_export` | 0。 `75 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out`。 `export_rejects_dependent_function_type - should panic ... ok`、`export_corpus_sample_with_refined_stdlib ... ok`、`named::export_hole_argument_plans ... ok`、`export_connection_examples ... ok`。 |
| `cargo test -p benitoite --test named_arguments` | 0。 `22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| `cargo test -p benitoite --test refinement_domains` | 0。 `79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| `cargo test -p benitoite --lib` | 未実施。Rust ファイルの変更はない。 `runtime::io::http::tests` の 6 件は依頼に記載された sandbox の既知の失敗であり、今回は未観測である。 |

次の照合の出力は 0 行であり、終了状態は `git diff=0 grep=1` であった。 `git diff --check` も終了 0 であった。作業末の work、sandbox 外の試験、別機、全比較は未実施である。リポジトリの試験は追加していない。

```sh
git diff 813e55b7fdcb12b5074fc909a43eb1525ba129ff -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

C5 は `dependentFn` の引数を先行する束縛の下で読むと定めている。Rust が受理する部分適用にもこの規則を適用するには、Lean の表層で穴の型を読む束縛規約と、依存するかどうかの判定を決め直す必要がある。明示ラムダについても、依存する結果と効果を持つ表層の形と型付けを決める必要がある。選んだ規則を型検査・脱糖・交換の読者でそろえ、先行する穴を指す入力と外側の値を指す対照を Lean の入口で先に照合する。

Rust の核 IR では篩を消去する。再開時は既存の検査済みの式の型から依存列を復元し、同じ束縛規約の下で核の本体と結び付ける。篩の消去前後で署名を復元する経路の実装は未実施である。

## 再開

再開時の B_WORK と HEAD は `c86e45821203d42508013c72f0b991c2b2411a00` である。R50-L.03b が定めた corpus 18 の束縛順で表層注釈を書き、検査済みの式の型と Rust の核から `dependentLam` を書き出した。

### 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | `FnTy::is_dependent` に従い、依存する関数型は先行束縛と共に `dependentFn` に書く。非依存の関数型は各注釈からその関数の引数の束縛分を除き、外側の値の番号へ戻して `fn` に書く。篩の自己と入れ子の依存列の束縛を保護する。 |
| 同上 | 部分適用と明示ラムダの注釈は `expr_types` から書き、対応する核のラムダをソース位置で特定する。核との照合で篩を消去した型の一致と、ソースの注釈に対応する核の有無を検査する。外側の値の参照は、核に加わった一時変数と穴の束縛を含む番号へ移す。平坦な `lambdaEffects` は表層の番号で前順に書く。 |
| 同上 | 核の定義の頭は、篩を消去した署名が実際の核の頭に一致することを確かめた上で、検査済みの署名を出す。核が実際に選んだ順序比較の組込み演算子は、既存の表層の演算子表と同じ交換名へ写す。 |
| `crates/benitoite/tests/desugar_export.rs` | 旧 `export_rejects_dependent_function_type` を `export_dependent_function_type` に更新し、タグ、引数名、先行引数の番号を固定期待と照合する。標本の `l40-collections` を一時許可の使用なしで書き、元の `main` と `Benitoite.Map.map` の宣言を検査する。 |
| `crates/benitoite/tests/desugar_export/named.rs` | 実ソースから二穴の部分適用、依存する明示ラムダ、外側参照、潜在 Fail、固定式の評価順、入れ子と逆変を一入力に書き、核の手書き期待と照合する。 |
| `r50/r50.06/results.md` | 再開後の局所検査を記録する。 |

### 固定期待と test-audit の作成時の関門

| 試験 | 観察できる契約 | 捕まえる退行 | 既存の試験で届かなかった箇所 | 本番への差し込み口 |
|---|---|---|---|---|
| `export_dependent_function_type` | `dependentFn` の二番目の型で番号 1 が最初の引数を指す。引数名と型は宣言順である。 | 依存を失う、参照番号・引数名を取り違える。 | 旧試験は依存する型の出力を拒否することを検査していた。 | なし。既存の `named_type` を使う。 |
| `named::export_dependent_lambda_annotations` | 表層と核の交換で、二穴の依存と明示ラムダの依存を保持する。外側参照だけの場合は `lam` の引数型を外側へ戻す。核の固定式は生成したラムダの内側でソース順に評価し、実引数を宣言順に渡す。 | 自己と先行引数の取り違え、潜在効果の欠落、非依存ラムダの外側参照のずれ、固定式をラムダの外へ移す処置。入れ子の固定ラムダでは核の一時変数を数え忘れると実際の番号 4 が変わる。 | 旧 `export_hole_argument_plans` の穴には篩がない。Lean 側の手書き試験では Rust の束縛の移し直しを確認できない。 | なし。型検査、核の脱糖、既存の `Export::push` を使う。 |
| `export_corpus_sample_with_refined_stdlib` | 元の標本 `l40-collections.bnt` の `main` を比較可能な核と共に書き、使用した `Benitoite.Map.map` の宣言を同じ入力の表に書く。 | 元定義が対象外へ戻る、`Map.remove` のラムダの依存を失う、`Map.map` を標準宣言表へ載せ忘れる。 | 旧試験は `main` の対象外を許可し、標準宣言は別入力で検査していた。 | なし。既存の標本の書き出しを使う。 |

二穴の `twoHoles` は `x` の型で `n` を番号 1 として読み、`explicit` は結果の篩で `n` を番号 1 として読む。外側だけを参照する `outerLambda` の第二引数型・結果型は表層で番号 2・3、核の第二引数型は番号 1 である。`outerHole` の核の第二引数型は、外側に `apply` と `outer` があるため番号 2 である。入れ子の `nested` では第二引数の callback の引数型が最初の穴を読む。`effectContract` では潜在 Fail の型にだけ含まれる参照を番号 1 で書く。

`ordered` の核では、固定の `also(outer: outer)`、`fixed()` を穴の束縛の下でこの順に評価する。両式の `letIn` は生成ラムダの内側にある。最後の `choose` の実引数は番号 `[2, 0, 1]` であり、宣言順の `value, prefix, saved` に対応する。核の署名と `lambdaEffects` は `Fail[Integer]` を保持する。逆変の対照では、`n: 7` に対して `Integer` を受ける callback を Rust が受理した。callback の引数型を `Integer{v | v = 8}` にしたソースを `target/debug/benitoite check <tmp>/narrow-callback.bnt` で検査すると、終了 2 と `error[E0474]: the refinement condition is not satisfied` を得た。

### Lean の実入口による完了条件の照合

`formal/` で `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50 build desugarDiff surfaceCheck` を実行した。終了 0、`Build completed successfully (2107 jobs).`、`[lake-locked] wait=0s run=961s rc=0` である。作業木の `formal/.lake` を使った。

実入口への入力は上記の Rust 統合試験の書き出しから作った。局所比較に使う corpus は版 18、組込み表と標準宣言表は版 9 である。通常の書き手の版切替は R50.08c に割り当てられているため、この試行では版と C19 の必須欄を一時領域で設定した。

- `l40` は標本の corpus から `stdlib/l40-collections.bnt` の行を一件選んだ。利用者の操作・効果の表は空であり、比較する本体、型・操作・実装の表を保った。局所の独立脱糖では `issuerEffects` と `handlerObservations` を空で明示した。コンソールを使う標本の表層全体の検査は未実施である。
- `r50-dependent` は書き出した定義 15 件の頭・本体・注釈と網羅性の可視性の一覧を保った。定義に組込み関数・名前付き効果・ハンドラ・データ構成子・辞書の参照がないことを構造で確認した。篩と関数型、専用の Fail、利用者の関数参照は保持した。定義の可視性を読むために、元の `dataTypes` と組込み表の `dataDecls`・`summaries`・`supplementalData` を同じ組で渡した。当初それらの表を空で渡した試行は `unknown coverage view type: data:252` で終了 2 となったので、可視性の一覧を保持したまま元の表を戻した。
- 負例四件は `r50-dependent` と同じ定義と表で、各一箇所の表層注釈を変更した。期待する拒否位置は、ソースの定義順上の `twoHoles`、`explicit`、`contravariant`、`outerLambda` である。

```sh
formal/.lake/build/bin/desugarDiff <tmp>/<入力>-corpus.json <tmp>/<入力>-desugar-report.json
formal/.lake/build/bin/surfaceCheck <tmp>/<入力>-corpus.json \
  <tmp>/<入力>-builtins.json <tmp>/<入力>-stdlib.json golden <入力> <tmp>/<入力>-surface-report.json
```

| 条件・入力 | 終了と出力 |
|---|---|
| C5 と L70 #4、入れ子と逆変の正例 `r50-dependent` | 独立脱糖は終了 0。 `golden programs: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0`、`golden functions: matched=15 mismatched=0 outOfScope=0 excluded(check error)=0`。表層検査は終了 0、`"definitions":15,"result":{"ok":true}`。二つの依存の形と外側参照の対照を同じ入力で照合した。 |
| 最初の穴の型で番号 1 を参照する `forward-hole` | 表層検査は終了 1。 `"path":[0,1,1],"reason":"type or certificate check failed"` |
| 明示ラムダの結果を 8 に等しいとする `wrong-lambda-result` | 表層検査は終了 1。 `"path":[0,2,1],"reason":"type or certificate check failed"` |
| 7 を受ける契約に 8 だけを受ける callback を渡す `narrow-callback` | 表層検査は終了 1。 `"path":[0,13,1],"reason":"type or certificate check failed"` |
| 明示ラムダの第二引数の型の外側参照を番号 2 から 1 に変える `captured-outside` | 表層検査は終了 1。 `"path":[0,3,1],"reason":"type or certificate check failed"` |
| 元の `l40-collections::main` と標準宣言 | 独立脱糖は終了 0。 `golden functions: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0`。標本試験は元の入力と同じ標準宣言表で `Benitoite.Map.map` を確認した。途中の比較では順序比較の交換名 `%Integer.greater.refined` と核の旧名 `%Integer.greater` の差が出た。核で実際に選んだ組込みの番号を照合して既存の演算子表と同じ名に写すと一致した。 |

### 局所の Rust 検査

`CARGO_NET_OFFLINE=true` で実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.98s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.81s`` |
| `cargo fmt --all -- --check` | 終了 0、出力なし。 |
| `cargo test -p benitoite --lib exchange_tests` | 終了 0。 `7 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out` |
| `cargo test -p benitoite --lib` | 終了 101。 `2122 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out`。6 件は `runtime::io::http::tests` の sandbox の既知の失敗であり、ソケット操作の `Operation not permitted (os error 1)` であった。 |
| `cargo test -p benitoite --test desugar_export` | 終了 0。 `76 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out`。 `export_dependent_function_type`、`named::export_dependent_lambda_annotations`、`export_corpus_sample_with_refined_stdlib` が成功した。 |
| `cargo test -p benitoite --test named_arguments` | 終了 0。 `22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| `cargo test -p benitoite --test refinement_domains` | 終了 0。 `79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |

全 lib で失敗した 6 件は `continue_waits_for_writable_before_reading_body_and_sends_once`、`rejected_connection_closes_only_after_discard_limit`、`rejected_connection_closes_when_peer_shuts_down_write`、`rejected_connection_deadline_survives_registration_retry`、`resume_finishes_pending_response_without_replacement_bytes`、`stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` である。

```sh
git diff c86e45821203d42508013c72f0b991c2b2411a00 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行で、終了状態は `git diff=0 grep=1` であった。 `git diff --check` は終了 0 であった。

### 計画との差と申し送り

核の順序比較の交換名の差は、元の `l40-collections::main` を比較に戻した時点で検出した。同じ演算子表にそろえる処置を本単位に含めた。一時許可を使う入力は 0 件になった。許可を取る関数の署名の整理は R50.18、区間の独立交換の依存理由の解消は R50.12〜.14 の割り当てに従う。作業末の work、sandbox 外の試験、別機、全比較は未実施である。

依存する Fail の型は関数を引数に取る宣言で確認した。潜在効果の Fail の型だけが引数を参照する明示ラムダは、`benitoite check` が終了 3 で `internal compiler error` と `refinement name is not a value` を報告する。E0514 は出ない。明示ラムダの内部診断は docs/todo の TODO-360 に登録した。Fail の型が穴を指す部分適用は E0514 で拒否された。この二件の書き出しと比較は未実施である。上の `ordered` は Rust が受理した固定式と潜在 Fail を実入口で比較した結果である。
