# 台本の段の上限: script_driver.py を台本の段と同じ上限の起動（_run_child）で走らせる。引数: 入力 surfaceCheck 応答器
import sys
from pathlib import Path
sys.path.insert(0, str(Path.home() / "src/benitoite-m014/r50m/scripts/check"))
import formal_plan as fp
inputs, lean, solver = sys.argv[1:4]
here = Path(__file__).resolve().parent
mib = 1024**2
for limit in (fp._MEMORY_LIMITS["script"]["value"], 1024 * mib, 256 * mib):
    log = here / f"script-stage-{limit // mib}.log"
    with log.open("wb") as stream:
        result = fp._run_child([sys.executable, "-B", str(here / "script_driver.py"), inputs, lean, solver,
                                str(here / f"script-out-{limit // mib}")], None, None, stream, 600, limit)
    print(limit, result, flush=True)
    print("  log:", " | ".join(line for line in log.read_text(errors="replace").splitlines() if line.strip())[-400:])
