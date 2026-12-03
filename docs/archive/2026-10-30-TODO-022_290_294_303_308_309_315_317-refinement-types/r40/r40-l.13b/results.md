# R40-L.13b: 全引数が値の直接呼び出し

2026-11-19。J-R40-22 の案 B に基づき、`.app` の頭を持つ通常の呼び出しに、元の実値で依存列を具体化する分岐を接続する。

## 前提と範囲

- 作業場所は `<repo>`、ブランチは `m014/r40-lean`。開始時の HEAD は B_WORK `ec70cba7be580b2259f61d1caa76cad0cd376768` と一致し、差分は空だった。
- 判断の根拠は今回の依頼文の設計者の決定である。この worktree の `plan.md` と `r40/judgments.md` には J-R40-22 の追記が見当たらなかったため、判断の文書自体は変更していない。
- 改造の既存の勧告照合を引き継ぐ。依存・ツールチェーンを更新せず、勧告の新たな照合は行っていない。
- メソッド・外部の全値の分岐、名前付き引数・辞書・範囲の追加の代表は L.13c、値と非値の混在は L.13d の受け持ちである。`.app` の一般の証明は辞書の前置と位置表、開いた範囲の具体化を保持する。
- git の書き込み操作、Rust の変更、`scripts/check.sh`、`scripts/check-formal.sh`、`cargo test -p benitoite --test spec_examples` は行わない。

## 規則・推論・検査

`Exprs.values?` は各式の `valueOf?` をソース順に抽出する。`callValues?` は頭が `.app` であり、全件の抽出に成功するときだけ成功する。非値を含む形、メソッド、外部、間接、パイプ、部分適用は、それぞれの既存の分岐を使う。値の抽出の成功範囲を広げていない。

閉じた・開いた `E_CallDirectValues` は、抽出した値数と位置数の一致、元の `CallHeadTy`、`CallOk`、同じ Γ・Φ の `ValsTel Γ 0 Γ Φ`、結果の部分型、効果の被覆、注釈を検査する。辞書を先頭に置き、値の参照を `recordFields` で宣言順へ並べる。旧 `E_CallDirect` は `callValues? = none` を要求する。全値の構文を旧案内だけで受理して、別の脱糖を型付けしたことにはしない。

`desugarCall` は同じ抽出で分岐し、全値では `vs.map ArgPlan.direct` を `callArgs 0` に渡す。let を増やさず、頭・辞書・実値を元の文脈で渡す。両推論器は、この分岐で `inferExprsFuel`・`bindValue`・`bindParams`・`closeCallResult` を通さない。`exprAs` も元の Γ・Φ で作る。両検査器は子の式の案内を要求せず、元の文脈の実値の証明書を再検査する。

引数なし構成子を `ArgVal.con` と `ArgGuide.con` で扱う。宣言の照合、型引数数・kind、空の欄、注釈を検査し、既存の核の `V_Con` へ接続する。値の抽出だけで局所変数の存在、定数の適格性、篩、構成子の適格性を受理しない。

## 既存の証明の追随

型保存は、`CallHeadTy.app_value`、元の実値の `ValsTel.core`、既存の `C_DependentApp`、`C_Sub` を使う。開いた側では同じ `Instance ks` で頭・実値・型・効果・文脈を具体化する。型・効果・R・局所文脈の結論を弱めていない。

公開判定の名前解決前後の対応には、let のない scalar 呼び出しの `Code.scalarValues` と、let のない getter の `GetterCode.direct`、その実行経路を追加する。核の `Step` の場合を追加せず、既存の関数呼び出し・組込み呼び出し・照合・mark の一段を構成する。対応の主定理の結論と外側の条件を保つ。

旧脱糖の正確な形を結論に持つ補助 `source_call_desugar` と非公開の `accessor_desugar` は、旧分岐の条件を前提に明示する。`scalar_resolved_arguments_code` は呼び出しの契約の整合を、`resolveCall_source_code` は引数列の値の抽出の一致を受け取る。後者は実際の resolver が保つ性質から供給し、外側の定理の前提を増やさない。全値の場合は別の補題と場合分けで扱い、呼び出し全体を扱う定理の結論を保つ。新しい信頼条件として実行の対応を仮定しない。

