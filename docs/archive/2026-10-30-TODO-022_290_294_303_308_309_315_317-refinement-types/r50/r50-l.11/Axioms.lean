import SurfaceCheck.Main
import SurfaceCheck.Batch
import Benitoite.Exchange.ProofRecheckSound
import Benitoite.Exchange.CheckInputSimulation

open Lean Lean.Elab.Command

#print axioms Benitoite.Exchange.CheckInput.inheritedPreparation
#print axioms Benitoite.Exchange.CheckInput.inheritedRecheck
#print axioms Benitoite.Exchange.CheckInput.inheritedStrict
#print axioms Benitoite.Exchange.CheckInput.proofRecheck_completed_sound
#print axioms Benitoite.Exchange.CheckInput.proofRecheck_response_exists
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_resource_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_simulation
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_response_exists

#print axioms Benitoite.Exchange.CheckInput.prepareWithProofSteps
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical
#print axioms SurfaceCheck.Batch.run
#print axioms run

run_cmd do
  let mut named := 0
  for (name, info) in (← getEnv).constants.toList do
    let value := name.toString
    let relevant := value.startsWith "SurfaceCheck.Batch." || value.startsWith "_private.SurfaceCheck.Batch." ||
      value.startsWith "_private.SurfaceCheck.Main." ||
      (value.startsWith "_private.Benitoite.Exchange.CheckInput." && value.endsWith ".prepareCheckedParts")
    if relevant && (info matches .defnInfo _) then
      named := named + 1
      for dependency in ← Lean.collectAxioms name do
        unless ["propext", "Quot.sound", "Classical.choice"].contains dependency.toString do
          throwError "unexpected axiom {dependency} in {name}"
      elabCommand (← `(#print axioms $(mkIdent name)))
  unless named > 0 do throwError "no preparation or entry definitions inspected"
  logInfo m!"{named} preparation and C17 definitions audited, no unexpected axioms or sorryAx"
