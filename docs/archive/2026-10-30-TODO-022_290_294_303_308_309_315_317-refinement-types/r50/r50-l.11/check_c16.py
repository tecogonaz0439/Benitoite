"""C16 の既存の照合器に分類固定の対と欠落の対を渡す。"""

from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(REPO / "scripts/check"))
from formal_plan import _rows


def comparisons():
    accepted = dict(status="accepted", phase="requiredCheck", code=None, location=None, reason=None)
    location = dict(source=None, start=None, end=None, path=[0, 0, 1, 1], index=None)
    refused = dict(status="rejected", phase="typing", code=None, location=location,
                   reason="type is not included in the expected type")
    for category, check, prims in [
        ("outOfScope", accepted, ["fixture.opaque"]),
        ("lazyRestriction", refused, []),
    ]:
        key = dict(group="fixture", input=category, kind="definition", name="fn:0")
        outside = dict(status="outOfScope", code=None, location=None)
        record = dict(category=category, check=check, unconvertiblePrims=prims)
        expected = dict(key=key, batch=record, rust=outside, lean=outside,
                        comparison="notComparable", reason="fixture observation boundary")
        unit = dict(rowKeys=[key], expected=[expected])
        row = dict(expected, witnesses=["report.json"],
                   rust=dict(outside, detail="fixed fixture"), lean=dict(outside, detail="fixed fixture"))
        changes = [
            ("new rejection" if category == "outOfScope" else "unknown",
             refused if category == "outOfScope" else dict(refused, status="unknown", reason="steps exhausted"),
             "unexpected batch"),
            ("changed reason", dict(check, reason="different reason"), "unexpected batch"),
            ("changed position", dict(check, location=dict(location, path=[0, 0, 1, 2])), "unexpected batch"),
            ("changed code", dict(check, code="E0519"), "unexpected batch"),
            ("missing check", None, "missing batch check"),
        ]
        yield category, "fixed", unit, [row], 0, ""
        for label, value, reason in changes:
            observed = deepcopy(row)
            observed["batch"]["check"] = value
            yield category, label, unit, [observed], 1, reason
        missing = deepcopy(row)
        del missing["batch"]["check"]
        yield category, "missing field", unit, [missing], 1, "batch: invalid fields"
        yield category, "missing outcome", unit, [], 1, "part has zero rows"
        other = dict(key, name="fn:1")
        matched = dict(key=other, batch=None, comparison="matched", reason=None, witnesses=["report.json"],
                       rust=dict(status="accepted", code=None, location=None, detail=None),
                       lean=dict(status="accepted", code=None, location=None, detail=None))
        both = dict(unit, rowKeys=[key, other])
        yield category, "missing outcome with another row present", both, [matched], 1, "row keys differ"


def main():
    for category, name, unit, rows, status, reason in comparisons():
        process = subprocess.run(
            [sys.executable, "-B", __file__, "--compare"],
            input=json.dumps(dict(unit=unit, rows=rows)), capture_output=True, text=True, timeout=15,
        )
        assert process.returncode == status and reason in process.stderr, (category, name, process)
        print(f"C16 {category} {name}: exit {status}")


if __name__ == "__main__":
    if sys.argv[1:] == ["--compare"]:
        fixture = json.load(sys.stdin)
        try:
            _rows(fixture["unit"], fixture["rows"], {"report.json": {}})
        except ValueError as error:
            print(error, file=sys.stderr)
            sys.exit(1)
    else:
        main()
