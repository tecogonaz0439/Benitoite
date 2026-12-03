# R10b.38c4 三相化の段4の結果

担当範囲の最終結果は完了である。全2,678入力の全文の差0、性能は群C前の0.960倍・1.009倍、確保量は基準以下、スタック10件成功、指定の局所の検査は既知の環境の失敗を除き成功した。続きの詳細は「続きの作業（取りまとめの判断の後）」以降に記す。それより前の未完・回答待ち・性能未達の記述は、範囲追加の判断を受ける前の記録である。

## 基準と範囲

B_WORK は `f02ab928669d05369aacdf68e18f46b2a43438c8` であり、開始時の HEAD と一致した。開始時の差分は無かった。git の書き込み操作、ネットワークの利用、work の実行は行っていない。依頼の補足に従い、work と sandbox の外の全件の検査、short の比較と受け入れは取りまとめが行う。`private/AGENTS.md` はこの worktree には無かった。

正とした文書は設計案の第3.6節・第6節の段4、units.md の同単位、段2の補足1〜10と段3の追加の判断である。依頼の写しと正の文書の対象の食い違いは無い。

基準版と群Cの前の版 `35f7b097bb7558431b2318bb09d61988b30e250f` は、それぞれ `git archive` を `<repo>/target/r10b38c4/base` と `<repo>/target/r10b38c4/old` に展開し、そこで `cargo build --offline --release -p benitoite --bin benitoite` を実行した。

| 版 | 出力の行 | 終了 |
|---|---|---:|
| 基準 | `Finished release profile [optimized] target(s) in 3m 50s` | 0 |
| 群Cの前 | `Finished release profile [optimized] target(s) in 3m 45s` | 0 |

## 待ちの逐次撤去

比較は `../r10b.38c2/capture.py` を用い、全ての探り・testdata・性能入力の `check --diagnostics=json` の終了状態・標準出力・標準エラーの全文を比較した。収集対象は2,678本である。基準版の収集の出力は `{"total": 2678, "timeout": 0, "elapsed": 16.744192583}`、終了0だった。

| 順序 | 操作 | 本数 | タイムアウト | 全文の差 | 判断 |
|---|---|---:|---:|---:|---|
| 1 | try の結果を `refined_results` へ足す列を撤去 | 2678 | 0 | 0 | 採用 |
| 2 | `eager_refined_results` を撤去 | 2678 | 0 | 2 | 復元 |
| 3 | 名前付き呼び出しの結果を `refined_results` へ足す処理を撤去 | 2678 | 0 | 1 | 復元 |
| 4 | `refined_bind_destinations` を撤去 | 2678 | 0 | 0 | 採用 |
| 5 | `eager_refined_bindings` とその専用判定 `waits_for_refined_binding_flow` を撤去 | 2678 | 0 | 0 | 採用 |
| 6 | `awaiting_calls` の待ちを撤去 | 2678 | 0 | 4 | 復元 |
| 7 | `PendingCall::result_waits` を撤去 | 2678 | 0 | 0 | 採用 |
| 8 | `ret_may_contain_refinement` による構成子の結果の待ちを撤去 | 2678 | 0 | 1 | 復元 |
| 9 | `pending_join`・`waits_for_join` による合流の待ちを撤去 | 2678 | 0 | 6 | 復元 |
| 10 | `link_join` と `join_links` への登録を撤去 | 2678 | 0 | 2 | 復元 |
| 11 | `pattern_binding_vars`・`mentions_refined_binding` によるパターンの束縛の待ちを撤去 | 2678 | 0 | 0 | 採用 |

削除2では `rv-d-probes/t06.bnt` のラムダの本体の E0401（期待 `Boolean{v | v = true}`、実際 `Unit`）が消え、E0416だけになった。`rv-d-probes/y17.bnt` では既存の E0454 に加えて E0474 が増えた。削除3では `rv-d2-probes/h06.bnt` の E0401 の期待と実際（String / Integer）が逆転し、注記が戻り値の契約から呼び出しの引数へ変わった。受理・拒否は変わらないが、全文一致が条件なので戻した。

削除6では削除2・3の3本に加えて `rv-c-probes/d28.bnt` が受理から E0474 に変わった。これは部分適用 `pick(a: x, b: _)` を `h(b: m)` で呼んで篩付きの型へ返す形である。削除8では `rv-d-probes/y17.bnt` に E0474 が増えた。どちらも削除を戻した。`contains_unresolved_var` は `signature_is_refinement_free` の引数・結果・失敗型の確定性の検査にも必要であり、設計案の「result_may_be_refinedだけが使う」とは現状が異なる。その用途を残す。

削除9の差は `r10b.31/probes/c-f02-arm-join-contra.bnt`・`c-f04-arm-lambda-param.bnt`、`rv-e-probes/p/j03.bnt`・`g03.bnt`、`rv-d-probes/e04.bnt`、`rv-c-probes/g03.bnt` の6本で、全て拒否のまま診断の符号・型・注記が変わった。特に `e04` は E0401 から E0519 へ変わった。削除10の差は `c-f04` と `e04` の2本で、`c-f04` では E0454 の期待する引数名と実際の名前、診断の順序も変わった。したがって `pending_join`・`waits_for_join`・`link_join`・`join_links` は、芯と範囲・診断の順序を保つために全て残す。合流の待ちを広げる変更や、`decide_joins` の順序の変更はしていない。

### 最終の全文比較

