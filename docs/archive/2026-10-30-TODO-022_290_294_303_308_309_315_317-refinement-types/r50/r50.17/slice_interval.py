"""旧 manifest の負例の各系統を含む局所の区間資料を作る。"""

import json
from pathlib import Path
import re
import shutil
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts/check"))
from interval_artifacts import input_rows

PROGRAMS = {
    "testdata/acceptance/adt_list_sum.bnt",
    "testdata/acceptance/count_lines_missing.bnt",
    "testdata/acceptance/count_lines_ok.bnt",
    "testdata/acceptance/deep_tail_recursion.bnt",
    "testdata/eval/int_overflow_add.bnt",
    "testdata/eval/range-selection-waits.bnt",
    "testdata/eval/tester-outside-refinement.bnt",
    "testdata/warnings/c11-arithmetic.bnt",
}


def header(path):
    with path.open("rb") as stream:
        text = stream.read(4096)
        match = re.search(rb'"inputs"\s*:\s*\[', text)
        assert match, path
        stream.seek(-min(4096, path.stat().st_size), 2)
        suffix = stream.read()
    after = suffix.rindex(b'],"kind":')
    return json.loads(text[:match.start()] + b'"inputs":[]' + suffix[after + 1:])


def select(path, keys):
    rows = {}
    for row in input_rows(path):
        name = row["input"] if "input" in row else row["name"]
        name = name.removeprefix("golden:")
        if name in keys:
            assert name not in rows, name
            rows[name] = row
        if rows.keys() == keys:
            return list(rows.values())
    raise ValueError(f"incomplete sample for {path.name}: {keys - rows.keys()}")


def write(path, document):
    path.write_text(json.dumps(document, ensure_ascii=False) + "\n", encoding="utf-8")


def main(full, independent, supplemental, destination):
    destination.mkdir()
    for stem, source, keys in (("named-programs", full, PROGRAMS),
                               ("independent-program", independent, {"independent-program"})):
        folder = destination / f"{stem}-interval"
        folder.mkdir()
        for path in sorted((source / folder.name).glob("*.json")):
            write(folder / path.name, dict(header(path), inputs=select(path, keys)))
        original = select(source / f"{stem}-corpus.json", keys)
        write(destination / f"{stem}-corpus.json",
              dict(version=19, inputs=[dict(group=r["group"], name=r["name"]) for r in original]))
    for relative in ("range-sources", "range-budget", "coverage-source", "interval"):
        shutil.copytree(supplemental / relative, destination / relative)
    batch = Path("batch3/g2")
    (destination / batch).mkdir(parents=True)
    for role in ("corpus", "builtins", "stdlib", "coverage", "coverage-program"):
        name = batch / f"{role}.json"
        shutil.copyfile(supplemental / name, destination / name)


if __name__ == "__main__":
    main(*(Path(arg) for arg in sys.argv[1:]))
