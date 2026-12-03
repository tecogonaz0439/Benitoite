"""R50-L.15: surfaceCheck の報告から時間の欄（名前が Nanos で終わる欄）を除き、キーを整列した JSON の SHA-256 を出す。
使い方: report_digest.py <名前> <旧の報告> <新の報告> [<名前> <旧の報告> <新の報告> ...]
各組について、名前・両側の SHA-256・一致を一行の JSON で出す。"""
import hashlib, json, sys
from pathlib import Path


def strip(x):
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items() if not k.endswith("Nanos")}
    if isinstance(x, list):
        return [strip(v) for v in x]
    return x


def digest(path):
    data = strip(json.loads(Path(path).read_text()))
    text = json.dumps(data, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(text.encode()).hexdigest()


args = sys.argv[1:]
if not args or len(args) % 3:
    raise SystemExit(__doc__)
for i in range(0, len(args), 3):
    name, old, new = args[i:i + 3]
    a, b = digest(old), digest(new)
    print(json.dumps({"name": name, "old": a, "new": b, "same": a == b}))
