# R50-L.06ar のレビューの処置

取りまとめの再開指示を受け、P1 に従う九件の受理と、二十六件の拒否理由の保留を反映した。基準での照合は項目 4、再開後の変更と検査は後半に記録する。独立固定例の unittest は 94 件全て成功し、既定の Lean ビルドを完了した。実ソースの比較には `request-errors` の標準本体との接続に不一致が残る。

基準は `801a146b3fa10ade2da8507819104e5f41ab0795`（`m014/r50-l.06ap`）である。基準の実入口 `surfaceCheck` は、manifest が準備段階での拒否を期待する `named-declarations` を受理した。この時点で修正作業を止め、項目 4 の照合と記録を続けた。初回停止までは manifest の期待を維持した。作業中に HEAD は設計者の決定を記録した `ce7f93bef39103b559dec0e226dcb0a6063171d5` へ進んだ。基準とこの HEAD の間に `formal/`・`crates/` の差分はない。

[レビュー a](../../reviews/RV-R50-L.06ap-a.md)・[レビュー b](../../reviews/RV-R50-L.06ap-b.md)・[L.06ap](../r50-l.06ap/results.md)・[L.06aq](../r50-l.06aq/results.md)・[合わせの記録](../r50-merge-int/results.md)

## 変更ファイル

| 場所 | ファイル |
|---|---|
| `formal/` | `Benitoite.lean` |
| `formal/Benitoite/Exchange/` | `BodyFormation.lean`、`CheckInput.lean`、`CheckInputSimulation.lean`、`CompletedResponseExamples.lean`（新規）、`ResourceTraceCheck.lean` |
| `formal/Benitoite/Release/Refinement/Surface/` | `CheckArguments.lean`、`CheckDeclarations.lean`、`CheckPredicateProgramExamples.lean` |
| `formal/tests/` | `batch2-exchange/corpus.json`、`batch3-exchange/corpus.json`、`batch4-exchange/corpus.json`、`named-exchange/corpus.json`、`named-exchange/README.md`、`resource_trace_v1/file-writer.json` |
| `formal/tests/` | `test_batch4_exchange.py`、`test_interval_exchange.py`、`test_named_exchange.py`、`test_range_exchange.py`、`test_range_rejections.py`、`test_range_sources.py`、`test_width_exchange.py` |
| `crates/benitoite/tests/desugar_export/` | `named.rs`、`check_named.py`、`exchange-manifest.json`、`batch3/manifest.json` |
| `crates/benitoite/src/` | `builtins/funcs/file/resource_tests.rs`、`runtime/io/http/tests.rs`、`runtime/io/resource_trace_test.rs` |
| `scripts/` | `check-formal.sh` |
| 文書 | [07-04](../../../../design/07-quality/07-04-formal-semantics.md)、本記録（新規） |


## 1. corpus 19 の独立固定例

`opDicts`・`methName`・`funDicts` の値化に用いる依存列の結果型 `ret` が固定例に欠けていた。下表の四ファイルは独立の期待コアを持つ。宣言の依存列に呼び出しの型引数と型クラスの対象型を代入し、書き手が `ret` を書く位置に結果型を手で補った。 `echo` は型引数、`show` と `generic[Integer]` は `Integer`、`map` は対応する型構成子を成功型とエラー型に適用した型、`pure` は対応する `Result` または `UserResult` の型である。

| 変更したファイル（`formal/tests/` から） | 手で補った欄 |
|---|---|
| `batch2-exchange/corpus.json` | `opDicts` 4 |
| `batch3-exchange/corpus.json` | `opDicts` 4、`methName` 4 |
| `batch4-exchange/corpus.json` | `opDicts` 6、`methName` 5 |
| `named-exchange/corpus.json` | `methName` 1、`funDicts` 1 |

`formal/tests` で版が 19 の JSON を再帰走査し、欠落は上の 25 箇所だった。各ファイルで補った `ret` だけを取り除き、`git show HEAD:<ファイル>` の JSON と全体が一致することを確認した。`git diff HEAD --check` の出力はなし。最初の項目 4 の停止までは、固定例の試験に着手していなかった。

## 初回停止までの実入口の再現（項目 2、3）

`cargo test -p benitoite --test desugar_export <試験名> -- --nocapture` で、`export_effect_issuers_and_range` と `exports_request_content_as_the_same_record_type_in_declarations_and_signatures` は各 1 件成功した。既存の書き出しを再採取した段階で停止した。恒久検査の追加、範囲付きメソッドの試料の作成、修正前後の対照、`rangeImageTel` への変更は未実施である。

作成時の関門への回答は次のとおりである。

1. 実ソースの書き出しを `surfaceCheck` が受理し、負例では宣言した効果の範囲が本体で必要な範囲を覆わないことを識別できる、という交換の契約を検査する。
2. 標準取得関数が準備で欠ける、宣言が使わない原子の像を呼び出しで要求する、または被覆不足の負例が別の原因で拒否される退行を検出する。
3. Rust の既存試験は書き出しまでを検査する。Lean の独立固定例には、これらの実ソースで準備した標準参照と範囲の組み合わせがない。書き出しを既存の実入口へ接続すれば Lean 側の退行を検出できる。
4. 本番の差し込み口は不要である。既存の書き出しと `surfaceCheck` を使い、拒否の理由を交換の入口で照合する。

## 4. manifest の準備拒否の再照合

`B` は `<repo>/formal/.lake/build/bin`、`T` は一時ディレクトリである。Lean と Rust のソースは、既定ビルドの記録がある L.06aq の `d9b27306da4dafc5c7507b8ff58a4b37b783a754` と基準の間で同一だった。基準の作業木にあるビルド済みの `B/surfaceCheck` を使った。

