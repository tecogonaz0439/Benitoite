import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.Surface.LetBindingCompletion

/-! 固定した基準試料の普通名の値の束縛を補完して、実受理入口を再実行する。
由来を持たない旧交換入力を本番で強化する機能ではない。試験でだけ全ての対象をinferredとする。
-/
set_option linter.unusedVariables false
namespace A2LReplay
open Lean (Json toJson fromJson?)
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.LetBindingSource
open Benitoite.Exchange (Input OperatorEntry readCorpus readBuiltins exchangeJson BuiltinInput)
open Benitoite.Exchange.CheckInput
abbrev Site := List Nat × Ty × Expr
mutual
  def sitesExpr (path : List Nat) : Expr → List Site
    | .constE a e => []
    | .paren e => sitesExpr (path ++ [0]) e
    | .block b => sitesBlock (path ++ [0]) b
    | .builderOp op i es k => sitesExprs (path ++ [0]) es
    | .conCall c ts es => sitesExprs (path ++ [0]) es
    | .record c ts positions es => sitesExprs (path ++ [0]) es
    | .recordUpdate c ts n positions e es => sitesExpr (path ++ [0]) e ++ sitesExprs (path ++ [1]) es
    | .call f labels positions es => sitesExpr (path ++ [0]) f ++ sitesExprs (path ++ [1]) es
    | .pipe e f => sitesExpr (path ++ [0]) e ++ sitesExpr (path ++ [1]) f
    | .partialCall f names args ret eff => sitesExpr (path ++ [0]) f ++ sitesHoleArgs (path ++ [1]) args
    | .partialCon c ts args => sitesHoleArgs (path ++ [0]) args
    | .binary op t e f => sitesExpr (path ++ [0]) e ++ sitesExpr (path ++ [1]) f
    | .neg t e => sitesExpr (path ++ [0]) e
    | .not e => sitesExpr (path ++ [0]) e
    | .and e f => sitesExpr (path ++ [0]) e ++ sitesExpr (path ++ [1]) f
    | .or e f => sitesExpr (path ++ [0]) e ++ sitesExpr (path ++ [1]) f
    | .list t es => sitesExprs (path ++ [0]) es
    | .listSpread t f before e after => sitesExpr (path ++ [0]) f ++ sitesExprs (path ++ [1]) before ++ sitesExpr (path ++ [2]) e ++ sitesExprs (path ++ [3]) after
    | .interpolation parts es fs => sitesExprs (path ++ [0]) es ++ sitesExprs (path ++ [1]) fs
    | .lam ns ps r ef b => sitesBlock (path ++ [0]) b
    | .ite e b c => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) b ++ sitesBlock (path ++ [2]) c
    | .elseIf e b f => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) b ++ sitesExpr (path ++ [2]) f
    | .ifOnly e b => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) b
    | .matchE t e arms => sitesExpr (path ++ [0]) e ++ sitesArms (path ++ [1]) arms
    | .returnE t e => sitesExpr (path ++ [0]) e
    | .tryResult ts ok err e => sitesExpr (path ++ [0]) e
    | .tryOption ts someCon noneCon e => sitesExpr (path ++ [0]) e
    | .tryResultDie t ok err d m exit e message => sitesExpr (path ++ [0]) e ++ (match message with | none => [] | some m => sitesExpr (path ++ [1]) m)
    | .tryOptionDie t someCon noneCon exit e message => sitesExpr (path ++ [0]) e ++ (match message with | none => [] | some m => sitesExpr (path ++ [1]) m)
    | .withE o e b => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) b
    | .lazyE b => sitesBlock (path ++ [0]) b
    | .handleE b clauses => sitesBlock (path ++ [0]) b ++ sitesClauses (path ++ [1]) clauses
    | .handleFail t r b c => sitesBlock (path ++ [0]) b ++ sitesBlock (path ++ [1]) c
    | .resume k e => sitesExpr (path ++ [0]) e
    | e => []
  def sitesExprs (path : List Nat) : Exprs → List Site
    | .nil => []
    | .cons e es => sitesExpr (path ++ [0]) e ++ sitesExprs (path ++ [1]) es
  def sitesHoleArgs (path : List Nat) : HoleArgs → List Site
    | .nil => []
    | .expr l i e rest => sitesExpr (path ++ [0]) e ++ sitesHoleArgs (path ++ [1]) rest
    | .hole l i t rest => sitesHoleArgs (path ++ [0]) rest
  def sitesArms (path : List Nat) : Arms → List Site
    | .nil => []
    | .cons alts none body rest => sitesBlock (path ++ [0]) body ++ sitesArms (path ++ [1]) rest
    | .cons alts (some guard) body rest => sitesExpr (path ++ [0]) guard ++ sitesBlock (path ++ [1]) body ++ sitesArms (path ++ [2]) rest
  def sitesClauses (path : List Nat) : Clauses → List Site
    | .nil => []
    | .cons op n nt body rest nd nr => sitesBlock (path ++ [0]) body ++ sitesClauses (path ++ [1]) rest
  def sitesBlock (path : List Nat) : Block → List Site
    | .builderBind k rest => sitesBlock (path ++ [0]) rest
    | .empty => []
    | .last e => sitesExpr (path ++ [0]) e
    | .lastBind k a e => (if (e.valueOf?.bind Val.toTerm?).isSome then [(path,a,e)] else []) ++ sitesExpr (path ++ [0]) e
    | .lastDiscard e => sitesExpr (path ++ [0]) e
    | .bind k a e rest => (if (e.valueOf?.bind Val.toTerm?).isSome then [(path,a,e)] else []) ++ sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) rest
    | .discard e rest => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) rest
    | .seq e rest => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) rest
    | .lastPat k pat a e => sitesExpr (path ++ [0]) e
    | .bindPat k pat a e rest => sitesExpr (path ++ [0]) e ++ sitesBlock (path ++ [1]) rest
