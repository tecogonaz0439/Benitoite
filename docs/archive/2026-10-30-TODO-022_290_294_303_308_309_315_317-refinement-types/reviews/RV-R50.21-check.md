# RV-R50.21 の処置の確認

対象は、作業木 `<repo>-r50u`（ブランチ `m014/r50-f-int`）の `git diff 1653b0095 HEAD`（HEAD は `bf40e8e67`）と、改造の `r50/r50.21/results.md` の「レビューの処置」以降である。読むだけで確かめ、`cargo`・`lake`・台本は走らせていない。作業木のファイルは変えていない。中-6（Linux とツールチェーンの無い macOS での配布の検査）は、取りまとめの指示どおり判定から外した。

## 判定

**可。**

中-1〜中-5 は処置を終えている。軽 7 件も、処置したか R50.20 へ引き渡した。残りの軽 2 件と情報 1 件は、受け入れを妨げない。

## 所見ごとの確認

| 所見 | 確認 | 結果 |
|---|---|---|
| 中-1 `OnceLock` | `catalog_identity::manifest` は、呼ぶたびに `CATALOG` を解析して `Value` を返す。`OnceLock` の import と static は消えた。`catalog::export` は一度だけ解析し、`catalog_names`・`standard_data_names`・`opaque_applications` に借用で渡す（`opaque_applications` には `opaque` の列を渡す）。`git grep` では、共用のファイルと `cli/formal_check*` に `OnceLock`・`thread_local`・`LazyLock` は残っていない。`manifest()` の呼び出し元は `catalog::export`・`identity`・`formal_check::outside_names`・`coverage_export` の 4 か所だけで、ループの中で呼ぶ箇所はない。所要は、カタログ（1,879,545 バイト）を書き出しごとに一度解析する分だけ増える。再照合では全 corpus が基準 376.47 秒、変更後 364.21 秒で、増加は見えない（初回の 26% 増は、記録のとおり局所の検査と重なった回である）。再解析だけの時間は測っていないが、受け入れには足りる | 処置済み |
| 中-2 文言 | `formal_check::text` と `cycle::text` に、使用法・報告の理由・型板（`{round}`・`{seconds}`）を定数として移した。Lean の理由と照合する文字列は `LEAN_*` の定数にまとめ、Lean の側の出どころ（`SurfaceCheck/Main.lean`・`ProofRecheck.lean`・`ProofQueries.lean`）を注記した。関数の中に残る英文は `"static check did not produce material or a diagnostic"` だけで、終了状態 3 の処理系の不具合の説明なので、規約の例外に当たる。ヘルプは置換をやめ、既定の `USAGE` の後に一節を足す形になった（前回の情報の項目も解消） | 処置済み |
| 中-3 書き出しの一致 | 初回の全件の採取で `catalog-capture.json` に `{"Ok": ...}` が入る退行（`capture` が `alias_declaration`・`declared_bindings` の `Result` を `json!` に直接渡した）が見つかり、修正された。修正は `expect` で取り出して `Vec<Value>` にする形で、`#[cfg(test)]` の `capture` の中に限られる。退行の試験として `exchange::export_standard_bodies` に、書き出したファイルを読み直して `bindings`・`aliases` が空でない配列であること、各別名が `body` を持つことの検査を足した。修正前の失敗（終了 101）も記録されている。同種の取り違えは、`json!`・`serde_json::to_*`・`Serialize` の呼び出しの列挙と、MIR 上で直列化に渡す型引数の照合で調べている。`desugar_export` の 2,414 呼び出しで `Result` を含む引数が 2 件から 0 件になり、`coverage_export` の 195 件と機能付きライブラリの `formal_check` の 70 件には無い。`json!` の埋め込みは `to_value` に展開されるので、この方法で漏れなく捕まる。`Option` の 40 件は、不在を `null` で表す欄として照合済みである。再照合では、全 corpus の 1,009 ファイル、短い名前付き試験の 4 ファイル（出力先を分けて採取）、標準本体とカタログの 7 ファイルの計 1,020 ファイルがバイト一致し、一覧の SHA-256 も両版で同じである。初回の採取で一致した残りの資料（coverage・資源・At など）は、初回と再照合の間の変更が `#[cfg(test)]` の `capture` と試験だけであることを差分で確かめたので、初回の結果をそのまま使える | 処置済み |
| 中-4 Linux の判定 | 許す根に `/usr/lib64`・`/lib64` を加えた。`readelf -l` の `Requesting program interpreter` がちょうど一つあり、その解決先がシステムの領域にあることを検査する。`ldd` の `=>` の行に加えて、絶対パスだけの行（ローダ）も検査する。`is_relative_to` は成分で比べるので、`/usr/lib64-copy` は正しく拒否される。自己試験 `test_check_distribution.py` は、`/lib64`→`/usr/lib64` の受理と、外のインタプリタ・外の依存・インタプリタの重複の拒否を、固定の出力で確かめている。Debian 13 の x86-64 の配置（`/lib64/ld-linux-x86-64.so.2` と `/lib/x86_64-linux-gnu/`、いずれも `/usr/lib` の下へ解決）も、この判定で通るはずである（机上） | 処置済み |
| 中-5 `sha256sum` | 記録に、配布の実行時依存の表として「PATH 上の `sha256sum`」を、用途と macOS での解決先とともに加えた。Linux は未実施と明記している。CLI は、Lean の stderr が `process 'sha256sum' exited with code ` で始まるか、`invalid SHA-256 digest` であるとき、`environmentFailure`（終了 1）とする。台本の対照（PATH を空のディレクトリにする）で、`environmentFailure`、照会 0 件、受理ではないことを確かめた。`StandardSource.lean` の使用をビルド時の依存とした判断は、記録の説明と合う | 処置済み（軽-A を参照） |
| 軽-1 | Rust の側の範囲外は `lean.status=notRun`、`detail.source=rust`、`detail.scope=outside` になった。Lean の読者が断ったときだけ `outside` になる。`cli_process` で、子を起動しないことも検査している | 処置済み |
| 軽-2 | Rust の書き出しの失敗は `notRun`・`detail.source=rustExport`・終了 3、一時領域の作成・保存・削除の失敗は `hostFailure`、Lean の初回の準備失敗は `preparationFailed` に分けた。試験も加えた | 処置済み |
| 軽-3 | `NoMainFile` は `usage_error` で標準エラー出力に書いてから JSON を出す。試験で、通常の `check` と標準エラー出力のバイトが一致することを確かめている。内部の失敗は `write_internal`（`pub(crate)` にした）に、段かメインのスレッドかを渡して報告する | 処置済み |
| 軽-4 | `cli_process/formal_check.rs`（Unix かつ機能付き）を加えた。ヘルプの 1 行、入口の診断、範囲外で子を起動しないこと、`hostFailure`、報告なしの終了 0 を `toolFailure` とすること、読者の失敗を検査する | 処置済み（軽-A を参照） |
| 軽-5 | 中-2 の `LEAN_*` の定数と出どころの注記で処置した | 処置済み |
| 軽-6 | 台本に `connection-proof.bnt` と `main` の組を加え、照会 6・応答 6・`stage=rechecked`・`ok:true`・終了 0 を求める | 処置済み |
| 軽-7 | 60 秒の上限のまま、遅い配布先と大きい入力を R50.20 へ引き渡す | 引き渡し |