各段の実行は `python3 target/r10b38c4/step.py <段の名前>` で行った。この一時の補助は、各段のソースで `cargo build --offline -p benitoite --bin benitoite` を実行し、次の収集器を呼び、そのJSONの各キーの値を基準のJSONと比較するものである。受理・拒否の期待は作らず、終了状態・標準出力・標準エラーの全てをそのまま比較した。差が出た段は表のとおり復元し、復元した状態から次の段を始めた。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite target/r10b38c4/logs/final.json
```

最終のビルドは ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.74s``、終了0だった。収集と比較の出力は次のとおりで、終了0だった。

```json
{"total": 2678, "timeout": 0, "elapsed": 59.038043333999994}
{"step": "final", "total": 2678, "diff": 0, "elapsed": 64.97525962499999}
```

本番から撤去したのはtryの結果の列、`refined_bind_destinations`、`eager_refined_bindings`とその専用判定、`result_waits`、パターンの束縛の専用の待ちである。残した待ちは単に層を決めるためだけのものではなく、解く順序による誤りの回復と、どの契約の誤りを先に報告するかにも作用している。t06・y17・h06はその差を示し、d28は受理そのものに影響が残ることを示した。これを別の待ちの集合に置き換える修正は入れていない。

## 性能の調査

CPUサンプリングは sandbox の制約で取得できなかった。`samply record --save-only --unstable-presymbolicate -o <repo>/target/r10b38c4/logs/base-profile.json.gz -- <基準版> check <入力>` は `Encountered an error during profiling: Unknown(1100)`、終了1だった。macOS の `sample <pid> 1 1 -file ...` も `sample cannot examine process ... (benitoite) for unknown reasons, even though it appears to exist; try running with sudo.`、終了255だった。権限を変更せず、基準版の一時コピーへの関数別の計時で内訳を調べる。

### 関数別の計時

サンプリングの代わりに、基準の一時コピーへ `Instant` による計時を入れた。`Solver::solve` と第二相の `LayerState::finish` の呼び出しの前後、`finish_refine_obligations` とその七つの準備の関数の前後、義務ごとの準備と `check_outcome` の前後を記録した。`zonk` は同じ Solver 内の一時的な `RefCell` の計数へ合計し、解く段の終わりに出力した。最終の4本には計時・計数のコードも欄も無い。

| 基準版の関数・区間 | functions-args-1000-0 の合計（ms） | 回数 |
|---|---:|---:|
| `Solver::solve`（子を含む） | 17.305 | 1001 |
| `LayerState::finish`（上の内数） | 10.439 | 1001 |
| 義務の準備（型の確定・文脈の構築） | 6.869 | 1000 |
| `refine_check::check_outcome` | 0.511 | 1000 |
| `close_call_results` | 0.065 | 1000 |
| `resolve_pending_facts` | 0.024 | 1000 |
| `resolve_pending_arm_facts` | 0.021 | 1000 |
| `specialize_list_slots` | 0.036 | 1000 |
| `finish_slot_values` | 0.025 | 1000 |
| `finish_binding_values` | 0.017 | 1000 |
| `expand_join_obligations` | 0.017 | 1000 |

同じ計時で `functions-args-1000-1` は第二相10.888ms、義務の準備7.296ms（999義務）、判定0.581msだった。計時の出力による費用を含むため、親と子の数字は加算しない。第三相全体の計時は多数の出力の時間を含むので、CLIの時間の内訳に使わない。

`zonk` の別の三回の計時は2.375・2.225・2.226msで、各回49,006呼び出し中41,006回（83.675%）が子の無い型だった。ここは走査の列を作らず同じ型を返せる。`zonk_checked` で既存の `follow_type_links` を使い、子の無い型にも同じ一節の予算を数えて直接返すようにした。深さ・節数の上限は変えていない。文脈の準備では、`relevant_out_context` が `Binding` と `Fact` を必ず残すため、`Arg` の節が一つも無い列はそのまま写すようにした。どちらも型・述語・義務・判定を除かない。変更後の全2,678入力は差0、タイムアウト0であった（比較12、終了0）。

変更後にも同じ計時を三回行った。以下は三回の中央値である。残る費用は、関係の層を決める処理と義務の型・文脈を用意する処理が中心で、判定器自体は小さい。これは計時を入れた区間の内訳であり、CLIの差分の厳密なCPU時間への配賦ではない。

| 入力 | `Solver::solve`（ms） | 第二相（内数、ms） | 義務の準備（ms） | 判定（ms） |
|---|---:|---:|---:|---:|
| functions-args-1000-0 | 15.344 | 9.122 | 5.526 | 0.422 |
| functions-args-1000-1 | 15.393 | 9.261 | 5.535 | 0.434 |

### 3版・7回の交互測定

全ての版を一度ずつ起動してから、群Cの前→基準→現在の順で交互に各7回、`check` のプロセスの開始から終了までを測った。入力は依頼の2本であり、`-0` は終了0、`-1` は意図的な型の誤りによる終了2である。標準出力・標準エラーと終了状態はウォームアップと全42標本で3版が一致した。計時の間、こちらが起動したビルドと検査は動かしていない。短い2入力だけの測定であり、short全体の測定ではない。

実行コマンドは、版ごとに `<binary> check target/bench/compare/inputs/<scenario>/<shared>/main.bnt`、計時は `time.perf_counter_ns()` と `subprocess.run(..., capture_output=True)` である。比較器が生成した同じ入力を3版へ渡した。

| 入力 | 版 | 7回の秒数 | 中央値（秒） | 群Cの前との比 |
|---|---|---|---:|---:|
| functions-args-1000-0 | 群Cの前 | 0.029788958, 0.030233250, 0.029067083, 0.029138750, 0.028946459, 0.028799875, 0.029824959 | 0.029138750 | 1.000000 |
| functions-args-1000-0 | 基準 | 0.049008500, 0.051247208, 0.051500250, 0.050282000, 0.051239917, 0.050960750, 0.049724666 | 0.050960750 | 1.748900 |
| functions-args-1000-0 | 現在 | 0.048218375, 0.048539000, 0.047670167, 0.047769250, 0.047528000, 0.050434709, 0.048401125 | 0.048218375 | 1.654785 |
| functions-args-1000-1 | 群Cの前 | 0.029319041, 0.029346959, 0.030632750, 0.029670792, 0.029600250, 0.029258083, 0.029507958 | 0.029507958 | 1.000000 |
| functions-args-1000-1 | 基準 | 0.050236000, 0.050827584, 0.051090708, 0.051585208, 0.050163583, 0.050573000, 0.051092167 | 0.050827584 | 1.722504 |
| functions-args-1000-1 | 現在 | 0.048070750, 0.049794500, 0.048434042, 0.048375500, 0.049256125, 0.048642625, 0.048876542 | 0.048642625 | 1.648458 |

1.1倍以内の目標は未達である。最終のCLIの中央値の群C前からの差は19.080ms・19.135msである。上の計時で、現在の第二相が9.122ms・9.261ms、義務の準備が5.526ms・5.535ms、判定が0.422ms・0.434msを要することを確認した。生成・型の書き出し・ロードなどを含む残りへの厳密な差分の配賦は未実施である。篩を書かない関数でも、加算の結果の関係は既存の `three_phase_invariants_hold` の `operator binding` の行で局所の型に残すことを要求している。この入力の f1 と同じ `bind n <- x + 1; return n` の形である。関係を作らずに第二相・義務を除くと、この契約を変える。型の層を残したまま第二相の内部を最適化する箇所は `solve/layers.rs` であり、依頼の4本の範囲外である。変更対象への追加を質問し、回答を待っている。受理・拒否・診断を変えて速くする修正は入れていない。

使用した Rust は1.98.1（`48a229ceaefd4985c50990b14116b6d856af0985`）、Cargoは1.98.1（`797e8a9bc`）、hostは `aarch64-apple-darwin`、macOSは27.2.1（26B131）である。CPUとメモリの `sysctl` は sandbox で拒否され、未取得である。

| 保存した実行ファイル・lock | SHA-256 |
|---|---|
| 群Cの前 | `cb20e5a5f41aa352dc5eadb544ef4f8fdaaaa1b21bf1f10a0f828b74a18f4c80` |
| 基準 | `57ba19e1ad9f0a983060a11bca3afe79d646912708045e0c4112c2855e21d8ed` |
| 現在（最終） | `3a7e304ac45d977629f54d3725f88add0b25b9d175277ecefd4cdace27633a76` |
| `Cargo.lock` | `075ddfa31b648a04030efcbfb30365910dff6d8de62b0e903b57d28dc5e6324d` |

## 完了条件と局所の検査

`equal_sites_are_classified` の監査表の更新と性能目標は未解決である。完了扱いにはしていない。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo build --offline -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 54.43s`` | 0 |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 40.95s`` | 0 |
| `cargo fmt --all -- --check` | 出力0行 | 0 |
| `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::equal_sites_are_classified` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.05s` | 101 |

`cargo fmt --all` で整形した後、上の `--check` を実行した。

### libの全件

初回は `--skip runtime::io::http::tests::` と広く指定して17件を除外していた。出力は `test result: FAILED. 1920 passed; 1 failed; 32 ignored; 0 measured; 17 filtered out; finished in 97.13s`、終了101であり、これを指定どおりの全件の検査とは数えなかった。既知の6件だけを除く次の指定に訂正し、全件を再実行した。

```sh
cargo test --offline -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

出力は `test result: FAILED. 1931 passed; 1 failed; 32 ignored; 0 measured; 6 filtered out; finished in 94.63s`、終了101である。失敗は監査表の `typeck::tests::refine_check::equal_sites_are_classified` だけで、言語の受理・拒否の試験と三相の不変条件の試験は全て通った。

この監査表は削除した非公開の関数名と `Constraint::Equal` の字面の件数を固定している。次の3行の更新が必要だが、`src/typeck/tests/refine_check.rs` は依頼の4本の範囲外なので変更していない。変更範囲の追加を質問し、回答を待っている。

| 監査表の関数 | 監査表の件数 | 実際 | 必要な更新 |
|---|---:|---:|---|
| `waits_for_refined_binding_flow` | 3 | 0 | 削除した関数の行を除く |
| `solve` | 13 | 10 | 10へ更新する |
| `pattern_binding_vars` | 1 | 0 | 削除した関数の行を除く |

他の生成箇所の件数は一致している。受理・拒否の行や期待する診断を変える必要は無い。

### 13の統合試験

```sh
cargo test --offline -p benitoite --no-fail-fast --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations --test refinement_domains --test skill_docs -- --nocapture
```

`--no-fail-fast` を加え、既知のgoldenの失敗の後も13対象全てを実行した。コマンド全体の終了は101で、失敗した対象はgoldenだけである。

| 対象 | 出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.29s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.04s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.41s` |
| `desugar_export` | `test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.48s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.26s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s` |
| `random_programs` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.99s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.77s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.23s` |
| `skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.25s` |


goldenは842ケースを実行し、10入力のDirect・Requestの不一致だけを報告した。全て `testdata/network/` の既知の `Operation not permitted (os error 1)` である。他の入力の不一致は0であった。10入力は `address-in-use`・`redirect`・`respond-twice`・`routes-and-post`・`status-above-range`・`status-below-range`・`status-informational`・`todo194-json-parse-server`・`todo198-cancelled-accept-reregisters`・`unanswered-exchange` である。

`refinement_domains` は基準時点でO167を含む22試験であり、既存の22試験が全て通った。表の行・期待・Leanの根拠のコメントは変更していない。

### 確保の制約

| 対象 | 基準（依頼で示された値、バイト） | 現在（バイト） | 差（バイト） |
|---|---:|---:|---:|
| `repeated_constant_diagnostics_share_bounded_origin_work` | 266912412 | 253698764 | -13213648 |
| `long_constant_chain_has_bounded_check_allocations`（20000定数） | 507487503 | 479620799 | -27866704 |

出力は `5000 constants, 1000 diagnostics: 1.293746s, 253698764 allocated bytes` と `20000 constants: 8.472297208s, 479620799 allocated bytes` である。基準の数値は依頼の段3後の測定を引用し、今回基準の確保を再測定してはいない。現在の3試験は上の13統合試験のコマンドで一度実行した。

`Solver`・`Var`に欄を追加していない。`Body`から待ちの集合一つ、`PendingCall`から待ちのboolを除いた。スタックの上限を上げていない。

### 完全名でのスタックの検査

各行を `cargo test --offline --release -p benitoite --lib -- --exact <完全名> --include-ignored` で一件ずつ実行した。全行が終了0で、合計10件成功である。ignoreのある5件も実行した。

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.03s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.83s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.17s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.04s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.16s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.76s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 3.75s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.21s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 14.08s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 14.18s` |



### 確保の制約の完全名での確かめ

```sh
cargo test --offline -p benitoite --test call_allocations -- --exact repeated_constant_diagnostics_share_bounded_origin_work --nocapture
cargo test --offline -p benitoite --test call_allocations -- --exact long_constant_chain_has_bounded_check_allocations --nocapture
```

