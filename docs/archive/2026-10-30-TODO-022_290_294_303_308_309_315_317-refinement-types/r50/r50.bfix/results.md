# R50.Bfix の結果

基準 B_WORK は `152e29f23a0959ad866de907e2d4e8dcbdc22274`、作業ブランチは `m014/r50.Bfix` である。[群 B のレビュー](../../reviews/RV-R50.B.md)と [Lean 側の処置](../r50-l.bfix/results.md)を根拠とする。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [R50.06 の結果](../r50.06/results.md) | 潜在効果だけが引数に依存する明示ラムダの診断と終了状態を訂正し、docs/todo の TODO-360 への登録を記した。 |
| [02-05「出力」](../../../../design/02-impl/02-05-typechecker.md#出力) | `TypeckOutput::alias_declarations` の鍵、値引数の順序、展開済みの本体を表に加えた。 |
| [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs) | 既存の `named::export_dependent_lambda_annotations` に、穴順を入れ替えた部分適用と、第二引数が第一引数を参照する明示ラムダを加えた。 |
| 本書 | 局所検査と申し送りを記した。 |

## 完了条件の照合

| 処置 | 確認した値 |
|---|---|
| 中-2 | レビューのソースを `target/debug/benitoite check "$R50_TMP/effect.bnt"` に渡すと終了 3。出力は `internal error: internal compiler error` と `= note: refinement name is not a value`。E0514 は出なかった。docs/todo の TODO-360 を確認した。 |
| 軽-4 | `rg -n -e 'pub struct AliasDeclTypes' -e 'pub alias_declarations' crates/benitoite/src/typeck/mod.rs` は宣言を 212 行・255 行に出した。`AliasDeclTypes` の二つの欄を 02-05 の「出力」の 420 行と照合した。 |
| 軽-5 の部分適用 | `reorderedHoles` は宣言順 `n, m, x` の `sumTarget` を穴順 `m, n, x` で部分適用する。表層の穴の宣言位置は `[1, 0, 2]`。表層と核の署名で、`x` の篩の自己は 0、`n` は 1、`m` は 2 である。核の `app` の実引数は `[1, 2, 0]`。 |
| 軽-5 の明示ラムダ | `dependentArgument` の第二引数 `x` の篩は `n` を番号 1 で参照する。結果の篩では全引数が束縛済みなので `n` は番号 2 である。核は同じ署名の `dependentLam` で、本体は `x` を番号 0 で返す。 |

正例の番号と核の形は、Rust の出力を手で定めた期待と照合した。構成子の二穴と外側参照の組み合わせについては下記の到達確認を行った。

### Lean の実入口

`formal/` で、依頼に指定されたロックの包みと作業木の `formal/.lake` を使った。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼に指定された値である。それ以外のコマンドはリポジトリの根で実行した。`R50_TMP` は局所照合の一時ディレクトリである。

```sh
LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build desugarDiff surfaceCheck
```

ビルドは終了 0。`Build completed successfully (2107 jobs).`、`[lake-locked] wait=0s run=940s rc=0`。以下の 4 入力は、このビルドで生成した両方の実行ファイルに渡した結果である。

Rust の書き出しは [R50.06 の局所照合](../r50.06/results.md#lean-の実入口による完了条件の照合)と同じく、一時領域への複写を corpus 18、組込み表と標準宣言表 9 に合わせた。定義の頭・表層・核・可視性と data の情報を保った。定義内の関数参照がすべて同じ入力の定義を指すこと、効果が専用の Fail に限られること、操作・ハンドラ・辞書・組込みの関数への参照がないことを構造で確認した。この入力で参照しない corpus の `candidates`・`primOps`・`classes`・`impls`、組込み表の `effects`・`effKinds`・`prims`・`supplementalPrims`・`resources`・`admitsR`、標準宣言表の `impls` は空とした。`issuerEffects` と `handlerObservations` は空で明示した。元の表に版番号と corpus の必須欄だけを設定した試行は、組込み効果の `issuers` の欠落で終了 2 だった。

Rust の負例は、`forward-hole.bnt` で `sumTarget(m: _, x: _, n: _)` として `n` を後ろの穴に移し、`forward-lambda.bnt` で `lambda(x: Integer{v | v = n}, n: Integer)` として `n` を後ろの引数に移した。Lean の `forward-hole` は同じ順の変更を表層の穴に行い、`x` の篩で `m` を 1、まだ束縛されていない `n` の位置を 2 とした。`unbound-hole-index` は正例の穴順を保ち、`n` の番号 1 だけを範囲外の 3 に変えた。`forward-lambda` は第二引数の篩の参照を 1 から範囲外の 2 に変えた。Lean の負例では、検査対象の表層だけを変更し、比較する核は正例のままとした。

```sh
target/debug/benitoite check "$R50_TMP/$case.bnt"
formal/.lake/build/bin/surfaceCheck "$R50_TMP/$case-corpus.json" \
  "$R50_TMP/builtins.json" "$R50_TMP/stdlib.json" golden r50-dependent "$R50_TMP/$case-surface-report.json"
formal/.lake/build/bin/desugarDiff "$R50_TMP/$case-corpus.json" "$R50_TMP/$case-desugar-report.json"
```

| 入力 | Rust の CLI | `surfaceCheck` | `desugarDiff` |
|---|---|---|---|
| `positive` | 終了 0、診断なし。 | 終了 0、`"definitions":18,"result":{"ok":true}`。 | 終了 0、`golden programs: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0`、`golden functions: matched=18 mismatched=0 outOfScope=0 excluded(check error)=0`。 |
| `forward-hole` | 終了 2、`error[E0476]: this partial application cannot be given a function type`（5 行 10 列）。 | 終了 1、`path=[0,4,1]`。 | 終了 1、`reorderedHoles (fn:47)` の `definition.body.ret.value.dependentLam.body.app.args[0].var.index`。 |
| `unbound-hole-index` | 未実施。交換の番号だけを変更した対照である。 | 終了 1、`path=[0,4,1]`。 | 終了 1、`reorderedHoles (fn:47)` の `definition.body.ret.value.dependentLam.signature.dependentFn.params[2].refined.predicate.eq.right.add.left.var.index`。 |
| `forward-lambda` | 終了 2、``error[E0342]: the type of a parameter cannot refer to `n` here``（2 行 36 列）。 | 終了 1、`path=[0,5,1]`。 | 終了 1、`dependentArgument (fn:48)` の `definition.body.ret.value.dependentLam.signature.dependentFn.params[1].refined.predicate.eq.right.var.index`。 |

`surfaceCheck` の三つの拒否理由は `type or certificate check failed` である。`desugarDiff` の負例は各 `golden functions: matched=17 mismatched=1 outOfScope=0 excluded(check error)=0` だった。

### 構成子の二穴での到達確認

レビューの `apply2(f: Two.Two(_, _), x: x)` を、構成子の穴名 `arg1, arg2` を使う関数型と `x: Integer{v | v < n}` で検査した。型検査は終了 0。仮の試験から通常の `Export::push` に渡した出力では、`partialCon.tys[0]` と二つの `hole.ty` はいずれも `{"base":{"name":"Integer"}}` だった。`Three.Three(_, _, x)` で外側の篩を持つ固定実引数を与えた形、固定実引数の型で篩を `Anchor[T]` や `List[T]` の内側に置いた形でも、二つの穴は `Integer` だった。固定実引数自体を `T = List[Integer{v | v = n}]` と推論させる形でも、穴の型は `List[Integer]` だった。二穴と結果に外側の値を参照する篩を明記して直接返す対照（`Two.Two`、固定実引数付き、`Anchor[T]` または `List[T]` 付き）は E0474 で拒否された。

`Decls::check_data` は構成子の欄を空の値の文脈で検査するため、宣言に呼び出し元の値を書けない。調べた入力では、参照を持ち込める位置は呼び出しで決まる型引数である。二穴を残すと型引数が生成した関数の引数にも現れる。この負の位置では、推論で得た頂上の篩より基の型を選ぶと 02-05 の「篩の層の決定」が定めている。型の注釈を受け取る側に置いた試行でも、呼び出しで求めた穴の型には篩が加わらなかった。この経路で外側参照を持つ二穴に到達するソースは得られず、永続する試験の追加は見送った。外側参照付きの交換入力を手で書いた対照は [R50-L.Bfix の実行記録](../r50-l.bfix/results.md#実行ファイルによる局所照合)にある。

### test-audit の作成時の関門

| 試験に加えた例 | 観察する契約 | 捕まえる退行 | 既存試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `reorderedHoles` | 穴の束縛と篩はソース順、核で渡す実引数は宣言順である。 | 宣言順で穴の番号を振る、篩の二つの参照を逆にする、核の実引数をソース順で渡す。 | `twoHoles` は依存する穴を宣言順に書く。`ordered` は固定式を並べ替えるが、穴は一つでその型に依存がない。 | 不要。実ソースの型検査、脱糖と既存の `Export::push` を使う。 |
| `dependentArgument` | 明示ラムダの引数型を先行する引数の下で読み、結果型を全引数の下で読む。核の署名は両方の依存を持つ。 | 第二引数型を外側の文脈で書く、結果型の移動量を誤る、引数型の依存を省く。 | `explicit` は結果だけが依存する。`outerLambda` の引数型は外側の値を参照する。 | 不要。同じ既存の入口を使う。 |

### Rust の局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。統合テストの書き出し先には `BENITOITE_DESUGAR_DIFF_DIR=target/r50-bfix-replay` を指定した。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 01s``。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.05s``。 |
| `cargo fmt --all -- --check` | 終了 0、出力なし。 |
| `cargo test -p benitoite --test desugar_export` | 終了 0。 `76 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out`。`named::export_dependent_lambda_annotations`、`export_dependent_function_type`、`export_corpus_sample_with_refined_stdlib` が成功した。 |
| `cargo test -p benitoite --test named_arguments` | 終了 0。 `22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`。 |
| `cargo test -p benitoite --test refinement_domains` | 終了 0。 `79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`。 |
| `cargo test -p benitoite --lib` | 終了 101。 `2122 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.64s`。6 件は `runtime::io::http::tests` のソケット操作に対する `Operation not permitted` で、sandbox の既知の失敗である。 |

失敗した 6 件は `continue_waits_for_writable_before_reading_body_and_sends_once`、`rejected_connection_closes_only_after_discard_limit`、`rejected_connection_closes_when_peer_shuts_down_write`、`rejected_connection_deadline_survives_registration_retry`、`resume_finishes_pending_response_without_replacement_bytes`、`stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` である。

### Rust 本体の差分

```sh
git diff 152e29f23a0959ad866de907e2d4e8dcbdc22274 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行。終了状態は `git diff=0 grep=1` である。`git diff --check` は終了 0、出力なし。

## 計画との差と申し送り

外側を参照する構成子の二穴は、調べた処理系の出力で確認できなかった。結合の際にその形が出る場合は、R50-L.Bfix の手書き例と同じく表層の後の穴に先行束縛の数を加えた番号が現れるかを確認する。局所の一時入力に施した版の設定は、書き手の切替を担当する R50.08c に引き継ぐ。潜在効果の内部診断は docs/todo の TODO-360 で扱う。

作業末の work、sandbox の外でしか通らない試験、別機の実行、全比較は未実施であり、取りまとめの担当である。
