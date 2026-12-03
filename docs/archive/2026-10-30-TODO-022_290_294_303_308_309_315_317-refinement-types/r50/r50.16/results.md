# R50.16 の結果

基準 B_WORK は `01fe19dc4c7b2b76b5ce79e58ff3c6e27bb4d666`（R50.16a の受け入れ）、作業ブランチは `m014/r50.16` である。群 D の受け入れ `8cfa96f4326542dfc0a6030a11f73c2702348afb`、R50-L.10 の実入口、R40 の提供範囲を引き継いだ。ビルド前の空きは 68–70 GiB であった。 [群 C・D の結果](../results.md) [R50.16a](../r50.16a/results.md) [R50-L.10](../r50-l.10/results.md) [R40 の在庫](../../r40/inventory.md)

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [coverage_export.rs](../../../../../crates/benitoite/tests/coverage_export.rs) | 元ソースの診断と一次位置、定数評価で得た値を比較入力表の期待と照合する。既存の Batch 4 の整数の書き出しは、局所検査でも既存の `BENITOITE_COVERAGE_DIFF_DIR` で出力先を分けられる。 |
| [refinement-cases.json](../../../../../crates/benitoite/tests/desugar_export/refinement-cases.json) | O124〜O130 の必須 14 鍵、Rust の元ソース、Lean の負例の手書きの表層本体、値域・網羅性の追加対照を置いた。 |
| [compare.py](compare.py) | 固定表から既存の Rust 書き出しの入力を作り、同じ入力に対応する交換文書を Lean の実入口・網羅性・脱糖の読者に渡す再現用の台本。 |
| [scalar-contrasts.lean](scalar-contrasts.lean) | Float 二幅の分類・比較と Decimal の再検査・丸めを調べた局所の台本。 |
| 本記録 | 実行結果、再現手順、申し送り。 |

## O124〜O130 の必須鍵

既存の `refinement_domains.rs` の指定された正負例を、ラベルと元ソースごと固定表に置いた。鍵の `group` は `refinements`、`kind` は `program`、`name` は null である。正例は元ソースを Rust で検査して corpus 19 と table 10 へ書き出した。負例は Rust で元ソースの単一診断と一次位置を照合し、Lean には手書きの型注釈・項を含む表層本体を渡した。Lean の負例のヘッダと標準表には、表に名指しした受理入力の書き出しを使った。 Float の負例のヘッダと標準表は、同じ条件式と Unit を返す二つの枝を持つ補助入力から得た。

`refinement_comparison_source_diagnostics` と `compare.py compare` の結果を下表に示す。正例の実入口の終了は 0、`result.ok=true`、外部の照会は各 0 件であった。負例は Rust の符号が全件 E0474、Lean の終了が全件 1、拒否段が型検査、理由が `type or certificate check failed`、位置が選択された最初の定義の本体 `[0,0,1]` であった。

| 義務 | 入力の共通部分 | 正例（末尾 `-accept`） | 負例（末尾 `-reject`）の Rust 一次位置（UTF-8 バイト） |
|---|---|---|---|
| O124 | `integer-widths-and-signs` | `matched` | `expectedRejection`、[57, 61) |
| O125 | `byte-value-range` | `matched` | `expectedRejection`、[55, 58) |
| O126 | `character-value-range` | `matched` | `expectedRejection`、[61, 64) |
| O127 | `string-character-range` | `matched` | `expectedRejection`、[130, 135) |
| O128 | `float-and-float32` | `matched` | `expectedRejection`、[96, 97) |
| O129 | `decimal-range-and-comparison` | `matched` | `expectedRejection`、[60, 64) |
| O130 | `string-lengths` | `matched` | `expectedRejection`、[74, 78) |

`surfaceCheck required: {'matched': 7, 'expectedRejection': 7}`。鍵の欠落・重複・不一致は各 0 件であった。この単位の局所比較で新たに見つかった P1 候補は 0 件である。

## 追加対照

`S` は `compare.py compare`（Lean の実入口および対象行の比較器）、`D` と `V` はそれぞれ Rust の `refinement_comparison_source_diagnostics` と `refinement_comparison_constant_values`、`L` は `lake env lean -M 12288` での `scalar-contrasts.lean` の検査を指す。

