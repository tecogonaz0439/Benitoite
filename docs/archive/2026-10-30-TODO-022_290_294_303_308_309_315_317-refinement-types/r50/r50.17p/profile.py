"""元の Lean モジュールの複製を計時し、同じ Lake のネイティブ用オブジェクトとリンクする。"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import resource
import shlex
import subprocess
import sys
from time import monotonic

UNIT = Path(__file__).resolve().parent
ROOT = UNIT.parents[3]
FORMAL = ROOT / "formal"
BUILD = FORMAL / ".lake/build"
TEMP = UNIT / ".profile"
SURFACE = "Benitoite/Release/Refinement/Surface/"

HELPERS = """import Lean.Util.Profile

private def r50part {α : Type} (label : String) (act : Unit → α) : α :=
  Lean.profileit label (Lean.Options.empty.setBool `profiler true
    |>.set `profiler.threshold (500 : Nat)) act

private def r50stage {α : Type} (label : String) (act : Unit → α) : α :=
  dbgTrace ("R50 begin " ++ label) fun _ =>
    let value := Lean.profileit label (Lean.Options.empty.setBool `profiler true
      |>.set `profiler.threshold (0 : Nat)) act
    dbgTrace ("R50 end " ++ label) fun _ => value

private def r50io {α : Type} (label : String) (act : IO α) : IO α := do
  IO.eprintln ("R50 begin " ++ label)
  let value ← Lean.profileitIO label (Lean.Options.empty.setBool `profiler true
    |>.set `profiler.threshold (0 : Nat)) act
  IO.eprintln ("R50 end " ++ label)
  return value
"""

LIMIT = """
@[extern "lean_internal_set_max_memory"]
private opaque r50Limit (bytes : USize) : BaseIO Unit

