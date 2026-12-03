import Benitoite.Exchange.ProofQueries

open Lean
open Benitoite.Release.Refinement.Surface

local macro "printPrivateAxioms " ns:ident n:ident : command => do
  let full := Name.num (`_private ++ ns.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(mkIdent full))

printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan fixedBody
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan sameQuestion
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan fixedSource
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan inspectFixedBody
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan body
#print axioms CertificateScan.Evidence
#print axioms CertificateScan.Draft.pendingKeys
#print axioms CertificateScan.Draft.hasQueryFailure
#print axioms CertificateScan.collectWith
#print axioms CertificateScan.collect
#print axioms CertificateScan.observe
#print axioms CertificateScan.observe_result
printPrivateAxioms Benitoite.Exchange.ProofQueries scanBody
#print axioms Benitoite.Exchange.ProofQueries.report
