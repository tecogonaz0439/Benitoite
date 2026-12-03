
/-! R50.20x の計測用の層。周回 1 の再検査を段ごとに計時する（処理系の変更ではない）。 -/
namespace Benitoite.Exchange.R50xProf
open Lean Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open CertificateScan ProofQueries ProofAnswerData R50xRecheck

initialize stats : IO.Ref (Array (String × Nat × Nat)) ← IO.mkRef #[]
initialize detail : IO.Ref (Array String) ← IO.mkRef #[]

def record (label : String) (ns : Nat) : IO Unit :=
  stats.modify fun a =>
    match a.findIdx? (·.1 == label) with
    | some i => a.modify i fun (l, c, t) => (l, c + 1, t + ns)
    | none => a.push (label, 1, ns)

def note (line : String) : IO Unit := detail.modify (·.push line)

/-- 結果を検査してから時計を読む。二つの枝の記録を変え、検査が消されないようにする。 -/
@[noinline] def timed {α : Type} (label : String) (f : Unit → α) (force : α → Bool) : IO (α × Nat) := do
  let t0 ← IO.monoNanosNow
  let r := f ()
  if force r then
    let t1 ← IO.monoNanosNow
    record label (t1 - t0)
    return (r, t1 - t0)
  else
    let t1 ← IO.monoNanosNow
    record (label ++ "!") (t1 - t0)
    return (r, t1 - t0)

def isOk {ε α : Type} : Except ε α → Bool
  | .ok _ => true
  | .error _ => false

def certJsonSize (c : Certificate) : Nat := (toJson c).compress.length

/-- ProofAnswerData.replay と同じ手順を段ごとに計時する。 -/
def replayIO (entry : Entry) (actions : List StepAccounting.Action) (certificate : Certificate) :
    IO (Except String LogicCertificateEntry) := do
  let some original := entry.original | return .error "original context of certificate query is missing"
  let some approve := entry.compactProjection | return .error "projection context of certificate query is missing"
  let (prep, _) ← timed "replay.prep" (fun _ => (do
    let premises ← entry.query.getObjValAs? (List Pred) "premises"
    let goal ← entry.query.getObjValAs? Pred "goal"
    let sorts ← entry.query.getObjValAs? (List «Sort») "sorts"
    let limit ← entry.query.getObjValAs? Nat "comparisonLimit"
    let mut slots := #[]
    let mut omitted := []
    let mut originalSorts := []
    for (s, i) in original.sorts.zipIdx do
      match s with
      | some sort =>
        slots := slots.push i
        originalSorts := sort :: originalSorts
      | none => omitted := i :: omitted
    unless omitted.reverse == entry.omitted && toJson originalSorts.reverse == toJson sorts &&
        limit == original.limit do
      throw "certificate query slot map, sorts or limit differs from the original query"
    let encoded := encodedQuery original
    unless (← premises.mapM (R50xData.renamePred slots)) == encoded.premises &&
        (← R50xData.renamePred slots goal) == encoded.goal do
      throw "certificate query premises or goal differ from the original query"
    return (premises, goal, limit, slots) : Except String (List Pred × Pred × Nat × Array Nat))) isOk
  let .ok (premises, goal, limit, slots) := prep | return .error "prep failed"
  -- 圧縮した照会での検査（計上と核を分ける）
  let (acc1, tAcc1) ← timed "replay.compact.accounting"
    (fun _ => StepAccounting.runActions (StepAccounting.initial limit) actions) isOk
  let (prepared1, _) ← timed "replay.compact.prepareProjection"
    (fun _ => certificate.prepareProjection approve premises goal) (fun c => match c with | .use _ => false | _ => true)
  let (k1, tK1) ← timed "replay.compact.kernel"
    (fun _ => CertificateKernel.check (Pred.ofConjuncts premises) goal prepared1) id
  unless isOk acc1 && k1 do return .error "compact check failed"
  let (restored, tRen) ← timed "replay.rename" (fun _ => R50xData.renameCertificate slots certificate) isOk
  let .ok restored := restored | return .error "rename failed"
  let (prepared2, _) ← timed "replay.full.prepareProjection"
    (fun _ => restored.prepareProjection original.projection original.premises original.goal)
    (fun c => match c with | .use _ => false | _ => true)
  let (acc2, tAcc2) ← timed "replay.full.accounting"
    (fun _ => StepAccounting.runActions (StepAccounting.initial limit) actions) isOk
  let (k2, tK2) ← timed "replay.full.kernel"
    (fun _ => CertificateKernel.check (Pred.ofConjuncts original.premises) original.goal prepared2) id
  unless isOk acc2 && k2 do return .error "full check failed"
  note s!"replay\tpath={entry.key.path}\tindex={entry.key.index}\tpremises={original.premises.length}\tcompactPremises={premises.length}\tactions={actions.length}\tcertJson={certJsonSize certificate}\taccNs={tAcc1}\tkernelCompactNs={tK1}\trenameNs={tRen}\tkernelFullNs={tK2}\taccFullNs={tAcc2}"
  return .ok ⟨entry.key.path, entry.key.index, restored, actions⟩

