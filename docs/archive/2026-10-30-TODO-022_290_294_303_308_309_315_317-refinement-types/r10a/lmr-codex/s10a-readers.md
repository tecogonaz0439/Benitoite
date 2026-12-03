# 段10aの開始目録

基準: `6ffb5751d`。時刻: 2026-11-13T14:46:29.226544+09:00。

開始版の七判断の全読者をgit grep -Eで固定した。初回は非捕捉グループを使ったため0件となり、拡張正規表現の捕捉グループへ直して開始版を再抽出した。閉じたSurfaceの同名判断も含む広い集合である。明示のrec/recOnとinductionだけでなく、match/casesと相互再帰も検索する。

39ファイル、973参照行、分解等の候補1114行。

- `formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckDeclarationExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckEntrypointsSound.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckExprCallSound.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckInferExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckOpenExprCallSound.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckOpenSoundBase.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckOpenTrySound.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckPredicateExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckPredicateProjectionExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckSoundBase.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckTrySound.lean`
- `formal/Benitoite/Release/Refinement/Surface/Examples.lean`
- `formal/Benitoite/Release/Refinement/Surface/Monad2Examples.lean`
- `formal/Benitoite/Release/Refinement/Surface/NoRangeScopedExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean`
- `formal/Benitoite/Release/Refinement/Surface/OpenSurfaceProperty1.lean`
- `formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean`
- `formal/Benitoite/Release/Refinement/Surface/PredicateProjectSource.lean`
- `formal/Benitoite/Release/Refinement/Surface/PredicateProjectionCalls.lean`
- `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationOpenPipeSafety.lean`
- `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPipeSafety.lean`
- `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTyping.lean`
- `formal/Benitoite/Release/Refinement/Surface/Program.lean`
- `formal/Benitoite/Release/Refinement/Surface/Property1.lean`
- `formal/Benitoite/Release/Refinement/Surface/RangeClauseExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/RangeLeafExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/RangeSignatureExample.lean`
- `formal/Benitoite/Release/Refinement/Surface/Rules.lean`
- `formal/Benitoite/Release/Refinement/Surface/ScopedProof.lean`
- `formal/Benitoite/Release/Refinement/Surface/Typing.lean`
- `formal/Benitoite/Release/Refinement/SurfaceTargetCoverExamples.lean`
- `formal/Benitoite/Release/Refinement/SurfaceTargetObservedExamples.lean`
- `formal/Benitoite/Release/Refinement/SurfaceTargetReachExamples.lean`
- `formal/Benitoite/Release/Refinement/SurfaceTargetWriteExamples.lean`
- `formal/README.md`

## 読者と供給源

開始版の検索結果はLeanの38モジュールとREADME 1件である。`OpenSurface` のimportの下流は278モジュール。全て既定8入口に含まれる。

| 読者 | 追随の方法 |
|---|---|
| `OpenSurfaceProperty1` | 七判断の既存のmatchと相互再帰を、新しい判断の除去子で再検査する。七つの公開の型保存の言明と本文は同一 |
| `OpenSurfaceScoped` | 六つの公開scope補題の言明は同一。式の証明は七判断のrecを直接使う。HasEachのmotiveはTrue（scopeの結論に要素の型付けは不要）、残る六つは実際のscopeの性質。全98枝を供給。ブロックはE_Block、列・固定引数・腕・節は小さい帰納から得る |
| `OpenSurfaceBasicExpr/OpenSurfaceHandlers` と他の葉 | 核の具体化を扱う葉の言明と本文は同一。既存の呼出しの形で再検査 |
| `CheckOpenSound` と開いたcheckerの健全性 | 案内の相互帰納から同じ文脈の規則を構成する。言明と本文は同一 |
| 表層のプログラム・主な言明・交換と下流 | 同じ適用の順で判断を使う。全既定buildと共通監査で照合 |

開始版で七判断の `.rec/recOn` を明示して呼ぶソースの読者は無い。match/casesと相互再帰を含む広い候補を検索した。本段でscopeの直接の `HasTypeQ.rec` を一箇所追加した。全下流の検査結果はresults.mdへ記す。
