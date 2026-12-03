# R30.27b の実装結果

2026-11-18。担当は Codex。基準 B_WORK は `a70f102f953cda535808f276846e5af9e15998d0`（`m014/r30.27b`）である。git は log・show・diff だけを読み、書き込みの操作はしていない。

## 対象と修正

RV-R30.D の所見5・6の e2・h0 と変種を直した。最小入力の全文は [RV-R30.D](../../reviews/RV-R30.D.md) の所見5・6、回帰試験の入力は [refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs) にある。篩の層と義務は残し、義務の照会を作る前の型と注釈の値の文脈を直した。署名、Lean、At と範囲の値の受理の規則は変えていない。

| 変えたファイル（`<repo>` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/context.rs` | 呼び出しの結果型の部分を、推論した型引数の行き先でも閉じる。e2 は出どころが閉じた `x < 5` でも、行き先に `x < ArgSlot(h, 0)` が残っていた。本体の注釈には、未解決のパターンの型変数から記録済みの値の由来を辿って型を渡す。名前付きの呼び出しを待つ局所も、既知の結果の外形を読む。再帰の枠を増やさないよう、この読み出しは `#[inline(never)]` の非再帰の補助へ置いた。 |
| `crates/benitoite/src/typeck/calls.rs` | 注釈の文脈を作る側が読む `PendingCall::annotation_result` を追加した。`Set.fromList(xs: ...)` の結果のように解決を待つ局所の、既知の署名の結果を読む。引数の対応・義務・結果の具体化は通常の解決に残す。部分適用の結果と通常の結果を混同しない。固定署名の変更はない。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `refinement_check_needs_annotation_when_ambiguous` の拒否行を修正した。元の `bind limit <- 5` の局所参照は Lean が受理するので、新しい受理・実行の表へ含めた。注釈の誤りに E0407 を重ねない拒否の契約は、整数として観測できない局所の関数値を使って保った。 |
| `crates/benitoite/tests/refinement_domains.rs` | 二つの表の試験を追加した。受理行は本物の型検査・脱糖・コンパイル・VM を通し、Direct と Request の両経路で、返り値・終了状態・報告を検査する。共通の `run_refinement` は強制 GC を使う。拒否行では診断のコードと内部エラーが無いことを確かめる。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.27b/results.md` | この記録。 |

`refine_lower.rs`・`proof/query.rs`・`proof/decide.rs` は読み、変更していない。照会の sort の検査を緩める必要はなく、入力を作る側を直した。`decls.rs` の整数幅の読み出しは検討の後に開始版へ戻し、差分に含めていない。既存の局所の受理を変えないためである。

## Lean の実入口との対応

Lean を実行した結果ではなく、実入口 `CheckAccept.checkProgramAccepted` から呼ばれる定義を読んで期待を決めた。Lean のビルド・交換の全比較は未実施である。

- 局所の注釈: `CheckOpen.checkBlockAt` の `.B_Bind` は `Γ.extend t` の下で後続を検査する。`CheckFormation.declaredTy` は篩の述語をその文脈で検査し、`declaredTerm` の `.var` は `Ctx.Readable` を使う。通常の局所である List・Set・String・整数は参照できる。`Term.Shape` の `.measure` は受け手の sort を検査する。h0 と Set・String の行の `0 <= measure` は `BuiltinSchema.candidates` の `measureNonnegative` による。
- 整数の局所の関係: `LetBindingSource.completeLetType`・`CheckValueBinding.bindingAt?` は値の項の関係を補完する。`n <- 5` からの関係で `0 <= n` を証明でき、`6 <= n` は証明できない。`Refinement.check` の局所の環境は `RefinementCheck.accepts` が読む。
- 依存する関数の結果: `CheckInfer.inferExprFuel` の `.call` は全引数を積んだ文脈で結果を検査し、`closeCallResult` と `CheckOuterValues.outerValues?` が外へ戻す。`h(n: 5)` の結果内の `n` を閉じた後、関数値の結果と `same` の型引数にもその型を使う。e2・関数値を直接渡す形・汎用関数を重ねる形を受理する。`Ty.LeQ.refine`・`CheckInfer.coerceExpr` は `x < 5` から `5 <= x` を導けないので、拒否行を断る。

## 完了条件の確認

### 修正前の失敗

開始版の CLI に、依頼文の最小入力をそのまま与えた。

```console
target/debug/benitoite check <tmp>/e2.bnt
終了 3
refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(37), index: 0 }))
target/debug/benitoite check <tmp>/h0.bnt
終了 3
refinement predicate has an unbound variable
```

追加した二つの回帰試験も、開始版の本番のソース（`git show B_WORK:<path>` で取得した calls.rs・context.rs・decls.rs）に一時的に戻して実行した。`finally` で修正後のソースを復元した。両方とも対象の内部エラーで失敗した。

```console
cargo test -p benitoite --test refinement_domains -- --exact dependent_function_result_local_obligations
refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(63), index: 0 }))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.15s
cargo test -p benitoite --test refinement_domains -- --exact refinement_annotations_read_inferred_locals
refinement predicate has an unbound variable
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.11s
```

### 修正後の完全名の確認

全て済み。最終のソースで完全名を一件ずつ実行した。

```console
cargo test -p benitoite --test refinement_domains -- --exact dependent_function_result_local_obligations
test dependent_function_result_local_obligations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.64s
cargo test -p benitoite --test refinement_domains -- --exact refinement_annotations_read_inferred_locals
test refinement_annotations_read_inferred_locals ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 1.25s
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_needs_annotation_when_ambiguous
test typeck::tests::refinement_check_needs_annotation_when_ambiguous ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.42s
```

| 試験 | 行 | Lean による期待と実行結果 |
|---|---|---|
| `dependent_function_result_local_obligations` | e2 | 受理。run で結果 4 を確認。 |
| 同上 | function value | `same(f)` を受理。run で結果 4 を確認。 |
| 同上 | nested generic | `same(same(r))` を受理。run で結果 4 を確認。 |
| 同上 | result still checked | `5 <= x` を求める行を E0474 で拒否。 |
| `refinement_annotations_read_inferred_locals` | h0 | `List.length(xs)` を参照する注釈を受理・実行。 |
| 同上 | set local | `Set.fromList(xs: [1, 2])` の局所の `Set.size(s)` を参照する注釈を受理・実行。 |
| 同上 | integer local | `n <- 5` の局所を参照する注釈を受理・実行。 |
| 同上 | string local | `String.characterCount(s)` を参照する注釈を受理・実行。 |
| 同上 | width local | Integer8 の局所を参照する Integer8 の注釈を受理・実行。 |
| 同上 | check local environment | 局所を参照する目標の `Refinement.check` を受理・実行。 |
| 同上 | integer outside bound | 局所の上限を超える 6 を E0474 で拒否。 |
| 同上 | negative length | 長さの上限を -1 とする行を E0474 で拒否。 |
| 同上 | different sort | Integer と String の等値を E0401 で拒否。 |
| 同上 | noninteger local | 整数として観測できない関数値を E0469 で拒否。 |
| `typeck::tests::refinement_check_needs_annotation_when_ambiguous` | ambiguous | 型が決まらない目標を E0407 で拒否。 |
| 同上 | invalid annotation | 定数を参照する注釈を E0469 だけで拒否。 |
| 同上 | invalid local annotation | 局所の関数値を整数として観測する注釈を E0469 だけで拒否。 |

受理行を直接 CLI でも実行した。e2・e3・h0・h3 は依頼文とレビューの入力であり、e3 は `same(f)`、h3 は `n <- 5` の参照である。h-set は上表の set local と同じ局所と注釈を持つ Unit の main である。

```console
target/debug/benitoite check <tmp>/<入力>.bnt
target/debug/benitoite run <tmp>/<入力>.bnt
e2 check: exit 0
e2 run: exit 0
e3 check: exit 0
e3 run: exit 0
h0 check: exit 0
h0 run: exit 0
h3 check: exit 0
h3 run: exit 0
h-set check: exit 0
h-set run: exit 0
```

## 局所の検査

型検査・証明器の途中の検査、測定済みのスタックの検査は次のとおり成功した。追加した呼び出しの読者を含む最終の回帰は、この後の lib 全件で確認する。

```console
cargo test -p benitoite --lib typeck::
test result: ok. 572 passed; 0 failed; 2 ignored; 0 measured; 1537 filtered out; finished in 45.65s
cargo test -p benitoite --lib proof::
test result: ok. 161 passed; 0 failed; 8 ignored; 0 measured; 1942 filtered out; finished in 0.23s
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2101 filtered out; finished in 1.45s
```

通常の 5 件（文の並び・ガードのフォールバック・再帰型・深い演算子・深い分岐）を途中で二度実行した。既存の長い 5 件の ignored は変更していない。

```console
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.07s
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.25s
cargo fmt --all -- --check
出力なし、終了 0
```

局所の検査の最後に、それぞれ全件を一度ずつ実行した。refinement_domains は全件成功した。lib は sandbox の既知の失敗6件だけであり、それ以外の失敗は0件である。終了0の全件成功とは記録しない。

```console
cargo test -p benitoite --lib
test result: FAILED. 2072 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.88s
終了 101
cargo test -p benitoite --test refinement_domains
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.34s
終了 0
```

**sandbox の既知の失敗**（全て `runtime::io::http::tests`）:

```text
continue_waits_for_writable_before_reading_body_and_sends_once
rejected_connection_closes_only_after_discard_limit
rejected_connection_closes_when_peer_shuts_down_write
rejected_connection_deadline_survives_registration_retry
resume_finishes_pending_response_without_replacement_bytes
stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前四件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後二件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。全件の実行でも `pipeline::tests::stages_fit_the_measured_stack_*` の通常の5件は成功した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   依存する結果型を局所と汎用関数へ渡す形、本体の推論した局所を篩の注釈で参照する形が、Lean の定義に従って受理・実行されることを守る。満たさない篩と sort の誤りは診断で断り、内部エラーにしない。既存の診断の試験は、注釈の誤りに E0407 を重ねない契約を保つ。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   e2 の型引数に元の ArgSlot が残る、局所のパターンの未解決の型変数だけを読む、名前付きの呼び出しを待つ Set の sort を読めない、又は篩の義務を捨ててしまう退行を捕まえる。元のソースで前二者の内部エラーを再現し、追加した二つの試験もその理由で失敗した。拒否行は、義務を落として成功させる直し方を捕まえる。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の環境の試験は主に関数の引数を参照し、h0 のような推論した bind の局所と、名前付き呼び出しを待つ局所を含まなかった。依存する結果の試験は、その結果を注釈なしで局所へ戻して汎用関数の型引数へ流す経路を含まなかった。二つの契約ごとに統合の表を一つ置き、共通の run_refinement と run_rows を使った。同じ入力を別の段の試験へ重ねていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の pipeline と VM の本物の入口を使う。annotation_result は本番の注釈の文脈を作るための読者であり、試験用の差し込み口ではない。調査用の出力は撤去した。

