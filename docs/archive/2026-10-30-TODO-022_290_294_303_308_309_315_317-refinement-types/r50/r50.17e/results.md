# R50.17e の結果

2026-11-24。基準 `B_WORK` は `52feaf07b31a45d998a8558150cfb91c5ed0e0a7`、ブランチは `m014/r50.17e` である。

## 完了条件の結果

R50-L.13 取り込み後のビルドで `python3 -B <r50>/r50.17/check_handoffs.py golden-prefix <scratch>/golden-final/export-sample <scratch>/handoffs f04_list_spread f02_bindings` を実行し、終了 0 を得た。元の golden 二入力はどちらも未変換入口とバッチで受理された。バッチの合計は `matched=4`、`mismatched=0`、`preparationFailure=0`、`outOfScope=0`、`tailMatchNormalized=0` であった。

| 完了条件 | 交換文書と Lean の出力 |
|---|---|
| (1) `f04_list_spread` の末尾 `match` | `insertByCount (fn:43)` の `matchE.ret` は宣言の `List[Pair[String, Integer]]`。未変換入口は `result={"ok":true}`。バッチの同定義は `check.status=accepted`、`category=matched`、`tailMatchPaths=[]`。`expectedTailMatch=[1,0]`、`tailMatchAgrees=true`、`replacements=0`。 |
| (2) `f02_bindings` の束縛型 | `increment (fn:43)` の `bind.ty` は篩付き `Integer`。等式の左は自己値の番号0、右は束縛前の `x` の番号1に1を足す項である。未変換入口は `result={"ok":true}`。バッチの同定義は `check.status=accepted`、`category=matched`。`reused=1`、`additionalQueries=0`、`rejectedCertificates=0`。 |

`python3 -B <unit>/check_annotations.py formal/.lake/build/bin/surfaceCheck <annotations>` は終了 0。`<annotations>` は最終差分の `export_annotation_rejection_sources` の出力先である。台本は `tail-match-result` と `shadow-binding` の原本をそれぞれ終了 0 で受理することを確かめた。前者の `matchE.ret` を空の篩へ、後者の `bind.ty` の加数を1から2へ変えた対照は、いずれも終了 1、位置 `[0,0,1]`、`type or certificate check failed` で拒否した。

同じ出力を `python3 -B formal/tests/test_result_annotations.py formal/.lake/build/bin/surfaceCheck <annotations>` に渡した結果も終了 0 であった。既存の6入力 `match-result`、`result-constructor`、`pair-constructor`、`generator-record`、`set-binding`、`map-binding` は、いずれも原本を受理し、対照を拒否した。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 表層の末尾で全ての腕が必ず抜ける `match` に、宣言した関数の結果型を `matchE.ret` として書き、その型で補正の見込みを数える。算術由来の束縛には型検査が記録した型を使い、`shadow` の右辺と同じ文脈で篩の変数を番号に写す。区間解析の独立交換では従来の型の選び方を使う。 |
| `crates/benitoite/tests/desugar_export/match-result-annotations.bnt`、`crates/benitoite/tests/desugar_export/result_annotations.rs` | 篩のない結果型を宣言し、`if` と `block` から抜ける腕を持つ固定例を追加した。`f02_bindings` の束縛型の独立期待と、Lean へ渡す注釈の正負対照の元となる二入力を追加した。 |
| [`check_annotations.py`](check_annotations.py)、本記録 | 交換の原本と注釈一箇所を変えた正負対照を Lean の未変換入口に渡す台本と実行結果を保存する。 |

既存の試験側3ファイルで163行を追加し21行を削除した。新しい固定例の台本は43行である。

## test-audit の作成時の関門

