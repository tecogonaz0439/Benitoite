"""C17 の定義・実装別の入口を Rust の応答器が受け付けることを確かめる。

基準版 8cfa96f43 の拒否は results.md に記録した。正規化後の照会の内容は
Lean が再計算して照合する。この台本では Rust の入口と対象の読取りを確かめる。
"""

from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def main(surface_check, answer_proof_queries):
    repo = Path(__file__).resolve().parents[4]
    sys.path.insert(0, str(repo / "formal/tests"))
    from certificate_scan_inputs import GROUP, write_inputs

    with TemporaryDirectory(prefix="r50-l11-entry-") as directory:
        root = Path(directory)
        write_inputs(root)
        documents = [root / f"{stem}.json" for stem in ("corpus", "builtins", "stdlib")]
        queries = root / "queries"
        subprocess.run(
            [
                surface_check, *documents, GROUP, "multi", root / "report.json",
                "--write-queries", queries, "--proof-multiplier", "10",
            ],
            check=True, capture_output=True, text=True, timeout=60,
        )
        original = json.loads((queries / "queries.json").read_bytes())
        response = root / "response.json"
        for mode, target, path in (
            ("definition", "fn:1", [0, 1]),
            ("implementation", "ProbeInt", [1, 0]),
        ):
            query = deepcopy(original)
            query["queryRows"] = [row for row in query["queryRows"] if row["path"][:2] == path]
            if len(query["queryRows"]) != 6:
                raise AssertionError(f"{mode}: expected six candidate queries")
            replies = []
            for entry in (
                original["basis"]["entry"],
                dict(mode=mode, target=target, variant="normalized"),
            ):
                query["basis"]["entry"] = entry
                request = root / "request.json"
                request.write_text(json.dumps(query) + "\n", encoding="utf-8")
                result = subprocess.run(
                    [answer_proof_queries, *documents, request, response],
                    capture_output=True, text=True, timeout=60,
                )
                if result.returncode != 0:
                    raise AssertionError((entry, result.returncode, result.stderr))
                answered = json.loads(response.read_bytes())
                if answered["basis"] != query["basis"] or len(answered["responses"]) != 6:
                    raise AssertionError(f"{mode}: entry response differs")
                replies.append(answered["responses"])
            if replies[0] != replies[1]:
                raise AssertionError(f"{mode}: the entry changed the answers to identical queries")
            print(f"{mode}: original and normalized entries exit=0 responses=6 each")


if __name__ == "__main__":
    main(*sys.argv[1:])
