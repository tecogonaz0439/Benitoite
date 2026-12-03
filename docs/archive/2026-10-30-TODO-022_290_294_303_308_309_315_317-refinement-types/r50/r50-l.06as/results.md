# R50-L.06as の実装と検査

基準は `0f67e3ba9324073352c5f3a01262cd50668e40d3`（`m014/r50-l.06as`）である。

## 標準本体の準備

束の割り当てと証明書待ちの列は `StandardBodyBundles/Inventory.lean` に置いた。束の検査と交換の準備が同じ列を読む。採取時の鍵の列を `CatalogKeys.lean` に置き、カタログの SHA-256 を Lean の等式で固定した。採取の定義をカタログへ写す生成器が順を保つため、採取時の鍵と正規鍵をこの順で対応させる。束の検査は、現行の採取で得た鍵の順も照合する。

`Exchange/StandardModel.lean` は、正規鍵が指す行の種別、実装の所有者とメンバーの順、受理待ちの有無を照合する。表層と核の参照を辿り、関数、取得関数、実装の依存を揃える。保持済みの核の定義に届いた場合はその署名を引く。表層の束にだけある定義と実装は、見出しを照合した後に検査する材料に加える。利用者の交換に必要な組込みは、束の組込みを補う前の表で照合する。

`checkCanonical_body_material` は、受理した材料内の定義・実装が結合した核のプログラムに同じ鍵で残ることと、そのプログラムが `StandardModel.Includes` を満たし、完成表の静的な七射影が検査器の表と一致することを示す。

## 検査

以下では作業木の根を `<repo>`、一時ディレクトリを `T` と書く。Lean は指定のロック付きの包みで実行し、メモリ上限を 12,288 MiB とした。Rust の採取は指定の共有ビルド領域を使った。常駐メモリは計画上の非採取である。

`cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` は `1 passed; 0 failed`。採取は 1.54 秒、Cargo のビルドは 32.21 秒。550 行の内訳は本体を持つ行が 442、取得関数が 108 で、対象外は 2 行だった。

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,309,569 | `f65744ccf4f5e72a3ee888fb830c5fa3e33339d38adeb71c4664b25c35f599eb` |
| `standard-bodies-builtins.json` | 138,625 | `2945d74fe435721d858ed881c383c55ee6e056436bda230720845bab62f2c35c` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

`lake-locked.sh codex-r50 env lean -M 12288 --run Benitoite/Exchange/standard/Keys.lean T/capture/catalog-capture.json` は終了 0（実行 9 秒）。既存カタログが正規鍵に `Map.replaceValues` を使う一行を採取用の鍵の表に反映し、`standard/generate.py` の出力を現行のカタログと `cmp` で照合した。終了 0。完全な定義列の順と鍵の一意性を確認し、採取時の鍵を `CatalogKeys.lean` に転記した。

### Lean のビルドと公理

`lake-locked.sh codex-r50 build surfaceCheck surfaceCheckAll` は `Build completed successfully (2325 jobs).`。最終の局所ビルドで `CheckInput` のコンパイルは 151 秒だった。 `lake-locked.sh codex-r50 build` は `Build completed successfully (2729 jobs).`、`wait=0s run=11s rc=0`。 `sorry` の使用の警告と `sorryAx` は 0 件だった。

`lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` は `wait=0s run=1s rc=0`。出力は次のとおりである。

