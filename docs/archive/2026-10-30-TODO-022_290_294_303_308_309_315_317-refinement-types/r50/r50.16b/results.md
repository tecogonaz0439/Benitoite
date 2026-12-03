# R50.16b の結果

基準 B_WORK は `cbbd5b254ecd757a7770352f527ddbccfcf6be2a`、作業ブランチは `m014/r50.16b` である。群 D の受け入れ `8cfa96f4326542dfc0a6030a11f73c2702348afb` と R50.16 の入力表を引き継いだ。ビルド前のディスクの空きは 68 GiB であった。 [群 C・D の結果](../results.md) [R50.16 の結果](../r50.16/results.md)

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [refinement-cases.json](../../../../../crates/benitoite/tests/desugar_export/refinement-cases.json) | O131〜O137 の必須 14 キー、Rust の元ソースと診断、Lean の負例用の手書き本体を追加した。負例の宣言を含む受理入力 8 件と追加の元ソースの負例 6 件も置いた。 |
| [compare.py](compare.py) | R50.16 の比較用の補助処理を使い、固定表の照合、追加対照、C2/C3 の一巡、誤鍵、区間と VM の比較を再現する。 |
| 本記録 | 局所の結果、P1 候補、再現手順を記録した。 |

## F-CONN の必須 14 キーの局所照合

`group=refinements`、`kind=program`、`name=null` の各キーを、既存の `refinement_domains.rs` の行名と元ソースに対応づけた。正例は Rust の書き出しを使った。負例は Rust で元ソースを検査し、Lean では必要な宣言を持つ受理入力の本体を手書きの本体に差し替えた。Lean はすべての負例を型検査で拒否した。終了 1、理由は `type or certificate check failed` であった。

| 義務 | 入力キーの共通部分 | `-accept` の照会と結果 | `-reject` の診断、一次位置（UTF-8 バイト）、Lean の拒否位置 |
|---|---|---|---|
| O131 | `list-length` | 0 件、受理、消去後のコア 3 定義一致 | E0474、[160, 162)、`[0,1,1]` |
| O132 | `bytes-length` | 0 件、受理、3 定義一致 | E0474、[146, 148)、`[0,1,1]` |
| O133 | `map-size-and-variance` | 0 件、受理、2 定義一致 | E0401、[149, 150)、`[0,1,1]` |
| O134 | `set-size-and-invariance` | 0 件、受理、3 定義一致 | E0401、[69, 70)、`[0,0,1]` |
| O135 | `record-fields-and-whole-condition` | 6 件、証明書 1 件を使用して受理、2 定義一致 | E0474、[117, 118)、`[0,0,1]` |
| O136 | `dependent-endpoints-and-linear-relations` | 0 件、受理、3 定義一致 | E0474、[136, 137)、`[0,1,1]` |
| O137 | `arithmetic-contracts` | 11 件、証明書 1 件を使用して受理、3 定義一致 | E0474、[68, 73)、`[0,0,1]` |

`compare.py compare` は `surfaceCheck required: {'matched': 7, 'expectedRejection': 7}` を出した。必須キーの欠落・重複・不一致は各 0 件であった。正例の `desugarDiff` は計 19 定義が一致した。

## 付随条件

