# K10-L.04　実装メソッドの明示属性を検査する Lean の入口

基準は `cfe5dc0808093b24b456d14af960f931b4d893e5`、枝は `m014/k10-l.04` である。

## 署名と検査の境界

`Header.proofSteps : Option Nat` と `SurfaceDef.effectiveProofSteps : Option Nat` は変更しない。数値の範囲は正の u64 とする。`SurfaceDef.toSurface`、`Input.validateMethodRanges`、`prepareCheckedParts` の署名に差はなく、`methodInput` は既存の `methodSteps` を実装名とメソッド名の組で引く。交換の拒否は既存の `Except String` で返す。整数 ID、`MethSig`、核の項の型は変更しない。

## 変更した定義

| 定義 | 変更と理由 |
|---|---|
| `Convert.lean` の `SurfaceDef.validateMethodProofSteps`、`SurfaceDef.toSurface` | 非公開の検査を追加した。実装に属する行の明示属性には両方の鍵と正の u64 の実効値の一致を要求する。版付きの読者を通らない型付きの材料にも同じ条件を課す。変換後の `Def.proofSteps` は通常の関数にだけ残す。メソッドの上限は脱糖とコアの署名には不要である。 |
| `Convert.lean` の `Input.validateMethodRanges` | 一律の拒否を、上記の検査と、実装名から型クラスを経てメソッドの宣言を探す既存の照合に置き換えた。宣言がなければ拒否し、範囲パラメータの種類列が異なる場合も拒否する。`desugar` が実装から導いた見出しと照合する処理は変更していない。 |
| `CheckInput.lean` の `bodyProofSteps`、`prepareCheckedParts` | メソッドの属性と実効値の照合は `operationProgram` 内の `validateMethodRanges` に集めた。実効値の範囲と鍵の重複・衝突は引き続き割当前に検査する。`methodSteps` を組み立てる時点では、利用者の実効値と宣言は照合済みである。同じ組で選択済みの値を引き、独立入力で属性と実効値の両方が未指定の本体だけが既定値または入口の継承指定を使う。標準の固定表はこの選択とは別である。 |

`ClassEntry.convert` と `Input.operationProgram` の型クラス宣言側の拒否は変更していない。上位クラス用の単位、操作および外部の署名には明示属性を追加していない。倍率を掛ける定義、`methodInput`、`MethSig`、`proofRecheck_sound`、`proofRecheck_completed_sound`、`prepare_sound`、`methodInput_sound` と表層・核の主定理の前提・結論・証明には差分がない。公理は追加していない。コンパイルと公理監査は未実施である。

## 対照の期待

[BodyProofStepsExamples.lean](../../../../../formal/Benitoite/Exchange/BodyProofStepsExamples.lean) の既存の交換対照を拡張した。版 20 の本文、版 10 の二つの表を既存の読者、正規化、形成に渡す。元の検査は `CheckAccept.checkProgramAccepted`、比較は `ProofRecheck.checkTable` を使う。二つの利用者実装は同じ型クラスの `meth:0` を持ち、両方の本体が篩付きの引数を要求する関数を呼ぶ。

| 行 | 元の入口・倍率 1 | 比較・倍率 10 |
|---|---|---|
| `impl:0 / meth:0`、明示 9,000 | `methodSteps` と照会の上限は 9,000 | 90,000 |
| `impl:1 / meth:0`、属性なし・所属の実効値 100,000 | 100,000。入口の継承引数 53,000 で上書きしない | 1,000,000 |
| `Benitoite.List.at`、標準の固定鍵 | 40,960 | 40,960。固定鍵の倍率は 1 |
| `impl:0 / meth:0` の必須の引数に妥当な証明書を与える | 9,000 手を受理し、9,001 手では同じ本体の位置で `proof accounting stopped` | 9,001 手と 90,000 手は受理する。90,001 手は同じ位置で停止する |

独立入力の対照では、`impl:1 / meth:0` の実効値だけを `null` に変える。`impl:1` は入口から 53,000 を継承し、`impl:0` は 9,000 のままである。脱糖用の `Def` にメソッドの属性がないことも照合する。

