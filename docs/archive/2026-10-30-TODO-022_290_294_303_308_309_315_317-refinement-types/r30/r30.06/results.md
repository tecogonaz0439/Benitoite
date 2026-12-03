# R30.06 実装の記録（中断）

2026-11-17。基準 B_WORK: `b7e61ec165daf00ed3362d80afb92afcbba45701`。作業場所は `<repo>`（依頼で指定した worktree）。git の書き込み操作はしていない。

## 状態と阻害条件

**未完了**。共通指示 2 の「他のファイルを直す必要が生じたら、直さずに報告する」に従い、触るファイルの追加の判断を求めて中断した。

固定署名どおり `BuiltinRef.ranges` を `Vec<RangeArg>` にすると、一覧にない `crates/benitoite/src/vm/dispatch/tasks.rs:435` の State 組込みの呼び出しがコンパイルできない。同ファイルの `dispatch` は `reference.arity` 個を読み、`with_ranges(&reference.ranges)` へ渡している。通常の引数と隠れた値を読み、隠れた値から閉じた範囲を解決する処理への接続が必要である。**tasks.rs は変更していない**。この追加の判断は未受領である。

署名の変更、Lean の規則の変更、VM の Call・TailCall・Perform・Return の枠配置の変更が必要という結論には至っていない。

## 変更したファイル

- `crates/benitoite/src/bytecode/asm.rs`
- `crates/benitoite/src/bytecode/codegen/analysis.rs`
- `crates/benitoite/src/bytecode/codegen/emit.rs`
- `crates/benitoite/src/bytecode/codegen/mod.rs`
- `crates/benitoite/src/bytecode/codegen/state.rs`
- `crates/benitoite/src/bytecode/codegen/tables.rs`
- `crates/benitoite/src/bytecode/codegen/tests.rs`
- `crates/benitoite/src/bytecode/liveness.rs`
- `crates/benitoite/src/bytecode/program.rs`
- `crates/benitoite/src/bytecode/verify.rs`
- `crates/benitoite/src/vm/dispatch.rs`
- `crates/benitoite/src/vm/dispatch/tasks/io.rs`

本ファイルも新規に作成した。

範囲の表・RangeArg・hidden・range_params の欄、範囲変数の捕捉の鍵、直接の関数呼び出しの範囲の値、関数と組込みを値にする閉包、組込みの生存情報、VM と待つ IO の範囲の読み取りを書いた。実行による確認はできていないため、これらは実装済みの完了報告ではなく、検査前の差分である。

## 完了条件

| 項目 | 状態 | 実行したコマンド・出力 |
|---|---|---|
| `vm::tests::hidden_ranges_reach_builtin_in_order` の三つの観測 | 未実施 | 試験未作成 |
| `range_parameter_io_runs_with_caller_instantiation` | 未実施 | 試験未作成 |
| `range_parameter_function_value_runs` | 未実施 | 試験未作成 |
| `nested_range_parameter_call_passes_through` | 未実施 | 試験未作成 |
| `bytecode::liveness::tests::hidden_values_are_read_by_builtin_calls` | 未実施 | 試験未作成 |
| `vm::tests::hidden_ranges_survive_io_wait` | 未実施 | 試験未作成 |
| `open range reached the bytecode generator` の残り2箇所 | 未達 | 下記の検索では emit.rs に3箇所（操作の呼び出し、メソッド、操作の値） |
| `bytecode::verify::tests::range_value_index_is_checked` | 未実施 | 試験未作成 |
| `--test call_allocations` の失敗0 | 未実施 | コンパイルの阻害条件あり |
| lib 全件 | 未実施 | コンパイルの阻害条件あり。既知の Http 6件も未実行 |
| heap-verify の `vm::` | 未実施 | コンパイルの阻害条件あり |
| gc-stress の `--test scoped_calls` | 未実施 | コンパイルの阻害条件あり |
| gc-mark-sweep,heap-verify,gc-stress の待つ IO の lib 試験 | 未実施 | 試験未作成 |

成功した完全名の `test result: ok. 1 passed` は無い。表の形の試験もまだ加えていない。

## 局所の検査

`cargo check -p benitoite --all-targets` を作成途中の型の照合に実行した（計画の途中の検査の一覧にはない追加コマンド）。最後の実行は次のエラーで終了101となった。

```text
error[E0308]: mismatched types
   --> crates/benitoite/src/vm/dispatch/tasks.rs:435:80
expected `&[RangeExpr]`, found `&Vec<RangeArg>`
error: could not compile `benitoite` (lib) due to 1 previous error
```

`cargo build -p benitoite --all-targets` も実行し、同じエラーで終了101となった。

`cargo fmt --all` を実行した後、`cargo fmt --all -- --check` は終了0（検査の出力なし）となった。`git diff --check` も終了0（出力なし）である。

`cargo clippy -p benitoite --all-targets -- -D warnings` は未実施。途中の bytecode・vm・scoped_calls・lib 全件の試験は未実施。work・release_stack・stack_probe は取りまとめの担当として実行していない。一つのコマンドが20分を超えた事例はない。

## test-audit の作成時の関門

現時点で変更した試験は、閉じた範囲の既存のコード生成の試験に対する表現の追従だけである。新しい観測試験は未作成である。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 閉じた範囲がコード生成で保持され、個数・種類の不正を検証器が拒む契約を維持する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 異なる閉じた範囲の同一視、範囲の喪失、異なる種類の範囲の受理で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 新しい試験を重ねず、同じ既存の試験を新しい RangeArg の表現へ追従させた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 新しい差し込み口は加えていない。依頼された観測試験も、既存の `IoRuntime.builtin_overrides` を使う予定であり未作成である。