"""

# r50part は細かい処理の排他的な累計を、r50stage と r50io は開始と終了を記録する。
READ = [
    ("← IO.FS.readFile corpusFile", '← r50io "read.corpus" (IO.FS.readFile corpusFile)'),
    ("← IO.FS.readFile builtinFile", '← r50io "read.builtins" (IO.FS.readFile builtinFile)'),
    ("← IO.FS.readFile stdlibFile", '← r50io "read.stdlib" (IO.FS.readFile stdlibFile)'),
    ("(Json.parse corpusText)", '(r50stage "json.corpus" fun _ => Json.parse corpusText)'),
    ("(Json.parse builtinsText)", '(r50stage "json.builtins" fun _ => Json.parse builtinsText)'),
    ("(Json.parse stdlibText)", '(r50stage "json.stdlib" fun _ => Json.parse stdlibText)'),
    ("← V19.loadStandardDocument", '← r50io "read.catalog" V19.loadStandardDocument'),
]
EDITS = {
    "SurfaceCheck/Main": READ + [
        ("← doc.readInputs rawCorpus rawB rawS",
         '← r50stage "decode" fun _ => doc.readInputs rawCorpus rawB rawS'),
        ("← normalizeV19 doc.catalog input refs",
         '← r50stage "normalize" fun _ => normalizeV19 doc.catalog input refs'),
        ("← doc.materialize builtin refs normalized",
         '← r50stage "materialize" fun _ => doc.materialize builtin refs normalized'),
        ("| some n => prepareWithProofSteps input b s doc.operators n",
         '| some n => r50stage "prepare" fun _ => prepareWithProofSteps input b s doc.operators n'),
        ("IO.ofExcept (handlerObservations input prepared)",
         'IO.ofExcept (r50stage "handlers" fun _ => handlerObservations input prepared)'),
        ("← ProofQueries.digest corpus", '← r50io "digest.corpus" (ProofQueries.digest corpus)'),
        ("← ProofQueries.digest builtins", '← r50io "digest.builtins" (ProofQueries.digest builtins)'),
        ("← ProofQueries.digest stdlib", '← r50io "digest.stdlib" (ProofQueries.digest stdlib)'),
        ("| .ok scan => ProofQueries.report scan opts.multiplier",
         '| .ok scan => r50stage "scan.report" fun _ => ProofQueries.report scan opts.multiplier'),
        ("let (verdict, scan) := CertificateScan.observe q prepared.accept prepared.materials.program opts.multiplier",
         'let (verdict, scan) ← if (← IO.getEnv "R50_SCAN_FIRST") == some "1" then do\n'
         '    let p := prepared.materials.program\n'
         '    let scan := r50stage "scan.collect" fun _ => CertificateScan.collect q p opts.multiplier\n'
         '    let (input, program) := CertificateScan.comparisonInput q p opts.multiplier\n'
         '    pure (CheckAccept.checkProgramAccepted input prepared.accept program, scan)\n'
         '  else pure (CertificateScan.observe q prepared.accept prepared.materials.program opts.multiplier)'),
        ("ProofQueries.write opts.directory basis rows",
         'r50io "scan.write" (ProofQueries.write opts.directory basis rows)'),
        ("  try run args catch e =>", "  r50Limit (12288 * 1024 * 1024)\n"
         "  try\n    let code ← run args\n    Lean.displayCumulativeProfilingTimes\n"
         "    return code\n  catch e =>"),
    ],
    "SurfaceCheck/Batch": READ + [
        ("IO.ofExcept (doc.readInputs raw rawB rawS)",
         'IO.ofExcept (r50stage "decode" fun _ => doc.readInputs raw rawB rawS)'),
        ("let bodies := normalizeBodies p own", 'let bodies := r50stage "batch.bodies" fun _ => normalizeBodies p own'),
        ("← normalizeV19 doc.catalog input s",
         '← r50stage "normalize" fun _ => normalizeV19 doc.catalog input s'),
        ("← doc.materialize b s normalized",
         '← r50stage "materialize" fun _ => doc.materialize b s normalized'),
        ("| some n => prepareWithProofSteps normalized b s doc.operators n",
         '| some n => r50stage "prepare" fun _ => prepareWithProofSteps normalized b s doc.operators n'),
        ("  for (input, b, s) in rows do", '  for (input, b, s) in rows do\n'
         '    IO.eprintln s!"R50 input {input.group}/{input.name} excluded={!input.excluded.isEmpty}"'),
        ("(CheckDeclarations.checkDef bodyQ path d).mapError .typing",
         'r50part "batch.typing" fun _ => (CheckDeclarations.checkDef bodyQ path d).mapError .typing'),
        ("(CheckAccept.acceptDef p.accept n d).mapError (fun (key, reason) => .cover key reason)",
         'r50part "batch.required" fun _ =>\n'
         '        (CheckAccept.acceptDef p.accept n d).mapError (fun (key, reason) => .cover key reason)'),
        ("(CheckDeclarations.checkImpl q n path i.decl (m.methodViews n)).mapError .typing",
         'r50part "batch.typing" fun _ =>\n'
         '        (CheckDeclarations.checkImpl q n path i.decl (m.methodViews n)).mapError .typing'),
        ("(ScopeAccept.allOk i.methods fun (mn, mi) =>",
         'r50part "batch.required" fun _ => (ScopeAccept.allOk i.methods fun (mn, mi) =>'),
        ("let result ← IO.ofExcept (target.check p m 1 [])",
         'IO.eprintln s!"R50 target {target.kind} {target.name}"\n'
         '        let result ← IO.ofExcept (r50part "batch.target" fun _ => target.check p m 1 [])'),
        ("let stop ← IO.monoNanosNow", "Lean.displayCumulativeProfilingTimes\n  let stop ← IO.monoNanosNow"),
    ],
    "SurfaceCheck/All": [
        ("  try SurfaceCheck.Batch.run args catch e =>",
         "  r50Limit (12288 * 1024 * 1024)\n  try SurfaceCheck.Batch.run args catch e =>"),
    ],
    SURFACE + "CheckAccept": [
        ("match checkProgram q p with", 'match r50stage "program.typing" (fun _ => checkProgram q p) with'),
        ("match acceptProgram A q p with", 'match r50stage "program.required" (fun _ => acceptProgram A q p) with'),
        ("  unfold checkProgramAccepted at h",
         "  simp only [checkProgramAccepted, r50stage, dbgTrace, Lean.profileit] at h", 2),
    ],
    SURFACE + "CheckTables": [
        ("CheckDeclarations.checkDef {q with D := q.D.withView (p.functionViews n), proofSteps := q.functionSteps n} path d",
         'dbgTrace s!"R50 typing {n} {path}" fun _ =>\n'
         '      CheckDeclarations.checkDef {q with D := q.D.withView (p.functionViews n), proofSteps := q.functionSteps n} path d'),
        ("let ready := CheckPreparation.prepare q p",
         'let ready := r50stage "program.internal-table" fun _ => CheckPreparation.prepare q p'),
    ],
    SURFACE + "CertificateScan": [
        ("let ready := CheckPreparation.prepare q p",
         'let ready := r50stage "scan.internal-table" fun _ => CheckPreparation.prepare q p'),
        ("infer enabled certs rows C Γ Φ path term a e⟩",
         'r50part "scan.candidate" (fun _ => infer enabled certs rows C Γ Φ path term a e)⟩'),
        ("let source := {q with D := q.D.withView (p.functionViews name), proofSteps := q.functionSteps name}\n"
         "      result := append result (collectDefinition policy source (functionMultiplier q name multiplier) [0, i] d)",
         "let source := {q with D := q.D.withView (p.functionViews name), proofSteps := q.functionSteps name}\n"
         "      let body := r50stage s!\"scan.definition {name} {[0, i]}\" fun _ =>\n"
         "        collectDefinition policy source (functionMultiplier q name multiplier) [0, i] d\n"
         "      result := append result body"),
        ("(CheckAccept.checkProgramAccepted input A program, collect q p multiplier)",
         '(CheckAccept.checkProgramAccepted input A program,\n'
         '    r50stage "scan.collect" fun _ => collect q p multiplier)'),
    ],
    SURFACE + "CertificateDraftInfer": [
        ("let synth ← inferBlockExpectedFuel (4 * blockNodes body + 4) q certs rows [] C Γ Φ (some a) .tail path body a e",
         'let synth ← r50stage "scan.infer" fun _ =>\n'
         '    inferBlockExpectedFuel (4 * blockNodes body + 4) q certs rows [] C Γ Φ (some a) .tail path body a e', 2),
        ("return Closed.checkBlockAt q rows []", 'return r50stage "scan.draft-check" fun _ => Closed.checkBlockAt q rows []'),
        ("return Opened.checkBlockAt q rows []", 'return r50stage "scan.draft-check" fun _ => Opened.checkBlockAt q rows []'),
    ],
    SURFACE + "CheckInferCertificates": [
        ("let raw : ExchangeCertificate := match certs.logic path index with",
         'let raw : ExchangeCertificate := r50part "proof.construct" fun _ => match certs.logic path index with'),
        ("else (CheckPropositional.candidate Φ goal).getD closed",
         'else (dbgTrace s!"R50 search {path} index={index} premises={Φ.length}" fun _ =>\n'
         '              r50stage "proof.search" fun _ => CheckPropositional.candidate Φ goal).getD closed'),
        ("[logicProofAt, LogicCertificate.inContext, logicProof]",
         "[logicProofAt, LogicCertificate.inContext, logicProof, r50part, Lean.profileit]"),
    ],
    SURFACE + "CheckPropositional": [
        ("private def weight : NNF → Nat",
         "private def r50Disjunctions : NNF → Nat\n"
         "  | .and a b => r50Disjunctions a + r50Disjunctions b\n"
         "  | .or a b => 1 + r50Disjunctions a + r50Disjunctions b\n"
         "  | _ => 0\n\nprivate def weight : NNF → Nat"),
        ("  let premise := Pred.ofConjuncts (premises.flatMap Pred.conjuncts)",
         '  let premise := r50stage "proof.flatten" fun _ => Pred.ofConjuncts (premises.flatMap Pred.conjuncts)'),
        ("let keys := premise.linearKeys ++ goal.linearKeys",
         'let keys := r50stage "proof.keys" fun _ => premise.linearKeys ++ goal.linearKeys'),
        ("let nnf ← normalize keys (.and premise (.not goal)) false",
         'let nnf ← r50stage "proof.normalize" fun _ => normalize keys (.and premise (.not goal)) false'),
        ("let proof ← search (weight nnf + 1) [nnf] []",
         'let nodes := r50stage "proof.weight" fun _ => weight nnf\n'
         '  let proof ← r50stage s!"proof.split weight={nodes} or={r50Disjunctions nnf}" fun _ =>\n'
         '    search (nodes + 1) [nnf] []'),
        ("if certificate.check premises goal then",
         'if r50stage "proof.raw-check" (fun _ => certificate.check premises goal) then'),
    ],
    SURFACE + "CheckSubtyping": [
        ("  classify (checkAccounted limit c.actions (Pred.ofConjuncts Φ) goal c.certificate)",
         '  r50part "proof.replay" fun _ =>\n'
         '    classify (checkAccounted limit c.actions (Pred.ofConjuncts Φ) goal c.certificate)'),
        ("[result, ", "[result, r50part, Lean.profileit, ", 5),
        ("[check, result, ", "[check, result, r50part, Lean.profileit, "),
    ],
}


def instrument(module):
    source = (FORMAL / f"{module}.lean").read_text()
    lines = source.splitlines(keepends=True)
    end = max(i for i, line in enumerate(lines) if line.startswith("import ")) + 1
    extra = LIMIT if module in ("SurfaceCheck/Main", "SurfaceCheck/All") else ""
    source = "".join(lines[:end]) + HELPERS + extra + "".join(lines[end:])
    for old, new, *counts in EDITS[module]:
        count = counts[0] if counts else 1
        if source.count(old) != count:
            raise ValueError(f"{module}: expected {count} copies of {old!r}, saw {source.count(old)}")
        source = source.replace(old, new)
    return source


def build():
    TEMP.mkdir(exist_ok=True)
    for module in EDITS:
        path = TEMP / f"{module}.lean"
        c_path = path.with_suffix(".c")
        obj = path.with_suffix(".profile.o")
        source = instrument(module)
        if obj.is_file() and path.read_text() == source and obj.stat().st_mtime_ns >= path.stat().st_mtime_ns:
            print(f"reuse {module}", flush=True)
        else:
            compile_module(module, path, source, c_path, obj)
    binary_dir = TEMP / "bin"
    binary_dir.mkdir(exist_ok=True)
    for name in ("surfaceCheck", "surfaceCheckAll"):
        args = shlex.split((BUILD / "bin" / f"{name}.rsp").read_text())
        replacements = {str(BUILD / "ir" / f"{module}.c.o.export"): TEMP / f"{module}.profile.o"
                        for module in EDITS}
        result = subprocess.run(
            ["leanc", "-o", binary_dir / name, *(replacements.get(arg, arg) for arg in args)])
        if result.returncode != 0:
            raise RuntimeError(f"link {name} failed with status {result.returncode}")
    print("built surfaceCheck and surfaceCheckAll", flush=True)


def compile_module(module, path, source, c_path, obj):
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text(source)
    print(f"compile {module}", flush=True)
    setup = BUILD / "ir" / f"{module}.setup.json"
    subprocess.run(["lean", "-M", "12288", f"--setup={setup}", f"--root={TEMP}", "-c", c_path, path],
                   check=True)
    subprocess.run(["leanc", "-O3", "-DNDEBUG", "-c", c_path, "-o", obj], check=True)


def measure(args):
    folder = args.inputs.resolve()
    if args.entry == "surfaceCheck":
        if args.input is None:
            raise ValueError("surfaceCheck requires --input GROUP NAME")
    elif args.input is not None or args.scan_first:
        raise ValueError("--input and --scan-first apply to surfaceCheck only")
    results = TEMP / "measurements" / folder.name / args.tag
    results.mkdir(parents=True)
    log = results / "process.log"
    report = results / "report.json"
    output = results / "queries"
    command = [str(TEMP / "bin" / args.entry),
               *(str(folder / f"{key}.json") for key in ("corpus", "builtins", "stdlib"))]
    if args.entry == "surfaceCheck":
        command.extend(args.input)
    command.append(str(report))
    if args.entry == "surfaceCheck":
        command.extend(["--write-queries", str(output), "--proof-multiplier", "10"])
    command.extend(["--proof-steps", "100000"])

    started = monotonic()
    with log.open("wb", buffering=0) as handle, ThreadPoolExecutor(1) as worker:
        environment = dict(os.environ, R50_SCAN_FIRST="1" if args.scan_first else "0")
        process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                   env=environment)

        def copy_log():
            with process.stdout as lines:
                for line in lines:
                    if line.startswith(b"R50 "):
                        handle.write(f"{monotonic() - started:.6f} ".encode())
                    handle.write(line)

        copied = worker.submit(copy_log)
        try:
            code = process.wait(timeout=args.seconds)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            code = None
        copied.result()
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    if sys.platform != "darwin":
        rss *= 1024
    data = dict(tag=args.tag, seconds=round(monotonic() - started, 3), code=code,
                report=report.is_file(), maxRssBytes=rss)
    print(json.dumps(data), flush=True)
    (results / "measurement.json").write_text(json.dumps(data) + "\n")
    return 124 if code is None else code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("build")
    modes.add_parser("validate")
    run = modes.add_parser("run")
    run.add_argument("entry", choices=["surfaceCheck", "surfaceCheckAll"])
    run.add_argument("inputs", type=Path)
    run.add_argument("tag")
    run.add_argument("seconds", type=int, choices=range(1, 601), metavar="1..600")
    run.add_argument("--input", nargs=2)
    run.add_argument("--scan-first", action="store_true")
    args = parser.parse_args()
    if args.mode == "build":
        build()
    elif args.mode == "validate":
        for module in EDITS:
            instrument(module)
        print(f"{len(EDITS)} module sources validated")
    else:
        return measure(args)
    return 0


if __name__ == "__main__":
    sys.exit(main())