```text
'Benitoite.Exchange.StandardBodyBundles.captureKeys_catalog' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.bundles' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodies.functionBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodies.implementationKeys' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodies.select' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_body_material' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.StandardModel.0.Benitoite.Exchange.StandardBodies.index' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardModel.0.Benitoite.Exchange.StandardBodies.references' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardModel.0.Benitoite.Exchange.StandardBodies.collect' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateFunctionBindings' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.implementationKeys' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateImplBindings' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.memberNames' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalSource' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkBundleFunction' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.addBundledBodies' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

### 単独入口の範囲の対照

`python3 -B formal/tests/test_named_exchange.py --entry-exports T/exports` は終了 0。現行基準の Rust で `exports_request_content_as_the_same_record_type_in_declarations_and_signatures`・`export_effect_issuers_and_range`・`export_ranged_method` を採取し、各 `1 passed; 0 failed`。

```text
request-in: 0 {"ok": true}
ranged-valid: 0 {"ok": true}
ranged-rejected: 1 {"ok": false, "error": {"reason": "declared effect range does not cover the inferred range", "path": [0, 0, 1]}}
ranged-method-valid: 0 {"ok": true}
ranged-method-rejected: 1 {"ok": false, "error": {"reason": "declared effect range does not cover the inferred range", "path": [0, 0, 1]}}
```

### 束 1〜8

`lake-locked.sh codex-r50 -d T/native build runBundles` は `Build completed successfully (2333 jobs).`、`wait=30s run=4s rc=0`。実行器は L.06ar と同じ `check`・`Summary.agrees` と既存の負例を使い、束 7 に固定の証明書 2 件を渡した。[束 7 の証明書](../r50-l.06ak/results.md#束-7-の証明書)

`T/native/.lake/build/bin/runBundles <束番号> <input> <builtins> <operators>` は 8 件とも終了 0。`agrees with the bundle file: true` と `negatives as expected: true` は各 8 件だった。

| 束 | 実現 | 受理 | 証明書待ち | 外側の秒数 |
|---|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 149.48 |
| 2 | 72 | 72 | 0 | 144.71 |
| 3 | 68 | 59 | 9 | 138.41 |
| 4 | 75 | 70 | 5 | 73.20 |
| 5 | 54 | 54 | 0 | 205.94 |
| 6 | 70 | 67 | 3 | 186.61 |
| 7 | 76 | 76 | 0 | 103.46 |
| 8 | 71 | 70 | 1 | 99.11 |
| 合計 | 550 | 528 | 22 | |

### 採取時の鍵の順序の負例

採取の入力から対象外の `fn:888` と `fn:889` の二行の順だけを入れ替え、同じ `runBundles 2` へ渡した。受け入れ前に使った束の実行器は終了 0、`agrees with the bundle file: true`。今回の実行器は終了 1、`standard body capture order disagrees with catalog keys` だった。

test-audit の作成時の四つの問いへの答えは次のとおりである。

1. Rust の採取時の鍵を、カタログの同じ行の種別と受理の状態に対応させる順序を守る。
2. 採取器または転記で定義の順が変わると、別の行に証明書待ちの印を割り当てる危険がある。束の検査が順の差を拒否する。
3. 既存の束の検査は鍵と種別、実現・受理の件数を照合する。束の外の対象外の二行は、もとの検査では順を変えても通る。
4. 既存の採取と束の検査を使う。試験専用の引数や本番への差し込み口は要らない。

### `checkCanonical` での束縛の対照

`lake-locked.sh codex-r50 -d T/native build probeBindings` は `Build completed successfully (2317 jobs).`、`wait=0s run=2s rc=0`。実行器は `request-errors` の三文書を `readInputs`・`normalizeV19`・`materialize` へ渡した後、`checkCanonical` で検査した。標準の関数一本の引数名または本体鍵だけを変えた対照も同じ入口に渡した。元の入力の標準本体は準備したプログラムの定義として引けた。終了 0。

```text
request-errors: accepted with 3 checked bodies
changed header: standard function signature disagrees with its body: Benitoite.Network.Http.clientRequest
missing key: unknown standard function body key: Benitoite.Network.Http.clientRequest.missing
```

### manifest の局所照合

基準の二つの manifest の準備拒否は計 25 件で、そのうち今回の標準本体・実装の鍵によるものは 14 件（`named` 1、`programs` 12、`batch3` 1）だった。残りの期待は、並行操作の対象外を示すもの 10 件と、保持済み本体との鍵の衝突 1 件である。単位の依頼にある並行操作の 9 入力とは、基準の manifest にある診断の件数が 1 件異なる。この差の判定は取りまとめへ渡す。

| 入力 | 固定した準備の診断 | 確認 |
|---|---|---|
| `generated-record-property` | `standard body awaits a certificate: Benitoite.Test.Property.integer` | 束 1 の `fn:973` に依る。 `check_named.py` の `check_named` を通じ、単独入口・全件入口で同じ診断を照合した。基準からある脱糖の既知差の件数（期待 5、実際 1）で、この smoke 全体は終了 1。 |
| `batch3/k3/scope` | `standard body awaits a certificate: Benitoite.Scope.checkEndpoint` | 束 6 の `fn:1128` に依る。 `check_batch3.py --rust-dir T/exports/batch3/k3 --report T/batch3-k3.json` は終了 0。`1 inputs, 5 definitions, six entries checked (empty comparisons: ['coverageProgramDiff'])`。表層の準備拒否 1 を照合した。 |
| `old-ip` | `standard body awaits a certificate: Benitoite.Scope.checkEndpoint` | `old-ip.bnt` 自身が `Scope.checkEndpoint` を呼ぶ。束 6 の `fn:1128` に依るため、固定した拒否を維持した。 |

`named-declarations` は `check_named.py` の `check_named` で成功した。 `programs` の 12 件では P1 に従って旧準備拒否の期待を外した。L.06ar で採った一入力ずつの三文書を使用し、`check_named.py` の `run_surface` で 9 件の単独入口の受理を確認した。標準の関数と実装の検査件数は、それぞれの stdlib 文書の参照とカタログの参照閉包から数えた。

全件入口では、分割した corpus の `annotations` を元の各定義の注釈の和で復元して 9 件を再検査した。全て準備の拒否と型の不一致が 0 で、注釈の不一致 `q11Agrees=false` により終了 1 だった。出力の件数を受理に算入していない。

| 入力 | 本体の一致数 | 末尾の match の期待 | 報告 |
|---|---:|---:|---:|
| `testdata/acceptance/process_run.bnt` | 3 | 0 | 1 |
| `testdata/eval/f15_list_functions.bnt` | 5 | 1 | 3 |
| `testdata/eval/list_functions.bnt` | 5 | 1 | 3 |
| `testdata/io/l40-process-commands.bnt` | 4 | 0 | 1 |
| `testdata/io/l40-random-handled.bnt` | 8 | 0 | 1 |
| `testdata/packages/todo-handler` | 8 | 1 | 3 |
| `testdata/stdlib/bytes_l03_contracts.bnt` | 3 | 0 | 1 |
| `testdata/stdlib/l40-collections.bnt` | 13 | 0 | 1 |
| `testdata/stdlib/scope.bnt` | 31 | 0 | 19 |

`testdata/packages/json-pure-depth-array`・`json-pure-depth-object`・`json-pure-same` は、単独の全プログラムの検査を 240 秒で打ち切った。結果は未確定で、受理の期待を維持した。 `json-pure-depth-array` の `fn:569` を選んだ対照は終了 0、`preparationNanos=8826082625`、`checkNanos=[92637708]`。同じ入力の準備を通ることを確認した。

この入力の `main (fn:43)`、`PureJson.Parser.readValue (fn:578)`、取り込んだ `Benitoite.Option.unwrapOr` を `surfaceCheck` で個別に実行し、三本とも終了 0 だった。正規名で準備した後に同じ型付けの判定を定義順に呼ぶ一時実行器 `probeDefinitions` は、先行する 10 定義で成功し、`JsonChecks.Check.compare (fn:584)` の検査中に 120 秒で打ち切った。全プログラムの受理判定は未確定である。

`check_named.py` の全件の集計は未実施である。現行集計の `surfaceChecks` は利用者の入力の定義と実装だけを数える。新しい準備が加えた標準本体の件数を照合する方法は取りまとめの判断を要する。さらに `surfaceCheckAll` は、追加の本体の末尾の match を含めた値を元の corpus の注釈と比較するため、上表の 9 件で終了 1 になる。 `SurfaceCheck/Batch.lean` と `check_named.py` は単位で指定された編集範囲の外である。全件集計の `programReports.surfaceCounts` は基準の値であり、この差分の期待値としては未確定である。


### 範囲の実ソース

`cargo test -p benitoite --test desugar_export export_range_sources -- --nocapture` は `1 passed; 0 failed`。 `python3 -B formal/tests/test_range_sources.py --exports T/exports/range-sources --cli <共有ビルド領域>/debug/benitoite --output T/range-comparison` は終了 0（約 17 分）。

```text
status=passed
surfaceCheck.counts={"matched": 16, "mismatched": 0, "preparationRejected": 1}
groups=16 definitions=18 rejections=8 excluded=8
reportSubset={"inputs": 26, "commands": 50, "status": "passed"}
```

`request-errors` は単独入口と全件入口で終了 0。元のソースの 2 定義に標準の `Http.clientRequest` が加わり、全件入口は `matched=3`、`q11Agrees=true`、`nonTopRanges=3`。実行結果は `InvalidTarget`、`InvalidUrl`、`InvalidTarget` の 3 行だった。照合台本は、元のソースの定義数 2 と、表層で検査する本体の数 3 をそれぞれ固定の期待と比較する。 `old-ip` は証明書待ちの固定の診断を照合した。報告 `summary.json` は 34,445 バイト、SHA-256 は `4eff75329fa525e4c3d720b0f66780779b8ca5606da44d6b1dfbb3c8033faca9`。

## 変更ファイルと差分の照合

| 場所 | ファイル |
|---|---|
| `formal/Benitoite/Exchange/` | `CheckInput.lean`、`StandardModel.lean`（新規） |
| `formal/Benitoite/Exchange/StandardBodyBundles/` | `Bundle1.lean`〜`Bundle8.lean`、`Check.lean`、`Inventory.lean`・`CatalogKeys.lean`（新規） |
| `crates/benitoite/tests/desugar_export/` | `exchange-manifest.json`、`batch3/manifest.json`、`range-sources/expected.json` |
| `formal/tests/` | `test_range_sources.py` |
| `r50/r50-l.06as/` | 本記録（新規） |

`checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation` の言明を、`git show 0f67e3ba9324073352c5f3a01262cd50668e40d3:<ファイル>` から取り出して差分と比較した。四つとも一致した。

```sh
git diff 0f67e3ba9324073352c5f3a01262cd50668e40d3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行（`grep` の終了 1）。Rust の実装差分は 0 行である。clippy・fmt・lib は未実施。 `scripts/check.sh --level work`、別機と sandbox の外での検査、全比較は取りまとめの割り当てのため未実施である。

## 申し送り

| 残る作業 | 受け手と見込み |
|---|---|
| 全件入口の末尾の match の照合と、manifest の標準本体を含む検査件数の照合 | 取りまとめが `SurfaceCheck/Batch.lean` と `check_named.py` の編集範囲を決める。実装・再検査の所要は不明。 |
| `json-pure` 3 入力の全体検査 | 取りまとめが型検査の所要を調べて再実行を割り当てる。各 240 秒まで未確定で、見込みは不明。 |
| `Scope.checkEndpoint`・`Property.integer` を含む証明書待ちの行 | R50-L.07b の証明書の再検査後、同じ manifest と実ソースで再照合する。見込みは不明。 |
| 独立レビューと群 C の受け入れ | 修正後の関係状態で取りまとめが実施する。見込みは不明。 |

## 取りまとめの決定を受けた追記

`SurfaceCheck/Batch.lean` は、標準の宣言を加える前の入力から、利用者の定義と実装の鍵を得る。準備済みのプログラム上の位置を保ち、利用者の本体にだけ末尾の補正と注釈の照合を施す。標準の関数と実装も同じ型付けと必須の判定にかける。報告は標準の成功を `counts.matched` と別に数え、標準の失敗を `counts.mismatched` に加える。 `standardBodies.checked` と `tailNotCompared` は関数または実装を各一件とし、個々の結果には `standardBody: true` を付ける。

`check_named.py` と `check_batch3.py` は、stdlib 文書の正規鍵とカタログの参照の閉包から期待する鍵を求める。準備の拒否は既存どおり manifest の入力と診断に合わせ、その入力には本体の検査件数を要求しない。準備を通った入力では標準本体の名前・種別・件数をすべて照合し、標準の失敗を拒む。利用者の末尾の比較は、準備拒否のある場合も残りの定義の注釈から照合する。 `test_range_sources.py` では `request-errors` の利用者の定義 2 本と標準本体 1 本を固定の期待とした。

`programReports.surfaceCounts` は基準の算術の期待を更新した値である。全件入口の観測値は未取得である。準備で断る期待を除いた 12 件が持つ利用者の検査 173 件を `matched` に加え、51,558 から 51,731 にした。 `preparationFailure` は 23 から 11 になった。 `json-pure` 3 件はこの受理の期待に含まれ、実際の判定は未確定である。

### 既定ビルドと公理

