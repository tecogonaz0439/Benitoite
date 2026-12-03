"""作業木の外へ書かず、型形成の失敗箇所を一時の Lean モジュールで表示する。"""

import argparse
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[4]
SURFACE = ROOT / "formal/Benitoite/Release/Refinement/Surface"
NAMESPACE = "Benitoite.Release.Refinement.Surface."

GATES = '''
private def traceGate (note : String) (path : List Nat) (passed : Bool) : Bool :=
  if passed then true else
    dbg_trace s!"{note} at {path}"
    false

private def traceDraft (note : String) (path : List Nat) (draft : Draft) : Draft :=
  if draft.formed then draft else
    dbg_trace s!"{note} at {path}"
    draft

private partial def describe : Ty → String
  | .data d ts => s!"data {d} ({ts.map describe})"
  | .list a => s!"list ({describe a})"
  | .base .unit => "Unit"
  | .base .string => "String"
  | .base .integer => "Integer"
  | _ => "other type"
'''

PROBE = '''import Benitoite.Exchange.StandardCatalog
import R50DiagScan
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface

def inspectFormation (d : System.FilePath) : IO Unit := do
  let decode := fun file => do IO.ofExcept (Json.parse (← IO.FS.readFile (d / file)))
  let cat ← V19.loadStandardDocument
  let (_, rows) ← IO.ofExcept (cat.readInputs (← decode "corpus.json") (← decode "builtins.json") (← decode "stdlib.json"))
  let [(input, b, s)] := rows | throw (IO.userError "expected one input")
  IO.eprintln s!"INPUT {input.name}"
  let input ← IO.ofExcept (normalizeV19 cat.catalog input s)
  let (input, b, s) ← IO.ofExcept (cat.materialize b s input)
  let prepared ← IO.ofExcept (prepareWithProofSteps input b s cat.operators 100000)
  match R50Diag.collect prepared.input prepared.materials.program 10 with
  | .error e => IO.eprintln s!"scan error: {e.path} {e.reason}"
  | .ok trace =>
    for err in trace.formationErrors do
      IO.eprintln s!"declaration error: {err.path} {err.reason}"
    for body in trace.bodies do
      if body.priority == 0 then
        match body.outcome with
        | .error e => IO.eprintln s!"inference error: {e.toError.path} {e.toError.reason}"
        | .ok draft =>
          IO.eprintln s!"draft {body.path}: formed={draft.formed}, observations={draft.observations.length}"

def main (args : List String) : IO UInt32 := do
  for path in args do
    inspectFormation (System.FilePath.mk path)
  return 0
'''


def generate(directory):
    modules = {"CertificateDraftCheck": "R50DiagCheck", "CertificateDraftInfer": "R50DiagInfer",
               "CertificateScan": "R50DiagScan"}
    for original, renamed in modules.items():
        text = (SURFACE / f"{original}.lean").read_text(encoding="utf-8")
        text = text.replace("CertificateScan.", "R50Diag.")
        text = text.replace(f"namespace {NAMESPACE}CertificateScan\n", f"namespace {NAMESPACE}R50Diag\nopen CertificateScan\n")
        text = text.replace(f"end {NAMESPACE}CertificateScan\n", f"end {NAMESPACE}R50Diag\n")
        for source, target in modules.items():
            text = text.replace(f"import {NAMESPACE}{source}\n", f"import {target}\n")
        if original == "CertificateDraftCheck":
            infix = 'local infixr:35 " AND " => Draft.and'
            text = text.replace(infix, infix + "\n" + GATES)
            resource = 'Draft.all [q.B.isResource o,'
            assert text.count(resource) == 2
            text = text.replace(resource, 'Draft.all [traceGate s!"with resource {o}" path (q.B.isResource o),')
            subtype = 'Draft.all [R50Diag.subtype q Γ Φ h 0 (h.ty 0) a, covers q ε (h.eff 0),'
            assert text.count(subtype) == 4
            text = text.replace(subtype, '''Draft.all [traceDraft (s!"subtype {describe (h.ty 0)} <: {describe a}") path
              (R50Diag.subtype q Γ Φ h 0 (h.ty 0) a), covers q ε (h.eff 0),''')
        path = directory / f"{renamed}.lean"
        path.write_text(text, encoding="utf-8")
        yield path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lake_locked", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("exchange", type=Path, nargs="+")
    args = parser.parse_args()
    directory = args.output.resolve()
    assert ROOT in directory.parents
    directory.mkdir()
    env = dict(os.environ, LEAN_PATH=str(directory))
    command = [args.lake_locked.resolve(), "codex-r50", "env", "lean", "-M", "12288"]
    for source in generate(directory):
        subprocess.run([*command, f"--root={directory}", "-o", source.with_suffix(".olean"), source],
                       check=True, env=env, cwd=ROOT / "formal", timeout=1200)
    probe = directory / "Probe.lean"
    probe.write_text(PROBE, encoding="utf-8")
    subprocess.run([*command, "--run", probe, *(path.resolve() for path in args.exchange)],
                   check=True, env=env, cwd=ROOT / "formal", timeout=1200)


if __name__ == "__main__":
    main()
