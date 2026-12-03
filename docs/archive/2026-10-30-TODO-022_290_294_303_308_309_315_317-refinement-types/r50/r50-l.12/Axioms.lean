import Benitoite
import SurfaceCheck.Batch

open Lean Elab.Command
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface
open Benitoite.Exchange

macro "printPrivateAxioms " m:ident ns:ident n:ident : command => do
  let full := Name.num (`_private ++ m.getId) 0 ++ ns.getId ++ n.getId
  `(#print axioms $(Lean.mkIdent full))

#print axioms config_preservation
#print axioms config_steps_preservation
#print axioms config_initial_typing
#print axioms program_guarantees
#print axioms Surface.main_typed_realized
#print axioms Surface.main_start
#print axioms Surface.surface_guarantees
#print axioms Surface.linked_main
#print axioms CheckInput.checkCanonical_linked_transfer
#print axioms CheckInput.checkCanonical_complete_sound
#print axioms CheckInput.checkCanonical_resource_sound
#print axioms CheckInput.checkCanonical_simulation
#print axioms CheckInput.checkCanonical_response_exists
#print axioms CheckInput.prepareCanonical_wellFormed
#print axioms CheckInput.prepareCanonical_basis_exists
#print axioms CheckInput.proofRecheck_sound
#print axioms CheckInput.proofRecheck_completed_sound
#print axioms CheckInput.proofRecheck_response_exists
#print axioms CheckAccept.checkProgramAccepted_sound
#print axioms Builtins.ExternalAssumptions.checked_typed
#print axioms Builtins.ExternalAssumptions.external_adequate
#print axioms ExternalModels.ModelCase.composition
#print axioms ExternalModels.responses
#print axioms ExternalModels.shape_inputs
#print axioms ExternalModels.handle_inputs
#print axioms Model.scopeConditions
#print axioms ModelHttp.scopeConditions
#print axioms ModelTargets.scopeConditions
#print axioms Benitoite.Interval.BudgetAnalysis.analyzeExpr_returned
#print axioms Benitoite.Interval.BudgetAnalysis.analyzeBody_returned
#print axioms Benitoite.Interval.ReportFlow.analyzeExpr_returned_member
#print axioms ProofAnswerData.decode
#print axioms ProofRecheck.checkTable
#print axioms ProofRecheck.run
#print axioms SurfaceCheck.Batch.run
printPrivateAxioms Benitoite.Exchange.CheckInput Benitoite.Exchange.CheckInput checkExternals
printPrivateAxioms Benitoite.Exchange.ProofRecheck Benitoite.Exchange.ProofRecheck optionalStop
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch optionalStop
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch originalAnswers
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch borrowAnswers
printPrivateAxioms SurfaceCheck.Batch SurfaceCheck.Batch checkExchange

printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andFalseDef
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples consumeProof
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andSubtypeProof
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andFalseProof
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andProofs
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andFalseCheck
printPrivateAxioms Benitoite.Exchange.ProofSearchExamples Benitoite.Release.Refinement.Surface.ProofSearchExamples andFalseScan

run_cmd do
  let env ← getEnv
  let mut count : Nat := 0
  for (name, _) in env.constants.toList do
    let text := name.toString
    if text.contains "Benitoite.Exchange.ProofRecheck" ||
        text.startsWith "_private.SurfaceCheck.Batch." || text.startsWith "SurfaceCheck.Batch." then
      count := count + 1
      for dependency in ← Lean.collectAxioms name do
        unless [`propext, `Classical.choice, `Quot.sound].contains dependency do
          throwError "unexpected axiom {dependency} in {name}"
  unless count > 0 do throwError "no declarations audited"
  logInfo m!"{count} declarations audited, no unexpected axioms or sorryAx"
