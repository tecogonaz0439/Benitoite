import SurfaceCheck.Main
import Benitoite.Exchange.CheckInputSimulation
import Benitoite.Release.Refinement.TypedMeaning

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

/-! R50-L.07c の A-L。作業木の `formal/` から共有ロックの包みで
`env lean -M 12288` を使い、このファイルを検査する。 -/
#print axioms Term.interpret
#print axioms interpretFieldSlot
#print axioms Term.interpret_constructed_field
#print axioms Term.interpret_congr
#print axioms Term.interpret_rename_model
#print axioms Term.observe_sound
#print axioms Pred.evalClosed_sound
#print axioms TypedMeaning.bridge_slots
#print axioms TypedMeaning.carrierFacts_meaning_closed
#print axioms typed_value_meaning_closed
#print axioms Entails.sound
#print axioms IntegerProjection.predicate
#print axioms IntegerProjection.predicate_sound
#print axioms CheckFormation.projectionCheck
#print axioms CheckFormation.projectionCheck_sound
#print axioms Certificate.withProjection
#print axioms Certificate.prepareProjection
#print axioms Certificate.check
#print axioms Certificate.sound_at
#print axioms CertificateKernel.implication_sound_at
#print axioms checkAccounted_proved
#print axioms ProofContract.Accepted.sound
#print axioms CheckSubtyping.LogicCertificate.projection
#print axioms CheckSubtyping.LogicCertificate.inContext
#print axioms CheckSubtyping.LogicCertificate.checkAt
#print axioms CheckSubtyping.LogicCertificate.soundAt
#print axioms Check.factsEntailedAt
#print axioms CheckInfer.Certificates.forInput
#print axioms CheckInfer.logicProofAt
#print axioms CertificateScan.taggedProofWithAt
#print axioms Benitoite.Exchange.ProofQueries.report
#print axioms Benitoite.Exchange.ProofAnswerData.replay
#print axioms Benitoite.Exchange.ProofRecheck.run
open Benitoite.Exchange.CheckInput
#print axioms checkCanonical_linked_transfer
#print axioms checkCanonical_complete_sound
#print axioms checkCanonical_resource_sound
#print axioms checkCanonical_simulation

open Lean Elab Command in
run_cmd do
  let env ← getEnv
  let mut targets : Array String := #[]
  for (name, _) in env.constants.toList do
    let n := name.toString
    if n.contains "CertificateIntegerProjection" || n.contains "IntegerProjection." ||
        n.contains "Refinement.TypedMeaning." || n.contains "WireCertificate" ||
        n.contains "projectionCheck" || n.contains "prepareProjection" || n.contains "withProjection" ||
        n.contains "CheckSubtyping.unprepare" || n.contains "Check.prepareFacts" ||
        n.endsWith ".comparison_fact" || n.endsWith ".checkedRawResult_typed" then
      targets := targets.push n
      for dependency in ← Lean.collectAxioms name do
        unless ["propext", "Quot.sound", "Classical.choice"].contains dependency.toString do
          throwError "unexpected axiom {dependency} in {name}"
  unless !targets.isEmpty do throwError "no projection declarations audited"
  for target in targets.qsort (· < ·) do
    liftIO <| IO.println s!"audit-target: {target}"
  logInfo m!"{targets.size} declarations audited for projection, no unexpected axioms or sorryAx"
