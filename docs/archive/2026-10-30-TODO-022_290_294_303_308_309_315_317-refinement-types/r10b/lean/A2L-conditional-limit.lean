import Benitoite.Release.Refinement.Surface.LetBindingCompletion
import Benitoite.Release.Refinement.Surface.CheckEntrypoints
import Benitoite.Release.Refinement.Surface.CheckOpenInfer

namespace Benitoite.Release.Refinement.Surface.LetBindingConditionalLimit
open LetBindingSource Check CheckSubtyping
set_option maxHeartbeats 2400000

private def int : Ty := .base .integer
private def positive : Ty := .refined int (.lt (.integer 0) (.var 0))
private def five : Expr := .literal (.integer ⟨5, by decide⟩)
private def zero : Expr := .literal (.integer ⟨0, by decide⟩)
private def builtins : Builtins := {
  sig := fun _ => none, delta := fun _ _ _ _ _ => none,
  ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
  isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
  refGet := "get", refSet := "set" }
private def input : Check.Input := {
  D := {funs := fun _ => none, cons := fun _ => none}
  builtinSource := .custom builtins, opPrim := fun _ _ => none,
  formation := {atoms := [], ctors := fun _ => []}, proofSteps := 10000 }
private def correlation : Ty := .refined (.base .boolean)
  (.or (.and (boolCond (.var 0) true) (.lt (.integer 0) (.var 1)))
    (.and (boolCond (.var 0) false) (.not (.lt (.integer 0) (.var 1)))))
private def boolContext : Ctx := Ctx.extend (Ctx.extend [] int) correlation
private def boolSource : Ty := ((boolContext[0]?).join).getD (.base .boolean)
private def boolBody (nested : Bool) : Block :=
  let r := (relation? input.D.dataConstructors boolSource (.local 0)).getD .truth
  let t := if nested then Ty.refined boolSource r else completeLetType input.D.dataConstructors (⟨.inferred,.named⟩ : LetSourceInfo) boolSource (.local 0)
  .bind .bind t (.local 0) (.last (.ite (.local 0) (.lastBind .bind positive (.local 2)) .empty))
#eval (Check.checkBlock input [] boolContext [] none .other []
  (.last (.ite (.local 0) (.lastBind .bind positive (.local 1)) .empty))).toBool
#eval (Check.checkBlock input [] boolContext [] none .other [] (boolBody false)).toBool

end Benitoite.Release.Refinement.Surface.LetBindingConditionalLimit