`lake-locked.sh codex-r50 build` は `Build completed successfully (2729 jobs).`、`wait=0s run=4s rc=0`。 `sorry` の使用の警告と `sorryAx` は 0 件。初回は `WalkState` の型推論で失敗した。次の試行では末尾の補正を直接使う既存の `SurfaceCheck.Validation` が型の不一致で失敗したため、同じ補正を呼ぶ `normalize` の署名を保った。

`lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` は `wait=0s run=1s rc=0`。

```text
'SurfaceCheck.Batch.StandardBodyCounts' does not depend on any axioms
'SurfaceCheck.Batch.Report' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.normalize' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.recordStandard' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.userBodies' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.normalizeBodies' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.runV19' depends on axioms: [propext, Classical.choice, Quot.sound]
```

束 1〜8 の再検査は未実施である。追記の変更は全件入口の末尾補正の対象と報告、台本の照合に限る。束が呼ぶ `checkCanonical` と束の検査の手順は前の差分と同じである。

### `JsonChecks.Check.compare` の標本

`surfaceCheck <corpus> <builtins> <stdlib> golden testdata/packages/json-pure-depth-array <report> fn:584` を起動し、プロセスが生きている間に `/usr/bin/sample <pid> 20 -file T/fn584.sample.txt` を実行した。 `sample cannot examine process … for unknown reasons, even though it appears to exist; try running with sudo` と出て失敗した。標本ファイルと主スレッドの上位 15 関数は得られず、L.06at の原因との比較は未実施である。3 件の判定は未確定（性能、L.06at の後に再実行）。

同じ sandbox で起動した `sleep` への `/usr/bin/sample <pid> 1` も同じエラーと終了 255 で失敗した。sandbox の既知の失敗として記録する。

### 全件入口の変更前後の対照

前の差分で注釈の不一致になった programs の 9 入力を、それぞれ一入力の `surfaceCheckAll` で再検査した。 `check_named.py` の `run_surface` と `standard_body_checks` を通し、全件が終了 0、`q11Agrees=true`、準備の拒否と型の不一致は 0。入力に依存する標準の鍵は、検査結果を読む前に stdlib とカタログから求めた。

| 入力 | 利用者の一致 | 標準の検査・末尾照合の対象外 | 利用者の末尾 match・補正 |
|---|---:|---:|---|
| `testdata/acceptance/process_run.bnt` | 1 | 2 | `[0, 0]` |
| `testdata/eval/f15_list_functions.bnt` | 3 | 2 | `[1, 0]` |
| `testdata/eval/list_functions.bnt` | 3 | 2 | `[1, 0]` |
| `testdata/io/l40-process-commands.bnt` | 1 | 3 | `[0, 0]` |
| `testdata/io/l40-random-handled.bnt` | 2 | 6 | `[0, 0]` |
| `testdata/packages/todo-handler` | 6 | 2 | `[1, 0]` |
| `testdata/stdlib/bytes_l03_contracts.bnt` | 1 | 2 | `[0, 0]` |
| `testdata/stdlib/l40-collections.bnt` | 1 | 12 | `[0, 0]` |
| `testdata/stdlib/scope.bnt` | 2 | 29 | `[0, 0]` |

`process_run.bnt` の対照では、入力の `annotations.tailMatch` の末尾 match の期待だけを 1 増やすと `surfaceCheckAll` は終了 1、`q11Agrees=false`。別の対照では報告から `Benitoite.Result.mapError` の標準本体の行だけを取り除くと、Python の照合が `standard body keys: missing` で拒否した。

test-audit の作成時の四つの問いへの答えは次のとおりである。

1. 利用者の注釈との一致と、標準本体を含めた型付け・必須判定の検査を両方守る。
2. 標準の成功を利用者の件数に混ぜる、利用者の注釈の誤りを見落とす、標準本体の検査結果を落とすと検出する。
3. 前の検査は利用者と標準の末尾 match を合わせて数えていた。独立の stdlib 文書から標準の鍵を照らす検査もなかった。
4. 実入口と manifest の台本を通す。一時の対照を作るための本番の差し込み口は不要である。

### programs の全件照合

既定のテスト用ビルドによる採取は 1,195 秒で打ち切った（終了 124）。

最適化したテスト用ビルドは `CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test --offline -p benitoite --test desugar_export --no-run` で作った。終了 0、2 分 19 秒。 `export_desugar_corpus --exact --ignored --nocapture` は `1 passed; 0 failed`、308.14 秒。書き出しの数は `1414 exported, 0 out of scope, 418 excluded (check error); 1832 inputs`。 `export_independent_program_exchange` は 1 件終了 0。

| 文書 | バイト数 | SHA-256 |
|---|---:|---|
| `named-programs-corpus.json` | 349,569,750 | `e0345f6ccb6bc7539f6615453b3f17ac2da0a6b31eb20f14f86ff4a53d14dc23` |
| `named-programs-builtins.json` | 6,149,343 | `619ddcef28cdc295ce2a3b2410aee2ec5352303b543174838ba7135bce948f61` |
| `named-programs-stdlib.json` | 31,597,559 | `4e8ade8fdffbe8e03a83804f4af37f92cba83d49aba21741aa78e7ddd307a729` |
| `named-programs-coverage.json` | 10,925,334 | `760ce49b9ee01e3b7f87328f54862ce746acee1c3fd717eddd488a6404b1cd53` |

`runpy.run_path("crates/benitoite/tests/desugar_export/check_named.py")` の `check_programs` を全件の出力と現行 manifest に対し実行した。終了 1、`AssertionError: general program routing`。manifest は golden 792 件と random 1,000 件、採取は golden 832 件と random 1,000 件だった。追加の 40 件には `testdata/eval/range-selection-waits.bnt` と `testdata/external/refinement-ok` がある。manifest の入力の欠落・採取の重複ともに 0 件。全件集計まで進まなかった。

同じ採取の三文書で `surfaceCheckAll <corpus> <builtins> <stdlib> <report>` を直接実行した。終了 2、`surfaceCheckAll: unknown builtin catalog key: Task.all`。文書を読む段で停止したため、全件入口の観測値は得られなかった。上記の `surfaceCounts` は引き続き算術の期待である。

### batch3 と単独入口の再検査

`python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir T/exports/batch3/<組> --report T/<組>.json` を各組で実行した。 `k3`・`t3`・`m1`・`blocks`・`g2` は終了 0。 `k4` と `g3` は単独入口の準備が保持済みの標準の取得関数 10 鍵との衝突で拒否し、manifest の拒否の期待との不一致で終了 1。この診断は `surfaceCheck` からも出ており、全件入口の集計より前である。 `b3` は全件入口が台本の 60 秒で打ち切られ、台本は終了 1。その後に全件入口だけを実行した対照は約 65 秒で終了 0、`matched=47`、標準の検査と末尾照合の対象外は各 8、`q11Agrees=true`。stdlib 文書から得た標準本体の鍵も一致した。台本の打ち切りは成功に含めていない。

`python3 -B formal/tests/test_named_exchange.py --entry-exports T/exports` は終了 0。正例 3 件の終了 0 と、範囲被覆不足の負例 2 件の終了 1、位置 `[0,0,1]` を照合した。

### 範囲の実ソースの再検査

`python3 -B formal/tests/test_range_sources.py --exports T/exports/range-sources --cli <共有ビルド領域>/debug/benitoite --output T/range` は終了 0、1,021.5 秒。 `status=passed`、`matched=16`、`mismatched=0`、`preparationRejected=1`。利用者の定義 18 件、拒否 8 件、除外 8 件、診断の部分集合 26 入力・50 コマンドを照合した。 `request-errors` の全件入口は `matched=2`、`standardBodies={"checked":1,"tailNotCompared":1}`、`q11Agrees=true`。 `old-ip` の準備拒否は固定した `Scope.checkEndpoint` の証明書待ちである。報告は 34,450 バイト、SHA-256 は `732fa3df214a4e3743835af73a3107456cbd407f6b66a5de46cb90700ddfff27`。

### 追記の残件

| 残る確認 | 状態と見込み |
|---|---|
| programs の全件照合 | manifest の入力 40 件分の差と、全件入口が文書の読込段階で断る `Task.all` が残る。照合対象の決定と再実行の見込みは不明。 |
| `json-pure` 3 件の受理、`fn:584` の標本 | 未確定（性能、L.06at の後に再実行）。標本の採取は sandbox の外の実行待ち。所要は不明。 |
| 独立レビューと受け入れ | 単位の実装および再検査の結果と、全件照合の残件を取りまとめへ渡す。見込みは不明。 |

