import Benitoite.Release.Refinement.Surface.CheckEntrypoints
import Benitoite.Release.Refinement.Surface.CheckAccept
import Benitoite.Release.Refinement.Surface.CheckMaterials
namespace RVC2P
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Check CheckSubtyping
private def int : Ty := .base .integer
private def lit (n : Nat) (h : n ≤ 9223372036854775807 := by decide) : Expr := .literal (.integer ⟨n, h⟩)
private def builtins : Builtins := {
  sig := fun _ => none, delta := fun _ _ _ _ _ => none,
  ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
  isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
  refGet := "get", refSet := "set" }
private def pickD : FunDecl := {
  tparams := [], neffs := 0, names := ["a","b"], params := [int,int],
  ret := .refined int (.eq (.var 0) (.var 1)), eff := Eff.empty }
private def needThreeD : FunDecl := {
  tparams := [], neffs := 0, names := ["n"], params := [.refined int (.eq (.var 0) (.integer 3))],
  ret := .base .unit, eff := Eff.empty }
private def input : Check.Input := {
  D := {funs := fun f => if f = "pick" then some pickD else if f = "need3" then some needThreeD else none,
        cons := fun _ => none},
  builtinSource := .custom builtins, opPrim := fun _ _ => none,
  formation := {atoms := [], ctors := fun _ => []}, proofSteps := 1000 }
private def retP : Ty := .refined int (.eq (.var 0) (.var 1))
private def partialE : Expr :=
  .partialCall (.funName "pick" [] []) ["a","b"] (.hole (some "b") 1 int (.expr (some "a") 0 (lit 5) .nil)) retP Eff.empty
private def hTy : Ty := .dependentFn (.param "b" int (.done retP Eff.empty))
private def body (k : Nat) (h : k ≤ 9223372036854775807 := by decide) : Block :=
  .bind .bind hTy partialE
    (.last (.call (.funName "need3" [] []) [some "n"] [0]
      (.cons (.call (.local 0) [some "b"] [0] (.cons (.literal (.integer ⟨k, h⟩)) .nil)) .nil)))
private def okBlk (b : Block) : String :=
  match Check.checkBlock input [] [] [] none .tail [] b with
  | .error _ => "error"
  | .ok _ => "ok"
#eval okBlk (body 3)
#eval okBlk (body 4)
end RVC2P