| 試験 | 守る契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 試験用の差し込み口 |
|---|---|---|---|---|
| `exported_match_result_annotations_follow_return_positions` の `unrefinedTailMatch` | 全腕が抜ける末尾の `matchE.ret` は宣言した `String` になり、末尾の照合1件・補正0件と数える。 | 篩のない宣言を記録せず `Unit` を書く。`if`・`block` の中の `return` を数えない。注釈を補っても古い型で補正を数える。 | 既存の末尾対照は篩付きの結果を宣言しており、篩付きの宣言だけを使う書き手でも通る。今回の補正の見込みも照合しない。 | 不要。既存の書き出しで確かめる。 |
| `exported_shadow_binding_type_keeps_inferred_relation` | `f02_bindings` の `bind.ty` が自己値 0 と束縛前の `x` 1 の等式 `self = x + 1` を持つ。 | 基の型だけを書く。新しい `x` を積んでから番号を付ける。 | 従来の未注釈束縛の固定例はリテラルを使う。演算の精度を要する `shadow` の交換欄は照合しない。 | 不要。元の golden と既存の書き出しを使う。 |
| `check_annotations.py` の `tail-match-result` と `shadow-binding` | Lean の未変換入口は原本を受理し、`matchE.ret` と `bind.ty` がそれぞれ値に合わない対照を型検査で拒否する。 | 腕の結果型や束縛の右辺の照合を省くと、対照が受理される。 | 従来の負例は `return` の値にある `match` または集合・辞書の明示束縛などであり、全腕が抜ける末尾と算術を推論した `shadow` の対照を持たない。 | 不要。既存の書き出しと検査実行ファイルに交換文書を渡す。 |

基準の書き手に追加した Rust の対照を渡すと、`unrefinedTailMatch` は期待 `String` に対して `Unit`、`shadow` は期待した等式付き `Integer` に対して基の `Integer` を出し、`2 failed; 1 ignored` となった。修正後は書き出し用の ignored 試験を含め `3 passed; 0 failed; 0 ignored` となった。

## Rust の局所検査

Cargo は `CARGO_TARGET_DIR=<共有のビルド領域>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。`<scratch>` は `<repo>/target/` 以下の検査用ディレクトリである。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export result_annotations`（修正前） | 終了 101、`0 passed; 2 failed; 1 ignored; 94 filtered out`。 |
| `CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test -p benitoite --test desugar_export result_annotations -- --include-ignored` | 最終差分で終了 0、`3 passed; 0 failed; 0 ignored; 94 filtered out`。 |
| `cargo build -p benitoite --all-targets` | 最終差分で終了 0、`Finished dev profile … in 1m 08s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回は終了 101、`wildcard match will also match any future added variants`。式の構成子を列挙して再実行した。最終差分で終了 0、`Finished dev profile … in 44.34s`。 |
| `cargo fmt --all -- --check` | 最終差分で終了 0、差分の出力なし。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0、`Finished dev profile … in 32.93s`。 |
| `CARGO_BUILD_BUILD_DIR=<scratch>/cargo-lib-build cargo test -p benitoite --lib` | 最終差分で終了 101、`2134 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out; finished in 119.56s`。失敗6件は sandbox の既知の失敗である。 |

`cargo test -p benitoite --lib` の初回は `2117 passed; 23 failed; 34 ignored` だった。`strings` による確認で、共有キャッシュの試験バイナリには別の作業木の `CARGO_MANIFEST_DIR` が埋め込まれていた。HTTP の6件に加え、組み込み5件、CLI 7件、参照インタプリタ5件が、その作業木で試験用ディレクトリを作る際に `Operation not permitted (os error 1)` で失敗した。再実行では `CARGO_BUILD_BUILD_DIR=<scratch>/cargo-lib-build` を指定し、中間成果物をこの作業木で作り直した。

最終差分で失敗したのは `runtime::io::http::tests` の以下の6件であり、いずれも `Operation not permitted`（OS エラー1）だった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## Lean のビルドと予備比較

`LAKE_LOCK_DIR=<共有のロック領域> lake-locked.sh codex-r50 build surfaceCheck surfaceCheckAll` は `lakefile.toml` の `-M 12288` を使う。初回の新規ビルドは `StandardOrdinaryCoreProgram (279s)` の後、約17分半で停止した。再実行の前に、取り込み元の作業木で `lean-toolchain`、`lakefile.toml`、`lake-manifest.json` の一致を確かめ、Lean ソースがバイト単位で一致するモジュールに限って、欠けていた中間成果物を 5,983 ファイル、4,457,070,170 バイト補った。再実行は `CanonicalNames` と `SurfaceCheck.Batch` をビルドし、`Build completed successfully (2343 jobs).`、`wait=76s run=874s rc=0` を出した。

予備比較は、修正途中の書き出しを取り込み前の Lean の二入口に渡した。`f04_list_spread` の未変換入口は受理した。バッチの定義判定も `matched=2` だったが、Rust の集計欄は補正1件を見込み、実際の `replacements=0` と食い違った。バッチ全体は `tailMatchAgrees=false` で終了した。このため、書き出しの対象となる末尾 `match` の集計も、書き出した型と宣言の結果型の比較から求めるようにした。

最終差分では `CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test -p benitoite --test desugar_export --no-run --message-format=json` が終了 0、続く `python3 -B <r50>/r50.17/measure_export.py sample <build-json> <scratch>/golden-final` は `goldenSeconds=31.9` を記録した。台本は生成入力側の `random-100.bnt` を検出した時点で書き出しを停止した（`code=-15`、終了 143）。`check_handoffs.py` は三文書のそれぞれで golden 832 件と `random-0.bnt` の境界を確認する。

## 採取資料

生の書き出しと報告は検査用ディレクトリから削除した。再現に使う入力は既存の golden と固定例にある。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 二入力の比較の `report.json` | 12,616 | `e6a0d027fde9e55d856e668f24530096e7c21f84024417ce3e6ecc299bb85938` |
| `f02_bindings` のバッチ報告 | 49,013 | `542e190e2cd4bcde4c327c10a293e35da7ab2ac10106e3a087fb11d0ce95eb58` |
| `f04_list_spread` のバッチ報告 | 20,189 | `7059a8002339a5f0b2d426cc36e59b85f78d1d2d2a2d99d3497194f6105413e2` |
| 固定例の corpus | 39,096 | `332211f7ce8a5b9d161251d2a984028d0d11ec29f0811377eae58356de69aaba` |
| 固定例の builtins | 11,909 | `f6d092ed8edce73a45090a663a3cbfefc21cb94b679ee7fbf32ce6a54c0fa50a` |
| 固定例の stdlib | 173,070 | `30d9ef8ac7fa208d6a2b71911d3b2e0103e2f12375125bc71ceb834c615ce268` |
| 最終差分の lib 試験ログ | 199,318 | `f9633a18586ba1405b097dfb019e9833b16093d5ca3bb7b2a323d14cd3779eb2` |
| Lean 二入口のビルドログ | 228,553 | `db4f00519a79c68437659a2e59bf2be932785f5d436121bd76f292105261f386` |

## Rust 本番コードの差分

次のコマンドの `grep` は終了 1、出力なしである。

```sh
git diff 52feaf07b31a45d998a8558150cfb91c5ed0e0a7 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