## 基準との対照と全件照合の残件

### batch3 の `k4` と `g3`

`df -h /` の空きは 62 GiB だった。 `git archive 0f67e3ba9 formal | tar -x -C T` で基準のソースを作業木の外に展開し、`cp -cR formal/.lake T/formal/.lake` でビルドの写しを作った。指定の `LAKE_LOCK_DIR` と `lake-locked.sh codex-r50 -d T/formal build surfaceCheck surfaceCheckAll` で、基準の `Benitoite.Exchange.CheckInput` と両入口を作り直した。出力は `Build completed successfully (2317 jobs).` と `wait=0s run=163s rc=0`。 `sorry` の使用の警告は 0 件だった。

`export_batch3_range`・`export_batch4_checked_lists`・`export_batch3_builders` を前節の最適化した Rust テスト実行ファイルで採取した。出力は `3 passed; 0 failed`。各組について、基準と現行の実行ファイルに同じ三文書を渡した。

```text
surfaceCheck <corpus> <builtins> <stdlib> golden <入力名> <report>
surfaceCheckAll <corpus> <builtins> <stdlib> <report>
```

| 組・入力 | 入口 | 基準 `0f67e3ba9` | 現行 |
|---|---|---|---|
| `k4`・`range` | `surfaceCheck` | 終了 2、標準取得関数 10 鍵の衝突 | 終了 2、同じ衝突 |
| `k4`・`range` | `surfaceCheckAll` | 終了 2、`preparationFailure=1`、標準取得関数 10 鍵の衝突 | 終了 2、`preparationFailure=1`、同じ衝突 |
| `g3`・`checked-lists` | `surfaceCheck` | 終了 2、`unknown standard function body key: Benitoite.Result.mapError` | 終了 2、標準取得関数 10 鍵の衝突 |
| `g3`・`checked-lists` | `surfaceCheckAll` | 終了 2、`preparationFailure=1`、`unknown standard function body key: Benitoite.Result.mapError` | 終了 2、`preparationFailure=1`、標準取得関数 10 鍵の衝突 |

単独入口では標準エラーの `surfaceCheck: ` に続き、全件入口では `preparationErrors[0].reason` に次の診断が出た。

```text
program definition key overlaps a standard body key, an internal name or a public collision name: ["Benitoite.Range.CheckedInteger.minimum","Benitoite.Range.CheckedInteger.maximum","Benitoite.Range.CheckedInteger.value","Benitoite.Range.CheckedLength.minimum","Benitoite.Range.CheckedLength.maximum","Benitoite.Range.CheckedLength.length","Benitoite.Range.CheckedLength.values","Benitoite.Range.CheckedIndex.values","Benitoite.Range.CheckedIndex.index","Benitoite.Range.CheckedIndex.element"]
```

各組の三文書の SHA-256 は基準と現行の両方の実行で一致した。

| 組 | 文書 | SHA-256 |
|---|---|---|
| `k4` | `corpus.json` | `85064573836f2410566ba1cc74aecedb84669a0a1566a43944da8dd9d1a29dde` |
| `k4` | `builtins.json` | `f09aecee464191badbe30df45d3b259613c0b698b6202ce4c4aa6e23f3365064` |
| `k4` | `stdlib.json` | `cc2b88eaaf08cd7f3da35c13b01ac070892473299a6148e913eb43fcb5d8f8db` |
| `g3` | `corpus.json` | `77164daa390790f58cd8da3754fa4c51608dc6e6bc0518b50bd67c48553ba1ea` |
| `g3` | `builtins.json` | `1a11520c3ce6beeab175e0cba99638501dc8916278d1dda9ee716c4ea98bd4fc` |
| `g3` | `stdlib.json` | `dad9d9aa9862c46e0b90b11c948742a9cc3b227710eca3e5c64c68d0b96c3452` |

`g3` の stdlib 文書には上記の取得関数 10 鍵がすべて含まれる。基準は `KeysSeparate` の検査に進む前に `Result.mapError` の標準本体を引けずに止まる。現行は束の `Result.mapError` を引けるため、次に取得関数の衝突が現れる。基準側で `lake-locked.sh codex-r50 -d T/formal env lean -M 12288 T/RetainedAccessors.lean` を実行し、`(StandardModel.program []).defs` を 10 鍵で引いた。10 件の `isSome` がすべて `true` で、`wait=30s run=1s rc=0` だった。基準の `k4` で再現した衝突は、L.06ar の [`opaque-wrapper-key` の処置](../r50-l.06ar/results.md) と同じ種類である。

`k4` と `g3` はいずれも処理系で受理した入力である。両組の manifest の受理の期待を維持した。この衝突は R50.05 の取得関数と R50.15 の標準本体との接続へ申し送り、単位の完了判定を保留する。

### batch3 の `b3` の所要

現行の両入口に `b3` の同じ三文書を渡し、プロセス起動から終了までを単調時計で計った。単独入口は `golden` の各入力で一回ずつ、全件入口は一回実行した。一部の単独入口の計測は基準版のビルドまたは入口の実行と重なった。右列は起動を約 6〜7 秒と見積もり、所要からその幅を引いた値である。

| 入口 | 入力 | 所要（秒） | 起動の見積もりを引いた所要（秒） |
|---|---|---:|---:|
| `surfaceCheck` | `higher-order` | 9.62 | 2.62–3.62 |
| `surfaceCheck` | `super-paths` | 9.88 | 2.88–3.88 |
| `surfaceCheck` | `failure` | 9.72 | 2.72–3.72 |
| `surfaceCheck` | `binary-minimal` | 10.03 | 3.03–4.03 |
| `surfaceCheck` | `result` | 23.27 | 16.27–17.27 |
| `surfaceCheck` | `user-result` | 15.34 | 8.34–9.34 |
| `surfaceCheck` | `builders` | 8.92 | 1.92–2.92 |
| `surfaceCheck` | `numbering` | 10.67 | 3.67–4.67 |
| `surfaceCheck` | `control` | 11.90 | 4.90–5.90 |
| `surfaceCheckAll` | 9 入力 | 61.71 | 54.71–55.71 |

個別の計測はすべて終了 0。全件入口の報告は `matched=47`、`mismatched=0`、`preparationFailure=0`、`standardBodies={"checked":8,"tailNotCompared":8}`、`q11Agrees=true`。前節の直接実行は 65.4 秒だった。台本の 60 秒の上限は維持し、前節の打ち切りは成功に数えない。性能は R50-L.06at へ渡す。

### programs の 40 入力と対象外の並行操作

前節の採取 1,832 入力のうち、manifest にない 40 件はすべて golden である。Rust の `export_desugar_corpus` が呼ぶ `discover` と同じ規則で `crates/benitoite/testdata` を列挙し、manifest の `programs` の golden 名と照合した。列挙は 832 件、manifest は 792 件、manifest にしかない入力は 0 件。random は前節の採取でも manifest でも 1,000 件だった。基準との `testdata` の差分はない。表の入力名は `crates/benitoite/` からの相対パスである。

各行に `git log --diff-filter=A --reverse --format=%H -- crates/benitoite/<入力>` を実行し、出力のコミットを記した。ディレクトリの 3 件は隣接する `.mode` に対しても同じコマンドを実行し、同じコミットを確認した。

