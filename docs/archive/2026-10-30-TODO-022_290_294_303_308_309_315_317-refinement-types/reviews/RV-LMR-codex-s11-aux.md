# 段11の開いたメソッドと実装本体の補助の読み合わせ

2026-11-13。担当は閉じた表層の実装を担当したCodexの補助エージェントである。親の依頼により、自分の担当外の開いた表層と実装本体を読み、編集とbuildは行っていない。段16の独立本レビューを代替しない。

## 依頼と対象

基準は `226451883`。`Surface/OpenSurface.lean`・`OpenSurfaceCalls.lean`・`OpenSurfaceSequence.lean`・`Program.lean`・`Theorems.lean` を読み、呼出し元の種類列とメソッドの種類列、辞書の選択、型・行実引数の閉性の供給、空列の系、`BodyTyR` の対象を計画の段11へ照合した。主な言明の弱化や信頼条件の増加を優先した。

## 所見

修正を要する所見は無かった。

- `OpenSurface.CallHeadTy.methRanges` は辞書を呼出し元の `ks` で選び、メソッド自身の `xs` を辞書の型付けへ混ぜない。`MethodRows`・`Satisfies`・`Signature` は `ks`、宣言のscope/WFは `ms.rkinds.length` を使う。
- `meth_head_glue_core_ranges` は各 `σ` で `ranges_fit_close hx σ.property` を使い、同じ `xs.map (closeRange σ.val)` の適合・依存列・核の呼出しを構成する。型・行実引数の閉性は `hsi σ` の既存の欄にあり、署名と文脈の移送でも保持する。
- `comp_meth_instR_ranges` は実引数列を `xs.map (fun ix => ix.inst rs)` として具体化し、空の呼出し元の列では元の添字を保つ。
- 旧 `CallHeadTy.meth` と `meth_head_glue_core` は従来の署名を保つ空列の系であり、`meth_ranges_view/meth_ranges_nil` が選んだ署名と空列を取り出す。
- `ImplDecl.WellTyped` は宣言した同じ `ms.rkinds` の `BodyTyR` を持つ。型文脈・辞書引数・対象型への代入・view・上位辞書を保持し、`desugar` は `BodyTyR.desugar` を直接使う。`wellTyped_no_ranges` は旧の閉じた本体との同値を示す。
- `Theorems` は本体のscopeを `ms.rkinds.length` にそろえ、`BodyTyR.scoped` と一般の実装脱糖を使う。`desugar_typed` の字面を弱めず、実装の条件を省略していない。

確認した差分に、主な言明の結論の弱化、公理や `Builtins.*Assumptions` の追加、段11の承認範囲を超える入力の制限は無かった。処置すべき所見は無く、親が同じ候補の全既定buildと共通監査を行う。

親の追記: 最初の全既定buildでは、上記の読み合わせの対象外の `PredicateSimulationProgram` に残った `BodyTy.predicate_pipe_safe` の読者を1件検出した。同じ結論の既存 `BodyTyR.predicate_pipe_safe` へ接続した。上記の所見なしは指定の対象の読み合わせの結果であり、下流の全件に追随漏れが無かったという意味ではない。修正後の対象buildと全既定build、既存署名と共通公理の監査で同じ候補を照合する。