Rust のコマンドは `CARGO_TARGET_DIR` に共有ビルド領域を指定した。既存の書き手が出力先をリポジトリ内に制限するため、`BENITOITE_DESUGAR_DIFF_DIR` は `<repo>/target/` 以下の今回の採取先を指定した。

| 対象 | コマンドと出力 |
|---|---|
| `named-declarations` | `cargo test -p benitoite --test desugar_export export_named_declarations_smoke -- --nocapture` は `1 passed; 0 failed`。 |
| `generated-record-property` | `cargo test -p benitoite --test desugar_export export_generated_record_property -- --nocapture` は `1 passed; 0 failed`。 |
| `k3/scope` | `cargo test -p benitoite --test desugar_export export_batch3_scope -- --nocapture` は `1 passed; 0 failed`。 |
| `programs` の 32 入力 | `cargo test -p benitoite --test desugar_export export_desugar_corpus -- --ignored --nocapture` の書き出しを使用した。 |

`B/surfaceCheck <corpus> <builtins> <stdlib> <group> <name> T/<報告>.json` を項目ごとに一回呼んだ。三文書は、既存の `check_named.py` と同様、入力の組と名前で一件ずつ選んだ。`named-declarations` は既存台本と同様に候補を除いて照合し、元の書き出し三文書でも再照合した。元の三文書でも終了 0、`"definitions":5`、`"result":{"ok":true}` であった。

全件の書き出しは golden の後にランダム入力 1,000 件を書く。golden の 32 入力が三つの出力列に揃ったことを確認し、試験の書き手が一時出力列に書いた JSON から該当する項目を取り出した。各列で入力名と組が32 件の期待と一致することを確認した。同じ書き手の版とカタログ識別子を文書に付け、入力の本文はそのまま渡した。選択済みの 32 入力の照合を起動した後、全件を書き出すセッションを中断した。終了 130 であり、Rust のこの試験を成功に数えていない。

35 項目のうち受理に変わったものは 9 件、理由が変わったものは 26 件、同じ原因で拒否したものは 0 件であった。終了は 0 が 9 件、1 が 1 件、2 が 25 件である。基準での既存の原因との照合には `formal/tests/test_range_sources.py` の `preparation_gaps` を使った。

| manifest | 入力 | 固定した原因 | 結果 | 実入口の出力 |
|---|---|---|---|---|
| named | `named-declarations` | `Scope.ScopeError.At` | 受理に変わった | 終了 0、`{"ok":true}` |
| named | `generated-record-property` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Result.mapError` |
| k3 | `scope` | `Scope.ScopeError.At` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Scope.checkHost` |
| programs | `testdata/acceptance/process_run.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Result.mapError` |
| programs | `testdata/eval/f15_list_functions.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.map` |
| programs | `testdata/eval/list_functions.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.map` |
| programs | `testdata/eval/width-display-numbers.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/io/l40-process-commands.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Result.mapError` |
| programs | `testdata/io/l40-random-handled.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard implementation body key: stdlib:Benitoite.Trait.Trait.Show[Boolean]` |
| programs | `testdata/network/address-in-use.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: out of scope standard key: Benitoite.Network.Http.serve` |
| programs | `testdata/network/redirect.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/respond-twice.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/routes-and-post.bnt` | `Http.sendIn`、`refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/status-above-range.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/status-below-range.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/status-informational.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/todo194-json-parse-server.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/network/todo198-cancelled-accept-reregisters.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.withTimeout` |
| programs | `testdata/network/unanswered-exchange.bnt` | `Http.sendIn` | 理由が変わった | 終了 2、`surfaceCheck: unknown builtin catalog key: Task.await` |
| programs | `testdata/packages/json-pure-depth-array` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.unwrapOr` |
| programs | `testdata/packages/json-pure-depth-object` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.unwrapOr` |
| programs | `testdata/packages/json-pure-same` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.unwrapOr` |
| programs | `testdata/packages/todo-handler` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.unwrapOr` |
| programs | `testdata/stdlib/bytes_l03_contracts.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Option.unwrapOr` |
| programs | `testdata/stdlib/l40-collections.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard implementation body key: stdlib:Benitoite.Trait.Trait.Show[String]` |
| programs | `testdata/syntax/f03_constants_aliases.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/test/user_assert_handler.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/test/values.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/traits/single.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/types/c11-collection-constants.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/types/first-release-constants.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/warnings/c11-duplicate-keys.bnt` | `refined result` | 受理に変わった | 終了 0、`{"ok":true}` |
| programs | `testdata/warnings/width-arithmetic.bnt` | `refined result` | 理由が変わった | 終了 1、`[0, 0, 1]`、`type or certificate check failed` |
| programs | `testdata/test/opaque-wrapper-key.bnt` | `refined result` | 理由が変わった | 終了 2、`surfaceCheck: program definition key overlaps a standard body key, an internal name or a public collision name` |
| programs | `testdata/stdlib/scope.bnt` | `Scope.ScopeError.At` | 理由が変わった | 終了 2、`surfaceCheck: unknown standard function body key: Benitoite.Result.mapError` |

拒否の調査と処置は計画どおり R50.05・R50.08・R50.10・R50.15 の範囲である。基準の再照合時点では実入口と manifest の期待を維持していた。[交換の manifest](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json)・[batch3 の manifest](../../../../../crates/benitoite/tests/desugar_export/batch3/manifest.json)

## 再開後の manifest の処置

