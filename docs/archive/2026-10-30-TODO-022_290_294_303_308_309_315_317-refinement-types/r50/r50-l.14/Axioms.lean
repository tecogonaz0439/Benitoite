import SurfaceCheck.Main
import Benitoite.Exchange.CheckInputSimulation
import Benitoite.Exchange.ProofRecheckSound

open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface
open Lean

macro "printPrivateAxioms " m:ident ns:ident n:ident : command => do
  let full := Name.num (`_private ++ m.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(Lean.mkIdent full))

printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional booleanConflict
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional literalConflict
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional appendFact
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional closedConflict
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional visit
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional search
#print axioms CheckPropositional.candidateWithLimit
#print axioms CheckPropositional.candidate
#print axioms CheckInfer.Certificates.forInput
#print axioms CheckInfer.logicProof
#print axioms CheckInfer.logicProofAt
#print axioms CertificateScan.proofDraft
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateScan Benitoite.Release.Refinement.Surface.CertificateScan inTel
#print axioms CertificateScan.collect
#print axioms CertificateScan.observe_result
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_resource_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_simulation
