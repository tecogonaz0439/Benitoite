import SurfaceCheck.Main
import SurfaceCheck.Batch
import Benitoite.Exchange.CheckInputSimulation
import Benitoite.Exchange.ProofRecheckSound
import Benitoite.Release.Refinement.CertificateKeys

open Lean
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

macro "printPrivateAxioms " m:ident ns:ident n:ident : command => do
  let full := Name.num (`_private ++ m.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(Lean.mkIdent full))

printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckInfer Benitoite.Release.Refinement.Surface.CheckInfer branchProofs
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckInfer Benitoite.Release.Refinement.Surface.CheckInfer branchProofs_candidate_keys
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckInfer Benitoite.Release.Refinement.Surface.CheckInfer branchProofs_length
#print axioms CheckInfer.inferExprFuel
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckOpenInfer Benitoite.Release.Refinement.Surface.CheckOpenInfer branchProofs
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckOpenInfer Benitoite.Release.Refinement.Surface.CheckOpenInfer branchProofs_candidate_keys
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckOpenInfer Benitoite.Release.Refinement.Surface.CheckOpenInfer branchProofs_length
#print axioms CheckOpenInfer.inferExprFuel
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateDraftInfer Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer branchProofs
printPrivateAxioms Benitoite.Release.Refinement.Surface.CertificateDraftInfer Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer branchProofs
printPrivateAxioms Benitoite.Exchange.ProofRecheck Benitoite.Exchange.ProofRecheck optionalStop
printPrivateAxioms Benitoite.Exchange.ProofRecheck Benitoite.Exchange.ProofRecheck advance
printPrivateAxioms Benitoite.Exchange.ProofRecheck Benitoite.Exchange.ProofRecheck summarize
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch optionalStop
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch advance
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch finishExchange
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch originalAnswers
#print axioms CheckInfer.inferBlockExpected
#print axioms CheckOpenInfer.inferBlockExpected
#print axioms CertificateScan.ClosedInfer.inferExprFuel
#print axioms CertificateScan.ClosedInfer.draftWith
#print axioms CertificateScan.OpenedInfer.inferExprFuel
#print axioms CertificateScan.OpenedInfer.draftWith
#print axioms Benitoite.Exchange.ProofRecheck.run
#print axioms CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_resource_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_simulation