end

def info : LetSourceInfo := ⟨.inferred,.named⟩
def trialInfo (p : Benitoite.Release.Refinement.Surface.Program) : ProgramSource := {
  functions := fun f => ((p.defs f).map fun d => (sitesBlock [] d.body).map fun s => (s.1, info)).getD []
  methods := fun i m => (((p.impls i).bind fun d => d.methods m).map fun b =>
    (sitesBlock [] b).map fun s => (s.1,info)).getD [] }

def resultJson : Except CheckAccept.EntryError Unit → Json
  | .ok _ => Json.mkObj [("ok",toJson true)]
  | .error (.typing e) => Json.mkObj [("ok",toJson false),("path",toJson e.path),("reason",toJson e.reason)]
  | .error (.cover _ _) => Json.mkObj [("ok",toJson false),("reason",toJson "scope acceptance failed")]

def readJson (file : String) : IO Json := do IO.ofExcept (Json.parse (← IO.FS.readFile file))
def selectInput (j : Json) (group name : String) : Except String Json := do
  let xs ← (← j.getObjVal? "inputs").getArr?
  let some x := xs.find? fun x => (x.getObjValAs? String "group").toOption == some group &&
    (x.getObjValAs? String "name").toOption == some name | throw "missing input"
  pure x

def run : IO Unit := do
  let some output := ← IO.getEnv "BENITOITE_A2L_REPLAY_DIR" | throw (IO.userError "BENITOITE_A2L_REPLAY_DIR is required")
  let baseline ← readJson "../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/lean/baseline-acceptance.json"
  let rows ← IO.ofExcept ((← IO.ofExcept (baseline.getObjVal? "corpora")).getArr?)
  let mut results : Array Json := #[]
  let mut lost := 0
  let mut changed := 0
  for row in rows do
    if ← IO.ofExcept (row.getObjValAs? Bool "accepted") then
      let corpusName ← IO.ofExcept (row.getObjValAs? String "corpus")
      let group ← IO.ofExcept (row.getObjValAs? String "group")
      let name ← IO.ofExcept (row.getObjValAs? String "name")
      let corpusPath := System.FilePath.mk corpusName
      let folder := corpusPath.parent.getD "."
      let raw ← readJson ("../" ++ corpusName)
      let _ ← IO.ofExcept (readCorpus raw)
      let cj ← IO.ofExcept (exchangeJson "corpus" raw)
      let ij ← IO.ofExcept (selectInput cj group name)
      let input ← IO.ofExcept (fromJson? ij : Except String Input)
      let operators ← IO.ofExcept (cj.getObjValAs? (List OperatorEntry) "operators")
      let rawB ← readJson ("../" ++ (folder / "builtins.json").toString)
      let _ ← IO.ofExcept (readBuiltins rawB)
      let bj ← IO.ofExcept (exchangeJson "builtins" rawB)
      let sj ← IO.ofExcept (exchangeJson "stdlib" (← readJson ("../" ++ (folder / "stdlib.json").toString)))
      let b ← IO.ofExcept ((selectInput bj group name).bind (fromJson? · : Json → Except String BuiltinInput))
      let s ← IO.ofExcept ((selectInput sj group name).bind (fromJson? · : Json → Except String StdlibInput))
      let ready ← IO.ofExcept (prepare input b s operators)
      let p := ready.materials.program
      let completed := completeProgram (trialInfo p) p
      let allSites := ready.input.defs.flatMap (fun f => ((p.defs f).map fun d => sitesBlock [] d.body).getD []) ++
        ready.input.impls.flatMap (fun i => ready.input.methods.flatMap (fun m => (((p.impls i).bind fun d => d.methods m).map (sitesBlock [])).getD []))
      let altered := allSites.filter fun site => !CheckCompare.rawTyEq ready.input.formation.atoms site.2.1
        (completeLetType p.dataConstructors info site.2.1 site.2.2)
      let before := CheckAccept.checkProgramAccepted ready.input ready.accept p
      let after := CheckAccept.checkProgramAccepted ready.input ready.accept completed
      let success := before.isOk && after.isOk
      if !success then lost := lost + 1
      changed := changed + altered.length
      let result := Json.mkObj [("corpus",toJson corpusName),("group",toJson group),("name",toJson name),
        ("eligibleSites",toJson allSites.length),("changedTypes",toJson altered.length),
        ("before",resultJson before),("completed",resultJson after)]
      results := results.push result
      IO.println result.compress
  let report := Json.mkObj [("stageBase",toJson "c326e2a3cce276a6975e4706fcc940052603a877"),
    ("total",toJson results.size),("lostAcceptance",toJson lost),("changedTypes",toJson changed),("inputs",Json.arr results)]
  IO.FS.writeFile (System.FilePath.mk output / "A2L-completed-acceptance.json") (report.pretty ++ "\n")
  if lost != 0 || results.size != 7 || changed == 0 then throw (IO.userError "completed acceptance regression or empty completion")

#eval run
end A2LReplay
