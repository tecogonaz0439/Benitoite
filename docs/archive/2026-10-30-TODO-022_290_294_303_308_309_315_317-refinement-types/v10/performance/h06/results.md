# H06 最適化版の採取（V10.01）

[checks.md の「最適化版の採取（H06）」](../../checks.md#最適化版の採取h06)の手順で、E-fix2 の後続修正までを含む V10 の開始時点の版を、既定機能の最適化版で採った。取りまとめが 2026-11-30 に行った。

## 版・機械・道具

| 項目 | 値 |
|---|---|
| 版 | `55ac59164e4d9adad6fed1f73693b2188fa6aa39`（`san_benito`。V10 の計画の取り込み。作業木は清浄、採取の前後とも差分 0） |
| 機械 | mpgz690edgew（Linux 6.12 x86_64、12 論理 CPU、125 GiB）。同機で他の測定・ビルド・長い検査を重ねていない |
| ツールチェーン | rustc 1.98.1、cargo 1.98.1（[env.txt](env.txt)） |
| ビルド | `cargo build --release --locked -p benitoite`、既定機能。97 秒（[build.log](build.log)） |
| 実行ファイル | SHA-256 `d04e145e4dc8517eea493349edd7a3fcd80bc33f9816e400c3236f3a2d160a47`（[bin2.sha256](bin2.sha256)。採取器も前後で不変を確かめた） |
| 採取器と目録 | [collect.py](collect.py)・[inputs.tsv](inputs.tsv) は [R70.24](../../../r70/r70.24/results.md) の写しで内容は同一。[controls.tsv](controls.tsv) は下の一行だけを変えた写し（[inputs2.sha256](inputs2.sha256)） |
| コマンド | `python3 -B <h06>/collect.py --bin target/release/benitoite --out <out>/collect --layer real --layer boundary --layer settings --steps 25000 50000 100000 200000 400000` |
| 採取全体 | 3.3 秒、終了 0（[collect2.time](collect2.time)、[manifest](collect/manifest.json)、[summary](collect/summary.json)） |

### 計画からのずれ: 目録の一行の指紋

R70.24 の目録のまま採取器を走らせると、`steps-method`（`crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-method.bnt`）の指紋が目録と合わず、採取の前に止まった（[collect.log](collect.log)、終了 2）。この入力は K10.11（`9cf9c1f35`）で先頭の二行のコメントだけが変わった（実装メソッドに `@proofSteps` を書けるようになり、修正案の説明が変わった）。コードの行は変わっていない。

R70.24 の保管した目録は変えず、写しの `controls.tsv` で、この行の `inputSha256` だけを今の内容の値 `7db47283cea813cded0e9c773f08404b097d75fff18bec6e022052215c838469` に替えた。一つのファイルとして指紋を持つほかの行（`inputs.tsv` の 8 行、`controls.tsv` の 14 行）は一致した。この行の「目的」の欄にある「属性を置けないメソッド」は R70.24 の時点の説明であり、K10.11 の後は当たらない。

## 結果

各点 24 回、計 120 回。採取の失敗・未実行・打ち切りは 0 件である。

| 点 | 受理 | 拒否 | 子の時間の合計（秒） | 子の時間の最大（秒） | 最大常駐量の最大（採取器の `peakRss`、KiB） |
|---:|---:|---:|---:|---:|---:|
| 25,000 | 16 | 8 | 0.577 | 0.083 | 38,064 |
| 50,000 | 17 | 7 | 0.603 | 0.098 | 37,804 |
| 100,000 | 17 | 7 | 0.623 | 0.093 | 37,832 |
| 200,000 | 17 | 7 | 0.629 | 0.093 | 37,832 |
| 400,000 | 17 | 7 | 0.619 | 0.093 | 38,072 |

100,000 で拒否する 7 本（`steps-function`、`steps-method`、`coefficient`、`width-mixed`、`measure-invalid`、`measure-refuted`、`decimal-without-guard`）は、どれも拒否を確かめる境界の対照である。

### R70.24 の本測定との判定の差

R70.24 の本測定（[full-summary](../../../r70/r70.24/measurement/full-summary.json)、[settings-summary](../../../r70/r70.24/measurement/settings-summary.json)）と入力・点ごとに比べると、判定・診断・E0475 の位置は 120 回のうち 116 回で一致した。差は `disequality-10` の 50,000・100,000・200,000・400,000 の 4 回だけで、旧版の E0475（元のバイト範囲 [415, 416)）が受理に変わった。25,000 では両方とも E0475 で拒否する。この差は [K10.06 の結果](../../../k10/k10.06/results.md)が E-fix2 の後の版について記録した受理と同じである。

時間は旧最適化版（m4macmini）や修正後の非最適化版と直接比べない。既定 100,000 は再議決しない（[R70.24](../../../r70/r70.24/results.md)の決定を維持する）。
