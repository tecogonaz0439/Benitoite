# K10-L.03　再検査の健全性と Lean の交換例

基準は `b5af1353668251465ac5c942cdf2de2e32e33c23`、枝は `m014/k10-l.03` である。既存の言明を変更せず、既定ビルドが読む三つの例を corpus 20 に移し、公理の監査に対象を加えた。以下の判定はソースの照合による。既定ビルドと公理監査の実行、最大常駐量の採取、Claude の独立レビュー、設計者の受け入れは未実施である。

## 元の材料について得られる言明

「元の材料」は `prepareCanonical` が返す `Prepared` の `input`・`accept`・`materials.program` である。版付きの JSON や正規化前の名前に戻した材料を指すわけではない。利用者本体に実効値がなければ、準備は既定値を使う。明示属性や選択済みの実効値がある場合も、定理はその準備結果を受け取り、予算の出どころに応じた前提を追加しない。

| 言明 | ソースで確かめた前提と結論 |
|---|---|
| `CheckInput.proofRecheck_sound` | `prepareCanonical` と `ProofRecheck.checkTable` の成功が前提である。`limit = none` は準備結果を直接使い、`some n` は `CertificateScan.withInheritedLimit` を使う。どちらも比較前の入力とプログラムについて `CheckedUnder p.materials.program p.input` と `Accepted p.accept p.input p.materials.program` を得る。倍率や回答表に「常に成功」の条件はない。 |
| `CheckInput.inheritedPreparation` | `prepareWithProofSteps` の成功から、同じ交換入力と二つの表、演算子の下での `prepareCanonical` の成功を取り出す。成功した `ready` は元の `Prepared` の `input` だけに `withInheritedLimit` を適用したものに等しい。 |
| `CheckInput.inheritedRecheck` | 継承指定を使った準備と `checkTable` の成功が前提である。上の等式と `proofRecheck_sound` により、継承指定前の材料について型付けと必須判定を得る。 |
| `CheckInput.inheritedStrict` | 継承指定を使った準備と `CheckAccept.checkProgramAccepted` の成功が前提である。`CheckPreparation.prepare` が交換入力とプログラムを変えないことを示し、`checkProgramAccepted_sound` を適用する。元の材料に戻しても宣言、型付け、必須判定に使う欄は同じである。 |
| `CheckAccept.checkProgramAccepted_sound` | 型付けは準備後の `CheckedUnder`、必須判定は入口に渡した元の `Accepted` を得る。前提は準備後の入力の健全性、名前の全件性、定義・実装の支持、実装の名前の全件性、宣言の保存、受理側の名前の全件性、入口の成功である。前者は `CheckTables.checkProgram_sound`、後者は `acceptProgram_sound` を使う。 |

`proofRecheck_sound` の証明では、`prepareCanonical_entry`・`prepareCanonical_support`・`prepareCanonical_realizes` が入力の健全性、宣言表と名前・本体の支持を供給する。`comparisonInput` が変えるのは予算の欄と関数の `Def.proofSteps` であり、`withCertificates` は証明書を加える。証明は新旧の関数定義を `Option.map` で対応づけ、`checkDef_sound` と `checkImpl_sound` が返す型付けを元の定義と実装に用いる。`checkProgramAccepted_ok` で分けた必須判定の証拠も元の定義と実装へ戻す。`CheckedUnder` が参照する組み込み・宣言、`Accepted` が読む範囲・本体・メソッドの引数名は、予算と証明書の差し替えでは変わらない。

この結論は、元の予算でも同じ証明書が通るという等式ではない。上限超過で元の実行が停止し、増額した比較で受理する場合も、比較が受理した後の型付けと必須判定を元の材料について述べる。完成表に移る際は、`proofRecheck_completed_sound` の資源付きの保証に `CompletedResponseContract` が要る。`proofRecheck_response_exists` で得るのは、その準備から作る抽象の応答・完成表の証人であり、外部の実 VM の応答ではない。

