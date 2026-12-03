# R50-L.08 区間の返却値の交換

固定例の編集許可後に既定ビルドと局所検査を完了した。[固定例の版移行と再検査](#固定例の版移行と再検査)

基準 B_WORK は `ba7737448dc0b3674f03206a736ffc47195f5cfc`、ブランチは `m014/r50-l.08` である。群 C の受け入れは `13e4be4ae`、返却域の解析は `66e2a821d` と `ba7737448` を引き継いだ。C11/C12・O091/O169 の Lean の局所検査は完了した。既定ビルドは編集範囲外の固定例が版 1 を使っているため失敗し、単位の完了条件は残っている。

## 変更

| ファイル | 内容 |
|---|---|
| [Interval/Exchange.lean](../../../../../formal/Benitoite/Interval/Exchange.lean) | 版 2 の読者と解析・評価の報告。各プロファイルの解析済みの親・独立入力・別本体に、正常値と返却値の整数欄および六幅を要求し、区間の端点を幅ごとに検査する。別本体の所属と解析コンテキストのキーを照合する。 |
| [IntervalDiff/Main.lean](../../../../../formal/IntervalDiff/Main.lean) | 入力を拒否した場合の報告も版 2 にそろえる。 |
| 本記録 | 局所検査、公理依存、既定ビルドの失敗と引き渡しを記録する。 |

比較欄は親と別本体の各 `Report.returned`、保存された各 `IndependentResult.returned` を読む。共有近似の `flow.returned` は一つの本体の報告とその本体の独立入力の保存列を `BaseValueApprox.join` で合わせる。別本体の正常値は元の型表の末尾の型で射影する。ラムダとその内側の節の返却域には最も内側のラムダの返却型を使う。型を取得できない解析済み本体は `missing body type` の不一致を記録し、比較件数に加えない。型表の欄を欠く交換入力は読取りで拒否する。

`interval-corpus` と `interval-report` の外側の版を 2 にした。埋め込み表層は群 A の版の照合表、R50-L.06am の区分、群 C の引き渡しに従って `surfaceVersion: 18` を用いる。C11 の「採用した C18 の corpus 版」という記述と区間の埋め込みの現行定数には差がある。走査版は 1 である。[群 A の版の照合](../r50-l.02/results.md#版と読者)・[群 C の引き渡し](../results.md#群-c-完成表と実入口照会応答再検査の一巡束)

## 完了条件の検査

`locked` はリポジトリの根または `formal/` から次の包みを呼ぶ表記である。`<locks>` は取りまとめが指定した共有のロック置き場である。

```sh
<ロックの包み> <引数>
```

| 項目 | コマンド | 終了と出力 |
|---|---|---|
| 対象ビルド | `locked build intervalDiff` | 0、`Build completed successfully (2172 jobs).`、`[lake-locked] wait=0s run=4s rc=0`。 |
| C11/O091 正常と早期 return の比較 | `intervalDiff analyze`、入力 `base`・`flow`・`all-width-returns` | すべて終了 0、`matched=true accepted=true`。比較件数は 2・4・7。正常 Bottom と Integer の返却 `[7, 7]`、六幅の上限の一点、Integer8 の正常値を確認した。 |
| C11/O091 返却値だけが異なる場合 | `intervalDiff analyze`、入力 `different-return`・`different-independent-return`・`different-embedded-return` | すべて終了 1、`matched=false accepted=false`、各 4 件比較。不一致欄は `returnedInteger`・`independent`・`returnedInteger`。最後の不一致は `M.lazy%body:1:0` の行だけに記録された。 |
| C11/O169 保存された返却値 | `intervalDiff analyze`、入力 `independent-early-return`・`lambda-early-return` | 終了 1、比較件数 2・3。予算の期待を意図的に外した `after,context` だけが不一致。親の返却域は Top、独立入力のキー 5 は Integer の `[17, 17]`、ラムダの別本体は Integer8 の `[11, 11]`。後二者の正常域は Bottom。 |
| C11/C12 欠落と版 | `intervalDiff analyze`、`missing-{parent,embedded,independent}-*`、`old-version`、`invalid-return-endpoint` | 17 回すべて終了 2。各位置で `widths`・`returnedInteger`・`returnedWidths` の欠落、正常・返却の各表の幅一件の欠落を拒否した。版 1 は `unsupported interval corpus version`、Integer8 の 128 は `invalid integer interval endpoints`。 |
| C12/O091 所属と型 | `intervalDiff analyze`、入力 `wrong-embedded-name`・`wrong-embedded-key`・`wrong-independent-key`・`missing-embedded-type` | すべて終了 2。順に `expected body outside embedded manifest`、`analysis context key outside definition`、`independent input key outside definition`、`missing or out-of-order type correspondence`。 |
| C12/O169 三つの評価結果と失敗事象 | `intervalDiff eval`、入力 `arith-eval`・`normal-and-return-eval`・`return-tag-mismatch`・`ambiguous-eval` | 順に終了 0・0・1・2。負例は `evaluation` の不一致と `unexpected outcome field: returned`。整数除算の失敗本体と trace の `failed: zeroDivisor` を照合した。 |
| C11 失敗の片方向の性質 | `intervalDiff analyze`、入力 `may-fail-observation` | 終了 0、比較 2 件。正常加算と除数 0 の `mayFail` の期待を反転させても一致し、実報告の観測値はそれぞれ偽と真だった。失敗事象の評価と照合は上の行で確認した。 |
| 既定ビルド | `locked build` | 終了 1、`[lake-locked] wait=0s run=2s rc=1`。失敗した対象は `Benitoite.Interval.ExchangeExamples`。80・97・111 行などの旧版での正例と 425・434・440 行の評価例を含む計 15 件が `` did not evaluate to `true` ``。変更した定義に `sorry` の警告は 0 件。 |
| 旧固定例の移行の試行 | `locked env lean -M 12288 --root=<tmp>/examples <tmp>/examples/Benitoite/Interval/ExchangeExamples.lean` | 終了 0、`[lake-locked] wait=0s run=1s rc=0`。一時の写しで固定入力の版と必須欄を更新し、版の負例を版 1 へ移し、重複欄の検査も新しい版で維持した。作業木のファイルは編集範囲外である。 |

CLI の実行はリポジトリの根から `python3 -B <tmp>/local.py` で行った。台本は [既存の独立期待](../../../../../formal/tests/test_interval_exchange.py) の `fixtures()` から加算・除数 0・早期 return・独立入力・lazy の行を取り、区間 corpus を版 2、深さを 160 にそろえた。幅の端点は同ファイルの `WIDTHS`、返却の点は各入力のリテラルから指定した。全 34 回の内訳は終了 0 が 6 回、終了 1 が 6 回、終了 2 が 22 回である。全報告で版 2 を確認した。

最初の対象ビルドは `bodyComparison` の `let … | …` が項として構文エラーになり終了 1。 `Id.run do` の中で失敗結果を返す形に直した。局所台本の初回は Python が `zip(..., strict=True)` を受理せず途中終了したため、長さを独立に確認する形に変えて全件を実行した。

### 固定例の作成時の関門

1. 守る契約は、版 2 での正常・返却と各幅の読取り、結果・所有の照合、評価結果と失敗事象の区別、CLI の終了状態である。
2. 返却欄が比較から落ちる、未対応の返却域を Bottom とする、独立入力または別本体の返却域を親の欄へ転記する、期待欄や元の型が欠けても受理する、失敗可能性の逆向きまで比較条件にする、という退行を捕まえる。
3. 基準の区間交換は版 1 で返却区間を比較していない。群 A の版 2 候補の検査は試作の読者であり、L.08a/b の固定例は解析と所属を対象にしている。局所検査は実 CLI の入力欄・返却欄・終了状態に置いた。
4. `intervalDiff analyze|eval INPUT REPORT` を使った。本番の公開範囲や引数の追加はない。作業木に新しい試験ファイルは置いていない。

## 公理依存

`locked env lean -M 12288 --root=<tmp>/audit <tmp>/audit/Benitoite/Interval/Exchange.lean` と `locked env lean -M 12288 --root=<tmp>/audit <tmp>/audit/IntervalDiff/Main.lean` を実行した。変更したモジュールの写しに `#print axioms` を加え、非公開の定義も同じ名前で検査した。両方とも終了 0、待ち 0 秒、実行 1 秒。 `sorryAx` は 0 件である。

```text
'Benitoite.Interval.Exchange.Expected' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.Expected.returnedInteger' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.Expected.returnedWidths' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.requiredProfiles' does not depend on any axioms
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readWidths' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readIndependentExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readContextExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.Exchange.readExpected' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readBodyExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.validateExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readDefinition' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.readInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.Exchange.decodeCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.widthsJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.approximationJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.independentJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.reportedBodyTypes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.reportFlowJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.actualJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.expectedJson' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.differences' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.bodyComparison' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.informative' depends on axioms: [propext]
'_private.Benitoite.Interval.Exchange.0.Benitoite.Interval.Exchange.analyzeInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.Exchange.analyzeCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.evalCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'IntervalDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 差分と引き渡し

`git diff --check` は終了 0。指定された Rust 本体への照合で該当行は 0 であり、`git diff` は終了 0、`grep` は終了 1 だった。

```sh
git diff ba7737448dc0b3674f03206a736ffc47195f5cfc -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

R50.13 には、版 2 の書き出し、埋め込み表層 18 への接続、Python 側の固定入力と報告読者の移行を引き渡す。R50-L.08b が観測した Rust の未対応時の Bottom と `[3, 3]` は、Lean の全値域と比較すると不一致になる。この読者は理由を残して区間を比較する。既存の Rust の観測・VM は L.08b の記録を参照し、この単位での再実行は未実施である。言語の受理・拒否を比較する P1 の新規入力は採取していない。[未対応時の Rust 観測](../r50-l.08b/results.md#rust-の観測)

| 残る工程 | 担当と見込み |
|---|---|
| `ExchangeExamples.lean` の編集範囲の確認と固定例の版移行 | 取りまとめの判断待ち。許可後の変更と単ファイル検査は数分。 |
| 版移行後の既定ビルド、作業末の work、群 D の独立レビュー・処置・受け入れ | 未実施。既定ビルドは増分の実績が失敗まで 2 秒で、全対象の完走の見込みは不明。作業末の work と群 D のレビュー・受け入れは取りまとめ。 |
| Rust の書き出しとの照合、元入力の VM、全比較 | 未実施。R50.13・.14 と取りまとめ。所要は不明。 |
| sandbox の外の試験・別機の実行 | 未実施。取りまとめの指定で実施する。所要は不明。 |

表層の推論・検査の生成元への変更がないため、`generate_certificate_scan.py --check` は未実施である。最大常駐量は計画上の非採取である。

## 一時資料

局所の台本、ログ、移行を試した固定例の大きさと SHA-256 を記録する。

| 一時資料 | バイト | SHA-256 |
|---|---:|---|
| `local.py` | 13098 | `1a82160c4acddff68eb3a6d2511771e1533e918039b8463a3c6a851f47f66dca` |
| `local.log` | 3710 | `77c01f3e6eb9e37bc54ac04a4028cecd922f5ca9b50c07207708bc0a395712fc` |
| `target.log` | 203257 | `e7b97ab8bc21b4cf0658286e65a83a4ab3773cecadc83b6ec58f2cf0b07a41cf` |
| `default.log` | 396705 | `2a1e77d872204cbcb8fc80281af92403dc3aa129f2cbe8fa8c5dc864e1da1b09` |
| `axioms-exchange.log` | 3519 | `ae1727e6d40ca8c6ee00d6170086ff46da97a8d500374ad71a580216a89675d9` |
| `axioms-main.log` | 178 | `ad9a72cf856a37afd4bcb4693a1545a22e5e2cd4b01335b1f1be38def4770c0b` |
| `examples.log` | 34 | `b60fb4ead751e49e8ffcfba39fed9db7d4a9440ad3420206ff42e61bf10dca17` |
| `examples/Benitoite/Interval/ExchangeExamples.lean` | 26115 | `a3b0b528ac378c6118c9c19b24c73360119f910ec570bcb4b684870fe5481182` |

## 固定例の版移行と再検査

取りまとめが固定例の編集を許可したため、[ExchangeExamples.lean](../../../../../formal/Benitoite/Interval/ExchangeExamples.lean) と [test_interval_exchange.py](../../../../../formal/tests/test_interval_exchange.py) の独立固定例を版 2 に移行した。版 2 の正例の版番号だけを 1 に変えた入力は、Lean の固定例と実 CLI の双方で `unsupported interval corpus version` を確認する。Lean の正常・返却の六幅、欄欠け、端点の検査は本番の `readExpected` を使うよう移した。旧版以外の拒否例も維持した。

| 検査 | コマンド | 終了と出力 |
|---|---|---|
| 既定ビルド | `locked build` | 終了 0、`Build completed successfully (2751 jobs).`、`[lake-locked] wait=0s run=2s rc=0`。区間の固定例 50 件の `#guard` を含み、`sorry` の警告は 0 件。 |
| 区間の独立固定例 | `/usr/bin/time -p python3 -B formal/tests/test_interval_exchange.py --output <tmp>/local-final` | 終了 0、`"calls": 145`、`real 4.24`。base・flow・width・range・domain の解析・評価と、版・欠落・停止・不一致の対照が通った。 |
| 旧版と返却の違い | 同じ局所検査の `invalid-version` と `mismatch-returned` | 旧版は終了 2、報告版 2、理由 `unsupported interval corpus version`。返却の対照は終了 1、正常 Bottom、実返却 `[7, 7]`、期待返却 `[8, 8]`、不一致は `["returnedInteger"]`。 |
| 公理依存 | `locked env lean -M 12288 --root=<tmp>/audit <tmp>/audit/<対象ファイル>` | `Exchange.lean`・`ExchangeExamples.lean`・`Main.lean` の写しで確認した。終了はいずれも 0。重複を除いた 34 宣言の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件。 |
| 差分 | `git diff --check`、上記の基準からの Rust 本体の照合 | 空白の検査は終了 0。Rust 本体の該当行は 0。 |

比較件数は base・flow・width・range・domain の順に、`analyze` が 8・10・41・7・108、`eval` が 8・7・41・7・46 である。評価の除外は flow の 3 件と domain の 62 件で、理由も照合した。

固定例に関する test-audit の四項目は次のとおりである。

1. 観察する契約は、版 2 の復号、版 1 の拒否とその理由、返却区間の不一致と CLI の終了状態である。
2. 版の検査が外れると版 1 の対照が失敗する。返却区間を比較しなくなると、正常域の等しい対照が終了 0 になり失敗する。六幅の必須欄を外すと、該当する欄欠けの固定例が失敗する。
3. 旧版の正例と群 A の試作読者は、版 2 の本番読者の必須欄を検査できなかった。既存の欠落・端点の固定例を本番読者へ移し、返却区間の不一致は既存の CLI の固定例に一件加えた。
4. 公開の `readCorpus`・`readExpected` と既存の CLI を使った。本番への差し込み口は加えていない。

追加で確認した宣言の `#print axioms` の出力は次のとおりである。先の出力にある宣言も再検査した。

```text
'Benitoite.Interval.Exchange.Expected.widths' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.Expected.nonIntegerOther' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.sample' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.approximationV2' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.widthFields' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.decodedOutcomes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

これで単位の局所の完了条件を満たした。Rust が出力する corpus と実 VM の比較は、独立固定例とは別に R50.13・.14 で扱う。作業末の work、sandbox の外の試験、別機の実行、全比較、独立レビューと受け入れは未実施である。

再検査の一時資料の大きさと SHA-256 を記録する。

| 一時資料 | バイト | SHA-256 |
|---|---:|---|
| `build.log` | 388719 | `8b5c2eda2a6f6efdf30b74691b853b2217615e4d6b8d8ad099cb8fa5e9b3f63e` |
| `local.log` | 993 | `f99ffaccfc183673a6b39680408d9dd8218f344b6b6a51160f5ff29d12aa0ece` |
| `axioms.log` | 4091 | `ccb3250cae5f11ffb8af252100d401df4e2a3dbecd2952c14c043e9617bd231d` |
| `axioms-widths.log` | 3588 | `685c1c6c21168ed0f34c2ac46d266ec850a824a5cd9df93494ec18e4e6206244` |
| `local-final/profile-manifest.json` | 3361 | `6560e55d943fc72b71f73cabaa1f082b466041bb80992b05cc162472936a2d2a` |
| `local-final/invalid-version.report.json` | 139 | `e3d94501b314c8a5ab1c278279d8551f33121aecb00d5e25b3930386d820c3ee` |
| `local-final/mismatch-returned.report.json` | 27938 | `9de631711bc1ad69e9924568015a377ac784785ddbdd8ad2151cffb1352ae418` |

## 作業末の work（取りまとめ）

基準は `ba7737448dc0b3674f03206a736ffc47195f5cfc`（R50-L.08b）。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base ba7737448dc0b3674f03206a736ffc47195f5cfc` |
| 選んだ単位 | formal_build |
| 終了状態と時間 | 終了 0、`selected checks passed`（ビルドは処置の後の既定のビルドで済んでいた） |
| 記録 | 生のログ 415 バイト、SHA-256 `05a4f68a1e3fb62d0b8c92b3fb6c60c288ad230f090e888692aa87c839cb926a` |

取りまとめの判断で、編集範囲に `ExchangeExamples.lean` と `test_interval_exchange.py` を加えた（固定例を版 2 に移し、版 1 は拒否の対照として残す）。独立のレビューは群 D のレビューで行う。