深い入れ子・長いリストは加えていない。新しい二件は一件あたり 0.64 秒・1.25 秒であり、10 秒を超えないので長い試験へ分けない。既存の試験は消しておらず、拒否行の数も減らしていない。本番のコードは +59/-3 行、試験は +129/-2 行（この記録を除く `git diff --numstat`）である。

## 共通の指示9の grep

```sh
git diff a70f102f953cda535808f276846e5af9e15998d0 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし、grep の終了 1、該当 0 行。試験のモジュールの内外ともに、説明を要する追加行は無い。`git diff --check` も出力なし、終了 0。

## 計画との差と申し送り

- `units.md` は群 D を `units-de.md` へ分割している。R30.27b の本文は `units-de.md` にあり、依頼文の写しと一致した。共通の指示の本文も一致した。private/AGENTS.md と docs/todo はこの worktree には無く、TODO-337 は隣接する本体の docs/todo/implementation.md を読み取りだけで確認した。
- 読者の追随は取りまとめの補足の許可に従った。追加した読者は calls.rs、注釈・義務の文脈は context.rs である。篩の述語の変換や証明器へ診断の言い換えを足していない。整数幅の読者の変更は既存の受理へ影響するので取り除いた。
- 調査中には、途中の整数幅の読み出しの変更による未使用の欄の警告、試験の Integer8 の観測に Integer のリテラルを書いた誤り、sort の不一致を狙う行で先に String の順序比較を禁じる診断へ届いた誤りを直した。最終の検査とは区別する。
- TODO-337 の三入力は全て終了 3 のままである。同じ直し方で解消する不具合ではなく、未確定の型の回復は変更していない。

  ```console
  target/debug/benitoite check <改造>/r10b/r10b.38c4/probes/outer-refined.bnt
  終了 3: refine obligation context has an unresolved type
  target/debug/benitoite check <改造>/r10b/r10b.38c4/probes/block-tester-return.bnt
  終了 3: refine obligation context has an unresolved type
  target/debug/benitoite check <改造>/r10b/r10b.26/probes/phantom_param.bnt
  終了 3: refine obligation has an unresolved type
  ```

- 一つのコマンドが20分を超えたものは無い。work は取りまとめが行うため未実施である。取りまとめは sandbox の外で既知の HTTP の失敗を確認し、単位の受け入れと取り込みを行う。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。既存の試験の入力の変更は、`bind limit <- 5` の後の注釈（Lean が受理する形）を、Lean も断る関数値の局所に替えたもので、拒否の行の数は保たれている。work は別機で走らせた: `scripts/check.sh --level work --base 05adebd3115dddc843dfcb67ed85632bce3e1ed8`（自動の選択、統合テストの全て）、外側 633 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.7 秒。同じ別機の R30.23 の前は 71.4 秒）だった。実行の途中で、取りまとめの手違いにより同じ別機の置き場の取り出しが R30.29 の版（この版に R30.29 の文書一つを足したもの。ソースは同じ）に切り替わったが、ソースが同じなので結果に影響しない。