## 上限を決める定義

ソースパスは `formal/` からの相対パスとする。以下の表と、後掲の変更一覧で、定義名と照合したファイルを示す。

| 段階 | ソースと根拠 |
|---|---|
| 版付きの読取り | `Benitoite/Exchange/Version.lean` の `V19.readHeader`・`V19.readCorpus`・`checkCorpusSurface` が、版と標準表を本文より先に照合し、`SurfaceDef.effectiveProofSteps` の明示の `null` と欠落を区別する。欄の型は `Exchange/Syntax.lean` の `SurfaceDef`、現行の版の値は `Exchange/Refined.lean` の `corpusVersion` で確認した。 |
| 正規化と準備 | `Exchange/StandardCatalog.lean` の `V19.StandardDocument.readInputs`・`materialize`、`Exchange/CheckInput.lean` の `normalizeV19`・`canonicalSource`・`addBundledBodies`・`bodyProofSteps`・`prepareCheckedParts` を読んだ。正規化後の利用者の値を、関数は `Exchange/Convert.lean` の `functionKey`、メソッドは実装名とメソッド名の組で保存する。照会のない本体も対象である。用意した表は `Parts.prepared` から検査入力へ渡る。 |
| 既定・明示・選択済み | `Exchange/CheckInput.lean` の `defaultProofSteps = 4096` は独立入力の未指定分に用いる。`Exchange/StandardProofs.lean` の `limit = 40960` は `prepareCheckedParts` が標準本体の一覧で選ぶ。`Release/Refinement/Surface/CertificateScan.lean` の `withInheritedLimit` は固定の一覧と `Check.Input.selectedProofFunctions`・`selectedProofMethods` にある値を保つ。関数の属性は `Surface/CheckDeclarations.lean` と `Surface/CheckOpenDeclarations.lean` の `definitionInput` が優先する。メソッドの属性は `Exchange/Convert.lean` の `SurfaceDef.validateMethodProofSteps`・`Input.validateMethodRanges` で照合し、`Surface/CheckDeclarationBase.lean` の `methodInput` は `methodSteps i m` を使う。 |
| 走査と再検査 | `Surface/CertificateScan.lean` の `comparisonLimit`・`functionMultiplier`・`methodMultiplier`・`comparisonDefinition`・`comparisonInput`・`collectWith` を照合した。比較倍率は入力の引数であり、固定本体は準備が作った固定の一覧で倍率 1 を選ぶ。積は u64 の最大値で止める。走査は元の入力と倍率から上限を求め、`Exchange/ProofRecheck.lean` の `checkTable` は比較用の表層と検査入力へ一度換算してから、`withCertificates` を適用して実入口に渡す。照会の順や表示名から倍率・固定値を求めない。 |
| 枝の事実・必須の葉・Scope | `Surface/CertificateDraftCheck.lean` の `factsEntailed`、`Surface/CheckInfer.lean` と `Surface/CheckOpenInfer.lean` の `branchProofs`、`Surface/CheckDeclarations.lean` の `bodyResult`、`Refinement/ProofContract.lean` の `checkAccounted` を照合した。論理の証明書を検査する本体別の上限と、`Surface/CheckAcceptBase.lean` の `acceptProgram` が使う Scope の予算は別である。 |

上表の `Exchange/` は `Benitoite/Exchange/`、`Refinement/` は `Benitoite/Release/Refinement/`、`Surface/` はその下のディレクトリである。`CheckedUnder` は `Surface/CheckTablesBase.lean`、`Accepted`・`NamesComplete`・`acceptProgram_sound` は `Surface/CheckAcceptBase.lean`、表層の検査定理は `Surface/CheckProgramSound.lean` と `Surface/CheckAccept.lean`、継承と再検査の言明は `Exchange/ProofRecheckSound.lean` で照合した。

