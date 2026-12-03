import Benitoite.Release.Refinement.StandardSafeBodies
import Benitoite.Release.Refinement.StandardModelResponse
import Benitoite.Release.Refinement.StandardModelProgram
import Benitoite.Release.Refinement.SurfaceStandardSupport
import Benitoite.Release.Refinement.MainEffects
import Benitoite.Release.Refinement.Surface.CheckInfer


namespace CheckedBodyAudit
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.InternalContracts
open Benitoite.Release.Refinement.StandardSafe.Checks
set_option maxRecDepth 5000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

-- 単位の本体が要求する組込み名と、実際の合成表の署名を照合する。
example : (StandardModel.builtins (StandardModel.program [])).sig "Refinement.check" =
 some RefinementCheck.signature := rfl
example (k : Kind) (value : Val) :
 RefinementCheck.accepts value k.success = checkValue k value := by
 cases k <;> cases ht : value.toTerm? <;>
   simp [RefinementCheck.accepts,Kind.success,Kind.predicate,checkValue,checkedIntegerType,
     checkedLengthType,checkedIndexType,Ty.sort?,ht]
example (a : Ty) (value : Val) :
 RefinementCheck.accepts value (checkedLengthType StandardSafe.names a) = checkValue .length value := by
 cases ht : value.toTerm? <;>
   simp [RefinementCheck.accepts,Kind.success,Kind.predicate,checkValue,checkedLengthType,Ty.sort?,ht]
example (a : Ty) (value : Val) :
 RefinementCheck.accepts value (checkedIndexType StandardSafe.names a) = checkValue .index value := by
 cases ht : value.toTerm? <;>
   simp [RefinementCheck.accepts,Kind.success,Kind.predicate,checkValue,checkedIndexType,Ty.sort?,ht]

example (k : Kind) : PublicNames.checkAdmits (TypeCtx.constraints k.context)
 (Ty.normTys [k.carrier,k.success]) := by
 change ∃ p, k.success.norm.norm = (Ty.refined k.carrier.norm p).norm
 exact ⟨k.predicate,by cases k <;> rfl⟩

-- 閉じた評価の一般の補題を、実際の明示的な検査の正常応答へ結ぶ。
theorem integer_run_ok (render : Ty → String) (lo hi value : Benitoite.Release.Integer64Value)
 (lower : lo.toInt ≤ value.toInt) (upper : value.toInt ≤ hi.toInt) :
 let v : Val := .con StandardSafe.names.checkedIntegerCtor []
   [.const (.integer lo),.const (.integer hi),.const (.integer value)]
 RefinementCheck.run render (Kind.carrier .integer) (Kind.success .integer) v =
 .val (RefinementCheck.ok (Kind.success .integer) v) :=
 RefinementCheck.run_ok rfl (integer_check_true lo hi value lower upper)

theorem length_run_ok (render : Ty → String) (lo hi n : Benitoite.Release.Integer64Value)
 (xs : List Val) (a : Ty) (ground : (Val.list xs).Ground)
 (count : n.toInt = xs.length) (lower : lo.toInt ≤ n.toInt) (upper : n.toInt ≤ hi.toInt) :
 let v : Val := .con StandardSafe.names.checkedLengthCtor [a]
   [.const (.integer lo),.const (.integer hi),.const (.integer n),.list xs]
 RefinementCheck.run render (.data StandardSafe.names.checkedLength [a])
   (checkedLengthType StandardSafe.names a) v =
 .val (RefinementCheck.ok (checkedLengthType StandardSafe.names a) v) :=
 RefinementCheck.run_ok rfl (length_check_true lo hi n xs a ground count lower upper)

theorem index_run_ok (render : Ty → String) (i : Benitoite.Release.Integer64Value)
 (xs : List Val) (element : Val) (a : Ty) (ground : (Val.list xs).Ground) (ge : element.Ground)
 (lower : 0 ≤ i.toInt) (upper : i.toInt < xs.length) :
 let v : Val := .con StandardSafe.names.checkedIndexCtor [a] [.list xs,.const (.integer i),element]
 RefinementCheck.run render (.data StandardSafe.names.checkedIndex [a])
   (checkedIndexType StandardSafe.names a) v =
 .val (RefinementCheck.ok (checkedIndexType StandardSafe.names a) v) :=
 RefinementCheck.run_ok rfl (index_check_true i xs element a ground ge lower upper)