| golden の入力 | 追加コミット |
|---|---|
| `testdata/eval/range-selection-waits.bnt` | `003e8a596160d70b93f93d67c02ced4eb4f3615b` |
| `testdata/eval/tester-outside-refinement.bnt` | `314247f1cf0bc387879268d998237e626eb8ff7c` |
| `testdata/external/refinement-field-failure` | `40bd98a2ebf8c699aadd086e6f57ec2165a1c2d6` |
| `testdata/external/refinement-ok` | `40bd98a2ebf8c699aadd086e6f57ec2165a1c2d6` |
| `testdata/external/refinement-outer-failure` | `40bd98a2ebf8c699aadd086e6f57ec2165a1c2d6` |
| `testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt` | `4f3a8f3c6932b865ad11070b1607494951376fef` |
| `testdata/names/refinement-annotation-invisible-name.bnt` | `7a59cec537eddbfdeaeb4bf271393bc84947724c` |
| `testdata/names/refinement-det-l06-later-parameter.bnt` | `da986a526e4f4d1b0f69a6589e33edd3ad52600c` |
| `testdata/names/refinement-r1-binder-reuses-parameter.bnt` | `da986a526e4f4d1b0f69a6589e33edd3ad52600c` |
| `testdata/names/refinement-r10-later-field-rejected.bnt` | `91cf821c2ac3bf9efcb3636efd8b8c58b4aed0a2` |
| `testdata/names/refinement-r5-range-parameter-on-data-rejected.bnt` | `4a70a1917dfc359d732b2c7c33679b1ba0008f92` |
| `testdata/names/refinement-r9a-tester-name-collision.bnt` | `60a254fc52e3a9e775c5ec5a3f6d5ec12bca7858` |
| `testdata/patterns/refined_initial_domain_run.bnt` | `97b7a534b43219308e6671cee3b4fd2bdd60f518` |
| `testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt` | `dc3f689e4835179e091ff654232972c7194b0a89` |
| `testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s1-brace-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s2-binder-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s3-predicate-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s4-deciders-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s5-record-refinement-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s6-value-parameters-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s7-value-arguments-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/syntax/refinement-syntax-s9-range-uses-accepted.bnt` | `1de3b3cdc2851ae6a5f3929ea186322a866796af` |
| `testdata/types/operator_result_bindings_run.bnt` | `47567af87417687468a4bcdb66855eca0aa9b33c` |
| `testdata/types/refine-context-undetermined.bnt` | `1b6b289b3fdf920aba8d41e7d002ff7b712130b1` |
| `testdata/types/refinement-alias-type-argument-capture.bnt` | `a9de89f373fe4b4bf724f6f6c3054127e6829f58` |
| `testdata/types/refinement-div-product-accepted.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-div-product-rejected.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-nested-measure-accepted.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-nested-measure-rejected.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-pending-obligation.bnt` | `485b61306e75a54d54b2897369ddb07be6c6723c` |
| `testdata/types/refinement-unknown-function-accepted.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-unknown-function-rejected.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-width-implicit-accepted.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |
| `testdata/types/refinement-width-implicit-rejected.bnt` | `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b` |

`formal/Benitoite/Exchange/standard/catalog.json` の `outside` と `formal/Benitoite/Release/Refinement/StandardModelNameLists.lean` の `StandardModel.outsideNames` は、ともに `Task.all`・`Task.allOk`・`Task.race`・`Task.withTimeout`・`Task.await`・`TaskGroup.open`・`TaskGroup.spawn` の 7 鍵を同じ順序で持つ。対象外の一覧への `Task.all` の追加は不要である。

`V19.standardDocument` は二つの一覧の一致を検査し、対象外の鍵を Lean の検査に使う `Catalog.primitives` から除く。 `V19.StandardDocument.readInputs` は全件の入力を配る前に `readBuiltins` を呼ぶ。このとき `Task.all` の参照があると鍵が引けず、前節の全件実行では `unknown builtin catalog key: Task.all` と終了 2 が出た。設計者の決定 (d) に従い、これらの並行操作を使う入力は P1 の範囲外である。全件入口で入力ごとに範囲外と数えて残りの集計を続ける作業と、manifest の入力集合の照合は R50.08・R50.15 と取りまとめへ渡す。 `programReports.surfaceCounts` の全件入口での観測は未取得である。

`fn:584` の標本は取りまとめが sandbox の外で採取する。この追試では未実施である。

## 標準取得関数の二重登録の解消

取りまとめの判断に従い、保持済みの核の鍵との衝突をこの単位で直した。前節の衝突は `importedAccessors` が標準参照から形成する取得関数と、同じ鍵で `StandardModel.program` が保持する取得関数との二重登録だった。 `opaque-wrapper-key` の利用者の定義の鍵は `fn:43` である。[L.06ar の所見と探り](../r50-l.06ar/results.md#再開後の-manifest-の処置)

### 衝突した 10 鍵の束縛

`lake-locked.sh codex-r50 env lean -M 12288 --run T/Accessors.lean` で、標準の構成子表の取得の行から `accessorDecl` を形成し、保持済みの `StandardModel.program` の本体から構成子と束縛位置を読んだ。終了 0、`wait=120s run=1s rc=0`。10 行すべてで構成子・欄番号・引数と結果の型が一致し、効果は双方とも空だった。

表の構成子名と型名は接頭辞 `Benitoite.Range.` を省いた。欄番号は 0 起算である。 `T0` は先頭の値型パラメータ、`#0` は篩の結果値、`value[k]` は引数の値の欄 `k` の観測である。

| 鍵 | 取り込み側の構成子・欄 | 取り込み側の型 | 保持側の構成子・欄 | 保持側の型 |
|---|---|---|---|---|
| `Benitoite.Range.CheckedInteger.minimum` | `CheckedInteger` / 0 | `CheckedInteger → Integer{#0=value[0]}` | `CheckedInteger` / 0 | `CheckedInteger → Integer{#0=value[0]}` |
| `Benitoite.Range.CheckedInteger.maximum` | `CheckedInteger` / 1 | `CheckedInteger → Integer{#0=value[1]}` | `CheckedInteger` / 1 | `CheckedInteger → Integer{#0=value[1]}` |
| `Benitoite.Range.CheckedInteger.value` | `CheckedInteger` / 2 | `CheckedInteger → Integer{#0=value[2]}` | `CheckedInteger` / 2 | `CheckedInteger → Integer{#0=value[2]}` |
| `Benitoite.Range.CheckedLength.minimum` | `CheckedLength` / 0 | `CheckedLength[T0] → Integer{#0=value[0]}` | `CheckedLength` / 0 | `CheckedLength[T0] → Integer{#0=value[0]}` |
| `Benitoite.Range.CheckedLength.maximum` | `CheckedLength` / 1 | `CheckedLength[T0] → Integer{#0=value[1]}` | `CheckedLength` / 1 | `CheckedLength[T0] → Integer{#0=value[1]}` |
| `Benitoite.Range.CheckedLength.length` | `CheckedLength` / 2 | `CheckedLength[T0] → Integer{#0=value[2]}` | `CheckedLength` / 2 | `CheckedLength[T0] → Integer{#0=value[2]}` |
| `Benitoite.Range.CheckedLength.values` | `CheckedLength` / 3 | `CheckedLength[T0] → List[T0]{len(#0)=len(value[3])}` | `CheckedLength` / 3 | `CheckedLength[T0] → List[T0]{len(#0)=len(value[3])}` |
| `Benitoite.Range.CheckedIndex.values` | `CheckedIndex` / 0 | `CheckedIndex[T0] → List[T0]{len(#0)=len(value[0])}` | `CheckedIndex` / 0 | `CheckedIndex[T0] → List[T0]{len(#0)=len(value[0])}` |
| `Benitoite.Range.CheckedIndex.index` | `CheckedIndex` / 1 | `CheckedIndex[T0] → Integer{#0=value[1]}` | `CheckedIndex` / 1 | `CheckedIndex[T0] → Integer{#0=value[1]}` |
| `Benitoite.Range.CheckedIndex.element` | `CheckedIndex` / 2 | `CheckedIndex[T0] → T0` | `CheckedIndex` / 2 | `CheckedIndex[T0] → T0` |

### 準備と分離の証明

`formal/Benitoite/Exchange/CheckInput.lean` の `splitStandardAccessors` は、保持済みの鍵について標準の構成子を引き、欄番号が範囲内であることを確かめる。 `matchesAccessorBody` は引数 0 を照合する一腕の本体を読み、構成子、欄数、指定欄だけが束縛されること、ガードがなくその値を返すことを比較する。署名は `accessorDecl` で形成し、`checkStandardFunction` が名前、引数型、結果型と効果を含む依存列、型・効果・範囲パラメータを照合して `StandardAgrees` の証拠を返す。一致した本体の取り込み側の行は生成用の `accessors` に加えず、署名を `trustedFuns` に渡す。保持済みの鍵に異なる束縛があれば準備を拒否する。保持表にない取得は従来の生成と検査に渡す。

`k4` の三文書を実入口と同じ正規化・材料化の後に `prepareCanonical` に渡した。 `lake-locked.sh codex-r50 env lean -M 12288 --run T/PreparedAccessors.lean <corpus> <builtins> <stdlib>` は終了 0、`wait=0s run=10s rc=0`。10 鍵の宣言は `trustedFuns` に各一行であり、`program.accessors` は各鍵で空、`input.D.funs` は各鍵で署名を引けた。

