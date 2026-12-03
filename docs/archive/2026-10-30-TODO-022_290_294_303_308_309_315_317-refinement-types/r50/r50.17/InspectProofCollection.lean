import SurfaceCheck.Batch

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface

def main (args : List String) : IO Unit := do
  let [root, report] := args | throw (IO.userError "expected a single-input exchange directory and surface report")
  let [c, b, s] ← ["corpus.json", "builtins.json", "stdlib.json"].mapM
    (fun name => SurfaceCheck.Batch.readJson (System.FilePath.mk root / System.FilePath.mk name).toString)
    | throw (IO.userError "expected three documents")
  let catalog ← V19.loadStandardDocument
  let (_, rows) ← IO.ofExcept (catalog.readInputs c b s)
  let [(input, b, s)] := rows | throw (IO.userError "expected one input")
  let (input, b, s) ← IO.ofExcept (catalog.materialize b s (← IO.ofExcept (normalizeV19 catalog.catalog input s)))
  let p ← IO.ofExcept (prepareWithProofSteps input b s catalog.operators 100000)
  let report ← SurfaceCheck.Batch.readJson report
  let exchange ← IO.ofExcept (report.getObjVal? "proofExchange")
  let observations ← IO.ofExcept (exchange.getObjValAs? (Array Json) "observations")
  let mut roots : List String := []
  for row in observations do
    if row.getObjValAs? String "status" matches .ok "rejectedCertificate" then
      let query ← IO.ofExcept (row.getObjVal? "query")
      let 0 :: i :: 1 :: _ ← IO.ofExcept (query.getObjValAs? (List Nat) "path")
        | throw (IO.userError "rejected observation outside a definition body")
      let some name := p.input.defs[i]? | throw (IO.userError "definition index outside prepared input")
      roots := name :: roots
  if roots.isEmpty then throw (IO.userError "no rejected certificate observations")
  for name in roots.eraseDups do
    IO.println s!"{name}: rejected={(roots.filter (· == name)).length}, fixed={p.input.fixedProofFunctions.contains name}, limit={p.input.functionSteps name}"