## 実入口の局所確認と期待の変更

`CheckedRangeEntryExamples` の (b)・(c) の局所束縛版は、設計者の J-R40-22 に従って「今は断る」から受理へ変更する。型付き表層の束縛の注釈も、getter の精密な結果型を保持するものへ更新する。単なる List と明示した注釈は、その長さの事実を後の文脈に追加しない。

(c) の対照では、成功した CheckedIndex に対して長さ0の別の List を渡す過剰な主張を拒否する。直接の形は混在する引数の旧経路に残す。既存の「射影の結果を全件の再束縛から閉じると篩を失う」補助の確認は旧経路の確認として残し、失敗した義務の反モデルは直接の形に対して確認する。

`ValueBindingInferExamples` の通常モードの直接の呼び出しも、全値の規則では受理する期待へ変更する。結果を閉じる旧経路の予算不足・古い証明書・閉じ方の比較は、pipe を使って元の契約を確認する。二つの具体的な到達状態の例は括弧付き引数で旧経路を保つ。一方、被覆のプログラムの到達例は全値のまま引数の let を除き、同じ IO の事象への到達を証明する。

射影の七種類の検査の受理・拒否の期待は変えず、新しい元の文脈の問い合わせに合わせて固定の証明書を更新した。数値・文字列の証明書を作る再現用の台本を [field-proof-generator.lean](field-proof-generator.lean) に残す。試験本体に探索器や予算の増加を追加しない。

`test-audit` の作成時の関門:

1. 守る契約は、標準の精密な依存列を実入口まで使って受理することと、長さが保証されない別の List を拒否することである。
2. 元の値を再束縛して依存先を失う、案内が旧分岐へ戻る、包含の義務を省く退行があれば失敗する。
3. 主となる確認は既定 import に含まれる既存の `checkProgramAccepted` の例を更新する。層ごとの同じ受理のテストは増やさない。
4. 本番に試験専用の差し込み口を追加しない。標準の宣言・本物の推論・独立検査・証明書をそのまま使う。

## 01-12 の写し

変更した見出しは「呼び出し」「表層の契約と値の配置」「値の束縛の観測関係と値の項置換」である。核の規則の前提と結論は変更しない。仕様例の Rust の検査は依頼どおり取りまとめへ委ねる。

## 検査と監査

コマンド中の `<lake-locked>` と `<locks>` は、依頼で指定された包みと共通のロックのディレクトリを表す。Lean はすべてこの包みを通した。`lake` の作業場所は `<repo>/formal` であり、一ファイルの検査には `-M 12288` を付けた。

| 確認 | コマンド | 結果と出力 |
|---|---|---|
| 既定の全体 build | `LAKE_LOCK_DIR=<locks> <lake-locked> codex build` | 終了0。`Build completed successfully (2547 jobs).` |
| 実入口の guard | 同じ既定 build に含まれる `CheckedRangeEntryExamples` | `(b 局所束縛) 依存する長さの受理: true`、`(c 局所束縛) 依存する長さの受理: true`、`(c 対照) 長さ0の別の List の拒否: true` |
| 実入口の結果の表示 | 同上 | `(b 局所束縛) 実入口の結果: Except.ok PUnit.unit`、`(c 局所束縛) 実入口の結果: Except.ok PUnit.unit`。直接の形の拒否、a・d・e と反モデルの guard も成功 |
| A-L | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13b/axioms.lean` | 終了0。`A-L PASS: 68 modules, 23517 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]` |
| B_WORK との照合 | リポジトリの根で `python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13b/statements.py` | 終了0。6ファイルの全内容と2定理の言明が一致 |
| 固定の証明書の再現 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13b/field-proof-generator.lean` | 終了0、run=8s。decimal・float・string の各結果が `some`。各候補は `Certificate.check` を通す |
| 差分と記録の点検 | `git diff --check`、記録の相対リンク・絶対パスの検査 | 成功。git の書き込み操作なし |