取りまとめの決定により、Rust が受理した九つの入力の期待を P1 に従って Lean の受理とした。九件の `preparationRejected` を除いた。`check_named.py` は、同欄を持たない入力について `surfaceCheck` の終了 0 と `{"ok":true}` を要求する。受理の期待は Rust の型検査の結果と P1 の決まりに基づく。拒否した 26 件には、終了 2 の準備の診断 25 件と終了 1 の本体の診断 1 件を記録した。後者は `singleSurfaceFailure` と全件の `mismatched` に残し、受理に加えない。

| 理由の種類 | 入力と確認 | 担当 |
|---|---|---|
| 標準関数の本体の鍵がない | `Option.map`（束 4 の `fn:209`）、`Option.unwrapOr`（束 4 の `fn:211`）、`Result.mapError`（束 6 の `fn:219`）、`Scope.checkHost`（束 6 の `fn:1122`）は実現済み 550 行に含まれる。stdlib の標準参照に鍵があり、`materialize` はカタログから署名を引く。準備の `validateFunctionBindings` と `checkStandardFunction` は、それぞれ保持済みの `StandardStatic.coreFunctions` と `StandardModel.program` から核の本体を引く。どちらも八束の本体を検索しない。 | R50.15a・R50.15 の標準本体との接続 |
| 標準実装の本体の鍵がない | `Show[Boolean]` のメソッド `fn:689` と実装 `impl:6591` は束 4、`Show[String]` のメソッド `fn:688` と実装 `impl:6575` は束 3 に含まれる。`materialize` は鍵と署名を渡すが、`validateImplBindings` が引く `standardImpls` は、核と結合済みの保持表である。二つの実装を含まない。 | R50.15a・R50.15 の標準本体との接続 |
| カタログの対象外 | `Task.await` と `Task.withTimeout` はカタログの `outside` と `StandardModel.outsideNames` の両方に載る。`standardDocument` は二一覧を照合し、対象外の並行操作に署名を与えない。`Http.serve` は本体の `outside` で除かれ、理由は `TaskGroup.open` と `TaskGroup.spawn` への依存である。 | R50.08（標準表）、R50.15（接続） |
| 本体の再検査 | `width-arithmetic` の `f (fn:43)` は `[0,0,1]` で拒否される。単独は終了 1、全件入口の一入力の照合は `matched=1,mismatched=1,preparationFailure=0`。推論には成功し、本体の再検査は失敗した。案内の 28 件の問い合わせのうち 26 件が証明済み、2 件が再生時に `ProofStop.malformed` で拒否された。未知・予算切れは 0 件である。二つは `Set.fromList` の `18446744073709551615 - 0u64` に関する等値の問い合わせで、右辺がその差、左辺がそれぞれ局所変数 1 と 0 だった。証明書の未着ではなく、渡した証明書の再生の失敗である。 | R50.10・R50.15 |
| 保持済みの核の鍵との衝突 | `opaque-wrapper-key` の利用者の定義は `structuralKeys (fn:43)`。同時に stdlib が `Benitoite.Range.CheckedInteger.*`・`CheckedLength.*`・`CheckedIndex.*` の標準取得関数を指す。正規名は保持済みの `StandardModel.program` の鍵と実際に重なる。 | R50.05（取得関数）、R50.15（標準本体との接続） |

`lake-locked.sh codex-r50 env lean -M 12288 --run T/Probe.lean <corpus> <builtins> <stdlib>` を使い、
`normalizeV19`、`StandardDocument.materialize`、`canonicalInput` を順に呼んだ。出力は
`definition keys: [structuralKeys (fn:43)]` と `standard accessor collision … retained=true` 十件、
`recheck=false, certificates=28`、`certificate: proved` 二十六件、`certificate: rejected` 二件、
`result=Benitoite.Release.Refinement.ProofStop.malformed` 二件だった。

