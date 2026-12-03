import Benitoite.Exchange.CheckInput

/-! 行18の既存の交換入力を、混在呼び出しの変更後にも同じ実入口で確認する。 -/
namespace Benitoite.Exchange.MixedCallLine18
open Lean CheckInput
open Benitoite.Release.Refinement.Surface
set_option maxHeartbeats 4000000

private def lengthMapJson : String := r#"
{"input":{"dataTypes":[],"group":"refinement_domains","name":"lengthMapNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"base":{"name":"Integer"}},"expr":{"call":{"callee":{"primName":{"name":"List.length","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs"],"positions":[0],"args":[{"call":{"callee":{"funName":{"name":"fn:103","tys":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"effs":[[]],"ranges":[]}},"labels":["xs","f"],"positions":[0,1],"args":[{"local":{"index":1}},{"local":{"index":0}}]}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"lengthMapNonvalue","prims":[{"name":"List.length","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"tvar":{"index":0}}}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"lengthMapNonvalue","functions":[{"name":"fn:103","header":{"tparams":[[false,false],[false,false]],"tparamKinds":["value","value"],"neffs":1,"effParams":[{"noFail":false}],"names":["xs","f"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"fn":{"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":1}},"eff":[{"rho":{"index":0}}]}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":1}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[{"rho":{"index":0}}],"rangeParams":[],"proofSteps":null},"dictParams":[]}],"impls":[]},"operators":[]}
"#

private def decoded (text : String) : Except String (Input × BuiltinInput × StdlibInput × List OperatorEntry) := do
  let j ← Json.parse text
  return (← j.getObjValAs? Input "input", ← j.getObjValAs? BuiltinInput "builtins",
    ← j.getObjValAs? StdlibInput "stdlib", ← j.getObjValAs? (List OperatorEntry) "operators")

private def prepared (text : String) : Except String Prepared := do
  let (i,b,s,ops) ← decoded text
  prepare i b s ops

private def ready (p : Prepared) : Bool :=
  p.outside.isEmpty && p.constructors && p.records && p.implNames && p.unknownBuiltins.isEmpty

private def accepted (text : String) : Bool :=
  match prepared text with
  | .error _ => false
  | .ok p => ready p && (CheckAccept.checkProgramAccepted p.input p.accept p.materials.program).isOk

private def rejected (text : String) : Bool :=
  match prepared text with
  | .error _ => false
  | .ok p => ready p && match CheckAccept.checkProgramAccepted p.input p.accept p.materials.program with
    | .error (.typing e) => e.kind == .rejected
    | _ => false

#guard rejected lengthMapJson

-- inferExpr / closeCallResult: 書き出したletのIntegerは実際の優先の候補の型と一致する。
#guard match prepared lengthMapJson with
  | .error _ => false
  | .ok p => ready p && match p.materials.program.defs "fn:0" with
    | none => false
    | some d => match d.body with
      | .bind _ ty e _ =>
        let Γ := d.params.reverse.map some
        match Check.checkExpr p.input [] Γ [] none .other [] e with
        | .error _ => false
        | .ok (a,_) => CheckCompare.rawTyEq [] a (.base .integer) && CheckCompare.rawTyEq [] ty a
      | _ => false


#eval "行18: 準備と表検査に成功し、実入口は typing.rejected、let の推論型は Integer"

end Benitoite.Exchange.MixedCallLine18
