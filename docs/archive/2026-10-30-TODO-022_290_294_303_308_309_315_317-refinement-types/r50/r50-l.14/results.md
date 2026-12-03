# R50-L.14 命題の探索の上限と照会

基準 B_WORK は `adbde9131689ba3df8829a257c8ad2040c94502e`、作業ブランチは `m014/r50-l.14` である。[R50.17p の調査](../r50.17p/results.md) と [2026-11-24 の設計者の決定](../../README.md) に従った。

選言の左右で探索の上限を共有し、打切りを厳密検査では `unknown`、応答のない照会の収集では保留として扱うようにした。索引を加えた版では JSON 4 件すべてが照会を発行し、旧バッチは 81 入力の報告を出した。JSON 4 件の一巡での受理は未達である。4 件とも、Rust の応答に比較用上限を超えた行があり、Lean の再検査が `comparisonStepsExhausted` に至った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/CheckPropositional.lean` | 選言の左枝が使った状態を右枝に引き継ぐ。追加した事実に関係する矛盾だけを調べる。生成した反証は元の前提と目標で再生する |
| `formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean`、`CheckInfer.lean`、`CheckOpenInfer.lean` | 内部の証明書の構成に現在の宣言の上限を渡す。打切り時は会計で再現できる操作列を案内に残す |
| `formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean`、`CertificateScanBase.lean` | 収集の探索に比較用上限を渡す。応答が来ていない内部探索の手数超過を、その位置の保留として照会に出す |
| `formal/Benitoite/Release/Refinement/Surface/CheckInferExamples.lean`、`ValueCallEntryExamples.lean`、`PredicateMainExamples.lean` | 合流の固定例の簡約と、外部呼出しおよび文字集合判定の固定例の上限の設定を修正した |
| `formal/tests/CertificateScan.lean` | 選言の両枝で上限を共有する固定例を追加した |
| 本記録、[公理の照合](Axioms.lean)、[計時と一巡の交換の台本](measure.py)、[索引なしの対照の差分](bounded.patch)、[停止した照会の枝を数える台本](explain_branches.py) | 測定と再現の材料を置いた |

## 探索と会計

訪問の直前に `StepAccounting.stepAction` で `work search node` を一回計上する。選言は左枝の終了状態から右枝を始めるので、左右を合わせて一つの上限を使う。宣言の設定値は、関数の明示指定を優先した `Check.Input.proofSteps` である。比較の収集では、C2 の比較用上限を同じ位置で選ぶ。既存の証明書、同じ前提、閉じた目標を試す順序を保つ。

成功した探索の操作列は `LogicCertificate.result` の `checkAccounted` に渡す。打切りには計上済みの訪問と、上限で拒まれた一回の訪問を残す。同じ上限の会計が `stepsExhausted` になり、厳密検査は `unknown` を報告する。交換では、まだ応答がない位置を `pending` として C2 の既存の照会に出す。供給済みの証明書が打ち切った場合は、供給された証明書の失敗として残る。

矛盾を持つ枝は事実の追加直後の訪問で閉じる。次に追加する事実が線形なら、追加した線形の事実だけを閉じられるか調べる。符号付き原子なら、既存の符号付き原子を元の番号順で読み、反対符号の一致を真偽の等号による矛盾より優先する。線形の事実も番号を使い、原子の索引には元の番号を格納する。選言の両側は同じ事実列から始める。終端の閉じた原子の検査と、反証内の `consume`・`cases` の構成を保つ。

## 計時と証明書の交換

`<unit>` はこの記録のディレクトリ、`<out>` は作業木の `target/` の下に置いた一時領域である。`L` は指定の `LAKE_LOCK_DIR=<locks> <ロックの包み> codex-r50` を表す。計時と単体検査は、いずれもこのロックを通した。表の秒数は子プロセスの起動から退出までである。

R50.17 の Rust の中間ストリームから、`python3 -B <r50.17p>/inputs.py <Rust の中間ストリーム> <out>/bundles --golden-stream <out>/golden` で R50.17p の選択を再構成した。終了 0。golden 832 件のうち 808 件が対象内で、旧バッチはその先頭から 10 件おきの 81 件である。Rust 受理 39 件、拒否 42 件、定義 147 件、本体 138 件。R50.17p と sidecar 二文書のハッシュおよび各束の件数・大きさは一致した。採取した全 golden corpus の SHA-256 は R50.17p の採取値と異なる。下表の二方式は同じ束のファイルを読んだ。

`L build surfaceCheck surfaceCheckAll` で、訪問を数えるが事実の索引を使わない対照の実行ファイルを作った。終了 0、185 秒、`Build completed successfully (2343 jobs).`。最終版に [対照の差分](bounded.patch) を当てると、対照の探索を再現できる。両方式の計時は、`formal/` で `L env python3 -B <unit>/measure.py .lake/build/bin <answer_proof_queries> <out>/bundles <out>/<方式> --seconds 60 json-pure-depth-array json-pure-depth-object json-pure-same json-wasm-same batch-81` を使った。未変換入口の継承値は 100,000、比較用倍率 10、旧バッチは同じ継承値で照会を指定しない。応答器は R50.17a を含む R50.17e の既存ビルドから採取した。

| 入力 | 索引なし | 索引ありの初回照会 | Rust の応答 | Lean の再検査 |
|---|---:|---|---|---|
| `json-pure-depth-array` | 60.010 秒で打切り | 16.005 秒、終了 0、112 行 | 5.195 秒、終了 0、証明 30・上限超過 36・未対応 24・反例 22 | 48.242 秒、終了 1、`comparisonStepsExhausted` |
| `json-pure-depth-object` | 60.015 秒で打切り | 14.869 秒、終了 0、112 行 | 4.728 秒、終了 0、証明 30・上限超過 36・未対応 24・反例 22 | 49.090 秒、終了 1、`comparisonStepsExhausted` |
| `json-pure-same` | 60.006 秒で打切り | 15.355 秒、終了 0、112 行 | 4.750 秒、終了 0、証明 30・上限超過 36・未対応 24・反例 22 | 49.275 秒、終了 1、`comparisonStepsExhausted` |
| `json-wasm-same` | 60.009 秒で打切り | 23.430 秒、終了 0、140 行 | 12.200 秒、終了 0、証明 42・上限超過 52・未対応 24・反例 22 | 60.054 秒で外側の時間切れ。診断用の追試は 87.326 秒、終了 1、`comparisonStepsExhausted` |
| 旧バッチ 81 入力 | 60.010 秒で打切り | 11.088 秒、終了 1、81 入力の報告あり | 適用外 | 一致 172、不一致 4 |

索引なしでは、5 件とも子の終了値と結果文書を得なかった。索引ありの未変換入口は、純粋版の `[0,10,1]`、Wasm 版の `[0,2,1]` で、厳密判定の理由 `proof accounting stopped` と `kind=unknown` を記録した。純粋版は各 30 行の証明を読み、比較用上限を超えた行を残して終了した。`measure.py` に `--seconds 120 json-wasm-same` を指定した追試は、照会 140 行と同じ内訳の応答を得て、再検査で同じ理由に至った。全件で追加の照会は 0 回であり、1 回の交換で受理した JSON は 0 件であった。

旧バッチの不一致は、`json-pure-same` の `fn:584`（`[0,10,1]`、手数の打切り）と `fn:785`（`[0,47,1]`、型または証明書の拒否）、および `testdata/stdlib/range.bnt` の `fn:43`・`fn:44`（`[0,0,1]`・`[0,1,1]`、R50.17p でも型または証明書の拒否）であった。後者 2 定義と `fn:785` は `unknown` と分けて数えた。

### JSON で残った差

`python3 -B <unit>/explain_branches.py <out>/indexed/json-*` は終了 0。4 件とも候補 0 の最初の停止は `index=1`、比較用上限 1,000,000、Rust の `usedOperations=1000000` である。以下が出力された。

```text
json-pure-depth-array [0, 10, 1, 1, 1, 1, 0, 1, 0, 0] 1 choices=14 goals=7 branches=16384 visits>=1146880 limit=1000000
json-pure-depth-object [0, 10, 1, 1, 1, 1, 0, 1, 0, 0] 1 choices=14 goals=7 branches=16384 visits>=1146880 limit=1000000
json-pure-same [0, 10, 1, 1, 1, 1, 0, 1, 0, 0] 1 choices=14 goals=7 branches=16384 visits>=1146880 limit=1000000
json-wasm-same [0, 2, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0] 1 choices=14 goals=7 branches=16384 visits>=1146880 limit=1000000
```

この照会では、順序付き前提を分解すると、真偽の事実と最後の構成子の判定の間に、互いに原子を共有しない 14 個の `(p ∧ q) ∨ (¬p ∧ ¬q)` が並ぶ。目標はそのうち 7 個の連言である。従来の反証は、目標の否定を読む前に前提の 16,384 通りを分解する。目標一つの否定 `(¬p ∨ ¬q) ∧ (p ∨ q)` を、双方が正の枝では 6 訪問、双方が負の枝では 14 訪問で閉じる。両方の場合が半数ずつあり、目標の分解だけで少なくとも 1,146,880 訪問となる。この数には前提を分解する訪問と、目標の間の選言自体の訪問を含めていない。左右で反証の値を共有しても、同じ形を独立検査器で再生する際にはこの分解が残る。この理由から、枝の共有は取り込まず、矛盾の索引だけを採用した。

応答の停止 36 行のうち、純粋版の `[0,10]` 直下が 12 行、`[0,47]` 直下が 24 行であった。別に `[0,26]` 直下には `UnsupportedKey` が 24 行あった。反例 22 行は上限超過・未対応とは別であり、候補ごとの採否を残した。これらの受理差は、同じ照会を Rust が解けるようにする処置、または異なる反証を使う探索の処置の検討に渡す。

## 局所の検査

| 検査 | コマンドと観測 |
|---|---|
| 既定のビルド | `L build`。終了 0、44 秒、`Build completed successfully (2752 jobs).`。ビルドのログを `rg -n 'declaration uses.*sorry\|sorryAx' <out>/build-final.log` で照合し、該当 0 行 |
| 公理 | `L env lean -M 12288 <unit>/Axioms.lean`。終了 0。下に出力を示す |
| 標準の 8 束 | `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check <1〜8> <input> <builtins> <operators>`。すべて終了 0、実現 550・受理 550・保留 0。第 3 束は別本体の証明書と位置をずらした証明書をともに拒否した |
| 標準本体の負例 | 同じ入口と材料で `list-contrast 3` と `refinement-contrast 4`。各終了 0、8 秒・23 秒。`NonEmptyList.fromList: guarded empty-list arm rejected`、`Range.checkInteger: invalid record argument to Refinement.check rejected` |
| 会計と照会の境界、既存の収集例 | `L env lean -M 12288 tests/CertificateScan.lean`。終了 0、2 秒。`propositional search: 7 stops and emits the query, 8 proves both branches`。既存の同一候補内の衝突 2、疎な sort の番号、供給済み証明書の拒否、未承認の射影の拒否、通常・開いた範囲の合流を確かめた。`2476 declarations audited, no unexpected axioms or sorryAx` |
| 修正前の対照 | 同じ固定例から本体の厳密検査の部分を採り、該当する探索・検査 6 モジュールが基準と同じ Lean の成果物を `LEAN_PATH` の先頭に指定して `L env lean -M 12288 <out>/StrictBudget.lean`。終了 1、`error: propositional search ignored the shared step limit` |
| 証明書の再検査の固定例 | `L env python3 -B tests/test_proof_recheck.py .lake/build/bin/surfaceCheck`。終了 0、18 秒、測定行 40。手書きの証明書と欄の番号を復元した証明書で `rechecked`、壊したハッシュで終了 2、必要な行を除くと終了 1 |
| 収集器の生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check`。終了 0、出力なし |
| 指定の Rust 差分 | `git diff adbde9131689ba3df8829a257c8ad2040c94502e -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'`。grep 終了 1、該当 0 行 |
| 差分の空白 | `git diff --check`。終了 0、出力なし |
| 作業末の work、sandbox 外の試験、別機、全比較 | 未実施。取りまとめの割り当て |

