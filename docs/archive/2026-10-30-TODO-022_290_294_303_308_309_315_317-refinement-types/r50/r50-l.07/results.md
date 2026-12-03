# R50-L.07 の結果

基準 B_WORK は `adf405c71ea8d01b346c6a3fdab20af3d4b706cb` である。対象は L70 #18・#20・#29・#30 と、2026-11-23 に追加された応答契約の存在の条件である。

## 変更先

| ファイル | 変更 |
|---|---|
| `formal/Benitoite.lean` | 既定ビルドに `Exchange/ProofRecheckSound` を直接追加 |
| `formal/Benitoite/Exchange/CheckInput.lean` | 正規名の準備で資源照会の署名を照合し、同じ準備から完成表と照会の証拠を得る補題を追加 |
| `formal/Benitoite/Exchange/CompletionAgreement.lean` | 完成表の七射影を使う結合と値の条件の移送、生成行と重ならない標準の δ、資源の範囲の種類、要求とポートを返す資源照会の署名の照合 |
| `formal/Benitoite/Exchange/CompletedResponse.lean` | カタログの応答契約の構成と、正規名で準備した同じ核と完成表について応答の証人を得る補題 |
| `formal/Benitoite/Exchange/ProofRecheckSound.lean` | 証明書表の再検査の健全性、完成表での型付け、実入口の受理から応答契約の存在を示す系 |
| `formal/Benitoite/Exchange/CompletedResponseExamples.lean` | 応答契約の射影の例と、取得関数を含む実入口の固定例 |
| `formal/tests/ResourceQueryPreparation.lean`・`scripts/check-formal.sh` | 実カタログの受理と壊した署名の拒否を、標準の準備の試験に追加 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 資源照会の検査、証明書の再検査からの接続、応答契約の存在を記載 |
| この記録 | 完了条件、検査、後続への対照、レビューの処置を記録 |

## 証明書の再検査

`Benitoite.Exchange.CheckInput.proofRecheck_sound` は、正規名の準備と、証明書表を与えた `ProofRecheck.checkTable` の成功から、同じ材料について `CheckedUnder` と `Accepted` を得る。再検査は既定の上限と関数に明記した上限を変える。明記した上限は表層の関数宣言の欄なので、上限を変えると宣言表にも差が生じる。各定義と実装の検査の成功を取り出し、型付けが読む欄が等しいことを使い、準備で得た元の宣言表の拡張と合わせる。

## 完了条件

| 項目 | 結果 |
|---|---|
| 同じ実入口からの `CheckedUnder` と `Accepted`（L70 #20） | `Benitoite.Exchange.CheckInput.proofRecheck_sound` が、比較用の上限を含む証明書表の再検査の受理から、同じ準備で得た本体と入力の両方の証拠を導く |
| 七射影・宣言の実現・L.06an の二定理（L70 #18） | `Benitoite.Exchange.CheckInput.proofRecheck_completed_sound` が任意の再検査の受理について、七射影と宣言の実現から同じ結合先 `P` の完成表 `B` での型付けと効果を導く。資源付きの結論には応答契約を使う。`Point.x` の例では同じ `P`・`B`・応答に `checkCanonical_complete_sound` と `checkCanonical_resource_sound` を適用した |
| 取得関数（L70 #30） | 任意の正規名の準備について `Benitoite.Exchange.CheckInput.prepareCanonical_wellFormed` の `accessors` 射影から `AccessorOk` を得る。`Point.x` の固定例で、通常定義に隠れていないことと構成子の存在を照合して適用した |
| 応答契約の存在 | `Benitoite.Exchange.CheckInput.checkCanonical_response_exists` が任意の実入口の受理について、四定理と同じ `P`・`B` で応答契約と `StandardModel.Completion` を与える。`Benitoite.Exchange.CheckInput.proofRecheck_response_exists` は再検査の受理から同じ準備の完成表で応答を構成し、型付け・効果・資源付きの保証を併せて導く |
| 消去・外部・標準本体・取得関数（L70 #29 を含む） | 「後続への対照」に渡す証拠を挙げた |

