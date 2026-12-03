from pathlib import Path
import subprocess, sys, json

root = Path(sys.argv[1])
benitoite = Path(sys.argv[2])
fixture = Path(__file__).parent
source = (fixture / "l05.bnt").read_text()
wat = (fixture / "l05.wat").read_text()
arg, ret = "x: Map[Integer, List[Box[Box[AliasA]]]]", "-> Map[Integer, List[Box[Box[AliasB]]]]"
single = "@external(\"wasm\", \"x.wasm\", \"scalar\")\nfunction scalar(x: Integer) -> Integer"
def change(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)
def duplicate(text, piece):
    return change(text, piece, piece + "\n" + piece)
cases = {
    "nested": (source, wat),
    "same-resource-header": (change(source, ret, ret.replace("AliasB", "SameResource")), wat),
    "different-use-id": (source, wat),
    "borrowed-result": (source, change(wat, "(type $ret-cell (own $cell-type))", "(type $ret-cell (borrow $cell-type))")),
    "owned-argument": (source, change(wat, "(type $arg-cell (borrow $cell-type))", "(type $arg-cell (own $cell-type))")),
    "truncated-path": (source, wat),
    "missing-use": (source, wat),
    "surplus-use": (change(source,single,single+" uses State"), wat),
    "duplicate-use": (source, wat),
    "unknown-type": (change(source, ret, ret.replace("AliasB", "Missing")), wat),
    "different-component": (change(source, ret, ret.replace("AliasB", "OtherComponent")), wat),
    "type-arguments": (change(source, ret, "-> Handle[Integer]"), wat),
    "type-arity": (change(source, "type Handle\n", "type Handle[T]\n"), wat),
    "duplicate-type": (duplicate(source, '@external("wasm", "x.wasm", "cell")\ntype Handle'), wat),
    "duplicate-function": (duplicate(source, single), wat),
    "missing-state": (change(source, " uses State", ""), wat),
    "extra-effect": (change(source, " uses State", " uses State, Console.Write"), wat),
    "pure-state": (change(source, single, single + " uses State"), wat),
    "path-bases": (change(source, single, single.replace("-> Integer", "-> Box[Scope.PathBases]")), wat),
}
expected = {
    "nested": [],
    "same-resource-header": [],
    "different-use-id": [],
    "borrowed-result": ["E1004"] * 3,
    "owned-argument": ["E1008"],
    "truncated-path": [],
    "missing-use": [],
    "surplus-use": ["E0812"],
    "duplicate-use": [],
    "unknown-type": ["E0301"],
    "different-component": ["E1009"],
    "type-arguments": ["E0410"],
    "type-arity": ["E0811"],
    "duplicate-type": ["E0305"],
    "duplicate-function": ["E0306"],
    "missing-state": ["E0816"],
    "extra-effect": ["E0812"],
    "pure-state": ["E0812"],
    "path-bases": ["E1010"],
}
assert cases.keys() == expected.keys()
for key, (src, component) in cases.items():
    p = root / "l05-rust" / key
    p.mkdir(parents=True, exist_ok=True)
    (p / "main.bnt").write_text(src)
    (p / "x.wat").write_text(component)
    (p / "y.wat").write_text(wat)
    subprocess.run([root / "wat-pack", p / "x.wat", p / "y.wat"], check=True, timeout=1200)
    r = subprocess.run([benitoite,"check","--diagnostics=json",p/"main.bnt"],capture_output=True,text=True,timeout=1200)
    (p/"rust.stdout").write_text(r.stdout)
    (p/"rust.stderr").write_text(r.stderr)
    diagnostics = [json.loads(line) for line in r.stderr.splitlines()]
    assert r.returncode == (2 if expected[key] else 0), (key, r.returncode, diagnostics)
    assert [row["code"] for row in diagnostics] == expected[key], (key, diagnostics)
    details = [(row["code"], row["message"], row["notes"][-1:]) for row in diagnostics]
    if key == "borrowed-result":
        assert all("function result cannot contain a `borrow` type" in row["notes"][-1]
                   for row in diagnostics)
    if key == "owned-argument":
        assert "requires `borrow`" in diagnostics[0]["notes"][-1]
        assert "own<cell>" in diagnostics[0]["notes"][-1]
    if key == "different-component":
        assert "y.wasm" in diagnostics[0]["notes"][-1]
        assert "x.wasm" in diagnostics[0]["notes"][-1]
    print(key, r.returncode, details)
