import Benitoite

/-! 局所を挟む List.map の結果を return する例の、実入口の段ごとの評価と、失敗した問い合わせの表示（R40-L.11e の台本を写した）。
失敗した問い合わせごとに、係数1の線形結合で閉じる反証を探し、証明書の検査器で再検査して、
交換の logicCertificates の行（LogicCertificateEntry）の JSON を表示する。
formal/を作業ディレクトリにし、入力は例のモジュールのJSONの字面から読む。
ソースの字面をテストの期待値として検査する台本ではない（期待はUserRefinedEntryExamplesの#guard）。
-/
namespace Benitoite.Exchange.MapReturnLocalDiagnostics
open Lean CheckInput
open Benitoite.Release.Refinement.Surface
set_option maxHeartbeats 4000000

/-- 大きさk以下の部分列（順序を保つ）。 -/
private def smallSubsets : Nat → List Nat → List (List Nat)
  | _, [] => [[]]
  | 0, _ => [[]]
  | k + 1, x :: xs => (smallSubsets k xs).map (x :: ·) ++ smallSubsets (k + 1) xs

open Benitoite.Release.Refinement in
/-- 係数1の線形の事実の部分集合（大きさ4まで）で、零係数と負の上限になる結合を探す。 -/
private def linearClose (n : Nat) (facts : List NNF) : Option Refutation :=
  let idx := (facts.zipIdx.filter fun (f,_) => (NNF.linear? f).isSome).map Prod.snd
  let subsets : List (List Nat) := ((smallSubsets 4 idx).filter fun s => 2 ≤ s.length)
  subsets.findSome? fun s =>
    let terms := s.map fun i => (i, (1 : Int))
    match linearCombination n facts terms with
    | some l => if l.coefficients == List.replicate n 0 && decide (l.bound < 0) then
        some (.derive (.combine terms l) (.closeLinear facts.length)) else none
    | none => none

open Benitoite.Release.Refinement in
private def atomClose (facts : List NNF) : Option Refutation :=
  facts.zipIdx.findSome? fun (_, i) => facts.zipIdx.findSome? fun (_, j) =>
    if CertificateKernel.closeAtom facts i j then some (.closeAtom i j)
    else if CertificateKernel.closeLinear facts i then some (.closeLinear i) else none

open Benitoite.Release.Refinement in
/-- 選言は先に捨てて試し、閉じなければ場合分けする。葉では原子の矛盾か線形結合で閉じる。 -/
private def refuteSearch (n : Nat) : Nat → List NNF → List NNF → Option Refutation
  | 0, _, _ => none
  | fuel + 1, todo, facts =>
    match atomClose facts with
    | some r => some r
    | none => match todo with
      | [] => linearClose n facts
      | .falsity :: _ => some (.consume (.closeAtom 0 0))
      | .truth :: rest => (refuteSearch n fuel rest facts).map .consume
      | .and a b :: rest => (refuteSearch n fuel (a :: b :: rest) facts).map .consume
      | .or a b :: rest => match refuteSearch n fuel rest facts with
        | some r => some (.discardTodo r)
        | none => do
          return .cases (← refuteSearch n fuel (a :: rest) facts) (← refuteSearch n fuel (b :: rest) facts)
      | atom :: rest => (refuteSearch n fuel rest (facts ++ [atom])).map .consume

open Benitoite.Release.Refinement in
private def generated (limit : Nat) (query : CheckSubtyping.LogicQuery) : Json :=
  let premise := Pred.ofConjuncts (query.premises.flatMap Pred.conjuncts)
  let keys := premise.linearKeys ++ query.goal.linearKeys
  match normalize keys (.and premise (.not query.goal)) false with
  | none => toJson "normalize failed"
  | some nnf => match refuteSearch keys.length 64 [nnf] [] with
    | none => toJson "no refutation found"
    | some r =>
      let c : CheckSubtyping.LogicCertificate := {certificate := .refute r, actions := []}
      Json.mkObj [("decision",toJson (reprStr (c.result limit query.premises query.goal))),
        ("entry",toJson ({path := query.path, index := 0, certificate := .refute r, actions := []} :
          Benitoite.Exchange.LogicCertificateEntry))]

private def bodyContext (Γ : Benitoite.Release.Refinement.Ctx) :
    Benitoite.Release.Refinement.Tel →
      Benitoite.Release.Refinement.Ctx × Benitoite.Release.Refinement.Ty × Benitoite.Release.Refinement.Eff
  | .done a e => (Γ,a,e)
  | .param _ a t => bodyContext (Γ.extend a) t

