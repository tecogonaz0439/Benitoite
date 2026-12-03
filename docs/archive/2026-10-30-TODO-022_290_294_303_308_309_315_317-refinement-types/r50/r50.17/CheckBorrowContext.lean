import SurfaceCheck.Batch

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput

-- 現行の surfaceCheckAll と同じ応答の読込みとバッチ再検査を呼ぶ。
-- 両入口に異なる継承上限を設定するため、引数の共通上限を展開した直後から呼ぶ。
macro "batchPrivate%" ident:ident : term => do
  let namespaceName := Name.num `_private.SurfaceCheck.Batch 0 ++ `SurfaceCheck.Batch
  return Lean.mkIdent (namespaceName ++ ident.getId)

private def ensure (condition : Bool) (reason : String) : IO Unit := do
  unless condition do throw (IO.userError reason)

private def run (exchange index output : System.FilePath) : IO Unit := do
  let c ← IO.FS.readFile (exchange / "corpus.json")
  let b ← IO.FS.readFile (exchange / "builtins.json")
  let s ← IO.FS.readFile (exchange / "stdlib.json")
  let catalog ← V19.loadStandardDocument
  let (_, rows) ← IO.ofExcept (do catalog.readInputs (← Json.parse c) (← Json.parse b) (← Json.parse s))
  let [(input, builtin, stdlib)] := rows | throw (IO.userError "expected one input")
  ensure (input.group == "golden" && input.name == "range") "expected k4/range"
  let input ← IO.ofExcept (normalizeV19 catalog.catalog input stdlib)
  let (input, builtin, stdlib) ← IO.ofExcept (catalog.materialize builtin stdlib input)
  let original ← IO.ofExcept (prepareWithProofSteps input builtin stdlib catalog.operators 100000)
  let changed ← IO.ofExcept (prepareWithProofSteps input builtin stdlib catalog.operators 99999)
  let opts := (batchPrivate% QueryOptions.mk) (output / "original-queries") 10
    (some (index, output / "original-certificates"))
  let reader ← (batchPrivate% newExchangeIO) opts (some 100000) c b s
  let answers ← (batchPrivate% originalAnswers) reader original input.group input.name
  ensure (answers.size == 48) "expected 48 validated original answers from k4"
  let target := (batchPrivate% Target.definition) "fn:48"
  let same ← (batchPrivate% newExchangeIO) ((batchPrivate% QueryOptions.mk) (output / "same") 10 none)
    (some 100000) c b s
  let sameResult ← (batchPrivate% checkExchange) same original (SurfaceCheck.Batch.normalize original).1
    input.group input.name target answers
  let sameResponses ← IO.ofExcept (((batchPrivate% ExchangeResult.exchange) sameResult).getObjValAs? (Array Json) "responses")
  ensure (((batchPrivate% ExchangeResult.next) sameResult).isNone && !((batchPrivate% ExchangeResult.failed) sameResult) && sameResponses.size == 36 &&
    sameResponses.all (fun row => row.getObjValAs? Nat "round" matches .ok 0))
    "same limit should reuse 36 answers at round 0"
  let different ← (batchPrivate% newExchangeIO) ((batchPrivate% QueryOptions.mk) (output / "different") 10 none)
    (some 99999) c b s
  let result ← (batchPrivate% checkExchange) different changed (SurfaceCheck.Batch.normalize changed).1
    input.group input.name target answers
  let responses ← IO.ofExcept (((batchPrivate% ExchangeResult.exchange) result).getObjValAs? (Array Json) "responses")
  let some requested := ((batchPrivate% ExchangeResult.next) result) | throw (IO.userError "different limit did not request another query")
  ensure (!((batchPrivate% ExchangeResult.failed) result) && responses.isEmpty && requested.rows.size == 36 &&
    (((batchPrivate% ExchangeResult.exchange) result).getObjValAs? Nat "nextRound" matches .ok 1))
    "different limit should reuse no answers and request 36 queries in round 1"
  for entry in requested.rows do
    let some old := answers.find? (fun answer => entry.sameKey answer.entry)
      | throw (IO.userError s!"no original answer at {repr entry.key}")
    let actual := entry.query
    let before := old.entry.query
    let after := before.setObjVal! "productionLimit" (toJson (99999 : Nat))
    let after := after.setObjVal! "comparisonLimit" (toJson (999990 : Nat))
    ensure ((before.getObjValAs? Nat "productionLimit" matches .ok 100000) &&
      (before.getObjValAs? Nat "comparisonLimit" matches .ok 1000000) &&
      after == actual) s!"query changed outside its limits at {repr entry.key}"
  IO.println "k4/range fn:48: same limits: 36 reused at round 0; different limits: 0 reused, 36 queries in round 1"


def main (args : List String) : IO UInt32 := do
  let [exchange, index, output] := args | throw (IO.userError "expected exchange directory, answer index and output directory")
  run exchange index output
  return 0