## 残りの軽と情報

### 軽-A `environmentFailure` の判定は macOS の文言でしか確かめていない

- 箇所: `cycle.rs` の `run`（`LEAN_SHA256SUM_FAILED` との照合）、`cli_process/formal_check.rs`。
- 問題: 分類は、Lean の `IO.Process.run` が macOS で返した `process 'sha256sum' exited with code 255` の文言に依る。Linux でコマンドが無いときに同じ文言になるかは、確かめていない。文言が違えば、初回の起動では `preparationFailed`、二巡目以降では `toolFailure` に落ちる。どちらも受理にはならないので安全だが、分類の名が誤る。また、自動の試験（`cli_process`）には、この分類の例が無い。
- 修正案: Debian 13 での配布の検査（中-6）の `missing-sha256sum` の例で、分類を確かめる。`cli_process` に、偽の子が stderr にこの文言を出して終了 2 になる例を一つ加える。

### 軽-B 退行の試験は ignored の試験の中にある

- 箇所: `exchange.rs` の `export_standard_bodies`（`#[ignore = "formal: scripts/check-formal.sh が走らせる"]`）。
- 問題: `catalog-capture.json` の形の検査は、`check.sh` の work では走らず、`check-formal.sh` だけが走らせる。退行を捕まえる時点が遅れるが、F-CONN で走るので受け入れは妨げない。
- 修正案: 現状のままでよい。work でも捕まえたいなら、`capture` の出力の組み立てを分け、ignored でない小さな試験で形を確かめる。

### 情報

- 記録の work（基準 `1653b0095`、`--test desugar_export --test coverage_export --test cli_process`、終了 0、194 秒）は、既定の構成だけで走っている。機能付きの `cli_process`（47 件）と Clippy は、局所の検査として終了 0 で記録されている。