/-- 復号・準備・表検査・実入口の段を順に評価し、型付けの段では失敗した問い合わせを表示する。 -/
private def diagnosis (text : String) : Json := Id.run do
  let decoded : Except String (Input × BuiltinInput × StdlibInput × List OperatorEntry) := do
    let j ← Json.parse text
    pure (← j.getObjValAs? Input "input", ← j.getObjValAs? BuiltinInput "builtins",
      ← j.getObjValAs? StdlibInput "stdlib", ← j.getObjValAs? (List OperatorEntry) "operators")
  match decoded with
  | .error e => return Json.mkObj [("stage","decode"),("error",toJson e)]
  | .ok (i,b,s,ops) =>
  match prepare i b s ops with
  | .error e => return Json.mkObj [("stage","prepare"),("error",toJson e)]
  | .ok p =>
  let tables := Json.mkObj [("outside",toJson (p.outside.map Prod.fst)),
    ("constructors",toJson p.constructors),("records",toJson p.records),
    ("implNames",toJson p.implNames),("unknownBuiltins",toJson p.unknownBuiltins)]
  let entry := match CheckAccept.checkProgramAccepted p.input p.accept p.materials.program with
    | .ok _ => "accepted" | .error err => reprStr err
  let ready := CheckPreparation.prepare p.input p.materials.program
  match ready.program.defs "fn:0" with
  | none => return Json.mkObj [("tables",tables),("entry",toJson entry),("body","missing function")]
  | some d =>
  let q0 := ready.input
  let q := CheckDeclarations.definitionInput {q0 with
    D := q0.D.withView (ready.program.functionViews "fn:0")
    proofSteps := q0.functionSteps "fn:0"} d
  let (Γ,a,e) := bodyContext [] d.toFunDecl.tel
  match CheckInfer.inferBlockExpected q {logic := q.logicCertificates}
      (CheckAdmissible.telQ d.neffs d.toFunDecl.tel) [] d.tparams Γ [] (some a) .tail [0,0,1] d.body a e with
  | .error err => return Json.mkObj [("tables",tables),("entry",toJson entry),
      ("inferFailure",toJson (reprStr err))]
  | .ok st =>
    let queries := CheckDiagnostics.guideQueries st.guide
    let showQuery (c : CheckSubtyping.LogicCertificate) : Json := match c.query with
      | none => toJson "missing query"
      | some query => Json.mkObj [("path",toJson query.path),
          ("premises",toJson query.premises),("goal",toJson query.goal),
          ("decision",toJson (reprStr (c.result q.proofSteps query.premises query.goal))),
          ("generated",generated q.proofSteps query)]
    let failed := queries.filter (fun c => !(CheckDiagnostics.certificateDecision q.proofSteps c).isProved)
    return Json.mkObj [("tables",tables),("entry",toJson entry),("queries",toJson queries.length),
      ("all",toJson (queries.map showQuery)),("failed",toJson (failed.map showQuery))]

private def literalText (source name : String) : Except String String := do
  let marker := "private def " ++ name ++ " : String := r#\"\n"
  let some rest := (source.splitOn marker)[1]? | throw ("missing fixture: " ++ name)
  let some text := (rest.splitOn "\n\"#").head? | throw ("missing fixture end: " ++ name)
  pure text

#eval do
  let source ← IO.FS.readFile "Benitoite/Exchange/UserRefinedEntryExamples.lean"
  let base : Except String String := literalText source "mapReturnLocalJson"
  let retOld := "\"ret\":{\"refined\":{\"base\":{\"list\":{\"elem\":{\"base\":{\"name\":\"Integer\"}}}},\"predicate\":{\"eq\":{\"left\":{\"measure\":{\"operation\":\"listLength\",\"argument\":{\"var\":{\"index\":0}}}},\"right\":{\"measure\":{\"operation\":\"listLength\",\"argument\":{\"var\":{\"index\":2}}}}}}}}"
  let retNew := "\"ret\":{\"refined\":{\"base\":{\"list\":{\"elem\":{\"base\":{\"name\":\"Integer\"}}}},\"predicate\":{\"eq\":{\"left\":{\"measure\":{\"operation\":\"listLength\",\"argument\":{\"var\":{\"index\":0}}}},\"right\":{\"add\":{\"left\":{\"measure\":{\"operation\":\"listLength\",\"argument\":{\"var\":{\"index\":2}}}},\"right\":{\"integer\":{\"value\":1}}}}}}}}"
  -- 例のモジュールの mapReturnLocalBeyondJson と同じ置き換え。
  let cases := [("mapReturnLocalJson", base), ("mapReturnLocalBeyondJson", base.map (fun (t : String) => t.replace retOld retNew))].map
    fun ((name : String), (text : Except String String)) => (name, match text with | .ok text => diagnosis text | .error e => toJson e)
  IO.println (Json.mkObj cases).pretty

end Benitoite.Exchange.MapReturnLocalDiagnostics
