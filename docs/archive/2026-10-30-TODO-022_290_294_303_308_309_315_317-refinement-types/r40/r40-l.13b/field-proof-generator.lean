import Benitoite.Release.Refinement.Surface.CheckAccept
import Benitoite.Release.Refinement.Surface.CheckMaterialsSound

/-! # 元の文脈の問い合わせに対する固定の証明書の生成

FieldCheckerExamples の decimal・float・string の証明書を再現する。
既定 build には import せず、生成の成功時にも独立の Certificate.check を要求する。
この台本の探索の予算は試験本体へ追加しない。
-/
namespace Benitoite.Release.Refinement.Surface.FieldCheckerExamples
open CheckTables CheckSubtyping
noncomputable section

private def builtins : Builtins :=
  { sig := fun _ => none, delta := fun _ _ _ _ _ => none,
    ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
    isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
    refGet := "get", refSet := "set" }

private def field (s : «Sort») (t : Term) : Term := .field ⟨"Box", "Box", 0, s⟩ t
private def box (a : Ty) : ConDecl := ⟨"Box", 0, [a]⟩

private def definition (a : Ty) (p q : Pred) : Def where
  tparams := []
  neffs := 0
  names := ["record"]
  params := [.refined (.data "Box" []) p]
  ret := .refined a q
  eff := .empty
  body := .last (.call (.funName "Box.value" [] []) [some "value"] [0] (.cons (.local 0) .nil))

private def materials (a : Ty) (p q : Pred) : Materials where
  defs := [("project", definition a p q)]
  cons := [("Box", box a)]
  conFields := [("Box", ["value"])]
  accessors := [("Box.value", ("Box", 0))]

private def baseInput (proof : ExchangeCertificate) : Check.Input where
  D := { funs := fun _ => none, cons := fun _ => none }
  builtinSource := .custom builtins
  opPrim := fun _ _ => none
  formation := { atoms := [], ctors := fun _ => [] }
  proofSteps := 100
  logicCertificates := fun _ _ => some proof

private def acceptInput : CheckAccept.AcceptInput :=
  { ok := "Ok", rules := fun _ => none, limits := ⟨⟨100,100⟩,⟨100,100⟩⟩, methodKey := fun i m => i ++ "." ++ m }

private inductive Payload where
  | decimal | float64 | float32 | string | map | set | bytes

private def payloadType : Payload → Ty
  | .decimal => .base .decimal | .float64 => .base .float | .float32 => .base .float32
  | .string => .base .string | .map => .map (.base .unit) (.base .unit)
  | .set => .set (.base .unit) | .bytes => .bytes

private def payloadSort : Payload → «Sort»
  | .decimal => .decimal | .float64 => .float64 | .float32 => .float32
  | .string => .string | .map => .map | .set => .set | .bytes => .bytes

private def payloadAtom : Payload → Term → Pred
  | .decimal, t => .compare .decimal .ge t (.decimal 0 0)
  | .float64, t => .compare .float64 .ge t (.float64 0)
  | .float32, t => .compare .float32 .ge t (.float32 0)
  | .string, t => .charactersIn t 'a' 'z'
  | .map, t => .eq (.measure .mapSize t) (.integer 0)
  | .set, t => .eq (.measure .setSize t) (.integer 0)
  | .bytes, t => .eq (.measure .bytesLength t) (.integer 0)

private def payloadArguments : Payload → List Term
  | .decimal => [.decimal 0 0] | .float64 => [.float64 0] | .float32 => [.float32 0]
  | .string => [.character 'a', .character 'z'] | _ => []

private def payloadMaterials (x : Payload) : Materials :=
  materials (payloadType x) (payloadAtom x (field (payloadSort x) (.var 0))) (payloadAtom x (.var 0))

private def payloadLeaf (x : Payload) : PreparedLeaf :=
  let a := Term.var 0
  let b := field (payloadSort x) (.var 1)
  let clause := BuiltinSchema.implies (.and (fieldRelation (payloadSort x) [] none a b) (payloadAtom x b)) (payloadAtom x a)
  match x with
  | .map | .set | .bytes => ⟨.truth, .closed, [], []⟩
  | _ => ⟨clause, .fieldAtom (payloadSort x) [], a :: b :: payloadArguments x, []⟩

private def conflict (keys : KeyTable) (facts : List NNF) : Option Refutation :=
  facts.zipIdx.findSome? fun (_, i) => facts.zipIdx.findSome? fun (_, j) =>
    if CertificateKernel.closeAtom facts i j then some (.closeAtom i j)
    else if CertificateKernel.closeLinear facts i then some (.closeLinear i)
    else do
      let sum ← linearCombination keys.length facts [(i, 1), (j, 1)]
      if sum.coefficients == List.replicate keys.length 0 && decide (sum.bound < 0) then
        some (.derive (.combine [(i, 1), (j, 1)] sum) (.closeLinear facts.length))
      else none

private def weight : NNF → Nat
  | .and p q | .or p q => 1 + weight p + weight q
  | _ => 1

