# R30.26 実装の結果

2026-11-18。基準 B_WORK は `2b8931bac6d97f6c8f8e24c29ddb3c5230a79b40`、ブランチは `m014/r30.26`。作業の根は `<repo>` である。git の書き込み操作は行っていない。

## 実装

外部の宣言の照合で、消去前の `scheme.ret` と `DeclaredTypes` としての `TypeckOutput` から、`outer_only: false` の計画を作った。引数に依存する述語には `EnvBinding::ExternalParams(&scheme.params)` を渡し、計画を共有の `ExternalSpec::result_check` に保存した。結果型の外側に篩が無くても、data の構成子の宣言した欄型の篩を保持する。篩が無い結果は None とする。

外部の共有入口の `call_with_usage` で `call_inner` の Ok の直後に `check_result` を呼ぶ。typed・dynamic・stateful・adapter の全経路と adapter の早期 return がここへ戻る。引数から環境を組み立て、共有の `runtime::refine_check::environment` と `accepts` で全入れ子を検査する。不成立と評価不能は `RuntimeError::ExternalRefinement { function, expected }`、計画・環境・値の形の不整合は既存の `Stop::Internal` とする。`outer_only` の計画も外部の結果の計画としては内部の不整合にする。値の走査は既存の明示の積み重ねを使い、再帰の関数へ大きな局所は足していない。

E0821 を型検査と診断表から撤去し、番号は欠番にした。停止の報告に R0602 を加え、`cargo run -p benitoite --example gen_skill` で生成 Skill を作り直した。固定署名以外の誤りの構成子は追加していない。

## 変更したファイル

以下は既存のファイルの変更である。

- `crates/benitoite/skill/references/diagnostics.md`
- `crates/benitoite/src/bytecode/liveness.rs`
- `crates/benitoite/src/bytecode/verify.rs`
- `crates/benitoite/src/diag/codes.rs`
- `crates/benitoite/src/external/adapter/limit_tests.rs`
- `crates/benitoite/src/external/adapter/report_tests.rs`
- `crates/benitoite/src/external/adapter/sharing_tests.rs`
- `crates/benitoite/src/external/check.rs`
- `crates/benitoite/src/external/convert.rs`
- `crates/benitoite/src/external/mod.rs`
- `crates/benitoite/src/external/runtime.rs`
- `crates/benitoite/src/external/runtime/adapter_tests.rs`
- `crates/benitoite/src/external/tests.rs`
- `crates/benitoite/src/external/text.rs`
- `crates/benitoite/src/external/types.rs`
- `crates/benitoite/src/refinterp/convert.rs`
- `crates/benitoite/src/refinterp/eval.rs`
- `crates/benitoite/src/refinterp/tests.rs`
- `crates/benitoite/src/runtime/mod.rs`
- `crates/benitoite/src/runtime/report.rs`
- `crates/benitoite/src/typeck/external.rs`
- `crates/benitoite/src/typeck/tests/refinement.rs`
- `crates/benitoite/testdata/external/README.md`

新しい golden の入力と期待は次のとおりである。`.wat` と `.wasm` は既存の root または records の部品の写しである。

- `crates/benitoite/testdata/external/refinement-ok/main.bnt`
- `crates/benitoite/testdata/external/refinement-ok/x.wasm`
- `crates/benitoite/testdata/external/refinement-ok/x.wat`
- `crates/benitoite/testdata/external/refinement-ok.exit`
- `crates/benitoite/testdata/external/refinement-ok.mode`
- `crates/benitoite/testdata/external/refinement-ok.stdout`
- `crates/benitoite/testdata/external/refinement-outer-failure/main.bnt`
- `crates/benitoite/testdata/external/refinement-outer-failure/x.wasm`
- `crates/benitoite/testdata/external/refinement-outer-failure/x.wat`
- `crates/benitoite/testdata/external/refinement-outer-failure.diag.json`
- `crates/benitoite/testdata/external/refinement-outer-failure.exit`
- `crates/benitoite/testdata/external/refinement-outer-failure.mode`
- `crates/benitoite/testdata/external/refinement-outer-failure.text.stderr`
- `crates/benitoite/testdata/external/refinement-field-failure/main.bnt`
- `crates/benitoite/testdata/external/refinement-field-failure/x.wasm`
- `crates/benitoite/testdata/external/refinement-field-failure/x.wat`
- `crates/benitoite/testdata/external/refinement-field-failure.diag.json`
- `crates/benitoite/testdata/external/refinement-field-failure.exit`
- `crates/benitoite/testdata/external/refinement-field-failure.mode`
- `crates/benitoite/testdata/external/refinement-field-failure.text.stderr`