## 準備と完成表の接続

比較用の上限で受理した操作列は、元の上限を超え得る。`prepareCanonical_basis_exists` と `prepareCanonical_resource_queries` は、正規名の準備の成功から同じ入力の `CanonicalBasis` と資源照会の結果型の証拠を取り出す。元の上限で実入口が受理した場合は、`checkCanonical_basis_eq_prepared` が四定理の基底と準備から得た基底の一致を示す。

`forPrepared` は準備した核の値の条件を七射影で完成表へ移す。資源型の `valKind` と、生成行と重ならない標準の δ は完成表から得る。要求取得とポート取得の結果型には、取りまとめが許可した準備の照合 `checkResourceQueryShapes` の証拠を使う。これらを合わせ、実入口と再検査の受理について「完了条件」の応答の存在を示した。

## test-audit の作成時の関門

| 問い | `accessorWitness` |
|---|---|
| どの契約を守るか | 正規名の実入口と証明書再検査が受理した同じ `Point.x` に、表層の整形式から `AccessorOk` を供給できること。資源照会の署名を照合した同じ核と完成表に、応答契約と二つの健全性の定理を適用できること |
| どの退行を捕まえるか | 結合した実入口で取得関数が抜ける、通常定義に置き換わる、あるいは取得関数を含む核について同じ表で型付け・応答契約を構成できなくなる |
| 既存の試験との差 | `nicknameAccessor` は脱糖時の結果型を照合し、従来の応答例は空の利用者プログラムを使う。取得関数を含む受理済みの材料に対する同じ証拠の構成をこの例で確かめる |
| 本番の差し込み口を要するか | 要しない。正規名の準備、実入口、再検査、整形式と完成表の証明を呼ぶ |

## 検査

`L` は `<repo>/formal` で、共有のロックの置き場を指定して、ロックの包み（`lake-locked.sh`） に引数を渡す呼出しである。単一ファイルの検査には `-M 12288` を指定した。ビルド前の空きは 50 GiB 以上だった。最大常駐量は未取得である（計画上の非採取）。

| 対象 | コマンド | 結果 |
|---|---|---|
| 完成表・再検査・取得関数の局所検査 | `L env lean -M 12288 Benitoite/Exchange/CompletedResponseExamples.lean` | 終了 0、`catalog response witness: delta=80 IO=47 resource=16`、`accepted accessor: Point.x`、`[lake-locked] wait=0s run=3s rc=0` |
| 既定ビルド | `L build` | 終了 0、`Build completed successfully (2743 jobs).`、`[lake-locked] wait=0s run=10s rc=0`。 `sorry` を使う宣言の警告と `sorryAx` は 0 件 |
| 証明書を利用する実入口と負例 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 既定ビルド後に 32 起動、終了 0（11.67 秒）。`handwritten: used=1 unused=5, preserved certificate and action`。同じ表は `strict-same-table: exit=0 result={'ok': True}`、必要な行を欠く表は `strict-missing-row: exit=1`。前提・鍵・操作列の破損も拒否した。実行ファイルの SHA-256 は基準と同じ `4c828cf30f02d8e4f33bcc01ff4bf3c6371f60a6ed0c1266a8244fdeb21fa2a1` |
| 公理 A-L | `L env lean -M 12288 <tmp>/benitoite-r50u-axioms.lean` | 終了 0。26 件の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件。下に出力を載せる |
| 差分の空白 | `git diff --check adf405c71ea8d01b346c6a3fdab20af3d4b706cb` | 終了 0、出力なし |
| Rust の規約の差分 | 下記 | 該当 0 行。パターンに一致せず `grep` は終了 1 |

