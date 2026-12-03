import Benitoite.Exchange.RefinedJson
import Benitoite.Release.Refinement.AtDeltaCore

/-! 比較器の PublicNames.checkPathInAt への写像が使う対応と、閉じた A/B の実応答。
Result の opaque/scoped の違いだけを扱い、payload と診断の九欄は全て照合する。 -/
open Lean Benitoite.Release.Refinement Benitoite.Scope.Domain

-- 比較器が作る専用核は、この公開の定義そのものである。意味の対応は既存の定理を適用する。
example {P B Ψ σ bases pattern input r k μ}
    (hk : B.valKind "Scope.PathIn" = some .path)
    (hc : B.valContent "Scope.PathIn" = none)
    (hb : HasTypeVQ P B Ψ Benitoite.Release.Qempty [] [] [] bases .pathBases)
    (hp : HasTypeVQ P B Ψ Benitoite.Release.Qempty [] [] [] pattern (.base .string))
    (hi : HasTypeVQ P B Ψ Benitoite.Release.Qempty [] [] [] input (.base .string))
    (had : bases.Adequate σ) :
    ∃ c payload,
      AtDelta.delta "Scope.checkPathInAt" [] [] [r] [bases,pattern,input] =
        some (.val (.con c (ScopeDelta.checkTys r) [payload])) ∧
      Step P B σ (.run (.pure (.checkAt .path "Scope.PathIn" ScopeDelta.resultShape
        (some bases) pattern input (.fixed r))) k μ) none
        (.run (.pure (.ret (.con c [.scoped "Scope.PathIn" .path (.fixed r),atErrorType] [payload]))) k μ) :=
  AtDelta.core_agrees hk hc hb hp hi had

private def token : PathEnv := ⟨["scripts"],["work"],["home"],none,none,none⟩
private def a : RangeExpr := .absolute (.path (.tree ["a"]))
private def b : RangeExpr := .absolute (.path (.tree ["b"]))

-- Step.E_AtPrepareError / E_AtOk / E_AtError の三枝。prepareClosed_eq が AtPrepare と等しい。
-- δ そのものを呼ばず、専用核の三入力を読み、同じ準備と checkAt の規則を評価する。
private def evalCore : Comp → Except String Outcome
  | .checkAt .path "Scope.PathIn" shape (some (.pathBases ρ))
      (.const (.string p)) (.const (.string t)) (.fixed r) => do
    if shape.owner != "Result" || shape.ok != "Result.Ok" || shape.error != "Result.Error" then
      throw "wrong Result constructors"
    match shape.errorType with
    | .data "Scope.ScopeError" [] => pure ()
    | _ => throw "wrong Result error type"
    let result (ok : Bool) (payload : Val) := Outcome.val (.con
      (if ok then "Result.Ok" else "Result.Error")
      [.scoped "Scope.PathIn" .path (.fixed r),atErrorType] [payload])
    match AtDelta.prepareClosed ρ p t r with
    | .error detail => pure (result false (.atError detail))
    | .ok (snapshot,pat,target,bound) => match checkAt snapshot .path pat target bound with
      | .ok target' => pure (result true (.checkedAt bound snapshot target' none))
      | .error detail => pure (result false (.atError (AtError.fromCheck
          (.const (.string p)) (.const (.string t)) snapshot pat target detail)))
  | _ => .error "not the public closed path At"

private structure ErrorView where
  failure : AtFailure
  originalPattern : String
  originalTarget : String
  parsedPattern : Option RangeExpr
  parsedTarget : Option TargetInput
  resolvedPatterns : Option (List Range)
  resolvedTarget : Option Target
  patternBase : Option PathBase
  targetBase : Option PathBase
  deriving DecidableEq

private inductive View where
  | ok (index : RangeExpr) (snapshot : Option PathEnv) (target : Target)
  | error (detail : ErrorView)
  deriving DecidableEq

private def view (isScoped : Bool) (r : RangeExpr) : Outcome → Except String View
  | .val (.con ctor [annotation,.data "Scope.ScopeError" []] [payload]) => do
    let valid := match annotation with
      | .opaque "Scope.PathIn" (.fixed s) => !isScoped && s == r
      | .scoped "Scope.PathIn" .path (.fixed s) => isScoped && s == r
      | _ => false
    if !valid then throw "wrong Result annotation"
    match ctor, payload with
    | "Result.Ok", .checkedAt s snapshot target none =>
      if s != r then throw "wrong retained index"
      return .ok s snapshot target
    | "Result.Error", .atError d =>
      match d.originalPattern, d.originalTarget with
      | .const (.string p), .const (.string t) =>
        return .error ⟨d.failure,p,t,d.parsedPattern,d.parsedTarget,
          d.resolvedPatterns,d.resolvedTarget,d.patternBase,d.targetBase⟩
      | _, _ => throw "wrong raw diagnostic inputs"
    | _, _ => throw "wrong constructor or payload"
  | _ => .error "wrong Result shape"

private def compare (r : RangeExpr) : Except String View := do
  let bases := Val.pathBases token
  let pattern := Val.const (.string "/**")
  let target := Val.const (.string "/a/x")
  let some delta := AtDelta.delta "Scope.checkPathInAt" [] [] [r] [bases,pattern,target]
    | throw "delta is undefined"
  let core ← evalCore (PublicNames.checkPathInAt bases pattern target (.fixed r))
  let left ← view false r delta
  let right ← view true r core
  if decide (left = right) then return left
  else throw "delta and dedicated core disagree"

-- AtDelta.core_agrees / checkAt: 同じ動的 pattern と対象で Ok / StaticIndex が分かれる。
#guard match compare a with
  | .ok (.ok r (some σ) (.path ["a","x"])) => r == a && σ == token
  | _ => false
#guard match compare b with
  | .ok (.error d) => d.failure == .staticIndex && d.originalPattern == "/**" &&
      d.originalTarget == "/a/x" && d.parsedPattern == some (.absolute (.path (.tree []))) &&
      d.parsedTarget == some (.absolute (.path ["a","x"])) &&
      d.resolvedPatterns == some [.path (.tree [])] && d.resolvedTarget == some (.path ["a","x"]) &&
      d.patternBase == none && d.targetBase == none
  | _ => false

#eval IO.println "AtDelta.core_agrees: A=Ok (index/snapshot/target), B=StaticIndex (all nine fields); delta/core agree"