この記録 `r30/r30.26/results.md` も新規に追加した。

### 許可された読者の追随と文書との差

- R30.26 の節は現在 `units.md` から `units-de.md` へ分かれている。依頼文の写しと該当節の内容には差が無かった。
- `src/cli/text.rs` は存在しない。実際の報告の読者 `src/runtime/report.rs` へ R0602 の腕を加え、英語の文言を `diag/codes.rs` に置いた。後続の R30.27 ではこの報告を出発点にできる。
- `src/external/types.rs`: 篩付きの複合型の子は走査で既に ABI の形になっている。従来の Refined の腕が基の型を再び構築し、`List[Pos]{...}` を `list<list<s64>>` にして E1009 にしたため、唯一の子をそのまま返す形へ直した。子の欠落・余りは既存の誤りにする。篩付き Unit は基の Unit と同じく WIT の結果を省き、篩の計画は保存して実行する。型検査の受理規則は E0821 の撤去以外に変えていない。
- `src/external/text.rs`: 新しい不整合の理由と、共有入口で読む既存の理由を定数に集めた。
- `src/refinterp/eval.rs`・`convert.rs`: 従来の Stateful の Unsupported を外し、既存の根の表で外部 handle を保持し、同じ共有の外部呼び出しへ接続した。根に戻せない形は既存の変換の誤りにする。言語の型・エフェクト・範囲の意味は変えていない。
- `skill/references/diagnostics.md` は手で編集せず生成した。新しい golden の説明を `testdata/external/README.md` へ足した。
- `ExternalSpec` の初期化の再集計は 10 箇所（本番 1、試験 9）。指定の grep の 16 行には構造体の宣言、impl、返り値型の行も含まれる。全ての初期化へ欄を追加した。

```text
crates/benitoite/src/bytecode/liveness.rs:821:                    spec: std::sync::Arc::new(crate::external::ExternalSpec {
crates/benitoite/src/bytecode/verify.rs:831:                spec: Arc::new(crate::external::ExternalSpec {
crates/benitoite/src/external/adapter/limit_tests.rs:27:    let spec = Arc::new(ExternalSpec {
crates/benitoite/src/external/adapter/report_tests.rs:31:    let mut spec = ExternalSpec {
crates/benitoite/src/external/adapter/sharing_tests.rs:29:    Arc::new(ExternalSpec {
crates/benitoite/src/external/check.rs:508:            let spec = Arc::new(ExternalSpec {
crates/benitoite/src/external/convert.rs:779:    fn spec() -> ExternalSpec {
crates/benitoite/src/external/convert.rs:780:        ExternalSpec {
crates/benitoite/src/external/mod.rs:264:pub struct ExternalSpec {
crates/benitoite/src/external/mod.rs:282:impl PartialEq for ExternalSpec {
crates/benitoite/src/external/mod.rs:287:impl Eq for ExternalSpec {}
crates/benitoite/src/external/mod.rs:288:impl ExternalSpec {
crates/benitoite/src/external/mod.rs:297:impl std::fmt::Debug for ExternalSpec {
crates/benitoite/src/external/runtime.rs:988:                spec: Arc::new(ExternalSpec {
crates/benitoite/src/external/runtime.rs:1044:            spec: Arc::new(ExternalSpec {
crates/benitoite/src/external/runtime/adapter_tests.rs:28:        spec: Arc::new(ExternalSpec {
```

## 完了条件の検証

各項目の完全名を指定し、一件が成功した出力を記録した。コマンドは全て `<repo>` から実行した。シェルでは出力を省かない `rtk proxy` を付けたが、以下は Cargo へ渡したコマンドを記す。

### 篩の層の保存

`cargo test -p benitoite --lib -- --exact external::check::tests::result_check_plan_keeps_nested_layers`（終了 0、13.75 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.13s
test external::check::tests::result_check_plan_keeps_nested_layers ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.39s
```

### data の欄だけの篩の保存

`cargo test -p benitoite --lib -- --exact external::check::tests::data_field_only_refinement_reaches_spec`（終了 0、0.24 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test external::check::tests::data_field_only_refinement_reaches_spec ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.12s
```

### typed・dynamic・stateful・adapter の受信

