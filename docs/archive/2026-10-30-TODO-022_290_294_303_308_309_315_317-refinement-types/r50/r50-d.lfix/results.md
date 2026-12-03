# R50-D.lfix の結果

2026-11-24。基準は `4e3e57172`（`m014/r50-d.fix`）。[RV-R50-L.10](../../reviews/RV-R50-L.10.md) の中-1・中-2 と軽-1〜4 を処置した。

## 設計書と固定試験

- 01-12 と 07-04 を区間の交換版 2 にそろえた。解析済みの元定義・別本体・独立入力で、正常域と返却域の整数七種を必須とする。返却域は `Report.returned` と `IndependentResult.returned` から読み、未対応と停止では全値域とする。型を取得できない本体は比較件数から外し、`missing body type` の不一致とする。返却値の Boolean とその他の成分は比較の対象外である。版 1 の拒否、`flow` の返却型の選び方、R50.14 で必須にした観測行の `kind` を記した。写しは `Expected`・`readExpected`・`readIndependentExpected`・`decodeCorpus`・`reportedBodyTypes`・`reportFlowJson`・`differences`・`bodyComparison`・`validateSourceObservations` と照合した。[01-12](../../../../design/01-spec/01-12-core-calculus.md#区間解析の独立交換の読者)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md#区間解析の独立交換の読者)
- L.08 の局所台本 `local.py` による返却域・欄の欠落・所有の照合を、固定試験の `exercise_returned` に置き換えた。正例は 5 本体が一致し、独立入力のキー 5 で Integer の `[17,17]`、ラムダの別本体で Integer8 の `[11,11]` を返す。ラムダの正常型が Boolean である場合と、lazy の正常型である Integer16 を使う場合を、観測欄 `flow.returned` で確かめた。独立入力と別本体の返却値だけを変えると、該当する本体だけがそれぞれ `independent`・`returnedWidths` の不一致となる。親・別本体・独立入力での必須欄と六幅表の一欄の欠落、他定義のキーへの付け替え、別本体の型キーの欠落は終了 2 で拒否する。[固定試験](../../../../../formal/tests/test_interval_exchange.py)
- 真偽の枝の 24 照会について、四つの鍵ごとに 6 件あることを確かめた。腕の引数の照会では、交換形式で復号できる証明書と有効な同一の操作列を渡した。対応する証明書は 12 件とも再生でき、反対側の証明書は 12 件とも論理検査で拒否した。証明書なしの実入口の拒否も引き続き検査した。[Lean の固定例](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean)

テストの境界は区間の実 CLI と、実入力から生じる照会の証明書再生である。親だけを比較して別本体や独立入力の返却域の差を見逃す退行、読者が欄の欠落を補う退行、照会の合計件数だけが合う退行を検出する。試験用の入口を本番へ追加せず、既存の試験を残した。基準との差分を照合し、主な定理と実入口の四定理の言明、処理系と交換実装の変更は 0 行であることを確認した。

## 検査

Lean は `-M 12288` で指定のロック付き入口を使った。ビルド前のルートの空きは 74 GiB だった。

| 検査 | 結果 |
|---|---|
| 既定の `lake build` | 終了 0、2,751 ジョブ。実行 21 秒、ロック待ち 0 秒。`sorry` の警告 0 件 |
| `#print axioms` | 終了 0、実行 19 秒、ロック待ち 0 秒。追加した `branchArmCertificate` は依存公理なし。`checkBranchArm`、`readExpected`・`analyzeCorpus`・`validateSourceObservations`、実入口の四定理は `propext`・`Classical.choice`・`Quot.sound` に限る。`sorryAx` は 0 件 |
| `python3 -B formal/tests/test_interval_exchange.py` | 終了 0、4.81 秒。全 5 profile の解析と評価を含む実 CLI の起動 171 回。観測の在庫の拒否 11 件も通過 |
| `cargo test --test spec_examples` | 終了 0、7 件成功、4.17 秒。指定の共有 `CARGO_TARGET_DIR` と `CARGO_INCREMENTAL=0` を使用 |
| 仕様の例に付けた節の印の集計（`spec_tally`） | `scripts/check.sh --level work --base 4e3e57172 --only spec_tally` が終了 0、0.18 秒。自動選択された他の二項目は、表の既定ビルドと `spec_examples` の結果を使う |

既定ビルドの初回は終了 1（14 秒）だった。真偽の証明書の閉鎖で正負の事実番号を逆に指定したため、対応する証明書の再生で失敗した。正負の順を修正し、再実行した。

## R50.15 への申し送り

`mixed-lambda-refined` の終了 101 は比較前の書き出しの失敗として数える。停止箇所は `exchange.rs` の `lambda_annotation` の `Dropped` である。Lean が受理したのは独立の固定例であり、Rust の元入力は Lean の実入口で未照合である。二つの入力は L.10 の記録のバイト数と SHA-256 に一致する。今回の Rust CLI の型検査では正例が終了 0、対照が終了 2（E0474、11 行 46〜47 列）だった。書き出しの停止は L.10 の実行記録を引用する。[正例](../r50-l.10/mixed-refined.bnt)・[対照](../r50-l.10/mixed-plain.bnt)・[L.10 の記録](../r50-l.10/results.md#p1-候補と引き渡し)・[R50.15 の入力表](../units.md#r5015-の-p1-固定入力)

## 一時資料

作業木の外に置いた一時資料は削除した。下表は出力と監査に使った資料のバイト数と SHA-256 である。

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `first-build.log` | 391797 | `8d661c87d131f465c08535adfa6f9979143657b672481991625c0ce2032eff76` |
| `default-build.log` | 391417 | `28ce1f55ca7a4a83011e15a0b1bd48792fc229784ecf98dba23e7b4a168cd1f3` |
| `Axioms.lean` | 39245 | `7bb92923f5abf9d2e3e1b11fd3024d2a78ba1977715f4eabbf16130d73caf6cc` |
| `axioms.log` | 4188 | `75c49abb75f095f9c476ccff2d442cb7cfdce3e714a776714fd8e29d903b0fe7` |
| `interval-final.log` | 1030 | `8bee75c3d600f305167144076ef87e55bbe23b2e02f7bf8caad7dafd60aec944` |
| `spec-examples-final.log` | 825 | `35a90159396d1a6e0f9cd6ddac6f9db568ce2c8319f9e4a4be98d51f3a4bb828` |
| `work-tally.log` | 5697 | `3e5756ad01bc20ed1d1acd84a6bac11b92441668f00178a0314e5a8b31836fcc` |
| `mixed-refined.log` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `mixed-plain.log` | 361 | `523ad30df43825155caa10d0d2dc4e9249f73674c914ec7283f31c70e754f7a1` |
| `interval-final.tar.gz` | 428986 | `2238e171e02049dbb4387fc41047a4561a9d637c1f5ad23bc9fb072e043c20f8` |
| `probes.tar.gz` | 870471 | `d56a9d428fb208f36b53bfdd590fb3c27a2512f1141b8fcc45d0babb9d8324a3` |

## 作業末の work（取りまとめ）

基準は `4e3e571722a88647d597d93a6418c0568108303d`（R50.14 と R50-L.10 の合わせ）。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 4e3e571722a88647d597d93a6418c0568108303d` |
| 選んだ単位 | spec_tally、spec_examples、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 5 秒、`selected checks passed`。`spec_examples` は `7 passed; 0 failed` |
| 記録 | 生のログ 6,131 バイト、SHA-256 `bd832a3632d593633ef174885ba97541972188457141ec969a989cd42ea3acfe` |

[RV-R50-L.10](../../reviews/RV-R50-L.10.md)（R50-L.08 と L.10 のレビュー、条件付きで可）の条件（中-1・中-2）と軽を処置した。