| 完全名 | 確保の出力 | 出力の行 | 終了 |
|---|---|---|---:|
| `repeated_constant_diagnostics_share_bounded_origin_work` | `5000 constants, 1000 diagnostics: 1.29784825s, 253698764 allocated bytes` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.30s` | 0 |
| `long_constant_chain_has_bounded_check_allocations` | `20000 constants: 8.3281075s, 479620799 allocated bytes` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 8.33s` | 0 |

13統合試験の実行時と同じ確保量だった。

### 最終の測定の準備と反例台本

`cargo build --offline --release -p benitoite --bin benitoite` の最終の出力は ``Finished `release` profile [optimized] target(s) in 39.22s``、終了0だった。実行ファイルのSHA-256は比較12のときと同じであった。上の7回の表は、この最終の再測定を採用した。先の測定の標本と合算していない。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
```

出力の末尾は `column=now` / `misses=0`、終了0だった。expected.tsvは変えていない。

## test-auditの作成時の関門

新しい試験は追加していない。既存の受理・拒否の行、期待する診断、ignoreの指定も変えていない。必要な監査表の更新は範囲外のため未実施である。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 既存のCLIの終了状態・標準出力・標準エラー、三相の不変条件、確保量の上限、測定済みのスタックで処理と破棄が終わることを守る。全入力の比較と既存の公開の境界の試験を使った。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 待ちの撤去で契約を解く順序や誤りの回復が変われば全文比較が失敗する。実際に比較2・3・6・8・9・10で失敗し、変更を戻した。層の欠落、流れの逆流、予算の変更、再帰の枠の増加は既存の不変条件・資源の上限・スタックの試験が扱う。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の試験と探りが今回の失敗を捕まえるので、重複する試験を追加しない。監査表の失敗は、削除した関数名と分類の件数の記録が古いことによるものであり、受理・拒否の試験を減らして対処するものではない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。本番の公開の範囲を広げず、試験用の欄・フラグ・入口も追加していない。計時は一時コピーに限った。

## 名前の照合

次の名前を `rg -n` による再帰の照合と、同じ単語境界の件数の集計で確認した。件数は出現の数であり、関数定義の数ではない。本番の列では試験のファイルを除き、src全体の列では含む。

| 名前 | 本番 | src全体 | 残す理由 |
|---|---:|---:|---|
| `awaiting_calls` | 6 | 6 | 比較6のd28の受理と、t06・y17・h06の診断を保つ |
| `refined_results` | 5 | 5 | 比較3のh06の診断、比較2のt06・y17の診断を保つ |
| `result_may_be_refined` | 3 | 3 | 同じ結果の待ちの分類に必要 |
| `eager_refined_results` | 4 | 4 | 比較2のt06・y17の診断を保つ |
| `try_results` | 0 | 0 | 撤去済み |
| `eager_refined_bindings` | 0 | 0 | 撤去済み |
| `refined_bind_destinations` | 0 | 0 | 撤去済み |
| `waits_for_refined_binding_flow` | 0 | 1 | 本番からは撤去済み。srcの1件は変更許可を待つ監査表 |
| `result_waits` | 0 | 0 | 撤去済み |
| `ret_may_contain_refinement` | 6 | 6 | 比較8のy17の診断を保つ |
| `contains_unresolved_var` | 9 | 9 | result_may_be_refinedに加え、signature_is_refinement_freeの引数・結果・失敗型の確定性の検査にも必要 |
| `pattern_binding_vars` | 0 | 1 | 本番からは撤去済み。srcの1件は変更許可を待つ監査表 |
| `mentions_refined_binding` | 0 | 0 | 撤去済み |
| `pending_join` | 3 | 3 | 比較9の6本の診断を保つ |
| `waits_for_join` | 4 | 4 | 比較9の6本の診断を保つ |
| `link_join` | 4 | 4 | 比較10のc-f04・e04の診断を保つ |
| `join_links` | 6 | 6 | link_joinの接続を保持する表であり、比較10の診断に必要 |

## 共通の指示9の照合

```sh
git diff f02ab928669d05369aacdf68e18f46b2a43438c8 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、grepの終了状態1。試験の外で説明が必要な追加行も0である。`git diff --check` は出力0行、終了0。

## 変更ファイルと申し送り

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | try・束縛・パターンの待ちを撤去し、子の無い型のzonkで走査の列を省く |
| `crates/benitoite/src/typeck/calls.rs` | `result_waits`を撤去する。`refinement_free`の判定を保つ |
| `crates/benitoite/src/typeck/context.rs` | 束縛の待ちの集合を撤去し、Argの無い文脈の閉包の作り直しを省く |
| `crates/benitoite/src/typeck/generate.rs` | tryの束縛と別名を待ちへ記録する処理・専用の式の走査を撤去する |
| 本書 `r10b/r10b.38c4/results.md` | 逐次の比較、性能・確保・検査・残す名前の根拠を記録する |

本番の差分は+37 / −290行で、試験の差分は0行である。固定署名・Lean・組み込みの表は変更していない。段2の補足1〜10と段3の判断を変更する修正は入れていない。性能のための変更も指定された4本の中だけである。

計画からのずれは、不要とされた待ちのうち、全文比較に差が出るものを残したこと、CPUサンプリングをsandboxの制約で取得できず関数別の計時を用いたこと、性能の目標に届かなかったことである。許可を待つ監査表の更新と第二相内部の性能の対策は未実施である。新しい受理の規則を導入していない。全入力の差は0だが、監査表の試験の結果は段3の後と同じにはなっていないため、単位を完了扱いにはしない。

全てのコマンドは20分以内に終了した。work、short全体、sandboxの外での確認、commit・取り込みは行っていない。

| 残る手順 | 見込み時間 |
|---|---|
| `tests/refine_check.rs`の監査表の3行の更新（範囲追加の回答待ち）と完全名での再検査 | 更新自体と検査は1〜2分。回答までの時間は不明 |
| `solve/layers.rs`の内部の性能対策（範囲追加の回答待ち）、全文比較・7回の交互測定・関係する検査 | 不明。既存の型と義務を保つ方法を検討する必要がある |
| 取りまとめの探り約1,650本の再比較、名前のgrep、確保とスタックの再確認 | 不明 |
| 取りまとめのshort（interval-widthとproperty-distinctを含む）、性能の判断 | ビルドを使い回す測定は15分以内。判断の時間は不明 |
| sandbox外のHTTP6件・network10入力を含むwork | 不明 |
| レビュー・受け入れ・取り込み | 不明 |

## 生の記録の大きさとハッシュ

大きな収集の生の記録は本書へ写さず、大きさとSHA-256を残す。基準と最終は同じJSONである。一時の出力の絶対パスは本書へ書いていない。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `base.json` | 3064186 | `487001d5e0fb7881c91935c714df3cb5c31a4bc32e9423985627dbe83acf849c` |
| `final.json` | 3064186 | `487001d5e0fb7881c91935c714df3cb5c31a4bc32e9423985627dbe83acf849c` |
| `final-diff.json` | 2 | `44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a` |
| `timing-final.json` | 1719 | `e02c8228ab5a4f82e67e9b728d7ff866854cf023d7f2e172752d73da57272e23` |
| `profile-now-summary.json` | 5112 | `c72797a0284ccd86dc4131e206407db31865bffcaf6c0acb35bfa1f8f1539afc` |
| `stack-summary.json` | 4441 | `ae101e82dba0b0fc9c0067d30cc5b43b82e9aacf9ee7d5b2101c8db87bd840b9` |
| `sweep.log` | 8152 | `e0328b9f59b0ac1cb91fca5712bae8faf5192e10fcfaec5caacbad4fe7aab267` |
| `integration-13.log` | 35352 | `4596e0fc0ddd6ae050fa1ccc2ff7ce32774955a8c3d26c9db90713d34e9ea2f6` |
| `lib-six-excluded.log` | 179868 | `8754c1680a6307bc5db3ff3b0dc2ade8371c4ae022e6e1759de078b0f518bbba` |

## 続きの作業（取りまとめの判断の後）

変更範囲はtypeckの全てとtypes/refine*へ広がった。監査表の更新と、消費者の無い本体での暗黙の演算子の関係の省略が許可された。取りまとめの[CPUプロファイル](profile-summary.md)では、第二相が累計16%、確保器が35.2%、Term/Predの複製・解放と列の伸長が主な費用であることを確認した。前節までの「回答待ち」と「未完」は最初の作業時点の記録であり、続きの結果は本節以降に記す。

### 追加の試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開出力で、消費者のない本体では暗黙の関係を作らず、消費者がある本体では従来の関係と受理・拒否を保つことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 無条件に関係を作る退行は消費者なしの行、固定の篩やmatchを見落とす退行は消費者ありと拒否の行が捕まえる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 従来の不変条件の表は無条件の演算子の層を前提としていた。消費者の有無の契約は無いので、公開の型検査を使う一つの表で対照を置く。既存の観察の行は、消費者を加えて同じ期待を保つ。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査の公開出力を読み、試験だけの本番の入口や欄は足さない。

### 消費者の関門

最初の省略の範囲は、単相の組み込みのスカラー型（型引数なし・範囲の添字はTop）の引数と戻り値を持ち、効果・型クラスの制約が無く、局所名・リテラル・Unit・単項演算・平らな加減算と大小比較・return・括弧・注釈のない単純名またはワイルドカードの束縛だけからなる本体に限った。判定は本体の生成の前に行う。二項演算の入れ子も作る側へ倒す。全ての判定は列の確保もRustの再帰も使わない。

