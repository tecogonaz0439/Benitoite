import Benitoite.Release.Refinement.Surface.CheckEntrypoints
import Benitoite.Release.Refinement.Surface.CheckAccept
import Benitoite.Release.Refinement.Surface.CheckMaterials
namespace RVC3P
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
private def unitT : Ty := .base .unit
private def fD : FunDecl := {
  tparams := [], neffs := 0, names := ["a","k"],
  params := [int, .fn ["x"] [.refined int (.lt (.var 1) (.var 0))] (.base .unit) Eff.empty],
  ret := .base .unit, eff := Eff.empty }
private def input : Check.Input := {
  D := {funs := fun f => if f = "f" then some fD else if f = "pick" then some pickD else if f = "need3" then some needThreeD else none,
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
-- h09: pick(a: _, b: 1)。結果型の頂上の層（v = b）は固定の b を読むので除く。
private def partialH09 : Expr :=
  .partialCall (.funName "pick" [] []) ["a","b"] (.hole (some "a") 0 int (.expr (some "b") 1 (lit 1) .nil)) int Eff.empty
private def h09 : Block :=
  .bind .bind (.fn ["a"] [int] int Eff.empty) partialH09
    (.bind .bind int (.call (.local 0) [some "a"] [0] (.cons (lit 5) .nil)) (.last .unit))
#eval okBlk h09
-- 対照: 穴の型を固定の値で書いた lt(b: _, a: 5) の部分適用（穴の型 {v | 5 < v}）
private def ltD : FunDecl := {
  tparams := [], neffs := 0, names := ["a","b"], params := [int, .refined int (.lt (.var 1) (.var 0))],
  ret := .base .unit, eff := Eff.empty }
private def weakTy : Ty := .fn ["x"] [int] unitT Eff.empty
private def strongTy : Ty := .fn ["x"] [.refined int (.lt (.integer 10) (.var 0))] unitT Eff.empty
private def partialF (holeTy : Ty) : Expr :=
  .partialCall (.funName "f" [] []) ["a","k"] (.expr (some "a") 0 (lit 5) (.hole (some "k") 1 holeTy .nil)) unitT Eff.empty
private def okBlkG (Γ : Ctx) (b : Block) : String :=
  match Check.checkBlock input [] Γ [] none .tail [] b with
  | .error _ => "error"
  | .ok _ => "ok"
private def h13 (holeTy : Ty) : Block :=
  .bind .bind (.fn ["k"] [holeTy] unitT Eff.empty) (partialF holeTy)
    (.last (.call (.local 0) [some "k"] [0] (.cons (.local 1) .nil)))
#eval "--- h13 weak / strong"
#eval okBlkG [some weakTy] (h13 weakTy)
#eval okBlkG [some strongTy] (h13 weakTy)
end RVC3P
