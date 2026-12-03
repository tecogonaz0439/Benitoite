# 全比較の束から一入力の三文書を切り出す（formal_plan の _selected_exchange と同じ選び方）。
import sys
from pathlib import Path
sys.path.insert(0, str(Path.home() / "src/benitoite-m014/r50m/scripts/check"))
import formal_plan as fp
bundle, out, pattern = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
files = [bundle / f"named-programs-{role}.json" for role in ("corpus", "builtins", "stdlib")]
config = dict(exchangeVersions=fp._DOCUMENT_VERSIONS)
documents, indexes = fp._exchange_inputs(files, config)
keys = [k for k in indexes[0] if pattern in k[1]]
print("matches", keys[:10])
key = keys[0]
out.mkdir(parents=True, exist_ok=True)
for path, document in zip([out / f"{r}.json" for r in ("corpus", "builtins", "stdlib")],
                          fp._selected_exchange(documents, indexes, key)):
    fp._write(path, document)
print("selected", key)