[対象外の本体の根拠](../r50-l.06ak/results.md#対象外の本体)・[カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)・[作業の割り当て](../units.md)

## 再開後の固定例の処置（項目 1）

四つの `corpus.json` は独立した手書きの固定例である。ファイルごとの編集箇所は項目 1 の表に示した。Rust の名前付き出力が明示する戻り型を、同じ位置に明示した。受理・拒否・件数は維持した。batch4 の範囲外の辞書引数番号の変異は、入口のスコープ検査で `invalid function body scope` と拒否された。これを出力の比較と区別し、同じ変異の終了 2 と診断を固定した。他の四つの変異も実入口でそれぞれ拒否を確認した。

区間の Python の書き手は、Lean が埋め込む表層版 18 に対して版 17 を書いていた。独立固定例の版の整数を 18 にし、失効した版の拒否は維持した。Rust の区間の書き出しは版 17 のままである。現行の接続に必要な作業は R50.13・R50.16b に残る。

| 検査 | 実行と出力 |
|---|---|
| batch4 の意味上の拒否 | `python3 -B formal/tests/test_batch4_exchange.py Batch4ExchangeTests.test_builder_semantic_rejections` は `Ran 1 test … OK`。 |
| 独立した区間の固定例 | `python3 -B formal/tests/test_interval_exchange.py --output T/interval-fixtures-v18` は `"calls": 144`、定義数は base・flow・width・range・domain の順に 8・9・41・7・108。flow-containers は燃料 40 で 1 件を除外し、燃料 80 で除外 0、終了 0。 |

## 再開後の実入口の修正（項目 2、3、5）

メソッドの頭は宣言が参照しない原子についても型・効果・範囲引数の像を求めていた。操作の頭と同じく、依存列が参照する原子の像を `rangeImageTel` で求める。`head_sound` と `head_result_support` の両方で `operationRangeTel_checked` を使う。Rust で型検査した `Fetch.fetch` の正例は、基準の `surfaceCheck` で終了 1、`[0,0,1,0]` の `call signature is invalid` だった。Rust の負例には `/other/**` を宣言し、範囲不足の E0519 と `uncoveredAtom` を先に照合する。Lean 用の負例は正例の呼び出し元の効果の上限だけを同じ範囲へ置き換える。

本体の通常の再検査が拒否したとき、推論した効果で型・証明書の再検査が通り、同じ効果名の原子を宣言の範囲が覆えない場合に、被覆不足の診断を付ける。成功と未知は元の判定経路を使う。書き出し後に `scripts/check-formal.sh` が `test_named_exchange.py --entry-exports` を呼ぶ。

標準取得関数は `standardNames` が真の準備で取り込む。`StdlibInput.accessorKeys` は入口が標準名を解決する際の中間値である。`canonicalDocuments` は既存の交換文書へ中間値を加えず、正規化の前後で明示的に引き継ぐ。この制約を型の定義に記した。

## 再開後の資源記録と説明（項目 7、8）

編成したテストデータの操作名と、Rust の資源表が観測した解放を分けた。明示 close のイベントは実行後の解放状態を、`releaseStarted` は実行前後の状態の変化を用いる。自動解放のイベントにも同じ状態の変化を用いる。Rust が `closeWriter` の後に返すスナップショットに、始点の失敗を写さない。解放済みの Writer の失敗は観測に現れないため、Lean は解放済みの行の `failure` を比較から外す。`checkResourceTrace_sound` の言明の形は同じであり、結論の `Chain` 内の始点・終点の等式が、失敗の観測をそろえた資源表の等式になった。推論した応答が遷移規則に従うことと、応答の各観測値の比較は維持した。

Rust は対象文字列を一律には資源表に保持しない。たとえば `FileWriter` にパスの欄はない。`targets` はシナリオが指定した対象を試験が記入する。この限界、五つの操作と自動解放、および `infer` が拒否する操作は 07-04 に記した。併せて、`checkCanonical_linked_transfer` を移送の補題として説明し、`originalTable B B₀` と `B₀` の同値は未証明と記した。実入口の模倣の結論と効果の被覆の対応を区別し、`formedBlock` の説明を実際に使う材料と等式の範囲に揃えた。

| 検査 | 実行と出力 |
|---|---|
| Rust の資源記録の書き出し | `BENITOITE_RESOURCE_TRACE_DIR=T cargo test -p benitoite --lib resource_trace` で、Writer・Reader・HTTP の記録を採取した。Writer の 4 行目の終点の失敗が `null` になった。Reader と HTTP は元の記録と一致した。 |
| Lean の資源記録の照合 | `lake-locked.sh codex-r50 env python3 -B tests/test_resource_trace.py --traces tests/resource_trace_v1 --report T/trace-report.json -- lean -M 12288 --run tests/resource_trace.lean` は `3 traces, 15 rows accepted; 23 mutations rejected`。 |
| 最終の Rust から Lean への照合 | `BENITOITE_RESOURCE_TRACE_DIR=T/resource-final cargo test -p benitoite --lib resource_trace_file` は 2 件、同じ出力先で `cargo test -p benitoite --lib exchange_respond_twice_and_releasing_checks_precede_socket_access` は 1 件成功。三つの JSON は固定例と一致した。採取先を `--traces` に指定した Lean の照合は `3 traces, 15 rows accepted; 23 mutations rejected`。 |

## 作業末の Rust の検査

`CARGO_TARGET_DIR` は指定の共有領域を用いた。

| コマンド | 出力 |
|---|---|
| `cargo fmt --all -- --check` | 終了 0。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile`、終了 0。 |
| `cargo test -p benitoite --test desugar_export` | `85 passed; 0 failed; 2 ignored`。 |
| `cargo test -p benitoite --lib` | `2132 passed; 6 failed; 34 ignored`。失敗六件はすべて `runtime::io::http::tests` で、OS の `PermissionDenied`。 |

## 実入口と応答契約の検査（項目 2、3、6）

`BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<採取先>` を指定し、`cargo test -p benitoite --test desugar_export <試験名> -- --nocapture` で `exports_request_content_as_the_same_record_type_in_declarations_and_signatures`、`export_effect_issuers_and_range`、`export_ranged_method` を実行した。各試験で `1 passed; 0 failed`。

`python3 -B formal/tests/test_named_exchange.py --entry-exports <repo>/target/<採取先>` は次の五件を照合した。終了 1 の二件は、どちらも理由が `declared effect range does not cover the inferred range`、位置が `[0, 0, 1]` である。

| 入力 | 出力 |
|---|---|
| `request-in` | `0 {"ok": true}` |
| `ranged-valid` | `0 {"ok": true}` |
| `ranged-rejected` | `1 {"ok": false, "error": …}` |
| `ranged-method-valid` | `0 {"ok": true}` |
| `ranged-method-rejected` | `1 {"ok": false, "error": …}` |

従来の応答の例は仮定側の名前を署名表に持たなかった。`CompletedResponseExamples` は実カタログの署名を読み、仮定側の全名に完成表の署名が存在する証拠を `Witness.signatureDomain` に持たせる。仮定側の純粋な応答は失敗を返す。IO は形に合う対象を記録し、資源表の規則が外部の失敗を許す操作では失敗を返す。開いた Listener のポートと開いた Exchange の要求は、資源表が保持する値を返す。明示 close と自動解放には `ResourceState.Close` を使う。応答全体について、結果の型と範囲、事象の対象、資源表の整形式、名前の不在と解決前後の対応を証明した。例は、空の利用者プログラム `StandardModel.program []` と内部行のない完成表における `CompletedResponseContract`・`NamedCompletedResponseContract`・`CompletedSimulationResponseContract` の充足である。実入口の四定理の `P`・`B` での充足は未証明であり、この例の充足とは区別する。

`lake-locked.sh codex-r50 env lean -M 12288 T/Witness.lean` は `catalog response witness: delta=80 IO=47 resource=16`、終了 0。実カタログでの `verify` の成功は、既定ビルドの `#eval` による計算の照合であり、核での証明とは区別する。


## 全件入口の準備に残る制約（項目 4）

個別の入力を分けた `surfaceCheck` は、更新した manifest の 35 項目をそれぞれ照合した。終了 0 は 9、終了 1 は 1、終了 2 は 25 である。33 件目以降を含め、準備の診断は名前と文まで照合した。

32 件の programs をまとめた三文書を `surfaceCheckAll` に渡すと、入力を読む段で `unknown builtin catalog key: Task.await` と終了 2 になった。入力ごとの集計に進む前に対象外の操作を参照する一文書で止まるため、全件の一致に算入しない。原因を確かめる補助の照合では、その読み取りで止まる 9 入力を除き、`matched=25,mismatched=1,preparationFailure=14` を得た。除いた 9 件は個別の確認には全て含む。既存の全件入口の実装と交換形式を保ち、まとめて読む段の対象外の扱いは R50.08・R50.15 に申し送る。

## 束 1〜8 の検査

`cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` は `1 passed; 0 failed`。採取資料を作業木の外へ移し、既存の `StandardBodyBundles.check` と `Summary.agrees` を呼ぶ一時実行器を `lake-locked.sh codex-r50 -d T/native build runBundles` でビルドした。出力は `Build completed successfully (2327 jobs).`、`wait=468s run=218s rc=0`。束 7 だけは L.06ak と同じ二つの固定証明書を付けた。[束 7 の証明書](../r50-l.06ak/results.md#束-7-の証明書)

`T/native/.lake/build/bin/runBundles <束番号> <input> <builtins> <operators>` を束ごとに実行した。全件終了 0。

| 束 | 出力の `realized` | `accepted` | `deferred` |
|---|---:|---:|---:|
| 1 | 64 | 60 | 4 |
| 2 | 72 | 72 | 0 |
| 3 | 68 | 59 | 9 |
| 4 | 75 | 70 | 5 |
| 5 | 54 | 54 | 0 |
| 6 | 70 | 67 | 3 |
| 7 | 76 | 76 | 0 |
| 8 | 71 | 70 | 1 |
| 合計 | 550 | 528 | 22 |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,309,569 | `f65744ccf4f5e72a3ee888fb830c5fa3e33339d38adeb71c4664b25c35f599eb` |
| `standard-bodies-builtins.json` | 138,625 | `2945d74fe435721d858ed881c383c55ee6e056436bda230720845bab62f2c35c` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

## 範囲と幅の固定例の追加の照合

| 検査 | 実行と出力 |
|---|---|
| 範囲と区間の版の独立固定例 | `test_range_exchange.py` の 9 メソッドを一件ずつ実行し、9 件終了 0。 |
| 幅の固定例 | `python3 -B formal/tests/test_width_exchange.py -v` は `Ran 4 tests in 1006.764s`、`OK`。当初の各入口 5 秒では途中で終了したため、入口ごとの待ち時間を他の固定例と同じ 60 秒にした。受理、拒否、件数は維持した。 |
| 範囲の独立した正負例 | `test_range_rejections.py --exports <採取先>/range-sources --output T/<比較先>` を入力別に分け、同じ三入口・同じ期待を照合した。入力 15 件と Rust のみの拒否 1 件、定義 26 件、期待にある非 Top 56 箇所、準備拒否 0。対照ソースの同一性の比較 3 件、必須判定の拒否 2 件、型付けの被覆不足 5 件、正例 8 件。型が付くことを許している既知の処理系との差 1 件は台本の従前の区分で数えた。 |
| 範囲判定の予算 | `test_range_budget_sources.py --rust-dir <採取先>/range-budget --output-dir T/<比較先>` は `success: true`、`leanComparedCases: 2`、`leanPreparationRejectedCases: 0`、`requiredReasonComparisons: 2`。番号付け停止の 1 件は Rust のみ。既知の補助の差は `expected: 6, actual: 4`。 |
| 既知差と対照例 | `test_range_known_differences.py --cli <共有 Rust CLI> --output-dir T/<比較先>` は `success: true`、対象 3 件。 |

範囲の独立した負例では、新しい被覆不足の診断を単体と全件の入口で同じ位置 `[0,1,1]` に固定した。試験の個別の入口が 30 秒に達したため、入口ごとの上限を 90 秒にし、三入口の照合を入力ごとに分けた。打ち切られた実行は件数から除いた。

## 独立固定例の全件と Lean の作業末の検査

`python3 -B formal/tests/test_<対象>_exchange.py <試験名>` 相当の unittest の入口で、全 94 メソッドを実行した。単体では版を読む試験が 20 分の上限に達したため、named・batch5・extensible の `test_old_versions_are_rejected` を入口と文書の組に分け、元のループの全版を検査した。各対象 15 組、名指しの版は順に 156・128・128 件で、45 組全て終了 0。打ち切った分は成功に含めず、分割した全組で確認したメソッドを各一件として数えた。固定例の `ret` と交換の版の検査は基準の実行器で始め、実入口を再ビルドした後は、範囲の入口、受理・拒否の対照と更新した manifest も再確認した。

| 対象 | 実行したメソッド | 成功 |
|---|---:|---:|
| batch2 | 8 | 8 |
| batch3 | 6 | 6 |
| batch4 | 15 | 15 |
| batch5 | 8 | 8 |
| named | 13 | 13 |
| extensible | 22 | 22 |
| try | 9 | 9 |
| range（区間の表層版を含む） | 9 | 9 |
| width | 4 | 4 |
| 合計 | 94 | 94 |

独立した区間の固定例は別の Python の入口で 144 回、資源記録は 3 記録・15 行と変異 23 件を照合した。

Lean のビルドは指定の `LAKE_LOCK_DIR` と `lake-locked.sh codex-r50` で実行した。ビルドのメモリ上限は `lakefile.toml` の `-M 12288`、単一ファイルには同じ引数を指定した。

| コマンド | 出力 |
|---|---|
| `lake-locked.sh codex-r50 build surfaceCheck surfaceCheckAll` | `Build completed successfully (2317 jobs).`、終了 0。 |
| `lake-locked.sh codex-r50 build` | `Build completed successfully (2722 jobs).`、`wait=56s run=892s rc=0`。 `sorry` の使用の警告と `sorryAx` は 0。 |
| `lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` | 33 宣言の `#print axioms`、終了 0。`propext` のみ 6 件、`propext`・`Quot.sound` 1 件、`propext`・`Quot.sound`・`Classical.choice` 26 件。`sorryAx` は 0。 |
| `git diff HEAD --check`、`bash -n scripts/check-formal.sh`、変更した Python・JSON の構文の照合 | 終了 0。 |

初回の既定ビルドは `CheckPredicateProgramExamples.floating_entry` で既定の 200000 心拍を使い切った。この例だけを 400000 に設定した。初回の実行は 20 分で中断した。終了した自分のセッションの残留ロックを、持ち主の PID が存在しないと確認して除いた。残る対象をビルドして、既定ビルドを再実行した。

実入口の四定理 `checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation` の言明と、`head_sound`・`head_result_support`・`checkDef_unknown` の言明を基準の本文と照合し、一致を確認した。主な定理、信頼条件、01-12 は改めていない。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| 最終の既定ビルド | 387,658 | `4b0e9f1f1450b12051b0d7545ffa78c70269735291683bf4f974ea0d541d3150` |
| 最終の公理監査 | 4,914 | `15a24cad18e56080eb1487a8af93aba670cc7c7e382f765fd8c245900a9628f3` |
| 最終の manifest の個別照合 | 1,406 | `e6b2b54a606b2c97914443ea946cbd5fca64eebf0903b643623c66204e76f557` |

## 計画からのずれと申し送り

- 初回の停止条件に従い、九件の受理を報告してから manifest を更新した。再開後は取りまとめの P1 の決定を使い、拒否を維持する二十六件の理由と担当を記録した。
- 追加で行った実ソースの比較 `test_range_sources.py --exports <採取先>/range-sources --cli <共有 Rust CLI> --output T/<比較先>` は、単独実行を中断し、入力の検査と既に全件通過した範囲の正負例の検査を分けた。対象の Rust 受理 17 件の表層照合は、一致 15、分類済みの準備拒否 1、不一致 1。診断の部分集合は 26 入力・50 コマンドが成功した。全体は `AssertionError: surface check mismatches: request-errors`、終了 1。
- `request-errors` の stdlib 文書は `functions[0].bodyKey` に `Benitoite.Network.Http.clientRequest` を持つ。カタログの本体は対象内、束 2 は同関数 `fn:894` を実現する。今の入口は核の本体の保持表から鍵を引けず、終了 2 で `unknown standard function body key: Benitoite.Network.Http.clientRequest` と報告する。試験には受理の期待を残した。標準本体の接続を担当する R50.15a・R50.15 へ渡す。
- Rust の全 corpus の書き出しは制限時間で打ち切り、全比較の成功には数えていない。通常の統合試験の全 85 件と、別に実行した標準本体の書き出し 1 件は成功した。lib の六件は sandbox の既知の HTTP の失敗である。
- 全件入口の対象外の読み取りと Rust の区間の表層版の差が残る。保持済み取得関数の衝突と `width-arithmetic` の証明書再生は、項目 4 の表の担当へ渡す。

## 処置の確認への処置

確認レビューの対象は HEAD `ce7f93bef39103b559dec0e226dcb0a6063171d5` と前回の作業木の変更である。性能の基準には指定どおり `801a146b3fa10ade2da8507819104e5f41ab0795` を使った。[処置の確認レビュー](../../reviews/RV-R50-L.06ar.md)

### 固定した準備拒否と衝突の診断（重-1・軽-1）

`DIRECT_GAPS` と衝突の診断の分類は、各入力の拒否理由を manifest と照合する `check_named.py` と `check_batch3.py` の呼び出しで有効にした。範囲の実ソースの比較は、実入口の終了が 2 で、診断の文がその入力の `preparationRejected` と一致した場合に限って準備拒否と記録する。全定義の検査済みの一覧・群数・定義数は、単独と全件の表層検査が揃った入力を数える。準備に失敗した入力についても、独立の脱糖・組込み表・網羅性の比較と、ケースが定めた実行時の照合を行う。`formal_interval.py` の `range_counts` は準備拒否の件数、入力名と診断、検査済みの定義数を固定の期待と照合する。

`old-ip` は、以前は P1 の不一致として数えていた入力で、設計者の了承待ちである。`k3/scope` と同じく標準の `Scope.checkHost` の本体を実入口が引けない。照合の固定欄に `unknown standard function body key: Benitoite.Scope.checkHost` を置いた。了承が得られなければ固定欄を除き、不一致に戻す。標準本体との接続は R50.15a・R50.15 への申し送りに含める。`request-errors` の受理の期待は従前どおりである。

同じ Rust の書き出しの `old-ip` を、実際の `check_surface` で固定欄ありと欄を除いた一時の変異の双方に通した。固定欄ありは `preparationRejected`、欄を除くと終了 2 を `mismatched` と記録し、`surface check mismatches: old-ip` になった。既定の `preparation_gaps` からは分類を得なかった。最終 manifest の読者に準備拒否の件数を 0 とした一時報告を渡すと、`range source surface counts differ from independent expectations` で拒否した。変異は作業木の外に置き、固定欄のある文書を保った。

衝突の診断には `programKeys` のうち `SeparateKey` を満たさない鍵を列挙する。従来の分岐は `KeysSeparate` で判定し、拒否するときの文に鍵を加えた。`opaque-wrapper-key` の期待は衝突した取得関数の鍵十個を順序も含めて固定する。

test-audit の関門では、守る契約を、準備で型付けに進めなかった入力の識別、入力ごとの固定理由、最終集計の正しさとした。期待のない準備拒否、別の鍵での衝突、準備拒否を検査済みとする集計が退行になる。以前は診断の分類だけで許される呼び出しがあり、名前ごとの理由と検査済み件数を確かめられなかった。既存の実入口と manifest の読者を使うので、本番の差し込み口は不要である。

### 応答契約の証人と資源の等式（中-1・軽-3）

`CatalogShape` と、同条件から三つの応答契約を与える `contract` を公開した。`fromCatalog_exists` は `verify doc = .ok v` から `∃ w : Witness, fromCatalog doc = .ok w` を示す。ここで作るのは空の利用者プログラム `StandardModel.program []` と内部行のない完成表での契約の充足であり、実入口の四定理の `P`・`B` での充足とは区別する。後者は未証明である。実カタログでの `verify` の成功は `#eval` による計算の照合であり、核での証明とは区別する。これら二つの区別を 07-04 と前回の証人の段落にも明記した。

07-04 の `checkResourceTrace_sound` の説明には、結論の始点・終点の等式が解放済みの Writer の `failure` を除いた等式であることを明記した。

### programs の全件の期待（軽-2）

`programReports.surfaceCounts` の `matched=51558`・`preparationFailure=23`・`mismatched=1` は、入力ごとの観測から算術で得た期待である。全件の入口での件数は未観測である。全件の入口は対象外の `Task.await` により文書を読む段で終了するため、`check-formal.sh` の `check_named.py` の programs の段は現在失敗する。区間の表層版の差、実ソースの `request-errors` と並ぶ既知の失敗である。

### ビルドと範囲の比較

| 検査 | コマンドと出力 |
|---|---|
| 実ソースの採取 | 指定の `CARGO_TARGET_DIR` で `cargo test -p benitoite --test desugar_export export_range_ -- --nocapture` は `2 passed; 0 failed`。`export_batch3_scope`・`export_named_declarations_smoke`・`export_generated_record_property` は各 1 件成功。 |
| 範囲の実ソース | `python3 -B formal/tests/test_range_sources.py --exports <採取先>/range-sources --cli <共有 Rust CLI> --output T/range-source-comparison` は終了 1、`surface check mismatches: request-errors`。一致 15、固定した準備拒否 1（`old-ip`）、不一致 1。検査済みの一覧には 15 入力・16 定義を載せ、準備で止まった二入力を含めなかった。独立した拒否比較は 16 群、診断の部分集合は 26 入力・50 コマンドで成功。 |
| 最終 manifest の集計 | `runpy` 経由の `range_counts(T)` は実際の不一致を含む報告を `range source comparison missing or incomplete` で拒否。準備拒否の件数を落とした報告も、件数の照合まで進めて拒否を確認した。 |
| 既定の Lean ビルド | `lake-locked.sh codex-r50 build` は `Build completed successfully (2722 jobs).`、`wait=884s run=164s rc=0`、`sorry` の使用の警告と `sorryAx` は 0。`#eval` は `catalog response witness: delta=80 IO=47 resource=16`。 |
| 公理の監査 | `lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` は終了 0。`overlappingProgramKeys`・`prepareCheckedParts`・二つの実入口・`CatalogShape`・`contract`・`verify`・`fromCatalog`・`fromCatalog_exists` の 9 宣言は全て `propext`・`Classical.choice`・`Quot.sound` の範囲。`sorryAx` は 0。 |

実入口の四定理と `checkResourceTrace_sound` の言明は基準の本文と一致した。今回の Lean の変更は拒否の文言と例の証明に限る。束の受理判定と証明書待ちの判定が同じなので、束 1〜8 の件数の再実行は省いた。今回の変更先は `CheckInput.lean`・`CompletedResponseExamples.lean`、`test_range_sources.py`・`formal_interval.py`・`check_named.py`・`check_batch3.py`、二つの期待の JSON 文書、07-04 と本記録である。

`check_named.py` の `run_surface` と現行 manifest で、programs の対象 32 件を個別に再照合した。受理 8 件、本体拒否 1 件、準備拒否 23 件が一致した。`opaque-wrapper-key` の診断で取得関数の鍵十個が一致し、同じ文を通常の分類に渡すと分類を得なかった。`check_named` の `named-declarations` と `check_batch3.py` の `k3`（1 入力・5 定義・六入口）は通った。`generated-record-property` は単独と全件の表層入口で `unknown standard function body key: Benitoite.Result.mapError` が manifest と一致した。同じ入力の smoke 全体は脱糖の既知差で終了 1。基準版と変更後の両方で、既知差のある定義は 1 件、manifest の期待は 5 件だった。

対象 32 件をまとめて `check_named.py` の `full_report` 経由で `surfaceCheckAll` に渡すと、`surfaceCheckAll: expected 0, got 2`、報告の `preparationErrors` は `["unknown builtin catalog key: Task.await"]` だった。この実行は集計の成功に数えない。

### 準備と本体検査の所要（中-2）

L.06al と R50.08d の記録には範囲の拒否比較の成功と件数があり、入力・入口別の所要は載っていない。基準コミットの `formal/` を `git archive 801a146b3 formal` で作業木の外に展開し、ビルドキャッシュは `cp -cR` で別にした。着手前のディスク空きは 69 GiB。基準の `lake-locked.sh codex-r50 build desugarDiff builtinCheck surfaceCheck surfaceCheckAll` は `Build completed successfully (2323 jobs).`、`wait=0s run=1112s rc=0`。基準・変更後の両ビルドは `-M 12288` で検査した。[L.06al](../r50-l.06al/results.md)・[R50.08d](../r50.08d/results.md)

幅の独立固定例から正例一つの定義を使い、`builtinCheck` と `surfaceCheck` のプロセス起動から終了までを測った。範囲の比較は `test_range_rejections.py` の `write_inputs` と `one_input` から負例 `effect-not-covered` と対照の正例 `effect-not-covered-accepted` を作り、両版に同じ三文書を渡した。各版の各入口を 2 回走らせ、二巡目は版の順を逆にした。単独の表層入口は `fn:901` を選び、別に 30 回ずつ検査を繰り返した二プロセスの `checkNanos` も採った。表層の本体所要は、プロセスの起動と入力準備を終えてから測る `checkNanos` の中央値である。

入口の所要は起動から終了までの 2 回の中央値で、単位は秒である。

| 入力 | 入口 | 基準 | 変更後 | 終了 |
|---|---|---:|---:|---:|
| 幅の正例一つ | `builtinCheck` | 6.127 | 5.666 | 0 |
| 幅の正例一つ | `surfaceCheck` | 9.057 | 8.528 | 0 |
| `effect-not-covered` | `desugarDiff` | 5.659 | 5.667 | 0 |
| `effect-not-covered` | `surfaceCheckAll` | 9.921 | 9.583 | 1 |
| `effect-not-covered` | `surfaceCheck` | 9.500 | 9.608 | 1 |
| `effect-not-covered-accepted` | `desugarDiff` | 5.681 | 5.706 | 0 |
| `effect-not-covered-accepted` | `surfaceCheckAll` | 8.728 | 8.660 | 0 |
| `effect-not-covered-accepted` | `surfaceCheck` | 8.804 | 8.698 | 0 |

幅の正例の `surfaceCheck` で本体検査を引いた所要は基準 9.018 秒、変更後 8.489 秒だった。プロセス内部で計測した `preparationNanos` は、それぞれ 2.836 秒と 2.815 秒である。本体検査を引いた所要には、入力の準備のほか、プロセスと組込み表の初期化、報告の出力なども含まれる。取りまとめの標本で多かった `Order.charListCode` の呼び出し元は、`checkAssumedSignatures` から `checkAssumedRowShape`・`checkIOShape`・`checkExactEffect`、`rawEffEq` を経る `atomsCompare` である。今回の計測は時刻の差を使い、関数ごとの標本は取り直していない。

| 入力 | `checkNanos` 60 件の中央値（基準、秒） | 変更後（秒） | 増分（秒） |
|---|---:|---:|---:|
| `effect-not-covered` | 0.551311 | 0.755034 | +0.203724 |
| `effect-not-covered-accepted` | 0.063988 | 0.063310 | −0.000678 |

起動と準備を除くと、負例は約 0.204 秒（37%）増え、正例の差は 1 ms 未満だった。正例の差を引いた増分も 0.204401 秒である。両例の呼び出しはメソッドを使わない。負例は、基準の型・証明書の再検査の拒否から、`bodyFailure` による推論と再検査を経た範囲の被覆不足の拒否に変わった。この差分は拒否経路全体の増分を測った値であり、個々の再推論の呼び出しは別々には計測していない。単発の入口の最大は 10.335 秒で、従前の 30 秒の打ち切りは再現しなかった。性能の修正は計測に含めていない。

計測の生の記録は 11,353 バイト、SHA-256 は `c6001328e7a90adcfde99eb084d8f113702b6b6b8b891a65b85f4f66ad88d061`。


### 取りまとめの追記（2026-11-23 の設計者の決定）

確認レビューの所見について、設計者が次を決めた（改造の README の 2026-11-23 の項）。本記録の上の表と申し送りで「R50.15a・R50.15 の標準本体との接続」と書いた渡し先は、新しい単位 R50-L.06as に改める。

- 束で実現した標準の本体と実装を実入口の準備が引く作業は R50-L.06as が受け持つ。manifest の準備の拒否 25 件、`old-ip`、`request-errors` が受理に変わることを群 C の締めで確かめる。`old-ip` の固定の拒否の期待は、R50-L.06as までの暫定として了承された扱いであり、R50-L.06as で受理の期待に戻す。
- 形式化の対象外とした並行の操作（`Task.await`・`Task.withTimeout` と `Http.serve`）を使う 9 入力は P1 の範囲から外し、「形式化の範囲外」として数える。
- 実入口の四定理の `P`・`B` での応答契約の充足は R50-L.07 の完了条件とする。
- 入口の起動の費用（基準でも約 6 秒）は R50-L.06at で直す。`bodyFailure` による負例の増分（約 0.2 秒）は直さない。
