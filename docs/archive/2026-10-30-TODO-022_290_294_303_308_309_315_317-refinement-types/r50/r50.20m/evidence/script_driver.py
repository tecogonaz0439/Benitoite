# 台本の段の代わり: 実際の surfaceCheck を formal_plan の _execute（中の上限つきの起動）で、応答器を
# subprocess（台本がそのまま起動する形）で起動する。引数: 入力 surfaceCheck 応答器 出力先
import json, shutil, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path.home() / "src/benitoite-m014/r50m/scripts/check"))
import formal_plan as fp
inputs, lean, solver, out = map(Path, sys.argv[1:5])
files = [inputs / f"{r}.json" for r in ("corpus", "builtins", "stdlib")]
shutil.rmtree(out, ignore_errors=True)
out.mkdir()
children = []
status = fp._execute(out, dict(group="golden", input="todo-handler"),
                     [lean, *files, "golden", "testdata/packages/todo-handler", out / "report.json",
                      "--write-queries", out / "q", "--proof-multiplier", "10", "--proof-steps", "100000"],
                     600, children)
print("surfaceCheck", dict(status), status.memory_stop, flush=True)
index = json.loads((out / "q/index.json").read_text())
query = out / "q" / index["runs"][0]["rounds"][0]["queries"]["path"]
answer = subprocess.run([str(solver), *map(str, files), str(query), str(out / "r.json")])
print("answer exit", answer.returncode, flush=True)
sys.exit(answer.returncode)
