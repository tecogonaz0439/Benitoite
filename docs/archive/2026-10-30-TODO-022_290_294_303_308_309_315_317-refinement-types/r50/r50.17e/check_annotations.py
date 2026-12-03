"""末尾の match と shadow の注釈を壊し、Lean の未変換入口で拒否を確かめる。"""

from copy import deepcopy
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "formal/tests"))
from test_result_annotations import at, body, run


STRING = {"base": {"name": "String"}}
CASES = (
    ("tail-match-result", ("last", "expr", "matchE", "ret"),
     STRING, {"refined": {"base": STRING, "predicate": "falsity"}}),
    ("shadow-binding", ("bind", "ty", "refined", "predicate", "eq", "right", "add",
                        "right", "integer", "value"), 1, 2),
)


def check(executable, exports, work):
    corpus, *tables = [exports / f"annotation-rejections-{role}.json"
                      for role in ("corpus", "builtins", "stdlib")]
    document = json.loads(corpus.read_bytes())
    for name, path, original, bad in CASES:
        changed = deepcopy(document)
        parent = at(body(changed, name), path[:-1])
        assert parent[path[-1]] == original, (name, parent)
        run(executable, corpus, tables, name, work / f"{name}-original.json", 0)

        parent[path[-1]] = bad
        modified = work / f"{name}-corpus.json"
        modified.write_text(json.dumps(changed, ensure_ascii=False), encoding="utf-8")
        run(executable, modified, tables, name, work / f"{name}-rejected.json", 1)
        print(f"{name}: 原本を受理 (0)、注釈だけを変えた対照を拒否 (1, type or certificate check failed)")


if __name__ == "__main__":
    with TemporaryDirectory(prefix="r50.17e-annotations-") as work:
        check(Path(sys.argv[1]), Path(sys.argv[2]), Path(work))