プロセス情報を読む `ps` と `pgrep -P` は sandbox の既知の失敗であった。計時の打切りは台本が起動した子プロセスに対して行った。

最初の `L build` は 934 秒、終了 1 であった。合流の固定例 `function_join_proof_errors` は、三つの判定を一つの項で簡約する証明がハートビート上限 500,000 に達した。各判定を `cbv` で簡約する証明に替えた。外部呼出しの固定例は共通の入力で上限 1000 を指定していたが、`functionSteps` と `methodSteps` には更新前の 10 が残っていた。三つの欄を 1000 にそろえた。公開の文字集合判定の固定例は、探索にも上限を適用すると 4 で停止した。準備・型付け・必須判定を確かめるこの例には、交換の既定の 4096 を使った。三ファイルの判定の期待と、合流のハートビート上限は従来のままである。

新しい境界例の初回は、外側の事実を隠す `constE` を使ったため上限 8 でも拒否した。実際に外側の事実を読む本体の結果型の検査へ移した。

標準の束の出力は次のとおりであった。

```text
bundle 1: realized=64 accepted=64 deferred=0 agrees=true
bundle 2: realized=72 accepted=72 deferred=0 agrees=true
fixed certificates: another body's proof and a shifted position rejected
bundle 3: realized=68 accepted=68 deferred=0 agrees=true
bundle 4: realized=75 accepted=75 deferred=0 agrees=true
bundle 5: realized=54 accepted=54 deferred=0 agrees=true
bundle 6: realized=70 accepted=70 deferred=0 agrees=true
bundle 7: realized=76 accepted=76 deferred=0 agrees=true
bundle 8: realized=71 accepted=71 deferred=0 agrees=true
```