利用者の定義・取得・判定関数は `programKeys` に残る。 `desugar_defs_key` が脱糖後の全定義をこの三つの出どころに分け、`parts_separate` がその所属から `SeparateKey` を得る。 `prepareCanonical_realizes` は `StandardAgrees` を使って、取り込み側が供給した宣言の実現を保持済みの本体で示す。 `SeparateKey`・`programKeys`・`KeysSeparate`・`overlappingProgramKeys`・`desugar_defs_key`・`parts_separate` の定義・証明を基準と照合して一致した。実入口の四定理（`checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation`）の言明も基準と一致した。

`lake-locked.sh codex-r50 build` は `Build completed successfully (2729 jobs).`、`wait=0s run=169s rc=0`。 `sorry` の使用の警告と `sorryAx` は 0 件だった。最初の試行で型変数の構成子の名前の曖昧さを解消した。準備関数の証明のカーネル検査がメモリ上限に達したため、署名を集める処理を `prepareTrustedFunctions` へ、既存の型引数の許容についての証明を `preparedAdmitsStable` へ移し、同じ上限でビルドした。

`lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` は `wait=0s run=1s rc=0`。 `#print axioms` の結果は次のとおりである。

| 宣言 | 依存する公理 |
|---|---|
| `matchesAccessorBody`、`TrustedFunction` | `propext` |
| `splitStandardAccessors`、`prepareTrustedFunctions`、`prepareCheckedParts`、`preparedAdmitsStable` | `propext`、`Classical.choice`、`Quot.sound` |
| `SeparateKey`、`KeysSeparate`、`desugar_defs_key`、`parts_separate` | `propext`、`Classical.choice`、`Quot.sound` |
| `programKeys` | なし |
| `prepareCanonical`、`prepareCanonical_realizes`、`checkCanonical`、実入口の四定理 | `propext`、`Classical.choice`、`Quot.sound` |

### 二種類の衝突の固定例

- `CheckInput.lean` の `#guard` は `Benitoite.Range.CheckedInteger.minimum` に同じ構成子の第二欄（番号 1）を渡し、`standard accessor binding disagrees with its body: Benitoite.Range.CheckedInteger.minimum` を要求する。第一欄と第二欄の基の型はともに `Integer` であり、範囲外の欄を渡す試験ではない。固定例は既定ビルドで通った。
- `crates/benitoite/tests/desugar_export/check_batch3.py` の `k4` では利用者の通常定義の鍵を標準取得の交換上の鍵 `fn:541` に置き換えた。単独入口の終了 2 と `surfaceCheck: input declaration overlaps standard key: fn:541` を修正前後で確認した。修正後の台本は `range: user definition overlaps a standard accessor: fn:541` を出した。同じ変異を全件入口にも渡し、終了 2、`preparationFailure=1`、同じ診断を得た。

test-audit の作成時の四つの問いへの答えは以下である。

1. 標準の同じ鍵でも別の欄は併合できず、利用者の通常定義は標準の取得の鍵を占有できない。
2. 鍵や欄の基の型だけで併合した場合と、標準取得の鍵に利用者の定義を通した場合を検出する。
3. 既存の正例と型の検査だけでは、同じ型の別の欄や、通常定義と標準参照が同じ交換上の鍵を持つときの拒否を確かめられない。欄の指定は標準の構成子表から形成されるため、別の欄を渡す試験はその後の内部の照合に置いた。
4. 欄番号の固定例は同じ Lean モジュールで本番の関数を直接検査する。通常定義の固定例は既存の CLI を使う。どちらにも試験用の公開口はない。

### 3 入力の単独入口と全件入口

再採取した `k4`・`g3` と、programs から選んだ `opaque-wrapper-key` の各三文書を、単独入口と全件入口に渡した。全件入口には入力一件分の末尾 match の注釈を添えた。各入力で両入口が準備を通過した。 `surfaceCheckAll` は全入力で `preparationFailure=0`、`q11Agrees=true` だった。次に出た診断はすべて `type or certificate check failed` である。

| 入力 | `surfaceCheck` | `surfaceCheckAll` |
|---|---|---|
| `k4` / `range` | 終了 1、`recheck (fn:48)` `[0,5,1]` | 終了 1、一致 5 件、不一致 2 件。`recheck (fn:48)` `[0,5,1]`、`checkedValue (fn:49)` `[0,6,1]`。 |
| `g3` / `checked-lists` | 終了 1、`lengthSummary (fn:44)` `[0,1,1]` | 終了 1、一致 5 件、不一致 3 件。`lengthSummary (fn:44)` `[0,1,1]`、`indexSummary (fn:46)` `[0,3,1]`、`main (fn:50)` `[0,7,1]`。 |
| `testdata/test/opaque-wrapper-key.bnt` | 終了 1、`structuralKeys (fn:43)` `[0,0,1]` | 終了 1、一致 0 件、不一致 1 件。`structuralKeys (fn:43)` `[0,0,1]`。 |

`g3` の全件入口では、束から取り込んだ標準本体 4 件をすべて検査し、末尾 match の照合の対象外も 4 件だった。 `k4` と `opaque-wrapper-key` はともに 0 件だった。両入口で本体の受理に至った入力は 0 件であり、今回の修正では manifest を編集していない。 `opaque-wrapper-key` に記録済みの準備拒否と現在の本体検査の結果は一致しない。上表の拒否の内訳は後続の型・証明書の検査へ渡す。


### manifest と範囲の再検査

- `check_named.py` の `check_programs` を再採取した corpus と manifest に実行した。採取 `export_desugar_corpus --exact --ignored --nocapture` は終了 0、302.21 秒で、`1414 exported, 0 out of scope, 418 excluded (check error); 1832 inputs` だった。照合は前節と同じ 40 件の入力差で終了 1、`AssertionError: general program routing`。同じ三文書を直接 `surfaceCheckAll` に渡すと、終了 2、40.26 秒で `unknown builtin catalog key: Task.all` が出た。全件の `surfaceCounts` は未取得。
- 同じ台本の `check_named` を manifest の `named` 9 件に実行した。 `named-types`・`named-declarations`・`named-calls`・`named-static-calls`・`named-positional-holes`・`named-annotation-only`・`independent-program`・`extensible-package` の 8 件は終了 0。 `generated-record-property` は既知の脱糖差が golden 1 入力・1 定義で、manifest の期待と一致せず終了 1。これは L.06ar の基準と同じ件数である。[L.06ar の再検査](../r50-l.06ar/results.md)
- `python3 -B formal/tests/test_named_exchange.py --entry-exports T/exports` は終了 0、63.07 秒。 `request-in`・`ranged-valid`・`ranged-method-valid` は終了 0。 `ranged-rejected`・`ranged-method-rejected` は終了 1、`declared effect range does not cover the inferred range`、位置 `[0,0,1]`。
- 束 1〜8 の再集計は未実施。束の試験器が `prepareCanonical` と `checkCanonical` に渡す `StdlibInput` は `accessorKeys=[]` で、依存の関数も核の鍵で渡す。今回の照合はその入力で空の列を返す。束の本体と判定は変わらず、前節で確認した実現 550・受理 528・証明書待ち 22 を参照する。

`python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir T/exports/batch3/<組> --report T/batch-results/<組>.json` は全 8 組を実行した。 `b3` の打ち切りは既知であり、成功に数えていない。

| 組 | 台本の終了 | 所要（秒） | 結果 |
|---|---:|---:|---|
| `k4` | 1 | 35.64 | 単独入口が終了 1。manifest の受理と不一致。 |
| `g3` | 1 | 28.06 | 単独入口が終了 1。manifest の受理と不一致。 |
| `k3` | 0 | 26.13 | `Scope.checkEndpoint` の証明書待ちによる準備の拒否が manifest と一致。プログラム網羅性は既存の空比較。 |
| `t3` | 0 | 62.34 | 六入口と manifest が一致。 |
| `m1` | 0 | 103.65 | 六入口と manifest が一致。 |
| `blocks` | 0 | 48.09 | 六入口と manifest が一致。 |
| `g2` | 0 | 51.57 | 六入口と manifest が一致。 |
| `b3` | 1 | 185.34 | 全件入口の 60 秒で `subprocess.TimeoutExpired`。 |

