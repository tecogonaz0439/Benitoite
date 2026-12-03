# R50-L.14b 目標の連言の分割

基準 B_WORK は `025b218a75d6dcabfa30ada5d6553e6078055a1a`、作業ブランチは `m014/r50-l.14b` である。計時の比較元は [R50-L.14](../r50-l.14/results.md) の `abcf1b1bd` である。

## 探索と再検査

`logicProof` は供給された証明書を優先する。内部探索では、照合に使う前提を従来と同じ順に平坦化する。各目標について前提と `predEq` で照合し、該当する前提の番号を証明書に記す。閉じた目標が真なら閉じた葉を使い、残りの連言は左右に分ける。連言以外の残りの目標には従来の命題探索を使う。

分割の訪問と命題探索の訪問は、既存の `work search node` で数える。左の証明に成功したときに、その時点の会計状態を右へ渡す。上限に達した場合は、計上済みの訪問に拒まれた一訪問を添えて返す。未証明の場合も使用済みの訪問を残す。照会の位置・前提・目標には分割前のものを用いる。

左右の証明を結ぶ内部の証明書は、元の目標が記録した左右の連言と構文上等しいことを確かめたうえで、同じ前提の下で左右をそれぞれ再検査する。`Certificate.sound` は左右の帰納法の仮定を既存の `Entails.and_intro` で結ぶ。`Certificate.sound_at` は同一の値の環境の下で左右の解釈がともに真であることから、元の連言の解釈が真であることを得る。鍵と宣言の検査も両側へ適用する。交換の読込みは従来の七つの構成子を解釈し、内部の連言の証明書は交換用の値への変換および応答の再生で拒否する。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean`、`CheckPropositional.lean` | 自動探索で目標の連言を分け、探索上限と操作列を共有する |
| `formal/Benitoite/Release/Refinement/CertificateData.lean`、`CertificateKernel.lean`、`CertificateEntails.lean`、`Certificate.lean`、`CertificateKeys.lean` | 内部の証明書の左右を再検査し、健全性・鍵・宣言の検査に接続する |
| `formal/Benitoite/Exchange/RefinedJson.lean`、`ProofAnswerData.lean` | 内部の証明書を交換の構成子から除外する |
| `formal/tests/ConjunctiveGoals.lean` | 厳密な本体検査と証明書の再検査の固定例を置く |
| `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean`、`formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`、`CheckedRangeEntryExamples.lean` | 証明書の配置と証明書の要否を確かめる既存の対照に、線形結合または供給した証明書の拒否を要する入力を使う |
| [公理の照合](Axioms.lean)、[照会とバッチの比較](compare_queries.py)、本記録 | 公理依存、照会の鍵と義務の照合、および局所検査の結果を記す |

## 比較に使った交換の文書

`<out>` は作業木の `target/r50-l.14b`、`<unit>` は本記録のディレクトリである。`L` は `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を表す。Lean のコマンドは `formal/` かその親でこの包みを通し、一つのファイルの検査にも `-M 12288` を付けた。Cargo には `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_OPT_LEVEL=1` を指定した。

`cargo test --offline -p benitoite --test desugar_export --no-run --message-format=json` は終了 0、最適化つきのテスト用ビルドが 1 分 24 秒で終わった。`python3 -B <unit>/../r50.17/measure_export.py sample <build-json> <out>/golden` で golden 832 件を通過するまで 35.03 秒、生成側の先頭 100 件を過ぎて試験を停止するまで 91.87 秒かかった。採取の終了は 143 である。生成側の入力は比較に使わなかった。

