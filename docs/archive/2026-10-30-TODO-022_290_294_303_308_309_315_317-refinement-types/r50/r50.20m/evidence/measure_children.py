# 実際の子（surfaceCheck と応答器）の最大常駐量を、/usr/bin/time と _run_child の ru_maxrss で比べる。
# 引数: 入力の置き場 surfaceCheck answer_proof_queries 出力先
import json, re, shutil, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path.home() / "src/benitoite-m014/r50m/scripts/check"))
import formal_plan as fp
inputs, lean, solver, out = map(Path, sys.argv[1:5])
files = [inputs / f"{r}.json" for r in ("corpus", "builtins", "stdlib")]
group, name = "golden", "testdata/packages/todo-handler"
shutil.rmtree(out, ignore_errors=True)
out.mkdir()
flags = ["--proof-multiplier", "10", "--proof-steps", "100000"]

def queries_cmd(tag):
    return [lean, *files, group, name, out / f"report-{tag}.json", "--write-queries", out / f"queries-{tag}", *flags]

def time_v(argv, tag):
    log = out / f"time-{tag}.log"
    with log.open("wb") as stream:
        flag = "-l" if sys.platform == "darwin" else "-v"
        code = subprocess.run(["/usr/bin/time", flag, *map(str, argv)], stdout=stream, stderr=subprocess.STDOUT).returncode
    text = log.read_text(errors="replace")
    if sys.platform == "darwin":
        # macOS の time -l は最大常駐量をバイトで出す。
        return code, int(re.search(r"(\d+)\s+maximum resident set size", text).group(1))
    return code, int(re.search(r"Maximum resident set size \(kbytes\): (\d+)", text).group(1)) * 1024

def child(argv, tag, limit):
    with (out / f"child-{tag}.log").open("wb") as stream:
        status, peak, stop = fp._run_child(list(map(str, argv)), None, None, stream, 600, limit)
    return status, peak, stop

rows = []
lean_limit, answer_limit = fp._MEMORY_LIMITS["lean"]["value"], fp._MEMORY_LIMITS["answerer"]["value"]
for mode, limit in (("time", None), ("bare", None), ("limited", lean_limit)):
    tag = f"lean-{mode}"
    argv = queries_cmd(tag)
    result = time_v(argv, tag) if mode == "time" else child(argv, tag, limit)
    rows.append(("surfaceCheck round 0", mode, limit, result))
index = json.loads((out / "queries-lean-time/index.json").read_text())
qref = index["runs"][0]["rounds"][0]["queries"]["path"]
query = out / "queries-lean-time" / qref
for mode, limit in (("time", None), ("bare", None), ("limited", answer_limit)):
    tag = f"answer-{mode}"
    argv = [solver, *files, query, out / f"response-{tag}.json"]
    result = time_v(argv, tag) if mode == "time" else child(argv, tag, limit)
    rows.append(("answer_proof_queries", mode, limit, result))
for row in rows:
    print("\t".join(map(str, row)))
