# R30.17d 実装結果

2026-11-18。実装担当: Codex。作業ディレクトリは `<repo>`、ブランチは `m014/r30.17d`、基準 B_WORK は `13d634c61631577a080fa306a39a404b55df548b` である。git の書き込み操作とネットワークへの接続は行っていない。`private/AGENTS.md` はこの worktree に無かった。依頼の写しと units.md の当該節の間に、実装を左右する食い違いはなかった。N1 のレビューの見立てと基準版の実際の検査順序には、下記の違いがあった。

## 変更と判断

| ファイル（リポジトリの根から） | 内容と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 利用者の範囲パラメータ付き関数にも既存の引数の先行検査が適用される理由をコメントにした。実行する処理は変えていない。 |
| `crates/benitoite/src/typeck/scope/lower.rs` | `ReadAt` にパイプの左辺の引数を保持し、パイプと try の内側を At の読み取りで辿る。式内のラムダは外側の由来を忘れて入り、その本体の直接の At の結果だけを束縛する。旧検査の `Record` は増やさない。ラムダ以外の既存の式内の本体では、新しい束縛の処理を有効にしない。 |
| `crates/benitoite/src/typeck/scope/local.rs` | パイプの左辺も直接の局所の成功値である場合だけ読む。成功値の番号と At の `Selected` の由来を従来どおり照合する。式内のラムダの束縛は `at_only` で At とその直接の拡大だけに限定し、旧 API や別名の由来を新設しない。 |
| `crates/benitoite/src/typeck/scope/accept.rs` | パイプに一律に Top を要求する分岐から、パスの射影・拡大だけを外し、`ReadAt` が認定した値を通常の被覆の判定へ渡す。旧検査とリクエストの判定は従来どおりである。未知のパイプの引数は、事実を持たないので従来どおり Top を要求する。 |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | N1 の呼出し元の範囲パラメータの有無と呼び出し・関数値の4行を、既存の期待型の表へ足した。内側の引数のソース範囲に E0519 が出ることを確かめる。At の式内の使用の表には、N2 の12行と N3 の4行を足した。 |
| `crates/benitoite/tests/scoped_calls/at.rs` | パイプの脱糖・コード生成・隠れた範囲の受け渡しを両 VM モードの実行で確かめる試験を一つ足した。 |
| `r30/r30.17d/results.md`（本書） | 完了条件、検査の出力、N1 の再現結果、判断を記録した。 |

N1 は通常の直接の呼び出しでは再現しなかった。基準版の `builtin_range_call` は名前と違って組み込みだけでなく利用者の範囲パラメータ付き関数も選ぶ。`calls::generate` はその引数を `evaluate_arguments(..., None, ...)` で先に検査する。このため、レビューの例の外側の関数の一般の署名は、内側の `checkUnder` の期待型にはならない。診断を表示する一時の計測でも、内側の `range_call_info` の期待は `None`、呼出し元の種類の列は範囲パラメータのない場合 `[]`、ある場合 `[Path]` であった。一時の計測のコードは除いた。

追加の4行は、外側に `witness: Scope.PathIn[S]` も与え、外側だけが未決定で失敗した結果に依存しないようにした。呼び出しと関数値のいずれも、内側の `checkUnder` を E0519 で断る。従って、`range_call_info`・`expected_result_ranges`・`function_value_ranges` の処理は変えていない。宣言の範囲変数を引数位置の期待へ渡さない既存の順序を、拒否の試験とコメントで固定した。

N2 は修正前に At のリテラルの値のパイプ射影で E0401 を再現した。修正後は At の成功値だけを通常の射影・拡大の判定へ接続する。範囲を Top や絶対形へ変換せず、起点付きと secrets の添字を保つ。未知の値の射影・異なる起点への拡大は E0519 のままである。ラムダの外側の事実は `Enter` で忘れ、ラムダ自身の本体の At からだけ由来を得る。

N3 の `MissingInput` の分岐は残した。入力に無い `ReadAt` を成功扱いにせず、既存の入力の停止として扱う。補間・record・二項演算・else-if を含む表の全行で内部の診断が無いことを確認する。

固定署名・標準宣言・Lean の定義は変更していない。後の単位のための `#[cfg(test)]` の項目、`#[allow(dead_code)]`、誤りの構成子の追加はない。追加した走査は既存の明示の作業列を使う。再帰する型検査の関数へ大きな局所や欄を追加していない。