`python3 -B <unit>/../r50.17p/inputs.py <out>/golden/export-sample <out>/bundles --golden-stream <out>/golden-prefix` は終了 0。採取した golden の三文書と束の manifest は [R50.17p](../r50.17p/results.md#採取資料の照合値) の照合値に一致した。旧バッチは `inputs=81 excluded=42 definitions=147 bodies=138` である。R50-L.14 の記録とは golden の corpus と manifest の SHA-256 が異なるため、B_WORK の既存実行ファイルと変更後の実行ファイルに再構成した同じ束を渡した。`git diff --name-only abcf1b1bd 025b218a75d6dcabfa30ada5d6553e6078055a1a -- formal crates scripts` の出力は 0 行である。

`cargo test --offline -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` は終了 0、`1 passed; 0 failed`。標準本体と取得関数は `inScope: 442, accessor: 108`、対象外は 2 行であった。束に渡す input・builtins・operators の 3 文書と、応答器 `answer_proof_queries` の SHA-256 は [R50-L.14](../r50-l.14/results.md#採取資料の照合値) の記録に一致した。

## JSON 4 件と旧バッチ 81 入力

JSON 4 件は、`L env /usr/bin/time -p timeout 60 <bin>/surfaceCheck <corpus> <builtins> <stdlib> golden testdata/packages/<入力名> <報告> --proof-steps 100000` で全件終了 0、`result.ok=true` であった。この実行では倍率と照会の引数を渡していない。

照会と一巡の再検査には、`L env python3 -B <unit>/../r50-l.14/measure.py <bin> <answer_proof_queries> <out>/bundles <出力先> --seconds 60 json-pure-depth-array json-pure-depth-object json-pure-same json-wasm-same batch-81` を使った。証明書を供給する前の判定と照会は比較用の倍率 10、旧バッチは倍率と照会の指定なしで測った。表の秒数は各子プロセスの起動から退出までである。

| 入力 | 厳密検査の秒数 | 初回照会の秒数・行数 | 応答の秒数 | 一巡の再検査 |
|---|---:|---:|---:|---|
| `json-pure-depth-array` | 0.91 | 3.570・76 | 1.283 | 18.139 秒、終了 0、`rechecked` |
| `json-pure-depth-object` | 0.89 | 2.488・76 | 1.278 | 18.253 秒、終了 0、`rechecked` |
| `json-pure-same` | 0.94 | 2.661・76 | 1.277 | 19.937 秒、終了 0、`rechecked` |
| `json-wasm-same` | 1.23 | 4.026・80 | 1.616 | 28.093 秒、終了 1、`comparisonStepsExhausted` |

各入力で初回照会と応答は終了 0、追加照会は 0 回であった。応答は各 30 行の証明、24 行の `UnsupportedKey`、22 行の `counterexample` で、Wasm 版だけがこれらに加えて上限超過 4 行を持つ。Wasm 版の 4 行は定義位置 `[0,54]` の `branchFact`、候補の優先度 0 で、いずれも目標の先頭が選言であった。各行で比較用上限 1,000,000 と同じ操作数を記録した。Wasm 版の再検査では全 6 候補の表が実入口で受理され、拒否された証明書は 0 行であった。応答の上限超過が交換全体を失敗にしたので、Wasm 版の完了条件は照会なしの厳密検査で確認した。

変更版の `measure.py` の終了は 1 であり、Wasm 版の交換の失敗を含む。

### 基準版との比較

`measure.py` の `<bin>` に B_WORK の実行ファイルの写しを指定した。4 件とも初回照会と応答の生成は終了 0、証明書を供給する前の型付けでは `unknown` となった。

| 入力 | 基準版の初回照会の秒数・行数 | 基準版の応答の秒数・上限超過 | 基準版の一巡の再検査 |
|---|---:|---:|---|
| `json-pure-depth-array` | 15.848・112 | 4.585・36 | 46.930 秒、終了 1、`comparisonStepsExhausted` |
| `json-pure-depth-object` | 14.481・112 | 4.681・36 | 47.078 秒、終了 1、`comparisonStepsExhausted` |
| `json-pure-same` | 14.559・112 | 4.631・36 | 47.585 秒、終了 1、`comparisonStepsExhausted` |
| `json-wasm-same` | 22.530・140 | 11.666・52 | 60.047 秒で時間切れ、報告なし |

旧バッチの順序付き入力の鍵は二版で一致した。基準版は 11.143 秒、終了 1、一致 172、不一致 4。変更版は 6.319 秒、終了 0、一致 176、不一致 0。両版とも 81 入力を報告した。基準版の不一致と変更版の判定は次のとおりである。

| 入力と定義 | 基準版の位置と判定 | 変更版 |
|---|---|---|
| `json-pure-same fn:584` | `[0,10,1]`、`unknown` | 受理 |
| `json-pure-same fn:785` | `[0,47,1]`、`rejected` | 受理 |
| `testdata/stdlib/range.bnt fn:43` | `[0,0,1]`、`rejected` | 受理 |
| `testdata/stdlib/range.bnt fn:44` | `[0,1,1]`、`rejected` | 受理 |

`python3 -B <unit>/../r50-l.14/explain_branches.py <out>/baseline/json-*` は終了 0。4 件の最初の停止は位置と番号が R50-L.14 の記録と一致し、`choices=14 goals=7 branches=16384 visits>=1146880 limit=1000000` であった。

`python3 -B <unit>/compare_queries.py <out>/baseline <out>/current` は終了 0。同じ `basis` の照会で、基準版の純粋 3 件の停止は各 36 行とも `required` であった。変更版では同じ照会がすべて `internal` になった。Wasm 版では基準版の停止 52 行のうち `required` が 48、`branchFact` が 4 であった。前者の 36 行は同じ照会で、12 行は同じ鍵の `dependsOn` が変わった照会で `internal` になった。後者の 4 行は同じ照会で応答の上限を使い切った。

## 固定例

`L env lean -M 12288 tests/ConjunctiveGoals.lean` は終了 0。厳密な本体検査と証明書の核に同じ前提と目標を渡し、次の 2 行を得た。

```text
conjunctive goal: exact premises accepted, missing and different conjuncts rejected
conjunctive goal: 38 steps stop and 39 cover both searches
```

### 既存の証明書の対照

既定ビルドの初回は 899 秒、終了 1。従来は証明書を外すと拒否された 5 件で、連言の分割による内部証明が成立した。型付けや証明書検査の負例を残すため、次のように試験の入力を調整した。

| 固定例 | 対照の条件 |
|---|---|
| `CheckedDataEntryExamples.lean` | 前提の下限を `0 + 0` と書く。線形式は同じなので正しい鍵で元の証明書が通り、値の篩を導入する子 1 の証明書を移すと拒否される。部分型の子 3 の前提には子 1 で導入済みの篩があるので、子 3 の証明書を移すだけの試行は受理された。子 3 の元の鍵に不正な証明書も置く対照で、その鍵の再検査による拒否を確かめる |
| `RangeProjectionEntryExamples.lean` | `checkedLength` と `indexValue` について結果の等号の左右を逆にした対照を使う。双方とも証明書なしで同じ位置の `rejected`、証明書付きで受理を求める。元の入力の証明書付き受理と、契約を越える主張の拒否も確かめる |
| `CheckedRangeEntryExamples.lean` | CheckedIndex の局所束縛の結果の下限を `0 + 0` と書く。証明書なしで同じ位置の `rejected`、証明書付きで受理を求める |

`L env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` は最終の局所試行で終了 0。範囲の二ファイルの変更した宣言と対照だけを作業木内に抜き出した局所試行も各終了 0 で、CheckedIndex の表示は `(i) 証明書なしの拒否: true`、`(i) 証明書付きの受理: true` であった。

### test-audit の作成時の関門

1. 前提に含まれる二つの選言の連言を、厳密な本体検査が 1 手で受理することを確かめる。右辺の前提の欠落と、右辺の変数番号一つの変更は、内部探索による本体検査と、左右を結んだ証明書を直接渡した検査器の双方が拒否する。二つの探索を要する目標は 38 手で `unknown`、39 手で受理する。
2. 前提にある部分のために従来の探索を始める、左だけ通った証明書を受理する、異なる変数を同一視する、右の探索へ左の使用数を引き継がない、という退行を検出する。
3. 従来の固定例は一つの目標に対する探索で、前提の選言の左右の会計を確かめていた。追加した例は目標の連言を分け、各部分の証明の採否と会計を確かめる。39 は目標の分割 1 手と、二つの探索の手計算（各 19 訪問）の和である。
4. 本体は `CheckDeclarations.bodyResult` を呼び、証明書は `CertificateKernel.check` で独立に再検査する。二つの負例は同じ本体と検査器を使い、前提だけを変える。試験用の引数や設定は加えていない。

既存の対照についても四つの問いを同じ順に確認した。

1. 正しい鍵の証明書が受理され、値の篩と部分型の各位置に対応する不備が拒否されることを守る。範囲では、線形結合を要する部分型の義務に証明書を供給できることを守る。
2. 別の鍵にある証明書を使う、供給した不正な証明書を退けず内部候補を使う、線形結合の再検査を省く、という退行があれば、拒否の対照が失敗する。正しい証明書を断る退行は受理の対照が検出する。
3. 連言を分けると、素の入力は前提の構文上の一致で閉じる。等号の逆順と下限の別表記は、元の契約と同じ線形の意味を持ち、従来の対照が検査していた証明書の役割を引き続き必要とする。子 3 は、子 1 の成功を保ったまま、その鍵で与えた証明書の拒否を観測する。
4. 準備、厳密な実入口、再検査をそのまま呼び、試験側で入力と証明書表を組み立てる。試験用の本番入口は加えていない。

## 公理の照合

`L env lean -M 12288 <unit>/Axioms.lean` は終了 0。公理依存は `propext`、`Classical.choice`、`Quot.sound` の範囲であった。

```text
'_private.Benitoite.Release.Refinement.CertificateData.0.Benitoite.Release.Refinement.Certificate.conjunction' does not depend on any axioms
'Benitoite.Release.Refinement.Certificate.andGoal' does not depend on any axioms
'Benitoite.Release.Refinement.Certificate.extraKeys' depends on axioms: [propext]
'Benitoite.Release.Refinement.Certificate.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.sound_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.AdmissibleIn' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.AllKeysChecked' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.keys_checked_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.checkIn_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.searchGoal' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.attempted' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.closed' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckPropositional.0.Benitoite.Release.Refinement.Surface.CheckPropositional.proveGoal' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckPropositional.candidateWithLimit' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckPropositional.automatic' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.logicProof' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.logicProofAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.RefinedJson.0.Benitoite.Exchange.certificateToWire' does not depend on any axioms
'_private.Benitoite.Exchange.ProofAnswerData.0.Benitoite.Exchange.ProofAnswerData.renameCertificate' depends on axioms: [propext]
'Benitoite.Exchange.ProofAnswerData.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 局所の検査

| 検査・コマンド | 結果 |
|---|---|
| `L build +Benitoite.Release.Refinement.Surface.CheckInferCertificates +Benitoite.Release.Refinement.CertificateKeys +Benitoite.Exchange.ProofAnswerData` | 終了 0、1048 秒、`Build completed successfully (1031 jobs).`。初回は別モジュールの非公開の構成子を帰納法で短い名前で指定し、`Invalid alternative name`。非公開の二つの場合を個別に検証する証明に修正した |
| `L build` | 最終は終了 0、316 秒、`Build completed successfully (2752 jobs).`。ログの `rg -n 'declaration uses.*sorry\|sorryAx'` は該当 0 行。既定ビルドに含まれる固定例はすべて通過した |
| `L env lean -M 12288 tests/CertificateScan.lean` | 終了 0、`2476 declarations audited, no unexpected axioms or sorryAx`、`propositional search: 7 stops and emits the query, 8 proves both branches`。通常と開いた範囲の逆向き合流、および各 6 件の供給済み証明書の拒否も確認した |
| `L env python3 -B tests/test_proof_recheck.py .lake/build/bin/surfaceCheck` | 終了 0。手書きの証明書の対照で `used=1 unused=5`。同じ表の厳密検査は終了 0、行を欠く対照は終了 1、ハッシュの誤りは終了 2 |
| `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check <1〜8> <input> <builtins> <operators>` | 各終了 0。実現数と受理数は各束で一致し、番号順に 64・72・68・75・54・70・76・71、計 550/550、保留 0、`agrees=true`。束 3 では別本体の証明書と位置をずらした証明書を拒否した |
| 同じ標準入力による `StandardBundleCertificates.lean list-contrast 3` と `refinement-contrast 4` | 各終了 0、`NonEmptyList.fromList: guarded empty-list arm rejected`、`Range.checkInteger: invalid record argument to Refinement.check rejected` |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了 0、標準出力なし |
| `git diff 025b218a75d6dcabfa30ada5d6553e6078055a1a -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | grep 終了 1、該当 0 行 |
| `git diff --check` | 終了 0、標準出力なし |
| `ps -o pid,ppid,pgid -p <pid>` | sandbox の既知の失敗。`operation not permitted` |
| 作業末の work、sandbox 外の試験、別機、全比較 | 未実施。取りまとめの割り当て |

## 申し送り

Lean の内部探索では、なくてもよい枝の事実や篩付きの `and` の偽の子が打ち切られると、その候補を使わなくても型付けできる本体が拒否される例があった。旧バッチの最初の停止は `required` であり、この例で再現した任意の候補の打切りとは位置も役割も異なる。R50-L.14c は、証明書が供給されていない任意の候補が手数不足で打ち切られた場合、その候補を使わずに本体を再検査する。

応答器の比較用上限では、Wasm 版の `branchFact` 4 行が停止した。対応する鍵と照会内容は基準版と一致し、Lean の厳密な入口は本体を受理した。R50-L.14c は、任意の停止の鍵・手数・理由を残し、採った経路を完全な証明書表で再検査できた場合に一巡を完了とする。R50-L.12 が、停止の使用数が比較用上限に達したことを照合する。 [任意の義務の打切りの調査](#任意の義務の打切りの扱い調査)

既定ビルドで見つかった証明書の要否の固定例は、上記の対照へ調整した。既定ビルドでは主な定理を既存の言明で検査し、公理の照会では実入口の四定理を確認した。C2・C4 の同じ交換形式を、二版の照会・応答・再検査および固定例で使った。

## 採取資料の照合値

資料名は `<out>` からの相対パスである。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `golden-prefix/named-programs-corpus.json` | 8,027,616 | `bdea2a0986464aba8324615c8a93c0b3072490541a9563fb73135934337bac46` |
| `golden-prefix/named-programs-builtins.json` | 850,859 | `bafb873e4666a32eb08476a92c7bdc138a2c108816fe2d0b2f73ab0602e4d7db` |
| `golden-prefix/named-programs-stdlib.json` | 9,316,552 | `7b10ccebe79f67ef72de779efbabb76f7b44c7c5b7ed5f03110d08885c52a9bd` |
| `bundles/manifest.json` | 16,742 | `99636e1735400b14c4d8b607ab1096a12f45b02fa48348021143399731c56c27` |
| `baseline-bin/surfaceCheck` | 160,465,504 | `543e9329f9d0e54f3342f3fd51a763bd0a9c64268f5da4f38f275ad4c5b52538` |
| `baseline-bin/surfaceCheckAll` | 160,570,496 | `6365f8a7de88c3ab9d4bcb9dba912624357523929150926d932ceb5d750ab9a7` |
| `standard/standard-bodies-input.json` | 1,337,347 | `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79` |
| `standard/standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `standard/standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `build-final.log` | 391,292 | `dfbf853b29bb782973d6772875d78cefeb8e498397ef1d5ef12f89aced1bdf55` |
| `Axioms.log` | 3,294 | `a47c24bf8359b129a25bd59fcff5e55092f0ac45794afafa13edbdd52dcba40a` |
| `standard-and-regression.log` | 746 | `173e173ab99a5757b8ecf185ed58c4960b0f7b8133f8e05ebda99c45f044e3e7` |
| `measure-baseline.log` | 6,059 | `b05cb770d3f7b52f4aefb379ef3d9ef9bcf110e27d1344094199f5ca03b2b99d` |
| `measure-current.log` | 3,362 | `da85a7478e22ee56a142b4b8952007cbf8cc5ff3f756379d0577aeca32f8aaaa` |
| `strict-current.log` | 293 | `6eaf3f31334a3537d8ee5db8e2a9c8e5cfd313cebe7dc4cfaa82a8549e0fda98` |
| `comparison.log` | 2,477 | `ea2ed7e03f65d9fe833241bbf34e0fb24e252cb02f69a5ac03cff7fd0784db30` |
| `branches-baseline.log` | 472 | `e15a283b33218d4b0c2519fb02755cd3701ee91e3d54eb5945fb8a2ac5579721` |
| `baseline/batch-81/report.json` | 94,967 | `785b840dc3eace734a2a33a37626f459904e629d3d015c583096e3f647a374ea` |
| `current/batch-81/report.json` | 91,594 | `3bf587fc9689c28902bfe001ac3c89f8394a15453178fc9fbab6bddfe7f99bc5` |
| `baseline/json-wasm-same/answers.json` | 98,749,418 | `f8f9646a0aa127c9ee973bd6e4d01a1f36a68cdff21148204e135e6438487d87` |
| `current/json-wasm-same/answers.json` | 12,255,370 | `d5021d9a0d33a78ceba1e4e8525f3596d78415c858d95d235d11d918b35c1722` |
| `current/json-wasm-same/final.json` | 27,026,584 | `61fce23568519369fed4fcff5835875ae6e0bae1bb331f9ffc2bb3457a1313db` |

採取資料と局所検査の一時ファイルは、照合値を記録した後に作業木の `<out>` ごと削除した。採取した標準本体の元の出力ディレクトリも削除済みである。

## 作業末の work（取りまとめ）

基準は `025b218a75d6dcabfa30ada5d6553e6078055a1a`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 025b218a75d6dcabfa30ada5d6553e6078055a1a` は `formal_build` を選び、終了 0、外側の時間 0 秒、`selected checks passed`。ログ 432 バイト、SHA-256 `4612d8435bc270c0c469a641c437fca9c8c0da1a62f31372dd5c41d1bca4269a`。取りまとめが差分を読み、内部の連言の証明書（`andGoal`）は交換の構成子に入らず、書き出しで拒否されること（交換の形は変わらないこと）を確かめた。

## 任意の義務の打切りの扱い（調査）

基準は `564c806da`。R50-L.14 の独立レビュー中-2 を調べた。追加の枝の事実が要らない本体でも、Lean の厳密な入口はその事実の自動探索が打ち切られると `unknown` になりうる。同じ例を Rust は受理した。Wasm 版で観測した 4 行は、比較用の応答の打切りである。Wasm 版の厳密な入口は受理した。

### Lean が打切りを残す理由

`branchProofs` は既存の外側の事実を引き継ぎ、条件の真偽から得る追加候補には採否の前に鍵を振る。追加候補の `.proved` と `.unknown` は案内に残し、`.rejected` はその鍵に証明書が供給された場合だけ残す。L-R10b.a の記録は、`unknown` と明示の証明書を残す理由を、打切りと拒否の診断を保持するためと明記している。未検査の候補を型付けの証拠にすることは禁じ、枝に渡す各事実を `factsEntailedAt` で独立に再検査する。残した事実が証明できず、ほかにも再検査を通る案内がなければ本体は受理されない。採否によらない鍵の番号付けは R50-L.09 の処置（`127115380c`、K15）で固定した。[CheckInfer.lean:255–266](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L255-L266)、[CheckOpenInfer.lean:262–273](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean#L262-L273)、[CheckSupport.lean:113–129](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSupport.lean#L113-L129)、[L-R10b の計画 §7.2.6](../../r10b/lean/plan.md#726-20の結合と29の全層の事実)、[証明書の鍵 K15](../certificate-keys.md)

この診断は、証明書の不正、会計の手数超過、係数の表現外を区別する。案内を再検査できなかったときは、`guideDecision` が確認済みの不正を打切りより優先し、会計が先に止まった操作列から不正を断定しない。公開入口の `unknown` には実際の打切りが対応する。01-12 は、枝の追加候補を除く条件を「`rejected` で外部の証明書がない」と記す。R50-L.14 の直前の内部探索は、証明書を生成できれば空の操作列を添え、生成できなければ閉じた証明書候補へ進んだ。L.14 が探索そのものを計上し、その打切りを `unknown` にしたことで、証明書を渡さない追加候補でも上記の経路を通るようになった。[01-12 の表層の検査と受理](../../../../design/01-spec/01-12-core-calculus.md#篩を含む表層の検査と受理)、[01-12 の操作の計上](../../../../design/01-spec/01-12-core-calculus.md#篩の係数と基本操作の計上)、[07-04:537](../../../../design/07-quality/07-04-formal-semantics.md#L537)、[L70 の診断の記録](../../l70/e/results.md#L219-L232)、[CheckDiagnostics.lean:74–130](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDiagnostics.lean#L74-L130)、[CheckEntrypoints.lean:17–20](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckEntrypoints.lean#L17-L20)

`falseOk` は条件に使う `and` の篩付き候補 `condAs` を作るかどうかの判定である。篩 `not (v = true) or (F₁ and … and Fₙ)` を持つ結果型を選ぶ候補では、短絡時のリテラル `false` がその篩を満たすことを `E_Refine` で検査する。閉じた評価は目標全体の閉性を要求するので、右の選言に自由変数があると、左の選言だけで真と分かる式にも探索が要る場合がある。R40-L.16 で加わった `falseOk` は `.unknown` でもこの候補を残し、供給証明書のない `.rejected` では候補を作らない。R40-L.16 の記録は、篩付きの版が任意で、その版を使う場合は偽の子の検査が要ることを説明している。`falseOk` に固有の打切り診断の理由は記録に見つからなかったが、候補を残して独立検査で診断する構造は `branchProofs` と同じである。素の `Boolean` を返す案内もあるため、この打切りで本体が不受理となるのは篩付き候補を使い、別の案内が通らない場合である。[R40-L.16 の条件の連言](../../r40/r40-l.16/results.md#L49-L61)、[CheckInfer.lean:684–730](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L684-L730)、[CheckOpenInfer.lean:691–737](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean#L691-L737)、[ClosedEvaluation.lean:129–145](../../../../../formal/Benitoite/Release/Refinement/ClosedEvaluation.lean#L129-L145)

生成された `CertificateDraftInfer` は追加候補を `branchFact`、上記の偽の子を `andFalse`、右辺の部分型を `andSubtype` と記す。収集では保留した事実を仮定した後続の照会も調べ、依存を記録する。内部探索の `stepsExhausted` は、応答がなければ `pending`、証明書を得られなかった応答があれば `declined` になる。供給済み証明書での打切りは `stopped` である。採用経路の検査では保留だけで得た事実を証拠に使えない。[CertificateDraftInfer.lean:491–502](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateDraftInfer.lean#L491-L502)、[同:877–894](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateDraftInfer.lean#L877-L894)、[CertificateScanBase.lean:157–191](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateScanBase.lean#L157-L191)、[交換の署名 C2・C3](../signatures.md#L9-L41)

### Rust の対応する経路

| 場面 | 事実の取り扱いと根拠 |
|---|---|
| `if` / `else if` | `if_expr` は真の枝で `push_if_true_facts` を呼ぶ。条件が `and` ならその葉を順に処理し、各葉で `push_branch_fact` を呼ぶ。偽の枝では条件の型を `false` で開く。同じ文脈を後続の `else if` に渡す。[generate.rs:1306–1384](../../../../../crates/benitoite/src/typeck/generate.rs#L1306-L1384) |
| 短絡 `and` / `or` | `binary` は右辺の型付けに、左辺がそれぞれ真・偽のときの事実を `push_branch_fact` で登録する。演算子の結果の基の型は `Boolean`。Lean の `condAs` に合成する `false : b` と同じ義務は作らない。[generate.rs:1105–1115](../../../../../crates/benitoite/src/typeck/generate.rs#L1105-L1115)、[同:1240–1257](../../../../../crates/benitoite/src/typeck/generate.rs#L1240-L1257) |
| `match` のガード | `pattern_ext::guard` はガードの `Boolean` への適合と空の効果を制約にし、真の腕で使う事実は別途 `push_branch_fact` に登録する。Lean の `inferArmsFuel` は選んだ篩付き Boolean としてガード自体を再検査する。この検査はその案内で必須であり、ここでいう任意の追加候補には含めない。[pattern_ext.rs:195–222](../../../../../crates/benitoite/src/typeck/pattern_ext.rs#L195-L222)、[CheckInfer.lean:934–945](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L934-L945)、[CheckOpenInfer.lean:941–952](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean#L941-L952) |
| `match` のパターン | `resolve_pending_arm_facts` は確定した照合値の型・パターン・欄から事実を構成する。この経路に枝の事実を得るための証明探索はない。ガードから得る事実には上の経路を使う。腕の型・効果・網羅性はそれぞれの検査項目である。[context.rs:2890–2937](../../../../../crates/benitoite/src/typeck/context.rs#L2890-L2937) |

`push_branch_fact` が登録した候補は `resolve_pending_facts` で確定する。後者は開いた各原子に、元の原子との構文上の一致、比較演算子の同値の形、計上付きの閉じた判定を調べる。閉じた判定の `Err(ProofStop::StepsExhausted)` はここで `.unwrap_or(false)` により、その判定から証拠が得られなかった場合として扱う。構文上の一致か比較の形で証拠があれば、その原子は使える。いずれの根拠もない原子が一つでもあれば、登録した連言は全体を採用せず、文脈は仮の `Fact(True)` と同じになる。この処置から本体の診断は発行しない。Lean は追加候補ごとに採否を決めるため、ここで一致するのは証拠を得られなかった任意の候補を扱う方針である。[refine_ctx.rs:159–190](../../../../../crates/benitoite/src/typeck/refine_ctx.rs#L159-L190)、[同:208–234](../../../../../crates/benitoite/src/typeck/refine_ctx.rs#L208-L234)、[context.rs:2834–2888](../../../../../crates/benitoite/src/typeck/context.rs#L2834-L2888)

必須の篩の判定では、同じ停止を `UnknownReason::StepsExhausted` に写す。型検査がその義務の `Decision::Unknown` を受け取ると E0475 を出して拒否する。02-05 は必須の篩の判定の上限と E0475 をこの経路について定める。[outcome.rs:174–181](../../../../../crates/benitoite/src/proof/outcome.rs#L174-L181)、[context.rs:3559–3576](../../../../../crates/benitoite/src/typeck/context.rs#L3559-L3576)、[02-05 の篩の判定と診断](../../../../design/02-impl/02-05-typechecker.md#篩の義務から判定への接続)

### 再採取した結果

C17 の `status="required"` は未証明の照会を表す。役割は別欄の `obligation` にあり、`required` は必須、`branchFact` は枝の追加事実、`andSubtype` と `andFalse` は篩付き `and` の部分型と偽の子、`join` は合流の向きである。[C17 の観測](../signatures.md#c17-lean-のバッチ入口)

| 対象 | 観測 |
|---|---|
| Wasm 版の厳密な検査 | `--proof-steps 100000`、倍率と照会の指定なしで終了 0、`result.ok=true`。定義 68、実装 3。 |
| Wasm 版の交換 | 比較用上限 1,000,000 で、収集は終了 0、照会 80 行。応答は証明 30、反例 22、`UnsupportedKey` 24、`stopped/comparisonStepsExhausted` 4。停止した 4 行はすべて `branchFact`。照会時の `status` は `required`、優先度は 0、`dependsOn=[]`、目標の先頭は選言。各応答は 1,000,000 手を使用した。 |
| Wasm 版の一巡後 | 全 6 候補の証明書表で実入口が受理し、対象本体では優先度 0 が選ばれた。証明書の拒否 0 行、追加照会 0 回。上の 4 行は最終の照会観測から消え、応答と `comparisonLimitExceeded` に残った。報告は `result.ok=true` かつ `stage=failed`、`reason=comparisonStepsExhausted`、終了 1。 |
| 旧バッチ | 81 入力中、Rust が受理した 39 を厳密に検査し、42 は Rust 側の拒否により対象外。終了 0、定義・実装と標準本体を合わせて一致 176、不一致 0。任意の打切りによる受理差を観測した入力は 0 件。照会なしの検査なので、候補の途中での打切り件数は数えていない。Wasm 版はこの 81 入力に含まれない。 |
| L.14 の旧バッチとの照合 | 基準版の不一致 4 判定のうち `unknown` は `json-pure-same fn:584` の 1 入力・1 定義。その位置 `[0,10,1]` の最初の停止は `obligation=required`。他の 3 判定は `rejected`。この比較で任意の停止に帰せる受理差は確認できなかった。 |

Wasm 版の停止位置は `[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1,0,0,2]` の番号 11・22 と、`[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1,1,0,0,2]` の番号 12・24 である。照会と応答は `basis` と `(path,index,candidate)` で照合した。前掲の二版比較でも同じ 4 行が止まっている。基準版には別に Wasm 版で `required` 48 行、純粋 3 件で各 `required` 36 行の停止があった。[照会の照合台本](compare_queries.py)、[R50-L.14 の旧バッチ](../r50-l.14/results.md#json-で残った差)

Wasm 版で一巡を失敗にしたのは、`ProofRecheck.summarize` が義務の種別を問わず履歴の `comparisonExceeded` を全体の失敗にする処理である。4 行の初回の `status` からは、Lean の内部探索でも同じ照会が打ち切られたかは判別できない。Wasm 版は、追加候補の打切りで厳密な本体検査が不受理となる最小例とは別の経路を示す。[ProofRecheck.lean:56–61](../../../../../formal/Benitoite/Exchange/ProofRecheck.lean#L56-L61)、[同:253–302](../../../../../formal/Benitoite/Exchange/ProofRecheck.lean#L253-L302)

### 案

| 案と例 | 健全性と受理 | 処理系との一致と仕様への影響 |
|---|---|---|
| A. 証明書が供給されていない任意の追加候補に限り、自動探索の `stepsExhausted` でその候補を使わずに検査を続ける。再現例の `if c` は追加の事実を前提に入れず両腕を検査する。`andFalse` が止まれば対応する `condAs` を使わず、素の `Boolean` の案内を検査する。 | 少ない前提で案内を組み直し、全体の独立検査に成功した場合に受理する。追加の事実が必要な本体は、残る前提の下で必須義務を証明しなければ通らない。探索の使用数・打切りと供給済み証明書の診断を保持する。 | 任意の事実の失敗を本体の拒否に直結させない点で Rust と揃う。01-12 の推論手順に、未供給の追加候補を除く条件と篩付き `and` の候補選択を明記する。型付けの規則、`Entails`、証明書検査、必須義務の三値の判定は現行のものを使う。 |
| B. 厳密な検査では現行の診断を保ち、交換で同じ鍵を照会して証明を求める。たとえば再現例の追加事実に同じ前提と目標の証明書が得られれば、交換で再生する。 | 証拠があれば独立に再検査できる。厳密な入口での受理範囲は現行どおりで、再現例の 1 手では `unknown` が残る。Wasm 版の交換はすでにこの経路を試し、4 行の打切りで失敗した。 | 厳密な入口の受理差は残る。01-12、判定規則、交換手順の変更は不要。 |
| C. 比較用の上限に限り、Wasm 版の 1,000,000 手をたとえば 2,000,000 手に上げる。増えた分を計上し、同じ値で応答と再生を行う。 | 比較で証明が得られれば再検査できる。提案例の上限で閉じるかは未実施。本番の厳密な入口には影響せず、比較の所要と上限超過件数に影響する。 | 本番での受理差は残る。共通の比較倍率の変更は既存の欄と手順で行える。任意と必須に比較用の別枠を設けるなら、照会・応答・再生で同じ上限を使うよう C2 を改める。いずれも 01-12 の型付けや必須義務の判定規則は現行のものを使う。 |

A を推す。追加の事実を使わずに型付けできる入力を独立検査で受理でき、Rust で観測した挙動に近づくためである。対象は `branchFact` の追加分と任意に作る `andFalse` の候補に絞る。継承した事実、必須義務、供給済み証明書、係数の表現外には現行の診断を適用し、`andSubtype`・`join` や選んだガードの型の扱いは個別に検討する。

A だけでは Wasm 版の一巡の失敗は解消しない。交換では、採らなかった候補の停止も鍵・使用数・理由を残す。失敗の集計を変えるなら、保留に依存しない経路を完全な証明書表で再検査し、必須義務の未解決と証明書の不正を独立に検出できると確かめたうえで、C17 の一巡の完了条件を決め直す必要がある。C3 が定める任意の `declined` 後の分岐と、現在の C17 の比較失敗の扱いを照合する判断である。[C3 の応答と採否](../signatures.md#L41)、[C17 の比較報告](../signatures.md#L249-L259)

### 局所の再現と採取資料

作業木の `target/r50-l14b-optional` を `<調査先>` とする。以下の `L` は前掲のロック付き入口である。Lean の実行は `formal/` から一つずつ行った。Rust の実行には既存の `<cargo-target>/debug` の実行ファイル・ライブラリを使った。

`L env lean -M 12288 ../target/r50-l14b-optional/OptionalFact.lean` は終了 0。定義 `probe` は `CheckDeclarations.checkDef` で検査した。順に、上限 1・追加候補ありで `[0,0,1]` の `proof accounting stopped`（`unknown`）、上限 1000・候補ありで受理、上限 1・候補なしで受理した。`falseLiteralProof` の目標は両方の上限で `closedTrue=false`、上限 1 で `unknown (some stepsExhausted)`、1000 で `proved` であった。後者は `falseOk` に渡る形の論理の問い合わせだけを検査する対照である。

```lean
import Benitoite.Release.Refinement.Surface.CheckDeclarations

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

private def q (limit : Nat) : Check.Input :=
  let program : Surface.Program := {defs := fun _ => none, cons := fun _ => none}
  { D := program.declarations
    builtinSource := .custom {
      sig := fun _ => none, delta := fun _ _ _ _ _ => none
      ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False
      isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False
      refGet := "get", refSet := "set" }
    opPrim := fun _ _ => none
    formation := { atoms := [], ctors := fun _ => [] }
    defs := []
    proofSteps := limit }

private def eqBool (v : Term) (b : Bool) : Pred := .compare .boolean .eq v (.boolean b)

private def probe (limit : Nat) (hasFact : Bool) : Surface.Def :=
  let bool : Ty := .base .boolean
  let condition : Ty := if hasFact then .refined bool (.or (eqBool (.var 0) false) (eqBool (.var 1) true)) else bool
  let arm := Block.last .unit
  { tparams := [], neffs := 0, names := ["x", "c"], params := [bool, condition]
    ret := .base .unit, eff := .empty, proofSteps := some limit
    body := .last (.ite (.local 0) arm arm) }

#eval ([ (1, true), (1000, true), (1, false) ].map fun (limit, hasFact) =>
  CheckDeclarations.checkDef (q limit) [0, 0] (probe limit hasFact))

private def falseLiteralProof (limit : Nat) :=
  let Γ : Ctx := [some (.base .boolean)]
  let goal := Pred.or (.not (eqBool (.boolean false) true)) (eqBool (.var 0) true)
  let proof := CheckInfer.logicProofAt {searchLimit := limit} Γ [] [0, 0, 1, 2] 0 goal
  (goal.closedTrue, proof.result limit [] goal)

#eval (falseLiteralProof 1, falseLiteralProof 1000)
```

`<cargo-target>/debug/benitoite check <調査先>/optional.bnt` は終了 0、出力なし。必須の対照 `required.bnt` は同じコマンドで終了 2、3 行 10 列の `return x` に `E0475: the refinement condition could not be decided within the proof steps` が出た。

```text
@proofSteps(1)
function probe(x: Boolean, c: Boolean{v | v = false or x = true}) -> Unit
  if c then
    ()
  else
    ()
  end if
end function

function main() -> Unit
  ()
end function
```

```text
@proofSteps(1)
function need(x: Integer) -> Integer{v | 0 < v}
  return x
end function

function main() -> Unit
  ()
end function
```

`rustc --edition=2024 -L dependency=<cargo-target>/debug/deps --extern benitoite=<同じディレクトリの libbenitoite の rlib> <調査先>/closed-meter.rs -o <調査先>/closed-meter` と実行はいずれも終了 0。真・偽の両方で `Err(StepsExhausted), StepUsage { limit: 1, used: 1, reserved: 0 }` だった。

```rust
use benitoite::proof::{
    closed::closed_true,
    steps::{with_meter, NoRecord, Phase, ProofStop},
};
use benitoite::types::refine::{Comparison, Pred, Sort, Term, TermVar};

fn eq_bool(left: Term, right: bool) -> Pred {
    Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left,
        right: Term::Boolean(right),
    }
}

fn main() {
    for value in [true, false] {
        let opened = Pred::Or(
            Box::new(eq_bool(Term::Boolean(value), false)),
            Box::new(eq_bool(Term::Var(TermVar::Bound(0)), true)),
        );
        let (result, usage, _) = with_meter(1, NoRecord, |meter| closed_true(&opened, Phase::Input, meter));
        assert_eq!(result, Err(ProofStop::StepsExhausted));
        println!("{value}: {result:?}, {usage:?}");
    }
}
```

`crates/benitoite/` から既存の `desugar_export` の試験実行ファイルを `BENITOITE_DESUGAR_DIFF_DIR=<調査先>/stream-confirmed <試験実行ファイル> export_desugar_corpus --exact --ignored --nocapture` で起動した。三つの `named-programs-*.inputs.tmp` で `"name":"random-1.bnt"` を確認してから、起動した子に終了を指示した（SIGTERM、終了値 -15）。[束を作る台本](../r50.17p/inputs.py) の `golden_stream` で golden 832 行を読み、`plan._scope` が空の 808 入力を入力順に選び、その 10 件おきの 81 件と、`json-wasm-same` のみをそれぞれ `write_bundle` で書き出した。golden の三文書は前掲の採取資料と同じ照合値であった。

`L env python3 -B <unit>/../r50-l.14/measure.py .lake/build/bin <cargo-target>/debug/examples/answer_proof_queries <調査先>/bundles <調査先>/comparison --seconds 60 json-wasm-same batch-81` は終了 1。Wasm 版の再検査は 26.655 秒、バッチは 4.959 秒。照会なしの `L env .lake/build/bin/surfaceCheck <束の corpus.json> <同 builtins.json> <同 stdlib.json> golden testdata/packages/json-wasm-same <調査先>/wasm-strict.json --proof-steps 100000` は終了 0、`result.ok=true`。停止した照会の照合には `compare_queries.py` の `exchange` を用いた。

| 採取資料（`<調査先>` からの相対パス） | バイト数 | SHA-256 |
|---|---:|---|
| `lean.log` | 589 | `1961e0a2f3aa2fc7d64109a5c8bb92b02c7891d58b74000ac23ad1ff2527adad` |
| `comparison.log` | 988 | `c1f873de3d9f74e6ba321c03e284ec8260d7663a868293695a8dee336371ac85` |
| `bundles/manifest.json` | 5,083 | `fe61ebdfd8dfaf6be2e6478439151d710d4c9d398b12eba68fd61b0070a7f2b2` |
| `comparison/batch-81/report.json` | 91,594 | `02f2936c8783e608a011f34566a165dd2bbac3614b7ccf75656ea3f5a4f5b197` |
| `comparison/json-wasm-same/initial.json` | 26,596,026 | `00406843cf5bfe24020dc2d974105f500b16d1816f663dd4ad1cf25b39cc0380` |
| `comparison/json-wasm-same/queries/queries.json` | 254,451 | `7e7a5f409e9c4c2a1ab7f63b4a1bdb8cce1230e91be234e9ff797aa7bacb3d5a` |
| `comparison/json-wasm-same/answers.json` | 12,255,370 | `d5021d9a0d33a78ceba1e4e8525f3596d78415c858d95d235d11d918b35c1722` |
| `comparison/json-wasm-same/final.json` | 27,026,584 | `12b5208ed9dba7b88dd3977724643dfabb2df9c5a1cc5039e2d61fea64ac4e1b` |
| `wasm-strict.json` | 1,366 | `fb38a22bbc96e312cecb88261bdc7a9fe25368ea928b319a133db5f3a0f42646` |

掲載した Lean の再現を抜き出して同じ入口で再実行し、終了 0 で同じ判定を確認した。差分の検査 `git diff --check` は終了 0。指定の B_WORK からの Rust の差分を対象にした `.unwrap()`・`.expect(`・整数への `as` の検査は grep 終了 1、該当 0 行であった。追記先は本記録だけである。案の実装、作業末の work、sandbox 外の試験、別機、全比較は未実施。採取資料と局所再現の一時ファイルは `<調査先>` ごと削除した。