`python3 -B formal/tests/test_range_sources.py --exports T/exports/range-sources --cli <共有ビルド領域>/debug/benitoite --output T/range` は終了 0、939.20 秒。 `status=passed`、`matched=16`、`mismatched=0`、`preparationRejected=1`。利用者の定義 18 件、拒否 8 件、除外 8 件と診断の部分集合 26 入力・50 コマンドを照合した。 `request-errors` は両入口で受理し、全件入口は利用者の定義 2 件と標準本体 1 件を検査した。 `old-ip` は `standard body awaits a certificate: Benitoite.Scope.checkEndpoint` で準備を拒否した。報告は 34,443 バイト、SHA-256 は `91037464fcb6673598cea876ace7f928f03229718b0ba701238a1bb1f1c6ae23`。

今回編集したファイルは `CheckInput.lean`、`check_batch3.py`、本記録である。 `git diff --check` は終了 0。基準からの `crates/benitoite/src` の差分を、前節と同じ `unwrap`・`expect`・整数への変換の式で検索した。出力 0 行（`grep` の終了 1）。

## レビューの処置

独立レビューの判定は「条件付きで可」（重 0・中 4・軽 4）だった。[RV-R50-L.06as](../../reviews/RV-R50-L.06as.md)

### 中-1 manifest の受理の期待

`testdata/test/opaque-wrapper-key.bnt` は処理系が受理するので、P1 に従って `preparationRejected` を外した。単独と全件の入口の観測は準備の拒否 0 件、本体検査の拒否 1 件である。この本体の拒否は受理の期待との不一致として残る。

`programReports.surfaceCounts` は全件入口で観測した値ではなく、manifest の算術の期待である。入力ごとの `surfaceChecks` は計 51,762 件。準備拒否の期待を外した一入力の検査 1 件を加え、`matched` は 51,731 から 51,732 となる。残る 10 入力に対応する準備拒否の期待は `preparationFailure: 10` とした。残る 10 入力の `surfaceChecks` は計 20 件であり、51,762 − 20 − 1（`q11`）− 8（`outOfScope`）− 1（`mismatched`）= 51,732 となる。batch3 の `k4` と `g3` は処理系が受理する定義 7 件と 8 件の受理を期待する。全件入口で観測した利用者の一致は各 5 件であり、残る 2 件と 3 件は期待との不一致である。

### 中-2 本体の拒否の切り分け

`lake-locked.sh codex-r50 env lean -M 12288 --run T/ReviewProbe.lean <corpus> <builtins> <stdlib> <関数の鍵…>` を 3 入力に実行した。実入口と同じ正規化・材料化・準備を通し、各関数の view、証明の上限、依存列の文脈で、`CheckDeclarations.checkDef` の拒否を再現した。次に `CheckInfer.inferBlockExpected` と `Check.checkBlockAt` を同じ引数で呼び、`CheckDiagnostics.guideQueries` が収集した候補を `checkAccounted` に渡した。コマンドはすべて終了 0 で、`k4` は 15 秒、`g3` は 101 秒、`opaque-wrapper-key` は 100 秒だった。

全 6 定義で推論は成功し、再検査は失敗した。入力文書の `logicCertificates` は 3 入力とも空だった。拒否した 44 候補は `ProofStop.malformed` で、すべて篩の連言の義務だった。各目標の連言の項を分解し、前提の連言を分解した列に全項が含まれることも確認した。証明書を要しない拒否はこの診断で観測されなかった。

| 入力 | 定義 | 本体の位置 | 証明済みの候補 | `malformed` | 拒否した篩の義務 |
|---|---|---|---:|---:|---|
| `k4` | `recheck (fn:48)` | `[0,5,1]` | 0 | 6 | `CheckedInteger` の下限 ≤ 値 ≤ 上限 |
| `k4` | `checkedValue (fn:49)` | `[0,6,1]` | 2 | 2 | `Result.Ok` の欄から取り出した `CheckedInteger` の下限 ≤ 値 ≤ 上限 |
| `g3` | `lengthSummary (fn:44)` | `[0,1,1]` | 0 | 8 | `CheckedLength` の長さとリストの長さの等式、下限 ≤ 長さ ≤ 上限 |
| `g3` | `indexSummary (fn:46)` | `[0,3,1]` | 0 | 6 | `CheckedIndex` の 0 ≤ 添字 < リストの長さ |
| `g3` | `main (fn:50)` | `[0,7,1]` | 23 | 4 | `CheckedLength` と `CheckedIndex` の篩が各 2 件 |
| `opaque-wrapper-key` | `structuralKeys (fn:43)` | `[0,0,1]` | 37 | 18 | `CheckedLength` の篩 10 件、`CheckedIndex` の篩 8 件 |

`CheckInfer.logicProof` は入力に証明書の指定が無いときに候補を生成する。今回は生成された候補を `checkAccounted` が `malformed` として拒否し、実入口は `type or certificate check failed` を返した。各問い合わせの位置は、上表の本体の位置に次の列を加え、さらに末尾に `1` または `3` を加えたものだった。各列につき両方の位置で拒否を確認した。

| 定義 | 問い合わせの位置の末尾 `1`・`3` を除いた部分 |
|---|---|
| `fn:48` | `0.0.0.0`、`0.0.0.1.0`、`0.0.0.1.1.0` |
| `fn:49` | `0.0.1.0.0.0.0` |
| `fn:44` | `0.0.0.0.0`、`0.0.0.0.1`、`0.0.0.1`、`0.0.1.0.0` |
| `fn:46` | `0.0.0.0`、`0.0.0.1.0.0`、`0.0.1` |
| `fn:50` | `1.1.1.1.1.0.0.0.0.0`、`1.1.1.1.1.0.0.0.1.0` |
| `fn:43` | `0.1.0.0.0.0.0.0`、`0.1.0.0.0.0.0.1.0`、`0.1.0.0.0.0.0.1.1.0`、`0.1.0.0.0.0.0.1.1.1.0`、`0.1.0.0.0.0.0.1.1.1.1.0`、`1.0.1.0.0.0.0.0.0`、`1.0.1.0.0.0.0.0.1.0`、`1.0.1.0.0.0.0.0.1.1.0`、`1.0.1.0.0.0.0.0.1.1.1.0` |

6 定義の受け手は「群 C の合わせの後、R50-L.07a の照会の書き出しと R50.09 の応答で再検査」とする。応答を適用した後の受理は未確認である。

### 中-4 と軽-1〜4

- 中-4。07-04 の準備と全件入口の段落に、束の受理済みの本体と実装、証明書待ちの拒否、同じ束縛の標準取得をまとめる条件、`standardBodies` の件数と失敗の扱いを追記した。
- 軽-1。`checkCanonical_body_material` の注釈を、受理した材料の定義・実装が脱糖後も同じ鍵で結合先に残るという言明にそろえた。
- 軽-2。旧名の準備は保持済みの核の関数の鍵だけを受け付ける。旧名の準備には束の本体を組み込む経路がないため、実装側と同様に束の鍵を信頼の宣言として扱わない。正規名の準備と、束縛の読み取りに使う検証は受理済みの束の鍵を引ける。
- 軽-3。`formal/tests/StandardPreparation.lean` に、証明書待ち、同じ鍵で別の欄、利用者の通常定義が標準取得の鍵を名乗る場合を置いた。旧名の準備が束の `Benitoite.Option.map` を拒否する例も置いた。`scripts/check-formal.sh` は固定例を実行する。別の欄の例は Lean の `#guard` から固定例へ移した。
- 軽-4。`test_range_sources.py` は件数に加え、報告の標準本体の鍵の列を固定の期待と照合する。`request-errors` の期待は標準の参照と署名から `Benitoite.Network.Http.clientRequest` とした。

test-audit の作成時の関門は次のとおりである。

1. 同じ鍵でも同じ欄だけをまとめること、利用者の名乗りと証明書待ちの本体を正規名の準備で拒否すること、旧名の準備が核の鍵だけを読むことを守る。範囲の試験では参照した本体と検査された本体の同一性を守る。
2. 鍵だけで併合する、標準の名前に利用者の定義を通す、証明書待ちを受理する、旧名の準備で束を信頼する、同数の別の標準本体へ取り違えると失敗する。
3. 証明書待ちの固定の診断は実ソースの manifest にあり、今回は既存の交換の固定入力でも標準の準備を直接通す。欄番号の例は交換の欄に表せないため、標準構成子表を引いた直後の照合で検査する。旧名の束の鍵と範囲の本体名は従来の試験では照合していなかった。
4. 新たな公開口やテスト用の引数は要らない。別の欄の固定例は私有の既存関数を Lean の試験から呼び、他の固定例は既存の準備または報告を読む。