def decodeAnswerIO (entry : Entry) (row : Json) : IO (Except String Answer) := do
  let parsed : Except String _ := do
    let status ← row.getObjValAs? String "status"
    let reason ← row.getObjValAs? (Option String) "reason"
    let used ← row.getObjValAs? (Option Nat) "usedOperations"
    unless used.all (· ≤ 18446744073709551615) do throw "usedOperations is outside u64"
    let certificate ← row.getObjVal? "certificate"
    let actions ← row.getObjVal? "actions"
    let limit ← entry.query.getObjValAs? Nat "comparisonLimit"
    return (status, reason, used, certificate, actions, limit)
  let .ok (status, reason, used, certificate, actions, limit) := parsed
    | return .error "invalid response row"
  match status with
  | "proved" =>
    unless reason.isNone && used.isSome && certificate != .null do return .error "invalid proved response fields"
    let (steps, _) ← timed "decode.fromJson.actions"
      (fun _ => fromJson? (α := List StepAccounting.Action) actions) isOk
    let (cert, _) ← timed "decode.fromJson.certificate"
      (fun _ => fromJson? (α := Certificate) certificate) isOk
    let certified ← match steps, cert with
      | .ok steps, .ok cert =>
        let some claimed := used | pure (.error "missing usedOperations")
        if claimed > limit then pure (.error "comparisonStepsExhausted")
        else if claimed != steps.length then pure (.error "usedOperations does not match the action count")
        else (·.map some) <$> replayIO entry steps cert
      | _, _ => pure (.error "decode failed")
    return .ok ⟨entry, status, reason, used, certified⟩
  | "unproved" | "unsupported" | "stopped" =>
    let some why := reason | return .error "missing reason for unsuccessful response"
    unless !why.trimAscii.isEmpty && certificate == .null && actions == Json.arr #[] do
      return .error "invalid unsuccessful response fields"
    let certified := if used.any (· > limit) then .error "comparisonStepsExhausted" else .ok none
    return .ok ⟨entry, status, reason, used, certified⟩
  | _ => return .error s!"unknown certificate response status: {status}"

def decodeIO (basis : Basis) (round : Nat) (queryDigest : String) (report : Report)
    (document : Json) : IO (Except String (Array Answer)) := do
  let header : Except String _ := do
    unless (← document.getObjValAs? Nat "version") == 1 &&
        (← document.getObjVal? "basis") == toJson basis &&
        (← document.getObjValAs? Nat "round") == round &&
        (← document.getObjValAs? String "queriesSha256") == queryDigest do
      throw "response version, basis, round or query SHA-256 does not match"
    let rows ← document.getObjValAs? (Array Json) "responses"
    let keyed ← rows.mapM fun row => return ((← R50xData.answerKey row), row)
    unless !report.rows.isEmpty && rows.size == report.rows.size do
      throw "response key set differs from the nonempty query key set"
    return keyed
  let .ok keyed := header | return .error "decode header failed"
  let mut out := #[]
  for entry in report.rows do
    let matching := keyed.filter fun ((key, candidate), _) =>
      key == entry.key && candidate == candidateJson entry.candidate
    let #[(_, row)] := matching
      | return .error s!"missing or duplicate response for {repr entry.key}"
    match ← decodeAnswerIO entry row with
    | .ok a => out := out.push a
    | .error e => return .error e
  return .ok out

def withAnswersT (label : String) (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program) (mult : Nat)
    (answers : Array Answer) : IO (Except String Report) := do
  let (r, ns) ← timed label (fun _ => withAnswers q p mult answers) isOk
  note s!"scan\t{label}\tanswers={answers.size}\tns={ns}"
  return r

