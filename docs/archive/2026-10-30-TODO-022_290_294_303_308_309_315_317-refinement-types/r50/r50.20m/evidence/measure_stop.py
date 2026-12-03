# 実際の子を小さな上限で起動し、止められることと記録を確かめる。引数: 入力 surfaceCheck 応答器 出力先 [method]
import json, shutil, sys
from pathlib import Path
sys.path.insert(0, str(Path.home() / "src/benitoite-m014/r50m/scripts/check"))
import formal_plan as fp
inputs, lean, solver, out = map(Path, sys.argv[1:5])
method = sys.argv[5] if len(sys.argv) > 5 else None
files = [inputs / f"{r}.json" for r in ("corpus", "builtins", "stdlib")]
shutil.rmtree(out, ignore_errors=True)
out.mkdir()
flags = ["--proof-multiplier", "10", "--proof-steps", "100000"]
mib = 1024**2
argv = [lean, *files, "golden", "testdata/packages/todo-handler", out / "report.json", "--write-queries", out / "q", *flags]
for limit in (64 * mib,):
    with (out / "lean-64.log").open("wb") as s:
        print("surfaceCheck", limit, fp._run_child(list(map(str, argv)), None, None, s, 600, limit, method=method))
with (out / "lean-ok.log").open("wb") as s:
    print("surfaceCheck", "8GiB", fp._run_child(list(map(str, argv)), None, None, s, 600, 8 * 1024**3, method=method))
index = json.loads((out / "q/index.json").read_text())
query = out / "q" / index["runs"][0]["rounds"][0]["queries"]["path"]
for limit in (64 * mib, 1024 * mib):
    with (out / f"answer-{limit // mib}.log").open("wb") as s:
        print("answer", limit, fp._run_child(list(map(str, [solver, *files, query, out / "r.json"])), None, None, s, 600,
                                             limit, method=method))