`cargo test -p benitoite --lib -- --exact external::tests::refinement_is_checked_on_every_route`（終了 0、0.77 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test external::tests::refinement_is_checked_on_every_route ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.67s
```

### 同じ三入力の VM と参照インタプリタの照合

`cargo test -p benitoite --lib -- --exact refinterp::tests::external_refinement_matches_vm`（終了 0、0.4 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test refinterp::tests::external_refinement_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.25s
```

### 結果型の篩の型検査での受理

`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::external_result_refinement_is_accepted`（終了 0、0.4 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test typeck::tests::refinement::external_result_refinement_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.27s
```

### 評価不能と不正な計画の停止

`cargo test -p benitoite --lib -- --exact external::tests::result_checks_stop_on_unevaluable_predicates_and_invalid_plans`（終了 0、0.51 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test external::tests::result_checks_stop_on_unevaluable_predicates_and_invalid_plans ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.39s
```

### WIT の戻り値を省く Unit の検査

`cargo test -p benitoite --lib -- --exact external::tests::unit_result_refinements_are_checked_without_wit_payload`（終了 0、0.18 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test external::tests::unit_result_refinements_are_checked_without_wit_payload ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.09s
```

### 表の試験の行

| 試験 | 行と期待 | Lean の対応 |
|---|---|---|
| result_check_plan_keeps_nested_layers | outer: 外側 1 層、alias-list: List の要素 1 層、nested: 内外 2 層、dependent: 引数 0 の環境 1 個、plain: None、record: 欄の List の内側 1 層 | externalCheck、externalCheckEach、externalCheckFields、RecordDecl.conDecl |
| data_field_only_refinement_reaches_spec | Box の Circle の欄の篩を保存、同じ欄が Integer だけなら None | externalCheck.data、externalCheckFields |
| refinement_is_checked_on_every_route | typed・dynamic・stateful・adapter × 成立・不成立、各経路で値 -1。成立は返却、不成立は ExternalRefinement。統計の経路名、直接の共有入口、VM、参照実行を照合 | externalCheckedOutcome |
| external_refinement_matches_vm | 引数に依存する成立、外側の不成立、外側が裸の data の欄だけの不成立。VM と参照実行の停止の値と出力が一致 | externalCheckedOutcome、externalCheck.refined、externalCheckFields |
| external_result_refinement_is_accepted | 外側の結果の篩、List の要素の結果の篩、空列の引数は受理。引数 [0] は E0474 | externalCheck、externalCheckEach、E_CallExternal |
| result_checks_stop_on_unevaluable_predicates_and_invalid_plans | accepted、unevaluable、hidden、missing-argument、shape、outer-only、missing-node。評価不能は ExternalRefinement、残る不正は Internal | externalCheckedOutcome、不整合は処理系の検査 |
| unit_result_refinements_are_checked_without_wit_payload | 結果は Unit、述語は 0 < a。引数 1 は成立、-1 は ExternalRefinement。両方とも WIT の結果なし | externalCheck.refined、externalCheck.base |

### 新しい golden 三入力

`BENITOITE_GOLDEN_FILTER=testdata/external/refinement- cargo test -p benitoite --test golden -- --exact golden_suite --nocapture`

```text
golden: 3 cases; differential (golden run and bench): 3 matched
check mode core IR: 0 matched
test golden_suite ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.73s
```

`refinement-ok` は終了 0、stdout は `42\n`。`refinement-outer-failure` は終了 1、R0602、関数 `add`、期待型 `Integer{x | 0 < x}`。`refinement-field-failure` は終了 1、R0602、関数 `receive`、期待型 `Box` である。三入力とも VM と参照インタプリタの比較が一致した。新規の診断の位置と履歴の形式は初期の期待を出力して保存し、その後 bless なしで検証した。期待した終了状態・停止の種類は独立した実行試験でも確認した。

### heap-verify と回収の強制

`cargo test -p benitoite --features heap-verify --lib external::`（終了 0、55.25 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 46.31s
test result: ok. 139 passed; 0 failed; 0 ignored; 0 measured; 1974 filtered out; finished in 7.72s
```

`cargo test -p benitoite --features gc-stress --lib -- --exact external::tests::refinement_is_checked_on_every_route`（終了 0、34.55 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 32.60s
test external::tests::refinement_is_checked_on_every_route ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.75s
```

`cargo test -p benitoite --features gc-stress --lib -- --exact refinterp::tests::external_refinement_matches_vm`（終了 0、30.08 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 28.52s
test refinterp::tests::external_refinement_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 0.34s
```

新しい試験に深い値・長いリストは足していない。新しい一件の実行時間は全て 10 秒未満であり、長い試験への分類は不要と判断した。