| 層を読む可能性のある位置 | 関門の扱い |
|---|---|
| 引数・戻り値の固定の篩、複合型、型パラメータ、型クラスの制約、効果 | 単相のスカラー型・純粋な署名の条件から外し、従来どおり作る |
| 束縛の注釈（別名を含む）、分解するパターン | 全て作る側へ倒す |
| 呼び出し、構成子の欄、関数値、総称・逆変・不変の位置 | Call・Pipe・Record・List・Lambdaと局所以外の名前を全て作る側へ倒す |
| 枝・腕の事実と、網羅性の領域・narrowed | If・Match・and・orと分解する束縛を全て作る側へ倒す |
| try・ハンドラ・再開・リソース・遅延 | 全て作る側へ倒す |
| 区間解析・定数の警告 | 既存のinterval_inputの芯を読む経路を保つ。篩の事実と相互に入れない |
| checked_args | Callを読む後検査なので、呼び出しを全て作る側へ倒すことで保つ |
| 型の書き出し | 省略する本体には呼び出しの型引数・関数型・コレクション型・照合が無く、明示の戻り値の型はスカラーの基の型である。暗黙の局所・式の層だけが変わる |

生成の状態を `Generating`・`GeneratingWithoutOperators`・`Solving` の一つの欄へまとめた。既定は作る側であり、通常の生成の材料や固定の篩を抑制するものではない。関門で消費者なしと確かめたときだけ、defer_binary_relation・defer_negate_relationで演算子の規則と候補を作らない。値の流れ・既存の義務は除かず、解いた後の両側の型が篩を持たない既存の検査に従う。

最初のboolを一つ追加した試行は、試験構成のSolverを504から512バイト、Bodyを3368から3376バイトへ増やしたため採らなかった。状態をまとめた版では次のとおり元の大きさに戻った。測定の出力を本番へ残していない。

| 構成 | 変更前のSolver / Body | 状態をまとめた後のSolver / Body |
|---|---|---|
| 試験の構成 | `SIZES solver=504 body=3368` | `SIZES solver=504 body=3368` |
| 通常のreleaseの構成 | `PRODUCTION_SIZES solver=952 body=3816` | `PRODUCTION_SIZES solver=952 body=3816` |

通常構成は一時コピーで、消費者の関門の前の4本と現在の4本をそれぞれビルドして測った。型の変数・固定署名・スタックの上限は変えていない。

### 試験と監査表の更新

監査表は、削除したwaits_for_refined_binding_flowとpattern_binding_varsの2行を除き、solveの件数を13から10へ変えた。Inheritedの分類は変えていない。既存の `three_phase_invariants_hold` の `operator binding` の行は、戻り値を `Integer{v | v = x + 1}` にし、同じ関係を使う消費者を置いた。期待する層の有無はtrueのままで、行は消していない。観測の補助も、本番と同じconfigure_operator_layersを使う。

新しい `typeck::tests::refine_check::operator_layers_follow_consumers` の表は次の4行である。行ごとにLeanの規則のコメントを添えた。

| 行 | 受理・拒否 | 演算の結果の層 | 根拠 |
|---|---|---|---|
| no consumer | 受理 | なし | E_Binary / coerceExpr、読む位置の無い本体で暗黙の層を省く |
| fixed return consumes the relation | 受理 | あり | E_ReturnTail / Ty.LeQ.refine |
| fixed return rejects a different relation | E0474 | あり | E_ReturnTail / E_Refine |
| match reads the subject layer | 受理 | あり | PatTy.P_Refined / HasArmsQ |

変更前は `no consumer` の `left: true / right: false` で `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.10s`、終了101だった。関門の後は同じ完全名の試験で `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.29s`、終了0だった。

Clippyの最初の実行はwildcard_enum_match_armの3件で失敗したため、式の構成子を全て明記する形へ直した。新しい構成子が増えたときにも判定の再検討を必要とする。これによる既存の形の判定の変更は無い。

続きの最初のlib全件は `test result: FAILED. 1932 passed; 1 failed; 32 ignored; 0 measured; 6 filtered out; finished in 91.12s`、終了101だった。失敗は `layers_follow_sources_after_cores` で、消費者のないc-r01の出力にも層を求める観察であった。完全名の個別実行でも `r10b.34b/probes/c-r01.bnt: 層を持つ型が出力されていない` と再現した。

この表の次の6行には、演算の結果を読む消費者を加えた。元のreturn先、受理・拒否の期待、層を出力する期待を保った。元の探りの.bntは変えておらず、全入力の比較では元の入力も基準と同じ結果である。

| 観察の行 | 加えた消費者 | 維持した期待 |
|---|---|---|
| c-r01 | yを `Integer{v | v = x + 1}` として検査 | 基のIntegerへのreturnを受理、層あり |
| c-r05 | yが真の枝でxを `Integer{v | v < 1}` として検査 | 基のBooleanへのreturnを受理、層あり |
| c-r06 | yを `Integer{v | v = -x}` として検査 | 基のIntegerへのreturnを受理、層あり |
| c-r07 | yを `Integer{v | v = 3}` として検査 | 基のIntegerへのreturnを受理、層あり |
| c-r08 | yを `Integer{v | v = x + z}` として検査 | 基のIntegerへのreturnを受理、層あり |
| c-r11 | yを `Integer{v | v = x + 1}` として検査 | returnなしの式のE0416を維持、層あり |


6行を直した後の完全名の実行は `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores --nocapture`、出力は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 3.06s`、終了0だった。表の行は全て残した。

変更した観察の7入力（上の6行とoperator binding）と新しい表の4入力も、Rustの文字列をそのままファイルへ出して基準版と比較した。mainの無い入力にだけ空のmainを加えた。`python3 target/r10b38c4/observed-inputs.py` の出力は `observed inputs: 11; diff=0`、終了0だった。誤った固定の戻り値はE0474、c-r11はE0416の終了2であり、ほかは終了0である。終了状態・標準出力・標準エラーの全文が全11本で一致した。元の探りは変更しない。

### 消費者の関門の関数別の計時

取りまとめのサンプリングと同じ関数を、一時コピーの関数別の計時で確かめた。入力ごとに3回測った。次は中央値であり、計時を出力する費用を含むためCLI全体への厳密な配賦ではない。実際の第二相の呼び出しの回数と、義務の準備・判定の回数も数えた。

| 入力 | Solver::solve（ms、子を含む） | LayerState::finishの呼び出し | 義務ごとの型・文脈の準備 | check_outcome |
|---|---:|---:|---:|---:|
| functions-args-1000-0 | 4.983340 | 0 / 1001 | 0 | 0 |
| functions-args-1000-1 | 4.958573 | 0 / 1001 | 0 | 0 |

基準版の同じ計時ではsolveが17.305ms（-0）、LayerState::finishが10.439ms・1001回、義務の準備が6.869ms・1000回であった。消費者を持たない本体では、演算子の規則を生成しないためLayerStateを確保せず、第三相でも両側に篩が無い既存の経路で終わる。義務の一覧を新たに除く処理は入れていない。0回の第二相の前後だけを測る空の区間は約0.015msであり、LayerState::finishの時間としては数えない。finish_refine_obligations全体は多数の内側の計時の出力を含むので比較に使わない。

消費者がある本体のTerm/Predの保持や複製を変更する対策は、この段では追加していない。必要な問い合わせと層は従来どおり保つ。計時用の欄・出力・大域の状態は本番のソースへ残していない。


### 続きの変更ファイルと理由

| ファイル | 理由 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | 待ちの集合とパターンの束縛の待ちを撤去する。子の無い型を確保なしで確定する。消費者の判定と生成・解決の状態を既存の一欄にまとめる |
| `crates/benitoite/src/typeck/calls.rs` | PendingCall::result_waitsの欄と初期化を撤去する |
| `crates/benitoite/src/typeck/context.rs` | eager_refined_bindingsの欄と初期化を撤去する。Argの節のない文脈を余分な型・述語の走査なしで写す。expected_destinationsの説明を現在の用途へ合わせる |
| `crates/benitoite/src/typeck/generate.rs` | tryの束縛の待ちの記録を撤去する。型と構文による保守的な消費者の判定を足し、消費者がない場合に演算子の規則と候補を生成しない |
| `crates/benitoite/src/typeck/solve/layers.rs` | cfg(test)の既存の観測の補助も、本番と同じ消費者の判定を呼ぶ。LayerState本体の処理は変更しない |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 許可された監査表の名前・件数を合わせる。既存の観察の7入力へ消費者を加え、期待を保つ。消費者の有無と拒否を対照する4行の表を足す |
| 本書 `r10b/r10b.38c4/results.md` | 続きの判断・実装・測定・検査の根拠を追記する |

取りまとめの `profile-summary.md` は提供された資料であり、変更していない。固定署名・Lean・組み込みの表・探りの元の入力・反例の期待・スタックの上限は変更していない。types/refine*は今回の対策では変更する必要が無かった。

### 続きのgrep

`rg -n -w '<名前>' crates/benitoite/src/typeck` を、試験とコメントも含めて数えた。件数は出現箇所の数である。0件の名前のrgの終了は1、残す名前は0である。

| 名前 | 件数 | 判断 |
|---|---:|---|
| `awaiting_calls` | 6 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `refined_results` | 5 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `result_may_be_refined` | 3 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `eager_refined_results` | 4 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `try_results` | 0 | 撤去 |
| `eager_refined_bindings` | 0 | 撤去 |
| `refined_bind_destinations` | 0 | 撤去 |
| `waits_for_refined_binding_flow` | 0 | 撤去 |
| `result_waits` | 0 | 撤去 |
| `ret_may_contain_refinement` | 6 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `contains_unresolved_var` | 9 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `pending_join` | 3 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `waits_for_join` | 4 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `link_join` | 4 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `join_links` | 6 | 上の逐次撤去の入力の差、または確定性の用途のため残す |
| `expected_destinations` | 5 | 設計案で残す名前 |
| `pattern_binding_vars` | 0 | 撤去 |
| `mentions_refined_binding` | 0 | 撤去 |
| `collect_binding_vars` | 0 | 撤去 |

共通の指示9のコマンドも最終の差分で実行した。

```sh
git diff f02ab928669d05369aacdf68e18f46b2a43438c8 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力は次の1行、終了0である。新しい表の試験モジュール内だけであり、本番の行は0件である。

