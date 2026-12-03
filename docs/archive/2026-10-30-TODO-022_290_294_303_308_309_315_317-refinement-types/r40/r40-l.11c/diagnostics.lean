import Benitoite

/-! 利用者の篩型の例の公開入口と、同じ入口の本体の診断を再実行する台本。
formal/を作業ディレクトリにし、正の入力は例のモジュールのJSONの字面から読む。
ソースの字面をテストの期待値として検査する台本ではない。
-/
namespace Benitoite.Exchange.UserRefinedDiagnostics
open Lean CheckInput
open Benitoite.Release.Refinement.Surface
set_option maxHeartbeats 4000000

private def prepared (text : String) : Except String CheckInput.Prepared := do
  let j ← Json.parse text
  CheckInput.prepare (← j.getObjValAs? Input "input")
    (← j.getObjValAs? BuiltinInput "builtins") (← j.getObjValAs? StdlibInput "stdlib")
    (← j.getObjValAs? (List OperatorEntry) "operators")

-- 診断用に不成功の問い合わせだけを表示する。実入口の義務は全て再検査する。
private def bodyContext (Γ : Benitoite.Release.Refinement.Ctx) :
    Benitoite.Release.Refinement.Tel →
      Benitoite.Release.Refinement.Ctx × Benitoite.Release.Refinement.Ty × Benitoite.Release.Refinement.Eff
  | .done a e => (Γ,a,e)
  | .param _ a t => bodyContext (Γ.extend a) t

private def diagnosis (text : String) : Json :=
  match prepared text with
  | .error e => Json.mkObj [("prepareError",toJson e)]
  | .ok p =>
    let ready := CheckPreparation.prepare p.input p.materials.program
    match ready.program.defs "fn:0" with
    | none => toJson "missing function"
    | some d =>
      let q0 := ready.input
      let q := CheckDeclarations.definitionInput {q0 with
        D := q0.D.withView (ready.program.functionViews "fn:0")
        proofSteps := q0.functionSteps "fn:0"} d
      let (Γ,a,e) := bodyContext [] d.toFunDecl.tel
      let entry := match CheckAccept.checkProgramAccepted p.input p.accept p.materials.program with
        | .ok _ => "accepted" | .error err => reprStr err
      match CheckInfer.inferBlockExpected q {logic := q.logicCertificates}
          [] [] d.tparams Γ [] (some a) .tail [0,0,1] d.body a e with
      | .error err => Json.mkObj [("entry",toJson entry),("inferFailure",toJson (reprStr err))]
      | .ok s =>
        let queries := CheckDiagnostics.guideQueries s.guide
        let failed := queries.filter (fun c => !(CheckDiagnostics.certificateDecision q.proofSteps c).isProved)
        Json.mkObj [("entry",toJson entry),("queries",toJson queries.length),
          ("failed",toJson (failed.map fun c => match c.query with
            | none => toJson "missing query"
            | some query => Json.mkObj [("path",toJson query.path),
                ("premises",toJson query.premises),("goal",toJson query.goal),
                ("decision",toJson (reprStr (c.result q.proofSteps query.premises query.goal)))]))]

private def clampProofRequests (text : String) : Except String Json := do
  let p ← prepared text
  let ready := CheckPreparation.prepare p.input p.materials.program
  let some d := ready.program.defs "fn:0" | throw "missing function"
  let q := ready.input
  let (Γ,a,_) := bodyContext [] d.toFunDecl.tel
  let .seq (.ifOnly c1 (.seq (.ifOnly c2 _) _)) _ := d.body | throw "unexpected shape"
  let (t1,_) ← (Check.checkExpr q [] Γ [] (some a) .other [] c1).mapError (fun _ => "outer comparison failed")
  let (t2,_) ← (Check.checkExpr q [] Γ [] (some a) .other [] c2).mapError (fun _ => "inner comparison failed")
  let [p1] := t1.refinementPredicates | throw "unexpected outer predicate"
  let [p2] := t2.refinementPredicates | throw "unexpected inner predicate"
  let f1 := p1.open (.boolean true)
  let f2 := p2.open (.boolean true)
  let .refined _ result := a | throw "missing result refinement"
  let requests := [
    ([0,0,1,0],1,(Γ.extend t1).facts ++ [Benitoite.Release.Refinement.boolCond (.var 0) true],f1.shiftV 1 0),
    ([0,0,1,0,1,0],2,(Γ.extend t2).facts ++ [Benitoite.Release.Refinement.boolCond (.var 0) true] ++ [f1.lift],f2.shiftV 1 0),
    ([0,0,1,0,1,0,1,0,0],0,Γ.facts++[f1,f2],result.open (.var 0)),
    ([0,0,1,0,1,1,0,0],0,Γ.facts++[f1],result.open (.var 1)),
    ([0,0,1,1,0,0],0,Γ.facts,result.open (.var 2))]
  let rows := requests.map fun (path,index,premises,goal) =>
    let automatic := CheckInfer.logicProof {} premises path index goal
    let supplied := CheckInfer.logicProof {logic := q.logicCertificates} premises path index goal
    Json.mkObj [("path",toJson path),("index",toJson index),("premises",toJson premises),
      ("goal",toJson goal),
      ("automatic",toJson (reprStr (automatic.result q.proofSteps premises goal))),
      ("supplied",toJson (reprStr (supplied.result q.proofSteps premises goal)))]
  pure (toJson rows)


private def literalText (source name : String) : Except String String := do
  let marker := "private def " ++ name ++ " : String := r#\"\n"
  let some rest := (source.splitOn marker)[1]? | throw ("missing fixture: " ++ name)
  let some text := (rest.splitOn "\n\"#").head? | throw ("missing fixture end: " ++ name)
  pure text

private def fixture (source name : String) : Except String String :=
  if name == "clampBadCertificateJson" then
    (literalText source "clampRefinedJson").map
      (fun text => text.replace r#""terms":[["# r#""terms":[[99,1],["#)
  else if name == "clampBadReturnJson" then
    (literalText source "clampRefinedJson").map
      (fun text => text.replace r#""inner":{"local":{"index":1}}"# r#""inner":{"local":{"index":0}}"#)
  else literalText source name

#eval do
  let source ← IO.FS.readFile "Benitoite/Exchange/UserRefinedEntryExamples.lean"
  let names := ["clampExpressionJson","clampRefinedJson","clampStatementsNoCertificatesJson",
    "clampBadCertificateJson","clampBadReturnJson","clampOrdinaryJson","appendNonvalueJson","tailAppendJson"]
  let cases := names.map fun name =>
    (name, match fixture source name with | .ok text => diagnosis text | .error e => toJson e)
  let requests := match fixture source "clampRefinedJson" >>= clampProofRequests with
    | .ok rows => rows | .error e => toJson e
  IO.println (Json.mkObj [("cases",Json.mkObj cases),("proofRequests",requests)]).pretty

end Benitoite.Exchange.UserRefinedDiagnostics
