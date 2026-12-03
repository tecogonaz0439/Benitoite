"""R50.17 の応答器の深さと初回照会の時間を測る。"""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
from time import monotonic


def read(path):
    return json.loads(path.read_bytes())


def write(path, value):
    path.write_text(json.dumps(value, separators=(",", ":")) + "\n", encoding="utf-8")


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def depth(executable, source, queries, output):
    # 実際に収集した照会を一つ選び、応答器が参照しない核本体だけを差し替える。
    names = ("corpus", "builtins", "stdlib")
    files = [source / f"{name}.json" for name in names]
    fixture = read(files[0])
    [item] = fixture["inputs"]
    definition = next(d["scope"]["inScope"] for d in item["definitions"] if "inScope" in d["scope"])
    question = read(queries)
    question["queryRows"] = [question["queryRows"][0]]
    assert question["queryRows"][0]["dependsOn"] == []
    for containers, expected in ((255, 0), (257, 1)):
        dest = output / str(containers)
        dest.mkdir()
        # 6 個の外側容器は corpus, inputs, 入力, definitions, 定義, scope。
        # inScope を含めて深さは 7 になり、core の値がこの直下にある。
        body = None
        for _ in range(containers - 7):
            body = [body]
        definition["core"] = body
        corpus = dest / "corpus.json"
        write(corpus, fixture)
        question["basis"]["corpusSha256"] = sha256(corpus)
        query, answer = dest / "queries.json", dest / "responses.json"
        write(query, question)
        result = subprocess.run([executable, corpus, *files[1:], query, answer],
                                capture_output=True, timeout=60, text=True)
        assert result.returncode == expected, (containers, result.returncode, result.stderr)
        if expected == 0:
            [row] = read(answer)["responses"]
            assert row["status"] == "proved", row
            print(f"{containers} containers: exit 0; proved")
        else:
            reason = "answer_proof_queries: corpus: JSON nesting exceeds 256 containers at byte "
            assert result.stderr.startswith(reason) and not answer.exists(), result.stderr
            print(f"{containers} containers: exit 1; {result.stderr.strip()}")


def measure(executable, source, output):
    files = [source / f"{name}.json" for name in ("corpus", "builtins", "stdlib")]
    [item] = read(files[0])["inputs"]
    report = output / "report.json"
    args = [executable, *files, item["group"], item["name"], report, "--write-queries", output / "queries",
            "--proof-multiplier", "10", "--proof-steps", "100000"]
    started = monotonic()
    with (output / "process.log").open("wb") as log:
        try:
            code, timed_out = subprocess.run(args, stdout=log, stderr=subprocess.STDOUT, timeout=600).returncode, False
        except subprocess.TimeoutExpired:
            code, timed_out = None, True
    result = dict(input=item["name"], code=code, timedOut=timed_out, wallSeconds=round(monotonic()-started, 3),
                  inputs=[dict(bytes=path.stat().st_size, sha256=sha256(path)) for path in files],
                  report=report.is_file(), queries=(output / "queries/index.json").is_file())
    write(output / "measurement.json", result)
    print(result)
    return int(timed_out or code != 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("depth", "measure"):
        command = commands.add_parser(name)
        for argument in ("executable", "source", "output"):
            command.add_argument(argument, type=Path)
        if name == "depth":
            command.add_argument("queries", type=Path)
    args = parser.parse_args()
    args.output.mkdir()
    if args.command == "depth":
        depth(args.executable, args.source, args.queries, args.output)
        return 0
    return measure(args.executable, args.source, args.output)


if __name__ == "__main__":
    raise SystemExit(main())