```sh
git diff adf405c71ea8d01b346c6a3fdab20af3d4b706cb -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

この節は初回実装時の検査を記録する。担当者による作業末の work、sandbox の外の試験、別機での実行、全比較は未実施である。表層の推論・検査を変更していないため、走査の生成器の `--check` は未実施である。独立レビュー後の再検査は「レビューの処置」に記録した。

既定ビルドの最初の起動は、共有ロックを取得する前に待機を中断した。取得関数の局所検査では、最初に例の型宣言と組込みの構成子メタデータの不一致を検出した。構成子の表示名を揃え、上表の局所検査と既定ビルドで成功を確認した。

### 公理の出力

対象の各宣言を `#print axioms` で検査した。

```text
'Benitoite.Exchange.CheckInput.proofRecheck_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.ResourceQueryShapes' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.checkResourceQueryShapes' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.complete_fields_of_static' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CompletionAgreement.values_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.linked_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalog_delta' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.complete_plain_resource' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.CompletedResponseExamples.forPrepared' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.CompletedResponseExamples.fromCatalog' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.CompletedResponseExamples.fromCatalog_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Release.Refinement.CompletedResponseExamples.checkShape' depends on axioms: [propext]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.accessorWitness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.acceptedAccessorCompletion' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CheckInput.require_ok' does not depend on any axioms
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Release.Refinement.CompletedResponseExamples.SignatureShape' does not depend on any axioms
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.accessorInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.accessorBuiltins' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CheckInput.bindUnit_ok' does not depend on any axioms
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.AcceptedCompletion' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.checkQueryArgument' depends on axioms: [propext]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.AccessorConnection' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
[lake-locked] wait=1171s run=4s rc=0
```

## 後続への対照