Lean の対応は `Surface/ScopeRules.lean` の `projectRule`・`argIndex`、`Surface/ScopeLower.lean` の `analyzeExpr` と `Surface/ScopeState.lean` の `Run.enter`、`Surface/CheckInfer.lean` の `E_PipeCallDirect`・`E_TryResult`・`E_Lam`、範囲の具体化は `CheckArguments.head`・`Tel.instR` である。式内での由来の読み取りを増やしても、選んだ添字と型の被覆の判定は省かない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開境界で、宣言の範囲変数から未決定の具体化を作らないこと、式内で At の成功値を射影・拡大できること、未知の由来と異なる起点の拡大を断ること、入力の収集と読み取りの対応を守る。実行の試験はパイプの実引数と静的添字が両 VM モードへ届くことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 引数の先行検査をやめて呼び出し先の宣言の範囲変数を内側へ渡す、パイプの左辺の引数を未知扱いにする、try や式内のラムダを辿らない、`ReadAt` と入力の収集の条件が食い違う、未知の値に由来を与える、被覆を省く、といった変更で失敗する。実行の試験はパイプの脱糖で引数や範囲の列を落とすと失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の期待型の表は、外側の関数の範囲パラメータを持たなかった。既存の式内の表にはパイプ・try・リスト内のラムダ、N3 の各位置が無かった。主となる試験は既存の二つの表へ行を足した。実行の試験は型検査では見えないパイプの脱糖と VM の接続を、既存の共有実行器で確かめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常のソースを既存の型検査の入口と本番の pipeline・VM へ渡す。新しい本番の公開 API や試験用のフラグはない。

既存の行の削除・期待の緩和・ignore の追加はない。N1 は修正前から正しく拒否されることを固定する試験であり、不具合を再現した退行試験とはしていない。N2 は本番の変更前に既存の型検査の入口で E0401 を確認した。新しい深い入れ子・長いリストは無く、gc-stress 用の大きさの調整は不要である。式内の表は156個の小さい入力を順に検査するため合計で10秒を超えるが、一つの大きさを検査する試験ではない。通常の回帰で N2・N3 を確認するため長い試験には移さず、ignore は付けない。最終の所要時間は下記の出力に記録する。

## 完了条件の行

`typeck::scoped_calls_tests::range_parameter_from_expected_result_type` は既存16行と追加4行の計20行である。

| 行 | 期待 |
|---|---|
| annotation | `/a/**` を注釈から選び受理 |
| return | `/a/**` を return の期待から選び受理 |
| argument | 閉じた引数位置の期待から選び受理 |
| based | `{root}/a/**` を保持して受理 |
| secrets | `{secrets}` を保持して受理 |
| explicit top | 明記した Top で受理 |
| mixed input and result | 入力を優先し、不足する結果の範囲だけを補う |
| no expectation | E0519 |
| allowed effect only | E0519 |
| without caller range / result（追加） | 内側の呼び出しを E0519 |
| with caller range / result（追加） | 内側の呼び出しを E0519 |
| without caller range / function value（追加） | 内側の関数値を E0519 |
| with caller range / function value（追加） | 内側の関数値を E0519 |
| input agrees with expectation | 入力の `/a/**` を保って受理 |
| input conflicts with expectation | 入力を上書きせず E0401 |
| deferred input wins | 未解決の入力を待ち、その範囲で受理 |
| deferred input conflict | 入力を待ち、期待との食い違いを E0401 |
| declared effect only | E0519 |
| latent result effect | E0519 |
| result refinement remains an obligation | E0474 |

`typeck::scoped_calls_tests::at_value_projected_inside_expression` は次の26行を6つの文脈で実行する（計156入力）。文脈は `legacy literal`、`At absolute literal`、`At absolute expected`、`At based literal`、`At based expected`、`At secrets literal` である。At の受理行は、選んだ添字も元の絶対形・起点付き・secrets と一致することを検査する。旧 `checkPathIn` の文脈と各 At の文脈で受理・拒否を揃え、At の拒否では理由も照合する。

| 行 | 期待 |
|---|---|
| constructor argument | 受理 |
| match inside constructor | 受理 |
| function argument | 受理 |
| match arm | 受理 |
| pipe projection（追加） | 受理 |
| pipe widening（追加） | Top への明示の拡大を受理 |
| unknown pipe projection（追加） | E0519 / unknownSource |
| different pipe widening（追加） | E0519 / notCovered |
| try projection（追加） | 受理 |
| try widening（追加） | Top への明示の拡大を受理 |
| unknown try projection（追加） | E0519 / unknownSource |
| different try widening（追加） | E0519 / notCovered |
| lambda projection（追加） | リスト内のラムダ自身の At の成功値を射影して受理 |
| lambda widening（追加） | 同じ本体の At の成功値を Top へ拡大して受理 |
| lambda unknown projection（追加） | E0519 / unknownSource |
| lambda different widening（追加） | E0519 / notCovered |
| interpolation（追加） | 受理、内部の診断なし |
| record field（追加） | 受理、内部の診断なし |
| binary operand（追加） | 受理、内部の診断なし |
| else-if（追加） | 条件と枝の射影を受理、内部の診断なし |
| top widening | 受理 |
| unknown top projection | 受理 |
| partial application stays ordinary | 従来の Top の関数値として受理 |
| unknown narrow projection | E0519 / unknownSource |
| unknown narrow widening | E0519 / unknownSource |
| different index widening | E0519 / notCovered |

