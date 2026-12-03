import SurfaceCheck.Batch
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
macro "batchPrivate%" ident:ident : term => do
  let namespaceName := Name.num `_private.SurfaceCheck.Batch 0 ++ `SurfaceCheck.Batch
  return Lean.mkIdent (namespaceName ++ ident.getId)

def main (args : List String) : IO UInt32 := do
  let [root, certs] := args | throw (IO.userError "expected exchange directory and certificate table")
  let root := System.FilePath.mk root
  let [c,b,s] ← ["corpus.json", "builtins.json", "stdlib.json"].mapM
    (fun path => SurfaceCheck.Batch.readJson (root / System.FilePath.mk path).toString)
    | throw (IO.userError "expected three documents")
  let catalog ← V19.loadStandardDocument
  let (_, rows) ← IO.ofExcept (catalog.readInputs c b s)
  let [(input, b, s)] := rows | throw (IO.userError "expected one input")
  let (input, b, s) ← IO.ofExcept (catalog.materialize b s (← IO.ofExcept (normalizeV19 catalog.catalog input s)))
  let p ← IO.ofExcept (prepareWithProofSteps input b s catalog.operators 100000)
  let table ← SurfaceCheck.Batch.readJson certs
  let entries ← IO.ofExcept (table.getObjValAs? (List LogicCertificateEntry) "logicCertificates")
  let m := (SurfaceCheck.Batch.normalize p).1
  let q := {p.input with D := m.declarations}
  let target := (batchPrivate% Target.definition) "fn:43"
  let (observed, report) ← IO.ofExcept ((batchPrivate% scan) q m 10 (some target)
    (fun _ => {logic := ProofRecheck.withCertificates q entries, speculate := false}))
  IO.println s!"integrityError={report.integrityError}, formationErrors={observed.formationErrors.length}"
  for error in observed.formationErrors do
    IO.println s!"{error.path}: {error.reason}"
  for error in report.errors.toList.eraseDups do
    IO.println error.compress
  for row in report.observations.toList.eraseDups do
    if row.getObjValAs? String "status" matches .ok "rejectedCertificate" | .ok "unsupported" then
      IO.println row.compress
  return 0
