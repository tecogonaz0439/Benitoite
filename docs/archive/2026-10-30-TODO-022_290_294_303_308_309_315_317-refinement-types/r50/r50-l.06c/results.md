# R50-L.06c の結果

基準 B_WORK は `531fb0ed88a8f17d3ebb67eebfc97c7c77ab2cd7`、ブランチは `m014/r50-l.06c` である。既定の Rust 構成を使った。

| 変更ファイル | 内容 |
|---|---|
| [declarations.rs](../../../../../crates/benitoite/tests/declarations.rs) | 宣言収集の構文木から標準宣言の鍵と順序を採取し、通常の型検査の表と照合する。宣言収集と通常の型検査が返す型付きの行も比較する |
| [builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs) | 標準ソースの属性・効果の宣言、型検査済みの署名、実行器の登録を突き合わせる。組込みだけにある項目は演算子等の表と実行器の登録から照合する |
| 本記録 | 全件の採取値、改変の検出、局所検査を記録する |

## 完了条件

| 項目 | 結果 |
|---|---|
| 構文木と型検査結果の双方向照合 | 64 モジュールの全標準宣言を走査した。署名 1,048 件、data・record 67 件、型の別名 1 件、型クラス 13 件、実装 84 件、効果 14 件（専用の `Failure.Fail` を含む）。定数と明示の証明手数指定は構文木と型検査結果の双方で 0 件であった。構成子・欄・クラスのメソッドと親の順序、実装のメソッドと親辞書、生成取得の型、定義の可視性を照合した |
| 型検査済み metadata（C7、O005・O033 の標準 data） | 全 67 件で推論済み変性を取得し、宣言収集と通常の型検査の出力を照合した。R50.08 の採取値とも、型引数あり 11 件の全変性、`extensible` 5 件、`Option` と `RoundingMode` の構成子順、`Http.Response` の欄順が一致した。[R50.08 の採取値](../r50.08/results.md#採取値) |
| 組込み登録との双方向照合 | 登録 542 件。宣言関数 348 登録・349 宣言、効果の操作 66 件、演算子・補間等の内部項目 128 件であった。`List.getFront` は `List` と `Range` の非公開宣言が同じ登録と署名を共有する。組込み型 35 件と追加の型名 4 件、組込み効果の登録 15 件も照合した |
| 操作と発行（C19 の静的な所属） | 宣言から操作の順序と所有者を得て、66 件すべての登録、引数個数、潜在効果と範囲を照合した。`Environment` の発行は `pathBases` 1 件で、通常関数として登録される。`State` と `IO.All` はソースの効果宣言を持たない。`File.closeReader` などの実行登録と潜在効果を比較し、`Http.requestOf` では実行器の `State` と空の潜在効果をそれぞれ確かめた |
| 欠落・余分な行・改変の検出 | 型検査済みの表と実行登録のいずれか一か所を一時的に変えた 5 件が、全件照合でそれぞれ失敗した。検出した箇所を下表に示す |

比較する値は標準ソースの構文木、宣言収集、通常の型検査、組込み登録から取得する。二つの Rust 入口は同じ宣言の型付けを使う。構文木と実行登録から照合できる欄は、その値も確かめる。今回の照合に corpus や sidecar の出力は必要ない。

### 負例

対象の試験を `cargo test --offline --locked -p benitoite --test <統合ターゲット> <試験の完全名> -- --exact --nocapture` で個別に実行した。型検査と名前解決を終えた実データへ下表の変更を一つ加え、実行後に元へ戻した。

| 統合ターゲット | 一時的な変更 | 終了と出力 | 外側の時間 |
|---|---|---|---:|
| `declarations` | `Option` の推論済み変性を表から外す | 終了 101、`inferred variance`、1 件失敗 | 3.56 秒 |
| `declarations` | `Unit` に余分な署名行を加える | 終了 101、`schemes: (missing, extra)`、`left: ([], [BindingId(1)])`、1 件失敗 | 3.34 秒 |
| `declarations` | `Option` の構成子順を逆にする | 終了 101、`left: (BindingId(208), 1, "None")`、`right: (BindingId(207), 0, "Some")`、1 件失敗 | 3.55 秒 |
| `declarations` | `Option` の変性を不変にする | 終了 101、`variance BindingId(206)`、`left: [Invariant]`、`right: [Covariant]`、1 件失敗 | 3.67 秒 |
| `desugar_export` | `IO.File.closeReader` の実行登録を `Pure` にする | 終了 101、`IO.File.closeReader: runtime capability`、`left: Pure`、`right: State`、1 件失敗 | 4.20 秒 |

## 局所検査

Rust のコマンドは `<repo>` で実行した。`R50_AUDIT` は一時ディレクトリ、`R50_RLIB` は既定のテストビルドが作った `target/debug/deps/libbenitoite-b21e50c2c25f16f2.rlib` を指す。Lean は `<repo>/formal` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` に依頼で指定されたロックディレクトリと `lake-locked.sh` を使った。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `cargo test --offline --locked -p benitoite --test declarations --test desugar_export complete_standard -- --nocapture` | 終了 0。各ターゲットで 1 件成功。上表の全標準宣言と登録の件数を出力した |
| `cargo test --offline --locked -p benitoite --test desugar_export complete_standard_registry_agrees_with_checked_declarations -- --nocapture` | 終了 0、`1 passed; 0 failed`。型名の登録を双方向に比較する確認を加えた後の出力は `standard registry: 542 entries, 349 function declarations, 66 operations, 128 internal entries, 35 builtin types, 4 additional type names, 15 builtin effect entries` であった |
| `/usr/bin/time -p cargo test --offline --locked -p benitoite --test declarations --test desugar_export -- --include-ignored --skip export_desugar_corpus --nocapture` | 終了 0、外側 41.58 秒。最終差分で `declarations` は `38 passed; 0 failed; 0 ignored`、`desugar_export` は `82 passed; 0 failed; 0 ignored; 1 filtered out`。標準本体の書き出しは `381 functions (including accessors), 349 builtin declarations, 84 implementations`、内訳は `{"accessor": 108, "inScope": 442, "outside": 2}` |
| `cargo test --offline --locked -p benitoite --test declarations --test desugar_export -- --include-ignored --nocapture` | 全比較用の `export_desugar_corpus` を含めた試行。割り込みで終了 130。 `declarations` は 38 件成功。corpus の書き出しは生成入力 119 件に到達したところで打ち切った。終了時間の見積もりは下記 |
| `cargo test --offline --locked -p benitoite --lib exchange_tests` | 終了 0、`11 passed; 0 failed; 1 ignored; 2155 filtered out`。クレート内から同じ組込み登録の照合も通った |
| `rustc --edition 2024 -L dependency=target/debug/deps --extern "benitoite=$R50_RLIB" "$R50_AUDIT/Registry.rs" -o "$R50_AUDIT/registry"` と `"$R50_AUDIT/registry" > "$R50_AUDIT/rust.tsv"` | 終了 0。R50.08 の `Registry.rs` を現行版で実行した。`issuer Environment Benitoite.IO.Process.pathBases`、`members methods=87 supers=14 consts=0 classes=13 aliases=1`、`counts modules=64 registry=542 ast=[192, 81, 349, 84] core=[273, 108, 0] impls=84 skipped=0`。TSV は 34,130 バイト、SHA-256 は `26ecdbd9af213e132f792784b0d97b79fbe0d267a53899b35e9bc99babc9579d`。Python で既録の値と突き合わせ、`R50.08 data: 67 rows, 11 parameterized, 5 extensible` を得た。[採取の台本](../r50.08/results.md#局所採取の再現) |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 終了 0、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=886s rc=0` |
| `rg -n "declaration uses .sorry.\|sorryAx" <既定ビルドのログ>` | 終了 1、該当 0 行 |
| `cargo clippy --offline --locked -p benitoite --test declarations --test desugar_export -- -D warnings` | 終了 101。基準版の `desugar_export/exchange.rs:4433` と `4516` に `wildcard match will also match any future added variants` が 2 件出た。両行は編集範囲外である |
| `cargo clippy --offline --locked -p benitoite --test declarations -- -D warnings` | 終了 0、dev プロファイルの終了行は `0.14s` |
| `rustfmt --edition 2024 --config skip_children=true --check crates/benitoite/tests/declarations.rs crates/benitoite/tests/desugar_export/builtins.rs` | 終了 0、出力なし |
| `git diff --check 531fb0ed88a8f17d3ebb67eebfc97c7c77ab2cd7` | 終了 0、出力なし |

Lean の定義を追加・変更した件数は 0 であり、追加定義の `#print axioms` は該当なしである。最大常駐量は採取対象外である。

全比較用の書き出しは、生成入力 0 から 70 までの生成物の作成に 106 秒を要した。この速度では 1,000 件の生成入力の処理だけで約 25 分かかる。コマンドの上限は 20 分であるため、開始から約 6 分で打ち切った。別セッションからの PID 指定の停止は sandbox で `operation not permitted` となり、起動したセッションへの割り込みで終了した。

## 試験の作成時の関門

| 試験 | 守る契約 | 検出する退行 | 既存の試験で届かない理由 | 本番への差し込み口 |
|---|---|---|---|---|
| `standard_declarations::complete_standard_declarations_agree_with_type_checking` | 全標準ソースの宣言と型検査結果に双方向の対応があり、構成子・欄・クラスの宣言順と変性を保つ | 未使用の宣言や変性が欠ける、AST にない署名が混入する、構成子順や変性が変わる | 既存の宣言の試験は選んだ型・関数と公開境界を対象とする。標準本体の採取は本体・アクセサー・実装の所在を確認する | 不要。公開の宣言収集・通常の型検査を同じ入力で実行する |
| `exchange::builtin_export::standard_registry::complete_standard_registry_agrees_with_checked_declarations` | 全標準の組込み宣言・型・効果が実行登録と対応し、型検査済みの署名・操作の所属と整合する | 未使用の組込みが抜ける、重複した宣言や余分な登録が混入する、発行を操作に載せる、実行区分を変える | 名前解決の既存試験は構文木と解決済みの登録を照合する。入力ごとの交換試験では使用した組込みと効果の行を扱う | 不要。公開の型検査結果と登録表を読む |

## 差分と申し送り

指定のコマンドは終了 1、該当 0 行であった。

```sh
git diff 531fb0ed88a8f17d3ebb67eebfc97c7c77ab2cd7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

本単位の編集は Rust の二つの試験ファイルと本記録である。L.06f には 67 件の推論済み変性と構成子の宣言順を渡す。表の結合側でも同じ値を使い、`dataInfoOld` と `T.cons_eq` を確認する。標準本体の鍵と本体の実現は L.06d/g と後続の各束、資源の実行区分の接続は L.06e、新版の読者・書き手と実接続は L.06h/m と R50.08c の割り当てである。作業末の work、sandbox 外の試験、別機の実行、Rust と Lean の全比較、独立レビューは未実施である。

## 続き

基準は `dae1fb097b8d467d9831e27064e9e95c2d5d6d58` である。R50-L.06d（`97a95e56b`）で加わった [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) の二つの `match` で、取りうる構成子を明示した。定数は既存のコアの定数表から採取し、型・効果の宣言は本体の採取対象外とした。外部型宣言と構文解析のエラーノードでは、モジュール名と失敗理由を示して停止する。関数・実装・定数の依存先には既存の所在検査を適用する。

Cargo は `CARGO_NET_OFFLINE=true` で実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、dev プロファイルの終了行は `16.16s` |
| `cargo test -p benitoite --test desugar_export` | 終了 0、`81 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 25.45s` |
| `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` | 終了 0、`1 passed; 0 failed`。関数 381 件、組込み宣言 349 件、実装 84 件を採取した。直前の局所統合試験で採取した JSON 3 ファイルと Python でバイト列を比較し、全ファイルが一致した |
| `cargo fmt --all -- --check` | 終了 0、出力なし |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 終了 0、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=0s rc=0`。ログの `sorry` 警告と `sorryAx` は 0 行 |
| `git diff --check` | 終了 0、出力なし |

試験の追加と Lean 定義の変更は 0 件である。指定の Rust 本体の追加行の検査は終了 1、該当 0 行であった。全比較用の `export_desugar_corpus`、作業末の work、sandbox 外の試験と別機の実行は未実施である。
