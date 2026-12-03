import Benitoite.Release.Refinement.StandardOperatorPrecision
import Benitoite.Exchange.CanonicalNames
import Benitoite.Release.Refinement.BooleanResult
namespace Benitoite.Release.Refinement.StandardOperatorPrecision
open Benitoite.Interval StandardScalar
set_option linter.unusedSimpArgs false

theorem trial_add (P : Program) (B : Builtins) (Ψ : StoreTy)
    (left right target : Benitoite.Release.Integer64Value)
    (normal : integerChecked .integer64 (left.toInt + right.toInt) = .normal (.ofInteger .integer64 target)) :
    HasTypeVQ P B Ψ Qempty [] [] [] (.const (.integer target))
      ((Entry.add .integer64).result (.integer left.toInt) (.integer right.toInt)) := by
  have math := (integerChecked_normal .integer64 _ target).mp normal
  change target.toInt = left.toInt + right.toInt at math
  have ann : Ty.Annotation P [] [] ((Entry.add .integer64).result (.integer left.toInt) (.integer right.toInt)) := by
    constructor
    all_goals simp [Entry.result,Entry.output,Entry.input,integerBase,Entry.predicate,embedTy,IntKind.type,
      Ty.Annotation,Ty.WF,Ty.Sorted,Ty.Declared,Pred.WF,Pred.VarsIn,Pred.Sorted,Pred.Declared,
      Term.Declared,Term.HasSort,Term.Shape,Term.References,Term.VarsIn,Ctx.Readable,Ty.HasSort,Ty.sort?,Ordinary,Ty.core,
      Ty.NotContCore,Ctx.declarationSelf,Ctx.extend,Ty.shiftV]
  exact .V_Refine (.V_Const trivial) rfl rfl ann.sorted.2 ann.wf.2.1
    (.closed (by simp [Entry.predicate,Pred.open,predBind,Pred.WF,Pred.VarsIn,Term.VarsIn,termBind,termBind?])
      (by simp [Entry.predicate,Pred.open,predBind,Pred.Sorted,Term.HasSort,Term.Shape,Term.References,Term.VarsIn,termBind,termBind?])
      (by simp [Entry.predicate,Pred.open,predBind,termBind,termBind?,Pred.evalClosed,Pred.evalWith,Pred.atomReady,
        Pred.atomValue,termReady,Term.observe,Term.interpret,integerAs,observeAs,Observation.sort,Observation.integerD,IntegerValue.toInt,
        Pred.WF,Pred.VarsIn,Pred.Sorted,Term.HasSort,Term.Shape,Term.References,Term.VarsIn,math]))
    trivial ann.declared.2

theorem trial_float (P : Program) (B : Builtins) (Ψ : StoreTy) (left right : UInt64) :
    HasTypeVQ P B Ψ Qempty [] [] []
      (.const (.boolean (ieeeCompare 52 11 left.toNat right.toNat .gt)))
      ((Entry.order .float64 .gt).result (.float64 left) (.float64 right)) := by
  apply BooleanResult.typed
  · constructor
    all_goals simp [Entry.result,Entry.output,Entry.predicate,StandardOrderResponse.predicate,Order.comparison,
      predicateIff,boolCond,Ty.WF,Ty.Sorted,Ty.Declared,Pred.WF,Pred.VarsIn,Pred.Sorted,Pred.Declared,
      Term.Declared,Term.HasSort,Term.Shape,Term.References,Term.VarsIn,Ctx.Readable,Ty.HasSort,Ty.sort?,Ordinary,Ty.core,
      Ty.NotContCore,Ctx.declarationSelf,Ctx.extend,Ty.shiftV,Comparison.Allowed]
  · simp [BooleanResult.accepts,Entry.result,Entry.output,Entry.predicate,StandardOrderResponse.predicate,Order.comparison,
      predicateIff,boolCond,Pred.open,predBind,termBind,termBind?,Pred.closedTrue,Pred.evalClosed,Pred.evalWith,Pred.atomReady,
      Pred.atomValue,termReady,Term.observe,Term.interpret,observeAs,Observation.sort,Observation.compare,
      Pred.WF,Pred.VarsIn,Pred.Sorted,Term.HasSort,Term.Shape,Term.References,Term.VarsIn,Comparison.Allowed]
    cases ieeeCompare 52 11 left.toNat right.toNat .gt <;> rfl
example : Benitoite.Exchange.CanonicalNames.primitiveName "%Integer.add.refined" = "%Integer.add.refined" ∧
    Benitoite.Exchange.CanonicalNames.primitiveName "%Float.greater.refined" = "%Float.greater.refined" := by decide
end Benitoite.Release.Refinement.StandardOperatorPrecision