```diff
+        let ty = out.expr_types.get(value.value.id()).unwrap();
```

`rg -n 'PROFILE|SIZES|profile_zonk|LAYER_CALLS' crates/benitoite/src/typeck` は0行、終了1で、一時の計時と大きさの表示が本番へ残っていないことを確かめた。`git diff --check` は0行、終了0だった。


変更した表の行の一覧も記録する。受理・拒否と層の期待は上記の変更を含め元の値を保っている。

`three_phase_invariants_hold`（10行）:

1. `literal pattern keeps source layer`
2. `pattern source`
3. `list identity`
4. `unchecked integer`
5. `operator binding`
6. `fixed annotation`
7. `destination cannot refine source`
8. `inferred lambda return`
9. `distinct fixed layers keep the same core`
10. `branch join`

`layers_follow_sources_after_cores`（43行）:

1. `rv-d-probes/perf_apar100.bnt`
2. `rv-d-probes/perf_atry100.bnt`
3. `refined failure in function value`
4. `different failure in function value`
5. `rv-d-probes/perf_list16.bnt`
6. `rv-d-probes/perf_list30.bnt`
7. `r10b.26/probes/pos_effect.bnt`
8. `same refined failure type`
9. `r10b.31/probes/c-d09-guard-fact.bnt`
10. `r10b.31/probes/c-e01-if-fact.bnt`
11. `r10b.31/probes/c-e02-guard-int-scrutinee.bnt`
12. `r10b.31/probes/c-e05-if-bind-local.bnt`
13. `r10b.31/probes/c-e07-if-pattern-tuple.bnt`
14. `r10b.31/probes/c-e08-if-bind-param.bnt`
15. `r10b.31/probes/c-e09-if-bind-call.bnt`
16. `r10b.30/probes/c5-f10.bnt`
17. `r10b.30/probes/c5-g03.bnt`
18. `r10b.30/probes/c5-k02.bnt`
19. `r10b.30/probes/c5-k03.bnt`
20. `r10b.30/probes/c5-k04.bnt`
21. `rv-d-probes/m01.bnt`
22. `rv-d-probes/m05.bnt`
23. `rv-d-probes/perf_bpar16.bnt`
24. `rv-d-probes/u05.bnt`
25. `rv-d-probes/v04.bnt`
26. `r10b.28/probes/c-r12.bnt`
27. `r10b.34a/probes/c-k04.bnt`
28. `r10b.34b/probes/c-r01.bnt`
29. `r10b.34b/probes/c-r02.bnt`
30. `r10b.34b/probes/c-r03.bnt`
31. `r10b.34b/probes/c-r04.bnt`
32. `r10b.34b/probes/c-r05.bnt`
33. `r10b.34b/probes/c-r06.bnt`
34. `r10b.34b/probes/c-r07.bnt`
35. `r10b.34b/probes/c-r08.bnt`
36. `r10b.34b/probes/c-r09.bnt`
37. `r10b.34b/probes/c-r10.bnt`
38. `r10b.34b/probes/c-r11.bnt`
39. `r10b.34b/probes/c-r12.bnt`
40. `rv-e-probes/p/q11.bnt`
41. `rv-e-probes/p/q12.bnt`
42. `rv-e-probes/p/q13.bnt`
43. `rv-e-probes/p/q14.bnt`


### 続きの局所の検査

最終のlib全件は、依頼で指定された既知のHTTPの6件だけを完全名のskipで除いて実行した。試験のignoreは追加していない。

```sh
cargo test --offline -p benitoite --lib -- \
  --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once \
  --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit \
  --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write \
  --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry \
  --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes \
  --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

出力は `test result: ok. 1933 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 95.74s`、終了0だった。

指定された13の統合ターゲットは次の一回で全て実行した。goldenの失敗で後続を止めないためno-fail-fastを付けた。

```sh
cargo test --offline -p benitoite --no-fail-fast \
  --test golden --test declarations --test named_arguments --test checked_args \
  --test scoped_calls --test scope_annotations --test vm_handlers \
  --test desugar_export --test coverage_export --test random_programs \
  --test call_allocations --test refinement_domains --test skill_docs -- --nocapture
```

| ターゲット | 出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.48s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.09s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.12s` |
| `desugar_export` | `test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.88s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.62s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s` |
| `random_programs` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.68s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.05s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.16s` |
| `skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.27s` |

全体の終了は101で、最後は ``error: 1 target failed: `-p benitoite --test golden` `` である。golden以外の12ターゲットは全件成功した。goldenの842入力のうち、失敗は既知のnetwork/の10入力だけ（DirectとRequestの両方）で、原因は `Operation not permitted (os error 1)` だった。残りの832入力とtestdataの部品の検査は成功した。10入力はaddress-in-use・redirect・respond-twice・routes-and-post・status-above-range・status-below-range・status-informational・todo194-json-parse-server・todo198-cancelled-accept-reregisters・unanswered-exchangeである。HTTPの6件と合わせ、sandboxの外の実行は取りまとめへ申し送る。


ビルド・静的検査と、変更した試験・確保の試験の完全名の結果は次のとおりである。コマンドはそれぞれ独立に実行した。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo build --offline -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s`` | 0 |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.25s`` | 0 |
| `cargo fmt --all -- --check` | 出力0行 | 0 |
| `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::equal_sites_are_classified` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.03s`` | 0 |
| `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.71s`` | 0 |
| `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 3.17s`` | 0 |
| `cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::operator_layers_follow_consumers` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.27s`` | 0 |
| `cargo test --offline -p benitoite --test call_allocations -- --exact repeated_constant_diagnostics_share_bounded_origin_work --nocapture` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`` / ``5000 constants, 1000 diagnostics: 1.318760583s, 253698764 allocated bytes`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.32s`` | 0 |
| `cargo test --offline -p benitoite --test call_allocations -- --exact long_constant_chain_has_bounded_check_allocations --nocapture` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / ``20000 constants: 8.644271458s, 479620799 allocated bytes`` / ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 8.65s`` | 0 |

確保の本番規模の基準との比較は次のとおりである。単位はバイトで、どちらも増えていない。

| 完全名（call_allocations） | 段3後の基準 | 続きの最終 | 差 |
|---|---:|---:|---:|
| repeated_constant_diagnostics_share_bounded_origin_work | 266,912,412 | 253,698,764 | −13,213,648 |
| long_constant_chain_has_bounded_check_allocations（20,000定数） | 507,487,503 | 479,620,799 | −27,866,704 |

追加の関門を入れる前の段4と最終の確保は同じ値である。Solver/Bodyの枠とスタックの上限も増やしていない。


### 続きの全入力の比較と反例の台本

最終のビルドの後、依頼の収集器をそのまま実行した。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite target/r10b38c4/logs/resume-final.json
```

出力は `{"total": 2678, "timeout": 0, "elapsed": 76.76376075}`、終了0だった。基準のbase.jsonと各パスの値（終了状態・標準出力・標準エラーの全文）を比べた結果は `{"total": 2678, "diff": 0}`、終了0だった。探りの差だけでなくtestdataと性能の全入力も含む。元のr10b.25〜r10b.30の探り、r10b.34bの探りも差0である。

消費者の関門を最初に入れた段と、状態を一欄へまとめた段でも各2,678本を比較した。出力はそれぞれ `{"step": "consumer-gate", "total": 2678, "diff": 0, "elapsed": 85.18947800000001}` と `{"step": "packed-consumer", "total": 2678, "diff": 0, "elapsed": 92.412625709}` である。最終の比較は、その後の式の構成子の明記と観察の入力の更新も含む。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
```

出力の末尾は `column=now`・`misses=0`、終了0だった。反例の期待の行は変更していない。

releaseの最終のビルドは `cargo build --offline --release -p benitoite --bin benitoite`、出力は ``Finished `release` profile [optimized] target(s) in 57.84s``、終了0だった。


### 続きのスタックの10完全名

