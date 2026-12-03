import SurfaceCheck.Main
import Benitoite.Release.Refinement.CertificateKeys
import Benitoite.Exchange.CheckInputSimulation
import Benitoite.Exchange.ProofRecheckSound

open Lean
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

macro "printPrivateAxioms " m:ident ns:ident n:ident : command => do
  let full := Name.num (`_private ++ m.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(Lean.mkIdent full))

printPrivateAxioms Benitoite.Release.Refinement.CertificateData Benitoite.Release.Refinement.Certificate conjunction
#print axioms Certificate.andGoal
#print axioms Certificate.extraKeys
#print axioms Certificate.check
#print axioms Certificate.sound_at
#print axioms Certificate.sound
#print axioms Certificate.AdmissibleIn
#print axioms Certificate.AllKeysChecked
#print axioms Certificate.keys_checked_all
#print axioms Certificate.checkIn_sound
#print axioms CheckSubtyping.LogicCertificate.sound
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional searchGoal
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional attempted
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional closed
printPrivateAxioms Benitoite.Release.Refinement.Surface.CheckPropositional Benitoite.Release.Refinement.Surface.CheckPropositional proveGoal
#print axioms CheckPropositional.candidateWithLimit
#print axioms CheckPropositional.automatic
#print axioms CheckInfer.logicProof
#print axioms CheckInfer.logicProofAt
printPrivateAxioms Benitoite.Exchange.RefinedJson Benitoite.Exchange certificateToWire
printPrivateAxioms Benitoite.Exchange.ProofAnswerData Benitoite.Exchange.ProofAnswerData renameCertificate
#print axioms Benitoite.Exchange.ProofAnswerData.replay
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_resource_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_simulation
