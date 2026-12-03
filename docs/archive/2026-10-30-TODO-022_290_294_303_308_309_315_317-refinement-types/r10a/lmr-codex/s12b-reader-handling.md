# 段12bの全読者の処置

開始版は `1b2fd636c` である。名前の広い検索31ファイルと、位置による構築の補足検索を区別する。importの下流654モジュールも含めて既定8入口で再検査する。

| 読者 | 処置と空条件の供給源 |
|---|---|
| `ProgramWellFormed`・`ProgramExtension` | 構造体の `opRanges/methRanges` を撤去。残る欄は同一。操作・メソッドの署名は自身の種類列の `SignatureScopedR` を使う |
| `ProgramExtensionTransport` | 形成の合成から撤去欄の分岐を除く。既存宣言は一般の `ofExtends`、追加宣言は一般の `Additions.ops/classes` から供給 |
| `SafeCheckPreservation` | 形成の移送の末尾2成分を除く。型の一致による既存の7欄の移送を維持 |
| `Surface/Theorems`・`SurfaceMain`・`SurfaceLibrary` | 形成・性質1・追加宣言の構築から撤去欄の転記を除く。一般の `BodyTyR.desugar` と `SignatureScopedR.sameTypes` を維持 |
| `StandardModelWellFormed`・`StandardModelComposedRows` | 標準宣言の形成と空の追加宣言の構築から2欄を除く。完成表と実応答の条件は不変 |
| `CaptureReadBoundary`・`EffectSoundnessExamples`・`ExternalLeafSelection`・`NormalReplyExamples`・`HandlerStoreExamples`・`OperationStateExamples`・`StandardModelApplicationExamples` | 具体の形成と追加宣言の構築から2欄を除く。具体例の言明を維持 |
| `Surface/Examples`・`Surface/PredicateProjectionFixture` | 宣言表の形成から2欄を除く。表層の導出とcheckerの言明は維持 |
| `ScopeDeclarations`・`LegacyProgramTyping`・`MainTheorems`・`ExternalRangeWitness`・`SurfaceMainExamples`・`Surface/Monad2Examples` | 位置による形成の構築も7欄へ追随。名前の検索への直接命中と区別して補足目録へ記録。旧埋め込み・外部反例・mainの入力を増やさない |
| `Program.WellFormed.op_no_ranges/meth_no_ranges` | 対象宣言の `rkinds = []` を明示した旧系。自己以外のLean読者はない |
| `HandlerCalls.op_ranges_nil`・`LazyInversion.meth_ranges_nil` | 既に持っていた明示的な空条件を維持。前者は自己だけ、後者は自己と次の旧系だけが読む |
| `CloseApplication.meth_view_ranges_nil` | 全メソッドの空条件を明示する旧系へ変更。一般の `method_view_typed_ranges`・保存・進行からは読まない |
| `TypeSubstCallSites.findClause_body_of_wellFormed` | 選ぶ操作だけの空条件を明示。別の非空の節は探索を続け、選んだ節が非空なら同じ宣言の空条件との矛盾を使う。全プログラムの空条件は使わない |
| `type_subst_e_op_site` | 既存の空列の操作値の型付けを `op_empty_kinds` で反転し、対象の操作の空条件を供給。言明は維持 |
| `LegacyValues` | `topRanges` の部分一致。撤去する欄の読者ではない |
| `Surface/Rules`・`OpenSurface`・`Property1Calls`・`OpenSurfaceCalls`・メソッドと操作の局所例 | `CallHeadTy.opRanges/methRanges` は同名の一般の構成子であり、撤去欄ではない。定義・証明を維持 |
| `Surface/RangeSyntaxLemmas` | `desugar_op_no_ranges` は空列の構文の等式であり、形成の空条件の読者ではない |

`hkr` の全参照の処置は次の通りである。全ファイルとも本段では変更していない。

| ファイルと入口 | 分類・供給源 |
|---|---|
| `Surface/CheckArguments`・`CheckOpenArguments` | 旧の操作2頭とメソッド頭のchecker。`Bool.and_eq_true_iff` と `of_decide_eq_true` から、その宣言の空条件を得る。非空のcheckerは段13・14の担当 |
| `Surface/OpenSurfaceCalls.op_core` | 空列の互換系。引数の `od.rkinds = []` から一般の操作の葉へ戻す |
| `Surface/OpenSurfaceCalls.meth_head_glue_core` | 空列の互換系。引数の `ms.rkinds = []` から一般のメソッドの葉へ戻す |
| `Surface/Program.ImplDecl.wellTyped_no_ranges` | 一つの実装のクラスの各メソッドの空条件を明示した同値。一般の実装の型付けを制限しない |
| `Surface/Program.ImplDecl.WellTyped.desugar_no_ranges` | 空条件を受ける旧互換入口。証明は一般の `desugar` の系で、一般の入口は空条件を持たない |
| `Surface/Rules.CallHeadTy.meth` | 対象の `ms.rkinds = []` を受ける旧頭。一般の `methRanges` の空列の系 |

`Surface.Program.wellFormed_no_ranges` の前提は、もともとトップレベル関数の `rangeParams = []` だけである。操作・メソッドの空条件を補わず、言明と証明を保つ。型代入の `case_V_OpR/case_C_MethR`、一般のメソッド・操作の保存と進行には、撤去する欄や旧空列専用系の参照がない。構造監査はこの不使用と、一般の主要モジュールの不変性を検査する。