[build.log](build.log) は最終の既定 build の出力、[build-metrics.json](build-metrics.json) は外側の時間と `getrusage(RUSAGE_CHILDREN)` の値である。最終の再確認は生成物が揃った増分 build で、外側の所要は **0.382秒**、最大常駐量は **94,371,840 bytes（90.0 MiB、Darwin）**、ロックの待ちは0秒であった。この値は全ファイルを再コンパイルする場合の所要・常駐量ではない。[直前のコンパイルを伴う全体 build](compilation-build-summary.log) も終了0（包みの run=7s）であり、局所 guard の最終の再コンパイルは230秒で成功している。既存の未使用変数・simp の引数などの警告は残るが、既定 build に `sorry` を使う宣言はない。

[axioms.lean](axioms.lean) と [axioms.log](axioms.log) では、主要定理10件と新規則・健全性などの個別の公理を表示し、変更した68モジュールの全宣言（非公開の補助と生成された補助を含む23,517宣言）を機械的に照合した。許容集合以外の公理があればコマンドが失敗する。

[statements.py](statements.py) と [statements.log](statements.log) では、`MainStatements`・`MainTheorems`・`MainEffects`・`Typing`・`Semantics`・`Step` の全内容が B_WORK と同一であることを SHA-256 とともに確認した。このため progress・preservation・steps_preservation・step_sound・initial_typing・三つの対象健全性・effect_soundness の前提と結論、それらが参照する言明、核の型付けと実行規則を変えていない。`Surface.desugar_typed` と `checkProgramAccepted_sound` の言明も同一である。公理や実行の対応の信頼条件を追加していない。

証明書の生成の出力は [field-proof-generator.log](field-proof-generator.log) に保存した。`scripts/check-formal.sh`、`scripts/check.sh`、Rust の仕様例の検査は依頼どおり実行していない。独立したレビューと全比較の受け入れは取りまとめへ渡す。

区切りの控えは依頼先の `checkpoints/R40-L.13b-01.patch` 以降へ保存した。これらを結果の根拠としては参照せず、検査と監査の台本・出力はこのディレクトリに置いた。

## 変更したファイル

B_WORK からの変更は次の通りである。表のリンクはリポジトリのファイルを指す。