`--test scoped_calls at_pipe_projection_returns_resolved_absolute_path` は、pattern が `{root}/data/**`、対象が相対形 `a` の At の結果をパイプで射影し、VM の Direct・Request の両方式で `/project/data/a` になることを確かめる。実行器の cwd・root の代用値ではなく、固定の PathEnv の解決結果を要求する。

## 実装前の再現と途中の検査

N1 の4行を足して次のコマンドを実行した。この段階で既に E0519 による拒否が成立していた。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::range_parameter_from_expected_result_type
```

```text
test typeck::scoped_calls_tests::range_parameter_from_expected_result_type ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 1.66s
```

N2 の表を本番の変更前に実行し、At のリテラルのパイプ射影が失敗した。試験の準備時に二項演算の構文を直した後の結果である。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_value_projected_inside_expression
```

```text
At absolute literal/pipe projection:
code: Some(E0401)
message: "mismatched types"
text: "expected `Scope.PathIn`, found `Scope.PathIn[\"/data/a\"]`"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 2.45s
```

途中で深い入れ子のスタックの試験も実行した。既存の長時間対象の5件は ignore のままである。

```sh
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
```

```text
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2075 filtered out; finished in 1.35s
```

## 最終の検査

N1: 呼出し元の有無・呼び出しと関数値の拒否（20行）。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::range_parameter_from_expected_result_type
```

```text
test typeck::scoped_calls_tests::range_parameter_from_expected_result_type ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 1.62s
```

N2・N3: 式内の射影・拡大、入力と読み取りの対応（156入力）。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_value_projected_inside_expression
```

```text
test typeck::scoped_calls_tests::at_value_projected_inside_expression ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 12.44s
```

パイプの実行（Direct・Request）。

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_pipe_projection_returns_resolved_absolute_path
```

```text
test at_pipe_projection_returns_resolved_absolute_path ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.14s
```

全 lib と既知の sandbox の失敗の照合。

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.70s
```

深い入れ子のスタックの試験の再確認。

```sh
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
```

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2075 filtered out; finished in 1.36s
```

全 lib の6件は sandbox の既知の失敗である。すべてソケットの操作が `PermissionDenied`（`Operation not permitted`）になり、依頼に挙がった次の名前と一致した。これ以外の失敗は0件である。終了状態は101であり、「全 lib が終了0」とはしていない。取りまとめの sandbox 外での全 lib の確認を要する。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

局所の検査は次のとおりである。fmt の終了後に全 lib と上記の完全名の試験を実行した。

| コマンド | 出力の行・終了状態 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.00s``、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.98s``、終了0 |
| `cargo fmt --all -- --check` | 出力なし、終了0。先に `cargo fmt --all` で整形した |
| `git diff --check` | 出力なし、終了0 |

本番のコードは追加173行・削除58行、試験は追加174行・削除2行である。試験の削除2行は、record の準備を加えるための書式の差と、既存コメントの対応する Lean の定義名の訂正による置換であり、試験の行や期待を消したものではない。候補として削除した試験はない。


## 作業末の grep

```sh
git diff 13d634c61631577a080fa306a39a404b55df548b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                            usize::try_from(span.start.0).unwrap()
+                                ..usize::try_from(span.end.0).unwrap(),
```

2行とも `scoped_calls_tests.rs` の試験のモジュール内である。診断の primary の範囲が内側の引数を指すことを確かめるため、バイト位置を変換している。本番のコードの該当行は0行である。

## 計画からのずれと申し送り

N1 の受理は基準版で再現しなかったため、範囲の候補を集める三つの関数に処置を重ねず、既存の先行検査を試験とコメントで固定した。レビューの見立てと実装の違いとして取りまとめへ申し送る。N2・N3 は名指しされた範囲で処置した。指定外の読者を変更する追随の許可は使っていない。

`check.sh --level work` は依頼の補足に従い取りまとめが実行するため、この単位では未実施である。外部の LLM の呼び出し・測定・セキュリティ勧告の再照合は、この単位の割り当てには無く未実施である。20分を超えたコマンドはない。最終の build・clippy と Rust の試験の各コマンドには1200秒のタイムアウトを付けた。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。パイプ・`try`・式の中のラムダの At の値は、旧 `checkPathIn` と同じく由来を読み、未知の値や別名から由来を作らない。N1 は今の版で既に断られることを試験で固定した（`calls.rs` は説明のコメントだけ）。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 13d634c61631577a080fa306a39a404b55df548b`）を走らせ、終了 0、外側 590 秒だった。これで群 B のレビューの条件の処置を終えた（`r30/results.md` の群 B の節）。