### test-audit の作成時の関門

1. 固定例は本体の厳密検査と照会の収集を使い、選言の左右が同じ探索上限を使うことを確かめる。上限 7 の `unknown` は同じ鍵の一つの照会になり、上限 8 では証明になる。
2. 左右に別々の予算を渡す、次の訪問の上限を一つ取り違える、内部の打切りを照会の失敗として扱う、照会の鍵をずらす退行を検出する。
3. 既存の停止例は外から供給した証明書の操作列を再生する。Lean が探索した両枝での使用数は確かめていなかった。新しい例は二枝の訪問を連言 1・選言 1・左右各 3 と数え、上限を出力から得ない。
4. 通常の本体検査、収集、照会の報告を呼ぶ。試験用の入口、上限の切替、注入のための本番の引数は加えていない。

### 公理の出力

```text
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.booleanConflict' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.literalConflict' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.appendFact' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.closedConflict' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.visit' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.search' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckPropositional.candidateWithLimit' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckPropositional.candidate' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.Certificates.forInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.logicProof' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.logicProofAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.proofDraft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.inTel' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collect' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe_result' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 採取資料の照合値

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 採取した golden の corpus | 8,027,616 | `2bb79ca512bc7535d258b2f348afe0029749a057979fcde54bd0dcc252317a04` |
| golden の builtins | 850,859 | `bafb873e4666a32eb08476a92c7bdc138a2c108816fe2d0b2f73ab0602e4d7db` |
| golden の stdlib | 9,316,552 | `7b10ccebe79f67ef72de779efbabb76f7b44c7c5b7ed5f03110d08885c52a9bd` |
| 入力の manifest | 16,742 | `a82da90116c8aefb649a5b72aeb796fafc72c4e41b19246369f75aca74c924c7` |
| 応答器の実行ファイル | 7,541,464 | `ea5852e36e9dce2539757498bf90bffcfb4a9064c1f33444fe3ba604f52efe5c` |
| 索引なしの計時 | 695 | `27e6578c193cb0133c6d006862b77eefb4db7e03ee82671e3876ee767859258f` |
| 索引ありの計時 | 6,055 | `126ffdca53625a30e1e2d6223a22ec3b82769d3dbe6661e6397355e746a248c8` |
| Wasm の追試 | 1,012 | `03313d57f14521f987941757da1f49ed76109b0a6be1128dc3004f2a08f5b37e` |
| 旧バッチの報告 | 94,967 | `594310a3f6fd791bbb87fef0b51d8c2472a6f570eafc9f0861c12a8657bd3b82` |
| 標準の束の input | 1,337,347 | `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79` |
| 標準の束の builtins | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| 標準の束の operators | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `json-pure-depth-array` の照会 | 1,347,948 | `2e2ee9da45695e5198db08c371c2e4dac3e6324172a3a83d3faab656c6e525dc` |
| `json-pure-depth-array` の応答 | 12,263,247 | `87c6f7ccadc75f5714aacbd8928a4346d94a49a11dd190559b32688514142001` |
| `json-pure-depth-array` の再検査 | 19,838,159 | `18fdde90d549056bd59c45439eed8d2e0e482244ffacf9156b78bcbd9dd6458f` |
| `json-pure-depth-object` の照会 | 1,347,949 | `609b203630b473d65309dc12977d222913386fd9393552bedf365650932f8b0d` |
| `json-pure-depth-object` の応答 | 12,263,248 | `cabf7b17db8d03628a9fcf8720756f7fb05339631f04e9e2d341877ebec5d44b` |
| `json-pure-depth-object` の再検査 | 19,838,161 | `df6e7edebed2d70fc0ed1f4c5b4ab2f633e813d6908fc21fc73725f8b2e5086e` |
| `json-pure-same` の照会 | 1,347,941 | `aaf1ca39afcb1279dc35a878586b9c77d054530d19e93be32489e92056123827` |
| `json-pure-same` の応答 | 12,263,240 | `a12716c55ab6504233702f1b63472532a0f1084f295763498284109cc0815972` |
| `json-pure-same` の再検査 | 19,838,145 | `f9ca0a4102a99927cfb0353302e6343bf9cb2e6a4ff869606dfcade281705d2d` |
| `json-wasm-same` の照会 | 2,050,785 | `2b5f042718ddec7046d68aaf7df5dc8cedd9aa51cf3ad02dadeff854410d3841` |
| `json-wasm-same` の応答 | 98,749,418 | `f8f9646a0aa127c9ee973bd6e4d01a1f36a68cdff21148204e135e6438487d87` |
| `json-wasm-same` の再検査 | 32,658,741 | `320163f80b56d9b9546bec1166a01c73b70101c3623cfe8615e0e2d754e05a71` |

## 計画との差と申し送り

論理の規則、証明書の検査器、01-12 と交換文書の版・欄には差分 0。主定理と実入口の四定理の言明は同じである。収集の変更は `inTel` で比較用の上限を渡す箇所と `proofDraft` で内部探索の打切りを扱う箇所に限った。固定の証明書を選ぶ R50-L.13b の関数と差分は重ならない。

| 残件 | 受け渡す確認と受け入れ条件 | 見込み |
|---|---|---|
| JSON 4 入力の一巡の受理 | 先頭の停止の鍵と、上限超過・未対応・反例を分けた応答の実績を渡す。同じ入力を C2 で解き、C3 の検査を経た同じ実入口の受理を確認する | 不明 |
| 旧バッチの不一致 | `fn:584` の打切り、`fn:785` の拒否、`range.bnt` の既知差 2 定義を別に残す | 不明 |
| 取りまとめの検査と受け入れ | `formal_build` を含む作業末の検査、関係状態をそろえた全比較、独立レビュー、設計者の受け入れ | 不明 |

一時の資料は作業木の `target/` の下に置き、採取資料の照合値と上記の再現用の台本を残して削除した。

## 作業末の work（取りまとめ）

基準は `adbde9131689ba3df8829a257c8ad2040c94502e`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base adbde9131689ba3df8829a257c8ad2040c94502e` は `formal_build` を選び、終了 0、外側の時間 1 秒（この単位のビルドの後で増分なし）、`selected checks passed`。ログ 441 バイト、SHA-256 `7c7140a83dca364e153732c54454b6f7edda6be281561ec0b9f0eec50d3e7358`。
