#!/usr/bin/env python3
"""合わせた版の旧証明書と、更新した証明書を同じ推論・検査で照合する。"""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[4]
SOURCE = "formal/Benitoite/Exchange/CheckedDataEntryExamples.lean"
BASE = "9b5dd598092766c71b96ee52365c84f567b9fc63"


def main():
    source = (ROOT / SOURCE).read_text()
    before = subprocess.check_output(
        ["git", "show", f"{BASE}:{SOURCE}"], cwd=ROOT, text=True
    )
    old_json = re.search(
        r'private def standardHeaderJson : String := r#"(.*?)"#', before, re.S
    ).group(1)
    prefix = source.split(
        "-- InternalContracts.checkedIntegerType / checkedIntegerProjection:"
    )[0]
    diagnostic = r'''
open Refinement CheckSubtyping
private def bodyQueries (q : Check.Input) (rows : List Bool) (C : Refinement.TypeCtx)
    (Γ : Refinement.Ctx) (path : List Nat) : Refinement.Tel → Refinement.Surface.Block → List LogicCertificate
  | .param _ a rest, body => bodyQueries q rows C (Γ.extend a) path rest body
  | .done a e, body =>
    match CheckInfer.inferBlockExpected q {logic := q.logicCertificates} rows [] C Γ [] (some a) .tail path body a e with
    | .error _ => []
    | .ok s => CheckDiagnostics.guideQueries s.guide

private def decodedType (text : String) : Bool :=
  match decoded text with
  | .ok (_,_,s,_) => match s.functions with
    | [f] => match f.header.params with
      | [ty] => sameType ty integerType
      | _ => false
    | _ => false
  | .error _ => false

private def inspect (label text : String) : IO Unit := do
  IO.println (label ++ " decoded=" ++ toString (decoded text).isOk ++ " type=" ++ toString (decodedType text))
  match prepared text with
  | .error e => IO.println ("prepare error: " ++ e)
  | .ok p =>
    IO.println ("ready=" ++ toString (ready p) ++ " entry=" ++ reprStr (CheckAccept.checkProgramAccepted p.input p.accept p.materials.program))
    if let some d := p.materials.program.defs "fn:0" then
      for c in bodyQueries p.input (CheckAdmissible.telQ d.neffs d.toFunDecl.tel) d.tparams [] [0,0,1] d.toFunDecl.tel d.body do
        if let some z := c.query then
          let keys := c.certificate.keys (Pred.ofConjuncts z.premises) z.goal
          let result := match checkAccounted p.input.proofSteps c.actions (Pred.ofConjuncts z.premises) z.goal c.certificate with
            | .proved _ => "proved"
            | .unproved => "unproved"
            | .stopped reason => reprStr reason
          IO.println ("path=" ++ reprStr z.path ++ " premises=" ++ toString z.premises.length ++ " flattened=" ++ toString (z.premises.flatMap Pred.conjuncts).length ++ " keys=" ++ toString keys.length ++ " certificate=" ++ result)
#eval do
  inspect "old" oldStandardJson
  inspect "new" standardHeaderJson
  IO.println ("typeArgument accepted=" ++ toString (accepted typeArgumentJson))
end Benitoite.Exchange.CheckedDataEntryExamples
'''
    # 既存の guard は変更せず、診断用の一時モジュールだけを作る。
    with tempfile.TemporaryDirectory(prefix="r40-merged-") as directory:
        lean = Path(directory) / "Queries.lean"
        lean.write_text(prefix + '\nprivate def oldStandardJson : String := r#"'
                        + old_json + '"#\n' + diagnostic)
        result = subprocess.run(
            [sys.argv[1], "codex", "env", "lean", "-M", "12288", str(lean)],
            cwd=ROOT / "formal",
        )
        return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
