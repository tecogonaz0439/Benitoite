import Benitoite
import Lean
open Lean Elab Command
open Benitoite.Release.Refinement
set_option maxHeartbeats 2000000
run_cmd do
  let .inductInfo info ← getConstInfo ``StandardModel.Primitive | throwError "expected Primitive"
  let mut pureRows : Nat := 0
  let mut otherRows : List String := []
  for ctor in info.ctors do
    let row := mkConst ctor
    let sig := mkApp (mkConst ``StandardModel.Primitive.signature) row
    let kind ← liftTermElabM <| Meta.whnf (mkApp (mkConst ``PrimSig.kind) sig)
    if kind.isConstOf ``PrimKind.pure then pureRows := pureRows + 1
    else otherRows := otherRows ++ [s!"{ctor}: {kind}"]
  logInfo m!"Primitive constructors: {info.ctors.length}; pure: {pureRows}; other: {otherRows.length}"
  for row in otherRows do logInfo row
#eval ScopeSignatures.entries.length
#eval (ScopeSignatures.entries.filter fun (_,s) => !s.rkinds.isEmpty).length
#eval (ScopeSignatures.entries.filter fun (_,s) => s.kind == .pure).map Prod.fst