| 義務 | 実行・結果 |
|---|---|
| O012・O124 | `S` の `width-endpoints` は Integer8/16/32/64 と UnsignedInteger16/32/64 の両端を、リテラル 14 値・生成定数を使う関数 14 件で照合した。出力は `erased core 28 definitions matched`、`14 fixed core values`。最高の符号なし 64 ビット値は `18446744073709551615`。 `V` は生成定数の評価値 14 件が独立期待に一致した。 `D` は表現外のリテラル 14 入力を拒否（E0447 が 9、E0408 が 2、符号なしの直接負号 E0405 が 3）。この 14 入力には元ソースの符号を保持し、型付き交換の件数に入れていない。生成定数の両端を越える演算は E0435 が 14 件、暗黙の幅変更は E0401 が 1 件。正常域と早期 return は R50.13 の独立期待（Integer と六幅の正常域・返却域、別本体）を引用する。 [R50.13 の完了条件](../r50.13/results.md#完了条件の結果) |
| O125 | `S` は Byte の下端 0 と上端 255 を `Bytes.fromList` の要素に渡す入力を受理した。 `D` は Byte の上限外を E0446、負号を E0405、Integer8 の要素を E0401 で各 1 件拒否した。 |
| O126 | `S` はコード点 0・D7FF・E000・10FFFF を `4 fixed core values`、脱糖 4 定義で照合した。述語中の値を D800 にした `character-invalid-scalar` は終了 2、`invalid Unicode scalar in logic term`。実入口の型検査の報告は作られなかった。 |
| O127 | `S` は `"az"` の両端を `charactersIn` で受理した。 `D` は `String.startsWith` と `Regex.isMatch` を篩に置くと、いずれも E0469（関数呼び出し）で拒否した。 |
| O128 | `S` で Float/Float32 の必須正例のゴールはそれぞれ `compare.sort=float64/float32`、証明の状態は全件 `internal` であった。 `V` は符号付き 0・両符号の無限大のビットと NaN を二幅で計 10 値照合した。NaN の観測ビットは Float が `0x7ff8000000000000`、Float32 が `0x7fc00000` であった。期待は NaN の分類を固定した。 `L` は `Float classifications: 10; Float comparisons: 4`。 |
| O129 | `S` は `decimal-division-and-rounding` を受理した。 `V` は `1.00m / 4m` が仮数 25・scale 2、`1m / 3m` が仮数 3333333333333333333333333333・scale 28、仮数の最大値が 79228162514264337593543950335・scale 0 と照合した。 `D` は仮数と scale の表現外を E0421・E0420 で各 1 件拒否した。 `L` は `Decimal checks: 5`（最大値、仮数域外、scale 域外、最近接偶数丸め、丸め後の overflow）。 |
| O130 | `S` の `string-both-length-contracts` は `"é"` の 2 バイトと 1 文字を同じ値の引数契約へ渡す。C2 の照会 24 件、C3 の `proved` 24 件、未変換の再検査で `used` 4・`unused` 20・拒否された証明書 0、`result.ok=true`、次の照会なし。 |
| O079 | `S` で空篩の束縛 1 件、非空 List・Month・長さの match 各 1 件を `coverageProgramDiff` へ渡した。各 `matched=1`、`mismatched=0 outOfScope=0 fuelExhausted=0`。同じ入力の消去後のコアを `desugarDiff` で各 1 定義、計 4 定義照合した。 `D` は到達しない腕で名前 E0301、型 E0401、効果 E0501 を確認した。型と効果の対照には到達不能 E0602 も現れた。長さ 1025 の Rust の網羅性未確定は E0609 で、腕に誤った型注釈を置く対照では E0609 と E0401 の両方が現れた。 |

Batch 4 の整数の網羅性は `export_batch4_integer` と `compare.py batch4` で実行した。Rust は全域を 1 腕と 2 腕で覆う 2 入力を受理し、0 の穴を E0601（`0` is not matched）で拒否した。 `coverageDiff` は `cases=3 matched=3 mismatched=0 fuelExhausted=0`。 `coverageProgramDiff` は正例で `matches=2 matched=2 mismatched=0`（終了 0）、穴で `matches=1 matched=0 mismatched=1`（終了 1、`exhaustive=false uncovered="_"`）を返した。穴は正例の一致件数に含めていない。

## 局所検査の再現

コマンドは `<repo>` から実行する。 `<tmp>` は専用の一時ディレクトリ、`<cargo-target>` は指定された共有の Cargo 出力、`<unit>` は本記録のディレクトリである。Cargo は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を指定した。Lean のビルドと単ファイル検査は `<repo>/formal` から指定のロック済み入口を使った。表の `locked` は `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を指す。

```sh
python3 -I <unit>/compare.py sources <tmp>/sources
BENITOITE_AT_ENTRY_SOURCES=<tmp>/sources BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export> \
  cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture
cargo test -p benitoite --test coverage_export refinement_comparison -- --nocapture \
  > <tmp>/rust.log 2>&1
python3 -I <unit>/compare.py compare <repo>/target/<export>/at-entry <tmp>/comparison \
  <cargo-target>/debug/examples/answer_proof_queries <tmp>/rust.log
BENITOITE_COVERAGE_DIFF_DIR=<repo>/target/<coverage> \
  cargo test -p benitoite --test coverage_export export_batch4_integer -- --nocapture
python3 -I <unit>/compare.py batch4 <repo>/target/<coverage>/batch4-integer <tmp>/batch4
```

最終の書き出しには、先に Cargo が生成した試験実行ファイル `<cargo-target>/debug/deps/desugar_export-8efde3d3dfdff470` を `exports_at_entry_comparison --nocapture` で直接起動した。 `Rust comparison sources: 19`、試験は `1 passed; 0 failed; 95 filtered out`。正例 7 件と補助入力 12 件を各 1 回書き出した。元ソースの書き出し結果を各 Lean 読者で共有し、手書きの負例は受理入力の表を参照する。同じ定数の静的な書き出しと定数評価器での値は、それぞれの出力を検査した。比較器に渡した proof steps は既定値の 100,000、比較の倍率は 10 である。

| コマンド | 終了と出力 |
|---|---|
| `locked build surfaceCheck coverageProgramDiff coverageDiff desugarDiff` | 0。 `Build completed successfully (2349 jobs).` |
| `locked env lean -M 12288 <unit>/scalar-contrasts.lean` | 0。 `Float classifications: 10; Float comparisons: 4; Decimal checks: 5`。 |
| `cargo test -p benitoite --test desugar_export export_width_smoke -- --nocapture` | 0。 `width export: 3 inputs`、`1 passed; 0 failed; 95 filtered out`。 |
| `cargo test -p benitoite --test coverage_export export_batch4_integer -- --nocapture` | 0。 `1 passed; 0 failed; 5 filtered out`。後の対象試験の実行でも成功し、その出力を `compare.py batch4` で検査した。 |
| `cargo test -p benitoite --test coverage_export refinement_comparison -- --nocapture` | 0。 `2 passed; 0 failed`。 `refinement source rejections: 35`、`refinement constant values: 27`。 |
| `python3 -I <unit>/compare.py compare …`、`python3 -I <unit>/compare.py batch4 …` | いずれも終了 0。対象別の子プロセスの終了・件数は前二節に記した。 |
| `cargo build -p benitoite --all-targets` | 0、51.62 秒。 `Finished dev profile`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、16.76 秒。 `Finished dev profile`。初回は定数の列挙型のワイルドカードを拒否したため、残る構成子を列挙して再実行した。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `cargo test -p benitoite --lib` | 101、`running 2174 tests`、`2134 passed; 6 failed; 34 ignored`、試験実行 193.53 秒。 |
| `git diff --check 01fe19dc4c7b2b76b5ce79e58ff3c6e27bb4d666` | 0。出力なし。 |

lib の失敗は以下の `runtime::io::http::tests` の 6 件である。すべて `Operation not permitted (os error 1)` または `PermissionDenied` を出した sandbox の既知の失敗である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

```sh
git diff 01fe19dc4c7b2b76b5ce79e58ff3c6e27bb4d666 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff` は終了 0、`grep` は終了 1、該当 0 行。Rust の追加は統合試験にある。

## test-audit の作成時の関門

| 試験 | 守る観察可能な契約 | 失敗させる退行 | 既存試験で届かない境界 | 本番の差し込み口 |
|---|---|---|---|---|
| 元ソースの診断 | 必須負例の単一診断・位置、追加対照の診断の全件 | 篩を無条件に受理する、違う式で E0474 を報告する、未確定の網羅性から腕を消して型を見落とす | `refinement_domains` の当初の行は Rust の符号を調べる。比較表と同じ鍵・一次位置を照合し、追加対照の複数診断や定数の表現外も数える。 | 不要。公開の `pipeline::check_text` を使う。 |
| 定数評価と脱糖 | 各幅の端点、Float の特殊値の分類・ビット、Decimal の仮数と scale | u64 の端点の切り詰め、負の 0 の符号の消失、Decimal を二進浮動小数点へ変えて精度を落とす | 既存の幅の Rust 試験は六幅の評価を調べる。この比較では Integer64 を含む固定のソースと評価値を、同じ入力の Lean 交換・消去の証拠へ対応づける。消去後に演算が残る定数の値も定数評価で確かめる。 | 不要。既存の検査結果と書き出しを使う。 |
| 必須の実入口・網羅性・閉じたスカラーの対照 | 未変換の受理・拒否、網羅性の初期領域、証明書の再検査、閉じた値の分類と再検査 | 負例を準備失敗で済ませる、篩を保った初期領域を失う、証明書を再検査せず候補を採用する、Unicode サロゲートを文字として読む | Rust の試験と Lean の個別規則の試験では、元ソースの鍵から新版の実入口と、その網羅性・消去のそれぞれの報告を照合できない。 | 不要。既存の書き出しと実行ファイルを用いる。 |

## 計画との差と申し送り

- O012 の符号付き 64 ビットの表現外は、通常の Integer リテラルと同じ E0408 であった。幅付き 8/16/32 と符号なし各幅の上限外は E0447 であった。域外の符号なし直接負号は、負号の演算を定めていない型の診断 E0405 を固定した。
- O079 の空篩はパターン束縛で照合した。元ソースの空の `match` には構文上の腕が要る。未確定と到達しない腕の型検査は Rust の診断、受理できる初期領域の完全性は Lean の実読者で照合した。
- R50.16b・R50.16c は `refinement-cases.json` の `required` に各担当の正負鍵を足せる。R50.17 の照合で使う 14 鍵には、元ソース、Rust の一次位置、別途手書きした Lean 本体・拒否理由・位置を置いた。群 D から R50.16c へ渡した開いた範囲の逆変、R50.17 へ渡した混在ラムダ・JSON 等、R50.18a の manifest の過不足は、群 C・D の記録を参照する。 [群 C・D の結果](../results.md)
- 作業末の work、別機の試験、全比較は未実施（取りまとめの割り当て）。 `generate_certificate_scan.py --check` は未実施（生成元の推論・検査の差分 0）。R50-L.11 の取り込み後の F-LOCAL も未実施。

## 一時資料

再現に使う台本と固定期待は上記のファイルに置いた。実行で生じた資料は下表の大きさと SHA-256 を記録した。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 幅の書き出し | 557 | `324ab9c0df7d6c9686a50167cf815d26d632d5e6f35d1c473140565030011c87` |
| Rust の元ソースと定数値 | 4,002 | `ef6f6ff3c1d900319f53c04470f154dedf096367720dba1a86a010a145f59128` |
| Batch 4 の整数の照合 | 341 | `338715bbbf67628940f3882b14fc72ba5116359c0d415d34872d2499d5cafe45` |
| 実入口・網羅性・消去の照合 | 2,917 | `609a8dfe7152d7cac22e5debb317d63e8b1f0f3c28789b5b50c9b930485e1485` |
| スカラーの局所対照 | 103 | `941adf319a5810a6f30f879f073d13313db29b8faac2db2fd6f837d992961f3d` |
| 全ターゲットのビルド | 159 | `74d1cdbbe8085da6b358879b927c6e89d5ec44d8b356cb114a8619b63937354e` |
| 全ターゲットの clippy | 159 | `bec14818c6531d2fe699a6837a4dd3a9e51ed61c69eda1c7c42c5b8e608bfc1a` |
| lib 全件 | 199,358 | `4f7d0276f85c9efc8978c95ba6edf4f3ac6f61c01843780b3b640df314469cab` |
| 長さの照会 | 28,104 | `11b9d93ef88f348b97c9861c3875cf8cd03ffdf2c10f8163edec3ca604e76e5b` |
| 長さの応答 | 3,893,172 | `b25d935c9882d3c300c7f7989acb1079151b562aa5759a4b67a562f584fa6676` |
| 長さの再検査 | 80,368 | `44c80c6d6cf63eb152feb4d0058ab6feddd7074584a2873c4dab0ea2b7d631e5` |
| 長さの証明書の表 | 786,131 | `539eb6249ae81cc5a2e055f3c125acd38a1b685cea0654720d13d830660ac7df` |

作業木の外の一時ディレクトリと、この単位専用の書き出し先を削除した。

## 作業末の work（取りまとめ）

基準は `01fe19dc4c7b2b76b5ce79e58ff3c6e27bb4d666`（R50.16a）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 01fe19dc4c7b2b76b5ce79e58ff3c6e27bb4d666 --test desugar_export --test coverage_export --test refinement_domains --test property_library --test declarations` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 261 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | 5 ターゲットで失敗 0（`5 passed`、`37 passed`、`93 passed`、`21 passed`、`80 passed`。ignored はそれぞれ 1・1・3・2・0） |
| 記録 | 生のログ 219,430 バイト、SHA-256 `e2983971890c41d43aed7cdeb47d3470f6df899102542d26322995133d6731c4` |