def refreshIO (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program) (mult : Nat) (old : Report)
    (resolved : Array Answer) (fuel : Nat) (active : Array Answer) :
    IO (Except String (Report × Array Answer × Array Json)) := do
  match fuel with
  | 0 => return .error "certificate query recalculation did not stabilize"
  | fuel + 1 =>
    let .ok observed ← withAnswersT "scan.refresh" q p mult active | return .error "refresh scan failed"
    let (changedR, _) ← timed "refresh.changedQueries" (fun _ => changedQueries old.seen observed.seen resolved) isOk
    let .ok (changed, events) := changedR | return .error "changedQueries failed"
    let remaining := active.filter (fun a => !changed.any (sameOccurrence a.entry))
    if remaining.size == active.size then
      let rows := observed.rows.filter (fun e => !remaining.any (fun a => sameOccurrence e a.entry))
      return .ok ({observed with rows}, remaining, events)
    match ← refreshIO q p mult old resolved fuel remaining with
    | .error e => return .error e
    | .ok (report, answers, later) => return .ok (report, answers, (events ++ later).toList.eraseDups.toArray)

def advanceIO (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program) (basis : Basis)
    (state : RoundState) (n : Nat) (round : AnswerRound) :
    IO (Except String (RoundState × Option String)) := do
  let (same, _) ← timed "advance.queriesEqual" (fun _ => round.queries == roundDocument basis n state.report) id
  unless same do return .error s!"round {n}: recorded queries differ from the recalculated query document"
  let t0 ← IO.monoNanosNow
  let verified ← match ← decodeIO basis n round.queryDigest state.report round.responses with
    | .ok v => pure v
    | .error e => return .error e
  let t1 ← IO.monoNanosNow
  record "decode.total" (t1 - t0)
  let combined := (state.active.filter fun a => !verified.any (fun b => sameOccurrence a.entry b.entry)) ++ verified
  let history := state.history ++ verified.map (n, ·)
  let blockingOver := state.blockingOver ||
    verified.any (fun a => comparisonExceeded a && !optionalStop state.report a)
  let t2 ← IO.monoNanosNow
  let r ← refreshIO q p basis.proofMultiplier state.report verified (combined.size + 1) combined
  let t3 ← IO.monoNanosNow
  record "refresh.total" (t3 - t2)
  match r with
  | .error reason => return .ok ({state with history, blockingOver}, some reason)
  | .ok (report, active, changes) =>
    let next : RoundState := {
      report := report
      active := active
      history := history
      blockingOver := blockingOver
      changes := state.changes ++ changes
      issued := state.issued ++ [report.rows]}
    return .ok (next, none)

def tablesIO (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program) (accept : CheckAccept.AcceptInput)
    (mult : Nat) (state : RoundState) : IO (Except String (List Trial)) := do
  let choices := tableChoices state
  let mut out := []
  for candidate in candidates do
    let matched := choices.shared ++ choices.variants.filter (·.answer.entry.candidate == candidate)
    let table := matched.map (·.certificate)
    if let .error e := LogicCertificateEntry.validate table then return .error e
    let (verdict, ns) ← timed "checkTable.trial" (fun _ => checkTable q accept p mult table) isOk
    note s!"checkTable\ttrial\tcandidate={(candidateJson candidate).compress}\tcertificates={table.length}\tok={isOk verdict}\tns={ns}"
    out := out ++ [⟨candidate, table, matched.map (·.answer), verdict⟩]
  return .ok out

def validateSelectionIO (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program)
    (accept : CheckAccept.AcceptInput) (mult : Nat) (trial : Trial) :
    IO (Except String (List (Candidate × Key) × Array Json)) := do
  let (scanned, ns) ← timed "scan.validate" (fun _ => scan q p mult (fun _ =>
    {logic := withCertificates q trial.table, speculate := false})) isOk
  note s!"scan\tscan.validate\tns={ns}"
  let .ok (result, collected) := scanned | return .error "validate scan failed"
  let pre : Except String _ := do
    let selected ← selectedBodies result
    let mut used := []
    let mut choices := #[]
    for (body, draft) in selected do
      choices := choices.push <| Json.mkObj [("path", toJson body.path),
        ("candidate", candidateJson body.candidate), ("priority", toJson body.priority)]
      for row in draft.observations do
        let key := row.query.key
        let some actual := collected.seen.find? (fun e => e.key == key && e.candidate == body.candidate)
          | throw s!"selected query has no recalculated context at {repr key}"
        if let .supplied := row.evidence then
          if (q.logicCertificates key.path key.index).isNone then
            let some answer := trial.answers.find? (fun a => a.entry.key == key)
              | throw s!"used certificate has no answer at {repr key}"
            unless answer.entry.sameContext actual do
              throw s!"used certificate context differs at {repr key}"
            used := (answer.entry.candidate, key) :: used
    return (used, choices)
  let .ok (used, choices) := pre | return .error "validate selection failed"
  let mut confirmed := []
  let all := used.eraseDups
  let sample := ((← IO.getEnv "R50X_CONFIRM_SAMPLE").bind String.toNat?).getD all.length
  let stride := max 1 (all.length / max 1 sample)
  note s!"confirm\tused={all.length}\tstride={stride}"
  for ((c, key), i) in all.zipIdx do
    if i % stride != 0 then continue
    let without := trial.table.filter (fun e => e.path != key.path || e.index != key.index)
    let (v, ns) ← timed "checkTable.confirm" (fun _ => checkTable q accept p mult without) isOk
    note s!"checkTable\tconfirm\tpath={key.path}\tindex={key.index}\tcertificates={without.length}\tok={isOk v}\tns={ns}"
    if !(isOk v) then confirmed := confirmed ++ [(c, key)]
  return .ok (confirmed, choices)

