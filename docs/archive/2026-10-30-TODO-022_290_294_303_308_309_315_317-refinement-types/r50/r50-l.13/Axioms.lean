import SurfaceCheck.Batch
import CoverageProgramDiff.Main
open Lean
macro "printPrivateAxioms " m:ident ns:ident n:ident : command => do
  let full := Name.num (`_private ++ m.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(Lean.mkIdent full))
printPrivateAxioms Benitoite.Exchange.CanonicalNames Benitoite.Exchange.CanonicalNames renameString
#print axioms Benitoite.Exchange.CanonicalNames.json
#print axioms Benitoite.Exchange.Refined.coverageProgramVersion
#print axioms Benitoite.Exchange.Refined.versionOf
printPrivateAxioms Benitoite.Exchange.Version Benitoite.Exchange validateCoverageProgramRanges
#print axioms Benitoite.Exchange.validateRangeInput
#print axioms Benitoite.Exchange.exchangeJson
#print axioms CoverageProgramDiff.RawMatch
#print axioms CoverageProgramDiff.RawBinding
#print axioms CoverageProgramDiff.run
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch TableTrial
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch trialSource
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch tables
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch selectUses