各行について `cargo test --offline --release -p benitoite --lib -- --exact <完全名> --include-ignored` を一件ずつ実行した。既存のignoreのあるものも含めるため全行でinclude-ignoredを付けた。全て終了0で、台本の最後は `stack tests: 10 passed` だった。スタックの上限は変えていない。

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.03s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 2.84s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.18s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.04s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.16s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 3.02s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 4.01s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.21s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 17.02s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 16.19s` |


### 続きの3版・7回の交互測定

全てのこちらのビルド・検査を終了してから `python3 target/r10b38c4/measure.py target/r10b38c4/logs/resume-timing-final.json` を実行した。終了0だった。計時のコードを入れていない通常のreleaseの実行ファイルを使った。3版を一度ずつ起動した後、群C前→段3後の基準→現在を交互に各7回測った。計時はtime.perf_counter_nsによるプロセスの開始から終了までで、CLIは `<binary> check <input>` である。

入力は `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt` と `target/bench/compare/inputs/functions-args-1000-1/shared-730276b4063425a2/main.bnt` である。-0は終了0、-1は意図的な型の誤りで終了2であり、ウォームアップと全42標本で終了状態・標準出力・標準エラーが3版で一致した。

| 入力 | 版 | 7回の秒数 | 中央値（秒） | 群C前との比 |
|---|---|---|---:|---:|
| functions-args-1000-0 | 群C前 | 0.036402500, 0.036706500, 0.036575542, 0.029951125, 0.031639667, 0.029936208, 0.029575750 | 0.031639667 | 1.000000 |
| functions-args-1000-0 | 段3後の基準 | 0.061818833, 0.062365917, 0.055466541, 0.051743833, 0.052298500, 0.053348208, 0.051365375 | 0.053348208 | 1.686118 |
| functions-args-1000-0 | 段4の最終 | 0.036974042, 0.036572583, 0.030264834, 0.031931250, 0.029600417, 0.030376292, 0.029968500 | 0.030376292 | 0.960070 |
| functions-args-1000-1 | 群C前 | 0.030977542, 0.030569917, 0.029794791, 0.029841000, 0.029503125, 0.029670500, 0.030405667 | 0.029841000 | 1.000000 |
| functions-args-1000-1 | 段3後の基準 | 0.053640167, 0.050866791, 0.051252125, 0.051378500, 0.051885625, 0.051350666, 0.051790917 | 0.051378500 | 1.721742 |
| functions-args-1000-1 | 段4の最終 | 0.031052666, 0.030383500, 0.030114250, 0.030104500, 0.029727833, 0.029724458, 0.030110625 | 0.030110625 | 1.009035 |

両入力とも1.1倍以内を満たした。-0は初めの数標本が3版とも遅く、その変動も除かずに中央値を採った。関門を入れた直後の別の7回の測定でも、比は-0が1.004937倍、-1が1.012869倍だった。ここから恒常的な速度の増減率を主張するものではない。依頼の1.1倍の条件を、指定された交互の測定で確かめた結果である。

| 最終の測定で用いた実行ファイル | SHA-256 |
|---|---|
| 群C前 | `cb20e5a5f41aa352dc5eadb544ef4f8fdaaaa1b21bf1f10a0f828b74a18f4c80` |
| 段3後の基準 | `57ba19e1ad9f0a983060a11bca3afe79d646912708045e0c4112c2855e21d8ed` |
| 段4の最終 | `950aef4e832d6d6515e75ac74d1f9e70153a6b780b5279924b540410280565b8` |

### 続きの最終判断と申し送り

担当へ割り当てられた条件は、既知の環境の失敗の扱いを含めて満たした。全入力の全文の差は0、性能は両入力で1.1倍以内、確保の増加は0、スタックの10完全名は全て成功した。ビルド・clippy・fmt・HTTP6件を除くlib全件と、goldenのnetwork10入力を除く指定の統合試験も成功した。監査表の失敗と、最初の性能の未達は、続きの作業で解消した。

設計案からのずれは、削除すると全文の結果が変わる待ちを残したことと、取りまとめが許可した消費者の関門によって暗黙の局所の層の観察が変わることである。残す理由と該当入力、変更した観察の全7行を本書に記した。受理・拒否・診断を変える対策は入れていない。消費者を見落とさないよう、単相で直線的なスカラーの式以外は作る側へ倒した。今後この省略の範囲を広げる場合には、別途、消費者と後段の読み取りを確かめる必要がある。

試験自体は削除していない。監査表の2行は対応する本番の関数の撤去に伴って除き、分類を変えていない。本番の4ファイルの差分は+194/−295行、試験とcfg(test)の補助の差分は+63/−23行である。固定署名を変更する必要は無かった。全ての単一コマンドは20分以内に終了し、20分による中止は無かった。gitの書き込み操作は行っていない。

| 取りまとめへ残す確認・受け入れ | 見込み時間 |
|---|---|
| 取りまとめの探りの一覧による全文比較、名前のgrep、確保とスタックの再確認 | 不明（本担当の同等の比較は約77秒、スタックはビルド込み約2分） |
| short全体（interval-width-*・property-distinct-24-20-1000-all-okを含む）の測定と判断 | ビルドを再利用する測定は15分以内、判断の時間は不明 |
| sandboxの外でHTTP6件・network10入力を含めたworkの実行 | 不明 |
| 変更のレビュー、受け入れ、commit・取り込み | 不明 |

上の取りまとめの確認は未実施であり、本担当の成功の記録には含めていない。scripts/check.shのworkとshort全体は依頼の割り当てどおり取りまとめが行う。

### 続きの生の記録の大きさとハッシュ

生の記録の全文の代わりに大きさとSHA-256を記す。全入力の基準と最終のJSONは同じ内容である。入力の恒久的な出どころは既存の探り・testdata・性能の生成器・本変更のRustの試験の文字列である。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `base.json` | 3064186 | `487001d5e0fb7881c91935c714df3cb5c31a4bc32e9423985627dbe83acf849c` |
| `resume-final.json` | 3064186 | `487001d5e0fb7881c91935c714df3cb5c31a4bc32e9423985627dbe83acf849c` |
| `resume-final-diff.json` | 2 | `44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a` |
| `resume-timing-final.json` | 1723 | `0cf6743fff2dd3cb680dd01c7be4e160f9d3b9a0db98e16ce810b41f1b36fe0a` |
| `consumer-timing.json` | 1740 | `99221915ceaa83ea6aedec3ddea7dcfc45945aeb318cc202650d6ab4e5671b14` |
| `consumer-profile-summary.json` | 4729 | `de6d08111ad33dfe747967eb72dea5068f4e4de12480d4f55ab6f805e97b5bad` |
| `observed-inputs.json` | 3644 | `9b1ad8c0b45e3e88abc2a30a603acb097dcafa35fdc2d0f37d05da050492a03b` |
| `production-sizes.json` | 173 | `dd81f8a44e0118309d75a58d8cb5927d85f486ac1947a7c989d7362a6fb7700f` |
| `resume-name-counts.json` | 523 | `dacdb08364bdc37c512007b3136c677641e783a864473641b7ce97424b6ead2e` |
| `resume-final-checks.json` | 4758 | `91e66168775894825af61293edb64b9991b9e156e2b50b47a0a9a5aede7e5791` |
| `resume-lib-final.log` | 179797 | `1dcd556d2e3f05f80f1ae88ac9b7c7c6e56c315fd86a5ec0bf8193f362a72016` |
| `resume-integration-13.log` | 35355 | `fd9cc887bd51940095af3692f0d870eb4271adf6467bcfb078e1329ca1acd048` |
| `resume-integration-summary.json` | 1973 | `d69ca294803a32b3d09cc0af65489675cc54da2a03dcd7e7c43cc0c55f0475c1` |
| `resume-stack-summary.json` | 4437 | `e026d8590b06176481b33099323bdce7992f28e811f3a3a43c8fec3ca2dacb76` |
| `resume-stack-run.log` | 3508 | `28903475a17d5ade6fbe03ef6a158a1c27f1431ed577b872d61c114105125bd2` |
| `resume-sweep.log` | 8074 | `a53942f1bd9e8a30178eae2f87f4ec6f118b7d61e248c7621efc3f545136a2f5` |

## 取りまとめの性能の対策（2026-11-16）

設計者の指示（2026-11-16「性能対策（デグレを防ぐことも含めて）ですので、あなたが対策してCodexにレビューしてもらってください。」）により、ここからの対策は取りまとめ（Claude）が実装し、Codex にレビューを頼む。

### 見つけた退行

段4 のコミット `5871f4c75` を、群 C の前の版 `35f7b097b` と short で比べた。下の表の値は最初の採取のもので、取りまとめがその記録のディレクトリを誤って消したため、同じ二つの版で測り直した記録を `tools/bench/results/2026-11-16-5871f4c7-comparison/` に残した（測り直しの値: `interval-flow-256` 19.7→52.0 ms、`interval-flow-64` 15.6→23.6 ms、`higher-0-300` 33.6→54.1 ms、`higher-1-300` 37.4→58.3 ms、`classes-300` 45.2→55.2 ms、`functions-args-1000-0` 30.2→30.2 ms。退行の判定は最初の採取と同じ）。`functions-args-1000-0` は 32.5 ms で群 C の前の版と同じになったが、次の入力が群 E の後の比較（`tools/bench/results/2026-11-16-0ce2765c-comparison/`）より遅くなっていた。いずれも段2・段3 の三相化で入った退行である。

| 入力 | 群 C の前 | 群 E の後 | 段4 の `5871f4c75` |
|---|---:|---:|---:|
| `interval-flow-256` | 20.9 ms | 21.8 ms | 54.2 ms |
| `interval-flow-64` | 17.2 ms | 19.5 ms | 25.1 ms |
| `higher-0-300` | 33.9 ms | 38.5 ms | 56.0 ms |
| `higher-1-300` | 38.0 ms | 44.1 ms | 59.7 ms |
| `classes-300` | 47.0 ms | 50.0 ms | 57.0 ms |

### 原因（samply のプロファイルと計測）

1. `interval-flow-256`・`higher-*`: 篩を書かない本体でも、演算子の関係の層を第二相で決めていた（`LayerState::finish` が全体の 47%・20%）。段4 の生成の時点の関門（`configure_operator_layers`）は、引数・戻り値が全てスカラーで本体が直線的な加減・比較だけの関数にしか効かず、`if`・ラムダ・総称の呼び出しを含む本体では働かなかった。
2. `higher-*`: 注釈の無い `return` ごとに `Solver::return_value_source`（段2 で追加）が `depends_on_pending_result` を呼び、値の記録のたびに印を付け直された前向きの閉包（`pending_closure`）を作り直していた（全体の 10.6%）。ラムダの数の二乗になる。
3. `classes-300`: 三相化の後は、引数のリテラルが値の層（`Integer{v | v = 0}`）を持ったまま、J-R10b-7 の推論の選び方で基の型 `Integer` に決めた型クラスの型引数へ流れる。この自明な流れが呼び出しの数（900 件）だけ義務になり、各々が値の文脈の鎖を本体の先頭まで辿っていた。群 E の後の版に同じ計測を入れると、この入力で判定まで進む義務は 0 件だった。

### 対策

1. 解く段の入口の関門（`solve.rs` の `solve`、`solve/layers.rs` の `drop_unread_operators`）: 制約・組・規則に篩の材料が無く（演算子の関係だけが材料）、照合（`Body::matches`）と分解する束縛（`Body::bindings`）も無い本体では、演算子の規則を捨てて第二相に入らない。関係を読むのは、篩付きの行き先への義務（材料として篩が現れる）と網羅性の領域の絞り込みだけなので、受理・拒否・診断は変わらない（設計案第4.2節の 6 の層を落とす選択、L6）。これで段4 の生成の時点の関門は要らなくなった（外した版と付けた版の差は `functions-args-1000-*` で約 0.5 ms）ので、形ごとの特別扱いを減らすために外した（`configure_operator_layers`・`operator_consumer`・`operator_scalar_value`・`LayerPhase`。`layers_solving` の形へ戻した）。
2. 未確定の結果への依存（`solve/provenance.rs` の `depends_on_pending_result`）: 前向きの閉包を作り直さず、問い合わせの型の変数から `binding_dependents` の逆向きの辺（新しい `binding_sources`）を辿り、契約を持つ変数を通らずに未確定の結果へ届くかを調べる。答えは前向きの閉包と同じである（閉包は契約を持つ変数で止まり、逆向きにも同じ変数を通らない）。不要になった `pending_dependents`・`pending_dirty` を消した。
3. 自明な流れの義務（`context.rs` の `finish_refine_obligations`）: 行き先が推論の型変数（総称の型引数の具体化）で、確定した行き先が出どころの基の型そのものの、型引数も関数型も持たないスカラーであり、値の項を持たない義務は作らない（Lean の `Ty.LeQ.forget`。分解が見る不変・逆変・効果の位置が無いので必ず受理になる）。宣言の型への引数の義務は、引数ごとの検査の記録として残す（`call_argument_outcome` を使う試験が記録を確かめている）。

### 試験の変更

- `typeck::tests::refine_check::layers_follow_sources_after_cores`: 「出力の型に層がある」の確かめを、篩を書く行に限った。.34b の篩を書かない行（`c-r02` など）は、逆に層が出力されないことを確かめる（関門の退行の検査）。判定関数の結果（`u05`）は篩を書かなくても層を持つので、この対照は .34b の行に限る。
- `typeck::effects::tests::lazy_resources_and_taskgroup_placement`: 遅延の要素の位置に関係の層が残ることを観察する試験なので、戻り値の型に篩（`Lazy[Integer{v | 0 < v}]`）を置いて関係を読む後段を与えた。期待は変えていない。
- `desugar_export` の `export_operator_reference_core_arguments`（段3 で追加）: 不変の位置で演算子の層を落としても式自身の頂上の層は残ることを観察する試験なので、各行の先頭に照合（`match x with case _ -> () end match`）を置いて関係を読む後段を与えた。篩の注釈は書き出しの範囲外（篩の型を含む定義）になるので使わない。期待は変えていない。最初の work（終了 1、外側 175 秒）でこの試験が落ちて見つけた。

### 確かめ

- 全入力の比較: 段3 の取り込みの後の版（`f02ab9286` と同じソースの debug の実行ファイル）とこの版で、`r10b.38c2/capture.py` により 2,678 入力の終了状態・標準出力・標準エラーの全文を比べた。差は 0 本、両側とも timeout 0。
- 反例の台本: `misses=0`。
- `cargo test -p benitoite --lib typeck::`: 518 件成功・失敗 0。
- 時間（release、各版を一度起動してから交互に 7〜9 回、中央値）:

| 入力 | 群 C の前 | 群 E の後 | 段4 の `5871f4c75` | 対策の後 |
|---|---:|---:|---:|---:|
| `functions-args-1000-0` | 31.4 ms | 51.9 ms | 30.9 ms | 31.0 ms |
| `interval-flow-256` | 19.9 ms | 20.2 ms | 53.3 ms | 20.4 ms |
| `interval-flow-64` | 16.1 ms | 16.1 ms | 24.0 ms | 16.1 ms |
| `higher-0-300` | 33.6 ms | 37.6 ms | 55.3 ms | 35.7 ms |
| `higher-1-300` | 37.4 ms | 41.9 ms | 59.3 ms | 41.4 ms |
| `classes-300` | 46.0 ms | 49.0 ms | 56.0 ms | 48.5 ms |

- work: `scripts/check.sh --level work --base f02ab928669d05369aacdf68e18f46b2a43438c8 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test` を付けて sandbox の外で実行した。一回目は `desugar_export` の上の 1 件で終了 1（外側 175 秒）、試験を直した後の二回目は終了 0（外側 294 秒、lib 1,939 件成功・32 件 ignore）。
- スタック: `stages_fit_the_measured_stack_` で始まる 10 の完全名を、release で `--exact --include-ignored` により一件ずつ実行し、各 `test result: ok. 1 passed`。
- `call_allocations`: 20,000 定数が 479,637,567 バイト（段4 の `5871f4c75` の 479,620,799 から +16,768）、5,000 定数・1,000 診断が 253,711,548 バイト（同 253,698,764 から +12,784。上限 268,435,456 まで約 1,470 万）、fib(18)・fib(22) とも 59 回。増えた分は逆向きの辺の表（`binding_sources`）である。段3 の後の基準（507,487,503・266,912,412）よりは小さい。

- short（`tools/bench/results/2026-11-16-1720806e-comparison/`、群 C の前の版 `35f7b097b` と対策の後の `1720806e2`）: 三相化で遅くなった入力は全て退行の疑いが消えた（`interval-flow-256` 20.1→20.2 ms、`higher-0-300` 33.4→35.1 ms、`higher-1-300` 38.3→39.7 ms、`classes-300` 45.5→48.2 ms は達成、`functions-args-1000-0` 31.1→30.8 ms、`-1` 31.2→31.2 ms、`interval-width-Integer8-256` 20.7→21.0 ms）。残る退行の疑いは `interval-range-256`（43.7→49.9 ms）と `interval-http-256`（36.9→50.8 ms）の二つで、どちらも群 E の後（56.8 ms・55.1 ms）より速く、三相化ではなく群 C〜E で入った分の残りである。

### Codex のレビューと処置

本レビュー（`../../reviews/RV-R10b.38c4-perf-report.md`）の所見は 2 件だった。処置は `../../reviews/RV-R10b.38c4-perf-handling.md`。

- F1（受理・拒否が変わる）: 型クラスの辞書の選択も演算子の層を読む（探索の予算と E0705 の型の表示）。入口の関門が型クラスの制約を数えていなかったため、深さ 254 のリストの辞書の選択が E0715 から受理へ変わり、E0705 の型の表示も変わっていた。照合・分解する束縛・型クラスの制約・`try` の制約のどれも無い本体だけを入口で省き、第二相の直前にもう一度、型クラスの制約を含めて判断する形に直した。試験を二つ足した（一つは長いテスト）。
- F2（保守性）: `layers_follow_sources_after_cores` の `u05` の行で層の確認が抜けていた。.34b の篩を書かない行だけを「層が無い」側にし、ほかの行は全て「層がある」を確かめる形に戻した。

処置の後の確かめ: 全 2,678 入力の比較は段3 の後の版と差 0 本、反例の台本は `misses=0`、`cargo test -p benitoite --lib typeck::` は全件成功。時間（release、交互に 7 回の中央値）は `functions-args-1000-0` 30.3 ms（群 C の前 30.3 ms）、`interval-flow-256` 19.2 ms（19.0 ms）、`higher-0-300` 34.4 ms（32.3 ms、群 E の後 36.3 ms）、`higher-1-300` 38.6 ms（36.2 ms、群 E の後 40.8 ms）、`classes-300` 47.2 ms（44.3 ms、群 E の後 47.5 ms）。
- 処置の後の work: 終了 0（外側 331 秒、lib 1,940 件成功・33 件 ignore）。

### 処置の確認（Codex、一回）

`../../reviews/RV-R10b.38c4-perf-confirm-report.md`。F1 の再現（class-missing、class-budget-253〜255）は取り込み前の版と全文が一致し、F2 も解消と確認された。新しい所見 C1: 型の大きさの上限の検査（E0208、16,384 節）も篩の包みを節として数えるので、読まれない関係の層を作らなくなった分、指数的に大きくなる型（[probes/type-budget-12.bnt](probes/type-budget-12.bnt)、`dup` を 12 段）が E0208 から受理へ変わる。設計書 02-03「入れ子の深さ」の上限は作る型の木に掛かる資源の上限であり、違いの向きは拒否から受理だけで、書き出しは芯の型なので P1 も保つ。意図した違いとして受け入れた（処置の記録 `../../reviews/RV-R10b.38c4-perf-handling.md`）。したがって、この対策の「受理・拒否・診断を変えない」は、型の大きさの上限に掛かる入力を除く。全 2,678 入力の比較の差は 0 本である。

### 最終の short

`tools/bench/results/2026-11-16-2f9cf360-comparison/`（群 C の前の版 `35f7b097b` と `2f9cf3603`）。`functions-args-1000-0` 31.4→31.8 ms、`-1` 31.4→31.7 ms（判定不能、1.1 倍以内）、`interval-flow-256` 20.0→20.1 ms、`higher-0-300` 32.8→35.8 ms、`higher-1-300` 36.7→40.0 ms、`classes-300` 45.7→48.5 ms。退行の疑いは `interval-range-256`（43.2→50.7 ms）、`interval-http-256`（36.6→51.7 ms）、`interval-http-64`（+3.4 ms）で、群 C〜E で入った、義務ごとに値の文脈の鎖を本体の先頭まで辿る準備（`obligation_context`）による。三相化による退行ではない。扱いは設計者に尋ねる。

## 群 C〜E から残る退行の対策（2026-11-16、取りまとめ）

設計者の判断（2026-11-16「段5 の前に直すでお願いします」）により、段4 の取り込みの後に残った退行の疑い（`interval-range-256`・`interval-http-256`・`interval-http-64`）を、段5 の前に取りまとめが直す（ブランチ `m014/r10b.38c4b`、基準 `ce34a0eec`）。

### 原因

samply のプロファイルで、群 C の前の版との差は全て `Body::finish_refine_obligations` にあった（`interval-http-256` で型検査の本体の約 32%、`interval-range-256` で約 16%）。

- 義務ごとに、記録する文脈（Lean の `env`）を作るため、値の文脈の鎖を本体の先頭まで写して不動点で絞っていた。`bind` の数と義務の数の積の手間になる。
- 一時の計測で数えると、`interval-http-256` の義務は 1,024 件で、全てが record の欄への自明な流れ（文字列・整数のリテラルの値の層から、篩の無い欄の型へ）だった。判定に文脈を使わないのに、各々が文脈を写して具体化し、判定していた。

### 対策（`context.rs`）

1. 自明な義務（値の項を持たず、行き先が篩の無いスカラーで出どころの基の型そのもの）は、判定が常に `Accepted { usage: [] }` になる（Lean の `Ty.LeQ.forget`）。判定と記録する文脈の作成を省き、空の文脈で記録する。debug の構成では本来の判定と同じであることを `debug_assert_eq!` で確かめる。記録する文脈を読むのは試験だけで、型検査の試験は全件通った。
2. 記録する文脈の速い経路: 本体ごとに一度、各節から根の方へ辿って最初に出会う「常に残す節」（引数・事実・`bind` 以外の束縛）への表（`always_kept_links`）を作る。義務の型・値と常に残す節がどの局所も参照しないときは、`bind` の局所を飛ばして辿る。このとき従来の経路も `bind` の局所を残さないので、結果は同じである。局所を参照するときは従来の経路に戻す。
3. 同じ文脈の変換を使い回す案も試したが、欄ごとに引数の節が積まれて文脈の番号が義務ごとに違い、効かなかったので入れていない。

### 確かめ

- 全入力の比較: 段4 の取り込みの後の版とこの版で、2,678 入力（段4 で足した探り 1 本を除く共通の入力）の終了状態・標準出力・標準エラーの全文の差は 0 本。反例の台本は `misses=0`。
- `cargo test -p benitoite --lib typeck::`: 519 件成功（2 件 ignore）。`cargo clippy -p benitoite --all-targets -- -D warnings`: 終了 0。
- 時間（release、交互に 7 回の中央値）:

| 入力 | 群 C の前 | 段4 の取り込み | 対策の後 |
|---|---:|---:|---:|
| `interval-http-256` | 36.5 ms | 50.9 ms | 41.1 ms（1.13 倍） |
| `interval-range-256` | 42.4 ms | 48.9 ms | 45.9 ms（1.08 倍） |
| `interval-http-64` | 26.9 ms | 29.7 ms | 28.0 ms（1.04 倍） |
| `classes-300` | 44.2 ms | 46.9 ms | 47.4 ms |

### 残り

`interval-http-256` に残る差（約 4.6 ms）の大きな部分は、注釈の無い `bind` ごとに値の関係を局所の型へ足す処理（`finish_binding_values` の `relation_type`。Lean の `completeLetType` に当たる）と、義務ごとの写し・具体化である。前者を関係を読む後段の無い本体で省くと、出力する束縛の型が変わるので、この区切りでは入れない。
- work: 終了 0（外側 318 秒、lib 1,940 件成功・33 件 ignore）。
- `call_allocations`: 20,000 定数 479,637,567 バイト、5,000 定数・1,000 診断 253,711,548 バイト、fib(18)・fib(22) とも 59 回（段4 の取り込みと同じ）。

### Codex のレビューと処置（RV-R10b.38c4b-perf）

本レビュー（`../../reviews/RV-R10b.38c4b-perf-report.md`）の所見は F1 の 1 件だった。自明な義務の文脈を作らないと、作る途中の検査（未確定の型の内部の不具合、文脈に無い局所を除けない E0474）を飛ばし、型の無いラムダの引数を文脈に持つ入力（[probes/outer-refined.bnt](probes/outer-refined.bnt)）が終了 3 から終了 0 に変わった。処置（`../../reviews/RV-R10b.38c4b-perf-handling.md`）として、常に残す節が局所を参照せず型が確定していると確かめたときだけ文脈を省き、未確定なら従来と同じ内部の不具合を出し、局所を参照するなら従来の経路で文脈を作る形にした。節ごとの結果は覚えて使い回す。

処置の後の時間（release、交互に 7 回の中央値）: `interval-http-256` 43.8 ms（群 C の前 36.5 ms の 1.20 倍、段4 の取り込み 50.5 ms）、`interval-http-64` 29.3 ms（27.5 ms、1.07 倍）、`interval-range-256` 50.0 ms（43.6 ms、1.15 倍。この対策では変わらない）、`classes-300` 48.2 ms。全 2,678 入力の比較の差は 0 本、反例の台本は `misses=0`、型検査の試験は全件成功、clippy は終了 0。

残る差は、注釈の無い `bind` ごとに値の関係を局所の型へ足す処理（`finish_binding_values` の `relation_type`、Lean の `completeLetType`）と、義務ごとの写し・具体化であり、群 C・D の検査の作りの費用である。結果（出力する束縛の型など）を変えずに省く方法は、この区切りでは見つけていない。
- 処置の後の work: 終了 0（外側 360 秒、lib 1,940 件成功・33 件 ignore）。

### 処置の確認と直し（RV-R10b.38c4b-perf の確認）

処置の確認（`../../reviews/RV-R10b.38c4b-perf-confirm-report.md`）の所見 C1: 義務自身の型が参照する `bind` の局所の確定の検査を省く場合が残り、[probes/block-tester-return.bnt](probes/block-tester-return.bnt) が終了 3 から終了 0 に変わった。文脈を省く条件に、確定した `from`・`to` が局所を参照しないことを足した（処置は `../../reviews/RV-R10b.38c4b-perf-handling.md`）。報告の入力と `outer-refined.bnt` は基準と全文が同じになり、全 2,678 入力の比較の差は 0 本、反例の台本は `misses=0`、型検査の試験は全件成功。時間は `interval-http-256` 45.1 ms（群 C の前 37.4 ms の 1.21 倍、段4 の取り込み 51.3 ms）、`interval-http-64` 29.4 ms（27.7 ms）、`interval-range-256` 50.0 ms（43.5 ms）。
- C1 の直しの後の work: 終了 0（外側 347 秒）。
- 最終の short（`tools/bench/results/2026-11-16-db8001a0-comparison/`、群 C の前の版と `db8001a09`）: 退行の疑いは `interval-http-256`（38.2→45.8 ms、1.20 倍）と `interval-range-256`（45.2→51.7 ms、1.14 倍）の二つが残る。`interval-http-64`（28.2→30.3 ms）、`functions-args-1000-0`（33.3→33.0 ms）、`higher-0-300`、`classes-300`、`interval-flow-256` は退行の疑いが無い。残りの扱いは設計者に尋ねる。
