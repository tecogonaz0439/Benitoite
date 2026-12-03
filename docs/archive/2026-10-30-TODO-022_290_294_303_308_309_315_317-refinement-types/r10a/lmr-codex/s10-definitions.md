# 段10の定義の差と前提の供給

基準は `3d438df9f`。完全なソースの差は [差分](s10-definitions.patch)、宣言の新規・署名の差は [言明一覧](s10-statements.md)にある。既存の型付け規則の署名・主な言明・信頼条件は変更しない。

| 対象 | 旧 | 新 | 供給・意味 |
|---|---|---|---|
| `Expr.methName` | 辞書・メソッド・型・行・辞書列・名前・引数型 | 末尾に `ranges : List RangeIx := []` | 値化の位置又は呼出しの位置で選ぶ同じ列 |
| `Expr.opName` | 操作名と型列 | 末尾に同じ範囲列 | `Val.op` へ保存 |
| `Expr.opDicts` | 操作名・型列・辞書列・名前・引数型 | 末尾に同じ範囲列 | 辞書を捕えたラムダ本体の `Val.op` へ保存 |
| `Clauses.cons` | `op arity ntys body rest dictCount` | 末尾に `nranges : Nat := 0` | `Clause.mk` の同じ欄へ保存 |
| `CallHead.meth` | `dict method tys effs dicts` | 末尾に `ranges : List RangeIx := []` | 値の番号の改名と実引数の追加は範囲列を変えない |
| `directCallee/desugarExpr/desugarClauses` | 空列・束縛数0のみ | 実際の列・束縛数を保持する | 直接呼出し・値化・部分適用・パイプの既存の組立てを保つ |
| `SourceRename`・`PredicateCalls.resolveClausesWith`・`Clauses.skeleton` | 新欄なし | 同じ範囲列・束縛数を保持 | 値の名前空間と範囲の名前空間を区別する。skeletonは従来どおり本体だけを捨てる |
| `Expr.Scoped` | メソッド・操作の型・行・辞書等のscope | 新しい列の全要素にも `ix.WF nr` と固定範囲の `WF/Canonical` | `ScopedProof` の一般の直接呼出しでは入力の構文のscopeから供給し、型付けだけから推測しない |
| `Clauses.Scoped` | 本体は範囲深さ `nr` | 本体は `nr + nranges` | 残りの節は外の同じ `nr` |
| `RangeMap`（新規） | 同名の表層の写像なし | 辞書・式・式列・穴・腕・節・ブロック・補間注釈を走査 | 型・行はrawMapRanges、実引数列はmapIx。本体では `liftRanges nranges ρ`。値や型の束縛では範囲写像を持ち上げない |
| 閉じた・開いた表層の型付け | 旧構文での規則 | 既存規則は省略時の空列・0で同じ構文を型付ける | Rules/OpenSurface/Program/Theoremsは開始版と同一。新しい非空の導出はこの段で追加しない |
| `CheckArguments.head/CheckOpenArguments.head` | 範囲列なし | メソッド・操作の該当腕を `[]` に固定 | 非空はfallbackのnone。宣言の旧rkinds空条件も保つ |
| `Check/CheckOpen.checkClausesAt` | 範囲束縛数なし | consの該当腕を0に固定 | 正の数はfallbackのfalse |
| `CheckInfer/CheckOpenInfer` の節の推論とresume効果の推論 | 全ての節を同じ入力で検査 | 束縛数0は従来経路、正の数はrejected | 未受理の構文を停止のunknownや成功にしない |
| 既存の支持・式の出現番号・値の局所解析の走査 | 新欄なし | 全構成子と子を引き続き走査 | もともと型注釈を読まない走査は範囲注釈も読まない。頭の支持は、非空を受理しないcheckerの契約を保つ |
| `SurfaceCheck.Walk.walkClauses` | 旧構文の節を走査 | 本体と残りの節を走査し、範囲束縛数も同じ値で返す | 分類のための走査であり、非空の型付けを受理するcheckerではない |
| `Interval.SurfaceSyntax.erase*` | 関数の範囲等を消した旧の表層 | 新しい範囲注釈も同様に消去 | 区間解析のための意図した抽象化であり、交換の復号や情報を保つ脱糖の入口ではない |
| 交換の `decodeExpr/decodeSurfaceClause` | 新しい範囲欄を持たない旧形式 | 新しい欄があれば明示的に拒否 | 空列・0の欄も拒否。版やRust本番の書出しの変更はR50 |
| `Exchange.Convert.Expr.toSurface` | 旧構文を構築 | 旧形式から明示的に空列を渡す | 新しい構文の欄をJSONから読み捨てて空列にするものではない |

公開の既存定理の署名は全件保つ。`directCallee_scoped_ranges` は任意の新しい列のscopeを入力から取り、`HasTypeQ.scoped_ranges/OpenSurface.HasTypeQ.scoped` は空列の旧規則からの帰納を保つ。`desugar_typed/checkProgram_sound` と開始・状態・応答条件には変更がない。新規の脱糖・走査14補題と拒否8補題は、共通の公理監査へ追加する。

新規RangeMapの範囲写像は型付けの規則ではない。段10aの範囲文脈の添字化や段11〜14の非空の型付け・checkerの受理は追加していない。
