import Benitoite.Release.Refinement.Surface.CheckEntrypoints
import Benitoite.Release.Refinement.Surface.CheckAccept
import Benitoite.Release.Refinement.Surface.CheckMaterials
namespace RVC2
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Check CheckSubtyping
private def int : Ty := .base .integer
private def one : Expr := .literal (.integer ⟨1, by decide⟩)
private def builtins : Builtins := {
  sig := fun _ => none, delta := fun _ _ _ _ _ => none,
  ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
  isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
  refGet := "get", refSet := "set" }
-- 結果型: 頂上 {v = n}
private def topD : FunDecl := {
  tparams := [], neffs := 0, names := ["n"], params := [int],
  ret := .refined int (.eq (.var 0) (.var 1)), eff := Eff.empty }
-- 結果型: List[Integer{v = n}]
private def listD : FunDecl := {
  tparams := [], neffs := 0, names := ["n"], params := [int],
  ret := .list (.refined int (.eq (.var 0) (.var 1))), eff := Eff.empty }
-- 結果型: function(x: Integer) -> Integer{v = n}
private def fnD : FunDecl := {
  tparams := [], neffs := 0, names := ["n"], params := [int],
  ret := .fn ["x"] [int] (.refined int (.eq (.var 0) (.var 1))) Eff.empty, eff := Eff.empty }
private def needLD : FunDecl := {
  tparams := [], neffs := 0, names := ["xs"], params := [.list int], ret := .base .unit, eff := Eff.empty }
private def needFD : FunDecl := {
  tparams := [], neffs := 0, names := ["h"], params := [.fn ["x"] [int] int Eff.empty], ret := .base .unit, eff := Eff.empty }
private def fnPD : FunDecl := {
  tparams := [], neffs := 0, names := ["n"], params := [int], ret := .fn ["x"] [int] int Eff.empty, eff := Eff.empty }
private def input : Check.Input := {
  D := {funs := fun f => if f = "top" then some topD else if f = "lst" then some listD
          else if f = "fn" then some fnD else if f = "fnp" then some fnPD else if f = "needL" then some needLD else if f = "needF" then some needFD else none, cons := fun _ => none},
  builtinSource := .custom builtins, opPrim := fun _ _ => none,
  formation := {atoms := [], ctors := fun _ => []}, proofSteps := 1000 }
private def call (f : String) (e : Expr) : Expr := .call (.funName f [] []) [some "n"] [0] (.cons e .nil)
private def ok (Γ : Ctx) (e : Expr) : String :=
  match Check.checkExpr input [] Γ [] none .other [] e with
  | .error _ => "error"
  | .ok _ => "ok"
private def okExp (Γ : Ctx) (e : Expr) (target : Ty) : String :=
  match CheckInfer.inferBlockExpected input {} [] [] [] Γ [] none .tail [] (.last e) target Eff.empty with
  | .error _ => "infer-error"
  | .ok s => if Check.checkBlockAt input [] [] [] Γ [] none .tail [] (.last e) target Eff.empty (CheckFinite.guide [] s.guide) then "ok" else "check-false"
#eval ok [] (call "top" one)
#eval ok [] (call "lst" one)
#eval ok [some int] (call "lst" (.local 0))
#eval ok [] (call "fn" one)
#eval ok [some int] (call "fn" (.local 0))
#eval okExp [] (call "lst" one) (.list int)
#eval okExp [] (call "lst" one) (.list (.refined int (.eq (.var 0) (.integer 1))))
#eval okExp [] (call "fn" one) (.fn ["x"] [int] int Eff.empty)
private def okBlk (Γ : Ctx) (b : Block) : String :=
  match Check.checkBlock input [] Γ [] none .tail [] b with
  | .error _ => "error"
  | .ok _ => "ok"
private def callL (f : String) (lbl : String) (e : Expr) : Expr := .call (.funName f [] []) [some lbl] [0] (.cons e .nil)
#eval "--- block/arg"
#eval okBlk [] (.bind .bind (.list int) (call "lst" one) (.last .unit))
#eval okBlk [] (.bind .bind (.fn ["x"] [int] int Eff.empty) (call "fn" one) (.last .unit))
#eval ok [] (callL "needL" "xs" (call "lst" one))
#eval ok [] (callL "needF" "h" (call "fn" one))
#eval okBlk [] (.seq (callL "needL" "xs" (call "lst" one)) (.last .unit))
#eval "--- dyn"
#eval okBlk [] (.bind .bind int (.call (call "fn" one) [some "x"] [0] (.cons one .nil)) (.last .unit))
#eval okBlk [] (.bind .bind int (.call (call "top" one) [some "x"] [0] (.cons one .nil)) (.last .unit))
#eval okBlk [] (.bind .bind int (.call (call "fnp" one) [some "x"] [0] (.cons one .nil)) (.last .unit))
#eval ok [] (callL "needF" "h" (call "fnp" one))
end RVC2