| 負例の行 | 一箇所の変更 | 期待する理由 |
|---|---|---|
| `missing-steps` | 明示属性付きの本体で `effectiveProofSteps` 欄を削除 | `missing exchange field: effectiveProofSteps` |
| `null-steps` | 同じ欄を `null` に変更 | `header.proofSteps differs from effectiveProofSteps` |
| `mismatched-steps` | 同じ欄を 9,001 に変更 | `header.proofSteps differs from effectiveProofSteps` |
| `class-declaration` | 実装メソッドに属性がない対照で、型クラスの宣言だけに 9,000 を加える | `method cannot declare proof step limit` |
| `superclass-unit` | 明示属性付きの行をメソッド名のない上位クラス用の単位に変更 | `proofSteps requires both implementation and method keys for an implementation member` |
| `missing-implementation` | 実装名を宣言にない `impl:2` に変更 | `missing implementation: impl:2` |
| `missing-method` | メソッド名を宣言にない `meth:1` に変更 | `missing implementation method: meth:1` |
| `mismatched-range` | 本体の範囲パラメータの種類を `[.host]` に変更 | `implementation method range parameters mismatch: impl:0/meth:0` |

型付きの `Input.operationProgram` にも `null-steps`、`mismatched-steps`、`superclass-unit` の材料を直接渡し、読者だけに照合を任せる退行を捕まえる。`ClassEntry.convert` は宣言属性の材料を直接与えても拒否する。版付き読者で先に止まる拒否と、準備で止まる拒否は CLI の報告でも分ける。

### 作成時の関門

1. 主となる境界は版付きの文書から表層の検査までである。検査入力の上限、同じ本体の照会、証明書の操作数による採否、準備の拒否理由を照合する。
2. 欄の欠落・`null` を継承する退行、宣言を無視する退行、メソッド名だけで一つの値を選ぶ退行、二値の不一致を受理する退行を分ける。倍率を二度掛けると 90,000 の上限の照合か、90,001 手の停止の照合が失敗する。
3. 既存の読者の例は宣言との照合や本体の検査を行わず、本体への割当の例は属性付きの実装メソッドを渡していなかった。別の例を増やさず、後者に行を加えた。既存の関数・標準鍵・重複の対照は残している。基準版のコードは明示属性を一律に拒否するため、基準でも `ok.json` を同じ入口で実行し、その理由で止まることを取りまとめが確認する。手元では再現していない。
4. 本番の公開範囲、試験用の引数、検査器の代用は増やしていない。CLI 用の JSON は同じ例から書き出し、表の値と証明書の会計は Lean の検査を使う。

## ソースで照合した名前

パスは `formal/` からの相対パスである。番号は定義と使用箇所をまとめた照合行を数える。

