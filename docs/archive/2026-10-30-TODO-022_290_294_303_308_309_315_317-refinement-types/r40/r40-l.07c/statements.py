#!/usr/bin/env python3
"""B_WORK と主な定理の言明を、参照する言明・核の規則のソースも含めて照合する。"""
import hashlib
from pathlib import Path
import re
import subprocess

BASE = "9f0e911f46690bf20b8ea332eb26a11f127cea18"
ROOT = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"],
    cwd=Path(__file__).resolve().parent, text=True).strip())
PREFIX = "formal/Benitoite/Release/Refinement/"
FILES = ["MainStatements.lean", "MainTheorems.lean", "MainEffects.lean", "Typing.lean", "Semantics.lean", "Step.lean", "External.lean", "Surface/Rules.lean", "Surface/OpenSurface.lean"]
SELECTED = {
    "Surface/Theorems.lean": ["desugar_typed"],
    "Surface/PredicateSimulationForward.lean": ["StateRel.forward", "Setting.forward"],
    "Surface/PredicateSimulationBackward.lean": ["StateRel.backward", "Setting.backward"],
    "Surface/CheckAccept.lean": ["checkProgramAccepted_sound"],
    "Surface/Property1.lean": ["HasTypeQ.desugar"],
    "Surface/OpenSurfaceProperty1.lean": ["HasTypeQ.desugar"],
    "Surface/ScopedProof.lean": ["HasTypeQ.scoped_ranges"],
    "Surface/OpenSurfaceScoped.lean": ["HasTypeQ.scoped"],
    "Surface/CheckExprCallSound.lean": ["callDirectValues_step", "callExternal_step"],
    "Surface/CheckOpenExprCallSound.lean": ["callDirectValues_step", "callExternal_step"],
    "Surface/MethodRangeExamples.lean": ["call_typed"],
    "Surface/Monad2Examples.lean": ["generic_body"],
}


def original(name):
    return subprocess.check_output(["git", "show", f"{BASE}:{PREFIX}{name}"], cwd=ROOT)


def statement(data, name):
    text = data.decode()
    start = re.search(r"\btheorem " + re.escape(name) + r"\b", text).start()
    end = text.index(":=", start)
    return " ".join(text[start:end].split())


def main():
    for name in FILES:
        before = original(name)
        after = (ROOT / PREFIX / name).read_bytes()
        if before != after:
            raise SystemExit(f"FAIL whole-file {name}")
        print(f"SAME whole-file {name} sha256={hashlib.sha256(after).hexdigest()}")
    for name, names in SELECTED.items():
        before, after = original(name), (ROOT / PREFIX / name).read_bytes()
        for theorem in names:
            if statement(before, theorem) != statement(after, theorem):
                raise SystemExit(f"FAIL statement {name}:{theorem}")
            print(f"SAME statement {name}:{theorem}")
    print("PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound")


if __name__ == "__main__":
    main()