テストの削除・ignore の追加は無い。新しい長い試験は無い。既存の開いた列の拒否試験は、今回の受理へ合わせて検査を作り替える前の状態である。完了前に必ず実装と一致させて実行する必要がある。

## 初期化の棚卸し

次を実行した。検索には返り値の型、構造体の宣言、impl も含まれる。実際の `CompiledProgram` の初期化は asm.rs・codegen/mod.rs・verify.rs の3箇所であり、全て ranges の欄を加えた。

```sh
git grep -n 'CompiledProgram {' -- crates/benitoite/src
```

```text
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:872:fn cancellation_program() -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:879:) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/runtime_test_support.rs:123:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/asm.rs:221:            program: CompiledProgram {
crates/benitoite/src/bytecode/codegen/mod.rs:166:            out: CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:19:fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:22:fn compile_files(files: &[(&str, &str)], main: bool) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:699:    fn program(code: Vec<Instr>, params: u16, regs: u16) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:712:    fn metadata_program() -> CompiledProgram {
crates/benitoite/src/bytecode/program.rs:332:pub struct CompiledProgram {
crates/benitoite/src/bytecode/program.rs:371:impl CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:662:    fn fixture(instr: Instr) -> CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:711:        let mut p = CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:1089:        fn reported() -> CompiledProgram {
crates/benitoite/src/external/tests.rs:2352:fn map_program(source: &str, wat: &str) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/runtime/report.rs:863:    fn chain() -> CompiledProgram {
crates/benitoite/src/runtime/report.rs:1064:    fn spawn_program() -> CompiledProgram {
crates/benitoite/src/runtime/run.rs:917:    fn compiled(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/numeric.rs:157:    ) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/tasks/tests.rs:18:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/exit_report_tests.rs:7:fn report_program(message: Option<&str>) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:838:fn output_program(texts: &[&str]) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1703:fn consecutive_calls_program() -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1793:fn deep_returns_program(depth: i64, count: i64) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:78:fn tree_program(depth: usize, shared: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:121:fn strings_and_survivor_program(count: usize, survivor: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:194:fn closure_program() -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:285:fn map_program(count: usize) -> CompiledProgram {

```

## 共通指示 9 の検索

```sh
git diff b7e61ec165daf00ed3362d80afb92afcbba45701 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致0行。grep の終了状態は1である。試験モジュールの外の該当行も無い。

## 計画からのずれと申し送り

- `tasks.rs` が触るファイルの一覧から漏れていたため、追加の判断を求めた。これが現在の阻害条件である。
- `private/AGENTS.md` はこの worktree に存在しない。
- 依頼文に写された単位の内容と、対象の units.md・signatures.md の間に実質的な食い違いは見つけていない。初期化の件数は、検索結果と実際の初期化を区別した。
- コード生成と VM の差分は未検証である。現時点の差分を受け入れ可能な状態と扱わない。
- 再開時は State の組込みを同じ範囲の解決へ接続し、既存の開いた列の拒否試験の更新、依頼された全試験の作成、途中の検査、完全名の個別実行、局所の最終検査を行う。

## 差分の行数

`git diff --numstat` による Rust の差分は、codegen/tests.rs が6行追加・6行削除である。他のファイルは試験と本体の混在を含み、合計496行追加・69行削除である（本記録の Markdown を除く）。新しい観測試験はまだ含まれていない。

## 続き（2026-11-17、取りまとめの 17:30 の判断による再開）

基準 B_WORK と HEAD はともに `b7e61ec165daf00ed3362d80afb92afcbba45701` である。前節の中断の記録は変更せず残した。追加で許可された State 組込みの読者を修正し、全ターゲットがビルドできるところまで接続した。git の書き込み操作、ネットワーク、サブエージェントは使っていない。`private/AGENTS.md` はこの worktree に存在しない。

### 再度の停止と、その根拠

**未完了。型検査の変更が必要になるため停止した。** 二つの範囲パラメータ R と S を持ち、両方を別の `File.readTextIn` へ渡すソースが、コード生成に入る前に拒否される。依頼の補足は「型検査の規則…の変更が要るときは、これまでどおり止めて報告する」と定めている。型検査は変更していない。

最小の再現入力は次である。`USES` を下表の三通りに置き換え、それぞれ一時ファイルへ保存し、ビルド済みの実 CLI `target/debug/benitoite check <入力ファイル>` を実行した。この CLI の検査は、停止条件の再現のために指定の局所検査へ追加した。

```bnt
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
function both[range R: path, range S: path](a: Scope.PathIn[R], b: Scope.PathIn[S]) -> Result[String, IOError] uses USES
 bind first <- try File.readTextIn(path: a)
 bind second <- try File.readTextIn(path: b)
 return Result.Ok(first + second)
end function
function main() -> Unit
 ()
