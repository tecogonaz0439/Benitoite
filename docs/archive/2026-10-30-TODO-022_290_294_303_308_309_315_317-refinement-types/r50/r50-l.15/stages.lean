import SurfaceCheck.Walk
import Benitoite.Exchange.StandardCatalog
import Benitoite.Exchange.ProofRecheck
/-! R50.20k: surfaceCheck の入口（SurfaceCheck.Main.run）と同じ準備の後、
checkProgramAccepted の段を分けて時間を測る。Lean のソースは変えない。 -/
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput Benitoite.Release.Refinement.Surface.CheckTables
open Benitoite.Release.Refinement.Surface

@[noinline] def stamp (label : String) (f : Unit → String) : IO Unit := do
  let t0 ← IO.monoNanosNow
  let s := f ()
  if s.isEmpty then throw (IO.userError "empty")
  let t1 ← IO.monoNanosNow
  IO.println s!"{label}\t{(t1 - t0) / 1000000}ms\t{s}"
  (← IO.getStdout).flush

def tag {ε} : Except ε Unit → String
  | .ok _ => "ok"
  | .error _ => "error"

def main (args : List String) : IO Unit := do
  let [corpusFile, builtinFile, stdlibFile, group, name, which] := args | throw (IO.userError "args")
  let t0 ← IO.monoNanosNow
  let rawCorpus ← IO.ofExcept (Json.parse (← IO.FS.readFile corpusFile))
  let rawB ← IO.ofExcept (Json.parse (← IO.FS.readFile builtinFile))
  let rawS ← IO.ofExcept (Json.parse (← IO.FS.readFile stdlibFile))
  let doc ← V19.loadStandardDocument
  let prepared ← IO.ofExcept do
    let (_, rows) ← doc.readInputs rawCorpus rawB rawS
    let some (input, builtin, refs) := rows.find? (fun (i, _, _) => i.group == group && i.name == name)
      | throw s!"missing input: {group}/{name}"
    let normalized ← normalizeV19 doc.catalog input refs
    let (input, b, s) ← doc.materialize builtin refs normalized
    prepareCanonical input b s doc.operators
  let t1 ← IO.monoNanosNow
  IO.println s!"prepare\t{(t1 - t0) / 1000000}ms"
  let q := prepared.input
  let A := prepared.accept
  let p := prepared.materials.program
  if which.contains 'c' then
    stamp "checkProgram" fun _ => tag (checkProgram q p)
  if which.contains 'a' then
    stamp "acceptProgram" fun _ => match CheckAccept.acceptProgram A q p with
      | .ok _ => "ok" | .error _ => "error"
  if which.contains 'd' then
    for n in q.defs do
      match p.defs n with
      | none => pure ()
      | some d =>
        let key := CheckAccept.bodyKey n
        stamp s!"occurrences {n}" fun _ => toString (ScopeAccept.occurrences key d.body).length
        stamp s!"bodyRecords {n}" fun _ =>
          toString (AtScopeAccept.bodyRecords A.ok (CheckAccept.primResolve key d.body) A.limits key d.body).length
        stamp s!"acceptAt {n}" fun _ => match CheckAccept.acceptAt A n d.body with
          | .ok _ => "ok" | .error _ => "error"
        stamp s!"openAccept {n}" fun _ => match OpenScopeAccept.acceptBody A.openRules d.rangeParams d.coreParams A.ok
            (CheckAccept.tableFor A key d.body) A.limits key (CheckAccept.entryScope d.coreParams.length) d.body with
          | .ok _ => "ok" | .error _ => "error"
  if which.contains 'r' then
    for n in q.defs do
      match p.defs n with
      | none => pure ()
      | some d =>
        let key := CheckAccept.bodyKey n
        let occ := ScopeAccept.occurrences key d.body
        let calls := occ.filter fun (_, e) => match e with | .call .. => true | _ => false
        let resolve := CheckAccept.primResolve key d.body
        stamp s!"callSites {n}" fun _ => toString calls.length
        stamp s!"resolveCallSites {n}" fun _ =>
          toString (calls.filter fun (k, _) => (resolve k).isSome).length
        let records := AtScopeAccept.bodyRecords A.ok resolve A.limits key d.body
        stamp s!"records {n}" fun _ => toString records.length
        stamp s!"recordsAtAll {n}" fun _ =>
          toString (records.foldl (fun acc rec => acc + (AtScopeAccept.recordsAt records rec.site.key).length) 0)
        stamp s!"sourceAll {n}" fun _ =>
          toString (records.filter fun rec => (AtScopeAccept.source? resolve rec).isSome).length
        stamp s!"acceptRecords {n}" fun _ => match AtScopeAccept.acceptRecords resolve records with
          | .ok _ => "ok" | .error _ => "error"
