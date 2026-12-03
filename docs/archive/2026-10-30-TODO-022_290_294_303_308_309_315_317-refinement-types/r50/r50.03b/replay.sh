#!/usr/bin/env bash
set -euo pipefail

scripts=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd -- "$scripts/../../../.." && pwd)
unit="$scripts/../r50-l.01"
surface="$repo/formal/.lake/build/bin/surfaceCheck"
if [[ ! -x "$surface" ]]; then
    echo "先に <repo>/formal で lake build surfaceCheck を実行する。" >&2
    exit 1
fi

mkdir -p "$repo/target"
scratch=$(mktemp -d "$repo/target/benitoite-r50-replay.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
exports="$scratch/exports"
mkdir "$exports"

cd "$repo"
CARGO_NET_OFFLINE=true BENITOITE_DESUGAR_DIFF_DIR="$exports" \
    cargo test -p benitoite --test desugar_export export_connection_examples
python3 -B "$scripts/check-outputs.py" "$exports"

cd "$repo/formal"
lake env lean -M 12288 --root="$unit" -o "$scratch/ReplayInput.olean" "$unit/ReplayInput.lean"
export LEAN_PATH="$scratch${LEAN_PATH:+:$LEAN_PATH}"

cat > "$scratch/CertificateJson.lean" <<'LEAN'
import Benitoite.Exchange.RefinedJson
import ReplayInput

#eval IO.println (Lean.toJson (R50L01.certificate (-2))).compress
LEAN

cat > "$scratch/CheckQuery.lean" <<'LEAN'
import SurfaceCheck.Main
import ReplayInput

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface

private def checkQuery : IO Unit := do
  let some exports ← IO.getEnv "R50_EXPORTS"
    | throw (IO.userError "R50_EXPORTS is required")
  let some scratch ← IO.getEnv "R50_SCRATCH"
    | throw (IO.userError "R50_SCRATCH is required")
  let name := "connection-proof.bnt"
  let corpus ← IO.ofExcept (exchangeJson "corpus" (← readJson (scratch ++ "/connection-proof-accepted.json")))
  let builtins ← IO.ofExcept (exchangeJson "builtins" (← readJson (exports ++ "/connection-builtins.json")))
  let stdlib ← IO.ofExcept (exchangeJson "stdlib" (← readJson (exports ++ "/connection-stdlib.json")))
  let input ← IO.ofExcept ((selectInput corpus "golden" name).bind (fromJson? · : Json → Except String Input))
  let b ← IO.ofExcept ((selectInput builtins "golden" name).bind (fromJson? · : Json → Except String BuiltinInput))
  let s ← IO.ofExcept ((selectInput stdlib "golden" name).bind (fromJson? · : Json → Except String StdlibInput))
  let operators ← IO.ofExcept (corpus.getObjValAs? (List OperatorEntry) "operators")
  let prepared ← IO.ofExcept (prepare input b s operators)
  let [(key, d)] := prepared.materials.defs
    | throw (IO.userError "expected one definition")
  let pos := prepared.input.defs.idxOf key
  let .param "x" a (.done result eff) := d.toFunDecl.tel
    | throw (IO.userError "expected one parameter x")
  unless a.sort? == some .integer do
    throw (IO.userError "expected an integer slot")
  let q := CheckDeclarations.definitionInput prepared.input d
  let rows := CheckAdmissible.telQ d.neffs d.toFunDecl.tel
  let gamma := Benitoite.Release.Refinement.Ctx.extend [] a
  let .ok synth := CheckInfer.inferBlockExpected q {logic := q.logicCertificates}
    rows [] d.tparams gamma [] (some result) .tail [0,pos,1] d.body result eff
    | throw (IO.userError "inference failed")
  let [c] := CheckDiagnostics.guideQueries synth.guide
    | throw (IO.userError "expected one certificate query")
  let some query := c.query
    | throw (IO.userError "missing query")
  let keyPath := [0,0,1,0,0]
  unless query.path == keyPath && query.premises == R50L01.premises && query.goal == R50L01.goal do
    throw (IO.userError s!"unexpected query: {repr query.path}, {repr query.premises}, {repr query.goal}")
  let some externalCert := q.logicCertificates keyPath 0
    | throw (IO.userError "missing external certificate at fixed key")
  unless toJson c.certificate == toJson externalCert.certificate &&
      toJson c.actions == toJson externalCert.actions &&
      (c.result q.proofSteps query.premises query.goal).isProved do
    throw (IO.userError "certificate did not match or prove the fixed query")
  IO.println (Json.mkObj [
    ("path", toJson query.path), ("index", toJson (0 : Nat)),
    ("sort", toJson a.sort?), ("premises", toJson query.premises),
    ("goal", toJson query.goal), ("actions", toJson c.actions)
  ]).compress

#eval checkQuery
LEAN

lake env lean -M 12288 "$scratch/CertificateJson.lean" > "$scratch/certificate.json"
python3 -B "$scripts/replay-corpora.py" "$exports" "$scratch"
R50_EXPORTS="$exports" R50_SCRATCH="$scratch" lake env lean -M 12288 "$scratch/CheckQuery.lean"

python3 -B - "$surface" "$exports" "$scratch" <<'PYTHON'
import json
import subprocess
import sys
from pathlib import Path

surface, exports, scratch = map(Path, sys.argv[1:])
rejected = {"ok": False, "error": {"path": [0, 0, 1], "reason": "type or certificate check failed"}}
cases = (
    ("accepted", 0, {"ok": True}),
    ("old-key", 1, rejected),
    ("missing", 1, rejected),
    ("wrong-index", 1, rejected),
)
for case, expected_status, expected_result in cases:
    corpus = scratch / f"connection-proof-{case}.json"
    report = scratch / f"connection-proof-{case}-report.json"
    result = subprocess.run(
        [surface, corpus, exports / "connection-builtins.json", exports / "connection-stdlib.json",
         "golden", "connection-proof.bnt", report],
        capture_output=True, text=True,
    )
    if result.returncode != expected_status:
        raise SystemExit(f"{case}: expected exit {expected_status}, got {result.returncode}\n{result.stderr}")
    expected = {
        "group": "golden", "input": "connection-proof.bnt", "definitions": 1,
        "definition": None, "result": expected_result,
    }
    output = json.loads(report.read_text())
    actual = {field: output[field] for field in expected}
    if actual != expected:
        raise SystemExit(f"{case}: unexpected report: {actual}")
    print(f"{case}: exit={result.returncode}, definitions={actual['definitions']}, result={actual['result']}")
PYTHON