## 局所の検査と最後の回帰検査

`cargo build -p benitoite --all-targets`（終了 0、7.35 秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.23s
```

`cargo clippy -p benitoite --all-targets -- -D warnings`（終了 0、8.8 秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.68s
```

`cargo fmt --all -- --check`（終了 0、3.84 秒）

出力なし。終了状態は 0。

`cargo run -p benitoite --example gen_skill`（終了 0）。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.20s
wrote <repo>/crates/benitoite/skill/references/diagnostics.md
```

`cargo test -p benitoite --lib`（終了 101、110.65 秒）

```text
test result: FAILED. 2067 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 109.31s
```

`cargo test -p benitoite --lib external::`（終了 0、7.61 秒）

```text
test result: ok. 139 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 7.47s
```

`cargo test -p benitoite --lib refinterp::`（終了 0、5.2 秒）

```text
test result: ok. 46 passed; 0 failed; 1 ignored; 0 measured; 2059 filtered out; finished in 5.07s
```

`cargo test -p benitoite --test golden`（終了 101、73.13 秒）

```text
golden: 845 cases; differential (golden run and bench): 296 matched
check mode core IR: 71 matched
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 72.99s
```

### sandbox の既知の失敗

lib の `runtime::io::http::tests` のソケット操作の失敗 6 件と、golden の `network/` の 10 入力は sandbox の既知の失敗である。終了 0 としては記録しない。既知の失敗以外の失敗は 0 件である。最終実行の失敗の完全名と集計は以下に記録する。

```text
    runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
    runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
    runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
    runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
    runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
    runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

golden の失敗は次の 10 入力に限られる。Direct・Request ともソケットの操作が `Operation not permitted (os error 1)` で拒まれた。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

既存の `testdata/external/resource` は VM 側の期待と一致したが、参照側の大量の handle の保持で、既存のハーネスの資源枯渇の分類により差分比較から除外された。参照側は既存の不透明値と同じく根を実行の終わりまで保持する。四経路の成立・不成立の比較は上記の専用の試験で全て実行した。

`pipeline::tests::stages_fit_the_measured_stack_*` は途中の lib 全件でも走らせた。最後の実行の非 ignored の成功を以下に記録する。既定で ignored の長い 5 件は実行していない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
```

途中にも `cargo test -p benitoite --lib` を実行し、`test result: FAILED. 2064 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 109.40s` だった。この時点では既知の HTTP 6 件に加え、経路の試験が参照側 Stateful の Unsupported で失敗した。修正した後の最終実行では上記の既知の 6 件だけとなった。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   宣言の照合の出力が消去前の篩の全層を保つこと、外部の全受信経路で成立だけを返すこと、共有仕様が VM と参照実行へ届くこと、E0821 の撤去後も引数の義務を残すことを守る。Unit の ABI の省略と、不正な計画の停止も対象とした。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   消去後の型からの計画の構築、CtorDef.fields だけの参照、外側だけの検査、adapter の早期 return の迂回、参照側の計画の脱落、評価不能の成功扱い、Unit の結果の検査の省略で失敗する。複合型の ABI を二重に包む旧実装では保存の試験が E1009 で失敗し、参照側の Stateful の旧分岐では経路の試験が Unsupported("newCell") で失敗したことを実装中に確認した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の検査計画の部品の試験は ExternalSpec の保存を通らず、外部 ABI の試験は述語を受信時に検査しなかった。計画保存は check_externals、経路の検査は共有の call、伝達の比較は本物の脱糖・コード生成・VM・参照実行、診断は CLI の三入力を境界とした。同じ三入力を include して再利用し、経路の真偽と不正な計画は表にまとめた。従来の二つの宣言拒否の試験は結果の受理と引数の義務の拒否に更新し、引数を断る期待は保った。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。本物の Component Model の部品と pipeline を用い、本番の公開範囲・フラグ・試験用の引数は追加していない。dynamic の行は既存の adapter 欄を None にして既存の動的経路を選び、不正計画の行は既存の公開データの不正を共有の呼び出し入口へ渡す。

監査として消した試験はない。E0821 の拒否を受理へ更新し、同時に引数の拒否を残した。新しい公開の試験用の補助は無い。Rust の本番のコードは追加 103 行・削除 19 行（差分 +84）、試験のコードは追加 639 行・削除 26 行（差分 +613）である。生成物と golden の新規ファイルはこの行数に含めない。

## 共通指示 9 の grep

```sh
git diff 2b8931bac6d97f6c8f8e24c29ddb3c5230a79b40 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

