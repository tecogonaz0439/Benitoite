use benitoite_core::base::{BindingId, NodeId};
use benitoite_core::resolve::{
    Binding, BindingKind, DeclSite, ResolveOutput, test_support::resolve_files,
};
use benitoite_core::syntax::ast::Item;

fn clean(out: &ResolveOutput) {
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
}

fn reference(out: &ResolveOutput, node: NodeId) -> (BindingId, &Binding) {
    let id = *out.refs.get(node).expect("reference is missing");
    let binding = out.binding_of_ref(node).unwrap();
    assert_eq!(Some(binding), out.bindings.get(id));
    (id, binding)
}

#[test]
fn stdlib_source_and_table_contracts() {
    use benitoite_core::builtin_catalog::Capability;
    use benitoite_core::builtin_catalog::table::{
        EntryKind, IO_BUILTINS_WITHOUT_OPERATION, builtin_kind, tags,
    };
    use benitoite_core::builtin_catalog::{BuiltinId, builtin_decl, lookup_builtin};
    let mut source = String::new();
    for m in benitoite_core::prelude::STDLIB
        .iter()
        .filter(|m| !m.prelude)
    {
        source.push_str(&format!(
            "import Benitoite.{}{}\n",
            if m.unofficial { "Unofficial." } else { "" },
            m.path.join(".")
        ));
    }
    source.push_str("function main() -> Unit\nend function\n");
    let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
    clean(&out);
    let mut counts = std::collections::BTreeMap::<BuiltinId, usize>::new();
    for ast in &load.asts {
        for top in &ast.decls {
            match &top.item {
                Item::Fn(f) => {
                    let Some(attr) = top.attrs.iter().find(|a| a.name.text == "builtin") else {
                        continue;
                    };
                    let name = &attr.args[0].value;
                    let id = lookup_builtin(name).unwrap();
                    assert_eq!(
                        out.bindings
                            .get(*out.decls.get(f.id).unwrap())
                            .unwrap()
                            .kind,
                        BindingKind::BuiltinFn(id)
                    );
                    let declared = builtin_decl(id).unwrap();
                    assert_eq!(usize::from(declared.arity), f.params.len(), "{name}");
                    if IO_BUILTINS_WITHOUT_OPERATION.contains(&name.as_str()) {
                        // `Builtins.CoreAssumptions.pathBases_membership`: 通常の関数として発行する。
                        assert!(name.starts_with("Benitoite."), "{name}");
                        assert_eq!(declared.capability, Capability::Io, "{name}");
                        assert!(out.builtin_ops.get(*out.decls.get(f.id).unwrap()).is_none());
                    } else {
                        assert!(
                            !name.starts_with("Benitoite.") && !name.starts_with('%'),
                            "{name}"
                        );
                        assert_ne!(declared.capability, Capability::Io, "{name}");
                    }
                    assert_eq!(builtin_kind(id), Some(EntryKind::Declared));
                    if declared.capability == Capability::Pure
                        && let Some(uses) = &f.uses
                    {
                        for effect in &uses.effects {
                            assert!(
                                matches!(
                                    reference(&out, effect.id).1.kind,
                                    BindingKind::EffectVar { .. }
                                ),
                                "{name}"
                            );
                        }
                    }
                    *counts.entry(id).or_default() += 1;
                }
                Item::Effect(e) => {
                    for op in &e.ops {
                        let binding = *out.decls.get(op.id).unwrap();
                        let Some(id) = out.builtin_ops.get(binding) else {
                            continue;
                        };
                        let declared = builtin_decl(*id).unwrap();
                        assert_eq!(usize::from(declared.arity), op.params.len());
                        assert_eq!(declared.capability, Capability::Io);
                        assert_eq!(builtin_kind(*id), Some(EntryKind::EffectOp));
                        assert_eq!(lookup_builtin(declared.name), Some(*id));
                        *counts.entry(*id).or_default() += 1;
                    }
                }
                Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Impl(_)
                | Item::ExternalType(_)
                | Item::Error(_) => {}
            }
        }
    }
    let mut index = 0_u16;
    while let Some(declared) = builtin_decl(BuiltinId(index)) {
        if matches!(
            builtin_kind(BuiltinId(index)),
            Some(EntryKind::Declared | EntryKind::EffectOp)
        ) {
            // 同じ非公開の取り出しを List と Range の本体から呼ぶ。
            // 他の組込みの重複や、どちらかの宣言の欠けは引き続き失敗させる。
            let expected = if declared.name == "List.getFront" {
                2
            } else {
                1
            };
            assert_eq!(
                counts.get(&BuiltinId(index)),
                Some(&expected),
                "{}",
                declared.name
            );
        }
        index += 1;
    }
    // 引数の数と権限は、Rust の宣言の字面でなく、ソースを読んだ結果と表で照合する。
    // State の例外が増減した場合も検出する。
    let state_names = benitoite_std::builtins::funcs::PARTS[22..]
        .iter()
        .flat_map(|part| part.iter())
        .filter(|decl| decl.capability == Capability::State)
        .map(|decl| decl.name)
        .collect::<Vec<_>>();
    assert_eq!(
        state_names,
        [
            "IO.File.closeWriter",
            "Network.Http.requestOf",
            "Network.Http.closeListener",
            "Network.Http.closeExchange",
        ]
    );
    for (name, tag) in [
        ("Option.Some", tags::OPTION_SOME),
        ("Option.None", tags::OPTION_NONE),
        ("Result.Ok", tags::RESULT_OK),
        ("Result.Error", tags::RESULT_ERROR),
        ("Pair.Pair", tags::PAIR),
        ("Triple.Triple", tags::TRIPLE),
        (
            "Scope.ScopeError.InvalidPattern",
            tags::SCOPE_ERROR_INVALID_PATTERN,
        ),
        (
            "Scope.ScopeError.InvalidTarget",
            tags::SCOPE_ERROR_INVALID_TARGET,
        ),
        (
            "Scope.ScopeError.InvalidPortRange",
            tags::SCOPE_ERROR_INVALID_PORT_RANGE,
        ),
        (
            "Scope.ScopeError.InvalidPort",
            tags::SCOPE_ERROR_INVALID_PORT,
        ),
        (
            "Scope.ScopeError.OutsideScope",
            tags::SCOPE_ERROR_OUTSIDE_SCOPE,
        ),
        (
            "Scope.ScopeError.PortOutsideScope",
            tags::SCOPE_ERROR_PORT_OUTSIDE_SCOPE,
        ),
        (
            "Network.Http.RequestCheckError.InvalidUrl",
            tags::REQUEST_CHECK_ERROR_INVALID_URL,
        ),
        (
            "Network.Http.RequestCheckError.Scope",
            tags::REQUEST_CHECK_ERROR_SCOPE,
        ),
        ("Scope.ScopeError.At", tags::SCOPE_ERROR_AT),
        ("IOErrorKind.NotFound", tags::IO_ERROR_KIND_NOT_FOUND),
        (
            "IOErrorKind.PermissionDenied",
            tags::IO_ERROR_KIND_PERMISSION_DENIED,
        ),
        (
            "IOErrorKind.AlreadyExists",
            tags::IO_ERROR_KIND_ALREADY_EXISTS,
        ),
        ("IOErrorKind.IsDirectory", tags::IO_ERROR_KIND_IS_DIRECTORY),
        (
            "IOErrorKind.NotDirectory",
            tags::IO_ERROR_KIND_NOT_DIRECTORY,
        ),
        (
            "IOErrorKind.DirectoryNotEmpty",
            tags::IO_ERROR_KIND_DIRECTORY_NOT_EMPTY,
        ),
        ("IOErrorKind.InvalidUTF8", tags::IO_ERROR_KIND_INVALID_UTF8),
        (
            "IOErrorKind.InvalidInput",
            tags::IO_ERROR_KIND_INVALID_INPUT,
        ),
        ("IOErrorKind.Other", tags::IO_ERROR_KIND_OTHER),
        ("RoundingMode.HalfToEven", tags::ROUNDING_MODE_HALF_TO_EVEN),
        (
            "RoundingMode.HalfAwayFromZero",
            tags::ROUNDING_MODE_HALF_AWAY_FROM_ZERO,
        ),
        ("RoundingMode.TowardZero", tags::ROUNDING_MODE_TOWARD_ZERO),
        (
            "RoundingMode.TowardNegativeInfinity",
            tags::ROUNDING_MODE_TOWARD_NEGATIVE_INFINITY,
        ),
        (
            "RoundingMode.TowardPositiveInfinity",
            tags::ROUNDING_MODE_TOWARD_POSITIVE_INFINITY,
        ),
        ("ByteOrder.BigEndian", tags::BYTE_ORDER_BIG_ENDIAN),
        ("ByteOrder.LittleEndian", tags::BYTE_ORDER_LITTLE_ENDIAN),
        (
            "NetworkErrorKind.HostNotFound",
            tags::NETWORK_ERROR_KIND_HOST_NOT_FOUND,
        ),
        (
            "NetworkErrorKind.ConnectionRefused",
            tags::NETWORK_ERROR_KIND_CONNECTION_REFUSED,
        ),
        (
            "NetworkErrorKind.ConnectionReset",
            tags::NETWORK_ERROR_KIND_CONNECTION_RESET,
        ),
        (
            "NetworkErrorKind.TimedOut",
            tags::NETWORK_ERROR_KIND_TIMED_OUT,
        ),
        (
            "NetworkErrorKind.AddressInUse",
            tags::NETWORK_ERROR_KIND_ADDRESS_IN_USE,
        ),
        (
            "NetworkErrorKind.InvalidHTTPData",
            tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA,
        ),
        (
            "NetworkErrorKind.InvalidInput",
            tags::NETWORK_ERROR_KIND_INVALID_INPUT,
        ),
        (
            "NetworkErrorKind.PermissionDenied",
            tags::NETWORK_ERROR_KIND_PERMISSION_DENIED,
        ),
        ("NetworkErrorKind.Other", tags::NETWORK_ERROR_KIND_OTHER),
        (
            "IO.File.EntryKind.RegularFile",
            tags::FILE_ENTRY_KIND_REGULAR_FILE,
        ),
        (
            "IO.File.EntryKind.Directory",
            tags::FILE_ENTRY_KIND_DIRECTORY,
        ),
        (
            "IO.File.EntryKind.SymbolicLink",
            tags::FILE_ENTRY_KIND_SYMBOLIC_LINK,
        ),
        ("IO.File.EntryKind.Other", tags::FILE_ENTRY_KIND_OTHER),
        ("IO.File.WriteMode.Replace", tags::FILE_WRITE_MODE_REPLACE),
        ("IO.File.WriteMode.Append", tags::FILE_WRITE_MODE_APPEND),
        ("Json.Value.Null", tags::JSON_VALUE_NULL),
        ("Json.Value.Boolean", tags::JSON_VALUE_BOOLEAN),
        ("Json.Value.Integer", tags::JSON_VALUE_INTEGER),
        ("Json.Value.Float", tags::JSON_VALUE_FLOAT),
        ("Json.Value.String", tags::JSON_VALUE_STRING),
        ("Json.Value.Array", tags::JSON_VALUE_ARRAY),
        ("Json.Value.Object", tags::JSON_VALUE_OBJECT),
    ] {
        let id = out.stdlib(&format!("Benitoite.{name}")).expect(name);
        assert!(
            matches!(out.bindings.get(id).unwrap().kind, BindingKind::Ctor { tag: actual, .. } if actual == tag),
            "{name}"
        );
        let DeclSite::Node(node) = out.bindings.get(id).unwrap().decl else {
            panic!("table constructor")
        };
        assert_eq!(out.decls.get(node), Some(&id));
    }
    let write = out.stdlib("Benitoite.IO.Console.writeLine").unwrap();
    assert!(out.builtin_ops.get(write).is_some());
    assert!(matches!(
        out.bindings
            .get(out.stdlib("Benitoite.Map.fromList").unwrap())
            .unwrap()
            .kind,
        BindingKind::BuiltinFn(_)
    ));
    use benitoite_core::types::builtin::{BuiltinEffectId, BuiltinTypeId};
    for (name, expected) in [
        (
            "Benitoite.Integer.Integer",
            BindingKind::BuiltinType(BuiltinTypeId::INTEGER),
        ),
        (
            "Benitoite.Unit",
            BindingKind::BuiltinType(BuiltinTypeId::UNIT),
        ),
        (
            "Benitoite.State",
            BindingKind::BuiltinEffect(BuiltinEffectId::STATE),
        ),
        (
            "Benitoite.IO.All",
            BindingKind::BuiltinEffect(BuiltinEffectId::IO_ALL),
        ),
    ] {
        let binding = out.bindings.get(out.stdlib(name).expect(name)).unwrap();
        assert_eq!(binding.kind, expected);
        assert_eq!(binding.decl, DeclSite::Table);
        if name == "Benitoite.Integer.Integer" {
            assert_eq!(
                load.modules.get(binding.module).unwrap().name.dotted(),
                "Benitoite.Integer"
            );
        }
    }
    let (_, again, _) = resolve_files(&[("main.bnt", &source)]);
    assert_eq!(
        out.bindings.iter().collect::<Vec<_>>(),
        again.bindings.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        out.refs.iter().collect::<Vec<_>>(),
        again.refs.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        out.decls.iter().collect::<Vec<_>>(),
        again.decls.iter().collect::<Vec<_>>()
    );
    assert_eq!(out.stdlib_names, again.stdlib_names);
    let (_, small, _) = resolve_files(&[("main.bnt", "function main() -> Unit\nend function")]);
    // preludeのLogがConsoleを明示importする。ほかの未使用IOまで読み込まない。
    assert_eq!(
        small
            .stdlib("Benitoite.IO.Console.Write")
            .map(|id| small.bindings.get(id).unwrap().kind),
        Some(BindingKind::Effect)
    );
    assert_eq!(small.stdlib("Benitoite.IO.File.Write"), None);
}