| 義務 | コマンドと出力 |
|---|---|
| O131 | `compare.py compare` で `list-map-length`、`list-reverse-length`、`list-append-length` は長さの等号を受理し、`list-filter-upper-bound` と `list-filter-effect` は上限を受理した。5 件とも `queries=0`。純粋な述語の効果行は空、`Audit` を使う述語の潜在効果と呼び出しの効果実引数には同じ `effect:43` があった。等号を要求した `list-filter-wrong-equality` は Rust で E0474 [138, 163)、Lean で終了 1、位置 `[0,0,1]`。リテラルの長さは下記の P1 候補。 |
| O132 | `compare.py compare` の `bytes-length-nonnegative` は長さの非負性に照会 6 件、証明書を 1 件使用して受理した。負の長さは Rust で E0474 [57, 76)、Lean で終了 1、位置 `[0,0,1]`。元ソースの表現外は `refinement_comparison_source_diagnostics` で長さの Integer リテラルが E0408 [47, 66)、要素の Byte リテラルが E0446 [55, 60)。Byte の両端を要素に使う受理は R50.16 の O125 にあり、Bytes に変換した後の長さも要求する入力は下記の P1 候補。 [O125 の結果](../r50.16/results.md#追加対照) |
| O133 | 必須対は値の共変と鍵の不変を照合した。`compare.py compare` の `map-set-size-bounds` は元の大きさから高々 1 増える両側の境界を照会 6 件、証明書 1 件で受理した。`map-partial-dependent` は既存の `l40-collections.bnt` を全体で受理した。核の `Map.remove` の部分適用には `dependentFn names=['m']`、辞書型の穴、結果の大きさが穴の大きさと同じか 1 小さいという篩、空の潜在効果があった。 |
| O134 | 必須対は大きさの保持と要素の不変性を照合した。`compare.py compare` の `set-add-size-bounds` は元の大きさから高々 1 増える両側の境界を照会 6 件、証明書 1 件で受理した。 |
| O135 | `compare.py compare` の `record-chain-and-alias` は `high` が先行する `low` を読む C6 の欄、両欄を読む別名、構築と取得を照合した。照会 6 件、証明書 1 件で受理した。欄の失敗は必須負例、全体条件の失敗は `whole-record-refinement-fails` で Rust が E0474 [94, 103)、Lean が終了 1、位置 `[0,0,1]`。射影付き連言の再検査は下表のとおり。既存の `refined_record_decode_checks_in_order` は実行時の正常例と `low`・`high`・全体・JSON の種類・余分な欄の失敗を照合して通った。`lake env lean -M 12288 …/StandardDecodeConnection.lean` は終了 0。通常の decode の返却から追加検査へ接続する `decodeThen_firstReturn` と、decode 自体の停止を保つ `decodeThen_failed` を検査した。 |
| O136 | `compare.py compare` の `dependent-linear-proof` は、宣言順 `lo,hi,x` へソース順 `hi,x,lo` を位置 `[1,2,0]` で対応づけた。二つの端点を同時に代入した照会と証明書は下表のとおり。実値の `hi` と `lo` だけを交換した `dependent-two-endpoints-swapped` は Rust で E0474 [256, 257)、Lean で終了 1、位置 `[0,1,1]`。 |
| O137 | 必須対は加算と負号の関係、減算を加算の関係として使う拒否を照合した。`compare.py compare` の `arithmetic-width-contract` は Integer8 の正常結果の篩を照会 6 件、証明書 1 件で受理した。`compare.py intervals` は区間の 11 入力・65 本体・60 独立入力を照合し、除外・深さ停止とも 0 件。算術の `intervalDiff eval` と実 VM は 39 定義・80 演算を照合し、除外 0、独立した負例 5 件を拒否した。 |

算術の七型では、それぞれ正常な演算の列の返却が `1`、対になる範囲外の演算は Lean の評価で `{"failed":"overflow"}`、VM で終了 1 と R0102 であった。Rust の区間観測で範囲外の 7 本体は解析済みで、正常域・返却域が Bottom、`mayFail=true` であった。下表の実行結果は定義名ごとに照合した。

| 型 | 正常な返却 | 停止 |
|---|---|---|
| Integer（Integer64） | `matrixinteger` | `overflow` |
| Integer8 | `matrixs8` | `signed8` |
| Integer16 | `matrixs16` | `signed16` |
| Integer32 | `matrixs32` | `signed32` |
| UnsignedInteger16 | `matrixu16` | `unsigned16` |
| UnsignedInteger32 | `matrixu32` | `unsigned32` |
| UnsignedInteger64 | `matrixu64` | `unsigned64` |

### 証明書と誤鍵

`compare.py compare` は Lean の実入口から C2 を得て、`answer_proof_queries` の C3 と C2 の SHA-256 を照合し、元の三文書で `surfaceCheck --read-answers …` を実行した。比較倍率は 10、継承する上限は 100,000 操作とした。下の 2 件は収集時に型検査が未受理、再検査で終了 0、`stage=rechecked`、`result.ok=true`、次の照会と棄却された証明書は各 0 件であった。

| 入力 | 照会の `path`（いずれも `index=0`） | C2/C3 と再検査 |
|---|---|---|
| `record-projection-conjunction` | `[0,0,1,0,0]` | 元のゴールは構成値の欄 0 と 1 がともに正である連言。照会 6 件、`used=1, unused=5`。 |
| `dependent-linear-proof` | `[0,1,1,0,0,2,2,1]`、`[0,1,1,0,0,2,2,3]` | ゴールは両端の不等式の連言。値の列の照会と義務の照会を別の鍵に持ち、各 6 件、`used=2, unused=10`。 |

証明書の直接読込用の対照では、C2 の比較と上限をそろえるため、写した corpus の `probe` ヘッダに既存の `proofSteps` 欄で 100,000 を明示した。元の書き出しでは、ソースの `@proofSteps(100000)` があっても欄は `null` であった。上限を明示しない直接読込は record で `proof accounting stopped` となった。明示した対照では、正しい表が両入力とも終了 0、表の最初の `index` のみを 1 に変えた表が終了 1 となった。誤鍵の理由は `type or certificate check failed`、位置は順に `[0,0,1]`、`[0,1,1]` であった。

### P1 候補

追加の受理期待 15 件のうち 13 件が一致し、下の 2 件は Rust が受理し Lean が再検査で拒否した。各入力で照会 6 件、C3 は全件 `unsupported / UnsupportedKey`、採用 0 件。Lean の再検査は終了 1、`stage=failed`、`no progress: no new or changed pending query` を返した。いずれも型検査の位置 `[0,0,1]` である。局所比較は P1 候補 2 件を数え、終了 1 とした。

| 義務と入力（`refinements/program`） | 確認した照会 | 引き渡し |
|---|---|---|
| O131 `list-literal-length` | `[0,0,1,0]` の番号 0。2 要素の `listValue` を読む `listLength` と 2 の等号。 | R50.17。群 D から渡した長さ付き List の変種と、リテラル長の照会を比較できる。 |
| O132 `bytes-element-boundaries` | `[0,0,1,0,0,19]` の番号 0。`Bytes.fromList` の結果に対する `bytesLength` と 2 の等号。 | R50.17。Byte 要素の型と、作った Bytes の長さの関係を別に追える。 |

## 検査の再現と終了状態

下の `<unit>` は本記録のディレクトリ、`<tmp>` は専用の一時ディレクトリ、`<cargo-target>` は指定の共有 Cargo 出力である。`<repo>` を起点に Cargo は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を付けた。Lean のビルドと単ファイルの検査は `<repo>/formal` で `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を付けた。

```sh
python3 -B -I <unit>/compare.py sources <tmp>/sources
BENITOITE_AT_ENTRY_SOURCES=<tmp>/sources BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export> \
  cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture
cargo test -p benitoite --test coverage_export refinement_comparison_source_diagnostics -- --nocapture \
  > <tmp>/diagnostics.log 2>&1
python3 -B -I <unit>/compare.py compare <repo>/target/<export>/at-entry <tmp>/comparison \
  <cargo-target>/debug/examples/answer_proof_queries <tmp>/diagnostics.log
BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<range> \
  cargo test -p benitoite --test desugar_export export_interval_range -- --nocapture
BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<vm> \
  cargo test -p benitoite --test desugar_export export_interval_vm -- --nocapture
python3 -B -I <unit>/compare.py intervals <repo>/target/<range>/interval <repo>/target/<vm> \
  <tmp>/intervals <cargo-target>/debug/benitoite
```

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test refinement_domains o13` | 0。`10 passed; 0 failed; 70 filtered out`。試験実行 0.41 秒。 |
| `cargo test -p benitoite --test coverage_export refinement_comparison_source_diagnostics -- --nocapture` | 0。`1 passed; 0 failed; 5 filtered out`。試験実行 3.19 秒。`refinement source rejections: 48`（従来 35 件とこの単位の 13 件）。 |
| `compare.py sources`、`desugar_export … exports_at_entry_comparison` | 各 0。`Rust comparison sources: 30`（必須正例 7、負例の材料 8、追加正例 15）。最終の書き出しは Cargo が作った試験実行ファイルを直接起動し、`1 passed; 0 failed; 95 filtered out`、4.04 秒。 |
| `compare.py compare` | 1、27.77 秒。`surfaceCheck required: {'matched': 7, 'expectedRejection': 7}`、`surfaceCheck supplemental: {'P1 candidate': 2, 'matched': 13}; independent rejections: 4`。誤鍵は別に 2 件を拒否した。 |
| `cargo test -p benitoite --test desugar_export export_interval_range -- --nocapture` | 0。`Range interval export: 11 inputs`、`1 passed; 0 failed; 95 filtered out`、試験実行 5.90 秒。 |
| `cargo test -p benitoite --test desugar_export export_interval_vm -- --nocapture` | 0。`VM interval export (arithmetic): 80 operations`、`1 passed; 0 failed; 95 filtered out`、試験実行 6.34 秒。 |
| `compare.py intervals` | 0。`interval range: 11 inputs; 65 bodies; 60 independent inputs; exclusions=0`、`interval VM: 39 definitions; 80 operations; exclusions=0; independent rejections=5`。 |
| `cargo test -p benitoite --test l21_json refined_record_decode_checks_in_order` | 0。`1 passed; 0 failed; 6 filtered out`、試験実行 1.41 秒。 |
| `lake build surfaceCheck desugarDiff intervalDiff` | 0。`Build completed successfully (2402 jobs).` |
| `lake env lean -M 12288 Benitoite/Release/Refinement/StandardDecodeConnection.lean` | 0。`run=2s rc=0`。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries --locked` | 0。`Finished dev profile`、22.15 秒。ビルド後の解き手でも比較を再実行した。 |
| `cargo build -p benitoite --all-targets` | 0。`Finished dev profile`、52.91 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。`Finished dev profile`、18.85 秒。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `git diff --check cbbd5b254ecd757a7770352f527ddbccfcf6be2a` | 0。出力なし。 |

全ターゲットのビルド・clippy・fmt は各一度実行した。その後に変えた二つの負例の材料と依存する追加負例の元ソースは、最終版の `coverage_export`、書き出し、Lean の実入口で照合した。最大常駐量は未取得（局所検査で採取の割り当てがない）。既定 lib 全件は未実施（Rust のソース差分なし）。R50.16 の lib の HTTP 6 件は sandbox の既知の失敗であり、この単位の観測件数には含まない。 [R50.16 の局所検査](../r50.16/results.md#局所検査の再現)

```sh
git diff cbbd5b254ecd757a7770352f527ddbccfcf6be2a -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff` は終了 0、`grep` は終了 1、該当 0 行であった。

## test-audit の作成時の関門

| 試験 | 守る観測可能な契約 | 捕まえる退行 | 既存の試験で届かない境界 | 本番の差し込み口 |
|---|---|---|---|---|
| 必須キーと追加の静的な対照 | Rust の元ソースの診断と位置、Lean の実入口の受理・型検査の拒否、正例の消去後のコア | 長さや大きさの関係の喪失、鍵・要素の不変性の喪失、本来の型検査と異なる段で落ちる負例 | Rust の既存の試験は元ソースの判定を守る。この照合は同じキーを新版の実読者と結び、受理・拒否位置と消去の出力を確認する。 | 不要。既存の書き出し、診断試験、実読者を使う。 |
| 欄・依存端点・証明書の対照 | 元の射影付き連言、両端点を代入する実引数の列、証明書の使用と誤鍵の拒否 | 片方の欄・端点だけで受理する、実引数をソース順だけで位置づける、有効な証明書を別索引で受理する | Rust の静的試験と Lean の規則の個別試験では、Rust の書き出しと C2/C3 の同じキーから実入口がどの証明書を採用するかを確かめられない。 | 不要。既存の C2/C3 と `surfaceCheck` を使う。 |
| 区間と算術の実 VM | 七型それぞれの返却値、範囲外の Stop、区間観測の失敗可能性 | 正常 Bottom へ停止を取り込む、符号付きと符号なしの境界の取り違え、VM の異なる失敗を overflow に数える | 既存の区間・VM の試験を使い、固定の正例と負例の定義名ごとに解析と評価・VM の結果を照合する。 | 不要。区間の実書き出しと実 CLI を使う。 |

## 計画との差と申し送り

- R50.16 と同じ固定表の形を保った。追加の受理対照は、この単位の台本から書き出す。必須 14 キーと負例の材料は、R50.17 が固定表から引ける。
- 算術の必須負例の材料も同じ減算を含むようにした。初回は加算だけの材料を使い、Lean が準備で `missing builtin signature: %Integer.subtract.refined` として拒否した。材料の結果条件を `v < x` にした後、負例が型検査に届くことを確かめた。全体条件の追加負例は、注釈を持たない構築を材料に使い、負例の値 `0` と全体条件を写した本体に明示した。
- 正しい証明書の直接読込に使った上限は C2/C3 と同じである。R50.17 には、この二つの元の書き出しの `header.proofSteps=null` と、同じ上限を明示した場合の再検査結果も渡す。
- 作業末の work、sandbox の外の試験、別機、F-LOCAL と F-CONN の全比較は未実施（取りまとめの割り当て）。`generate_certificate_scan.py --check` は未実施（生成元の推論・検査の差分 0）。

## 採取資料

再現用の入力と台本は上記のファイルに置いた。実行で生じた資料は大きさと SHA-256 を下表に記録した。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 篩の領域試験 | 843 | `d0cd636ddb782bb6f23509287a6745dce4266527dd815e4db304ecc6bc208486` |
| Rust の元ソースの診断 | 2,662 | `9e63e031958924cad8074eee6e818a50990b202cb2dcadb74a722ba9a0e6e5ee` |
| 実入口の書き出し | 177 | `0848c2fecc2db69e379c75443254f06e10351ef011c84c433eae780d69f3beef` |
| 区間の書き出し | 546 | `788357af95e99d1739fad381ed6ce6fb1e073e34c9d02b9b18a5c4ac384d3125` |
| VM の書き出し | 595 | `7a6fb30f5d8004c6d0530bc9ebc33814aa46f7e4b685304dee8050f73f07e4ad` |
| decode の Rust 試験 | 449 | `8d159515b65e8cecd31727de41e925b61d5822eed232db39ca10258436328438` |
| decode の Lean 検査 | 34 | `7b1795354930b81177d48042b31b1a749037910d5836f282ded1eb0a23af0d91` |
| Lean のビルド | 211,032 | `87e2c1e49b8dd236d68e2c7e364decff9368a2ac132dcfe346d21976cbf194fe` |
| 全ターゲットのビルド | 159 | `9e0d25e2a3053b1172418bebeda3069d1ef79e6546255419250ef4899e9add84` |
| clippy | 159 | `c2b3e0cfa282a2f71da745d9de8e1f983a6f00ab4a8692198cb1ba7e5f683497` |
| fmt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| 解き手のビルド | 159 | `5c721cf7b5eff8073c9af2a1d4e0f2f268bfd6e7e01bd60e006c511da15cced1` |
| 実入口と消去の比較 | 4,782 | `86218fe8e112ba95075849c7b6fa20f8ef5a91d46ec32677172a0da4b6733774` |
| 区間と VM の比較 | 718 | `71ee77349fbcc932978f8916200097dd191de9ad247318edf94b7019847bc8cd` |
| 区間の集計 | 1,542 | `aeda0abafc2690c2f004a026410f69267b1270c9a0afec57f64f72a9695d99d1` |
| VM の集計 | 154,753 | `e2e5e1336741e852f05109dcfbcc351da2878d9a8301bc4438d45192b8947e2e` |
| `list-literal-length` の照会 | 7,100 | `78433087ca0ff2b1f97ed35220fadb1caa5015cff79fcd89f236afad47eef7a4` |
| `list-literal-length` の応答 | 1,896 | `cb2168466fa16a4adf318f3419607114ac830ef493d225fa64b35d3aff1db424` |
| `list-literal-length` の再検査 | 19,753 | `70e3d73ebf1d8374d89e80a1053376d6824cfc74964377019885f7a6d0b193f6` |
| `list-literal-length` の採用された証明書の表 | 26 | `53f1faf46177156367ea802ec1ca0b9ac8fcd251cb38fbac7a22e7e37bd76986` |
| `bytes-element-boundaries` の照会 | 5,231 | `a271bbf5b5392082015c9a61ccbb034b27cd9b7b4906b3e096a56c6159683b73` |
| `bytes-element-boundaries` の応答 | 1,931 | `b86df4f9822bd8bbe12dd6972a37095f622abfe8e4b2340ada7f44d519d119d0` |
| `bytes-element-boundaries` の再検査 | 15,857 | `d8e9516bf0915bb0234ce07fdd31b5ccae9d5a1373f30351a2135886bf25ca31` |
| `bytes-element-boundaries` の採用された証明書の表 | 26 | `53f1faf46177156367ea802ec1ca0b9ac8fcd251cb38fbac7a22e7e37bd76986` |
| `record-projection-conjunction` の照会 | 15,788 | `b2a391b9bcbe31b236d1d73f1a9fe750f81434809e2516bb5441f945fa17abb2` |
| `record-projection-conjunction` の応答 | 2,357,336 | `d4b86ce344ae84dea900d852f72141771fec6ba8990d9507c7d1262b4f025e16` |
| `record-projection-conjunction` の再検査 | 38,684 | `4b9860569d5b92d6c8a71f13bdd9ab2e0b6383efc1d86221cfbf0c27221dbdd4` |
| `record-projection-conjunction` の採用された証明書の表 | 527,960 | `d7f31d2c062abc96633cf62924b89d2e755b0b18891026458b35bd85adc1876b` |
| `record-projection-conjunction` の誤鍵の検査 | 1,382 | `7a90bfa5eac2e467f61c3f2c559fad4bcab61c8230fc0b0457aa3627ab06d8e6` |
| `dependent-linear-proof` の照会 | 23,012 | `18b3290ce06951fbc343a48f3d9a67caf704509f962f414e2165b806b1c4fd61` |
| `dependent-linear-proof` の応答 | 4,771,126 | `b666fb8d07cbb197750a9c046eee2b75cb391490cf87fb58f96f47e5588aa93f` |
| `dependent-linear-proof` の再検査 | 57,115 | `1fa19ceb6d31ccf1ccc3e7f727265b219eb7340c2074d0eec1116c5eeb10a70d` |
| `dependent-linear-proof` の採用された証明書の表 | 960,779 | `a69677aa1c580daedc3d8a36852ace591d493b1368e593f3bfbc73ce50a519e9` |
| `dependent-linear-proof` の誤鍵の検査 | 1,374 | `4a5b4e3b0e387db82d84dc0c8d9bb3bcf4066713c9356fc0d6e70d3288f0851f` |

作業木の外の一時ディレクトリと、この単位専用の書き出し先を削除した。

## 作業末の work（取りまとめ）

基準は `cbbd5b254ecd757a7770352f527ddbccfcf6be2a`（R50.16）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base cbbd5b254ecd757a7770352f527ddbccfcf6be2a --test desugar_export --test refinement_domains --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 219 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 93 passed（3 ignored）、`refinement_domains` 80 passed。失敗 0 |
| 記録 | 生のログ 214,379 バイト、SHA-256 `0ed6c660fed5c25755510c0bc2970a939e0c9c15e0545089f094e415d2a9f8af` |

局所比較（`compare.py compare`）の終了 1 は、P1 候補 2 件を数えた結果であり、上の検査には含めない。2 件は R50.17 へ渡す。