def summarizeIO (q : Check.Input) (p : Benitoite.Release.Refinement.Surface.Program) (accept : CheckAccept.AcceptInput)
    (basis : Basis) (n : Nat) (state : RoundState) (priorFailure : Option String) :
    IO R50xRecheck.Outcome := do
  let trials ← match ← tablesIO q p accept basis.proofMultiplier state with
    | .ok t => pure t
    | .error e => throw (IO.userError e)
  let first :: _ := trials | throw (IO.userError "no certificate table candidates")
  let trial := match trials.find? (·.verdict.isOk) with
    | some chosen => chosen
    | none => match trials.find? (fun t => t.verdict matches .error (.cover _ _)) with
      | some covered => covered
      | none => first
  let selection ← if trial.verdict.isOk then validateSelectionIO q p accept basis.proofMultiplier trial
    else pure (.ok ([], #[]))
  let (rest, _) ← timed "summarize.rest" (fun _ => (do
    let used := match selection with | .ok (used, _) => used | .error _ => []
    let paths := match selection with | .ok (_, paths) => paths | .error _ => #[]
    let responseRows := state.history.map fun (round, a) =>
      answerObservation trial used (trial.verdict.isOk && selection.isOk) round a
    let rejected := responseRows.filter (fun row => (row.getObjValAs? String "status").toOption == some "rejectedCertificate")
    let above ← state.history.filterM fun (_, a) => productionExceeded a
    let over := state.history.filter fun (_, a) => comparisonExceeded a
    let aboveRows := above.map fun (round, a) =>
      responseJson round a a.status (some (a.reason.getD "used operations exceed the production limit"))
    let overRows := over.map fun (round, a) =>
      let reason := match a.certified with | .error why => some why | .ok _ => a.reason
      responseJson round a a.status reason
    let observations := state.report.observations.map (markAdoption responseRows)
    let failure := priorFailure.orElse fun _ =>
      if state.blockingOver then some "comparisonStepsExhausted"
      else if !rejected.isEmpty then some "rejectedCertificates"
      else if state.report.integrityError then some "incomplete certificate query recalculation"
      else match selection with
        | .error err => some err
        | .ok _ => match trial.verdict with
          | .ok () => none
          | .error (.cover key reason) => some s!"required check failed at {repr key}: {repr reason}"
          | .error (.typing _) =>
            if state.report.rows.isEmpty then some "no progress: no new or changed pending query"
            else if state.issued.dropLast.any (sameRows state.report.rows) then some "repeated certificate query state"
            else if n ≥ maxRounds then some "proof response round limit exceeded"
            else none
    let complete := failure.isNone && trial.verdict.isOk
    let next := if failure.isNone && !complete then some (n+1, state.report) else none
    let stage := if complete then "rechecked" else if next.isSome then "collected" else "failed"
    return (⟨trial.verdict, Json.mkObj [
      ("basis", toJson basis), ("round", toJson n),
      ("observations", Json.arr (observations ++ state.report.errors)),
      ("stage", toJson stage), ("reason", toJson failure),
      ("responses", Json.arr responseRows), ("rejectedCertificates", Json.arr rejected),
      ("aboveProductionLimit", Json.arr aboveRows), ("comparisonLimitExceeded", Json.arr overRows),
      ("changes", Json.arr state.changes), ("tableTrials", toJson (trials.map trialJson)),
      ("selectedBodies", Json.arr paths),
      ("nextRound", toJson (next.map Prod.fst))], complete, next, trial.table, n⟩ : R50xRecheck.Outcome) : Except String R50xRecheck.Outcome)) isOk
  match rest with
  | .ok o => return o
  | .error e => throw (IO.userError e)

/-- 自動探索だけの時間を、初回の走査の照会ごとに測る（再検査の流れの外の追加の計測）。 -/
def probeAutomatic (q : Check.Input) (mult : Nat) (report : Report) : IO Unit := do
  let limit := comparisonLimit q.proofSteps mult
  for entry in report.rows do
    if let some original := entry.original then
      let (c, ns) ← timed "probe.automatic"
        (fun _ => CheckPropositional.automatic limit original.premises original.goal)
        (fun c => !c.actions.isEmpty)
      note s!"automatic\tpath={entry.key.path}\tindex={entry.key.index}\tcandidate={(candidateJson entry.candidate).compress}\tpremises={original.premises.length}\tactions={c.actions.length}\tns={ns}"


/-- 一つの表で、準備・本体の検査（診断なし・診断あり）・必須の判定を分けて計時する（計測の追加の段）。 -/
def probeDecompose (label : String) (q : Check.Input) (accept : CheckAccept.AcceptInput)
    (p : Benitoite.Release.Refinement.Surface.Program) (mult : Nat) (table : List LogicCertificateEntry) : IO Unit := do
  let (input, program) := comparisonInput q p mult
  let input := {input with logicCertificates := withCertificates q table}
  let (ready, tPrep) ← timed (label ++ ".prepare") (fun _ => CheckPreparation.prepare input program)
    (fun r => !r.input.defs.isEmpty)
  let rq := ready.input
  let rp := ready.program
  for (name, i) in rq.defs.zipIdx do
    if let some d := rp.defs name then
      let q' := {rq with D := rq.D.withView (rp.functionViews name), proofSteps := rq.functionSteps name}
      let (b, tBase) ← timed (label ++ ".def.base")
        (fun _ => CheckDeclarations.checkDefWith CheckDeclarations.bodyChecker (CheckDeclarations.definitionInput q' d) [0, i] d) isOk
      let (f, tFull) ← timed (label ++ ".def.full") (fun _ => CheckDeclarations.checkDef q' [0, i] d) isOk
      note s!"decompose\t{label}\tdef={name}\tbaseOk={isOk b}\tbaseNs={tBase}\tfullOk={isOk f}\tfullNs={tFull}"
  let (a, tAcc) ← timed (label ++ ".accept") (fun _ => CheckAccept.acceptProgram accept input program) isOk
  let (w, tWhole) ← timed (label ++ ".whole") (fun _ => CheckAccept.checkProgramAccepted input accept program) isOk
  note s!"decompose\t{label}\tprepareNs={tPrep}\tacceptOk={isOk a}\tacceptNs={tAcc}\twholeOk={isOk w}\twholeNs={tWhole}"

def runIO (q : Check.Input) (accept : CheckAccept.AcceptInput) (p : Benitoite.Release.Refinement.Surface.Program)
    (basis : Basis) (rounds : List AnswerRound) : IO R50xRecheck.Outcome := do
  let .ok initial ← withAnswersT "scan.initial" q p basis.proofMultiplier #[]
    | throw (IO.userError "initial scan failed")
  note s!"initial\trows={initial.rows.size}\tseen={initial.seen.size}\tobservations={initial.observations.size}"
  let mut state : RoundState := {report := initial, issued := [initial.rows]}
  if initial.integrityError then
    return ← summarizeIO q p accept basis 0 state (some "incomplete initial certificate query collection")
  let mut count := 0
  for round in rounds do
    if count > 0 then
      let result ← summarizeIO q p accept basis count state none
      unless result.next.isSome do
        return ← summarizeIO q p accept basis count state (some "response supplied after the exchange ended")
    match ← advanceIO q p basis state (count+1) round with
    | .ok (next, failure) =>
      count := count + 1
      state := next
      if failure.isSome then return ← summarizeIO q p accept basis count state failure
    | .error reason => return ← summarizeIO q p accept basis count state (some reason)
  let out ← summarizeIO q p accept basis count state none
  if (← IO.getEnv "R50X_PROBE_AUTOMATIC").isSome then probeAutomatic q basis.proofMultiplier initial
  if (← IO.getEnv "R50X_DECOMPOSE").isSome then
    probeDecompose "ok" q accept p basis.proofMultiplier out.table
    let mid := out.table.length / 2
    let without := out.table.zipIdx.filterMap fun (e, i) => if i == mid then none else some e
    probeDecompose "without" q accept p basis.proofMultiplier without
  return out

def dump (file : String) : IO Unit := do
  let s ← stats.get
  let d ← detail.get
  let lines := s.toList.map (fun (l, c, t) => s!"total\t{l}\tcount={c}\tns={t}")
  IO.FS.writeFile file (String.intercalate "\n" (lines ++ d.toList) ++ "\n")

end Benitoite.Exchange.R50xProf