| 受け手 | 既存の証拠 |
|---|---|
| R50.11 | 外部宣言と利用者の record/data の正例、未知型と型引数の個数違いの負例は `CheckInput.lean` の `userExternal`・`rejectsExternal`。外部の負例と宣言不足の対照は [R50-L.05](../r50-l.05/results.md) |
| R50.11・R50.15a・R50.15 | 保持した標準本体の宣言との結合は `CheckInput.lean` の `linkedSuper`、束の実体と証明書待ちの件数は [R50-L.06 の受け入れ](../r50-l.06/acceptance.md)、準備が標準本体を読むようにした後の対照は [R50-L.06as](../r50-l.06as/results.md) |
| R50.15a・R50.15 | 取得関数の結果型は `UserRefinedEntryExamples.lean` の `nicknameAccessor` |
| R50.15a・R50.15 | ラムダ内の一律の消去の反例は L70 の基準 `73585979113c7acf25b38673f9c2c52d1d38dfaf` で検査済み。現行では `ProgramGuarantees` が応答引数を取るため検査に通らない。反例の意図と、現行で通った `SafeCheckErasureExamples.lean` の `checkedBody_erased`・`lambda_retained`・`variable_retained` を渡す。 [`CheckErasureBoundary.counterexample`](../../l70/e3/obstruction.lean) |
| R50.15a・R50.15 | 任意の核の型を構成子の欄へ代入しても文脈形成を導けない反例は、本単位の作業木（B_WORK と本単位の差分）の定義で終了 0。 [`PatternContextObstruction.obstruction`](../../l70/e3/pattern-context-obstruction.lean)・[独立レビューの探りの結果](../../reviews/RV-R50-L.07.md#探りの結果) |

L70 の `obstruction.lean` は `L env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/l70/e3/obstruction.lean` で終了 1（4 秒）だった。行 158 と 323 は、現行の `ProgramGuarantees P B σ` が `Builtins.StatefulResponses → Prop` である箇所に旧言明を使っている。再帰深さの上限と型付けの欄の不足も報告された。

## 続き（準備についての補題）

この節は準備について補題だけを追加できた時点の経過を記録する。残っていた資源照会の証拠と応答契約の存在の系は、次の「続き（資源照会の検査と応答の存在）」で示した。

同じ B_WORK で、`formal/Benitoite/Exchange/CheckInput.lean` に補題を追加した。`prepareCanonical_basis_exists` は、正規名の準備の成功から、結合先と全件表の七射影を含む `CanonicalBasis` の存在を導く。`checkCanonical_basis_eq_prepared` は、同じ準備について選ぶ構成が従来の入口の構成と一致することを示す。従来の構成の定義を保つため、準備の証拠を取り出した後の構成を新しい補題で組み立てた。

`proofRecheck_completed_sound`（現 `ProofRecheckSound.lean`）は、任意の準備成功と同じ材料の再検査の受理から、同じ結合先 `P` の整形式・完成表 `B` での型付けと効果・表層の `Accepted` を導く。静的な結論は δ と応答の選び方によらない。資源付きの `ProgramGuarantees`、`CoreAssumptions`、`TargetAgreement` には、同じ完成表の `CompletedResponseContract` を使う。根拠は `CheckInput.prepareCanonical_completed_sound` である。

### 資源照会の検査を準備に加えた理由

`checkAssumedRowShape` は要求取得の引数、実行区分、潜在効果を照合する。結果型を照合する分岐は close に限る。ポート取得では実行区分と IO の形を照合する。要求取得の結果が `Benitoite.Network.Http.Request`、ポート取得の結果が `Integer` になる証拠は、この検査の成功から供給できない。

正規名の準備が使う署名は固定カタログから形成される。既存の `Lean.Json.parse` は `partial def` の `Lean.Json.Parser.anyCore` を呼び、正規名の変換も `partial def` の `CanonicalNames.rewrite` を呼ぶ。両関数の計算結果を証明に使う等式は現行の定義から得られない。既存の検査が返す証拠を調べ、固定カタログの計算で補う経路も検討した結果、準備の正規名の分岐で `checkResourceQueryShapes` を実行し、その証拠を `CheckedParts` に保持する変更が要ると判断した。この時点では準備の定義変更に取りまとめの判断が必要だった。許可を得た後、次節の変更で応答契約の存在を示した。

### 続きの検査

既定ビルドを始める前の空きは 48 GiB だった。この続きでリポジトリに試験は追加していない。結果型の対照は作業木の外で実行した。固定カタログで準備した空の入力を使い、一度に一行だけ `ret` を `Unit` に変更した。実行区分・引数・潜在効果・操作所属は元の行と同じである。この対照は行の検査を対象にする。変更したカタログを実入口が受理した件数には数えない。

| 対象 | コマンド | 結果 |
|---|---|---|
| 準備についての追加補題 | `L build Benitoite.Exchange.CheckInput` | 終了 0、`Build completed successfully (1156 jobs).`、`[lake-locked] wait=0s run=41s rc=0` |
| 既定ビルド | `L build` | 終了 0、`Build completed successfully (2743 jobs).`、`[lake-locked] wait=196s run=14s rc=0`、`accepted accessor: Point.x`。`sorry` を使う宣言の警告と `sorryAx` は 0 件 |
| 資源照会の二対照と計算の等式 | `L env lean -M 12288 <tmp>/benitoite-r50u-resource-shape.lean` | 終了 0、`[lake-locked] wait=659s run=2s rc=0`。下に出力を載せる |
| 公理 A-L | `L env lean -M 12288 <tmp>/benitoite-r50u-follow-axioms.lean` | 終了 0、新しい補題 5 件と取得関数の証人の計 6 件。公理は許容範囲、`sorryAx` は 0 件 |
| 証明書の実入口の対照 | この続きでは未実施 | 既定ビルド後の `surfaceCheck` の SHA-256 は、32 起動を確認した前回と同じ `4c828cf30f02d8e4f33bcc01ff4bf3c6371f60a6ed0c1266a8244fdeb21fa2a1` |
| 差分の空白 | `git diff --check adf405c71ea8d01b346c6a3fdab20af3d4b706cb` | 終了 0、出力なし |

```text
Network.Http.requestOf: assumed row accepted Unit; query refused: incorrect resource query result: Network.Http.requestOf
Http.listenerPort: assumed row accepted Unit; query refused: incorrect resource query result: Http.listenerPort
'Lean.Json.Parser.anyCore' does not have equations
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.rewrite' does not have equations
```

```text
'Benitoite.Exchange.CheckInput.prepareCanonical_basis_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_prepared' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_basis_eq_prepared' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_completed_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_completed_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletedResponseExamples.0.Benitoite.Exchange.CompletedResponseExamples.accessorWitness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

## 続き（資源照会の検査と応答の存在）

正規名の準備を変更できる範囲に、取りまとめの指定で二つの資源照会の署名の検査を加えた。`CheckInput.lean` の正規名の準備は、全件表の `Network.Http.requestOf` と `Http.listenerPort` の署名を `checkResourceQueryShapes` で照合し、証拠を私有の `CheckedParts` に保持する。入力固有の本文が資源照会を参照しない場合も、同じ全件表を検査する。

`ProofRecheckSound.lean` の `proofRecheck_response_exists` は、正規名での準備の成功と `ProofRecheck.checkTable` の受理から、同じ結合先 `P` と完成表 `B` の応答契約を構成する。値の条件は準備から供給し、全件表の七射影で移す。仮定側の純粋な応答の δ と `plainResource` は完成表の構成から供給する。契約を同じ `P`・`B` の静的な結論と資源付きの保証に使う。

`checkCanonical_response_exists` は、従来の実入口の成功についても四定理と同じ `checkCanonical_basis` に対し、`CompletedSimulationResponseContract` と移送に使う `StandardModel.Completion` を得る。親契約の二つの射影で `NamedCompletedResponseContract` と `CompletedResponseContract` を得る。四定理の言明は基準の本文と一致した。現行のカタログで実入口を通る `Point.x` の `#eval` は、準備が返した証拠から応答を構成する。

### 固定例と test-audit

| 問い | `formal/tests/ResourceQueryPreparation.lean` |
|---|---|
| 守る契約 | 正規名の準備は、固定のカタログを受理し、要求取得またはポート取得の結果型を `Unit` にしたカタログを該当の結果型の診断で拒否する |
| 捕まえる退行 | どちらかの結果型の照合を外して受理する場合、別の行や別の理由で断る場合に失敗する |
| 既存の試験との差 | `StandardPreparation.lean` の負例は本体の束縛と取得関数の照合を扱う。改変したカタログの資源照会の結果型を正規名の準備で拒否する対照は今回加えた |
| 本番の差し込み口 | 私有の準備関数でカタログ本文を明示し、本番は埋め込みのカタログ本文を渡す。試験は同じ関数に異なる本文を渡す。新しい公開の入口や交換の欄は設けていない |

`scripts/check-formal.sh` は標準の準備の固定例と並べて、このファイルを呼ぶ。当初の二つの負例は元の固定カタログの一行の `ret` だけを変更する。追加した負例は「レビューの処置」に記録した。

### 判定の回帰の検査

L.06ar の九つの固定例の Python ファイルを、候補版の実行器と同じ固定入力で全件実行した。出力先を作業木の外に置くため、試験のソースと固定入力を一時ディレクトリへ写した。

| コマンド（`python3 -B formal/tests/… -fv`） | 成功件数 | 実行時間 |
|---|---:|---:|
| `test_batch2_exchange.py` | 8 | 24.873 秒 |
| `test_batch3_exchange.py` | 6 | 34.254 秒 |
| `test_batch4_exchange.py` | 15 | 64.971 秒 |
| `test_batch5_exchange.py` | 8 | 52.895 秒 |
| `test_named_exchange.py` | 13 | 56.163 秒 |
| `test_extensible_exchange.py` | 22 | 79.924 秒 |
| `test_try_exchange.py` | 9 | 67.988 秒 |
| `test_range_exchange.py` | 9 | 12.531 秒 |
| `test_width_exchange.py` | 4 | 22.309 秒 |
| 合計 | 94 | 各行のとおり |

| 検査 | コマンド | 結果 |
|---|---|---|
| 実カタログと証人を含む既定ビルド | `L build` | 終了 0、`Build completed successfully (2743 jobs).`、`[lake-locked] wait=0s run=14s rc=0`。`catalog response witness: delta=80 IO=47 resource=16`、`accepted accessor: Point.x`。`sorry` を使う宣言の警告と `sorryAx` は 0 件 |
| C2 と生成した走査の照合 | `python3 -B formal/tests/test_certificate_scan.py` | 終了 0、`all expected C2 and strict-entry outcomes reached`。固定入力 18 件 |
| C3 と再検査 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 32 起動、終了 0。証明書付きの表は `strict-same-table: exit=0`、必須の証明書を欠く表は `strict-missing-row: exit=1` |
| 区間の独立固定例 | `python3 -B formal/tests/test_interval_exchange.py --output <tmp>/interval-fixtures` | 144 回、終了 0。定義数は 8・9・41・7・108、flow-containers の燃料 40 では除外 1、80 では除外 0 |
| 範囲の負例 | `python3 -B formal/tests/test_range_rejections.py --exports <採取先>/range-sources --output <tmp>/range-rejections` | 終了 0、`status: passed`。独立入力 15 件と Rust のみの拒否 1 件、定義 26、非 Top 56、準備拒否 0、必須判定の拒否 2、型付けの拒否 5、正例 8、既存差 1 |
| 台本と差分 | `bash -n scripts/check-formal.sh` と `git diff --check adf405c71ea8d01b346c6a3fdab20af3d4b706cb` | いずれも終了 0 |

範囲の負例には合わせの採取資料にある `export_range_sources` の出力を使った。実行器のビルド前の空きは 47 GiB だった。担当者による作業末の work、sandbox 外の試験、別機、全比較は未実施である。

### 束 1〜8

L.06ar の表と SHA-256 が同じ三文書を使った。束 7 には同じ二つの固定証明書を付けた。束用の一時実行器は、作業木の形式化を依存にして `L -d <tmp>/native build runBundles` でビルドした。出力は `Build completed successfully (2333 jobs).`、`[lake-locked] wait=352s run=2s rc=0` だった。 [L.06ar の採取資料](../r50-l.06ar/results.md#束-18-の検査)・[束 7 の証明書](../r50-l.06ak/results.md#束-7-の証明書)

`<tmp>/native/.lake/build/bin/runBundles <束番号> <input> <builtins> <operators>` は全 8 件で終了 0 だった。`agrees with the bundle file: true` と `negatives as expected: true` は各 8 件で、各束の件数は次のとおりだった。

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

### 準備の負例と公理

`L env /bin/bash -c …` の同じ起動で `lean -M 12288 --run tests/ResourceQueryPreparation.lean`、`lean -M 12288 --run tests/StandardPreparation.lean`、`lean -M 12288 <tmp>/Axioms.lean` を順に実行した。新規の負例 2 件と既存の負例 4 件はすべて指定の理由で拒否され、公理の出力 20 件は `propext`・`Classical.choice`・`Quot.sound` の範囲だった。`sorryAx` は 0 件だった。最初の起動は、試験用マクロを関数だけに展開すると Lean が既定引数を補い、変更した本文を渡せずコンパイルに失敗した。マクロを引数まで含む適用に展開するように直した。今回の実行器の `surfaceCheck` の SHA-256 は `56189d6bddb25c801da3b71cc7347c7caa287c0a7084a3e88eb301fac5b5fdec` である。

```text
incorrect resource query result: Network.Http.requestOf
incorrect resource query result: Http.listenerPort
standard accessor binding disagrees with its body: Benitoite.Range.CheckedInteger.minimum
input declaration overlaps standard key: fn:1
standard body awaits a certificate: Benitoite.Scope.checkEndpoint
unknown standard function body key: Benitoite.Option.map
'Benitoite.Exchange.CheckInput.prepareCanonical_resource_queries' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_basis_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_basis_eq_prepared' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_completed_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_completion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_completed_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_response_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_response_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.CompletedResponseExamples.response_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.CompletedResponseExamples.forPrepared' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkResourceQueryShapes' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.CheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.withStandardCatalog' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
[lake-locked] wait=452s run=4s rc=0
```

基準からの Rust の差分を前節と同じ式で検索し、該当は 0 行だった。指定された固定例と束で受理・拒否・件数の差はなかった。応答契約の存在の系を含む R50-L.07 の担当分を、上記の証拠とともに取りまとめへ渡す。

## レビューの処置

独立レビューの判定は「条件付きで可」（重 0・中 2・軽 5）だった。所見ごとの処置を以下に記録する。 [RV-R50-L.07](../../reviews/RV-R50-L.07.md)

| 所見 | 処置 |
|---|---|
| 中-1 | 07-04 に、正規名の準備の `checkResourceQueryShapes`、`proofRecheck_sound` が導く `CheckedUnder` と `Accepted`、`proofRecheck_completed_sound` による完成表への接続を記載した。空のプログラムの証人と任意の受理入力の証人をそれぞれ記載し、後者を `checkCanonical_response_exists` と `proofRecheck_response_exists` に対応させた |
| 中-2 | 「変更先」「完了条件」「準備と完成表の接続」を最終状態に揃えた。準備の定義変更の許可を待った経過は、その後に存在の系を証明したことを明記して残した |
| 軽-1 | 「後続への対照」の表に、消去の反例を検査した L70 の基準コミットと現行の検査で拒否された理由を記載した。文脈形成の反例は本単位の作業木で再検査して終了 0 だった |
| 軽-2 | `ProofRecheck.tables` が作った `checkTable` の判定を `summarize` が選び、実入口の `result` に返す対応を 07-04 に記載した。定理の適用先は `result` の `ok` であり、終了状態 0 には次の照会を受け付ける途中も含まれる。この対応を今回は実装の読み取りで確認し、`run` の反復に関する補題は追加していない |
| 軽-3 | 要求取得の結果を型引数のない別の data `Benitoite.Log.Record` に替える例、ポート取得を二つの不透明な引数にする例、ポート取得の行を削る例を追加した。行を削ると範囲規則と署名の照合が先に拒否する。資源照会の照合そのものが欠けた署名を拒否することは、準備済みの表からポート取得の署名だけを隠して確かめた |
| 軽-4 | 任意の正規名の準備の成功 `h` について、`(CheckInput.prepareCanonical_wellFormed h).accessors f c k accessor noDef cd declared` から `AccessorOk` を得る。必要な三つの探索結果 `accessor`・`noDef`・`declared` はこの射影の引数である。証明は既存の射影の適用一つで済むため、同じ形の補題の追加は省いた |
| 軽-5 | `proofRecheck_sound`・`proofRecheck_completed_sound`・`proofRecheck_response_exists`・`checkCanonical_response_exists` を `Exchange/ProofRecheckSound.lean` に移した。応答の構成と `forPrepared`・`response_exists` は `Exchange/CompletedResponse.lean` に移した。既存の完全名と定理の言明を保ち、既定ビルドは `ProofRecheckSound` を直接読み込む。空の入力の応答契約の射影と `Point.x` の固定例は `CompletedResponseExamples.lean` に残した |

### 追加した負例の test-audit

| 問い | 答え |
|---|---|
| 守る契約 | 要求取得は決まった data 名の結果を持ち、ポート取得は一つの不透明な引数を取る。照会の署名が欠けたカタログは準備で拒否し、資源照会の照合自体も欠けた署名を拒否する |
| 捕まえる退行 | data 名の比較、引数の個数の照合、署名の存在の検査が抜けると失敗する。準備と資源照会の照合は、それぞれ期待した診断の全文も照合する |
| 既存の試験との差 | `Unit` の二例は、結果型の種類の違いを検出する。追加の例は、同じ種類の別名、不透明な引数の個数、行の欠けを独立に変える |
| 本番の差し込み口 | 当初の負例と同じ私有の準備関数を使う。署名の欠けだけを検査する例は既存の `checkResourceQueryShapes` を呼ぶ。本番コードに試験のための変更は加えていない |

### 処置後の検査

既定ビルド前の空きは 47 GiB だった。コマンドの `L` は「検査」の定義を使う。

| 対象 | コマンド | 結果 |
|---|---|---|
| 既定ビルド | `L build` | 終了 0。 `Build completed successfully (2745 jobs).`、`[lake-locked] wait=0s run=7s rc=0`。 `catalog response witness: delta=80 IO=47 resource=16` と `accepted accessor: Point.x` を確認。 `sorry` を使う宣言の警告と `sorryAx` は 0 件 |
| 資源照会の正負例 | `L env lean -M 12288 --run tests/ResourceQueryPreparation.lean` 相当 | 終了 0。正例 1 件、準備の負例 5 件、照合関数の負例 1 件。出力は下記 |
| L70 の文脈形成の反例 | `L env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/l70/e3/pattern-context-obstruction.lean` 相当 | 終了 0、Lean の出力なし |
| 公理 A-L | `L env lean -M 12288 <tmp>/Axioms.lean` 相当 | 終了 0。 `ProofRecheckSound` を直接 import して「準備の負例と公理」と同じ 20 件を再検査した。出力は前掲と一致した。 `checkResourceQueryShapes` は `[propext]`、ほか 19 件は `[propext, Classical.choice, Quot.sound]`。 `sorryAx` と `Lean.ofReduceBool` は 0 件 |
| 実入口の四定理の言明 | `git show adf405c71ea8d01b346c6a3fdab20af3d4b706cb:<ファイル>` と現在の宣言を比較 | `checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation` の四つが一致 |
| 台本と差分 | `bash -n scripts/check-formal.sh`、`git diff --check adf405c71ea8d01b346c6a3fdab20af3d4b706cb` | いずれも終了 0。基準からの Rust の規約の差分は該当 0 行 |

正負例、反例、公理は `L env /bin/bash -c …` の中で表の順に実行した。まとめた呼出しは `[lake-locked] wait=0s run=5s rc=0` だった。行を削る試験の初回は、期待した資源照会の診断より先に範囲規則の診断が出て終了 1 だった。準備には先行する診断を期待し、資源照会の診断は照合関数の試験で確かめる形にした。

```text
catalog resource queries: accepted
Unit result: incorrect resource query result: Network.Http.requestOf
Unit result: incorrect resource query result: Http.listenerPort
different data result: incorrect resource query result: Network.Http.requestOf
second argument: incorrect resource query argument: Http.listenerPort
missing row: range rule without standard signature: Http.listenerPort
missing query signature: missing catalog signature: Http.listenerPort
```

作業末の work、sandbox 外の試験、全比較、束と固定例の再実行は、レビューの処置では未実施である。処置の確認と受け入れは取りまとめに渡す。

## 作業末の work（取りまとめ）

基準は `adf405c71ea8d01b346c6a3fdab20af3d4b706cb`。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base adf405c71ea8d01b346c6a3fdab20af3d4b706cb` |
| 選んだ単位 | formal_build（`cd formal && lake build`、`sorry` を使う宣言の拒否） |
| 終了状態と時間 | 終了 0、`selected checks passed`（ビルドは処置の後の既定のビルドで済んでおり、作り直しは無かった） |
| 記録 | 生のログ 398 バイト、SHA-256 `9ec0efd86ea3cc92ee2d0e49c5ed7cf9abaa5c307cb5bd32022b5cf23b71065f` |

独立のレビュー（[RV-R50-L.07](../../reviews/RV-R50-L.07.md)）は条件付きで可、処置の確認は可である。
