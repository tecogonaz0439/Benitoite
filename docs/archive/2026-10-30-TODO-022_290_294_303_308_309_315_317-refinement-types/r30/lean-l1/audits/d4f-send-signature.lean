import Benitoite.Exchange.CheckInput

/-! 実入口と同じ名前の変換で sendIn の十欄を照らす。署名や入力は変更しない。 -/
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface

local instance : DecidableEq Benitoite.Release.TParam := by
  intro a b
  cases a; cases b
  simp only [Benitoite.Release.TParam.mk.injEq]
  infer_instance

local instance : DecidableEq Benitoite.Release.Refinement.TParamDecl := by
  intro a b
  cases a; cases b
  simp only [Benitoite.Release.Refinement.TParamDecl.mk.injEq]
  infer_instance

def readFirst (path : String) : IO Json := do
  let j ← IO.ofExcept (Json.parse (← IO.FS.readFile path))
  let xs ← IO.ofExcept (j.getObjValAs? (List Json) "inputs")
  match xs with
  | [x] => pure x
  | _ => throw (IO.userError "expected one input")

def main : IO Unit := do
  let some dir ← IO.getEnv "D4F_INPUT_DIR" | throw (IO.userError "missing D4F_INPUT_DIR")
  let input ← IO.ofExcept (fromJson? (← readFirst (dir ++ "named-programs-corpus.json")) : Except String Input)
  let raw ← readFirst (dir ++ "named-programs-builtins.json")
  let names ← IO.ofExcept (CanonicalNames.ofInputs input raw)
  let b ← IO.ofExcept (fromJson? (names.json raw) : Except String BuiltinInput)
  let some entry := b.prims.find? (·.name == "Http.sendIn")
    | throw (IO.userError "missing sendIn")
  let material ← IO.ofExcept entry.toMaterial
  let summary ← IO.ofExcept b.summaryTable
  let actual := primSignature summary entry material
  let expected := Benitoite.Release.Refinement.ScopeSignatures.sendIn
  let atoms := Benitoite.Release.Refinement.Surface.StandardSupport.atoms
  let (success, failure) ← match actual.ret, expected.ret with
    | .data "Result" [a,e], .data "Result" [a',e'] =>
      pure (CheckCompare.rawTyEq atoms a a', CheckCompare.rawTyEq atoms e e')
    | _, _ => throw (IO.userError "expected Result with two arguments")
  let fields := [
    ("tparams", decide (actual.tparams = expected.tparams)),
    ("neffs", decide (actual.neffs = expected.neffs)),
    ("names", decide (actual.names = expected.names)),
    ("params", CheckArguments.tysEq atoms actual.params expected.params),
    ("ret", CheckCompare.rawTyEq atoms actual.ret expected.ret),
    ("eff", CheckCompare.rawEffEq atoms actual.eff expected.eff),
    ("kind", decide (actual.kind = expected.kind)),
    ("opEff", decide (actual.opEff = expected.opEff)),
    ("rkinds", decide (actual.rkinds = expected.rkinds)),
    ("shape", decide (actual.shape = expected.shape))]
  unless fields.all (·.2) && success && failure do
    throw (IO.userError "sendIn signature mismatch")
  unless names.dataNames.any (fun entry => entry.2 == "Http.Response") &&
      names.constructorNames.any (fun entry => entry.2 == "Http.Response") do
    throw (IO.userError "Response data or constructor was not canonicalized")
  IO.println (Json.mkObj [("canonicalEntry", toJson entry), ("dataNames",toJson names.dataNames), ("fields", toJson fields),
    ("successTypeMatches", toJson success), ("errorTypeMatches", toJson failure)]).pretty

#eval main
