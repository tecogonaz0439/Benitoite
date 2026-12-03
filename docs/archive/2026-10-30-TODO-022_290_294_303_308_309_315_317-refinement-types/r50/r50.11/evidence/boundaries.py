from pathlib import Path
import hashlib
import json
import sys

from certificate_scan_inputs import (
    CATALOG, base, fn, header, integer, int_ty, last, ret, row, tag,
)

target = Path(sys.argv[1])
catalog = {"revision": 1, "profile": "default",
           "digest": hashlib.sha256(CATALOG.read_bytes()).hexdigest()}
cases = [("depth-100", 100), ("depth-101", 101),
         ("nodes-100000", 100000), ("nodes-100001", 100001)]
for key, count in cases:
    output = target / key
    output.mkdir(parents=True, exist_ok=True)
    source_decls, component_types = [], []
    data_infos, data_decls, records = [], [], []
    if key.startswith("depth"):
        result = int_ty
        rust_type, wasm_type = "Integer", "s64"
        for index in range(1, count):
            result = tag("list", elem=result)
            alias = f"Depth{index}"
            wasm_alias = f"$a{index}"
            source_decls.append(f"type {alias} = List[{rust_type}]")
            component_types.append(f"(type {wasm_alias} (list {wasm_type}))")
            rust_type, wasm_type = alias, wasm_alias
    else:
        def record(name, export, fields):
            lean_fields = [field[0] for field in fields]
            rust_fields = [f"  {label}: {ty}" for label, ty, _ in fields]
            wasm_fields = [f'(field "{label}" {ty})' for label, _, ty in fields]
            source_decls.extend([f"record {name}", *rust_fields, "end record"])
            component_types.extend([
                f"(type ${name} (record {' '.join(wasm_fields)}))",
                f'(export $e{name} "{export}" (type ${name}))',
            ])
            lean_types = [int_ty if ty == "Integer" else tag("data", name=ty, args=[])
                          for _, ty, _ in fields]
            info = dict(builtin="ordinary", package="root", name=name,
                        typeName=name, isRecord=True, extensible=False)
            data_infos.append(dict(**info, constructors=[[name, name]]))
            data_decls.append(dict(**info, ntys=0, ctors=[
                dict(name=name, constructorName=name, fields=lean_fields, args=lean_types)
            ], variances=[], requirements=[], publicBoundary=[]))
            records.append(dict(constructor=name, data=name, ntys=0,
                                fields=list(zip(lean_fields, lean_types))))
            return name, f"$e{name}"

        rust_type, wasm_type = "Integer", "s64"
        weight = 1
        for name in ["Leaf", "Branch", "Grove", "Forest"]:
            rust_type, wasm_type = record(name, name.lower(), [
                (f"cell{i}", rust_type, wasm_type) for i in range(10)
            ])
            weight = 1 + 10 * weight
        root = [(f"cell{i}", rust_type, wasm_type) for i in range(9)]
        if count == 100001:
            root.append(("extra", "Integer", "s64"))
        assert 1 + weight * 9 + (len(root) - 9) == count
        rust_type, wasm_type = record("Boundary", "boundary-type", root)
        result = tag("data", name=rust_type, args=[])

    wit = """(component
      (core module $m
        (memory (export "memory") 1)
        (func (export "f") (result i32) i32.const 0))
      (core instance $i (instantiate $m))
""" + "\n".join(component_types) + f"""
      (func (export "boundary") (result {wasm_type})
        (canon lift (core func $i "f") (memory (core memory $i "memory")))))
"""
    (output / "x.wat").write_text(wit)
    (output / "main.bnt").write_text("\n".join([
        *source_decls,
        '@external("wasm", "x.wasm", "boundary")',
        f"function boundary() -> {rust_type}",
        "function main() -> Unit", "  ()", "end function", "",
    ]))
    probe = fn("probe (fn:0)", header([], [], int_ty),
               last(tag("literal", value=integer(7))), ret(tag("const", value=integer(7))))
    test_input = row(key, [probe], types=data_infos, records=records)
    test_input["externals"] = [tag("function", id=0, component=4, displayName="boundary",
                                  header=header([], [], result), uses=[])]
    identity = {k: test_input[k] for k in ["group", "name"]}
    for file, version, input_row in [
        ("corpus", 19, test_input),
        ("builtins", 10, dict(**identity, primitives=[], effects=[], dataDecls=data_decls)),
        ("stdlib", 10, dict(**identity, functions=[], impls=[], standardRefs=[])),
    ]:
        (output / f"{file}.json").write_text(
            json.dumps(dict(version=version, standardTable=catalog, inputs=[input_row])) + "\n"
        )
