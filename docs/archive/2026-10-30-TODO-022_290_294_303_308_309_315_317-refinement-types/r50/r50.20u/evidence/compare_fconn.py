"""F-CONN の応答の文書を、新しい応答器で答え直してバイト単位で比べる。

使い方: python3 -I compare_fconn.py <answer_proof_queries> <fconn の merged> <出力先> <件数> [seed]
merged の program/response-R-K.json ごとに、同じ入力の exchange の三文書と program/queries-R/queries.json を渡す。
大きい順の 5 件と、残りから seed で選んだ件数を比べる。
"""
import hashlib, os, random, re, subprocess, sys, time
from pathlib import Path

answer, merged, out, count = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]), int(sys.argv[4])
seed = int(sys.argv[5]) if len(sys.argv) > 5 else 20261126
out.mkdir(parents=True, exist_ok=True)
files = sorted(p for p in merged.glob("surface-all-*/input-*/program/response-*.json"))
files.sort(key=lambda p: -p.stat().st_size)
chosen = files[:5] + random.Random(seed).sample(files[5:], min(count, len(files) - 5))
same = differ = 0
for n, path in enumerate(chosen):
    m = re.match(r"response-(\d+)-(\d+)\.json", path.name)
    queries = path.parent / f"queries-{m.group(1)}" / "queries.json"
    exchange = path.parent.parent / "exchange"
    target = out / f"r{n:03}.json"
    start = time.time()
    cmd = ["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=4G", "-p", "MemorySwapMax=0",
           answer, str(exchange / "corpus.json"), str(exchange / "builtins.json"), str(exchange / "stdlib.json"),
           str(queries), str(target)]
    result = subprocess.run(cmd, capture_output=True)
    elapsed = time.time() - start
    ok = result.returncode == 0 and target.read_bytes() == path.read_bytes()
    same += ok; differ += not ok
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{'same' if ok else 'DIFFER'}\t{path.relative_to(merged)}\t{path.stat().st_size}\t{digest}\t{elapsed:.2f}s\texit={result.returncode}", flush=True)
    target.unlink(missing_ok=True)
print(f"total {len(chosen)} same {same} differ {differ}")