| ファイル | 理由 |
|---|---|
| [01-12-core-calculus.md](../../../../../docs/design/01-spec/01-12-core-calculus.md) | 呼び出しの規則・脱糖・値の束縛の写しを Lean に合わせる。 |
| [CheckArguments.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean) | 引数なし構成子の案内・検査・健全性・支持。 |
| [CheckDiagnostics.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDiagnostics.lean) | 構成子の案内の問い合わせの走査。 |
| [CheckExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckExprCallSound.lean) | 閉じた検査の全値の健全性と旧分岐条件の回収。 |
| [CheckFinite.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckFinite.lean) | 構成子の案内と値の有限支持・照合。 |
| [CheckGuide.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckGuide.lean) | 全値の規則の案内の種類。 |
| [CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) | 閉じた推論器で元の実値と文脈を使い、結果を閉じ直さない。 |
| [CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 引数なし構成子の案内の生成。 |
| [CheckInterpolation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInterpolation.lean) | 構成子の値の支持の移動。 |
| [CheckNoRangeClauses.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckNoRangeClauses.lean) | 閉じた検査器で全値の案内と旧案内の分岐を再検査。 |
| [CheckOpen.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpen.lean) | 開いた検査器で全値の案内と旧案内の分岐を再検査。 |
| [CheckOpenArguments.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenArguments.lean) | 開いた構成子の値の検査と健全性。 |
| [CheckOpenExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenExprCallSound.lean) | 開いた検査の全値の健全性と旧分岐条件の回収。 |
| [CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 開いた推論器で元の実値と文脈を使い、結果を閉じ直さない。 |
| [CheckOpenInterpolation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInterpolation.lean) | 開いた構成子の値の支持の移動。 |
| [CheckOpenSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenSound.lean) | 開いた健全性の帰納法から新しい場合へ接続。 |
| [CheckSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSound.lean) | 閉じた健全性の帰納法から新しい場合へ接続。 |
| [CheckValueSupport.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueSupport.lean) | 値列の抽出の支持と構成子の支持の保存。 |
| [CheckedRangeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean) | 実入口の b/c の受理、異なる長さの対照、直接の形の拒否と反モデル。 |
| [Desugar.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) | 全値の抽出・分岐と let を作らない脱糖、旧分岐と一致する補題。 |
| [FieldCheckerExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FieldCheckerExamples.lean) | 七種類の射影の契約を保ち、元の文脈に合わせた固定の証明書へ更新。 |
| [LetBindingCases.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingCases.lean) | 元の文脈で局所の別名の等号を参照する証明書へ更新。 |
| [LetBindingSourceSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSourceSound.lean) | 補完が全値の抽出・脱糖の分岐を保つことを証明。 |
| [MethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean) | メソッドの既存規則へ旧分岐条件を渡す。 |
| [Monad2Examples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Monad2Examples.lean) | メソッドの既存規則へ旧分岐条件を渡す。 |
| [OpenSurface.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean) | 開いた全値の規則と旧分岐の条件、構成子の値の規則、再構成。 |
| [OpenSurfaceCallExpr.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceCallExpr.lean) | 開いた全値の核の型付けと旧分岐の条件。 |
| [OpenSurfaceConstructors.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceConstructors.lean) | 先行ファイルへ移した具体化の補題の重複を除く。 |
| [OpenSurfaceExternal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceExternal.lean) | 外部の証明が使う既存の補助に旧分岐の条件を渡す。 |
| [OpenSurfaceProperty1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceProperty1.lean) | 開いた型保存の帰納法から新しい場合へ接続。 |
| [OpenSurfaceScoped.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean) | 開いたスコープの帰納法に新しい場合を接続。 |
| [OpenSurfaceValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceValues.lean) | 開いた構成子の値の核の型付け。構成子の具体化の補題を先行位置へ移す。 |
| [OuterValueExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OuterValueExamples.lean) | 全値の直接呼び出しの精度を保ち、結果の閉じ方だけの既存比較は pipe で確認。 |
| [PredicateProjectSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProjectSource.lean) | 新しい表層の規則に対する射影元の帰納法の追随。 |
| [PredicateSimulationAdministrativePath.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationAdministrativePath.lean) | 直接の getter の管理経路を既存 Step で実現し、一意性・順位下降を証明。 |
| [PredicateSimulationAlgebra.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationAlgebra.lean) | 全値の Code の改名・型代入・範囲具体化・効果移動・値代入。 |
| [PredicateSimulationBackward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationBackward.lean) | 後ろ向きの対応の帰納法に全値の scalar の場合を追加。 |
| [PredicateSimulationCongruence.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationCongruence.lean) | 同じ抽出と頭を持つ desugarCall の対応。 |
| [PredicateSimulationForward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationForward.lean) | 前向きの対応の帰納法に全値の scalar の場合を追加。 |
| [PredicateSimulationIdentification.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationIdentification.lean) | 射影を含む引数と全値の分岐の排他、位置表の値の所属。 |
| [PredicateSimulationInvariant.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationInvariant.lean) | 全値の scalar 呼び出しの前向き・後ろ向き不変条件。 |
| [PredicateSimulationOpenPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationOpenPipeSafety.lean) | 開いた新規則の安全性の帰納法の追随。 |
| [PredicateSimulationPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPipeSafety.lean) | 抽出した値列の安全性から新規則の安全性を証明。 |
| [PredicateSimulationProjectionAlgebra.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectionAlgebra.lean) | let のない getter の Code の型・値・範囲の操作。 |
| [PredicateSimulationProjectionControl.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectionControl.lean) | 直接の getter の有限の呼び出し・返却経路。 |
| [PredicateSimulationProjectionInputs.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectionInputs.lean) | let のない getter の Code と、元の値を保つ射影元の対応。 |
| [PredicateSimulationRuntime.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationRuntime.lean) | 浮動小数点の公開判定の具体的な対応を全値の Code へ更新。 |
| [PredicateSimulationScalarControl.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarControl.lean) | 全値の scalar 呼び出しの閉包の view。 |
| [PredicateSimulationScalarInputs.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarInputs.lean) | let のない scalar 呼び出しと型・値・範囲の操作の可換性。 |
| [PredicateSimulationScalarSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarSource.lean) | 引数の解決と値の抽出の一致、scalar の全値・旧経路の場合分け。 |
| [PredicateSimulationScalarSteps.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarSteps.lean) | 全値の scalar 呼び出しの実一段。 |
| [PredicateSimulationSourceCode.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationSourceCode.lean) | 解決の前後で同じ全値の分岐を選ぶ呼び出しの対応。 |
| [PredicateSimulationSourceRoots.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationSourceRoots.lean) | 直接の getter の剛直な場合と、非 return の場合。 |
| [PredicateSimulationStateAvoid.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationStateAvoid.lean) | 直接の getter の一段が新しい対象を作らないことを証明。 |
| [PredicateSimulationTerminal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTerminal.lean) | 全値の Code が return の形と異なる場合を追加。 |
| [PredicateSimulationTyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTyping.lean) | 新しい表層の規則に対する型付けの帰納法の追随。 |
| [PredicateSimulationValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationValues.lean) | let のない scalar 呼び出しの Code.scalarValues を追加。 |
| [Property1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Property1.lean) | 閉じた新規則を既存の依存関数の適用と部分型へ接続。 |
| [Property1Base.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Property1Base.lean) | 抽出した値列の脱糖の一致、構成子の値の核の型付け。 |
| [RangeFunctionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean) | 一般の呼び出しの証人を全値と旧経路に分け、端点の全値の証人を更新。 |
| [Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 閉じた全値の規則と旧分岐の条件、引数なし構成子の値の規則。 |
| [ScopedProof.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopedProof.lean) | 抽出した値列と新しい脱糖のスコープ・範囲の保存。 |
| [ValueBindingAcceptanceExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueBindingAcceptanceExamples.lean) | 元の実値の数値の含意に合わせた証明書へ更新。 |
| [ValueBindingInferExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueBindingInferExamples.lean) | 全値の直接呼び出しの ordinary の期待を受理へ更新。旧経路の予算・証明書の確認を pipe に移す。 |
| [SurfaceCheckedMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean) | 完成表を使う標準呼び出しの具体的な推論・案内・再検査の証人を新経路へ更新。 |
| [SurfaceTargetCoverExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetCoverExamples.lean) | 全値の型付き呼び出しの証人を元の文脈へ更新し、被覆の結論を保つ。引数の let を除いた同じ事象への経路を証明。 |
| [SurfaceTargetObservedExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetObservedExamples.lean) | 括弧付き引数で旧経路の具体的な到達状態を保持し、観測の結論を保つ。 |
| [SurfaceTargetReachExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetReachExamples.lean) | 括弧付き引数で旧経路の具体的な到達状態を保持し、到達性の結論を保つ。 |
| [SurfaceTargetWriteExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetWriteExamples.lean) | 全値の型付き呼び出しの証人を元の文脈へ更新し、書込みの結論を保つ。引数の let を除いた同じ事象への経路を証明。 |

記録と監査のため、このディレクトリに `results.md`、`axioms.lean`、`statements.py`、`field-proof-generator.lean` と、それらの実行の記録を追加する。

## 申し送り

- L.13c: メソッドと外部の全値の分岐、および名前付き引数・辞書・開いた範囲の追加の代表を確認する。パイプ・部分適用・間接・resume の境界を保つ。
- L.13d: 値と非値の計画と、評価する式だけの let の文脈・一回性・ソース順の証明を接続する。`getFrom(checked: c, ys: Range.indexValues(c))` の直接の形を実入口で確認する。
- Rust: 同じ値の抽出・頭の分類・引数数と位置数の一致を用い、依存列は元の実値で具体化する。非値の評価順を変えず、型付き bind の注釈に推論済みの精密な結果を保持する。全比較と仕様例の検査は取りまとめの割り当てで行う。