バッチの補正件数の集計も、予備比較で見つけた不一致に合わせて修正した。変更の対象は既存の欄の値である。取りまとめの検査に渡す新しい負例の台本は [`check_annotations.py`](check_annotations.py) である。

| 残り | 実施状況 | 見込み |
|---|---|---|
| 取りまとめの作業末 `work`。`desugar_export` と `coverage_export` の統合テストを含む | 未実施 | 不明 |
| sandbox の外で行う試験、別機での実行、全比較、群のレビューと受け入れ | 未実施 | 不明 |

## 作業末の work（取りまとめ）

基準は `52feaf07b31a45d998a8558150cfb91c5ed0e0a7`（R50.17a と R50-L.13 を合わせ、この単位の行を足した版）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。本番のソース（`crates/benitoite/src`）の差分は 0 である。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 52feaf07b31a45d998a8558150cfb91c5ed0e0a7 --test desugar_export --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 171 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored`（sandbox で失敗した HTTP の 6 件も通った） |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 94 passed（3 ignored）。失敗 0 |
| 記録 | 生のログ 209,981 バイト、SHA-256 `bf88163cfccd4122d491b731de0c4b347a1a3ef5f03e0300013facfd596db92a` |

RV-R50-L.13 の中-2 の条件（合成の対照でなく元の書き出しで、未変換とバッチの両入口が受理になること。`f04_list_spread` でバッチの末尾の補正が 0 件になること）は、上の結果で満たした。`f02_bindings` を Lean の側でなく書き出しで直した理由は、01-12 の束縛型の補完（`LetBindingSource.completeLetType`）が値でない右辺（`x + 1`）を対象にしないためである（R50-L.13 の結果）。