end function
```

| USES | 終了 | 出力の行 |
|---|---:|---|
| `File.Read[R], File.Read[S]` | 2 | `error[E0419]: File.Read appears more than once in uses`（実際の表示では名前と uses をバッククォートで囲む） |
| `File.Read[R, S]` | 2 | `error[E0513]: invalid type or scope arguments for effect File.Read (expected type argument count: 0; scope arguments are not allowed)`（実際の表示では名前をバッククォートで囲む） |
| `File.Read` | 2 | `error[E0519]: effect readTextIn is not covered by one surrounding atom (notCovered)` が二つ（実際の表示では名前をバッククォートで囲む） |

`src/typeck/effects/declarations.rs` の `check_uses` は `resolved.scopes` にある閉じた範囲だけを重複の鍵に反映し、範囲変数 R と S の原子を区別しない。`src/typeck/decls.rs` の `uses_with_values` は、型引数として読む開いた範囲を一個のときだけ処理するため、`[R, S]` も通らない。Top の効果が開いた変数を覆わないのは既存の Lean に沿った拒否であり、その拒否は外していない。

観測試験の入力にも未調整の箇所が残る。利用者の関数値の範囲を選ぶ期待型は、現在 `typeck/calls.rs` が呼び出しの実引数へ設定する。新しい試験で用いた bind の注釈だけではこの経路に入らず、E0519 となる。再開時には既存の `typeck::tests::refinement::range_function_value_is_instantiated_at_use` と同じ、コールバックを実引数にする形へ試験の入力を直す必要がある。この点だけなら型検査の変更を要するとは判断していない。二範囲の本体の停止を解消しないまま試験を除く・期待を変えることはしていない。

### 変更したファイルと理由

パスは全て `crates/benitoite/` を起点とする。前回の差分を含め16ファイルである。

| ファイル | 理由 |
|---|---|
| `src/bytecode/program.rs` | 固定署名の RangeArg・hidden・range_params・範囲の表 |
| `src/bytecode/codegen/analysis.rs` | 範囲変数の読み取りと捕捉の鍵 |
| `src/bytecode/codegen/emit.rs` | 辞書の後の範囲の値、組込みの hidden、関数と組込みの値の閉包。操作の呼び出しと値の既存の拒否は同じ補助へまとめる |
| `src/bytecode/codegen/mod.rs` | 原型の範囲パラメータと初期化 |
| `src/bytecode/codegen/state.rs` | 原型の初期化 |
| `src/bytecode/codegen/tables.rs` | 組込みの開いた列と hidden の個数 |
| `src/bytecode/codegen/tests.rs` | この単位で受理する開いた関数・組込みのコード生成の既存試験を追従。操作・メソッドの拒否を保持 |
| `src/bytecode/liveness.rs` | arity + hidden の読み取りと試験 |
| `src/bytecode/verify.rs` | 隠れた値の番号・個数・レジスタ範囲と試験 |
| `src/bytecode/asm.rs` | 範囲の表・原型・組込みの初期化 |
| `src/vm/dispatch.rs` | Hidden の整数を範囲の表で閉じ、通常の引数だけを本体へ渡す |
| `src/vm/dispatch/tasks/io.rs` | 待つ IO の開始と完了で、同じ枠から Hidden を読み直す |
| `src/vm/dispatch/tasks.rs` | **今回追加の許可を適用**。State 組込みも arity + hidden を読み、共通の範囲の解決を使う |
| `src/vm/tests.rs` | 既存の builtin_overrides で範囲の列と待つ IO を観測する試験（入力の型検査で未達） |
| `tests/scoped_calls.rs` | 完了条件の三つの完全名に対応する実ファイルの IO 試験 |
| `tests/verify.rs` | 全ターゲットのビルドで判明した CompiledProgram の複写の ranges 欄の追加（初期化全箇所への追従） |

この results.md は追記である。Call・TailCall・Perform・Return の枠の作り方、標準署名、Lean、ヒープの内部の層を変更していない。範囲を解決できない場合に Top・空の列・最初の具体化を採用する処理は追加していない。観測試験で試した Top の効果宣言も拒否されており、実装の代替にはしていない。

### 完全名ごとの結果

各コマンドは rtk proxy 経由で実行し、生の test result の行を取得した。終了0で一件成功した四項目だけを、当該の試験の確認済みとする。観測試験はコンパイルに届かず、範囲の値と IO の再開の実行を確認したとはしない。

```sh
cargo test -p benitoite --lib -- --exact bytecode::liveness::tests::hidden_values_are_read_by_builtin_calls
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.01s
exit: 0
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_reach_builtin_in_order
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.08s
exit: 101
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_survive_io_wait
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.07s
exit: 101
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact range_parameter_io_runs_with_caller_instantiation
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.14s
exit: 0
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact range_parameter_function_value_runs
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.07s
exit: 101
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact nested_range_parameter_call_passes_through
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.10s
exit: 0
```

```sh
cargo test -p benitoite --lib -- --exact bytecode::verify::tests::range_value_index_is_checked
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.00s
exit: 0
```

### 局所の検査と構成ごとの件数


```sh
cargo test -p benitoite --lib bytecode::
```

```text
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 1976 filtered out; finished in 68.30s
exit: 0
wall time: 68.45 s
```

```sh
cargo test -p benitoite --lib vm::
```

```text
test result: FAILED. 160 passed; 2 failed; 6 ignored; 0 measured; 1850 filtered out; finished in 3.33s
exit: 101
wall time: 3.45 s
```

```sh
cargo test -p benitoite --test scoped_calls
```

```text
test result: FAILED. 36 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.97s
exit: 101
wall time: 3.11 s
```

```sh
cargo test -p benitoite --test call_allocations
```

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.54s
exit: 0
wall time: 12.04 s
```

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 1977 passed; 8 failed; 33 ignored; 0 measured; 0 filtered out; finished in 94.62s
exit: 101
wall time: 94.77 s
```

```sh
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
```

```text
test result: FAILED. 160 passed; 2 failed; 6 ignored; 0 measured; 1857 filtered out; finished in 13.10s
exit: 101
wall time: 51.68 s
```

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test scoped_calls
```

```text
test result: FAILED. 36 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.30s
exit: 101
wall time: 26.0 s
```

```sh
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2024 filtered out; finished in 0.11s
exit: 101
wall time: 44.93 s
```

最後の lib 全件の8失敗の内訳は、sandbox の既知の HTTP 6件と新しい観測試験2件である。bytecode は42成功、VM は160成功・2失敗・6 ignored、scoped_calls は36成功・1失敗、call_allocations は3成功である。heap-verify の VM も160成功・2失敗・6 ignored、gc-stress の scoped_calls も36成功・1失敗である。待つ IO の gc-stress の完全名も準備の型検査で失敗し、再開の実行には届いていない。

sandbox の既知の失敗の完全名は次の6件である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

`pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` を含む既定の深さの試験は成功した。既存の long の ignore はそのままで、新たな ignore はない。最初の途中の lib 全件も1977成功・8失敗・33 ignored（95.15秒）であった。その後の入力の調整後の最終の件数を上に記録した。

局所のビルド・lint・整形の結果は次である。

```sh
cargo build -p benitoite --all-targets
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.00s
exit: 0
```

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
error: very complex type used. Consider factoring parts into `type` definitions
   --> crates/benitoite/src/bytecode/codegen/mod.rs:127:21
error: wildcard match will also match any future added variants
    --> crates/benitoite/src/vm/tests.rs:2051:21
error: could not compile `benitoite` (lib test) due to 2 previous errors
exit: 101
```

これら二件は停止時点で未修正である。前者は `builtin_protos` のキーの型を別名に分け、後者は `VmStep::Finished` と `VmStep::Stopped` を明記して直せる機械的な lint の指摘である。lint の許可は追加していない。

```sh
cargo fmt --all
cargo fmt --all -- --check
git diff --check
```

整形後の check と diff の check は終了0である（検査の出力なし。rtk の案内を除く）。一つのコマンドが20分を超えた事例はない。最後の検査の一括実行も各コマンドへ1200秒の上限を付け、タイムアウトは無かった。work・release_stack・stack_probe は依頼の担当分担どおり実行していない。

観測試験の表の行は、`same call site`、`two parameters`、`function values reversed` である。現在の表の準備にある二範囲の定義と、関数値の注釈の定義が型検査に失敗するため、どの観測行も実行による確認は未達である。`builtinReader` と `capturedReader` の準備も加えたが、独立した実行の確認には至っていない。待つ IO の試験も同じ準備を使うため未達である。`range_parameter_function_value_runs` は Top の期待型を用いた未調整の入力による E0519 であり、実ファイルの読み取りへ到達していない。

生存情報の表の行は `Prim`・`Io` の二つで、それぞれ通常の引数一個と隠れた値二個が生きていることを確認した。拒否の行はレジスタ窓を一個狭めた場合である。検証器の表は `hidden=1, index=0` の受理と、`(hidden,index)=(0,0),(1,1),(1,65535),(2,0)` の拒否である。これらは Lean の型付けの規則を写した表ではなく、実行表現と検証器の契約を確かめる表である。

### test-audit の作成時の関門（続き）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

組込みへ届く範囲の具体化と順序、待つ IO の再開時の同じ列、生存情報の隠れたレジスタ、検証器の番号の上限、実ファイルの内容の保持を守る。観測試験の未達は上記のとおりである。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

範囲の値の受け渡しを省く、呼び出しごとに違う具体化を共有する、捕捉を失う、hidden のレジスタを生存から除く、表の番号の範囲を確かめない変更で失敗する。実 IO の試験は保持対象と結果の接続の退行を捕まえる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の実 IO は保持したパスの範囲の取り違えを観測できないため、VM の境界で既存の差し替えにより列を直接観測する。生存情報と検証器には、それぞれ窓の外の読み取りと壊れた番号の固有の危険がある。同じ実 IO の準備は三試験で共有した。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

新しい本番の差し込み口は追加していない。観測には既存の cfg(test) の IoRuntime.builtin_overrides を使い、ファイル読み取りという外部依存だけを置き換えた。処理系の段は本物をつないだ。

既存の試験の削除、ignore の追加、拒否の行の削減は無い。この単位が受理を名指しした TopFn と Builtin の既存のコード生成の拒否試験は受理の確認へ変更した。新しい試験の単独の成功は一件数十ミリ秒で、深さや長さを増やす試験は追加していない。観測・待つ IO の実行時間は入力の拒否のため未確認であり、gc-stress の待つ IO が数十秒以内で完走する条件も未達である。

### 初期化の再棚卸し

```sh
git grep -n 'CompiledProgram {' -- crates/benitoite/src
```

```text
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:872:fn cancellation_program() -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:879:) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/runtime_test_support.rs:123:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/asm.rs:221:            program: CompiledProgram {
crates/benitoite/src/bytecode/codegen/mod.rs:166:            out: CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:19:fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:22:fn compile_files(files: &[(&str, &str)], main: bool) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:699:    fn program(code: Vec<Instr>, params: u16, regs: u16) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:739:    fn metadata_program() -> CompiledProgram {
crates/benitoite/src/bytecode/program.rs:332:pub struct CompiledProgram {
crates/benitoite/src/bytecode/program.rs:371:impl CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:692:    fn fixture(instr: Instr) -> CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:741:        let mut p = CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:1119:        fn reported() -> CompiledProgram {
crates/benitoite/src/external/tests.rs:2352:fn map_program(source: &str, wat: &str) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/runtime/report.rs:863:    fn chain() -> CompiledProgram {
crates/benitoite/src/runtime/report.rs:1064:    fn spawn_program() -> CompiledProgram {
crates/benitoite/src/runtime/run.rs:917:    fn compiled(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/numeric.rs:157:    ) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/tasks/tests.rs:18:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/exit_report_tests.rs:7:fn report_program(message: Option<&str>) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:838:fn output_program(texts: &[&str]) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1703:fn consecutive_calls_program() -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1793:fn deep_returns_program(depth: i64, count: i64) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:78:fn tree_program(depth: usize, shared: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:121:fn strings_and_survivor_program(count: usize, survivor: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:194:fn closure_program() -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:285:fn map_program(count: usize) -> CompiledProgram {
```

宣言・impl・戻り値の型を含む一覧であり、実際の src の初期化は前回と同じ三箇所である。加えて `tests/verify.rs` の複写の初期化へ `ranges: p.ranges.clone()` を加えた。計画の27という数は初期化の数ではなく、検索の種類を混ぜた数であり、上の実測の一覧を残す。

### open range の検索

```sh
git grep -n 'open range reached the bytecode generator' -- crates/benitoite/src
```

```text
crates/benitoite/src/bytecode/codegen/emit.rs:467:            return Err(internal("open range reached the bytecode generator"));
crates/benitoite/src/bytecode/codegen/emit.rs:2001:        Err(internal("open range reached the bytecode generator"))
crates/benitoite/src/bytecode/codegen/tests.rs:1444:            format!("{error:?}").contains("open range reached the bytecode generator"),
```

本番は emit.rs の2箇所（メソッドと、操作の呼び出し・値が共有する補助）である。tests.rs に既存の拒否の確認の文字列が一箇所あるため、src 全体の grep は3行であり、「grep が2」の字面とは一致しない。この相違は、拒否の試験の期待を弱めずそのまま記録した。リポジトリの根の `src` ではなく `crates/benitoite/src` を指定した。

### 共通指示9の grep

```sh
git diff b7e61ec165daf00ed3362d80afb92afcbba45701 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+    let compiled = codegen(&lower, Arc::new(load.sources)).unwrap();
+    crate::bytecode::verify::verify(&compiled).unwrap();
+        .unwrap();
+    let compiled = codegen(&lower, Arc::new(load.sources)).unwrap();
+    crate::bytecode::verify::verify(&compiled).unwrap();
+    let id = crate::builtins::lookup_builtin("Benitoite.IO.File.readTextIn").unwrap();
+        .unwrap();
+            let live = compute_liveness(&p, ProtoIdx(0)).unwrap();
+            assert_eq!(live.live_in_at(0).unwrap(), &[1, 2, 3]);
+        let main = builder.proto("main", 2, 3).unwrap();
+            .unwrap();
+        builder.program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(0)];
+        builder.program.builtins[usize::try_from(b.0).unwrap()].hidden = 1;
+            .unwrap()
+            .op(Opcode::Prim, 2, u16::try_from(b.0).unwrap(), 0);
+        builder.code(main).unwrap().ret(2);
+        let mut program = builder.finish(main).unwrap();
+        verify(&program).unwrap();
+            program.builtins[usize::try_from(b.0).unwrap()].hidden = hidden;
+            program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(index)];
+    crate::bytecode::verify::verify(&program).unwrap();
+            vm.start_main().unwrap();
+                .insert(crate::builtins::lookup_builtin(decl.name).unwrap(), decl);
```

該当する全行は `codegen/tests.rs`、`liveness.rs` と `verify.rs` の mod tests、`vm/tests.rs` の試験の中である。試験のモジュールの外の該当行は無い。

### 計画からのずれと申し送り

- 前回の State 組込みの阻害条件は、追加で許可された tasks.rs の修正で解消した。全ターゲットのビルドも成功した。
- 二つの開いた File.Read 原子の宣言の問題を、型検査を変更せずに再現した。修正をこの単位に加えるか、前提の別単位にするかは取りまとめの判断が必要である。受理を広げる根拠と Lean の対応もその判断で確認する。
- 関数値の試験の入力は、既存の期待型を渡せる実引数の形へ直す必要がある。現時点の失敗を実行時の不具合と断定しない。
- 観測試験と待つ IO の試験、scoped_calls の関数値の試験、lib/VM/heap/stress の失敗0は未達である。clippy の二件も未解消である。ソースの追加差分は受け入れ可能な完成品とはしていない。
- 7時間の超過による分割ではなく、許可された範囲の外の型検査に関する停止である。.06a と .06b の完了も宣言しない。


## 続き（2）

2026-11-17。取りまとめの17:50の判断を適用した。基準 B_WORK は引き続き `b7e61ec165daf00ed3362d80afb92afcbba45701`、作業場所は `<repo>` である。前二回の記録は変更せず残した。担当範囲の実装・完全名の確認・局所検査を終えた。lib 全件の失敗は sandbox の既知の HTTP 6件だけであり、それ以外の失敗は0である。sandbox 外での HTTP の再確認と、work・release_stack・stack_probe・取り込みの受け入れは取りまとめの担当として残る。

### 今回の修正と判断

- 二範囲の `both` は `uses File.Read[R], File.Write[S]` とし、R を `readUnder` → `File.readTextIn`、S を `File.writeTextIn` へ渡す。読み取りの差し替えは範囲の suffix を `Ok(String)` で返し、書き込みの差し替えは範囲の suffix を既存の出力の捕捉へ記録して `Ok(Unit)` を返す。両方が独立に `ctx.ranges()` を読む。`both(a: a, b: b)` と `both(a: b, b: a)` を実行し、戻り値と出力の両方の順序を確かめた。同じ効果を重ねる宣言の制限を変えず、取り違えの観測という目的を保つための試験入力の変更である。
- 利用者関数の `reader` と統合の `range_parameter_function_value_runs` は、ラムダのコールバック実引数の期待型から範囲を決める。型検査の既存の `range_function_value_is_instantiated_at_use` と同じ形であり、型検査の規則は変えていない。
- 補助の `builtinReader` では、裸の `File.readTextIn` を返す形とコールバックへ渡す形を試したが、開いた範囲について E0519 となった。既存の部分適用 `File.readTextIn(path: _)` で同じ型の関数を作る形は受理・実行された。観測の表の `builtin values reversed` はこの部分適用の逆順呼び出しである。裸の組込みの値をソースから作る形を確認したとは扱わない。`ValKind::Builtin` の開いた値を扱うコード生成は前の差分のまま残している。
- 待つ IO は、同じ `forward` → `readUnder` の箇所を A・B で呼ぶ形に直した。開始時と完了時がそれぞれ枠から解決した範囲を結果へ含め、両者が一致することを独立に確かめる。
- clippy の複雑な鍵の型は非公開の `BuiltinProtoKey` へ分けた。試験の wildcard は `VmStep::Finished` と `VmStep::Stopped` の明示の腕にした。lint を許す属性は追加していない。
- メソッド・操作の拒否試験は、期待するメッセージの全文を `concat!` で構築する。同じ全文の contains による照合を保ち、完了条件の文字列検索が本番の停止箇所だけを数えるようにした。試験の削除、ignore の追加、拒否の行の削減はしていない。

今回の途中では E0519 と、拒否試験の照合の変更時の `error[E0609]: no field message on type bytecode::codegen::CodegenError` を確認した。後者は誤った欄の参照を直してから、影響を受けた完全名・bytecode・VM・lib・heap-verify の検査を再実行した。以下は修正後の最終の結果であり、途中の失敗を成功件数に含めていない。

### 変更ファイルと理由

パスはリポジトリからの相対パスである。この続きで新たな実装ファイルは増やしていない。前回までを含む全差分は次の16ファイルと本記録である。

| ファイル | 変更の理由 |
|---|---|
| `crates/benitoite/src/bytecode/asm.rs` | 範囲の表、範囲パラメータ、hidden の初期化 |
| `crates/benitoite/src/bytecode/codegen/analysis.rs` | 範囲変数を読み取りと捕捉の鍵に含める |
| `crates/benitoite/src/bytecode/codegen/emit.rs` | 隠れた範囲の値の生成、関数・組込みの値の閉包、操作の拒否の維持 |
| `crates/benitoite/src/bytecode/codegen/mod.rs` | 範囲パラメータの配置と原型、今回の鍵の型の別名 |
| `crates/benitoite/src/bytecode/codegen/state.rs` | 原型の範囲パラメータの初期化 |
| `crates/benitoite/src/bytecode/codegen/tables.rs` | RangeArg と hidden の組込みの表への登録 |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | 開いた関数・組込みの受理、操作・メソッドの拒否の維持 |
| `crates/benitoite/src/bytecode/liveness.rs` | arity + hidden の読み取りとレジスタ窓の試験 |
| `crates/benitoite/src/bytecode/program.rs` | 固定署名の RangeArg・hidden・range_params・範囲の表 |
| `crates/benitoite/src/bytecode/verify.rs` | 隠れた値の番号・個数・レジスタ窓の検証と試験 |
| `crates/benitoite/src/vm/dispatch.rs` | Hidden の整数を範囲の表で閉じ、通常の引数だけを本体へ渡す |
| `crates/benitoite/src/vm/dispatch/tasks.rs` | 追加許可に基づく State 組込みの同じ範囲の解決 |
| `crates/benitoite/src/vm/dispatch/tasks/io.rs` | 待つ IO の開始と完了で枠の同じ並びから範囲を読む |
| `crates/benitoite/src/vm/tests.rs` | 範囲の列・順序・捕捉・IO の再開の観測と今回の入力の修正 |
| `crates/benitoite/tests/scoped_calls.rs` | 保持対象の実 IO と関数値の実引数からの期待型の修正 |
| `crates/benitoite/tests/verify.rs` | CompiledProgram の複写の ranges 欄への追従 |

VM の Call・TailCall・Perform・Return の枠の配置、標準署名、型検査の規則、Lean、ヒープの内部の層は変更していない。範囲の値は宣言どおり辞書の後に置く。解決できない範囲、整数でない範囲の値、表の外の番号を Top・空の列・最初の具体化で埋める処理は追加していない。

### 完全名ごとの完了条件

コマンドは `rtk proxy` 経由で実行した。出力の test result の行を省略せず記す。

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_reach_builtin_in_order
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.58s
exit: 0
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_survive_io_wait
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.11s
exit: 0
```

```sh
cargo test -p benitoite --lib -- --exact bytecode::liveness::tests::hidden_values_are_read_by_builtin_calls
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.00s
exit: 0
```

```sh
cargo test -p benitoite --lib -- --exact bytecode::verify::tests::range_value_index_is_checked
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2017 filtered out; finished in 0.00s
exit: 0
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact range_parameter_io_runs_with_caller_instantiation
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.10s
exit: 0
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact range_parameter_function_value_runs
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.12s
exit: 0
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact nested_range_parameter_call_passes_through
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.11s
exit: 0
```

観測の表は Direct・Request の両方式で次の5行を実行した。A は `/a/**`、B は `/b/**` である。suffix はそれぞれ `["/a/**"]` と `["/b/**"]` になる。

| 行 | 結果の文字列に含む範囲の順序 | 捕捉した書き込みの出力 |
|---|---|---|
| `same call site` | A, B | 空 |
| `two parameters` | A, B | B, A |
| `function values reversed` | B, A | 空 |
| `builtin values reversed`（部分適用） | B, A | 空 |
| `lambda captures` | B, A | 空 |

待つ IO の結果は `A/A` に `B/B` を連結した文字列であり、開始と完了のそれぞれの観測を含む。開始時の列を完了時の列として流用していない。生存情報の表は `Prim`・`Io` の各行で通常の引数1個と隠れた値2個を生かし、窓を1個狭める拒否の行も実行した。検証器の表は `(hidden,index)=(1,0)` の受理と `(0,0),(1,1),(1,65535),(2,0)` の拒否を実行した。これらは実行表現の契約の表であり、Lean の型付けの定義を列挙した表ではない。

### 局所検査と構成ごとの件数

```sh
cargo test -p benitoite --lib bytecode::
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 1976 filtered out; finished in 70.32s
exit: 0
wall time: 70.44 s
```

```sh
cargo test -p benitoite --lib vm::
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 162 passed; 0 failed; 6 ignored; 0 measured; 1850 filtered out; finished in 3.40s
exit: 0
wall time: 3.55 s
```

```sh
cargo test -p benitoite --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.08s
exit: 0
wall time: 3.22 s
```

```sh
cargo test -p benitoite --test call_allocations
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.54s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.82s
exit: 0
wall time: 12.39 s
```

```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 1979 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 98.86s
exit: 101
wall time: 98.99 s
```

```sh
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 18.65s
test result: ok. 162 passed; 0 failed; 6 ignored; 0 measured; 1857 filtered out; finished in 13.21s
exit: 0
wall time: 33.16 s
```

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.53s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.41s
exit: 0
wall time: 9.89 s
```

```sh
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 16.96s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2024 filtered out; finished in 0.15s
exit: 0
wall time: 18.34 s
```

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.99s
exit: 0
wall time: 15.1 s
```

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.38s
exit: 0
wall time: 16.53 s
```

```sh
cargo fmt --all -- --check
```

```text
検査の出力なし
exit: 0
wall time: 4.41 s
```

lib 全件は sandbox の既知の失敗6件を含むため終了101である。ソケットの操作が `Operation not permitted (os error 1)` 又は `PermissionDenied` となる6件は次のとおりである。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

これら以外の失敗は0である。`pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` を含む既定の深さの検査は最終の lib 全件でも成功した。既存の ignored はそのままである。今回追加・修正した短い試験に10秒を超えるものはなく、gc-stress の待つ IO も数十秒以内で完了した。既存の call_allocations の全件の所要時間を、新しい長い試験の追加とは扱わない。一つの cargo コマンドが20分を超えた事例はない（各 cargo コマンドに1200秒の上限を設定した）。

最後の `git diff --check` も終了0（出力なし）である。

### test-audit の作成時の関門（続き（2））

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

呼び出しごとの具体化、複数の範囲の順序、関数値の捕捉、待つ IO の開始と完了の同じ範囲、隠れた値の生存情報、範囲の番号の上限、実ファイルの保持対象と返る内容を守る。今回の二効果への変更でも、二つの独立した ctx.ranges() の観測と入れ替えの検出を保つ。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

最初の具体化の使い回し、R と S の取り違え、関数値の範囲の捕捉の欠落、待つ間の隠れた値の消失、完了時に異なる枠を読む変更、生存情報から hidden を除く変更、表の番号の検査の欠落で失敗する。実 IO の試験は、保持した対象から内容が返るまでの接続の退行を捕まえる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

保持したパスの実 IO は範囲の取り違えを観測できないため、VM の出力の境界で範囲を直接観測する。待つ IO には開始時だけ正しいという固有の危険がある。生存情報と検証器は、それぞれレジスタ窓と壊れた番号を自分の境界で拒む。観測と実 IO はそれぞれ既存の共有の準備を使い、新しい重複試験は追加していない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

要しない。既存の cfg(test) の IoRuntime.builtin_overrides と出力の捕捉だけを使い、ファイルの外部依存を置き換える。処理系の中の段は本物をつなぐ。書き込みの差し替えも標準署名どおり Ok(Unit) を返す。

B_WORK との差分を、独立した試験ファイルと src 内の mod tests の境界で分けると、本番のコードは +518/-85 行、試験は +439/-21 行である。試験の削除や本番の簡素化を目的にした監査ではなく、この単位の新しい実行表現と観測の実装である。

### 初期化と停止箇所の再棚卸し

```sh
git grep -n 'CompiledProgram {' -- crates/benitoite/src
```

```text
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:872:fn cancellation_program() -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/file/resource_tests.rs:879:) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/builtins/funcs/runtime_test_support.rs:123:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/asm.rs:221:            program: CompiledProgram {
crates/benitoite/src/bytecode/codegen/mod.rs:165:            out: CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:19:fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/bytecode/codegen/tests.rs:22:fn compile_files(files: &[(&str, &str)], main: bool) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:699:    fn program(code: Vec<Instr>, params: u16, regs: u16) -> CompiledProgram {
crates/benitoite/src/bytecode/liveness.rs:739:    fn metadata_program() -> CompiledProgram {
crates/benitoite/src/bytecode/program.rs:332:pub struct CompiledProgram {
crates/benitoite/src/bytecode/program.rs:371:impl CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:692:    fn fixture(instr: Instr) -> CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:741:        let mut p = CompiledProgram {
crates/benitoite/src/bytecode/verify.rs:1119:        fn reported() -> CompiledProgram {
crates/benitoite/src/external/tests.rs:2352:fn map_program(source: &str, wat: &str) -> crate::bytecode::program::CompiledProgram {
crates/benitoite/src/runtime/report.rs:863:    fn chain() -> CompiledProgram {
crates/benitoite/src/runtime/report.rs:1064:    fn spawn_program() -> CompiledProgram {
crates/benitoite/src/runtime/run.rs:917:    fn compiled(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/numeric.rs:157:    ) -> CompiledProgram {
crates/benitoite/src/vm/dispatch/tasks/tests.rs:18:pub(super) fn compile(source: &str) -> CompiledProgram {
crates/benitoite/src/vm/exit_report_tests.rs:7:fn report_program(message: Option<&str>) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:838:fn output_program(texts: &[&str]) -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1703:fn consecutive_calls_program() -> CompiledProgram {
crates/benitoite/src/vm/tests.rs:1793:fn deep_returns_program(depth: i64, count: i64) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:78:fn tree_program(depth: usize, shared: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:121:fn strings_and_survivor_program(count: usize, survivor: bool) -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:194:fn closure_program() -> CompiledProgram {
crates/benitoite/src/vm/verification_tests.rs:285:fn map_program(count: usize) -> CompiledProgram {
```

検索には宣言・impl・戻り値の型を含む。実際の src の初期化は asm.rs・codegen/mod.rs・verify.rs の3箇所であり、tests/verify.rs の複写にも ranges を渡している。計画の27という数は初期化の数と一致しないため、実際の全検索行を上に残した。

```sh
git grep -n 'open range reached the bytecode generator' -- crates/benitoite/src
```

```text
crates/benitoite/src/bytecode/codegen/emit.rs:467:            return Err(internal("open range reached the bytecode generator"));
crates/benitoite/src/bytecode/codegen/emit.rs:2001:        Err(internal("open range reached the bytecode generator"))
```

2箇所。メソッドと、操作の呼び出し・操作の値が共有する拒否である。前回は拒否試験の期待する文字列も数えて3行になったが、今回は期待する全文の照合を保ったまま検索の対象を本番の2箇所に揃えた。

### 共通指示9の grep（最終）

```sh
git diff b7e61ec165daf00ed3362d80afb92afcbba45701 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+    let compiled = codegen(&lower, Arc::new(load.sources)).unwrap();
+    crate::bytecode::verify::verify(&compiled).unwrap();
+        .unwrap();
+    let compiled = codegen(&lower, Arc::new(load.sources)).unwrap();
+    crate::bytecode::verify::verify(&compiled).unwrap();
+    let id = crate::builtins::lookup_builtin("Benitoite.IO.File.readTextIn").unwrap();
+        .unwrap();
+            let live = compute_liveness(&p, ProtoIdx(0)).unwrap();
+            assert_eq!(live.live_in_at(0).unwrap(), &[1, 2, 3]);
+        let main = builder.proto("main", 2, 3).unwrap();
+            .unwrap();
+        builder.program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(0)];
+        builder.program.builtins[usize::try_from(b.0).unwrap()].hidden = 1;
+            .unwrap()
+            .op(Opcode::Prim, 2, u16::try_from(b.0).unwrap(), 0);
+        builder.code(main).unwrap().ret(2);
+        let mut program = builder.finish(main).unwrap();
+        verify(&program).unwrap();
+            program.builtins[usize::try_from(b.0).unwrap()].hidden = hidden;
+            program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(index)];
+    crate::bytecode::verify::verify(&program).unwrap();
+            vm.start_main().unwrap();
+                .insert(crate::builtins::lookup_builtin(decl.name).unwrap(), decl);
+                crate::builtins::lookup_builtin(observe_write_ranges::DECL.name).unwrap(),
+                        break (step, String::from_utf8(output).unwrap());
```

全行が codegen/tests.rs、liveness.rs・verify.rs の mod tests、vm/tests.rs の試験の中にある。試験のモジュールの外の該当行は0である。数値の as の変換はこの一覧にない。

### 計画からのずれと申し送り（最終）

- 取りまとめが指定した二効果への変更と、期待型の与え方の修正で前回の阻害条件を解消した。型検査の重複の判定や受理の規則には触れていない。
- 補助の組込みの値の観測は、既存の部分適用を使う形にした。裸の開いた組込みの値についての E0519 は上に記した。入力の調整であり、Top への置き換えは行っていない。
- `CompiledProgram {` の検索には初期化以外も含まれることと、検索先の src は `crates/benitoite/src` であることを実測どおり記録した。その他の共通指示とこの単位の節の写しについて、新しい食い違いは確認していない。
- work・release_stack・stack_probe は依頼の分担どおり未実施である。取りまとめには、sandbox 外の既知の HTTP 6件、完全名の再確認、work と最適化したビルドの深い再帰の検査、stack_probe、受け入れを引き継ぐ。ネットワークへの接続や git の書き込み操作は行っていない。
- 今回の続きは7時間の分割条件に達していない。署名・Lean・標準署名・ヒープの内部の層・呼び出しの規約の変更を必要とする新たな阻害条件はない。

## 取りまとめの確かめ・work・stack_probe

取りまとめ（Claude）が差分を読んだ。開いた範囲を Top や最初の具体化で埋める箇所は無い。Top の閉じた列を置く二箇所（組込みの範囲の既定の列）は、変更前と同じ既定であり、`RangeArg::Closed` で包んだだけである。sandbox の外で次を走らせた（基準 `b7e61ec165daf00ed3362d80afb92afcbba45701`）。

| 検査 | 結果 |
|---|---|
| work（自動の選択。統合テストの全て） | 終了 0、外側 565 秒 |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 143 秒 |

stack_probe の 13 形（checks.md 第7.3節）を測ると、`parentheses` が 491,520 バイト（R10b の最後の値）から 884,736 バイトに増えた。段ごとに測ると、構文解析の段だけで 868,352 バイトだった。関数の入口の枠を比べると、括弧の入れ子の一段ごとに通る `parse_paren` の枠が 192 から 672 バイトに増えていた。構文解析器はこの段で変えていないので、他のファイルの変更でインライン化の判断が変わり、誤りのときだけ通るタプルの読み取り（`read_tuple_expr`、E0217）がこの関数に入ったとみる。`read_tuple_expr` に `#[cold]`・`#[inline(never)]` を付けた（`src/syntax/parser/exprs.rs`）。振る舞いは変わらない。直した後の 13 形:

```text
call,all,996,3801088,7585792,7599
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2228224,2204
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,770048,1523712,1510
function-type,all,997,475136,933888,919
refined-type,all,499,262144,524288,1048
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,884736,1736704,1710
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

13 形とも R10b.44 の最後の値以下である（refinement-decomposition は 1,753,088 から 1,736,704 に減った）。直しの後に `cargo fmt --all -- --check`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo test -p benitoite --lib syntax::`（140 件成功）、`pipeline::tests::stages_fit_the_measured_stack_through_deep_operators`（成功）を走らせた。

申し送り: 同じ効果の、範囲変数だけが違う二つの原子（`uses File.Read[R], File.Read[S]`）は E0419 で断られる。この制限が Lean より狭いかを群 A のレビューで確かめ、狭ければ対応表に記録する。
