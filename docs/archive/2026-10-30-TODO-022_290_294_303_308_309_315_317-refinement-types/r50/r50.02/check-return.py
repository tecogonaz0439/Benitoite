"""C11 の方式確認用。解析済み本体の値にある必須欄を検査する。"""

import json
import sys
from pathlib import Path


LEGACY_FIELDS = {
    "integer", "boolean", "other", "widths", "nonIntegerOther", "mayFail",
    "returnedInteger",
}
WIDTHS = {
    "Integer8", "Integer16", "Integer32", "UnsignedInteger16",
    "UnsignedInteger32", "UnsignedInteger64",
}


def require_fields(value, expected, name):
    if not isinstance(value, dict):
        raise ValueError(f"{name}: expected an object")
    missing = expected - value.keys()
    if missing:
        raise ValueError(f"{name}: missing {', '.join(sorted(missing))}")
    extra = value.keys() - expected
    if extra:
        raise ValueError(f"{name}: extra {', '.join(sorted(extra))}")


def require_flow_fields(value):
    require_fields(value, LEGACY_FIELDS | {"returnedWidths"}, "flow")
    for field in ("widths", "returnedWidths"):
        require_fields(value[field], WIDTHS, field)


def check_rejection(name, value, message):
    try:
        require_flow_fields(value)
    except ValueError as exc:
        assert str(exc) == message, (name, str(exc))
        print(f"{name}: rejected ({exc})")
        return
    raise AssertionError(f"{name}: accepted")


def main(observed):
    expected = json.loads(Path(__file__).with_name("return-expected.json").read_text())
    require_flow_fields(expected)
    print("C11 fixture: both required return fields and all six widths present")
    for field in ("returnedInteger", "returnedWidths"):
        missing = dict(expected)
        del missing[field]
        check_rejection(f"without {field}", missing, f"flow: missing {field}")
    partial = dict(expected, returnedWidths=dict(expected["returnedWidths"]))
    del partial["returnedWidths"]["UnsignedInteger64"]
    check_rejection("without return u64 width", partial,
                    "returnedWidths: missing UnsignedInteger64")

    body = json.loads(Path(observed).read_text())
    assert body["definition"] == ".returnMax" and body["coverage"] == "Prepared", body
    assert body["unsupported"] is False and body["candidates"] == [], body
    assert sum(item["form"] == "Return" for item in body["occurrences"]) == 1, body
    value = body["value"]
    check_rejection("baseline observation", value, "flow: missing returnedWidths")
    assert value == {field: expected[field] for field in LEGACY_FIELDS}, value
    print(".returnMax: baseline normal integer and all six widths are bottom")
    print("C11 fixture: return u64", expected["returnedWidths"]["UnsignedInteger64"])


if __name__ == "__main__":
    main(*sys.argv[1:])
