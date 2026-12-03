"""二つの配布物で、一入力の静的比較と失敗の表示を検査する。"""

import argparse
import hashlib
import json
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[4]
SYSTEM_PATH = "/usr/bin:/bin:/usr/sbin:/sbin"
SYSTEM_ELF_ROOTS = ("/usr/lib", "/lib", "/usr/lib64", "/lib64")
SYSTEM_ELF_LIBRARIES = {
    "libc.so.6", "libm.so.6", "libdl.so.2", "libpthread.so.0",
    "librt.so.1", "libgcc_s.so.1", "libstdc++.so.6", "libatomic.so.1",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def command(args, env):
    print("$", *args, flush=True)
    result = subprocess.run(args, env=env, capture_output=True, text=True,
                            timeout=120, check=True)
    print(result.stdout, end="", flush=True)
    return result.stdout


def require_system_elf_path(value, label):
    path = Path(value)
    require(path.is_absolute(), f"non-absolute ELF {label}: {path}")
    resolved = path.resolve(strict=True)
    require(any(resolved.is_relative_to(root) for root in SYSTEM_ELF_ROOTS),
            f"non-system ELF {label}: {path} -> {resolved}")


def verify_elf_paths(headers, libraries):
    interpreters = re.findall(r"\[Requesting program interpreter: ([^\]\n]+)\]", headers)
    require(len(interpreters) == 1, "expected one ELF program interpreter")
    require_system_elf_path(interpreters[0], "interpreter")
    require("not found" not in libraries, "unresolved ELF dependency")
    for line in libraries.splitlines():
        if "=>" in line:
            library, value = line.split("=>", maxsplit=1)
            require(library.strip() in SYSTEM_ELF_LIBRARIES,
                    f"non-system ELF dependency: {line.strip()}")
            require_system_elf_path(value.split()[0], "dependency")
        elif line.lstrip().startswith("/"):
            require_system_elf_path(line.split()[0], "dependency")


def dependencies(lean, env):
    system = platform.system()
    command(["uname", "-smr"], env)
    command(["file", lean], env)
    if system == "Darwin":
        libraries = command(["otool", "-L", lean], env)
        for path in [line.split()[0] for line in libraries.splitlines()[1:] if line.strip()]:
            require(path.startswith(("/usr/lib/", "/System/Library/")),
                    f"non-system Mach-O dependency: {path}")
        load = subprocess.run(["otool", "-l", lean], env=env, capture_output=True,
                              text=True, timeout=120, check=True).stdout
        require("LC_RPATH" not in load, "Mach-O binary has LC_RPATH")
        for name in ("LC_BUILD_VERSION", "LC_VERSION_MIN_MACOSX"):
            if name in load:
                print("\n".join(load.split(name, maxsplit=1)[1].splitlines()[:6]))
        command(["sw_vers", "-productVersion"], env)
    elif system == "Linux":
        dynamic = command(["readelf", "-d", lean], env)
        require("(RPATH)" not in dynamic and "(RUNPATH)" not in dynamic,
                "ELF binary has RPATH/RUNPATH")
        headers = command(["readelf", "-l", lean], env)
        command(["readelf", "--version-info", lean], env)
        libraries = command(["ldd", lean], env)
        verify_elf_paths(headers, libraries)
    else:
        raise ValueError(f"unsupported distribution OS: {system}")


def invoke(bin_path, entry, env, label, expected, extra=()):
    result = subprocess.run([bin_path, "formal-check", entry, *extra], env=env,
                            capture_output=True, text=True, timeout=100)
    value = json.loads(result.stdout)
    actual = result.returncode, value["rust"]["status"], value["lean"]["status"]
    require(actual == expected, f"{label}: expected {expected}, saw {actual}: {value['lean']}")
    print(f"{label}: exit={actual[0]} rust={actual[1]} lean={actual[2]}", flush=True)
    return value, result.stderr


def wrapper(directory, lean, name, edit):
    path = directory / name
    # 子の引数を変えずに実読者を起動し、読者が破損・旧版を断ることを確かめる。
    path.write_text("#!" + sys.executable + "\n"
                    "from pathlib import Path\n"
                    "import json, os, sys\n"
                    + f"lean = {str(lean)!r}\n"
                    "path = Path(sys.argv[1])\n"
                    + edit + "\n"
                    "os.execv(lean, [lean, *sys.argv[1:]])\n", encoding="utf-8")
    path.chmod(0o700)
    return path


REJECT_EXCHANGE = """\
import hashlib, subprocess
original = path.read_bytes()
value = json.loads(original)
[definition] = value['inputs'][0]['definitions']
ret = definition['scope']['inScope']['surface']['body']['last']['expr']['returnE']
if ret['inner'] != 'unit':
    raise ValueError('expected a Unit return')
ret['inner'] = {'literal': {'value': {'string': {'value': 'bad'}}}}
changed = Path('type-negative.json')
changed.write_text(json.dumps(value))
result = subprocess.run([lean, str(changed), *sys.argv[2:]], check=False)
if result.returncode != 1:
    raise ValueError('real reader did not reject the changed program')
report = Path(sys.argv[6])
value = json.loads(report.read_bytes())
if 'RELAY_NEGATIVE_FOR_TEST' in os.environ:
    # CLI の伝播だけを確かめるため、テスト側で元文書の識別子を付ける。
    basis = value['proofExchange']['basis']
    if basis['corpusSha256'] != hashlib.sha256(changed.read_bytes()).hexdigest():
        raise ValueError('wrong basis for the changed program')
    basis['corpusSha256'] = hashlib.sha256(original).hexdigest()
    report.write_text(json.dumps(value))
sys.exit(result.returncode)
"""


def smoke(bin_source, lean_source, directory):
    env = {"PATH": SYSTEM_PATH, "TMPDIR": str(directory), "LC_ALL": "C"}
    for name in ("cargo", "rustc", "lake", "lean", "elan"):
        require(shutil.which(name, path=SYSTEM_PATH) is None, f"toolchain on PATH: {name}")
    require(shutil.which("sha256sum", path=SYSTEM_PATH) is not None, "sha256sum is absent")
    bin_path = directory / "benitoite"
    lean = directory / "surfaceCheck"
    shutil.copy2(bin_source, bin_path)
    shutil.copy2(lean_source, lean)
    small = directory / "accepted.bnt"
    small.write_text("function main() -> Unit\n  return ()\nend function\n", encoding="utf-8")
    bad = directory / "rejected.bnt"
    bad.write_text('function main() -> Unit\n  return "bad"\nend function\n', encoding="utf-8")
    value, _ = invoke(bin_path, small, env, "accepted", (0, "accepted", "accepted"))
    require(value["lean"]["detail"]["result"] == {"ok": True} and
            value["proof"]["rounds"] == [], "missing strict acceptance of the closed fixture")
    proof = directory / "proof.bnt"
    fixture = ROOT / "crates/benitoite/tests/desugar_export/connection-proof.bnt"
    proof.write_text(fixture.read_text(encoding="utf-8") + "\nfunction main() -> Unit\n  return ()\nend function\n",
                     encoding="utf-8")
    value, _ = invoke(bin_path, proof, env, "rechecked", (0, "accepted", "accepted"))
    [round_one] = value["proof"]["rounds"]
    checked = value["lean"]["detail"]
    require(checked["result"] == {"ok": True} and checked["proofExchange"]["stage"] == "rechecked"
            and round_one["queryCount"] == round_one["responseCount"] == 6,
            "missing successful certificate recheck")
    no_programs = directory / "no-programs"
    no_programs.mkdir()
    value, _ = invoke(bin_path, proof, dict(env, PATH=str(no_programs)), "missing-sha256sum",
                      (1, "accepted", "environmentFailure"))
    require("sha256sum" in value["lean"]["reason"] and value["proof"]["rounds"] == [],
            "missing external command failure")
    value, stderr = invoke(bin_path, bad, env, "rust-rejected", (2, "rejected", "notRun"))
    require("E0401" in stderr and "rejected.bnt:2:" in stderr and
            value["proof"]["rounds"] == [], "missing diagnostic position or Lean ran")
    value, _ = invoke(bin_path, ROOT / "crates/benitoite/testdata/concurrency/c12-group-join-await.bnt",
                      env, "outside", (1, "accepted", "notRun"))
    scope = value["lean"]["detail"]
    require(scope["source"] == "rust" and scope["scope"] == "outside"
            and "TaskGroup.open" in scope["names"], "missing Rust outside result")
    held = directory / "surfaceCheck.held"
    lean.rename(held)
    invoke(bin_path, small, env, "missing", (1, "accepted", "leanExecutableMissing"))
    held.rename(lean)
    stale = wrapper(directory, lean, "stale-corpus", "value = json.loads(path.read_bytes())\n"
                    "value['version'] = 18\npath.write_text(json.dumps(value))")
    value, _ = invoke(bin_path, small, env, "stale-corpus", (1, "accepted", "versionMismatch"),
                      ("--lean-bin", stale))
    require("unsupported corpus exchange version: 18; regenerate with version 19"
            in value["lean"]["reason"], "missing actual reader version diagnostic")
    broken = wrapper(directory, lean, "broken-corpus", "path.write_bytes(b'{')")
    value, _ = invoke(bin_path, small, env, "broken-corpus", (1, "accepted", "preparationFailed"),
                      ("--lean-bin", broken))
    require("surfaceCheck:" in value["lean"]["reason"], "missing reader preparation error")
    wrong_type = wrapper(directory, lean, "wrong-type", REJECT_EXCHANGE)
    value, _ = invoke(bin_path, small, env, "changed-basis", (1, "accepted", "toolFailure"),
                      ("--lean-bin", wrong_type))
    require(value["lean"]["reason"] == "proof basis differs", "missing basis rejection")
    value, _ = invoke(bin_path, small, dict(env, RELAY_NEGATIVE_FOR_TEST="1"), "lean-rejected",
                      (1, "accepted", "rejected"), ("--lean-bin", wrong_type))
    require(value["lean"]["detail"]["result"] == {
        "ok": False, "error": {"path": [0, 0, 1], "reason": "type or certificate check failed"},
    }, "missing strict rejection reason or position")
    no_report = directory / "no-report"
    no_report.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
    no_report.chmod(0o700)
    invoke(bin_path, small, env, "no-report", (1, "accepted", "toolFailure"),
           ("--lean-bin", no_report))
    slow = directory / "slow"
    slow.write_text("#!/bin/sh\nexec sleep 120\n", encoding="utf-8")
    slow.chmod(0o700)
    value, _ = invoke(bin_path, small, env, "stopped", (1, "accepted", "stopped"),
                      ("--lean-bin", slow))
    require("exceeded 60 seconds" in value["lean"]["reason"], "missing timeout reason")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("benitoite", type=Path)
    parser.add_argument("surfaceCheck", type=Path)
    args = parser.parse_args()
    paths = args.benitoite.resolve(strict=True), args.surfaceCheck.resolve(strict=True)
    for path in paths:
        digest = hashlib.sha256()
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
        print(f"{path.name}: {path.stat().st_size} bytes, SHA-256 {digest.hexdigest()}", flush=True)
    dependencies(paths[1], {"PATH": SYSTEM_PATH, "LC_ALL": "C"})
    with tempfile.TemporaryDirectory(prefix="r50.21-distribution-") as directory:
        smoke(*paths, Path(directory))


if __name__ == "__main__":
    main()