## 版付きの例の移行

| 例 | 保った対照 |
|---|---|
| [RangeExamples.lean](../../../../../formal/Benitoite/Exchange/RangeExamples.lean) | `document 20` を受け、16〜19 は版の誤りとして 20 での再生成を求める。演算子欄を持ち識別子のない旧版 18 も同じ理由で拒否する。現行版で標準表の識別子の欠落・相違、旧版の欄、未知の欄を拒否する。網羅性の入口には corpus 20 と各 table 10 を渡し、文書の種類を読み違えないことを確かめる。範囲、原子、table 10 の対照は据え置いた。 |
| [BuilderExamples.lean](../../../../../formal/Benitoite/Exchange/BuilderExamples.lean) | `versioned 20` を受け、17・18 は引き続き拒否する。table 10 の期待と専用構築器の表層・核の正負例を保った。 |
| [StandardRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean) | `defn` は利用者本体だけに未指定の `effectiveProofSteps := none` を明記し、`toJson` で `null` を書く。`originalEntry` は corpus 20 と二つの table 10 を従来どおり `readInputs`、正規化、形成、検査へ渡す。枝・結合・ラムダ・`List.at`・Scope の採否と照会の期待、標準本体の固定値は変えていない。 |

三ファイルは `formal/Benitoite.lean` が直接 import している。例で使った `#guard`、`document`、`versioned`、`versionError` は同じファイルの既存形を使った。`SurfaceDef` の欄と `ToJson` の宣言は `Exchange/Syntax.lean`、`toJson` で未指定の本体を版付きで渡す例は `Exchange/BodyProofStepsExamples.lean` の `definition`・`documents`・`prepared` にある。

