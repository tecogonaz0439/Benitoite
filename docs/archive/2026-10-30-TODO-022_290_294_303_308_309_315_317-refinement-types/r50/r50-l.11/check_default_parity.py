"""保存済みの固定入力で親と現行の既定 surfaceCheckAll を比較する。"""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

REPO = Path(__file__).resolve().parents[4]
TESTS = REPO / "formal/tests"
KINDS = ("corpus", "builtins", "stdlib")
BASE = "8cfa96f4326542dfc0a6030a11f73c2702348afb"
FIXTURES = ("named", "batch2", "batch3", "batch4", "batch5", "extensible", "try")


def read(path):
    return json.loads(path.read_bytes())


def parent_entry(path):
    batch = subprocess.check_output(["git", "show", f"{BASE}:formal/SurfaceCheck/Batch.lean"], cwd=REPO, text=True)
    main = subprocess.check_output(["git", "show", f"{BASE}:formal/SurfaceCheck/All.lean"], cwd=REPO, text=True)
    assert main.startswith("import SurfaceCheck.Validation\n")
    path.write_text(batch + "\n" + main.removeprefix("import SurfaceCheck.Validation\n"), encoding="utf-8")


def run(command, docs, report):
    report.unlink(missing_ok=True)
    process = subprocess.run([*command, *docs, report], cwd=REPO / "formal",
                             capture_output=True, text=True, timeout=60)
    assert report.exists() and process.returncode in (0, 1, 2), (process.stdout, process.stderr)
    return process.returncode, read(report)


def legacy_outcome(row, error):
    fixed = dict(row)
    check = fixed.pop("check")
    if fixed["kind"] == "unconverted":
        assert check is None and fixed["reasons"] and fixed.pop("unconvertiblePrims") == []
        assert fixed["category"] == "unconverted"
        fixed["category"] = "outOfScope"
        return fixed
    if error is None:
        assert check == dict(status="accepted", phase="requiredCheck", code=None, location=None, reason=None)
    elif error["reason"].startswith("required check is not covered: "):
        detail = error["reason"].removeprefix("required check is not covered: ")
        index, encoded = detail.split(" ", 1)
        assert error["path"] == []
        assert check["status"] == "rejected" and check["phase"] == "requiredCheck"
        assert check["code"] == "E0519" and check["location"]["index"] == int(index)
        assert check["location"]["path"] and check["reason"] == json.loads(encoded)
    else:
        assert check == dict(status=error.get("kind", "rejected"), phase="typing", code=None,
                             location=dict(source=None, start=None, end=None, path=error["path"], index=None),
                             reason=error["reason"]), (error, check)
    if fixed.get("standardBody") is True:
        assert fixed.pop("unconvertiblePrims") == []
    fixed["q11Paths"] = fixed.pop("tailMatchPaths")
    if "tailMatchOriginalError" in fixed:
        fixed["q11OriginalError"] = fixed.pop("tailMatchOriginalError")
    if fixed["category"] == "tailMatchNormalized":
        fixed["category"] = "q11"
    return fixed


def compare(name, old_command, new_executable, docs, temp):
    old_exit, old = run(old_command, docs, temp / "parent.json")
    new_exit, new = run([new_executable], docs, temp / "current.json")
    assert old_exit == new_exit, (name, old_exit, new_exit)
    # 古い版や必須欄の欠落などで三文書を読めない場合は、元の理由まで照合する。
    if old_exit == 2 and "version" not in old:
        assert old["preparationErrors"] == new["preparationErrors"], (name, old, new)
        assert old["preparationErrors"], name
        print(f"{name}: exit=2 document rejection={old['preparationErrors']}", flush=True)
        return
    assert old["version"] == 1 and new["version"] == 2, (name, old, new)
    counts = dict(new["counts"])
    counts["q11"] = counts.pop("tailMatchNormalized")
    assert old["counts"] == counts, (name, old["counts"], counts)
    assert old["q11Agrees"] == new["tailMatchAgrees"], name
    for field in ("outcomes", "mismatchExamples"):
        assert len(old[field]) == len(new[field]), (name, field, len(old[field]), len(new[field]))
        for before, row in zip(old[field], new[field]):
            after = legacy_outcome(row, before.get("error"))
            assert before == after, (name, field, before, after)
    for field in ("inputs", "excludedInputs", "fullyCheckedInputs", "definitions", "implementations",
                  "standardBodies", "expectedTailMatch", "tailMatches", "replacements",
                  "nonUnitReplacements", "nonTopRanges", "unknownBuiltins", "unknownBuiltinInputs"):
        assert old[field] == new[field], (name, field, old[field], new[field])
    assert new["inputs"] > 0 and new["outcomes"], name
    print(f"{name}: exit={new_exit} inputs={new['inputs']} outcomes={len(new['outcomes'])} counts={counts}", flush=True)


def compare_inputs(executable):
    sys.path.insert(0, str(TESTS))
    from test_range_exchange import fixtures

    with TemporaryDirectory(prefix="r50-l11-parity-") as temporary:
        temp = Path(temporary)
        parent = temp / "Parent.lean"
        parent_entry(parent)
        cmd = ["lean", "-M", "12288", "--run", parent]
        for name in FIXTURES:
            fixture = TESTS / f"{name}-exchange"
            docs = [fixture / f"{kind}.json" for kind in KINDS]
            if name == "try":
                compare("try-v17", cmd, executable, docs, temp)
                docs[0] = fixture / "corpus19.json"
            compare(name, cmd, executable, docs, temp)
        data = fixtures()
        docs = [temp / f"range-{kind}.json" for kind in KINDS]
        for kind, file in zip(KINDS, docs):
            file.write_text(json.dumps(data[kind]) + "\n", encoding="utf-8")
        compare("range", cmd, executable, docs, temp)


def main(executable, lock_script):
    # Acquire the shared lock once. Each input's timeout starts inside the Lake environment.
    return subprocess.call([
        Path(lock_script).resolve(), "codex-r50", "env", sys.executable, "-B",
        Path(__file__).resolve(), "--inside-lake", Path(executable).resolve(),
    ], cwd=REPO)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--inside-lake"]:
        compare_inputs(Path(sys.argv[2]))
    else:
        sys.exit(main(*sys.argv[1:]))
