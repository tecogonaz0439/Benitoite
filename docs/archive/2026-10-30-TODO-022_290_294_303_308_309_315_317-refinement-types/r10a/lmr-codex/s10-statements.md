# 段10の定義・言明の旧と新

基準は `3d438df9f`。新規宣言の旧は同名の宣言なし。既存の定理の言明は全件維持する。構文と走査の定義の本体の差は [定義の差分](s10-definitions.patch)に記す。

## formal/Benitoite/Exchange/Syntax.lean: checkMethodOperationRangeFields

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def checkMethodOperationRangeFields (j : Json) : Except String Unit
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_methName_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem check_methName_nonempty_ranges {q D B sat admits admitsR rows C Γ path d m ts es ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path
      (.methName d m ts es ds ns ps (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_op_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem check_op_nonempty_ranges {q D B sat admits admitsR rows C Γ path o ts r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path (.opName o ts (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_opDicts_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem check_opDicts_nonempty_ranges {q D B sat admits admitsR rows C Γ path o ts ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path
      (.opDicts o ts ds ns ps (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_methName_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkOpen_methName_nonempty_ranges {q D source sat admits admitsR rows C Γ path d m ts es ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.methName d m ts es ds ns ps (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_op_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkOpen_op_nonempty_ranges {q D source sat admits admitsR rows C Γ path o ts r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.opName o ts (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_opDicts_nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkOpen_opDicts_nonempty_ranges {q D source sat admits admitsR rows C Γ path o ts ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.opDicts o ts ds ns ps (r :: rs)) g = none
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_clauses_nonzero_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem check_clauses_nonzero_ranges {q rows Δ C Γ Φ R eb path o n k body rest nd nr a e}
    (g : Check.Guide) :
    Check.checkClausesAt q rows Δ C Γ Φ R eb path (.cons o n k body rest nd (nr + 1)) a e g = false
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_clauses_nonzero_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkOpen_clauses_nonzero_ranges {q rows Δ C Γ Φ R eb path o n k body rest nd nr a e}
    (g : Check.Guide) :
    CheckOpen.checkClausesAt q rows Δ C Γ Φ R eb path (.cons o n k body rest nd (nr + 1)) a e g = false
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapDict

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapDict (ρ : Nat → RangeIx) : DictEv → DictEv
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapDicts

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapDicts (ρ : Nat → RangeIx) : List DictEv → List DictEv
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: part

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def part (ρ : Nat → RangeIx) : InterpPart → InterpPart
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapExpr

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapExpr (ρ : Nat → RangeIx) : Expr → Expr
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapExprs

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapExprs (ρ : Nat → RangeIx) : Exprs → Exprs
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapHoleArgs

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapHoleArgs (ρ : Nat → RangeIx) : HoleArgs → HoleArgs
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapArms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapArms (ρ : Nat → RangeIx) : Arms → Arms
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapClauses

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapClauses (ρ : Nat → RangeIx) : Clauses → Clauses
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapBlock

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapBlock (ρ : Nat → RangeIx) : Block → Block
```

## formal/Benitoite/Release/Refinement/Surface/RangeMap.lean: mapMaybe

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def mapMaybe (ρ : Nat → RangeIx) : Option Expr → Option Expr
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_methName_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_methName_ranges (op : OpPrim) (p : Position)
    (d : DictEv) (m : MethName) (ts : List Ty) (es : List Eff)
    (ds : List DictEv) (names : List String) (ps : List Ty) (rs : List RangeIx) :
    desugarExpr op p (.methName d m ts es ds names ps rs) =
      .ret (.lam names ps (.meth (d.toVal.rename (· + ps.length)) m
        (shiftTs ps.length ts) (shiftEs ps.length es)
        (Val.renameList (· + ps.length) (DictEv.toValList ds) ++ boundVars ps.length) rs))
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_op_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_op_ranges (op : OpPrim) (p : Position) (o : OpName)
    (ts : List Ty) (rs : List RangeIx) :
    desugarExpr op p (.opName o ts rs) = .ret (.op o ts rs)
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_opDicts_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_opDicts_ranges (op : OpPrim) (p : Position) (o : OpName)
    (ts : List Ty) (ds : List DictEv) (names : List String) (ps : List Ty) (rs : List RangeIx) :
    desugarExpr op p (.opDicts o ts ds names ps rs) =
      .ret (.lam names ps (.app (.op o (shiftTs ps.length ts) rs)
        (Val.renameList (· + ps.length) (DictEv.toValList ds) ++ boundVars ps.length)))
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: direct_methName_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem direct_methName_ranges (d : DictEv) (m : MethName) (ts : List Ty) (es : List Eff)
    (ds : List DictEv) (names : List String) (ps : List Ty) (rs : List RangeIx) :
    directCallee (.methName d m ts es ds names ps rs) =
      some (.meth d.toVal m ts es (DictEv.toValList ds) rs)
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: direct_op_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem direct_op_ranges (o : OpName) (ts : List Ty) (rs : List RangeIx) :
    directCallee (.opName o ts rs) = some (.app (.op o ts rs) [])
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: direct_opDicts_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem direct_opDicts_ranges (o : OpName) (ts : List Ty) (ds : List DictEv)
    (names : List String) (ps : List Ty) (rs : List RangeIx) :
    directCallee (.opDicts o ts ds names ps rs) = some (.app (.op o ts rs) (DictEv.toValList ds))
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_clauses_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_clauses_ranges (op : OpPrim) (o : OpRef) (n k : Nat)
    (body : Block) (rest : Clauses) (nd nr : Nat) :
    desugarClauses op (.cons o n k body rest nd nr) =
      .mk o (nd + n) k (desugarBlock op .other body) nr :: desugarClauses op rest
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_methName_no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_methName_no_ranges (op : OpPrim) (p : Position)
    (d : DictEv) (m : MethName) (ts : List Ty) (es : List Eff)
    (ds : List DictEv) (names : List String) (ps : List Ty) :
    desugarExpr op p (.methName d m ts es ds names ps) =
      .ret (.lam names ps (.meth (d.toVal.rename (· + ps.length)) m
        (shiftTs ps.length ts) (shiftEs ps.length es)
        (Val.renameList (· + ps.length) (DictEv.toValList ds) ++ boundVars ps.length)))
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_op_no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_op_no_ranges (op : OpPrim) (p : Position) (o : OpName) (ts : List Ty) :
    desugarExpr op p (.opName o ts) = .ret (.op o ts)
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_opDicts_no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_opDicts_no_ranges (op : OpPrim) (p : Position) (o : OpName)
    (ts : List Ty) (ds : List DictEv) (names : List String) (ps : List Ty) :
    desugarExpr op p (.opDicts o ts ds names ps) =
      .ret (.lam names ps (.app (.op o (shiftTs ps.length ts))
        (Val.renameList (· + ps.length) (DictEv.toValList ds) ++ boundVars ps.length)))
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: desugar_clauses_no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem desugar_clauses_no_ranges (op : OpPrim) (o : OpRef) (n k : Nat)
    (body : Block) (rest : Clauses) (nd : Nat) :
    desugarClauses op (.cons o n k body rest nd) =
      .mk o (nd + n) k (desugarBlock op .other body) :: desugarClauses op rest
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: map_clauses_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem map_clauses_ranges (ρ : Nat → RangeIx) (o : OpRef) (n k : Nat)
    (body : Block) (rest : Clauses) (nd nr : Nat) :
    RangeMap.mapClauses ρ (.cons o n k body rest nd nr) =
      .cons o n k (RangeMap.mapBlock (liftRanges nr ρ) body) (RangeMap.mapClauses ρ rest) nd nr
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: scoped_clauses_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem scoped_clauses_ranges (nt ne nv nr : Nat) (o : OpRef) (n k : Nat)
    (body : Block) (rest : Clauses) (nd bound : Nat) :
    (Clauses.cons o n k body rest nd bound).Scoped nt ne nv (nr := nr) ↔
      body.Scoped (nt + k) ne (nv + (nd + n) + 1) (nr := nr + bound) ∧
      rest.Scoped nt ne nv (nr := nr)
```

## formal/Benitoite/Release/Refinement/Surface/RangeSyntaxLemmas.lean: map_clause_keeps_bound_range

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem map_clause_keeps_bound_range (ρ : Nat → RangeIx) (o : OpName) :
    RangeMap.mapClauses ρ
      (.cons (.user o) 0 0 (.last (.opName o [] [.rvar 0, .rvar 1])) .nil 0 1) =
      .cons (.user o) 0 0 (.last (.opName o [] [.rvar 0, mapIx (liftRanges 1 ρ) (.rvar 1)])) .nil 0 1
```