[L.01 の棚卸し](../k10-l.01/results.md#読み手の入口)にある `ObserveExamples.lean` は版 16〜18 の拒否だけを版付きで検査する。 `FormatExamples.lean` と `UserRefinedEntryExamples.lean` は `readCorpusMaterial` を使う。 `StandardRefinedEntryExamples.lean` 内でも `mapJson` と `headJson` は `decoded` から版なしで直接 `prepare` に渡す。このため、これらの入力に版番号や必須欄を足していない。残る Python・独立 JSON・fixture と Rust の書き出しは後続の .02/.03 の範囲である。 `CanonicalNames.lean` の旧形式拒否の文面に残る「corpus 19」と、`DesugarDiff`・`SurfaceCheck`・独立の区間の旧版への言及は、ここで移す埋め込み入力には当たらない。読者の版選択を変える箇所ではないため触らず、取りまとめへ申し送る。

### 作成時の関門

既存の例の入力版だけを移し、どの試験も削らなかった。読取りが持つ契約は、版・識別子・欄の受理と診断である。標準例の持つ契約は、標準表の実際の読取りと形成を通った入力の採否・照会である。版の対照だけでは、後者で `null` が欠落扱いになった退行や標準参照が失われた退行を捕まえられない。新旧とも公開の読者と検査器を直接使い、試験専用の本番 API や差し込み口は加えていない。基準のソースでは旧版の正例が先に版の不一致となることを読んだが、その再現と移行後の成功は手元で実行していない。

## 公理監査の対象

[refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean) の既存の対象とプロジェクト内の公理の走査を残し、完全名を使った `#print axioms` を 32 件加えた。新しい Lean の定理・公理は追加していない。

| 対象 | 確認する範囲 |
|---|---|
| 性質 1〜3 と既存の対象 | 既存の `Surface.desugar_typed`、`config_progress`・`config_preservation`・`config_steps_preservation`、`config_effect_soundness` と資源付きの系を維持した。既存の対象健全性・At・完成表・応答の監査も残した。 |
| 材料の読取りと形成（19 件追加） | `SurfaceDef` の新しい射影、版定数・版付きと版なしの読者、三文書の読取り・形成、変換とメソッドの照合、正規化・既定と固定の値・準備、検査入力の二つの射影。完全名は監査ファイルの第一の追加ブロックにある。 |
| 継承・比較・表層と交換の健全性（13 件追加） | `withInheritedLimit`・`comparisonInput`・`collectWith`、`methodInput_sound`・`checkProgram_sound`・`checkProgramAccepted_sound`、`checkTable`・`observe_fst_eq_checkTable_nil`、`proofRecheck_sound`・`proofRecheck_completed_sound`、`inheritedPreparation`・`inheritedRecheck`・`inheritedStrict`。 |

`#print axioms` は Lean の宣言の公理依存を調べる。非公開の形成と変換は公開入口の依存として対象にし、全プロジェクトの公理の宣言は既存の走査で検出する。これは非公開の処理や `partial def` の実行時の動作・停止を証明するものではない。読者の採否と予算は局所例、処理の本体は下の定義のレビューで照合する。許容する公理は `propext`・`Quot.sound`・`Classical.choice` のみであり、`sorryAx`・未承認の公理を認めない。

## 合成のレビューへ渡す一覧

### 群 A の変更箇所（20 件）

表は [L.01](../k10-l.01/results.md)・[L.02](../k10-l.02/results.md)・[L.04](../k10-l.04/results.md) の結果と `752d9f62518206be99c259d2623d175dece17d39` からの Lean の差分を照合したものである。宣言単位で 20 件（定義・構造体の変更 16 件、コメントだけの変更 4 件）と数え、構造体の新設・追記欄はその構造体に含めた。

| 番号 | 単位・ファイル | 定義と照合する条件 |
|---:|---|---|
| 1 | L.01 `Exchange/Syntax.lean` | `SurfaceDef`。属性と実効値を混同せず、新欄は表層の本体にだけ置く。 |
| 2 | L.01 `Exchange/Refined.lean` | `Refined.corpusVersion`。20 に切り替え、表 10 と網羅性 8・9 は維持する。 |
| 3 | L.01 `Exchange/Version.lean` | `V19.corpusVersion`（コメント）。定義は `Refined.corpusVersion` を参照する。 |
| 4 | 同 | `V19.readHeader`（コメント）。本文より先に版と表の識別子を読む。 |
| 5 | 同 | `mapInputSurfaces`。 `inScope.surface` だけに欄の処理を適用する。 |
| 6 | 同 | `checkCorpusSurface`。欠落・`null` と正の u64 を分け、属性の位置と値を照合する。 |
| 7 | 同 | `materialSurface`。版なし採取資料は省略を `null` として扱い、選択済みの値は許さない。 |
| 8 | 同 | `validateSyntaxFieldsWith`。既存の厳密な欄の照合と、版付き・版なしの分岐を保つ。 |
| 9 | 同 | `validateSyntaxFields`。版なしの既存入口に同じ署名を保つ。 |
| 10 | 同 | `V19.readCorpus`。厳密な版付きの分岐を通り、別の場所の新欄を認めない。 |
| 11 | L.02 `Surface/CheckInput.lean` | `Check.Input`。選択済みの関数と実装メソッドの鍵を別々に保持する。 |
| 12 | L.02 `Exchange/CheckInput.lean` | `defaultProofSteps`（コメント）。値は 4,096 のままである。 |
| 13 | 同 | `BodyProofSteps`。関数の鍵と、実装名・メソッド名の組を別の表に持つ。 |
| 14 | L.02・L.04 同 | `bodyProofSteps`。利用者材料の重複・所有者・固定鍵との衝突を照合する。 |
| 15 | 同 | `prepareCheckedParts`。選択済み・固定・既定を分け、`functionSteps`・`methodSteps` に保存する。 |
| 16 | L.02 `Surface/CertificateScan.lean` | `withInheritedLimit`。選択済みと固定の表にある値は上書きしない。 |
| 17 | 同 | `comparisonInput`（コメント）。上限を一度換算し、飽和と固定の倍率 1 を維持する。 |
| 18 | L.04 `Exchange/Convert.lean` | `SurfaceDef.validateMethodProofSteps`。型付き入力にも両鍵、正の u64、属性と実効値の一致を要求する。 |
| 19 | 同 | `SurfaceDef.toSurface`。メソッド用の属性を脱糖用の `Def` に写さない。 |
| 20 | 同 | `Input.validateMethodRanges`。属性の照合を追加しても、実装とクラスの宣言、範囲の種類列の一致を要求する。 |

例の変更は 6 ファイルである。L.01 の `Exchange/Refined.lean` 内の版の対照と `CorpusProofStepsExamples.lean`、L.02/L.04 の `BodyProofStepsExamples.lean`、上記の移行 3 ファイルを渡す。L.01 の読取りの対照と L.02/L.04 の実入口の対照は各単位の証拠にリンクした。局所対照を群末の既定ビルドや全比較の成功には引用しない。

### 変更していない言明と仮定（照合 8 行）

| 番号 | 言明・規則 | レビューで保つ区別 |
|---:|---|---|
| 1 | `prepare_sound`、`prepareCanonical_entry`・`prepareCanonical_support`・`prepareCanonical_realizes` | 準備の成功から健全な入力と照合済みの表を得る。通常の準備と正規名の準備を混同しない。 |
| 2 | `checkProgramAccepted_sound`、`methodInput_sound`、`CheckAccept.acceptProgram` | 型付けと必須判定、Scope の予算と証明書の会計を分ける。型クラス宣言側の属性の拒否を `ClassEntry.convert` で保ち、`MethSig`・核の項には新条件を足さない。 |
| 3 | `proofRecheck_sound`・`inheritedPreparation`・`inheritedRecheck`・`inheritedStrict`・`observe_fst_eq_checkTable_nil` | 成功した準備と採否を使う。回 0 と空の応答表は固定表を保つ。倍率を使った受理から元の材料の型付けと必須判定を得るが、元の予算での採否を結論にしない。 |
| 4 | `proofRecheck_completed_sound`・`proofRecheck_response_exists` | 外部宣言・完成表・応答表の関係を保つ。資源付きの保証に使う応答契約を、Lean の公理や実 VM の応答の証明と扱わない。 |
| 5 | 性質 1 の `Surface.desugar_typed` | 表層の整形式と型付け、`Builtins.ValueAssumptions` を前提にする。空の効果の main に限る表層の実行定理と一般の脱糖を区別する。 |
| 6 | 性質 2・3 の `config_progress`・`config_preservation`・`config_effect_soundness`、`program_guarantees` | 同じ P・B・σ・応答表、核の型付けと信頼条件を保つ。開始の条件と、型付きの途中状態に関する条件を分ける。標準の対象なし Top opaque や外部応答の扱いに規則の差分はない。 |
| 7 | `CheckAccept.Accepted`、`ScopeSound.productionRules_sound` | 全本体の被覆の受理と局所の規則の健全性は別である。前者を性質 1〜3 の前提にせず、実行で到達した値の所属をそこから結論しない。 |
| 8 | `BudgetAnalysis.analyzeBody_returned`・`BudgetWhole.runBody_returned`・`IntervalReport.returned_body_mark` | 同じ本体の入口環境と有限の表層の評価が前提である。核との接続には同じ値を返す有限の実行など別の前提がある。Scope の受理や再検査の成功から区間の所属を得るわけではない。 |

性質 1〜3 は `Refinement/Surface/Theorems.lean`、`Refinement/MainProgress.lean`、`Refinement/MainTheorems.lean`、`Refinement/MainConfigEffects.lean`、`Refinement/MainConfigTheorems.lean` の言明と照合した。局所の規則は `Surface/ScopeSound.lean`、区間の言明は `Benitoite/Interval/BudgetReturned.lean`・`BudgetWhole.lean`、`Refinement/IntervalReport.lean` で照合した。群 A の変更とこの作業の差分に [01-12「確かめる性質」](../../../../design/01-spec/01-12-core-calculus.md#確かめる性質)の写しや核の規則の変更はない。 [07-04「形式化で仮定するもの」](../../../../design/07-quality/07-04-formal-semantics.md#形式化で仮定するもの)との最終の照合は独立レビューに渡す。

### 07-04 の交換仕様への反映案

D10 では [07-04「交換の形式の版」](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)を改める。corpus 20 の利用者の `inScope.surface` に `effectiveProofSteps` を必須にし、生成入力では正の u64、独立入力では明示の `null` に限り未指定を許すと記す。明示属性は、関数と宣言に対応する実装メソッドの本体にだけ許し、実効値と一致させる。型クラスの宣言、上位クラス用の単位、期待コア、固定表の契約は変えない。table 10、網羅性 8・9、独立した区間の版は維持する。比較倍率は正規化後の本体の鍵で適用し、固定本体は倍率 1、積は u64 最大で止める。Lean の受理から得る言明と、Rust の書き出し・応答や全比較の確認は分けて記す。

## 検査と受け入れ

| 手順 | 状況と見込み |
|---|---|
| 基準、差分と検査選択の静的確認 | 手元で `git rev-parse HEAD`・`git status --short --branch`、`git diff --check`、群 A 開始版および現基準からの定理・01-12 の差分の照合、下記と同じ基準を使った `--dry-run` は終了 0。dry-run は既定の Lean のビルドと `sorry` の拒否だけを選んだ。`python3 -B` で変更範囲・行末・追加の対象名・既定 import・例の維持・文書リンク・表の件数を確認し、`bash -n` で下記のコマンドを確認した。各呼出しは終了 0、外側の時間は 1 秒未満。Lean の型検査ではない。 |
| 既定ターゲットのコンパイルと正式な最大常駐量 | mpgz690edgew で一回。既存成果物があれば数分、冷たい取り出しは不明。`Benitoite`、`desugarDiff`、`builtinCheck`、`coverageDiff`、`coverageProgramDiff`、`surfaceCheck`、`surfaceCheckAll`、`intervalDiff`。`lakefile.toml` の `moreLeanArgs` は `-M 12288`。 |
| 移行した例の局所実行 | mpgz690edgew で 3 ファイル。見込みは不明。版、欄、型付け、必須判定と照会を確認する。 |
| A-L（O016） | mpgz690edgew。既往 1〜5 分を目安とする。Lean の終了と許可一覧の照合の終了を記録し、既存対象と追加の完全名 32 件の出力が揃うことを確認する。 |
| 独立の定義・言明・仮定のレビューと受け入れ | Claude のレビューと設計者の受け入れ。時間は不明。この記録を渡し、01-12 の写しと 07-04 の仮定を照合する。記録と承認が揃うまで後続の writer・応答器と版切替を起動しない。 |

以下は取りまとめがリポジトリの根から実行するコマンドである。実行版の完全 ID、差分、固定版、構成、例の入力と各コマンドの外側の時間を記録する。番号は採取ごとに変える。`formal_build` の選択には下記の dry-run を使い、その中身の既定ビルドを出力付きで一度だけ実行する。`scripts/check.sh` での別の既定ビルドは重ねない。

```sh
l03_log='<tmp>/build-N'
mkdir -p "$l03_log"
bash scripts/check.sh --level work --base b5af1353668251465ac5c942cdf2de2e32e33c23 \
  --only formal_build --dry-run >"$l03_log/plan.log" 2>&1
printf '%s\n' "$?" >"$l03_log/plan.exit"
```

`plan.log` で `formal_build` だけが選ばれたことを確認してから採取する。

```sh
/usr/bin/time -v -o "$l03_log/rss.txt" sh -c '
  (cd formal && lake build) >"$1/build.log" 2>&1
  l03_build_status=$?
  printf "%s\n" "$l03_build_status" >"$1/build.exit"
  exit "$l03_build_status"
' sh "$l03_log"
printf '%s\n' "$?" >"$l03_log/time.exit"
awk '/declaration uses .sorry./ { bad = 1 } END { exit (bad ? 1 : 0) }' "$l03_log/build.log"
printf '%s\n' "$?" >"$l03_log/build-sorry.exit"
```

ビルドと `sorry` の照合が終了 0 なら、同じ取り出しで次を実行する。A-L は既存の `BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1` を使い、定理型の全書き出しを行わない。

```sh
(cd formal && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 lake env lean -M 12288 tests/refinement_type_audit.lean) \
  >"$l03_log/refinement-type-audit.log" 2>&1
printf '%s\n' "$?" >"$l03_log/refinement-type-audit.exit"
awk -f scripts/check/formal_axioms.awk "$l03_log/refinement-type-audit.log"
printf '%s\n' "$?" >"$l03_log/formal-axioms.exit"

(cd formal && lake env lean -M 12288 Benitoite/Exchange/RangeExamples.lean) >"$l03_log/range.log" 2>&1
printf '%s\n' "$?" >"$l03_log/range.exit"
(cd formal && lake env lean -M 12288 Benitoite/Exchange/BuilderExamples.lean) >"$l03_log/builder.log" 2>&1
printf '%s\n' "$?" >"$l03_log/builder.exit"
(cd formal && lake env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean) >"$l03_log/standard.log" 2>&1
printf '%s\n' "$?" >"$l03_log/standard.exit"
```

O027 の正式な最大常駐量は未取得である。取りまとめは上の一回の既定ビルドに付けた計測から、機械・OS、計測器、元の表示単位、ビルドと計測器の別々の終了、外側の時間を保存する。取得不能なら理由を記し、過去の局所値や補助値で埋めない。O118 は新しいコメントと期待に作業 ID を含めていないことを差分で確認した。監査とレビューの成功が届くまでは O016 と群 A の完了条件を閉じない。ここでは Rust lib、製品の性能測定、Rust/Lean の全比較を実行しない。

## 取りまとめの検査（mpgz690edgew、群 A の締め）

統合の枝の先頭 `b5af1353668251465ac5c942cdf2de2e32e33c23` の取り出しに L.03 の変更を写して走らせた（[evidence/status](evidence/status)）。

| 検査 | 終了 | 外側の時間 | 記録 |
|---|---:|---:|---|
| `(cd formal && /usr/bin/time -v lake build)`（既定のターゲット全体、2,755 ジョブ） | 0 | 1,016 秒 | 最大常駐量 7,677,532 KiB（[evidence/build.time](evidence/build.time)）。`declaration uses 'sorry'` の行は 0 |
| `BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 lake env lean -M 12288 tests/refinement_type_audit.lean` | 0 | 3 秒 | [evidence/refinement-type-audit.log](evidence/refinement-type-audit.log) |
| `awk -f scripts/check/formal_axioms.awk`（上の出力） | 0 | — | 違反の出力なし（[evidence/axioms.txt](evidence/axioms.txt) は空） |
| `lake env lean -M 12288 Benitoite/Exchange/RangeExamples.lean` | 0 | 1 秒 | 出力なし |
| `lake env lean -M 12288 Benitoite/Exchange/BuilderExamples.lean` | 0 | 0 秒 | 出力なし |
| `lake env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 0 | 26 秒 | 期待どおりの採否の行（[evidence/StandardRefinedEntryExamples.log](evidence/StandardRefinedEntryExamples.log)） |

| 単位 | 担当 | 外側の時間 |
|---|---|---:|
| K10-L.03 | Codex（GPT-6.2-Sol、high） | 550 秒 |
