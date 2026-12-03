# R30.24 実装の結果

## 基準と実装の範囲

基準 B_WORK は `3f2fabd96bb5ac565ad3d3662aba682bcaa3ece3`。開始時の HEAD と一致し、差分は無かった。git の書き込み操作とネットワークへの接続は行っていない。作業場所は `<repo>` とする。

依頼文が指す R30.24 の節は、現在 [units-de.md](../units-de.md#r3024-refinementcheck-の-δvm-とコード生成) に分割されている。依頼文の写しと実装の指示の内容に食い違いは無かった。[signatures.md](../signatures.md) 第4.1・8.3・8.4節と、Lean の `RefinementCheck.run`・`delta`・`errorValue`・`ok` を読んだ。新しい改造や依存の更新は行わず、了承済みの単位を実装した。

コード生成は IR の `Arc<RefineCheckPlan>` をそのまま `BuiltinRef.refine` に保存する。組込みの参照の鍵には計画の `Arc` の同一性を含める。環境値は通常の引数の後ろへ並べ、`hidden` に数える。既存の生存情報は `arity + hidden` を読むため、計画の環境も呼び出しまで生存する。`BuiltinRef` の既存の `PartialEq`・`Eq` は保ち、追加した計画の欄を `Arc::ptr_eq` で比較する。

VM は隠れた範囲値を従来どおり照合し、その後ろの環境値を `CallCtx` と `PureCtx` へ渡す。検証器と実行器は、隠れた範囲値と計画の環境値の合計を照合する。検証器と組込みの本体は環境の番号と出どころも確かめる。型検査の受理規則、At の由来、範囲の値の受理規則、VM の呼び出しの枠の配置は変えていない。

組込みの本体は既存の `environment` と `accepts` を呼ぶ。真なら元の値を持つ `Result.Ok`、偽・評価不能なら `expected` に計画の型の表示を持つ `Result.Error(CheckError)` を作る。計画の欠落、外側だけでない計画、篩の層でない根、環境の不整合、読めない値の形は `Stop::Internal` となる。`CheckError` の構築を始める前に文字列のバイト数と一欄の値の大きさを確かめる。既存の組込みの番号を保ち、末尾の仮の登録を本体の登録へ差し替えた。

## 変更したファイル

以下のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更の理由 |
|---|---|
| `src/bytecode/program.rs` | 固定署名の `BuiltinRef.refine`、計画の同一性による比較 |
| `src/bytecode/codegen/tables.rs` | 計画の同一性を含む参照の鍵、計画の保存、隠れた環境値の件数 |
| `src/bytecode/codegen/emit.rs` | `RefineCheck` の停止を PRIM の生成へ差し替え。大きな処理は `#[inline(never)]` の補助に置く |
| `src/bytecode/codegen/mod.rs` | 読者の追随。参照の鍵の型を専用の非公開の型へ変更 |
| `src/builtins/iface.rs` | 固定署名の `PureCtx.refine_plan`・`hidden_values` と、VM から渡す文脈の欄 |
| `src/builtins/funcs/refinement.rs`（新規） | 型付きの組込み本体、評価不能と内部の不整合を確かめる2件の試験 |
| `src/builtins/funcs/mod.rs`、`src/builtins/table.rs` | 仮の本体を除き、末尾の登録を実行本体へ差し替え |
| `src/runtime/mod.rs` | `refine_check` の `#[cfg(test)]` を外す |
| `src/vm/dispatch.rs` | 読者の追随。隠れた範囲値と検査の環境値を区別して渡す |
| `src/bytecode/verify.rs` | 読者の追随。環境の件数・出どころを含めて隠れた引数を検証。既存の試験の構築に `refine: None` を追加 |
| `src/bytecode/asm.rs` | 読者の追随。計画を持たない組込みの参照と、その既存の試験に `refine: None` を追加 |
| `src/bytecode/liveness.rs` | 既存の試験の参照に `refine: None` を追加。生存情報の規則自体は変更不要 |
| `tests/refinement_domains.rs` | 完了条件12件。公開のパイプラインとVMの両実行方式を、回収を要求するヒープで実行 |

本書は新規の記録である。`codegen/analysis.rs` は計画付きの関数を葉として扱い、環境は App の引数として既に収集するので変更不要だった。R30.23 の申し送りに、この単位まで残す別の `#[cfg(test)]` は無かった。`#[allow(dead_code)]` は加えていない。

## sort の無い目標と T := Pos の根拠

根拠は [R30.10a の結果「処置の確認の新2」](../r30.10a/results.md#処置の確認の新2-根の-unobserved-と篩付きの具体化) と同じである。定義も辿り直した。`Context.lean` の `Ty.rawBind` が T を具体化し、`Normalize.lean` の `Ty.norm` の refined の腕は `Ty.refineNorm a.norm p` を呼ぶ。`RefinementNormalForm.lean` の `Ty.refineNorm` は、`Ty.core` と `Ty.refinementPredicates` と `Pred.conjuncts` を使い、内外の述語の列を `Ty.packRefinements`・`Pred.ofConjuncts` で一つの篩へまとめる。内側の述語を捨てる正規化ではない。

値は T、具体化の後は Pos の型を持つ。`typed_value_meaning_closed` と `ValueMeaning.refined_iff` により内側の Pos の述語は真であり、表層の型付きの述語へ閉じた値と環境を代入すれば必要な観測を得られる。これは R30.10a が確認した `Pred.ClosedObservable` と `Pred.evalClosed_complete` の条件である。この範囲では内側の述語の閉じた評価も some true となるので、連言全体の判定は静的な P の判定と一致する。静的な T の sort は無く、P は自己変数を観測できないため、計画は環境だけで P を評価する。

本単位では通常のソースから検査とVMまでを接続し、`refinement_check_none_sort_target` に Pos の正の値と、明示した `List[Pos]` の空リストを使う成功・失敗の行を追加した。具体化の型の表も読み、`sized` の型引数が実際に篩付きの型であることを確かめる。関数型の具体化と、具体的な関数型に付く篩も成功・失敗で照合する。任意の壊れた計画の評価不能を真とする根拠には使っていない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   統合試験は、消去前に作った計画がVMまで届き、呼び出しごとの環境と値を使って Lean の δ と同じ成功値・失敗値を返す契約を守る。型の表示、一度だけの引数評価、捕捉、多相関数の非観測の位置、再帰するdataとrecordも対象とする。本体の試験は、登録した型付きの入口から戻る値の形と、評価不能・不整合の区別を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   組込みの登録漏れ、計画をIDだけで共有する変更、環境の欠落や最初の値への固定、環境のレジスタの生存漏れ、捕捉の欠落、型パラメータの位置を最初のdata型として観測する変更、Set/Mapの検査の片方の省略、引数の再評価、評価不能を成功とする変更で失敗する。SetとMapは大きさを2と1にし、(true,true)・(true,false)・(false,false) を独立の期待とした。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   R30.23 の試験は型検査と脱糖の出力まで、R30.10a の試験はランタイムの評価器までであり、組込みの登録、コード生成の表、VMのレジスタと生存情報、関数値の実行を接続していない。統合試験の準備は一つの補助へまとめ、本物の段をつなぐ。本体の2件は登録の raw の入口で、表層から作れない壊れた計画と評価不能を渡す。単なるソース文字列の検索や内部の関数の呼出し方の試験は追加していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。`PureCtx` の読み口は固定署名そのものであり、`CallCtx.with_refinement` はVMが本番で使う。試験のためだけの本番の入口を追加していない。返却値と公開のコンパイル済みの計画を検査する。

既存の試験の削除、ignore の追加、拒否の期待の削減はない。新たに深い値や長い列を作る試験は加えず、再帰する値は小さな有限の値で接続を確かめる。大きさの走査そのものは R30.10a の既存の試験が担当する。

## 完了条件の試験の行

各行は成功と拒否を含む。統合試験の全てを `ExecMode::Direct` と `ExecMode::Request` の両方で実行し、`HeapConfig.stress = true` とした。Lean の定義名は各試験のコメントにも置いた。

| 完全名の末尾 | 行と確認内容 |
|---|---|
| `refinement_check_runs` | `443` は元の値を持つ Ok、`0` は Error。`expected` は正確に `Integer{x \| 0 < x}` の表示 |
| `refinement_check_on_list_length` | 非空 `[1]` は Ok、要素型を期待から決めた空のリストは Error |
| `refinement_check_on_record_refinement` | Span の low <= high の成功と逆順の失敗 |
| `refinement_check_value_evaluated_once` | 成功・失敗の両方で引数の関数を一度だけ呼び、出力は `value\nvalue\n` |
| `refinement_check_uses_runtime_environment` | 同じ関数の同じ検査の値4を n=5/3 で呼び、Ok/Error |
| `refinement_check_captured_environment` | n=5/3 を捕えた検査の関数値を局所に保存し、それを捕えた返却閉包を後で値4で呼んで true/false |
| `refinement_check_polymorphic_set_and_map_environment` | Integer と Shape の鍵。重複を含む入力から Set の大きさ2・Map の大きさ1を作る。n=1/2/3で `(true,true)` / `(true,false)` / `(false,false)` |
| `refinement_check_none_sort_target` | T=Integer・関数型・Pos それぞれで、xsの非空/空が Ok/Error。具体的な関数型の目標でも n=1/0 が Ok/Error。型引数の表から `sized` の篩付きの具体化が2箇所あることを確認 |
| `refinement_check_polymorphic_function_value` | 多相関数の局所の検査関数値、高階関数の引数、List[T]を捕えて返す閉包。長さ2に対して1は成功・2は失敗。最初の二つの結果は個別に照合。三つの計画の環境は全て `List(Unobserved)` |
| `refinement_check_polymorphic_environment_two_data_types` | タグ0を持つShapeとColorを、同じ `boundedBy[T]` へ渡す。長さ2/1の各境界の成功・失敗。直接の呼び出しと、`lambda(n) -> boundedBy(xs, n)` を返して後で呼ぶ形 |
| `refinement_check_environment_with_data_collection` | List[Shape]の具体的な宣言の環境。直接の検査と、検査の関数値を返して後で呼ぶ形。長さ2に対して1は成功・2は失敗 |
| `refinement_check_on_recursive_data` | Tree dataを欄に持つForest全体の篩は、枝と正のsizeで成功、葉またはsize=0で失敗。再帰するTree record自身の全体の篩は、正のvalueと非空childrenで成功、value=0または空childrenで失敗 |
| `builtins::funcs::refinement::tests::result_matches_delta_and_unevaluable_is_error` | 本体の登録入口で、Trueは元の443を持つOk、Falseと未束縛の変数を含む評価不能は型の表示を持つError。Errorのrecordが一欄であることも確認 |
| `builtins::funcs::refinement::tests::inconsistent_plan_or_environment_stops` | 計画の欠落、全入れ子の計画、篩の無い根、節点番号の欠落、環境値の欠落、ExternalArgumentの出どころ、scalarの種類の違いは全てInternal。正しい計画は値を返す |

## 計画からのずれと申し送り

- 固定署名の型の欄・構成子・引数・戻り値は変えていない。追加した欄と読み口は固定署名の指定どおりである。新しい誤りの構成子は追加せず、内部の不整合は既存の `Stop::Internal` と `InternalError` を使った。
- 読者の追随としてVM、検証器、assembler、コード生成の共有の表の型、既存の参照の試験も変更した。変更理由は上のファイルの表に記した。
- 試験の初回にはConsoleのimportの不足があり、実際の標準モジュールを取り込んで直した。依存したResultを直接 `isOk` の引数に書く形は既存のE0474で拒否されたので、診断が示すとおり局所へ束縛した。さらに依存した篩を持つ関数型をそのまま返して呼出し元へ公開する形では、既存の `IllSorted(UnboundVar(ArgSlot { ... }))` が出た。呼出し元でその関数型を注釈した試行でも `refinement predicate has an unbound variable` とE0401が出た。
- 上記の依存した閉包の戻り型は型検査を変更せず、外へ返す関数の結果型を `Result[Integer, Refinement.CheckError]` とする形で検査した。閉包内部では指定した篩付きの目標で `Refinement.check` または `boundedBy` を実行する。結果型から篩を忘れるのは試験の観測側だけで、成功・失敗の期待と環境の捕捉は保っている。nを捕える試験は検査の関数値を捕えたBooleanを返す観測用の閉包にした。この単位に型検査の修正は含めていない。
- `T := Pos` の失敗の行では、単なる `[]` だとTがPos以外へ推論されるため、空のリストに `List[Pos]` を明示した。型引数の表で成功・失敗の両方の具体化を確認した。
- 最初のコンパイルでは補助の値の型の名前を `Val`・`LVal` とした誤りが出た。既存の値の並びの入口と同じ `LowVal` に直した。本体の試験でValueを `assert_eq!` した箇所は、公開の `as_int()` で返却値を読む形に直した。最後の検査は修正後のソースで実施した。
- 参照インタプリタの明示の停止と、交換出力のunsupportedは残している。前者はR30.25の担当である。計画はIRの同じArcを保持しており、VMで作り直してはいない。
- 取りまとめのwork、sandboxの外のHTTP6件、単位のレビューと受け入れは未実施であり、取りまとめの担当である。`random_programs::random_differential` はこの単位で指定された局所の検査に含まれないため未実施である。

## 完了条件と局所の検査の実行記録

最終のRustソースに対し、以下をこの順で実行した。コマンドごとの制限を20分に設定し、超過したコマンドは無かった。

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 52.00s
```

終了状態: `0`。実測: 52.08秒。済み。

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.78s
```

終了状態: `0`。実測: 8.91秒。済み。

```sh
cargo fmt --all -- --check
```

出力なし。

終了状態: `0`。実測: 3.76秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_runs
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.18s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.20s
```

終了状態: `0`。実測: 1.76秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_on_list_length
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.18s
```

終了状態: `0`。実測: 0.32秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_on_record_refinement
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.17s
```

終了状態: `0`。実測: 0.32秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_value_evaluated_once
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.17s
```

終了状態: `0`。実測: 0.32秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_uses_runtime_environment
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.17s
```

終了状態: `0`。実測: 0.31秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_captured_environment
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.17s
```

終了状態: `0`。実測: 0.31秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_polymorphic_set_and_map_environment
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.18s
```

終了状態: `0`。実測: 0.32秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_none_sort_target
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.19s
```

終了状態: `0`。実測: 0.31秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_polymorphic_function_value
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.18s
```

終了状態: `0`。実測: 0.32秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_polymorphic_environment_two_data_types
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.18s
```

終了状態: `0`。実測: 0.33秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_environment_with_data_collection
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.18s
```

終了状態: `0`。実測: 0.33秒。済み。

```sh
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_on_recursive_data
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.35s
```

終了状態: `0`。実測: 0.48秒。済み。

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify --lib builtins::funcs::refinement
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 42.33s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2102 filtered out; finished in 0.01s
```

終了状態: `0`。実測: 43.62秒。済み。

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify --test refinement_domains
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 25.47s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.20s
```

終了状態: `0`。実測: 28.68秒。済み。

```sh
cargo test -p benitoite --lib
```

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 2058 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.32s
```

終了状態: `101`。実測: 101.70秒。sandbox の既知の失敗。

```sh
cargo test -p benitoite --test refinement_domains
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.15s
```

終了状態: `0`。実測: 2.26秒。済み。

lib 全件の失敗は次の6件だけで、すべて `Operation not permitted (os error 1)` または `PermissionDenied` だった。指定されたsandboxの既知の失敗である。この6件を除く失敗は0件である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

lib 全件中の `pipeline::tests::stages_fit_the_measured_stack_*` は通常の5件が成功し、長い5件は既存のignoreのままである。出力の成功行:

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```

途中にも lib 全件を実行し、`2058 passed; 6 failed; 33 ignored`、本体182.38秒だった。同じHTTP6件以外の失敗は無かった。最後の実行は上記の100.32秒である。新しい12件の統合試験は各0.17〜0.35秒、本体の2件を合わせたheap-verifyの実行は0.01秒だった。10秒を超える新しい試験は無く、長い試験への変更は不要と判断した。

## 共通の指示9の grep

実行したコマンド:

```sh
git diff 3f2fabd96bb5ac565ad3d3662aba682bcaa3ece3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は0行（grepの終了状態1）。本番のコードに該当する追加の行は無い。git diff は新規の未追跡のファイルを含まないため、新規ファイルも補って検索した。

```sh
rg -n '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)' crates/benitoite/src/builtins/funcs/refinement.rs
```

出力は次の3行であり、全て `#[cfg(test)] mod tests` の中である。

```text
100:                let Reply::Done(result) = (check::DECL.raw)(&mut call, &[Value::Int(443)]).unwrap()
105:                let payload = ctx.field(result, 0).unwrap();
115:                        ctx.str(ctx.field(payload, 0).unwrap()),
```

## 行数と最終の確認

- 本番のRust: 追加225行、削除22行（差し引き+203行）。
- 試験のRust: 追加562行、削除0行。既存の参照の構築への `refine: None` 8行を含む。
- 上記は新規の `refinement.rs` を含め、同ファイル内の試験を本番から分けて数えた。

`git diff --check` は終了0だった。取りまとめが担当するworkとsandboxの外のHTTP6件、レビューと受け入れは未実施である。担当の局所の実装・完了条件の個別検査・heap-verify・最後の回帰検査は、上記のsandboxの既知の失敗を除いて完了した。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。申し送りの「依存した篩を持つ関数型を返して呼び出し元へ公開する形の型検査の内部の誤り（`IllSorted(UnboundVar(ArgSlot))`、`refinement predicate has an unbound variable`）」は、取りまとめが四つの形（引数を参照する篩の結果を持つ閉包を返す形、関数値の `Refinement.check` を返して main で呼ぶ形、多相の関数から閉包を返す形、`String` の誤りの Result の形）で試したが再現しなかった（全て受理・実行が成功）。担当の入力が残っていないので、次に出たら入力を保存して docs/todo に登録する。設計者の指示（2026-11-18）で、work は別機（開発機より遅い arm64）で走らせた: `scripts/check.sh --level work --base 3f2fabd96bb5ac565ad3d3662aba682bcaa3ece3`（自動の選択、統合テストの全て）、外側 719 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.7 秒）だった。同じ別機の R30.23 の前後の同じ試験は 71.4・71.8 秒で、この単位による遅れは無いと判断する。lib は sandbox の HTTP の6件を含めて全て成功した。
