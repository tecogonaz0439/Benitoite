import Benitoite.Release.Refinement.Surface.CertificateScan
import Benitoite.Release.Refinement.Surface.CheckPropositional

/-! 一つの枝の事実と、その事実を前提にする一つの部分型検査を分けて測る。
正式な定義・候補表・主定理は変更しない。実 CLI から採った操作列ではない。 -/
namespace Benitoite.Release.Refinement.Surface.K10P01
open CheckSubtyping

private def intTy : Ty := .base .integer

private def builtins : Builtins where
  sig := fun _ => none
  delta := fun _ _ _ _ _ => none
  ioResponse := fun _ _ _ _ _ _ => False
  releaseResponse := fun _ _ => False
  isResource := fun _ => false
  effects := fun _ => none
  sat := fun _ _ _ => False
  refGet := "Reference.get"
  refSet := "Reference.set"

private def input (limit : Nat) : Check.Input where
  D := { funs := fun _ => none, cons := fun _ => none }
  builtinSource := .custom builtins
  opPrim := fun _ _ => none
  formation := { atoms := [], ctors := fun _ => [] }
  proofSteps := limit

private def outerCtx : Ctx := [some intTy]
private def positiveX : Pred := .lt (.integer 0) (.var 0)
private def conditionPred : Pred :=
  .and (boolCond (.var 0) true) positiveX.lift

private def conditionTy : Ty := .refined (.base .boolean) conditionPred
private def conditionCtx : Ctx := outerCtx.extend conditionTy
private def factPremises : List Pred := conditionCtx.facts ++ [boolCond (.var 0) true]
private def fact : Pred := conditionPred.open (.boolean true)
private def factGoal : Pred := fact.shiftV 1 0

-- 内部探索が作った証明書はそのまま使う。境界を指定するための操作を末尾に足す。
private def withOperations (n : Nat) (proof : LogicCertificate) : LogicCertificate :=
  { proof with actions := proof.actions ++
      List.replicate (n - proof.actions.length) (.work .checkCertificate .node) }

private def factProof : LogicCertificate :=
  withOperations 90001 (CheckPropositional.automatic 100000 factPremises factGoal)

-- 部分型側は条件値の束縛を持たず、採用した枝の事実を Φ から読む。
private def leafGoal : Pred := positiveX.lift
private def leafPremises : List Pred := assumptions outerCtx [fact] intTy
private def leafProof : LogicCertificate :=
  withOperations 11 (CheckPropositional.automatic 100000 leafPremises leafGoal)

private def badFactProof : LogicCertificate :=
  { factProof with certificate := .use 999999 }

private def leaf (q : Check.Input) (facts : List Pred) : Decision × Bool :=
  let ctx := outerCtx.extend intTy
  let premises := assumptions outerCtx facts intTy
  let cert : LeCertificate := .introduce intTy leafGoal leafProof
  let hints : Check.Hints := { subtypes := [cert] }
  ((leafProof.inContext ctx premises leafGoal).result q.proofSteps premises leafGoal,
   Check.subtype q outerCtx facts hints 0 intTy (.refined intTy leafGoal))

private structure Trial where
  label : String
  factLimit : Nat
  leafLimit : Nat
  factDecision : Decision
  draftChecksFact : Bool
  checkAdmitsFact : Bool
  leafResult : Option (Decision × Bool)
  deriving Repr

private def observe (label : String) (bodyQ factQ : Check.Input) (proof : LogicCertificate) :
    Trial :=
  let decision := (proof.inContext conditionCtx factPremises factGoal).result
    factQ.proofSteps factPremises factGoal
  let draft := CertificateScan.factsEntailed conditionCtx factQ.proofSteps factPremises
    [factGoal] [proof]
  let admitted := Check.factsEntailedAt conditionCtx factQ.proofSteps factPremises [factGoal] [proof]
  ⟨label, factQ.proofSteps, bodyQ.proofSteps, decision, draft.progress == CertificateScan.Progress.checked, admitted,
    if admitted then some (leaf bodyQ [fact]) else none⟩

private def production : Check.Input := input 9000
private def comparison (multiplier : Nat) : Check.Input :=
  { production with proofSteps := CertificateScan.comparisonLimit production.proofSteps multiplier }

private def fixedFacts : Check.Input := { comparison 10 with proofSteps := 100000 }

private def rows : List Trial :=
  [observe "9000-x1" (comparison 1) (comparison 1) factProof,
   observe "9000-x10" (comparison 10) (comparison 10) factProof,
   observe "fixed-facts" (comparison 10) fixedFacts factProof,
   observe "leaf-only-stop" (input 10) fixedFacts factProof,
   observe "invalid-at-100000" (comparison 10) fixedFacts badFactProof,
   observe "invalid-at-110000" (comparison 10) (input 110000) badFactProof]

private def matchesExpected (r : Trial) (factDecision : Decision)
    (leafResult : Option (Decision × Bool)) : Bool :=
  decide (r.factDecision = factDecision) &&
    r.draftChecksFact == factDecision.isProved &&
    r.checkAdmitsFact == factDecision.isProved &&
    decide (r.leafResult = leafResult)

#eval do
  let exhausted : Decision := Decision.unknown (some ProofStop.stepsExhausted)
  let expected : List (Decision × Option (Decision × Bool)) :=
    [(exhausted, none), (exhausted, none), (Decision.proved, some (Decision.proved, true)),
     (Decision.proved, some (exhausted, false)), (Decision.rejected, none), (Decision.rejected, none)]
  IO.println s!"factOperations={factProof.actions.length} leafOperations={leafProof.actions.length}"
  for row in rows do
    IO.println (reprStr row)
  let withoutFact : Decision × Bool := leaf (comparison 10) []
  let expectedWithoutFact : Decision × Bool := (Decision.rejected, false)
  IO.println s!"leafWithoutFact={reprStr withoutFact}"
  unless factProof.actions.length == 90001 && leafProof.actions.length == 11 &&
      decide (withoutFact = expectedWithoutFact) &&
      rows.length == expected.length &&
      (rows.zip expected).all (fun (actual, wanted) =>
        matchesExpected actual wanted.1 wanted.2) do
    throw (IO.userError "局所の対照が期待と一致しない")

end Benitoite.Release.Refinement.Surface.K10P01