### 中-3 束 1〜8 の最終版での再検査

`exchange::export_standard_bodies --exact --ignored --nocapture` で採取した。出力は `1 passed; 0 failed`、`accessor: 108`・`inScope: 442`・`outside: 2`。 `lake-locked.sh codex-r50 -d T/native build runBundles` で既存の検査と負例を使う一時実行器を作った。出力は `Build completed successfully (2333 jobs).`、`wait=0s run=5s rc=0`。

`T/native/.lake/build/bin/runBundles <束番号> <input> <builtins> <operators>` は全 8 件が終了 0。 `agrees with the bundle file: true` と `negatives as expected: true` は各 8 件だった。束 7 は前回と同じ固定証明書 2 件を使った。[束 7 の証明書](../r50-l.06ak/results.md#束-7-の証明書)

| 束 | 実現 | 受理 | 証明書待ち |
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

### 中-3 全件入口の件数を読む試験

`git grep -l matched formal/tests crates/benitoite/tests/desugar_export` の候補から、`surfaceCheckAll` へ三文書を渡し、報告の件数または結果を読む台本を確認した。At と区間の解析・VM の照合はそれぞれの入口の報告を読み、表層の全件入口の件数を読まない。

`test_try_exchange.py` の独立入力（corpus 19）は利用者の通常定義 11 件・実装 0 件であり、stdlib 文書に `Trait.Show.Integer` の標準実装 1 件を持つ。期待は利用者の一致 11 件、標準の検査 1 件・末尾の照合の対象外 1 件とし、標準の実装の鍵も固定した。

`check_named.py` の `check_programs` は再採取した 1,832 件と manifest の 1,792 件の入力集合の照合で終了 1（`AssertionError: general program routing`）。同じ三文書を直接 `surfaceCheckAll` に渡すと、終了 2、`unknown builtin catalog key: Task.all`（69.96 秒）だった。 `opaque-wrapper-key` を選んだ三文書では、単独入口は終了 1、`[0,0,1]`。全件入口は終了 1、`matched=0`、`mismatched=1`、`preparationFailure=0`、`q11Agrees=true`。受理の期待との不一致を確認した。

### ビルド・公理・固定例

`lake-locked.sh codex-r50 build` は `Build completed successfully (2729 jobs).` と `wait=0s run=167s rc=0`。 `sorry` の使用の警告と `sorryAx` は 0 件だった。 `lake-locked.sh codex-r50 env lean -M 12288 T/Axioms.lean` は `wait=0s run=1s rc=0`。変更した `validateFunctionBindings` と `prepareCheckedParts` の公理は `[propext, Classical.choice, Quot.sound]`。同時に照合した実入口の四定理も同じ三公理である。

`lake-locked.sh codex-r50 env lean -M 12288 --run tests/StandardPreparation.lean` は `wait=0s run=2s rc=0`。診断は次の四つだった。

```text
standard accessor binding disagrees with its body: Benitoite.Range.CheckedInteger.minimum
input declaration overlaps standard key: fn:1
standard body awaits a certificate: Benitoite.Scope.checkEndpoint
unknown standard function body key: Benitoite.Option.map
```

`bash -n scripts/check-formal.sh` は終了 0。全比較の台本から追加した固定例の呼び出しを、ロックの包みで個別に実行した。

### 長い実行の分割

`test_range_sources.py --exports T/exports/range-sources --cli <共有ビルド領域>/debug/benitoite --output T/range` の一括実行は、拒否例の検査中に 1,190.01 秒で停止した（終了 124）。停止前の単独・全件報告を固定の期待と照合し、利用者の本体の一致 16 入力、不一致 0、期待どおりの準備拒否 1 を確認した。`request-errors` は利用者の一致 2 件、標準本体 `Benitoite.Network.Http.clientRequest` 1 件だった。拒否例は `test_range_rejections.py --exports T/exports/range-sources --output T/range-rejections-retry` で実行し直し、終了 0、602.13 秒、`status=passed`、`sourceRejections=8` だった。診断の部分集合は `test_range_sources.py` の `check_reports` を直接呼び、終了 0、26 入力・50 コマンドの一致を確認した。

### 台本の終了状態

| `formal/tests` の台本 | 観測した結果 |
|---|---|
| `test_batch2_exchange.py` | 終了 0、8 件。 |
| `test_batch3_exchange.py` | 終了 0、6 件。 |
| `test_batch4_exchange.py` | 一括は終了 124。通過済み 14 件と、個別実行で終了 0 の `test_version_boundaries_and_pairs` を合わせて 15 件。 |
| `test_extensible_exchange.py` | 一括は終了 124。通過済み 12 件と個別実行 10 件を合わせて 22 件。全件入口の件数は `test_six_entries_share_author_external_and_record_views` で照合した。 |
| `test_width_exchange.py` | 終了 0、4 件。 |
| `test_range_exchange.py --output T/range-independent` | 終了 0、9 件。 |
| `test_range_budget_sources.py --rust-dir T/exports/range-budget --output-dir T/range-budget` | 終了 0。 |
| `test_named_exchange.py --entry-exports T/exports` | 終了 0。正例 3 件と、範囲被覆不足による負例 2 件。 |
| `test_try_exchange.py TryExchangeTests.test_six_entries_accept_new_try_information` | 終了 0。利用者 11 件と標準実装 1 件の件数・鍵を照合。 |
| `test_batch5_exchange.py` の `check_rust` | 終了 0、六入口で 32 定義。 |

`check_batch3.py --rust-dir T/exports/batch3/<組> --report T/batch-results/<組>.json` は全 8 組を実行した。 `k3`・`t3`・`m1`・`blocks`・`g2` は終了 0。 `k4`・`g3` は上表の本体拒否により終了 1。 `b3` は全件入口の既存の 60 秒上限に達し終了 1。打ち切りは成功に数えていない。

`check_named.py` の `check_named` を manifest の `named` 9 件に実行した。8 件は終了 0、`generated-record-property` は既知の脱糖差が golden 1 入力・1 定義で、manifest の期待と一致せず終了 1。

`test_named_exchange.py` の独立試験の一括実行は終了 124。通過済み 8 件と個別実行 4 件のほか、旧版の拒否試験を六入口に分けた。旧版の拒否試験は一件での再実行でも終了 124 だった。分割では元のテスト関数の対象入口を一つずつにし、元の版と文書の組み合わせ 156 件を全て照合した。各入口が終了 0 で、独立試験の全 13 件の照合を終えた。

`test_try_exchange.py` の一括実行は終了 124。通過済み 5 件と個別実行 4 件を合わせて全 9 件が通った。`test_batch5_exchange.py` の一括実行は終了 124。通過済み 5 件と個別実行 3 件を合わせて独立試験の全 8 件が通った。Rust の書き出しの照合は表のとおり個別に実行した。

実入口の四定理と `SeparateKey`・`programKeys`・`KeysSeparate`・`overlappingProgramKeys`・`desugar_defs_key`・`parts_separate` の言明は、基準と照合して一致した。`git diff --check` は終了 0。基準からの `crates/benitoite/src` の差分に対する前節の `unwrap`・`expect`・整数への変換の検索は出力 0 行（終了 1）だった。

### 処置の確認 軽-5

`CheckInput.lean` の `splitStandardAccessors` の直後に `#guard` を戻した。`Benitoite.Range.CheckedInteger.minimum` の鍵に第二欄（番号 1）を指定し、診断 `standard accessor binding disagrees with its body: Benitoite.Range.CheckedInteger.minimum` での拒否を確かめる。`formal/tests/StandardPreparation.lean` にも同じ固定例がある。

`formal/` で `lake-locked.sh codex-r50 build` を一度実行した。`Built Benitoite.Exchange.CheckInput (151s)`、`Build completed successfully (2729 jobs).`、`wait=0s run=164s rc=0` を確認した。`sorry` の使用の警告と `sorryAx` はともに 0 件だった。

## 作業末の work（取りまとめ）

基準は `0f67e3ba9324073352c5f3a01262cd50668e40d3`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 0f67e3ba9324073352c5f3a01262cd50668e40d3 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 244 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `85 passed; 0 failed; 2 ignored` |
| 記録 | 生のログ 209,040 バイト、SHA-256 `557584d3d673daa422767c8d7adf87fb9d89ce852367ca860ab597b15eb9cd76` |