| 番号 | ファイル | 名前と照合内容 |
|---:|---|---|
| 1 | `Benitoite/Exchange/Syntax.lean` | `Header.proofSteps`、`Header.rangeParams`、`SurfaceDef.effectiveProofSteps`、`SurfaceDef.implementation`、`SurfaceDef.method`。属性・実効値・鍵の型と欄の区別。 |
| 2 | 同 | `CoreDef`、`Scope.inScope`、`Definition.scope`、`ClassEntry`、`MethodEntry`、`ImplEntry`、`Input`。型付き材料と文書の各欄。 |
| 3 | `Benitoite/Exchange/Convert.lean` | `Header.validateNoFail`、`SurfaceDef.toSurface`、`Input.validateMethodRanges`、`Input.operationProgram`。変換と宣言の照合順、脱糖用 `Def`。 |
| 4 | 同 | `desugar`、`fromHeader`、`OpEntry.toRelease`、`ExternalEntry.toRelease`。メソッドとコアの見出しの照合、許可位置の外にある属性の拒否。 |
| 5 | `Benitoite/Exchange/CheckInput.lean` | `normalizeV19`、`canonicalSource`、`addBundledBodies`、`validateImplDeclarations`、`bodyProofSteps`、`prepareCheckedParts`。正規化後の鍵、標準本体の追加、利用者の値の収集と検査。 |
| 6 | 同 | `ClassEntry.convert`、`prepareCanonical`、`prepareWithProofSteps`、`Parts.prepared`、`Prepared`、`prepare_sound`。宣言側の拒否、準備の入口と既存の健全性。 |
| 7 | `Benitoite/Exchange/Version.lean`、`Benitoite/Exchange/StandardCatalog.lean` | `V19.readCorpus`、`checkCorpusSurface`、`validateAnnotations`、`V19.loadStandardDocument`、`StandardDocument.readInputs`、`StandardDocument.materialize`。版付きの照合、付記の `tailMatch`、三文書の読取り。 |
| 8 | `Benitoite/Exchange/CanonicalNames.lean`、`Benitoite/Exchange/StandardProofs.lean` | `V19.Names.resolveOne`、`V19.normalizeOpaqueApplications`、`StandardProofs.limit`、`StandardProofs.attach`。利用者の鍵の扱いと固定本体 40,960。 |
| 9 | `Benitoite/Release/Refinement/Syntax.lean`、`Benitoite/Release/Refinement/Surface/CheckInput.lean` | `MethSig`、`MethSig.rkinds`、`Check.Input` の `methodSteps`、`selectedProofMethods`、`fixedProofImplementations`。署名と上限の表は別である。 |
| 10 | `Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean`、`CheckDeclarations.lean` | `methodInput`、`methodInput_sound`、`checkMethods`、`checkImpl`、`methodsResult`、`methodBodyTelResult`、`bodyResult`。メソッドの位置、予算と停止の理由を読む経路。 |
| 11 | `Benitoite/Release/Refinement/Surface/CertificateScan.lean` | `withInheritedLimit`、`comparisonInput`、`comparisonLimit`、`functionMultiplier`、`methodMultiplier`、`collect`、`collectMethod`、`BodyOutcome`。継承、倍率と照会の値。 |
| 12 | `Benitoite/Exchange/ProofRecheck.lean`、`ProofRecheckSound.lean`、`Benitoite/Release/Refinement/Surface/CheckAccept.lean` | `withCertificates`、`checkTable`、`proofRecheck_sound`、`proofRecheck_completed_sound`、`checkProgramAccepted`。元の検査と比較、主定理の前提と結論。 |
| 13 | `Benitoite/Release/Refinement/Surface/CheckEntrypoints.lean`、`CheckPropositional.lean`、`Benitoite/Release/Refinement/StepAccounting.lean` | `proofFailure`、`automatic`、`Action.work`。会計の停止と対照の証明書。 |
| 14 | `Benitoite/Exchange/BodyProofStepsExamples.lean`、`RefinedExamples.lean` | 基準版の `header`、`fixture`、`BodyKey.path`、`queryAt`、`strict`、`checkCertificate` と範囲の `method` の例。既存の作り方、必須の引数の子の位置、範囲の種類 `.host`。 |
| 15 | `SurfaceCheck/Main.lean`、`SurfaceCheck/All.lean`、`SurfaceCheck/Batch.lean` | 単体の `run`・`timedCheck`・`main`、全件の `main`・`Batch.run`・`runV19`・`Target.check`。実行引数と読取り／準備の終了 2、採否の出力先。 |
| 16 | `Benitoite/Exchange/Version.lean`、`BodyProofStepsExamples.lean`、`RangeExamples.lean` | 既存の `List.mapM`、`filterMap`、`find?`、`contains`、`Option.isNone`、`isSome`、`getD`、`Json.getObjValAs?`、`getObjVal?`、`getObj?`、`setObjVal!`、`Json.mkObj`、`IO.ofExcept`、型引数付きの `Except String` の使用形。 |
| 17 | `tests/refinement_type_audit.lean`、`Benitoite/Exchange/ProofQueries.lean`、`SurfaceCheck/Main.lean` | `IO.getEnv`、`IO.FS.createDirAll`、`IO.FS.writeFile`、`System.FilePath` への文字列の受渡し、`directory / name`、`Json.pretty` の使用形。 |
| 18 | `lean-toolchain`、`lakefile.toml` | 固定版 `leanprover/lean4:v4.34.1`、`moreLeanArgs` の `-M 12288`、`surfaceCheck`・`surfaceCheckAll` のターゲット名。 |

## 検査と申し送り

