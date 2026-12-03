"""全件書き出しの最初の100件の見積もりと、全件の所要を測る。"""

import json, os, subprocess, sys, time
from pathlib import Path

root = Path.cwd()
mode, build, work = sys.argv[1:]
assert mode in {"sample", "full"}
work = Path(work).resolve()
work.mkdir(exist_ok=True)
output = work / ("export-" + mode)
assert not output.exists()
build = Path(build).resolve()
artifacts = [json.loads(line) for line in build.read_text().splitlines()]
exe, = [row["executable"] for row in artifacts if row["reason"] == "compiler-artifact"
        and row["target"]["name"] == "desugar_export" and row["executable"]]
args = [exe, "export_desugar_corpus", "--exact", "--ignored", "--nocapture"]
started = time.monotonic()
deadline = started + 1195
quantities = {}
with (work / f"export-{mode}.log").open("wb") as log:
    process = subprocess.Popen(args, cwd=root/"crates/benitoite",
                               env=dict(os.environ, BENITOITE_DESUGAR_DIFF_DIR=str(output)),
                               stdout=log, stderr=subprocess.STDOUT)
    try:
        while process.poll() is None:
            seconds = round(time.monotonic() - started, 2)
            if "goldenSeconds" not in quantities and (output/"random-0.bnt").is_file():
                quantities["goldenSeconds"] = seconds
            if "sampleSeconds" not in quantities and (output/"random-100.bnt").is_file():
                quantities["sampleSeconds"] = seconds - quantities["goldenSeconds"]
                quantities["predictedFullSeconds"] = quantities["goldenSeconds"] + 10 * quantities["sampleSeconds"]
                print(quantities, flush=True)
                if mode == "sample":
                    process.terminate()
                    break
            if time.monotonic() >= deadline:
                process.terminate()
                break
            time.sleep(0.5)
        code = process.wait(timeout=4)
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
quantities.update(mode=mode, code=code, seconds=round(time.monotonic()-started, 2),
                  seeds=len(list(output.glob("random-*.bnt"))))
(work / f"export-{mode}.json").write_text(json.dumps(quantities)+"\n")
print(quantities, flush=True)
raise SystemExit(code if code >= 0 else 128 - code)