以下の全行は試験のモジュールまたは試験専用のファイルの中であり、本番のコードの行は 0 件である。新規の数値の as 変換は無い。

```diff
+        let bytes = wat::parse_str(wat).unwrap();
+            .unwrap()
+            .unwrap()
+            .unwrap()
+            let plan = spec.result_check.as_ref().unwrap();
+                let CheckNode::List(element) = plan.nodes[usize::try_from(plan.root.0).unwrap()]
+                    plan.nodes[usize::try_from(element.0).unwrap()],
+                    plan.nodes[usize::try_from(plan.root.0).unwrap()],
+        let plan = record_spec.result_check.as_ref().unwrap();
+        let CheckNode::List(element) = plan.nodes[usize::try_from(field.0).unwrap()] else {
+            matches!(&plan.nodes[usize::try_from(element.0).unwrap()], CheckNode::Refined { layer, .. }
+                let plan = spec.result_check.as_ref().unwrap();
+                    plan.nodes[usize::try_from(plan.root.0).unwrap()],
+                    wat::parse_str(wat).unwrap(),
+            let mut checked = result.program.unwrap();
+                    Arc::make_mut(decl.spec.as_mut().unwrap()).adapter = None;
+            let core = pipeline::desugar_checked(&checked).unwrap();
+                    .unwrap();
+                .unwrap();
+                    assert!(spec.adapter.as_ref().unwrap().fallback_reason().is_none());
+            .unwrap();
+                    let constructor = program.externals.functions.iter().position(|r| r.spec.export == "[constructor]cell").unwrap();
+                    vec![call(&mut runtime, &program.externals, u32::try_from(constructor).unwrap(), ctx, &[Value::Int(-1)]).unwrap()]
+                let received = call(&mut runtime, &program.externals, u32::try_from(index).unwrap(), ctx, &args);
+                    assert_eq!(received.unwrap().as_int(), Some(-1), "{route}");
+                stats.json().unwrap()["routes"][route],
+                    expected: spec.result_check.as_ref().unwrap().expected.clone(),
+            vm.start_main().unwrap();
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+        .unwrap(),
+            &wat::parse_str(ADD).unwrap(),
+            .unwrap()
+            .unwrap()
+            .unwrap();
+        let owned = Arc::get_mut(&mut spec).unwrap();
+        let plan = Arc::get_mut(owned.result_check.as_mut().unwrap()).unwrap();
+                    &mut plan.nodes[usize::try_from(plan.root.0).unwrap()]
+                    plan.nodes[usize::try_from(plan.root.0).unwrap()]
+                plan.nodes[usize::try_from(inner.0).unwrap()] = CheckNode::Scalar(Sort::Boolean);
+        let mut runtime = ExternalRuntime::new(None).unwrap();
+                "accepted" => assert_eq!(received.unwrap().as_int(), Some(42)),
+        let mut runtime = ExternalRuntime::new(None).unwrap();
+        let program = checked.program.unwrap();
+        let core = pipeline::desugar_checked(&program).unwrap();
+                .unwrap();
+        vm.start_main().unwrap();
```

## 計画からのずれと申し送り

上記の読者の追随は、依頼文の明示の許可に従った。固定署名の変更、At と範囲の値の受理の規則の変更、標準の組み込みの署名の変更は無い。ビルド・clippy・fmt の失敗を残していない。一コマンドが 20 分を超えた例は無い。

途中の検査では、入れ子の ABI の二重化と参照側 Stateful の未対応を再現して修正した。試験用の record コンポーネントの型の書き出し漏れ、経路の部品を 3 引数でも dynamic と想定した準備の誤り、恒真の Unit の篩が正規化で消えることを考慮しなかった試験も修正した。Unit は環境の引数に依存する述語へ替えて成立・不成立を両方検証した。clippy が指摘した試験の enum の網羅性も許可を足さずに直した。

`check.sh --level work` は補足の指示に従って実行していない。取りまとめは sandbox の外で HTTP 6 件と network の 10 入力を再実行し、work、R10b の反例の final の列、受け入れを行う。R30.27 の報告の検査と R30.30 の設計書への反映は後続の担当へ申し送る。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base 3085f04a03b445b62e7043d142b15e8b600c9904`（自動の選択、統合テストの全て。golden の `network/` と lib の HTTP の6件を含む）、外側 666 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.7 秒。同じ別機の R30.23 の前は 71.4 秒）だった。ほかの選択した検査は全て成功した。
