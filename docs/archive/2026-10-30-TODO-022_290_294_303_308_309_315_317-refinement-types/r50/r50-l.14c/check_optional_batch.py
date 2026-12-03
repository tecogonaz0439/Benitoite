"""任意の照会で停止した未変換入口の応答を、バッチ入口で読み直す。"""

from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path("tests").resolve()))
from test_proof_recheck import bundle, fixtures, invoke, read, unproved, write


def main(destination, baseline):
    destination.mkdir()
    fixtures(destination)
    name = "optional-branch"
    files = [destination / (role + ".json") for role in ("corpus", "builtins", "stdlib")]
    for file in files:
        document = read(file)
        [program] = [item for item in document["inputs"] if item["name"] == name]
        document["inputs"] = [program]
        if file == files[0]:
            document["annotations"] = {"tailMatch": [0, 0]}
        write(file, document)

    _, old_result, _, _ = invoke(baseline, destination, name, "old-initial", 0, multiplier=1)
    assert not old_result["ok"] and old_result["error"]["reason"] == "proof accounting stopped"
    executable = Path(".lake/build/bin/surfaceCheck").resolve()
    _, result, directory, _ = invoke(executable, destination, name, "new-initial", 0, multiplier=1)
    assert result == {"ok": True}
    queries = read(directory / "queries.json")
    assert len(queries["queryRows"]) == 12
    stops = [dict(unproved(row), status="stopped", reason="comparisonStepsExhausted", usedOperations=1)
             for row in queries["queryRows"]]
    index = bundle(destination / "original-answers", [(queries, stops)])

    report = destination / "batch.json"
    subprocess.run([executable.with_name("surfaceCheckAll"), *files, report,
                    "--read-answers", index, "--write-queries", destination / "batch-queries",
                    "--write-certificates", destination / "batch-certificates",
                    "--proof-multiplier", "1", "--proof-steps", "100000"], check=True, timeout=60)
    data = read(report)
    [target] = data["outcomes"]
    assert target["category"] == "matched" and target["check"]["status"] == "accepted"
    exchange = target["proofExchange"]
    assert exchange["stage"] == "rechecked" and exchange["nextRound"] is None
    assert exchange["responses"] == [] and exchange["rejectedCertificates"] == []
    print("batch: one matched target; rechecked after reading 12 original optional stops")


if __name__ == "__main__":
    main(*(Path(argument).resolve() for argument in sys.argv[1:]))