| 手順 | 対象 | 状況・見込み |
|---|---|---|
| 基準と静的な確認 | `git rev-parse HEAD --abbrev-ref HEAD`、`git diff --check`、`python3 -B` で変更範囲・行末・文書のリンク・負例名を照合し、`bash -n` で下記のシェルを確認 | 手元。基準は指定と一致し、最終の各検査は終了 0。各呼出しの外側の時間は 1 秒未満。Lean の型検査ではない。 |
| 変更した定義と既存の定理をコンパイル | `lake build +Benitoite.Exchange.StandardCatalog +Benitoite.Exchange.ProofRecheckSound surfaceCheck surfaceCheckAll` | mpgz690edgew。初回は四対象を個別に実行し、全て終了 0。 |
| 局所の対照と実 CLI | `lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean` と下記の単体・全件。採否、照会、停止と拒否理由を確認する。 | mpgz690edgew。初回は例の型解決で終了 1。修正後の対照と実 CLI は未確認。 |
| 群 A の検査と受け入れ | 旧 fixture の移行後に既定 `lake build`、公理監査、01-12 の写しと定義・言明・仮定の独立レビュー | L.03。既存キャッシュがあれば既定ビルドは数分、公理監査は既往 1〜5 分、レビュー時間は不明。[検査の割り当て](../checks.md#局所作業末群末) |

静的な負例名の照合では、初回に JSON の表の欄まで照合対象に含めて終了 1 となった。対象を対照表の定義に絞った再確認は終了 0 で、負例 8 行が一致した。Lean は手元で起動していない。

以下は `formal/` を起点とする初回の手順と、対照が通った後の CLI の手順である。対照だけを再実行する手順は末尾に記す。`<tmp>` は依頼時の一時ディレクトリに置き換える。番号は再実行ごとに変え、ログを上書きしない。

```sh
l04_log='<tmp>/build-1'
mkdir -p "$l04_log"
lake build +Benitoite.Exchange.StandardCatalog +Benitoite.Exchange.ProofRecheckSound surfaceCheck surfaceCheckAll \
  >"$l04_log/build.log" 2>&1
```

ビルドの終了状態を記録し、終了 0 の場合だけ次を実行する。

```sh
BENITOITE_METHOD_PROOF_STEPS_OUTPUT="$l04_log/cli-inputs" \
  lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean >"$l04_log/example.log" 2>&1
```

局所対照が成功した後、書き出した同じ入力を CLI に渡す。`ok` は両 CLI とも終了 0、八つの負例は終了 2 を期待する。単体の拒否理由は stderr、全件の理由は JSON の `preparationErrors` を見る。拒否が読取りにあるとき全件の `inputOutcomes` は `notReached`、準備にあるとき `preparationFailed` を期待する。生成ファイル・終了状態・理由を同じ `build-N` に置く。

```sh
l04_inputs="$l04_log/cli-inputs"
for l04_case in ok missing-steps null-steps mismatched-steps class-declaration superclass-unit \
  missing-implementation missing-method mismatched-range; do
  l04_code=0
  .lake/build/bin/surfaceCheck "$l04_inputs/$l04_case.json" "$l04_inputs/builtins.json" \
    "$l04_inputs/stdlib.json" exchange-example body-proof-steps "$l04_log/$l04_case.single.json" \
    --proof-steps 53000 >"$l04_log/$l04_case.single.log" 2>&1 || l04_code=$?
  printf '%s\t%s\t%s\n' "$l04_case" surfaceCheck "$l04_code"
  l04_code=0
  .lake/build/bin/surfaceCheckAll "$l04_inputs/$l04_case.json" "$l04_inputs/builtins.json" \
    "$l04_inputs/stdlib.json" "$l04_log/$l04_case.batch.json" \
    --proof-steps 53000 >"$l04_log/$l04_case.batch.log" 2>&1 || l04_code=$?
  printf '%s\t%s\t%s\n' "$l04_case" surfaceCheckAll "$l04_code"
done >"$l04_log/cli-status.tsv"
```

比較の採否と一度だけの倍率の照合は局所の `#eval` で行う。ここでは応答ファイルの再試行や全比較を先取りしない。最大常駐量は未取得（計画上の非採取）。O016 の公理監査と O027 の正式採取は L.03 に残る。O118 は追加コメントと期待に作業 ID がないことを差分で確認した。群 A の既定ビルド、独立レビュー、受け入れは未完である。

### 一回目の実行と対照の修正（K10-L.04b）

取りまとめが mpgz690edgew で基準 `cfe5dc0808093b24b456d14af960f931b4d893e5` の取り出しに初回の差分を写した。`<tmp>/build-1/status` とビルドログの終了行を照合した。

| コマンド（`formal/` から） | 終了 | 外側の時間 |
|---|---:|---:|
| `lake build +Benitoite.Exchange.StandardCatalog` | 0 | 80 秒 |
| `lake build +Benitoite.Exchange.ProofRecheckSound` | 0 | 3 秒 |
| `lake build surfaceCheck` | 0 | 46 秒 |
| `lake build surfaceCheckAll` | 0 | 5 秒 |
| `lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean` | 1 | 2 秒 |

`<tmp>/build-1/example.log` には四つの位置に計五つの診断があった。320 行 64 列の `d.scope` は `d` の型が分からず、同じ診断が二度出ていた。照合する式の型が定まらないため、321 行 6 列の `.inScope` も構成子を選べなかった。続く 324 行 28 列の `source.toSurface` と 325 行 71 列の `surface.proofSteps` も、受け手の型を解決できなかった。この実行では対照の採否を確認できていない。

`BodyProofStepsExamples.lean` では、抽出する関数の引数に `Definition`、結果の局所束縛に `List SurfaceDef` を明記し、構成子を `Scope.inScope` と書いた。その一覧から従来どおり一件だけを取り出し、`SurfaceDef.toSurface` を名前で呼ぶ。結果は `Benitoite.Release.Refinement.Surface.Def` と注記した。対照の入力・期待と `Convert.lean`・`CheckInput.lean` は変更していない。

`Exchange/Syntax.lean` で `Input.definitions : List Definition`、`Definition.scope : Scope`、`Scope.inScope` の引数 `SurfaceDef` と `CoreDef`、`SurfaceDef.implementation` と `SurfaceDef.method` を照合した。`Exchange/Convert.lean` で `SurfaceDef.toSurface` の結果型が `Except String Benitoite.Release.Refinement.Surface.Def` であることを確認した。`Release/Refinement/Surface/Syntax.lean` では `Def` が `FunDecl` を拡張し、`FunDecl.proofSteps` が `Option Nat` である。型の付いた `Def` から `.proofSteps` を読む形は `Surface/CheckDeclarations.lean` の `definitionInput` でも確認した。

手元の `git diff --check`、製品二ファイルの修正前後の SHA-256 の照合、例と記録の行末、記録のリンクと `bash -n` によるシェルの構文検査は終了 0 であった。各呼出しの外側の時間は 1 秒未満である。Lean の実行は行っていない。

取りまとめは成功した四対象の成果物を使い、変更した例だけを `formal/` から再実行する。所要は不明である。終了 0 の場合は同じ `l04_log` で上記の実 CLI の手順へ進む。

```sh
l04_log='<tmp>/build-2'
mkdir -p "$l04_log"
BENITOITE_METHOD_PROOF_STEPS_OUTPUT="$l04_log/cli-inputs" \
  lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean >"$l04_log/example.log" 2>&1
```

### 二回目の実行（取りまとめ、mpgz690edgew）

L.04b の直しを写し、`BENITOITE_METHOD_PROOF_STEPS_OUTPUT=<tmp>/build-2/cli-inputs lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean` は終了 0 だった（ビルドの成果物は一回目のもの。四対象とも終了 0）。割り当ての 18 行、採否の対照 4 行（実装メソッドの明示 9,000 は倍率 1 で 9,001 手が停止し、倍率 10 で 90,001 手が停止）、負例 8 行の拒否の理由は、全て期待どおりだった（[evidence/example.log](evidence/example.log)）。書き出した入力を `surfaceCheck`・`surfaceCheckAll` に `--proof-steps 53000` で通すと、`ok` は両方とも終了 0、負例 8 件は両方とも終了 2 だった（[evidence/cli-status.tsv](evidence/cli-status.tsv)）。

| 単位 | 担当 | 外側の時間 |
|---|---|---:|
| K10-L.04 | Codex（GPT-6.2-Sol、high） | 662 秒 |
| K10-L.04b（例の型の注釈の直し） | Codex（同じセッションの続き） | 119 秒 |