private def search (keys : KeyTable) : Nat → List NNF → List NNF → Option Refutation
  | 0, _, _ => none
  | fuel + 1, todo, facts =>
    match conflict keys facts with
    | some proof => some proof
    | none => match todo with
      | [] => none
      | .falsity :: _ => some (.consume (.closeAtom 0 0))
      | .truth :: rest => (search keys fuel rest facts).map Refutation.consume
      | .and p q :: rest => (search keys fuel (p :: q :: rest) facts).map Refutation.consume
      | .or p q :: rest => do
          return .cases (← search keys fuel (p :: rest) facts) (← search keys fuel (q :: rest) facts)
      | atom :: rest => (search keys fuel rest (facts ++ [atom])).map Refutation.consume

private def relevant (facts : List NNF) : NNF → Bool
  | .and a b | .or a b => relevant facts a || relevant facts b
  | .literal p negative => facts.any fun fact => match fact with
      | .literal q other => negative != other && predEq p q
      | _ => false
  | .linear _ | .falsity => true
  | .truth => false

private def searchBody (keys : KeyTable) : Nat → List NNF → List NNF → Option Refutation
  | 0, _, _ => none
  | fuel + 1, todo, facts =>
    match conflict keys facts with
    | some proof => some proof
    | none => match todo with
      | [] => none
      | first :: rest =>
        if !(relevant facts first) then (searchBody keys fuel rest facts).map Refutation.discardTodo
        else match first with
        | .falsity => some (.consume (.closeAtom 0 0))
        | .truth => (searchBody keys fuel rest facts).map Refutation.consume
        | .and p q => (searchBody keys fuel (p :: q :: rest) facts).map Refutation.consume
        | .or p q => do
            return .cases (← searchBody keys fuel (p :: rest) facts) (← searchBody keys fuel (q :: rest) facts)
        | atom => (searchBody keys fuel rest (facts ++ [atom])).map Refutation.consume

private def searchExtra (keys : KeyTable) (body : NNF) : Nat → List NNF → List NNF → Option Refutation
  | 0, _, _ => none
  | fuel + 1, todo, facts =>
    match conflict keys facts with
    | some proof => some proof
    | none => match todo with
      | [] => searchBody keys (weight body + 1) [body] facts
      | .falsity :: _ => some (.consume (.closeAtom 0 0))
      | .truth :: rest => (searchExtra keys body fuel rest facts).map Refutation.consume
      | .and p q :: rest => (searchExtra keys body fuel (p :: q :: rest) facts).map Refutation.consume
      | .or p q :: rest => do
          return .cases (← searchExtra keys body fuel (p :: rest) facts) (← searchExtra keys body fuel (q :: rest) facts)
      | atom :: rest => (searchExtra keys body fuel rest (facts ++ [atom])).map Refutation.consume

private def payloadQueries (x : Payload) : List LogicQuery :=
  let q := (payloadMaterials x).input (baseInput ⟨.leaf ⟨.truth, .closed, [], []⟩, []⟩)
  let ret := Ty.refined (payloadType x) (payloadAtom x (.var 0))
  let Γ := Ctx.extend [] (.refined (.data "Box" []) (payloadAtom x (field (payloadSort x) (.var 0))))
  let body := (definition (payloadType x) (payloadAtom x (field (payloadSort x) (.var 0))) (payloadAtom x (.var 0))).body
  match CheckInfer.inferBlockExpected q {logic := q.logicCertificates} [] [] [] Γ [] (some ret) .tail [0,0,1] body ret Eff.empty with
  | .error _ => []
  | .ok s => (CheckDiagnostics.guideQueries s.guide).filterMap LogicCertificate.query

private def generated (x : Payload) : Option Refutation := do
  let query ← (payloadQueries x).head?
  let leaf := payloadLeaf x
  let premise := Pred.ofConjuncts (query.premises.flatMap Pred.conjuncts)
  let keys := premise.linearKeys ++ query.goal.linearKeys ++ leaf.predicate.linearKeys
  let body ← normalize keys (.and premise (.not query.goal)) false
  let extra ← normalize keys leaf.predicate false
  let tail ← searchExtra keys body (weight extra + 1) [extra] []
  let proof := Refutation.builtin leaf tail
  if (Certificate.refute proof).check query.premises query.goal then some proof else none

elab "#emit " label:str " leaf=" leaf:term " query=" e:term : command => do
  Lean.Elab.Command.liftTermElabM do
    let alias ← Lean.Elab.Term.elabTerm leaf none
    let e ← Lean.Elab.Term.elabTerm e none
    Lean.Elab.Term.synthesizeSyntheticMVarsNoPostponing
    let alias ← Lean.instantiateMVars alias
    let e ← Lean.instantiateMVars e
    let value ← match ← Lean.Meta.Tactic.Cbv.cbvEntry e with
      | .rfl .. => pure e
      | .step value .. => pure value
    let result := value.replace fun term =>
      if term.isAppOfArity ``Refutation.builtin 2 then
        some (Lean.mkApp2 (Lean.mkConst ``Refutation.builtin) alias term.getAppArgs[1]!)
      else none
    Lean.logInfo m!"BEGIN {label.getString}\n{result}\nEND {label.getString}"
set_option cbv.maxSteps 8000000
set_option maxHeartbeats 200000
#emit "decimal" leaf=(payloadLeaf .decimal) query=(generated .decimal)
#emit "float" leaf=(payloadLeaf .float64) query=(generated .float64)
#emit "string" leaf=(payloadLeaf .string) query=(generated .string)
end
end Benitoite.Release.Refinement.Surface.FieldCheckerExamples