private def zero : Val := .const (.integer ⟨0,by decide⟩)
private def one : Val := .const (.integer ⟨1,by decide⟩)
private def unit : Val := .const .unit
-- Kind.success と RefinementCheck.accepts が、成功と境界外を同じ述語で区別する。
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedIntegerCtor [] [zero,one,zero]) (Kind.success .integer) = true
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedIntegerCtor [] [zero,zero,one]) (Kind.success .integer) = false
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedLengthCtor [.base .unit] [zero,one,one,.list [unit]]) (checkedLengthType StandardSafe.names (.base .unit)) = true
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedLengthCtor [.base .unit] [zero,one,zero,.list [unit]]) (checkedLengthType StandardSafe.names (.base .unit)) = false
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedIndexCtor [.base .unit] [.list [unit],zero,unit]) (checkedIndexType StandardSafe.names (.base .unit)) = true
#guard RefinementCheck.accepts (.con StandardSafe.names.checkedIndexCtor [.base .unit] [.list [unit],one,unit]) (checkedIndexType StandardSafe.names (.base .unit)) = false

end CheckedBodyAudit

open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.InternalContracts
open Benitoite.Release.Refinement.Surface
namespace CheckOptions
private def q : Check.Input := {
 D := {
   funs := fun _ => none
   cons := StandardOrdinaryCoreProgram.program.cons
   dataConstructors := fun d => if d = StandardSafe.names.checkedInteger then [StandardSafe.names.checkedIntegerCtor] else []}
 builtinSource := .custom StandardSafe.builtins
 opPrim := fun _ _ => none
 formation := {atoms := [], ctors := fun d => if d = StandardSafe.names.checkedInteger then [StandardSafe.names.checkedIntegerCtor] else []}
 proofSteps := 1000 }
private def nominal : Ty := .data StandardSafe.names.checkedInteger []
private def alts : List Benitoite.Release.Alt := [⟨.con StandardSafe.names.checkedIntegerCtor [.var,.var,.var],[0,1,2]⟩]
#guard (CheckInfer.inferFieldLinks q alts nominal).length = 3
private def term : Term := .dataValue StandardSafe.names.checkedIntegerCtor [some (.var 2),some (.var 1),some (.var 0)]
#guard (valueBindingType nominal [StandardSafe.names.checkedIntegerCtor] term).refinementPredicates.length = 1
#guard (valueBindingType nominal [StandardSafe.names.checkedIntegerCtor] term).refinementPredicates.all
 (predEq (predicateIff (.constructorIs (.var 0) StandardSafe.names.checkedIntegerCtor)
   (.constructorIs (.dataValue StandardSafe.names.checkedIntegerCtor [some (.var 3),some (.var 2),some (.var 1)]) StandardSafe.names.checkedIntegerCtor)))
#guard ValueSlot.retainableAt .data [StandardSafe.names.checkedIntegerCtor] 1
 (.eq (.field ⟨StandardSafe.names.checkedInteger,StandardSafe.names.checkedIntegerCtor,0,.integer⟩ (.var 1)) (.var 2)) = false
#guard (CheckInfer.inferFieldLinks q alts nominal).map (fun l => (l.slot,l.raw,l.route.length)) = [(0,0,1),(1,1,1),(2,2,1)]

-- 構築式そのものと、構築後の局所参照では値の項の有無も違う。
private def constructed : Expr := .record StandardSafe.names.checkedIntegerCtor [] [0,1,2]
 (.cons (.local 2) (.cons (.local 1) (.cons (.local 0) .nil)))
private def seed : CheckInfer.Synth := {type := nominal, effect := Eff.empty, guide := .unknown}
#guard constructed.valueOf?.isNone
#guard (CheckInfer.bindValue .related q {} [] [] [] constructed seed).2.isNone
#guard (CheckInfer.bindValue .related q {} [some nominal] [] [] (.local 0) seed).2.isSome
end CheckOptions

#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger
#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger_annotation
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength_annotation
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex_annotation
#print axioms Benitoite.Release.Refinement.StandardModel.response_assumptions
#print axioms Benitoite.Release.Refinement.StandardModel.program_typed
#print axioms Benitoite.Release.Refinement.preservation
#print axioms Benitoite.Release.Refinement.steps_preservation
#print axioms Benitoite.Release.Refinement.progress
#print axioms Benitoite.Release.Refinement.step_sound
#print axioms Benitoite.Release.Refinement.initial_typing
#print axioms Benitoite.Release.Refinement.step_target_sound
#print axioms Benitoite.Release.Refinement.reachable_target_sound
#print axioms Benitoite.Release.Refinement.reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.effect_soundness
#print axioms Benitoite.Release.Refinement.effect_soundness_noLamNames
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound

#print axioms Benitoite.Release.Refinement.StandardSafe.registered_bodies
#print axioms Benitoite.Release.Refinement.StandardSafe.precise_rows_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.Kind.body
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.Kind.row
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.Environment
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.finish
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.checkInteger_row_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.checkLength_row_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.checkIndex_row_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.integer_check_true
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.length_check_true
#print axioms Benitoite.Release.Refinement.StandardSafe.Checks.index_check_true
#print axioms CheckedBodyAudit.integer_run_ok
#print axioms CheckedBodyAudit.length_run_ok
#print axioms CheckedBodyAudit.index_run_ok
