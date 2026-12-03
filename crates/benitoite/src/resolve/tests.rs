//! 名前解決の公開の出力を確かめる（設計書 02-04「Resolution procedure」）。

// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::test_support::resolve_files;

#[test]
fn record_construction_assists_preserve_field_order_and_qualification() {
    // フィールドの宣言順と修飾名を保持し、data や無関係な名前へ案内を出す退行を防ぐ。
    for (expr, code, expected) in [
        ("Point", DiagCode::E0304, Some("Point(z: ..., a: ...)")),
        (
            "Point(1, 2)",
            DiagCode::E0304,
            Some("Point(z: ..., a: ...)"),
        ),
        (
            "Point.new(1, 2)",
            DiagCode::E0303,
            Some("Point(z: ..., a: ...)"),
        ),
        (
            "Point.create(1, 2)",
            DiagCode::E0303,
            Some("Point(z: ..., a: ...)"),
        ),
        (
            "Point.make(1, 2)",
            DiagCode::E0303,
            Some("Point(z: ..., a: ...)"),
        ),
        (
            "Point.of(1, 2)",
            DiagCode::E0303,
            Some("Point(z: ..., a: ...)"),
        ),
        (
            "Point.init(1, 2)",
            DiagCode::E0303,
            Some("Point(z: ..., a: ...)"),
        ),
        ("Pair.new(1, 2)", DiagCode::E0303, None),
        ("Point.unknown(1, 2)", DiagCode::E0303, None),
    ] {
        let source = format!(
            "record Point\n z: Integer\n a: Integer\nend record\nfunction f() -> Unit\n bind _ <- {expr}\nend function"
        );
        let (_, out, _) = resolve_files(&[("main.bnt", &source)]);
        if expr == "Point" {
            assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
            continue;
        }
        let diag = out
            .diagnostics
            .iter()
            .find(|d| d.code == Some(code))
            .unwrap();
        let helps = diag
            .helps
            .iter()
            .filter(|h| h.message.starts_with("build a record"))
            .collect::<Vec<_>>();
        if let Some(expected) = expected {
            assert_eq!(helps.len(), 1, "{diag:?}");
            assert_eq!(
                helps[0].message,
                format!("build a record with its field names, such as `{expected}`")
            );
            assert!(helps[0].edits.is_empty());
        } else {
            assert!(helps.is_empty(), "{diag:?}");
        }
    }
    for (name, reference, construction) in [
        ("Point", "G.Point", "G.Point"),
        ("Geometry", "G", "G.Geometry"),
    ] {
        let main = format!(
            "import Geometry as G\nfunction f() -> Unit\n bind _ <- {reference}.new(1, 2)\nend function"
        );
        let module = format!("public record {name}\n z: Integer\n a: Integer\nend record");
        let (_, out, _) = resolve_files(&[("main.bnt", &main), ("Geometry.bnt", &module)]);
        let diag = out
            .diagnostics
            .iter()
            .find(|d| d.code == Some(DiagCode::E0303))
            .unwrap();
        assert_eq!(
            diag.helps[0].message,
            format!(
                "build a record with its field names, such as `{construction}(z: ..., a: ...)`"
            )
        );
        let fixed = main.replace(
            &format!("{reference}.new(1, 2)"),
            &format!("{construction}(z: 1, a: 2)"),
        );
        let (_, after, _) = resolve_files(&[("main.bnt", &fixed), ("Geometry.bnt", &module)]);
        clean(&after);
    }
    let (_, out, _) = resolve_files(&[(
        "main.bnt",
        "record Point\n z: Integer\n a: Integer\nend record\nfunction f(p: Point) -> Unit\n bind Point(z, a) <- p\nend function",
    )]);
    let d = diagnostic(&out, DiagCode::E0304);
    assert!(d.helps.is_empty(), "{d:?}");
}

#[test]
fn all_stdlib_sources_resolve() {
    let mut source = String::new();
    for module in crate::prelude::STDLIB.iter().filter(|m| !m.prelude) {
        source.push_str(&format!(
            "import Benitoite.{}{}\n",
            if module.unofficial { "Unofficial." } else { "" },
            module.path.join(".")
        ));
    }
    source.push_str("function main() -> Unit\nend function\n");
    let (_, resolved, _) = resolve_files(&[("main.bnt", &source)]);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
}

#[test]
fn width_type_names_share_identity_through_modules_and_imports() {
    // 名前の表だけの検査では、prelude・修飾名・import の採集漏れを捕まえられない。
    // 本物の名前解決と型検査をつなぎ、別名を独立した型にする退行も検出する。
    use crate::types::builtin::BuiltinTypeId;
    let cases = [
        ("Integer", "Integer64", BuiltinTypeId::INTEGER),
        ("Integer64", "Integer", BuiltinTypeId::INTEGER),
        ("Float", "Float64", BuiltinTypeId::FLOAT),
        ("Float64", "Float", BuiltinTypeId::FLOAT),
        ("Byte", "UnsignedInteger8", BuiltinTypeId::BYTE),
        ("UnsignedInteger8", "Byte", BuiltinTypeId::BYTE),
        (
            "UnsignedInteger",
            "UnsignedInteger64",
            BuiltinTypeId::UNSIGNED_INTEGER64,
        ),
        (
            "UnsignedInteger64",
            "UnsignedInteger",
            BuiltinTypeId::UNSIGNED_INTEGER64,
        ),
        ("Integer8", "Integer8", BuiltinTypeId::INTEGER8),
        ("Integer16", "Integer16", BuiltinTypeId::INTEGER16),
        ("Integer32", "Integer32", BuiltinTypeId::INTEGER32),
        (
            "UnsignedInteger16",
            "UnsignedInteger16",
            BuiltinTypeId::UNSIGNED_INTEGER16,
        ),
        (
            "UnsignedInteger32",
            "UnsignedInteger32",
            BuiltinTypeId::UNSIGNED_INTEGER32,
        ),
        ("Float32", "Float32", BuiltinTypeId::FLOAT32),
    ];
    let mut source = String::new();
    for (index, (name, _, _)) in cases.iter().enumerate() {
        source.push_str(&format!("import Benitoite.{name} as Width{index}\n"));
    }
    for (index, (name, equivalent, _)) in cases.iter().enumerate() {
        source.push_str(&format!(
            "function f{index}(x: {name}, y: {name}.{name}, z: Benitoite.{name}, w: Benitoite.{name}.{name}, v: Width{index}.{name}) -> {equivalent}\n return x\nend function\n"
        ));
    }
    let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
    clean(&out);
    for (index, (name, _, ty)) in cases.iter().enumerate() {
        let binding = out.stdlib(&format!("Benitoite.{name}.{name}")).unwrap();
        assert_eq!(
            out.bindings.get(binding).unwrap().kind,
            BindingKind::BuiltinType(*ty)
        );
        let f = function(&load, &format!("f{index}"));
        for expr in f
            .params
            .iter()
            .map(|param| param.ty.as_ref().unwrap())
            .chain([&f.ret])
        {
            let TypeExpr::Named(named) = expr else {
                panic!()
            };
            let referenced = *out.refs.get(named.id).unwrap();
            assert_eq!(
                out.bindings.get(referenced).unwrap().kind,
                BindingKind::BuiltinType(*ty)
            );
        }
    }
    let (_, diagnostics) =
        crate::typeck::typecheck(&load.modules, &load.asts, &load.sources, &out, false);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn rename_targets_resolve_in_the_current_standard_library() {
    // 表が古くなって存在しない名前を案内する退行を、本物の読み込みと名前解決で捕まえる。
    let mut source = String::from(
        "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Process\n",
    );
    for (index, (module, _, new, _)) in super::renames::RENAMES.iter().enumerate() {
        if *module == "Benitoite" {
            source.push_str(&format!(
                "function type{index}(x: {new}) -> Unit\nend function\n"
            ));
        }
    }
    source.push_str("function main() -> Unit\n");
    for (module, _, new, _) in super::renames::RENAMES {
        if *module != "Benitoite" {
            let local = module.rsplit('.').next().unwrap();
            source.push_str(&format!(" bind _ <- {local}.{new}\n"));
        }
    }
    source.push_str("end function\n");
    let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
    clean(&out);
    for (module, old, _, _) in super::renames::RENAMES {
        if *module == "Benitoite" {
            assert!(!out.bindings.iter().any(|(_, b)| b.name == *old));
        } else {
            let info = load
                .modules
                .iter()
                .find(|m| m.name.dotted() == *module)
                .unwrap();
            assert!(
                crate::prelude::STDLIB
                    .iter()
                    .any(|m| format!("Benitoite.{}", m.path.join(".")) == *module)
            );
            assert!(
                !out.bindings.iter().any(|(_, b)| b.module == info.id
                    && b.name == *old
                    && !matches!(
                        b.kind,
                        BindingKind::Local(_)
                            | BindingKind::TypeParam { .. }
                            | BindingKind::EffectVar { .. }
                    )),
                "{module}.{old}"
            );
            assert!(
                !out.exports
                    .get(&info.id)
                    .is_some_and(|names| names.contains_key(*old)),
                "{module}.{old}"
            );
        }
    }
}

// 作成時の関門: 公開の `resolve` と実際のソースで名前解決の規則を検査する。
// 最小実行版の検査から移したテストだけでは、新しい表・複数モジュールの契約を確かめられない。
// 束縛の誤った共有、非公開名の漏れ、修正案の誤った範囲が利用者に及ぼす回帰を検出する
// （設計書 07-03「Test design principles」、スキル test-audit「作成時の関門」）。
use super::{Binding, BindingKind, DeclSite, LocalKind, ResolveOutput};
use crate::base::{BindingId, NodeId, Span};
use crate::diag::{DiagCode, Diagnostic};
use crate::modules::{LoadOutput, ModuleKind};
use crate::syntax::ast::{AliasDecl, Expr, FnDecl, Item, Pattern, RecordDecl, Stmt, TypeExpr};

fn entry(load: &LoadOutput) -> &crate::syntax::ast::Module {
    let id = load
        .modules
        .iter()
        .find(|m| m.kind == ModuleKind::Entry)
        .unwrap()
        .id;
    &load.asts[usize::try_from(id.0).unwrap()]
}

fn function<'a>(load: &'a LoadOutput, name: &str) -> &'a FnDecl {
    entry(load)
        .decls
        .iter()
        .find_map(|d| {
            if let Item::Fn(f) = &d.item
                && f.name.text == name
            {
                Some(f)
            } else {
                None
            }
        })
        .unwrap()
}

fn alias<'a>(load: &'a LoadOutput, name: &str) -> &'a AliasDecl {
    entry(load)
        .decls
        .iter()
        .find_map(|d| {
            if let Item::Alias(a) = &d.item
                && a.name.text == name
            {
                Some(a)
            } else {
                None
            }
        })
        .unwrap()
}

fn record<'a>(load: &'a LoadOutput, name: &str) -> &'a RecordDecl {
    entry(load)
        .decls
        .iter()
        .find_map(|d| {
            if let Item::Record(r) = &d.item
                && r.name.text == name
            {
                Some(r)
            } else {
                None
            }
        })
        .unwrap()
}

fn clean(out: &ResolveOutput) {
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
}

fn diagnostic(out: &ResolveOutput, code: DiagCode) -> &Diagnostic {
    let ds: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == Some(code))
        .collect();
    assert_eq!(ds.len(), 1, "{code:?}: {:?}", out.diagnostics);
    ds[0]
}

fn snippet(load: &LoadOutput, span: Span) -> &str {
    let bytes = load.sources.get(span.file).unwrap().text();
    std::str::from_utf8(
        &bytes[usize::try_from(span.start.0).unwrap()..usize::try_from(span.end.0).unwrap()],
    )
    .unwrap()
}

fn primary<'a>(load: &'a LoadOutput, out: &ResolveOutput, code: DiagCode) -> &'a str {
    snippet(load, diagnostic(out, code).primary.as_ref().unwrap().span)
}

fn apply(source: &str, d: &Diagnostic) -> String {
    let mut edits: Vec<_> = d.helps.iter().flat_map(|h| h.edits.iter()).collect();
    assert!(!edits.is_empty(), "{d:?}");
    edits.sort_by_key(|e| std::cmp::Reverse(e.span.start));
    let mut fixed = source.to_owned();
    for edit in edits {
        fixed.replace_range(
            usize::try_from(edit.span.start.0).unwrap()..usize::try_from(edit.span.end.0).unwrap(),
            &edit.replacement,
        );
    }
    fixed
}

fn reference(out: &ResolveOutput, node: NodeId) -> (BindingId, &Binding) {
    let id = *out.refs.get(node).expect("reference is missing");
    let binding = out.binding_of_ref(node).unwrap();
    assert_eq!(Some(binding), out.bindings.get(id));
    (id, binding)
}

#[test]
fn stdlib_source_and_table_contracts() {
    use crate::builtins::iface::Capability;
    use crate::builtins::table::{EntryKind, IO_BUILTINS_WITHOUT_OPERATION, builtin_kind, tags};
    use crate::builtins::{BuiltinId, builtin_decl, lookup_builtin};
    let mut source = String::new();
    for m in crate::prelude::STDLIB.iter().filter(|m| !m.prelude) {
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
    let state_names = crate::builtins::funcs::PARTS[22..]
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
    use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId};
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

#[test]
fn lookup_modules_constructors_and_prelude_shadowing() {
    let (load, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import Lib.Text\nimport Lib.Geometry.Shape as GShape\nimport Benitoite.Unofficial.IO.Console\ndata Option\n Mine\nend data\nfunction main(x: Option, y: Benitoite.Option[Integer], zs: List[Integer]) -> Unit uses Console.Write\n Text.slug(\"Hello\")\n GShape.Shape.Circle(1.0)\n Benitoite.Option.Some(1)\n List.map(xs: zs, f: lambda(value) return value end lambda)\nend function",
        ),
        (
            "Lib/Text.bnt",
            "public function slug(s: String) -> String\n return s\nend function",
        ),
        (
            "Lib/Geometry/Shape.bnt",
            "public data Shape\n Circle(Float)\n Square(Float)\nend data",
        ),
    ]);
    clean(&out);
    let f = function(&load, "main");
    let Some(TypeExpr::Named(own)) = &f.params[0].ty else {
        panic!()
    };
    let Some(TypeExpr::Named(prelude)) = &f.params[1].ty else {
        panic!()
    };
    assert_eq!(reference(&out, own.id).1.kind, BindingKind::Data);
    assert_eq!(
        reference(&out, own.id).1.module,
        load.modules
            .iter()
            .find(|m| m.kind == ModuleKind::Entry)
            .unwrap()
            .id
    );
    assert!(out.prelude_shadowed.get(own.id).is_some());
    assert_eq!(
        reference(&out, prelude.id).0,
        out.stdlib("Benitoite.Option.Option").unwrap()
    );
    let Some(TypeExpr::Named(list)) = &f.params[2].ty else {
        panic!()
    };
    assert!(matches!(
        reference(&out, list.id).1.kind,
        BindingKind::BuiltinType(_)
    ));
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Expr(Expr::Call(text_call)) = &stmts[0] else {
        panic!()
    };
    let Expr::Name(text) = text_call.callee.as_ref() else {
        panic!()
    };
    let (_, binding) = reference(&out, text.id);
    assert_eq!(binding.kind, BindingKind::Fn);
    assert_eq!(
        load.modules.get(binding.module).unwrap().name.dotted(),
        "Lib.Text"
    );
    assert!(
        matches!(binding.decl, DeclSite::Node(node) if out.decls.get(node) == out.refs.get(text.id))
    );
    for stmt in &stmts[1..3] {
        let Stmt::Expr(Expr::Call(call)) = stmt else {
            panic!()
        };
        let Expr::Name(name) = call.callee.as_ref() else {
            panic!()
        };
        assert!(matches!(
            reference(&out, name.id).1.kind,
            BindingKind::Ctor { .. }
        ));
    }
    let Stmt::Expr(Expr::Call(map)) = &stmts[3] else {
        panic!()
    };
    let Expr::Name(map) = map.callee.as_ref() else {
        panic!()
    };
    assert_eq!(
        reference(&out, map.id).0,
        out.stdlib("Benitoite.List.map").unwrap()
    );
    assert_eq!(out.main, out.decls.get(f.id).copied());
    for import in &entry(&load).imports {
        assert_eq!(out.refs.get(import.id), out.decls.get(import.id));
    }
}

#[test]
fn name_errors_have_the_failed_segment_and_appropriate_guidance() {
    for (source, code, segment, guidance, is_help) in [
        (
            "function f(s: String) -> Unit\n String.length(s)\nend function",
            DiagCode::E0303,
            "length",
            "byteLength",
            true,
        ),
        (
            "function f(o: Option[Integer]) -> Unit\n Option.unwrap(o)\nend function",
            DiagCode::E0303,
            "unwrap",
            "match",
            true,
        ),
        (
            "function f() -> Unit\n Nothing.x()\nend function",
            DiagCode::E0302,
            "Nothing",
            "",
            false,
        ),
        (
            "function f() -> Unit\n missing()\nend function",
            DiagCode::E0301,
            "missing",
            "",
            false,
        ),
        (
            "function f(x: State) -> Unit\nend function",
            DiagCode::E0314,
            "State",
            "uses",
            false,
        ),
        (
            "function f() -> Unit\n Integer()\nend function",
            DiagCode::E0304,
            "Integer",
            "",
            false,
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), segment);
        if !guidance.is_empty() {
            assert!(
                {
                    let diagnostic = diagnostic(&out, code);
                    if is_help {
                        diagnostic
                            .helps
                            .iter()
                            .any(|help| help.message.contains(guidance))
                    } else {
                        diagnostic.notes.iter().any(|note| note.contains(guidance))
                    }
                },
                "{:?}",
                out.diagnostics
            );
        }
    }
    let (load, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import Lib.A\nfunction main() -> Unit\n A.B.x()\nend function",
        ),
        ("Lib/A.bnt", "import Lib.B"),
        ("Lib/B.bnt", "public function x() -> Unit\nend function"),
    ]);
    assert_eq!(primary(&load, &out, DiagCode::E0303), "B");
    assert!(
        diagnostic(&out, DiagCode::E0303)
            .notes
            .iter()
            .any(|n| n.contains("not visible"))
    );
    let (load, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import Lib.A as X\nfunction main() -> Unit\n X.hidden()\nend function",
        ),
        ("Lib/A.bnt", "function hidden() -> Unit\nend function"),
    ]);
    assert_eq!(primary(&load, &out, DiagCode::E0330), "hidden");
    assert_eq!(out.diagnostics.len(), 1);
    let d = diagnostic(&out, DiagCode::E0330);
    assert_eq!(d.message, "`hidden` is not public in `X`");
    assert_eq!(d.helps[0].message, "mark `hidden` as `public` in `Lib.A`");
}

#[test]
fn hidden_standard_library_name_has_no_make_public_help() {
    // 標準ライブラリのソースは利用者が直せないので、`public` を付ける修正案を出さない（01-03「Visibility (first release)」）。
    let (load, out, _) = resolve_files(&[(
        "main.bnt",
        "function main() -> Unit
 bind _ <- List.mapFrom(xs: [1], f: lambda(v) return v end lambda, i: 0, acc: [])
 return ()
end function",
    )]);
    assert_eq!(primary(&load, &out, DiagCode::E0330), "mapFrom");
    assert!(diagnostic(&out, DiagCode::E0330).helps.is_empty());
}

#[test]
fn imports_conflicts_and_whole_line_removal() {
    for (source, code, span) in [
        ("import Lib.A as X\nimport Lib.B as X", DiagCode::E0323, "X"),
        ("import Lib.A as Benitoite", DiagCode::E0325, "Benitoite"),
        ("import Lib.A\ndata A\n One\nend data", DiagCode::E0305, "A"),
    ] {
        let (load, out, _) =
            resolve_files(&[("main.bnt", source), ("Lib/A.bnt", ""), ("Lib/B.bnt", "")]);
        assert_eq!(primary(&load, &out, code), span);
        if code != DiagCode::E0325 {
            let fixed = apply(source, diagnostic(&out, code));
            let (_, fixed, _) =
                resolve_files(&[("main.bnt", &fixed), ("Lib/A.bnt", ""), ("Lib/B.bnt", "")]);
            clean(&fixed);
        }
    }
    for ending in ["\n", "\r\n", ""] {
        let source = format!("import Lib.A as First\n  import Lib.A as Second{ending}");
        let (load, out, _) = resolve_files(&[("main.bnt", &source), ("Lib/A.bnt", "")]);
        assert_eq!(
            primary(&load, &out, DiagCode::E0324),
            "import Lib.A as Second"
        );
        assert_eq!(
            apply(&source, diagnostic(&out, DiagCode::E0324)),
            "import Lib.A as First\n"
        );
    }
}

#[test]
fn effect_module_aliases_are_rejected_without_cascading_errors() {
    // 作成時の関門: 公開の名前解決で、組み込みの uses の表示を別名で偽れない契約を守る。
    // 既存の import テストにはこの拒否と、拒否後も参照を解決する場合がない。
    for (module, alias) in [
        ("Benitoite.IO", "Pure"),
        ("Benitoite.Assert", "Log"),
        ("Benitoite.Unofficial.IO.Console", "C"),
        ("Benitoite.Unofficial.IO.File", "Console"),
        ("Benitoite.Unofficial.IO.Process", "Safe"),
        ("Benitoite.Unofficial.IO.Clock", "Pure"),
        ("Benitoite.Unofficial.IO.Random", "Pure"),
        ("Benitoite.Unofficial.Network.Http", "Clock"),
        ("Benitoite.Unofficial.IO.Console", "Console"),
    ] {
        let source = format!("import {module} as {alias}");
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        let d = diagnostic(&out, DiagCode::E0339);
        assert_eq!(primary(&load, &out, DiagCode::E0339), alias);
        assert_eq!(
            d.message,
            format!(
                "the module `{module}` declares built-in effects and cannot be renamed with `as`"
            )
        );
        assert_eq!(d.primary.as_ref().unwrap().text, "renamed here");
        let original = module.rsplit('.').next().unwrap();
        assert_eq!(d.helps.len(), 1);
        assert_eq!(
            d.helps[0].message,
            format!("remove `as {alias}` and replace references to `{alias}.` with `{original}.`")
        );
        assert_eq!(d.helps[0].edits.len(), 1);
        assert_eq!(
            snippet(&load, d.helps[0].edits[0].span),
            format!(" as {alias}")
        );
        let fixed = apply(&source, d);
        assert_eq!(fixed, format!("import {module}"));
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
        clean(&out);
    }
    for (module, alias) in [
        ("Benitoite.Unofficial.IO.File", "Console"),
        ("Benitoite.Unofficial.IO.Console", "Console"),
    ] {
        let source = format!(
            "import {module} as {alias}\nfunction main() -> Unit uses Console.Write\nend function"
        );
        let (_, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
        let fixed = apply(&source, diagnostic(&out, DiagCode::E0339));
        let original = module.rsplit('.').next().unwrap();
        assert_eq!(
            fixed,
            source
                .replacen(" as Console", "", 1)
                .replace("Console.Write", &format!("{original}.Write"))
        );
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
        clean(&out);
    }
    let (_, out, _) = resolve_files(&[("main.bnt", "import Benitoite.IO as Benitoite")]);
    assert_eq!(out.diagnostics.len(), 1);
    diagnostic(&out, DiagCode::E0325);
}

#[test]
fn pure_and_user_module_aliases_remain_valid() {
    for source in [
        "import Benitoite.Unofficial.Json as J",
        "import Benitoite.Trait as T",
        "import Benitoite.Unofficial.Time as TimeValue",
        "import Lib.IO.Console as C",
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source), ("Lib/IO/Console.bnt", "")]);
        clean(&out);
    }
}

#[test]
fn prelude_shadowing_assists_follow_the_failed_segment() {
    // 注記だけの誤りと、非公開名の修正案の順序を公開の名前解決で確かめる。
    for (source, library, code, shadowed, repair) in [
        (
            "import Lib.Task\nfunction main() -> Unit\n bind _ <- Task.all([])\nend function",
            "function all(x: Integer) -> Unit\nend function",
            DiagCode::E0330,
            true,
            true,
        ),
        (
            "import Lib.Task\nfunction main() -> Unit\n Task.hidden()\nend function",
            "function hidden() -> Unit\nend function",
            DiagCode::E0330,
            true,
            false,
        ),
        (
            "import Lib.Task\nfunction main() -> Unit\n bind _ <- Task.Item.noSuchMember\nend function",
            "public record Item\n value: Integer\nend record",
            DiagCode::E0303,
            false,
            false,
        ),
        (
            "record Task\n title: String\nend record\nfunction main() -> Unit\n bind _ <- Task.noSuchMember\nend function",
            "",
            DiagCode::E0303,
            true,
            false,
        ),
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source), ("Lib/Task.bnt", library)]);
        let d = diagnostic(&out, code);
        assert_eq!(
            d.notes
                .first()
                .is_some_and(|n| n.contains("hides the prelude")),
            shadowed,
            "{d:?}"
        );
        assert_eq!(
            d.helps
                .first()
                .is_some_and(|h| h.message.starts_with("write `Benitoite.Task`")),
            repair,
            "{d:?}"
        );
        if shadowed {
            let label = d.secondary.last().unwrap();
            let imported = source.starts_with("import ");
            assert_eq!(
                label.text,
                if imported {
                    "`Task` imported here"
                } else {
                    "`Task` declared here"
                }
            );
            if imported {
                assert_eq!(
                    d.notes[0],
                    "`Task` here is the module imported in this file, which hides the prelude module `Task`"
                );
            }
        }
        if code == DiagCode::E0330 {
            assert_eq!(d.secondary.first().unwrap().text, "declared here");
            assert!(d.helps.last().unwrap().message.starts_with("mark `"));
        }
    }
}

#[test]
fn effect_alias_references_cover_types_patterns_and_name_conflicts() {
    // 参照全体を置き換える退行と、別の束縛を参照するようになる退行を捕まえる。
    let source = "import Benitoite.Unofficial.IO.File as F\nfunction f(x: F.EntryKind) -> Unit uses F.Read\n bind _ <- F.info\n match x with\n case F.EntryKind.RegularFile -> ()\n case _ -> ()\n end match\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0339);
    let fixed = apply(source, d);
    let (_, after, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&after);
    let replaced = d.helps[0]
        .edits
        .iter()
        .skip(1)
        .map(|e| snippet(&load, e.span))
        .collect::<Vec<_>>();
    assert_eq!(replaced, ["F", "F", "F", "F"]);
    for source in [
        "import Benitoite.Unofficial.IO.Console as C\nrecord Console\n value: Integer\nend record\nfunction f() -> Unit uses C.Write\n C.writeLine(\"ok\")\nend function",
        "import Benitoite.Unofficial.IO.Console as C\nimport Lib.Other as Console\nfunction f() -> Unit uses C.Write\n C.writeLine(\"ok\")\nend function",
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source), ("Lib/Other.bnt", "")]);
        let d = diagnostic(&out, DiagCode::E0339);
        assert_eq!(d.helps[0].edits.len(), 1, "{d:?}");
        assert!(d.helps[0].edits[0].replacement.is_empty());
        let (_, original, _) = resolve_files(&[
            (
                "main.bnt",
                &source.replace("uses C.Write", "uses Console.Write"),
            ),
            ("Lib/Other.bnt", ""),
        ]);
        assert!(
            original
                .diagnostics
                .iter()
                .any(|d| d.code == Some(DiagCode::E0303)),
            "{:?}",
            original.diagnostics
        );
    }
}

#[test]
fn effect_module_import_collisions_rename_the_other_import() {
    // 作成時の関門: 修正案を適用して再解決し、組み込み側への as による E0339 を防ぐ。
    // 既存の衝突テストは利用者のモジュール同士だけを扱う。
    for (source, changed, expected) in [
        (
            "import Lib.Console\nimport Benitoite.Unofficial.IO.Console",
            0,
            "import Lib.Console as LibConsole\nimport Benitoite.Unofficial.IO.Console",
        ),
        (
            "import Lib.A as Console\nimport Benitoite.Unofficial.IO.Console",
            0,
            "import Lib.A as LibA\nimport Benitoite.Unofficial.IO.Console",
        ),
        (
            "import Benitoite.Unofficial.IO.Console\nimport Lib.Console",
            1,
            "import Benitoite.Unofficial.IO.Console\nimport Lib.Console as LibConsole",
        ),
    ] {
        let files = [
            ("main.bnt", source),
            ("Lib/Console.bnt", ""),
            ("Lib/A.bnt", ""),
        ];
        let (load, out, _) = resolve_files(&files);
        assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
        let d = diagnostic(&out, DiagCode::E0323);
        assert_eq!(primary(&load, &out, DiagCode::E0323), "Console");
        let later = &entry(&load).imports[1];
        let later_name = later.alias.as_ref().or_else(|| later.path.last()).unwrap();
        assert_eq!(d.primary.as_ref().unwrap().span, later_name.span);
        let edit = &d.helps[0].edits[0];
        let import = &entry(&load).imports[changed];
        assert!(edit.span.start >= import.span.start && edit.span.end <= import.span.end);
        assert!(d.helps[0].message.contains("import Lib."));
        let fixed = apply(source, d);
        assert_eq!(fixed, expected);
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed), files[1], files[2]]);
        clean(&out);
    }
    let mut redundant_helps = Vec::new();
    for source in [
        "import Benitoite.Unofficial.IO.File as Console\nimport Benitoite.Unofficial.IO.Console",
        "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Console",
        "import Lib.Console\nimport Benitoite.Unofficial.IO.File as Console",
        "import Benitoite.Unofficial.IO.File as Console\nimport Lib.Console",
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source), ("Lib/Console.bnt", "")]);
        if !diagnostic(&out, DiagCode::E0323).helps.is_empty() {
            redundant_helps.push(source);
        }
        let repair = if source.contains(" as ") {
            DiagCode::E0339
        } else {
            DiagCode::E0324
        };
        let fixed = apply(source, diagnostic(&out, repair));
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed), ("Lib/Console.bnt", "")]);
        clean(&out);
    }
    assert!(redundant_helps.is_empty(), "{redundant_helps:?}");
}

#[test]
fn duplicate_effect_module_import_does_not_offer_overlapping_alias_removal() {
    // 作成時の関門: 二度目の import は E0324 の行の削除だけで直せる。
    // 既存の重複テストは、組み込みの別名の拒否と重なる編集を確かめていない。
    let source =
        "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Console as Console";
    let (_, out, _) = resolve_files(&[("main.bnt", source)]);
    assert!(
        !out.diagnostics
            .iter()
            .any(|d| d.code == Some(DiagCode::E0339))
    );
    assert_eq!(out.diagnostics.len(), 2, "{:?}", out.diagnostics);
    assert!(diagnostic(&out, DiagCode::E0323).helps.is_empty());
    let fixed = apply(source, diagnostic(&out, DiagCode::E0324));
    assert_eq!(fixed, "import Benitoite.Unofficial.IO.Console\n");
    let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&out);
}

#[test]
fn effect_module_declaration_collisions_suggest_renaming_the_declaration() {
    for module in [
        "Benitoite.IO",
        "Benitoite.Assert",
        "Benitoite.Unofficial.IO.Console",
    ] {
        let name = module.rsplit('.').next().unwrap();
        let source = format!("import {module}\ndata {name}\n One\nend data");
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1);
        let d = diagnostic(&out, DiagCode::E0305);
        assert_eq!(primary(&load, &out, DiagCode::E0305), name);
        assert_eq!(d.helps.len(), 1);
        assert_eq!(
            d.helps[0].message,
            format!(
                "rename the declaration `{name}`; the module `{module}` declares built-in effects and cannot be renamed with `as`"
            )
        );
        assert!(d.helps.iter().all(|h| h.edits.is_empty()));
        let fixed = source.replace(&format!("data {name}\n"), "data LocalName\n");
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
        clean(&out);
    }
    let source = "import Benitoite.Unofficial.IO.File as Console\ndata Console\n One\nend data";
    let (_, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 2, "{:?}", out.diagnostics);
    assert!(diagnostic(&out, DiagCode::E0305).helps.is_empty());
    let fixed = apply(source, diagnostic(&out, DiagCode::E0339));
    let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&out);
}

#[test]
fn repairs_for_missing_imports_constructors_and_uses_resolve() {
    for (source, code, expected) in [
        (
            "function f() -> Unit\n Console.writeLine(\"ok\")\nend function",
            DiagCode::E0332,
            "Console",
        ),
        (
            "  import Benitoite.Decimal\nfunction f() -> Unit\n Console.writeLine(\"ok\")\nend function",
            DiagCode::E0332,
            "Console",
        ),
        (
            "function f() -> Unit uses IO\nend function",
            DiagCode::E0333,
            "IO",
        ),
        (
            "function f() -> Unit uses Integer\nend function",
            DiagCode::E0315,
            "Integer",
        ),
        (
            "import Benitoite.Unofficial.IO.Console\nfunction f(x: Pair[function() -> Unit uses Console.Write, Integer]) -> Unit\nend function",
            DiagCode::E0316,
            "Integer",
        ),
        (
            "function f() -> Unit\n Some(1)\nend function",
            DiagCode::E0331,
            "Some",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), expected);
        if code != DiagCode::E0315 {
            let fixed = apply(source, diagnostic(&out, code));
            let (_, fixed, _) = resolve_files(&[("main.bnt", &fixed)]);
            clean(&fixed);
        }
        if code == DiagCode::E0331 {
            assert_eq!(
                diagnostic(&out, code).helps[0].edits[0].replacement,
                "Option.Some"
            );
        }
    }
    let source = "data Shape\n Circle(Float)\n Square(Float)\nend data\nfunction f() -> Unit\n Circle(1.0)\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(primary(&load, &out, DiagCode::E0331), "Circle");
    let fixed = apply(source, diagnostic(&out, DiagCode::E0331));
    assert!(fixed.contains("Shape.Circle"));
    let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&out);
}

#[test]
fn declaration_collisions_and_parameter_names() {
    for (source, code, span) in [
        (
            "data A\n One\nend data\nrecord A\n x: Integer\nend record",
            DiagCode::E0305,
            "A",
        ),
        (
            "function a() -> Unit\nend function\nconst a: Integer = 0",
            DiagCode::E0306,
            "a",
        ),
        (
            "function a() -> Unit\nend function\neffect E\n function a() -> Unit\nend effect",
            DiagCode::E0306,
            "a",
        ),
        (
            "function f[List]() -> Unit\nend function",
            DiagCode::E0313,
            "List",
        ),
        (
            "function f[Benitoite]() -> Unit\nend function",
            DiagCode::E0313,
            "Benitoite",
        ),
        (
            "function f[T, T]() -> Unit\nend function",
            DiagCode::E0312,
            "T",
        ),
        (
            "function f(x: Integer, x: Integer) -> Unit\nend function",
            DiagCode::E0310,
            "x",
        ),
        ("data A\n One\n One\nend data", DiagCode::E0309, "One"),
        (
            "record R\n x: Integer\n x: String\nend record",
            DiagCode::E0327,
            "x",
        ),
        (
            "data Benitoite\n One\nend data",
            DiagCode::E0325,
            "Benitoite",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), span);
    }
    let (load, out, _) = resolve_files(&[
        ("main.bnt", "import Lib.Log"),
        (
            "Lib/Log.bnt",
            "effect Log\n function write(x: String) -> Unit\nend effect",
        ),
    ]);
    assert_eq!(primary(&load, &out, DiagCode::E0326), "Log");
}

// spec: 01-03 Visibility (first release)
#[test]
fn public_contracts_include_nested_types_effects_and_supertraits() {
    for (source, segment, public_decl, message, help) in [
        (
            "data Hidden\n H\nend data\npublic function f(x: Hidden) -> Unit\nend function",
            "Hidden",
            "public data Hidden",
            "the public function `f` uses the non-public type `Hidden`",
            "mark `Hidden` as `public`",
        ),
        (
            "data Hidden\n H\nend data\npublic(package) function f(x: Hidden) -> Unit\nend function",
            "Hidden",
            "public(package) data Hidden",
            "the `public(package)` function `f` uses the non-public type `Hidden`",
            "mark `Hidden` as `public(package)`",
        ),
        (
            "public(package) data Hidden\n H\nend data\npublic function f(x: Hidden) -> Unit\nend function",
            "Hidden",
            "public data Hidden",
            "the public function `f` uses the `public(package)` type `Hidden`",
            "mark `Hidden` as `public`",
        ),
        (
            "data Hidden\n H\nend data\npublic function f(x: function(value: Hidden) -> Unit) -> Unit\nend function",
            "Hidden",
            "public data Hidden",
            "the public function `f` uses the non-public type `Hidden`",
            "mark `Hidden` as `public`",
        ),
        (
            "effect Secret\n function write() -> Unit\nend effect\npublic function f() -> Unit uses Secret\nend function",
            "Secret",
            "public effect Secret",
            "the public function `f` uses the non-public effect `Secret`",
            "mark `Secret` as `public`",
        ),
        (
            "trait Hidden[T]\nend trait\npublic trait C[T: Hidden]\nend trait",
            "Hidden",
            "public trait Hidden",
            "the public trait `C` uses the non-public trait `Hidden`",
            "mark `Hidden` as `public`",
        ),
        (
            "/// description\n@deprecated(\"old\")\ndata Hidden\n H\nend data\npublic function f(x: Hidden) -> Unit\nend function",
            "Hidden",
            "@deprecated(\"old\")\npublic data Hidden",
            "the public function `f` uses the non-public type `Hidden`",
            "mark `Hidden` as `public`",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(primary(&load, &out, DiagCode::E0329), segment);
        let diag = diagnostic(&out, DiagCode::E0329);
        assert_eq!(diag.message, message);
        assert_eq!(diag.helps[0].message, help);
        let fixed = apply(source, diagnostic(&out, DiagCode::E0329));
        assert!(fixed.contains(public_decl), "{fixed}");
        let (_, fixed, _) = resolve_files(&[("main.bnt", &fixed)]);
        assert!(
            !fixed.diagnostics.iter().any(Diagnostic::is_error),
            "{:?}",
            fixed.diagnostics
        );
    }
}

// 同じパッケージの別モジュールの型を、外に見える契約へ漏らす退行を捕まえる。
// spec: 01-03 Visibility (first release)
#[test]
fn contract_visibility_applies_across_modules() {
    let hidden = "public(package) data Hidden\n H\nend data";
    for visibility in ["", "public(package) ", "public "] {
        let source = format!(
            "import Lib.Types\n{visibility}function f(x: Types.Hidden) -> Unit\nend function"
        );
        let (load, out, _) = resolve_files(&[("main.bnt", &source), ("Lib/Types.bnt", hidden)]);
        if visibility == "public " {
            assert_eq!(out.diagnostics.len(), 1);
            assert_eq!(primary(&load, &out, DiagCode::E0329), "Types.Hidden");
            let fixed = apply(hidden, diagnostic(&out, DiagCode::E0329));
            assert_eq!(fixed, "public data Hidden\n H\nend data");
            let (_, out, _) = resolve_files(&[("main.bnt", &source), ("Lib/Types.bnt", &fixed)]);
            assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        } else {
            assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        }
    }
}

#[test]
fn binding_keywords_and_implicit_binders() {
    for (source, code, span, hidden) in [
        (
            "function f(x: Integer) -> Unit\n bind x <- 2\nend function",
            DiagCode::E0334,
            "bind",
            "x",
        ),
        (
            "function f() -> Unit\n shadow y <- 2\nend function",
            DiagCode::E0335,
            "shadow",
            "",
        ),
        (
            "function f(a: Integer, p: Pair[Integer, Integer]) -> Unit\n shadow Pair(a, b) <- p\nend function",
            DiagCode::E0336,
            "shadow",
            "a",
        ),
        (
            "function f() -> Unit\n shadow _ <- 2\nend function",
            DiagCode::E0337,
            "shadow",
            "",
        ),
        (
            "function total(items: List[Integer]) -> Integer\n bind acc <- 0\n return List.fold(xs: items, initial: acc, f: lambda(acc, value) return acc + value end lambda)\nend function",
            DiagCode::E0338,
            "acc",
            "acc",
        ),
        (
            "function f() -> Unit\n with r = 1, r = 2 do\n r\n end with\nend function",
            DiagCode::E0338,
            "r",
            "r",
        ),
        (
            "function f(x: Integer) -> Unit\n match 1 with\n case x -> x\n end match\nend function",
            DiagCode::E0338,
            "x",
            "x",
        ),
        (
            "effect E\n function op(x: Integer) -> Unit\nend effect\nfunction f(x: Integer) -> Unit\n handle\n op(1)\n with\n case op(x) -> resume(())\n end handle\nend function",
            DiagCode::E0338,
            "x",
            "x",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), span);
        let d = diagnostic(&out, code);
        if !hidden.is_empty() {
            assert_eq!(snippet(&load, d.secondary[0].span), hidden);
        }
        if matches!(code, DiagCode::E0334 | DiagCode::E0335 | DiagCode::E0337) {
            let fixed = apply(source, d);
            let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
            clean(&out);
        } else {
            assert!(d.helps.iter().all(|h| h.edits.is_empty()));
        }
    }
    for source in [
        "function normalize(text: String) -> String\n shadow text <- String.trim(text)\n shadow text <- String.replace(s: text, old: \"\\t\", new: \" \")\n bind words <- String.split(s: text, separator: \" \")\n return String.join(xs: words, separator: \" \")\nend function",
        "function helper() -> Unit\nend function\nfunction f() -> Unit\n bind helper <- 1\nend function",
        "function _helper(_x: Integer) -> Integer\n shadow _x <- _x + 1\n return _x\nend function\nfunction main() -> Unit\n bind _ <- _helper(1)\nend function",
        "const maxRetries: Integer = 3\nfunction f(maxRetries: Integer) -> Unit\nend function\nfunction g() -> Unit\n bind maxRetries <- 2\nend function",
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source)]);
        clean(&out);
    }
}

#[test]
fn shadow_rhs_and_scope_exit_refer_to_outer_binding() {
    let (load, out, _) = resolve_files(&[(
        "main.bnt",
        "function f(x: Integer) -> Integer\n if true then\n shadow x <- x + 1\n x\n end if\n return x\nend function",
    )]);
    clean(&out);
    let f = function(&load, "f");
    let param = *out.decls.get(f.params[0].id).unwrap();
    let body = f.body.as_ref().unwrap();
    let Stmt::Expr(Expr::If(branch)) = &body.stmts[0] else {
        panic!()
    };
    let Stmt::Bind(bind) = &branch.then_block.stmts[0] else {
        panic!()
    };
    let Expr::Binary(binary) = &bind.value else {
        panic!()
    };
    let Expr::Name(rhs) = binary.lhs.as_ref() else {
        panic!()
    };
    assert_eq!(reference(&out, rhs.id).0, param);
    let Pattern::Var(var) = &bind.pattern else {
        panic!()
    };
    let shadow = *out.decls.get(var.id).unwrap();
    assert_ne!(shadow, param);
    assert_eq!(
        out.bindings.get(shadow).unwrap().kind,
        BindingKind::Local(LocalKind::BindVar)
    );
    let Stmt::Expr(Expr::Name(inner)) = &branch.then_block.stmts[1] else {
        panic!()
    };
    assert_eq!(reference(&out, inner.id).0, shadow);
    let Stmt::Expr(Expr::Return(ret)) = &body.stmts[1] else {
        panic!()
    };
    let Expr::Name(outer) = ret.value.as_ref() else {
        panic!()
    };
    assert_eq!(reference(&out, outer.id).0, param);
}

#[test]
fn match_alternatives_share_bindings_and_rest_counts_as_variable() {
    let (load, out, _) = resolve_files(&[(
        "main.bnt",
        "function f(p: Pair[Integer, Integer]) -> Integer\n match p with\n case Pair(x, 0), Pair(0, x) -> return x\n end match\nend function",
    )]);
    clean(&out);
    let Stmt::Expr(Expr::Match(m)) = &function(&load, "f").body.as_ref().unwrap().stmts[0] else {
        panic!()
    };
    let arm = &m.arms[0];
    let Pattern::Ctor(first) = &arm.patterns[0] else {
        panic!()
    };
    let Pattern::Ctor(second) = &arm.patterns[1] else {
        panic!()
    };
    let Pattern::Var(first_x) = &first.args[0] else {
        panic!()
    };
    let Pattern::Var(second_x) = &second.args[1] else {
        panic!()
    };
    assert_eq!(out.refs.get(second_x.id), out.decls.get(first_x.id));
    assert!(out.decls.get(second_x.id).is_none());
    assert!(out.refs.get(first_x.id).is_none());
    assert_eq!(
        out.bindings
            .get(*out.decls.get(first_x.id).unwrap())
            .unwrap()
            .decl,
        DeclSite::Node(first_x.id)
    );
    for (source, code, segment) in [
        (
            "function f(o: Option[Integer]) -> Unit\n match o with\n case Option.Some(x), Option.None -> ()\n end match\nend function",
            DiagCode::E0604,
            "Option.None",
        ),
        (
            "function f(xs: List[Integer]) -> Unit\n match xs with\n case [x, ..x] -> ()\n end match\nend function",
            DiagCode::E0311,
            "x",
        ),
        (
            "function f(p: Pair[Integer, Integer]) -> Unit\n match p with\n case Pair(x, 0), Pair(0, y) -> ()\n end match\nend function",
            DiagCode::E0604,
            "Pair(0, y)",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), segment);
    }
}

#[test]
fn pattern_constant_guard_repair_is_conditional() {
    for (params, pattern, repair) in [
        ("x: Integer", "maxRetries", true),
        ("n: Integer", "maxRetries", false),
        ("x: Integer", "maxRetries if maxRetries > 0", false),
        ("x: Integer", "maxRetries, 0", false),
    ] {
        let source = format!(
            "const maxRetries: Integer = 3\nfunction f({params}) -> Unit\n match 1 with\n case {pattern} -> ()\n end match\nend function"
        );
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(primary(&load, &out, DiagCode::E0603), "maxRetries");
        let d = diagnostic(&out, DiagCode::E0603);
        assert_eq!(d.helps.iter().any(|h| !h.edits.is_empty()), repair);
        if repair {
            let fixed = apply(&source, d);
            let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
            clean(&out);
        }
    }
}

#[test]
fn declaration_cycles_and_implementation_methods() {
    for (source, code, name) in [
        ("type A = B\ntype B = List[A]", DiagCode::E0431, "A"),
        (
            "const a: Integer = b\nconst b: Integer = a",
            DiagCode::E0437,
            "a",
        ),
        (
            "trait A[T: B]\nend trait\ntrait B[T: A]\nend trait",
            DiagCode::E0703,
            "A",
        ),
        (
            "trait C[T]\n function run(x: T) -> Unit\n function run(x: T) -> Unit\nend trait",
            DiagCode::E0328,
            "run",
        ),
        (
            "trait C[T]\n function run(x: T) -> Unit\nend trait\nimplement C[Integer]\nend implement",
            DiagCode::E0707,
            "C",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{source}: {:?}", out.diagnostics);
        assert_eq!(primary(&load, &out, code), name);
        if matches!(code, DiagCode::E0431 | DiagCode::E0437 | DiagCode::E0703) {
            assert!(!diagnostic(&out, code).secondary.is_empty());
            assert!(diagnostic(&out, code).notes[0].contains(" -> "));
        }
    }
    let source = "trait C[T]\n function run(x: T) -> Unit\nend trait\nimplement C[Integer]\n function rn(x: Integer) -> Unit\n end function\nend implement";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(primary(&load, &out, DiagCode::E0708), "rn");
    diagnostic(&out, DiagCode::E0707);
    let fixed = apply(source, diagnostic(&out, DiagCode::E0708));
    let (load, out, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&out);
    let Item::Impl(implementation) = &entry(&load).decls[1].item else {
        panic!()
    };
    let f = &implementation.fns[0];
    assert!(matches!(
        reference(&out, f.id).1.kind,
        BindingKind::Method { .. }
    ));
    assert!(
        matches!(out.bindings.get(*out.decls.get(f.decl.id).unwrap()).unwrap().kind, BindingKind::ImplFn { impl_decl } if impl_decl == implementation.id)
    );
}

#[test]
fn deprecated_references_warn_outside_declaration() {
    let source = "@deprecated(\"use g\")\nfunction f(x: Integer) -> Integer\n return f(x)\nend function\nfunction g() -> Integer\n return f(1)\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1);
    assert_eq!(primary(&load, &out, DiagCode::W0301), "f");
    let d = diagnostic(&out, DiagCode::W0301);
    assert!(d.notes.iter().any(|n| n.contains("use g")));
    assert_eq!(snippet(&load, d.secondary[0].span), "f");
}

#[test]
fn independent_errors_survive_and_unresolved_imports_do_not_cascade() {
    // 読み込みが失敗した出力を意図して渡す。通常の呼び出し側はここに進まないが、
    // 解決器自身も決まらない import からの派生の誤りを抑える。
    let (load, mut ids) = crate::modules::memfs::load_files(&[(
        "main.bnt",
        "import Missing.Module\nfunction f(x: Unknown) -> Unit\n Module.anything()\n absent()\nend function\nfunction g() -> Unit\n other()\nend function",
    )]);
    assert!(load.diagnostics.iter().any(Diagnostic::is_error));
    let out = super::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    assert_eq!(out.diagnostics.len(), 3, "{:?}", out.diagnostics);
    let names: Vec<_> = out
        .diagnostics
        .iter()
        .map(|d| snippet(&load, d.primary.as_ref().unwrap().span))
        .collect();
    assert_eq!(names, ["Unknown", "absent", "other"]);
    let Expr::Call(call) = &function(&load, "f")
        .body
        .as_ref()
        .unwrap()
        .stmts
        .iter()
        .find_map(|s| if let Stmt::Expr(e) = s { Some(e) } else { None })
        .unwrap()
    else {
        panic!()
    };
    let Expr::Name(name) = call.callee.as_ref() else {
        panic!()
    };
    assert!(out.refs.get(name.id).is_none());
}

#[test]
fn acceptance_fixtures_resolve() {
    for source in [
        include_str!("../../testdata/names/f06_normalize.bnt"),
        include_str!("../../testdata/names/f06_shadow_scope.bnt"),
        include_str!("../../testdata/names/f06_pattern_alternatives.bnt"),
        include_str!("../../testdata/names/f06_prelude_shadow.bnt"),
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source)]);
        clean(&out);
    }
    let (_, out, _) = resolve_files(&[
        (
            "main.bnt",
            include_str!("../../testdata/names/f06_public_import/main.bnt"),
        ),
        (
            "Lib/Text.bnt",
            include_str!("../../testdata/names/f06_public_import/Lib/Text.bnt"),
        ),
    ]);
    clean(&out);
}

#[test]
fn type_and_effect_parameter_numbers_have_separate_indices_and_owners() {
    let source = "trait C[T]\n function apply[U, effect E, V, effect F](x: T, y: U, z: V) -> T uses E, F\nend trait\nimplement[Q] C[List[Q]]\n function apply[U, effect E, V, effect F](x: List[Q], y: U, z: V) -> List[Q] uses E, F\n return x\n end function\nend implement";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let Item::Trait(trait_) = &entry(&load).decls[0].item else {
        panic!()
    };
    let method = &trait_.methods[0];
    let Item::Impl(implementation) = &entry(&load).decls[1].item else {
        panic!()
    };
    let f = &implementation.fns[0].decl;
    for (owner, params) in [(method.id, &method.type_params), (f.id, &f.type_params)] {
        for (param, index, effect) in [(0, 0, false), (1, 0, true), (2, 1, false), (3, 1, true)] {
            let id = *out.decls.get(params[param].id).unwrap();
            let expected = if effect {
                BindingKind::EffectVar { owner, index }
            } else {
                BindingKind::TypeParam { owner, index }
            };
            assert_eq!(out.bindings.get(id).unwrap().kind, expected);
        }
    }
    let q = &implementation.type_params[0];
    assert_eq!(
        out.bindings
            .get(*out.decls.get(q.id).unwrap())
            .unwrap()
            .kind,
        BindingKind::TypeParam {
            owner: implementation.id,
            index: 0
        }
    );
    let TypeExpr::Named(ret) = &f.ret else {
        panic!()
    };
    let TypeExpr::Named(q_ref) = &ret.args[0] else {
        panic!()
    };
    assert_eq!(out.refs.get(q_ref.id), out.decls.get(q.id));
}

#[test]
fn record_fields_and_deprecated_children_are_references() {
    let source = "@deprecated(\"use New\")\nrecord Old\n value: Integer\nend record\nfunction f() -> Unit\n bind p <- Old(value: 1, unknown: 2)\n match p with\n case Old(value: x, unknown: _) -> x\n end match\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 4, "{:?}", out.diagnostics);
    assert!(
        out.diagnostics
            .iter()
            .all(|d| d.code == Some(DiagCode::W0301))
    );
    let Item::Record(record) = &entry(&load).decls[0].item else {
        panic!()
    };
    let field = *out.decls.get(record.fields[0].id).unwrap();
    let body = function(&load, "f").body.as_ref().unwrap();
    let Stmt::Bind(bind) = &body.stmts[0] else {
        panic!()
    };
    let Expr::Record(expr) = &bind.value else {
        panic!()
    };
    assert_eq!(out.refs.get(expr.fields[0].id), Some(&field));
    assert!(out.refs.get(expr.fields[1].id).is_none());
    let Stmt::Expr(Expr::Match(m)) = &body.stmts[1] else {
        panic!()
    };
    let Pattern::Record(p) = &m.arms[0].patterns[0] else {
        panic!()
    };
    assert_eq!(out.refs.get(p.fields[0].id), Some(&field));
    assert!(out.refs.get(p.fields[1].id).is_none());
}

#[test]
fn import_repair_preserves_leading_docs_attributes_and_utf8() {
    for prefix in [
        "/// explanation\n",
        "@deprecated(\"old\")\n",
        "// 日本語\r\n",
        "\u{feff}",
    ] {
        let source =
            format!("{prefix}function f() -> Unit\n Console.writeLine(\"ok\")\nend function");
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(primary(&load, &out, DiagCode::E0332), "Console");
        let fixed = apply(&source, diagnostic(&out, DiagCode::E0332));
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
        clean(&out);
    }
}

#[test]
fn typo_edits_require_a_unique_candidate() {
    for (decls, typo, fixed) in [
        (
            "function helper() -> Unit\nend function\n",
            "helpr",
            Some("helper"),
        ),
        (
            "function help() -> Unit\nend function\nfunction helm() -> Unit\nend function\n",
            "helx",
            None,
        ),
    ] {
        let source = format!("{decls}function main() -> Unit\n {typo}()\nend function");
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(primary(&load, &out, DiagCode::E0301), typo);
        let d = diagnostic(&out, DiagCode::E0301);
        let edits: Vec<_> = d.helps.iter().flat_map(|h| &h.edits).collect();
        if let Some(expected) = fixed {
            assert_eq!(edits[0].replacement, expected);
            let fixed = apply(&source, d);
            let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
            clean(&out);
        } else {
            assert!(edits.is_empty());
            assert!(d.helps[0].message.contains("`helm`, `help`"));
        }
    }
}

#[test]
fn uses_repair_only_closes_a_valid_effect_prefix_in_a_type_list() {
    for source in [
        "type Bad = function() -> Unit uses State, Integer",
        "type Bad = Pair[(function() -> Unit uses State, Integer)]",
        "type Bad = Pair[function() -> Unit uses Integer, String]",
    ] {
        let (_, out, _) = resolve_files(&[("main.bnt", source)]);
        let d = diagnostic(&out, DiagCode::E0316);
        assert!(d.helps.iter().all(|h| h.edits.is_empty()), "{source}");
    }
    let source = "type Bad = Pair[function() -> Unit uses State, Integer, String]";
    let (_, out, _) = resolve_files(&[("main.bnt", source)]);
    let ds: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == Some(DiagCode::E0316))
        .collect();
    assert_eq!(ds.len(), 2);
    assert!(ds[1].helps.iter().all(|h| h.edits.is_empty()));
    let fixed = apply(source, ds[0]);
    let (_, out, _) = resolve_files(&[("main.bnt", &fixed)]);
    clean(&out);
}

#[test]
fn qualified_typo_candidates_follow_the_segment_position() {
    for (source, segment, other) in [
        (
            "import Lib.Geo\nfunction f() -> Unit\n Geo.Shpe.Circle(1.0)\nend function",
            "Shpe",
            "public data Shape\n Circle(Float)\nend data",
        ),
        (
            "function f(x: Benitoite.Strng) -> Unit\nend function",
            "Strng",
            "",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source), ("Lib/Geo.bnt", other)]);
        assert_eq!(primary(&load, &out, DiagCode::E0303), segment);
        let fixed = apply(source, diagnostic(&out, DiagCode::E0303));
        let (_, out, _) = resolve_files(&[("main.bnt", &fixed), ("Lib/Geo.bnt", other)]);
        clean(&out);
    }
    // 幅付きの名前も候補になるので、一意に選べない綴りは自動で書き換えない。
    let (_, out, _) = resolve_files(&[(
        "main.bnt",
        "function f(x: Benitoite.Integeer) -> Unit\nend function",
    )]);
    let diag = diagnostic(&out, DiagCode::E0303);
    assert_eq!(
        diag.helps[0].message,
        "a similar name exists: `Integer`, `Integer8`"
    );
    assert!(diag.helps[0].edits.is_empty());
}

#[test]
fn member_lists_follow_visibility_and_the_segment_position() {
    // 一覧が非公開名を漏らす、または位置に合わない種類を示す退行を検出する。
    for (reference, expected) in [
        ("A.missingName()", vec!["`A` has: `visible`"]),
        ("A.AbsentName.Case", vec!["`A` has: `Shape`"]),
        ("A.AbsentName[Integer]", vec!["`A` has: `Shape`"]),
    ] {
        let source = if reference.contains('[') {
            format!("import Lib.A\nfunction f(x: {reference}) -> Unit\nend function")
        } else {
            format!("import Lib.A\nfunction f() -> Unit\n bind _ <- {reference}\nend function")
        };
        let (_, out, _) = resolve_files(&[
            ("main.bnt", &source),
            (
                "Lib/A.bnt",
                "public function visible() -> Unit\nend function\nfunction hidden() -> Unit\nend function\npublic data Shape[T]\n Case(T)\nend data",
            ),
        ]);
        let d = diagnostic(&out, DiagCode::E0303);
        assert!(d.helps.is_empty(), "{d:?}");
        assert_eq!(d.notes, expected);
    }
    let (_, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import Lib.A\nfunction f() -> Unit\n A.missingName()\nend function",
        ),
        ("Lib/A.bnt", "function hidden() -> Unit\nend function"),
    ]);
    let d = diagnostic(&out, DiagCode::E0303);
    assert!(d.notes.is_empty());
    assert!(d.helps.is_empty());
    for count in [40, 43] {
        let module = (0..count)
            .map(|i| format!("public function item{i:02}() -> Unit\nend function\n"))
            .collect::<String>();
        let (_, out, _) = resolve_files(&[
            (
                "main.bnt",
                "import A\nfunction f() -> Unit\n A.missingName()\nend function",
            ),
            ("A.bnt", &module),
        ]);
        let d = diagnostic(&out, DiagCode::E0303);
        let names = (0..40)
            .map(|i| format!("`item{i:02}`"))
            .collect::<Vec<_>>()
            .join(", ");
        assert_eq!(
            d.notes,
            [if count > 40 {
                format!("`A` has: {names}, and 3 more")
            } else {
                format!("`A` has: {names}")
            }]
        );
    }
}

#[test]
fn member_import_does_not_edit_a_conflicting_import_name() {
    let (_, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import Lib.Console\nfunction f() -> Unit\n IO.Console.writeLine(\"ok\")\nend function",
        ),
        ("Lib/Console.bnt", ""),
    ]);
    let d = diagnostic(&out, DiagCode::E0303);
    assert_eq!(d.helps.len(), 1);
    assert_eq!(
        d.helps[0].message,
        "add `import Benitoite.Unofficial.IO.Console as <name>` and use that name, since `Console` is already used in this file"
    );
    assert!(d.helps[0].edits.is_empty());
}

#[test]
fn member_assists_respect_module_identity() {
    // 作成時の関門: 同名の import と利用者のモジュールは既存のテストになく、
    // 誤った注記・取り込み案内を公開の診断で捕まえる（設計書 02-04「Errors and suggestions」）。
    let (_, out, _) = resolve_files(&[(
        "main.bnt",
        "import Benitoite.List\nfunction f() -> Unit\n bind _ <- List.lenght([])\n bind _ <- List.length([])\nend function",
    )]);
    assert!(diagnostic(&out, DiagCode::E0303).notes.is_empty());
    assert!(out.prelude_shadowed.iter().next().is_none());
    let (_, out, _) = resolve_files(&[
        (
            "main.bnt",
            "import MyApp.IO\nfunction f() -> Unit\n IO.Console.foo()\nend function",
        ),
        ("MyApp/IO.bnt", ""),
    ]);
    assert!(diagnostic(&out, DiagCode::E0303).helps.is_empty());
}

#[test]
fn prepared_named_labels_are_not_value_references_or_bindings() {
    use crate::syntax::ast::{Arg, ArgValue, Item, Name, NamedArg, Stmt};
    let source = "function f(value: Integer) -> Integer\n value\nend function\nfunction g(value: Integer) -> Integer\n f(value)\nend function";
    let (mut load, mut ids) = crate::modules::memfs::load_files(&[("main.bnt", source)]);
    assert!(load.diagnostics.is_empty(), "{:?}", load.diagnostics);
    let g = load
        .asts
        .iter_mut()
        .flat_map(|a| &mut a.decls)
        .find_map(|d| {
            let Item::Fn(f) = &mut d.item else {
                return None;
            };
            (f.name.text == "g").then_some(f)
        })
        .unwrap();
    let Stmt::Expr(Expr::Call(c)) = &mut g.body.as_mut().unwrap().stmts[0] else {
        panic!("call")
    };
    let Arg::Expr(value) = c.args.remove(0) else {
        panic!("value")
    };
    let value_id = value.id();
    c.args.push(Arg::Named(Box::new(NamedArg {
        name: Name {
            text: "unbound_label".into(),
            span: value.span(),
        },
        value: ArgValue::Expr(value),
    })));
    let resolved = super::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let binding = resolved.refs.get(value_id).unwrap();
    assert_eq!(resolved.bindings.get(*binding).unwrap().name, "value");
    assert!(
        !resolved
            .bindings
            .iter()
            .any(|(_, binding)| binding.name == "unbound_label")
    );
}

#[test]
fn prepared_function_type_names_are_unique_without_binding_values() {
    use crate::syntax::ast::{Item, Name, TypeExpr};
    for duplicate in [false, true] {
        let source = "type F = function(item: Integer, other: Integer) -> Integer";
        let (mut load, mut ids) = crate::modules::memfs::load_files(&[("main.bnt", source)]);
        assert!(load.diagnostics.is_empty());
        let alias = load
            .asts
            .iter_mut()
            .flat_map(|a| &mut a.decls)
            .find_map(|d| {
                let Item::Alias(a) = &mut d.item else {
                    return None;
                };
                (a.name.text == "F").then_some(a)
            })
            .unwrap();
        let TypeExpr::Fn(f) = &mut alias.ty else {
            panic!("function type")
        };
        f.param_names = f
            .params
            .iter()
            .enumerate()
            .map(|(i, t)| Name {
                text: if duplicate || i == 0 { "item" } else { "other" }.into(),
                span: t.span(),
            })
            .collect();
        let spans = f.param_names.iter().map(|n| n.span).collect::<Vec<_>>();
        let resolved = super::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
        let expected = if duplicate {
            vec![DiagCode::E0310]
        } else {
            vec![]
        };
        assert_eq!(
            resolved
                .diagnostics
                .iter()
                .filter_map(|d| d.code)
                .collect::<Vec<_>>(),
            expected,
            "{:?}",
            resolved.diagnostics
        );
        if duplicate {
            let d = &resolved.diagnostics[0];
            assert_eq!(d.primary.as_ref().unwrap().span, spans[1]);
            assert_eq!(d.secondary[0].span, spans[0]);
        }
    }
}

#[test]
fn prepared_record_calls_distinguish_constructor_bindings_and_preserve_name_errors() {
    for (declaration, path, expected) in [
        (
            "data Pair\n Pair\nend data",
            "Pair.Pair",
            Some(DiagCode::E0456),
        ),
        (
            "data Pair\n Pair(Integer, Integer)\nend data",
            "Pair.Pair",
            Some(DiagCode::E0456),
        ),
        (
            "data Pair\n Pair(Integer, Integer)\nend data",
            "Pair.Piar",
            Some(DiagCode::E0303),
        ),
        (
            "record Pair\n arg1: Integer\n arg2: Integer\nend record",
            "Pair",
            None,
        ),
    ] {
        let source = format!(
            "{declaration}\nfunction sample() -> Unit\n {path}(arg1: 1, arg2: 2)\nend function"
        );
        let (load, mut ids) = crate::modules::memfs::load_files(&[("main.bnt", &source)]);
        assert!(load.diagnostics.is_empty());
        let (owner, record) = load
            .asts
            .iter()
            .flat_map(|m| &m.decls)
            .find_map(|d| {
                let Item::Fn(f) = &d.item else { return None };
                if f.name.text != "sample" {
                    return None;
                }
                let Stmt::Expr(Expr::Record(e)) = &f.body.as_ref()?.stmts[0] else {
                    panic!("record expression")
                };
                Some((f.id, e))
            })
            .unwrap();
        let mut resolver =
            super::collect::Resolver::new(&load.modules, &load.asts, &load.sources, &mut ids);
        resolver.collect();
        resolver.imports();
        resolver.signatures();
        resolver.check_declarations();
        let mut ctx = resolver.contexts.get(owner).unwrap().clone();
        resolver.resolve_named_record(&mut ctx, record);
        assert_eq!(
            resolver
                .out
                .diagnostics
                .iter()
                .filter(|d| d.is_error())
                .map(|d| d.code.unwrap())
                .collect::<Vec<_>>(),
            expected.into_iter().collect::<Vec<_>>(),
            "{:?}",
            resolver.out.diagnostics
        );
        if expected == Some(DiagCode::E0456) {
            assert_eq!(
                diagnostic(&resolver.out, DiagCode::E0456)
                    .primary
                    .as_ref()
                    .unwrap()
                    .span,
                record.fields[0].name.span
            );
        }
        if expected.is_none() {
            assert_eq!(
                resolver
                    .out
                    .bindings
                    .get(*resolver.out.refs.get(record.id).unwrap())
                    .unwrap()
                    .kind,
                BindingKind::Record
            );
            for field in &record.fields {
                assert!(resolver.out.refs.get(field.id).is_some());
            }
        }
    }
}

// 名前付き注釈によるレコード構成子値の受理は、文の順序に依存しない。
// 既存の名前付き呼び出しの例には、局所・入れ子の注釈だけの境界がない。
#[test]
fn record_values_with_named_annotations_do_not_depend_on_statement_order() {
    for annotation in [
        "bind action: function(value: Integer) -> Integer <- lambda(value) return value",
        "bind action <- lambda(callback: function(value: Integer) -> Integer) return callback",
    ] {
        for body in [
            format!("bind p <- Point\n {annotation}"),
            format!("{annotation}\n bind p <- Point"),
        ] {
            let source = format!(
                "record Point\n value: Integer\nend record\nfunction sample() -> Unit\n {body}\n ()\nend function"
            );
            let (_, out, _) = resolve_files(&[("main.bnt", &source)]);
            assert!(out.diagnostics.is_empty(), "{body}: {:?}", out.diagnostics);
        }
    }
}

// 四問: 公開型の受け渡しと内部表現へのアクセスの境界を、実際の名前解決の出力で守る。
// 値化・穴・パイプ・パターンのいずれかが共通判定を迂回すれば失敗する。
// 従来の公開検査は型名と内部表現を分けず、この契約を検査できない。公開入口だけを使う。
#[test]
fn opaque_representation_is_private_to_its_declaring_module() {
    let module = "@opaque\npublic record Positive[T]\n raw: T\nend record\n\n@opaque\npublic(package) data Secret\n A(Integer)\n B\nend data\n\n@opaque\npublic data Token\n Token(Integer)\nend data\n";
    for (body, code) in [
        ("bind _ <- P.Positive(raw: 1)", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive(..x, raw: 1)", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive(_)", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive.raw(x)", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive.raw", Some(DiagCode::E0340)),
        ("bind _ <- P.Positive.raw(_)", Some(DiagCode::E0340)),
        ("bind _ <- x |> P.Positive.raw()", Some(DiagCode::E0340)),
        ("bind P.Positive(raw: y) <- x", Some(DiagCode::E0340)),
        (
            "match x with\n case P.Positive(_) -> ()\nend match",
            Some(DiagCode::E0340),
        ),
        ("bind _ <- P.Secret.A(1)", Some(DiagCode::E0340)),
        ("bind _ <- P.Secret.A", Some(DiagCode::E0340)),
        ("bind _ <- P.Secret.A(_)", Some(DiagCode::E0340)),
        ("bind _ <- 1 |> P.Secret.A()", Some(DiagCode::E0340)),
        (
            "match s with\n case P.Secret.A(_) -> ()\n case _ -> ()\nend match",
            Some(DiagCode::E0340),
        ),
        ("bind _ <- P.Token(1)", Some(DiagCode::E0340)),
        ("bind _ <- P.Secret.missing", Some(DiagCode::E0303)),
        ("bind _ <- x\nmatch s with\n case _ -> ()\nend match", None),
    ] {
        for import in ["import Positive as P", "import Positive"] {
            let source = format!(
                "{import}\ntype Alias = P.Positive[Integer]\nfunction f(x: Alias, s: P.Secret) -> Unit\n{body}\nend function\n"
            );
            let source = if import == "import Positive" {
                source.replace("P.", "Positive.")
            } else {
                source
            };
            let (_, out, _) = resolve_files(&[("main.bnt", &source), ("Positive.bnt", module)]);
            let errors: Vec<_> = out.diagnostics.iter().filter(|d| d.is_error()).collect();
            if let Some(code) = code {
                assert_eq!(errors.len(), 1, "{body}: {errors:?}");
                assert_eq!(errors[0].code, Some(code), "{body}: {errors:?}");
                if code == DiagCode::E0340 {
                    assert_eq!(errors[0].secondary.len(), 1);
                    assert!(!errors[0].helps.is_empty());
                }
            } else {
                assert!(errors.is_empty(), "{body}: {errors:?}");
            }
        }
    }
}

#[test]
fn refinement_binder_rejects_same_parameter_name() {
    // 束縛名が同じ関数の引数名と同じなら、述語の中のその名前が引数でなく束縛名を指す。
    // 取り違えを型検査へ渡さず、名前解決で拒む。
    let source = "function f(x: Integer{x | 0 < x}) -> Integer\n  return x\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0341);
    assert_eq!(primary(&load, &out, DiagCode::E0341), "x");
    assert_eq!(d.secondary.len(), 1);
    assert_eq!(snippet(&load, d.secondary[0].span), "x");

    // 束縛名を引数の名前と変えれば、述語の中で束縛名を使える。
    let accepted = "function f(x: Integer{v | 0 < v}) -> Integer\n  return x\nend function";
    let (_, out, _) = resolve_files(&[("main.bnt", accepted)]);
    clean(&out);
}

#[test]
fn later_parameter_reference_is_rejected() {
    // 引数の型は、その引数より前の引数だけを値として参照できる。
    // 後の引数を参照すると、その型を書く位置ではまだ値が定まっていない。
    let source =
        "function f(n: Integer{k | k <= m}, m: Integer) -> Integer\n  return m\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0342);
    assert_eq!(primary(&load, &out, DiagCode::E0342), "m");
    assert_eq!(d.secondary.len(), 1);
    assert_eq!(snippet(&load, d.secondary[0].span), "m");

    // 前の引数を参照する形は通る。
    let accepted =
        "function f(m: Integer, n: Integer{k | k <= m}) -> Integer\n  return n\nend function";
    let (_, out, _) = resolve_files(&[("main.bnt", accepted)]);
    clean(&out);
}

#[test]
fn result_type_sees_all_parameters() {
    // 結果型の篩は全ての引数を参照でき、その名前は引数の束縛へ解ける。
    let source = "function f(n: Integer) -> Integer{r | r <= n}\n  return n\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let f = function(&load, "f");
    let TypeExpr::Refined(ret) = &f.ret else {
        panic!("result type is not refined: {:?}", f.ret);
    };
    assert!(matches!(
        out.bindings
            .iter()
            .find(|(_, b)| b.kind == BindingKind::RefinementBinder)
            .map(|(_, b)| b.name.as_str()),
        Some("r")
    ));
    let Expr::Binary(comparison) = ret.pred.as_ref() else {
        panic!("predicate is not a comparison: {:?}", ret.pred);
    };
    let Expr::Name(n) = comparison.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", comparison.rhs);
    };
    let (_, binding) = reference(&out, n.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));
    assert_eq!(binding.name, "n");
}

#[test]
fn refinement_in_annotation_sees_local_bindings() {
    // 本体の中の注釈の篩は、その位置で見える局所の束縛と関数の引数を値として引ける。
    let source = "function f(x: Integer) -> Integer\n  bind a: Integer <- x\n  bind y: Integer{v | a < v and v < x} <- a\n  return y\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let f = function(&load, "f");
    let body = f.body.as_ref().expect("f has no body");
    let Stmt::Bind(annotation) = &body.stmts[1] else {
        panic!("expected the annotated bind: {:?}", body.stmts[1]);
    };
    let Some(TypeExpr::Refined(refined)) = &annotation.ty else {
        panic!("annotation is not refined: {:?}", annotation.ty);
    };
    let Expr::Binary(and) = refined.pred.as_ref() else {
        panic!("predicate is not a conjunction: {:?}", refined.pred);
    };
    let Expr::Binary(left) = and.lhs.as_ref() else {
        panic!("left predicate is not a comparison: {:?}", and.lhs);
    };
    let Expr::Name(a) = left.lhs.as_ref() else {
        panic!("left operand is not a name: {:?}", left.lhs);
    };
    let Expr::Binary(right) = and.rhs.as_ref() else {
        panic!("right predicate is not a comparison: {:?}", and.rhs);
    };
    let Expr::Name(v) = right.lhs.as_ref() else {
        panic!("middle operand is not a name: {:?}", right.lhs);
    };
    let Expr::Name(x) = right.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", right.rhs);
    };
    let (_, a_binding) = reference(&out, a.id);
    assert_eq!(a_binding.kind, BindingKind::Local(LocalKind::BindVar));
    let (_, v_binding) = reference(&out, v.id);
    assert_eq!(v_binding.kind, BindingKind::RefinementBinder);
    let (_, x_binding) = reference(&out, x.id);
    assert_eq!(x_binding.kind, BindingKind::Local(LocalKind::Param));

    // 見えない名前は、既存の未定義の名前の誤りになる。
    let source = "function f(x: Integer) -> Integer\n  bind y: Integer{v | v < missing} <- x\n  return y\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0301);
    assert_eq!(primary(&load, &out, DiagCode::E0301), "missing");
    assert!(d.secondary.is_empty(), "{d:?}");

    // 構築器の注釈も、その位置で見える局所の値を値の文脈にする。
    let source = "import Benitoite.ListBuilder as LB\nfunction f(x: Integer) -> Unit\n  bind xs: LB[Integer{v | 0 < v and v < x}] <- LB.new()\n  ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let f = function(&load, "f");
    let Stmt::Bind(annotation) = &f.body.as_ref().expect("f has no body").stmts[0] else {
        panic!("expected the builder bind");
    };
    let Some(TypeExpr::Named(builder)) = &annotation.ty else {
        panic!("builder annotation is not named: {:?}", annotation.ty);
    };
    let [TypeExpr::Refined(element)] = builder.args.as_slice() else {
        panic!("builder element is not refined: {:?}", builder.args);
    };
    let Expr::Binary(and) = element.pred.as_ref() else {
        panic!("predicate is not a conjunction: {:?}", element.pred);
    };
    let Expr::Binary(right) = and.rhs.as_ref() else {
        panic!("right predicate is not a comparison: {:?}", and.rhs);
    };
    let Expr::Name(x) = right.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", right.rhs);
    };
    let (_, binding) = reference(&out, x.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));
    assert_eq!(binding.name, "x");

    // 本体の型注釈で、関数の引数を隠す束縛名を拒否する（設計書 01-03「Shadowing」）。
    let source = "function f(x: Integer) -> Integer\n  bind y: Integer{x | 0 < x} <- x\n  return y\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0341);
    assert_eq!(primary(&load, &out, DiagCode::E0341), "x");
    assert_eq!(d.secondary.len(), 1, "{d:?}");
    assert_eq!(snippet(&load, d.secondary[0].span), "x");

    // 局所の `bind` の変数と同じ束縛名は、`bind` が外側の局所を隠す既存の
    // 扱いに揃えて診断しない。述語の中の名前は束縛名を指す。
    let source = "function f(x: Integer) -> Integer\n  bind a: Integer <- x\n  bind y: Integer{a | 0 < a} <- a\n  return y\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let f = function(&load, "f");
    let Stmt::Bind(annotation) = &f.body.as_ref().expect("f has no body").stmts[1] else {
        panic!("expected the annotated bind");
    };
    let Some(TypeExpr::Refined(refined)) = &annotation.ty else {
        panic!("annotation is not refined: {:?}", annotation.ty);
    };
    let Expr::Binary(comparison) = refined.pred.as_ref() else {
        panic!("predicate is not a comparison: {:?}", refined.pred);
    };
    let Expr::Name(a) = comparison.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", comparison.rhs);
    };
    let (_, binding) = reference(&out, a.id);
    assert_eq!(binding.kind, BindingKind::RefinementBinder);
}

#[test]
fn refinement_in_constant_and_constructor_field_is_resolved() {
    // 定数の型と data の構成子の欄と `implement` の対象の篩は、その位置で見える
    // 定数と関数を値として引ける。
    let source = "const base: Integer = 2\nfunction limit() -> Integer\n  return 5\nend function\nconst c: Integer{k | base < k and k < limit()} = 3\n\ndata Box\n  Box(Integer{v | v < base})\nend data\n\ntrait C[T]\n  function m(x: T) -> Unit\nend trait\n\nimplement C[Integer{v | v < base}]\n  function m(x: Integer) -> Unit\n    ()\n  end function\nend implement\n\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let module = entry(&load);

    let constant = module
        .decls
        .iter()
        .find_map(|decl| {
            if let Item::Const(c) = &decl.item
                && c.name.text == "c"
            {
                Some(c)
            } else {
                None
            }
        })
        .expect("constant c is missing");
    let TypeExpr::Refined(refined) = &constant.ty else {
        panic!("constant type is not refined: {:?}", constant.ty);
    };
    let Expr::Binary(and) = refined.pred.as_ref() else {
        panic!("predicate is not a conjunction: {:?}", refined.pred);
    };
    let Expr::Binary(left) = and.lhs.as_ref() else {
        panic!("left predicate is not a comparison: {:?}", and.lhs);
    };
    let Expr::Name(base) = left.lhs.as_ref() else {
        panic!("left operand is not a name: {:?}", left.lhs);
    };
    let Expr::Binary(right) = and.rhs.as_ref() else {
        panic!("right predicate is not a comparison: {:?}", and.rhs);
    };
    let Expr::Call(call) = right.rhs.as_ref() else {
        panic!("right operand is not a call: {:?}", right.rhs);
    };
    let Expr::Name(limit) = call.callee.as_ref() else {
        panic!("call target is not a name: {:?}", call.callee);
    };
    let (_, base_binding) = reference(&out, base.id);
    assert_eq!(base_binding.kind, BindingKind::Const);
    let (_, limit_binding) = reference(&out, limit.id);
    assert_eq!(limit_binding.kind, BindingKind::Fn);

    let data = module
        .decls
        .iter()
        .find_map(|decl| {
            if let Item::Data(d) = &decl.item
                && d.name.text == "Box"
            {
                Some(d)
            } else {
                None
            }
        })
        .expect("data Box is missing");
    let TypeExpr::Refined(field) = &data.variants[0].fields[0] else {
        panic!(
            "constructor field is not refined: {:?}",
            data.variants[0].fields[0]
        );
    };
    let Expr::Binary(comparison) = field.pred.as_ref() else {
        panic!("field predicate is not a comparison: {:?}", field.pred);
    };
    let Expr::Name(base) = comparison.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", comparison.rhs);
    };
    let (_, base_binding) = reference(&out, base.id);
    assert_eq!(base_binding.kind, BindingKind::Const);

    let implementation = module
        .decls
        .iter()
        .find_map(|decl| {
            if let Item::Impl(i) = &decl.item {
                Some(i)
            } else {
                None
            }
        })
        .expect("implementation is missing");
    let TypeExpr::Refined(target) = &implementation.target else {
        panic!("target is not refined: {:?}", implementation.target);
    };
    let Expr::Binary(comparison) = target.pred.as_ref() else {
        panic!("target predicate is not a comparison: {:?}", target.pred);
    };
    let Expr::Name(base) = comparison.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", comparison.rhs);
    };
    let (_, base_binding) = reference(&out, base.id);
    assert_eq!(base_binding.kind, BindingKind::Const);

    // data の構成子の欄は、前の欄の名前を値にしない。欄の型が導入する名前は
    // その欄の篩の束縛名だけで、次の欄からは見えない。record の欄だけが前の欄を
    // 参照できる（設計書 02-04「Name lookup」）。
    for (what, source, name) in [
        (
            "previous binder",
            "data Pair\n  Pair(Integer{first | 0 < first}, Integer{second | first < second})\nend data\nfunction main() -> Unit\n  return ()\nend function",
            "first",
        ),
        (
            "record field",
            "record Span\n  low: Integer\nend record\ndata D\n  D(Integer{v | low < v})\nend data\nfunction main() -> Unit\n  return ()\nend function",
            "low",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{what}: {:?}", out.diagnostics);
        let d = diagnostic(&out, DiagCode::E0301);
        assert_eq!(primary(&load, &out, DiagCode::E0301), name, "{what}");
        assert!(d.secondary.is_empty(), "{what}: {d:?}");
    }
}

#[test]
fn value_argument_application_is_resolved_in_context() {
    // 型の中の値引数の適用の式は、その型を書いた位置の値の文脈で解く。
    let source = "type Window(n: Integer) = Integer{i | 0 <= i and i < n}\n\nfunction earlier(n: Integer, w: Window(n)) -> Integer\n  return w\nend function\n\nfunction result(n: Integer) -> Window(n)\n  return 0\nend function\n\nfunction body(n: Integer) -> Integer\n  bind a: Integer <- n\n  bind w: Window(a) <- 0\n  return w\nend function\n\nrecord R\n  n: Integer\n  w: Window(n)\nend record\n\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);

    // 関数の引数の型では、前の引数を値として引ける。
    let earlier = function(&load, "earlier");
    let Some(TypeExpr::Named(window)) = &earlier.params[1].ty else {
        panic!("parameter is not Window: {:?}", earlier.params[1].ty);
    };
    let [argument] = window.value_args.as_deref().unwrap_or(&[]) else {
        panic!("expected one value argument: {:?}", window.value_args);
    };
    let Some(Expr::Name(n)) = argument.expr() else {
        panic!("value argument is not a name: {:?}", argument);
    };
    let (_, binding) = reference(&out, n.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));
    assert_eq!(binding.name, "n");

    // 結果型では、全ての引数を値として引ける。
    let result = function(&load, "result");
    let TypeExpr::Named(window) = &result.ret else {
        panic!("result is not Window: {:?}", result.ret);
    };
    let [argument] = window.value_args.as_deref().unwrap_or(&[]) else {
        panic!("expected one value argument: {:?}", window.value_args);
    };
    let Some(Expr::Name(n)) = argument.expr() else {
        panic!("value argument is not a name: {:?}", argument);
    };
    let (_, binding) = reference(&out, n.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));

    // 本体の中の注釈では、見える局所の束縛を値として引ける。
    let body = function(&load, "body");
    let Stmt::Bind(annotation) = &body.body.as_ref().expect("body has no body").stmts[1] else {
        panic!("expected the annotated bind");
    };
    let Some(TypeExpr::Named(window)) = &annotation.ty else {
        panic!("annotation is not Window: {:?}", annotation.ty);
    };
    let [argument] = window.value_args.as_deref().unwrap_or(&[]) else {
        panic!("expected one value argument: {:?}", window.value_args);
    };
    let Some(Expr::Name(a)) = argument.expr() else {
        panic!("value argument is not a name: {:?}", argument);
    };
    let (_, binding) = reference(&out, a.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::BindVar));

    // record の欄の型では、前の欄を値として引ける。
    let record = record(&load, "R");
    let TypeExpr::Named(window) = &record.fields[1].ty else {
        panic!("field is not Window: {:?}", record.fields[1].ty);
    };
    let [argument] = window.value_args.as_deref().unwrap_or(&[]) else {
        panic!("expected one value argument: {:?}", window.value_args);
    };
    let Some(Expr::Name(n)) = argument.expr() else {
        panic!("value argument is not a name: {:?}", argument);
    };
    let (_, binding) = reference(&out, n.id);
    assert!(matches!(binding.kind, BindingKind::Field { index: 0, .. }));
    assert_eq!(binding.name, "n");

    // `uses` の中の型引数でも、全ての引数を値として引ける。
    let source = "import Benitoite.Unofficial.Failure\ntype Window(n: Integer) = Integer{i | 0 <= i and i < n}\nfunction uses_param(n: Integer) -> Unit uses Failure.Fail[Window(n)]\n  ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let uses_param = function(&load, "uses_param");
    let uses = uses_param.uses.as_ref().expect("uses_param has no uses");
    let [effect] = uses.effects.as_slice() else {
        panic!("expected one effect: {:?}", uses.effects);
    };
    let args = effect.args.as_ref().expect("Failure.Fail has no args");
    let [TypeExpr::Named(window)] = args.as_slice() else {
        panic!("effect argument is not Window: {:?}", args);
    };
    let [argument] = window.value_args.as_deref().unwrap_or(&[]) else {
        panic!("expected one value argument: {:?}", window.value_args);
    };
    let Some(Expr::Name(n)) = argument.expr() else {
        panic!("value argument is not a name: {:?}", argument);
    };
    let (_, binding) = reference(&out, n.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));

    // 後の引数の型では、後の引数を値として引けない。
    let source = "type Window(n: Integer) = Integer{i | 0 <= i and i < n}\nfunction late(w: Window(n), n: Integer) -> Integer\n  return 0\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0342);
    assert_eq!(primary(&load, &out, DiagCode::E0342), "n");
    assert_eq!(d.secondary.len(), 1, "{d:?}");
    assert_eq!(snippet(&load, d.secondary[0].span), "n");
}

#[test]
fn alias_value_parameter_is_visible_in_body() {
    // 別名の本体の篩は、宣言した値引数を値として引ける。値引数の型は値引数について
    // 閉じているので、前の値引数も後の値引数も参照できない。
    let source = "type Window[T](n: Integer) = List[T]{xs | List.length(xs) = n}\nfunction main() -> Unit\n  return ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let alias = alias(&load, "Window");
    let TypeExpr::Refined(body) = &alias.ty else {
        panic!("alias body is not refined: {:?}", alias.ty);
    };
    let Expr::Binary(comparison) = body.pred.as_ref() else {
        panic!("predicate is not a comparison: {:?}", body.pred);
    };
    let Expr::Name(n) = comparison.rhs.as_ref() else {
        panic!("right operand is not a name: {:?}", comparison.rhs);
    };
    let (_, binding) = reference(&out, n.id);
    assert_eq!(binding.kind, BindingKind::Local(LocalKind::Param));
    assert_eq!(binding.name, "n");

    // 値引数の型の中では、前の値引数も後の値引数も参照できない。自分自身も同じである。
    for (what, source, name) in [
        (
            "later",
            "type Window[T](n: Integer{k | k <= m}, m: Integer) = List[T]{xs | List.length(xs) = n}\nfunction main() -> Unit\n  return ()\nend function",
            "m",
        ),
        (
            "earlier",
            "type Window[T](n: Integer, m: Integer{k | k <= n}) = List[T]{xs | List.length(xs) = n}\nfunction main() -> Unit\n  return ()\nend function",
            "n",
        ),
        (
            "self",
            "type Window[T](n: Integer{k | k <= n}) = List[T]{xs | List.length(xs) = n}\nfunction main() -> Unit\n  return ()\nend function",
            "n",
        ),
        (
            "lambda",
            "type W(n: Integer, m: Integer{k | (lambda(q: Integer{z | z < n}) return q end lambda)(k) = k}) = Integer\nfunction main() -> Unit\n  return ()\nend function",
            "n",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        assert_eq!(out.diagnostics.len(), 1, "{what}: {:?}", out.diagnostics);
        let d = diagnostic(&out, DiagCode::E0346);
        assert_eq!(primary(&load, &out, DiagCode::E0346), name, "{what}");
        assert_eq!(d.secondary.len(), 1, "{what}: {d:?}");
        assert_eq!(snippet(&load, d.secondary[0].span), name, "{what}");
    }

    // 束縛名が値引数の名前と同じなら E0341 にする。
    let source = "type Window[T](n: Integer{n | 0 < n}) = Integer{x | 0 < x}\nfunction main() -> Unit\n  return ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0341);
    assert_eq!(primary(&load, &out, DiagCode::E0341), "n");
    assert_eq!(d.secondary.len(), 1);
    assert_eq!(snippet(&load, d.secondary[0].span), "n");
}

#[test]
fn record_field_refers_to_earlier_field() {
    // record の欄の型の篩は、その欄より前の欄の名前を値として引ける。
    let source = "record Span\n  low: Integer\n  high: Integer{h | low <= h}\nend record\nfunction main() -> Unit\n  return ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let record = record(&load, "Span");
    let TypeExpr::Refined(high) = &record.fields[1].ty else {
        panic!("field type is not refined: {:?}", record.fields[1].ty);
    };
    let Expr::Binary(comparison) = high.pred.as_ref() else {
        panic!("predicate is not a comparison: {:?}", high.pred);
    };
    let Expr::Name(low) = comparison.lhs.as_ref() else {
        panic!("left operand is not a name: {:?}", comparison.lhs);
    };
    let (_, binding) = reference(&out, low.id);
    assert!(matches!(binding.kind, BindingKind::Field { index: 0, .. }));
    assert_eq!(binding.name, "low");
}

#[test]
fn record_field_cannot_refer_to_later_field() {
    // 後ろの欄と自分自身は、その欄の型を書く位置ではまだ値として定まっていない。
    for fields in [
        "low: Integer{h | h <= high}\n  high: Integer",
        "low: Integer\n  high: Integer{h | h <= high}",
    ] {
        let source = format!(
            "record Span\n  {fields}\nend record\nfunction main() -> Unit\n  return ()\nend function"
        );
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1, "{fields}: {:?}", out.diagnostics);
        let d = diagnostic(&out, DiagCode::E0343);
        assert_eq!(primary(&load, &out, DiagCode::E0343), "high");
        assert_eq!(d.secondary.len(), 1);
        assert_eq!(snippet(&load, d.secondary[0].span), "high");
    }
}

#[test]
fn refinement_binder_rejects_same_field_name() {
    // 束縛名が欄の名前と同じなら、述語の中のその名前が欄でなく束縛名を指す。
    let source = "record Span\n  low: Integer\n  high: Integer{high | 0 < high}\nend record\nfunction main() -> Unit\n  return ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0344);
    assert_eq!(primary(&load, &out, DiagCode::E0344), "high");
    assert_eq!(d.secondary.len(), 1);
    assert_eq!(snippet(&load, d.secondary[0].span), "high");
}

#[test]
fn range_parameter_resolves_in_scoped_type_and_effect() {
    // 範囲付きの値型の添字と範囲付きのエフェクトの引数の中の大文字の名前を、
    // 宣言した範囲パラメータへ解く。関数型の中も同じである
    // （設計書 02-04「Resolving scope arguments」）。
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\nfunction read[range R: path](path: Scope.PathIn[R], f: function(path: Scope.PathIn[R]) -> Unit uses File.Read[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction request[range E: endpoint](request: Http.RequestIn[E]) -> Unit uses Http.Connect[E]\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);

    let read = function(&load, "read");
    let Some(path_type) = &read.params[0].ty else {
        panic!("expected Scope.PathIn: {:?}", read.params[0].ty);
    };
    let TypeExpr::Named(path_in) = path_type else {
        panic!("expected Scope.PathIn: {:?}", path_type);
    };
    let [TypeExpr::Named(path_range)] = path_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", path_in.args);
    };
    let (_, binding) = reference(&out, path_range.id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    assert_eq!(binding.name, "R");

    let Some(function_parameter) = &read.params[1].ty else {
        panic!("expected a function type: {:?}", read.params[1].ty);
    };
    let TypeExpr::Fn(function_type) = function_parameter else {
        panic!("expected a function type: {:?}", function_parameter);
    };
    let TypeExpr::Named(inner_path) = &function_type.params[0] else {
        panic!("expected Scope.PathIn: {:?}", function_type.params[0]);
    };
    let [TypeExpr::Named(inner_range)] = inner_path.args.as_slice() else {
        panic!("expected one range argument: {:?}", inner_path.args);
    };
    let (_, binding) = reference(&out, inner_range.id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));

    let inner_uses = function_type.uses.as_ref().expect("expected uses");
    let [inner_effect] = inner_uses.effects.as_slice() else {
        panic!("expected one effect: {:?}", inner_uses.effects);
    };
    let inner_args = inner_effect.args.as_ref().expect("expected range args");
    let [TypeExpr::Named(inner_effect_range)] = inner_args.as_slice() else {
        panic!("expected one range argument: {:?}", inner_args);
    };
    let (_, binding) = reference(&out, inner_effect_range.id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));

    let uses = read.uses.as_ref().expect("expected uses");
    let [effect] = uses.effects.as_slice() else {
        panic!("expected one effect: {:?}", uses.effects);
    };
    let args = effect.args.as_ref().expect("expected range args");
    let [TypeExpr::Named(effect_range)] = args.as_slice() else {
        panic!("expected one range argument: {:?}", args);
    };
    let (_, binding) = reference(&out, effect_range.id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));

    let request = function(&load, "request");
    let Some(request_type) = &request.params[0].ty else {
        panic!("expected Http.RequestIn: {:?}", request.params[0].ty);
    };
    let TypeExpr::Named(request_in) = request_type else {
        panic!("expected Http.RequestIn: {:?}", request_type);
    };
    let [TypeExpr::Named(request_range)] = request_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", request_in.args);
    };
    let (_, binding) = reference(&out, request_range.id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    assert_eq!(binding.name, "E");
}

#[test]
fn range_parameter_mixes_with_closed_atom() {
    // 範囲パラメータと閉じた原子を同じ角括弧に並べても、名前は範囲パラメータへ解き、
    // 閉じた原子は捨てずに残す。混在の群は開いた範囲なので閉じた範囲の表には置かない
    // （設計書 02-04「Resolving scope arguments」）。
    let source = "import Benitoite.Unofficial.IO.File\nfunction read[range R: path]() -> Unit uses File.Read[\"/closed/**\"], File.Read[R, \"/tmp/**\"]\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let read = function(&load, "read");
    let uses = read.uses.as_ref().expect("expected uses");
    let [closed_effect, name_effect, mixed_closed] = uses.effects.as_slice() else {
        panic!("expected three effects: {:?}", uses.effects);
    };
    let scope = name_effect
        .scope
        .as_deref()
        .expect("expected scope arguments");
    let [name] = scope.selected() else {
        panic!("expected one name: {:?}", scope.selected());
    };
    let crate::syntax::ast::ScopeArgKind::Name { name: text, id } = &name.kind else {
        panic!("expected a name: {:?}", name);
    };
    assert_eq!(text, "R");
    let (_, binding) = reference(&out, *id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    let mixed_scope = mixed_closed
        .scope
        .as_deref()
        .expect("expected scope arguments");
    let [closed] = mixed_scope.selected() else {
        panic!("expected one closed atom: {:?}", mixed_scope.selected());
    };
    assert!(
        matches!(
            &closed.kind,
            crate::syntax::ast::ScopeArgKind::String(value) if value == "/tmp/**"
        ),
        "{:?}",
        closed.kind
    );
    // 閉じた原子だけの群は閉じた範囲として表に載るが、名前だけの原子は載らない。
    // 閉じた原子だけの範囲を混在の群の範囲として扱うと、実際より狭い範囲になる。
    assert!(
        out.scopes.get(closed_effect.id).is_some(),
        "{:?}",
        out.scopes
    );
    assert!(out.scopes.get(name_effect.id).is_none(), "{:?}", out.scopes);
    assert!(
        out.scopes.get(mixed_closed.id).is_some(),
        "{:?}",
        out.scopes
    );

    // 範囲付きの値型の添字でも、名前は範囲パラメータへ解き、閉じた原子を残す。
    let source = "import Benitoite.Unofficial.Scope\nfunction read[range R: path](path: Scope.PathIn[R, \"/data/**\"]) -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let read = function(&load, "read");
    let Some(ty) = &read.params[0].ty else {
        panic!("expected a parameter type: {source}");
    };
    let TypeExpr::Named(path_in) = ty else {
        panic!("expected Scope.PathIn: {source}: {ty:?}");
    };
    let scope = path_in.scope.as_deref().expect("expected scope arguments");
    let [name, closed] = scope.items.as_ref() else {
        panic!("expected two scope arguments: {:?}", scope.items);
    };
    let crate::syntax::ast::ScopeArgKind::Name { name: text, id } = &name.kind else {
        panic!("expected a name: {:?}", name);
    };
    assert_eq!(text, "R");
    let (_, binding) = reference(&out, *id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    assert!(
        matches!(
            &closed.kind,
            crate::syntax::ast::ScopeArgKind::String(value) if value == "/data/**"
        ),
        "{:?}",
        closed.kind
    );
    assert!(out.scopes.get(path_in.id).is_none(), "{:?}", out.scopes);
    assert!(out.scopes.get(*id).is_none(), "{:?}", out.scopes);

    // 名前を含む群でも、閉じた原子の形の誤りは今までどおり報告する。閉じた原子を
    // 検査せずに捨てると、誤った範囲を後で読むことになる。相対形を受けるため、
    // Lean の parseBasedRest が拒否する親要素を不正な入力に使う。
    let source = "import Benitoite.Unofficial.IO.File\nfunction read[range R: path]() -> Unit uses File.Read[R, \"data/../invalid\"]\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0520);
    assert_eq!(primary(&load, &out, DiagCode::E0520), "\"data/../invalid\"");
    let read = function(&load, "read");
    let uses = read.uses.as_ref().expect("expected uses");
    let [name_effect, closed_effect] = uses.effects.as_slice() else {
        panic!("expected two effects: {:?}", uses.effects);
    };
    assert!(out.scopes.get(name_effect.id).is_none(), "{:?}", out.scopes);
    assert!(
        out.scopes.get(closed_effect.id).is_none(),
        "{:?}",
        out.scopes
    );
    assert!(d.primary.is_some(), "{d:?}");
}

#[test]
fn range_parameter_passes_to_alias() {
    // 範囲パラメータを宣言した型の別名へ `MyPath[R]` と渡す形を、呼出し元の範囲
    // パラメータへ解く。別名の本体の範囲パラメータは、別名自身の宣言の束縛である
    // （設計書 02-04「Resolving scope arguments」、01-06「Type aliases (first release)」）。
    let source = "import Benitoite.Unofficial.Scope\ntype MyPath[range R: path] = Scope.PathIn[R]\nfunction f[range R: path](p: MyPath[R]) -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let alias = alias(&load, "MyPath");
    let TypeExpr::Named(path_in) = &alias.ty else {
        panic!("expected Scope.PathIn: {:?}", alias.ty);
    };
    let [TypeExpr::Named(body_range)] = path_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", path_in.args);
    };
    let (_, body_binding) = reference(&out, body_range.id);
    let BindingKind::RangeParam {
        owner: body_owner, ..
    } = body_binding.kind
    else {
        panic!("expected a range parameter: {:?}", body_binding.kind);
    };
    assert_eq!(body_owner, alias.id);

    let f = function(&load, "f");
    let Some(parameter) = &f.params[0].ty else {
        panic!("expected MyPath: {:?}", f.params[0].ty);
    };
    let TypeExpr::Named(my_path) = parameter else {
        panic!("expected MyPath: {:?}", parameter);
    };
    let [TypeExpr::Named(argument)] = my_path.args.as_slice() else {
        panic!("expected one range argument: {:?}", my_path.args);
    };
    let (_, argument_binding) = reference(&out, argument.id);
    let BindingKind::RangeParam { owner, .. } = argument_binding.kind else {
        panic!("expected a range parameter: {:?}", argument_binding.kind);
    };
    assert_eq!(owner, f.id);
    assert_ne!(body_owner, owner);
}

#[test]
fn range_parameter_resolves_in_trait_method() {
    // 型クラスのメソッドの宣言でも範囲パラメータを宣言でき、その引数の型と `uses`
    // の範囲の位置から、メソッド自身の束縛へ解ける（設計書 02-04「Declaration checks」）。
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Store[A]\n  function load[range R: path](x: A, path: Scope.PathIn[R]) -> String uses File.Read[R]\nend trait\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let Item::Trait(trait_) = &entry(&load).decls[0].item else {
        panic!("expected a trait: {source}");
    };
    let method = &trait_.methods[0];
    let [range] = method.type_params.as_slice() else {
        panic!("expected one range parameter: {:?}", method.type_params);
    };
    let owner = *out
        .decls
        .get(range.id)
        .expect("the range parameter is not declared");
    let Some(binding) = out.bindings.get(owner) else {
        panic!("the range parameter has no binding");
    };
    assert!(
        matches!(binding.kind, BindingKind::RangeParam { owner: method_owner, index: 0 } if method_owner == method.id),
        "{binding:?}"
    );

    let Some(parameter) = &method.params[1].ty else {
        panic!("expected a parameter type: {source}");
    };
    let TypeExpr::Named(path_in) = parameter else {
        panic!("expected Scope.PathIn: {parameter:?}");
    };
    let [TypeExpr::Named(argument)] = path_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", path_in.args);
    };
    assert_eq!(reference(&out, argument.id).0, owner);

    let uses = method.uses.as_ref().expect("expected uses");
    let [effect] = uses.effects.as_slice() else {
        panic!("expected one effect: {:?}", uses.effects);
    };
    let args = effect.args.as_ref().expect("expected range args");
    let [TypeExpr::Named(effect_range)] = args.as_slice() else {
        panic!("expected one range argument: {:?}", args);
    };
    assert_eq!(reference(&out, effect_range.id).0, owner);
}

#[test]
fn range_parameter_resolves_in_impl_method() {
    // 実装のメソッドの定義でも範囲パラメータを宣言でき、その引数の型と `uses` の
    // 範囲の位置から、実装のメソッド自身の束縛へ解ける
    // （設計書 02-04「Declaration checks」）。
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Store[A]\n  function load[range R: path](x: A, path: Scope.PathIn[R]) -> String uses File.Read[R]\nend trait\nimplement Store[Integer]\n  function load[range R: path](x: Integer, path: Scope.PathIn[R]) -> String uses File.Read[R]\n    return \"\"\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let Item::Impl(implementation) = &entry(&load).decls[1].item else {
        panic!("expected an implementation: {source}");
    };
    let f = &implementation.fns[0].decl;
    let [range] = f.type_params.as_slice() else {
        panic!("expected one range parameter: {:?}", f.type_params);
    };
    let owner = *out
        .decls
        .get(range.id)
        .expect("the range parameter is not declared");
    let Some(binding) = out.bindings.get(owner) else {
        panic!("the range parameter has no binding");
    };
    assert!(
        matches!(binding.kind, BindingKind::RangeParam { owner: method_owner, index: 0 } if method_owner == f.id),
        "{binding:?}"
    );

    let Some(parameter) = &f.params[1].ty else {
        panic!("expected a parameter type: {source}");
    };
    let TypeExpr::Named(path_in) = parameter else {
        panic!("expected Scope.PathIn: {parameter:?}");
    };
    let [TypeExpr::Named(argument)] = path_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", path_in.args);
    };
    assert_eq!(reference(&out, argument.id).0, owner);

    let uses = f.uses.as_ref().expect("expected uses");
    let [effect] = uses.effects.as_slice() else {
        panic!("expected one effect: {:?}", uses.effects);
    };
    let args = effect.args.as_ref().expect("expected range args");
    let [TypeExpr::Named(effect_range)] = args.as_slice() else {
        panic!("expected one range argument: {:?}", args);
    };
    assert_eq!(reference(&out, effect_range.id).0, owner);
}

#[test]
fn range_parameter_resolves_in_effect_operation() {
    // 利用者のエフェクトの操作の宣言でも範囲パラメータを宣言でき、その引数の型の
    // 範囲の位置から、操作自身の束縛へ解ける（設計書 02-04「Declaration checks」）。
    let source = "import Benitoite.Unofficial.Scope\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> String\nend effect\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let Item::Effect(effect) = &entry(&load).decls[0].item else {
        panic!("expected an effect: {source}");
    };
    let op = &effect.ops[0];
    let [range] = op.type_params.as_slice() else {
        panic!("expected one range parameter: {:?}", op.type_params);
    };
    let owner = *out
        .decls
        .get(range.id)
        .expect("the range parameter is not declared");
    let Some(binding) = out.bindings.get(owner) else {
        panic!("the range parameter has no binding");
    };
    assert!(
        matches!(binding.kind, BindingKind::RangeParam { owner: op_owner, index: 0 } if op_owner == op.id),
        "{binding:?}"
    );

    let Some(parameter) = &op.params[0].ty else {
        panic!("expected a parameter type: {source}");
    };
    let TypeExpr::Named(path_in) = parameter else {
        panic!("expected Scope.PathIn: {parameter:?}");
    };
    let [TypeExpr::Named(argument)] = path_in.args.as_slice() else {
        panic!("expected one range argument: {:?}", path_in.args);
    };
    assert_eq!(reference(&out, argument.id).0, owner);
}

#[test]
fn range_parameter_is_rejected_on_data() {
    // 範囲パラメータを書けるのは関数・型の別名・メソッド・エフェクトの操作だけである。
    // data と record の頭に書いた形は誤りにする（設計書 02-04「Declaration checks」）。
    for (what, source) in [
        (
            "data",
            "data Bad[range R: path]\n  A\nend data\nfunction main() -> Unit\n  ()\nend function\n",
        ),
        (
            "record",
            "record Bad[range R: path]\n  x: Integer\nend record\nfunction main() -> Unit\n  ()\nend function\n",
        ),
    ] {
        let (load, out, _) = resolve_files(&[("main.bnt", source)]);
        let errors: Vec<_> = out.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{what}: {:?}", out.diagnostics);
        assert_eq!(errors[0].code, Some(DiagCode::E0345), "{what}: {errors:?}");
        assert_eq!(primary(&load, &out, DiagCode::E0345), "R", "{what}");
    }
}

#[test]
fn range_parameter_is_rejected_on_impl_head() {
    // 実装の頭は、範囲パラメータを宣言できる所有者ではない。メソッドと操作を
    // 受理するようになっても、実装の頭へは広げない（設計書 02-04「Declaration checks」）。
    let source = "trait C[T]\n  function m(x: T) -> Unit\nend trait\nimplement[range R: path] C[Integer]\n  function m(x: Integer) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    let errors: Vec<_> = out.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{:?}", out.diagnostics);
    assert_eq!(errors[0].code, Some(DiagCode::E0345), "{errors:?}");
    assert_eq!(primary(&load, &out, DiagCode::E0345), "R");
}

#[test]
fn generated_tester_is_visible_with_data() {
    // 利用者の data の構成子ごとに `D.isC` の判定の関数の束縛を作り、篩の外と
    // 篩の述語の中の同じ呼び出しを、同じ束縛へ解く。
    let source = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction outside(s: Shape) -> Boolean\n  return Shape.isCircle(s)\nend function\nfunction inside(value: Shape{s | Shape.isCircle(s)}) -> Boolean\n  return true\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let shape = out
        .bindings
        .iter()
        .find(|(_, binding)| binding.kind == BindingKind::Data && binding.name == "Shape")
        .map(|(id, _)| id)
        .expect("Shape is missing");
    let mut testers = std::collections::BTreeMap::new();
    for (id, binding) in out.bindings.iter() {
        let BindingKind::Tester { constructor } = binding.kind else {
            continue;
        };
        testers.insert(binding.name.clone(), (id, constructor));
    }
    assert_eq!(testers.len(), 2, "{testers:?}");
    for (tester_name, constructor_name) in [("isCircle", "Circle"), ("isSquare", "Square")] {
        let (tester, constructor) = testers
            .get(tester_name)
            .unwrap_or_else(|| panic!("{tester_name} is missing: {testers:?}"));
        let binding = out
            .bindings
            .get(*constructor)
            .expect("constructor is missing");
        assert_eq!(binding.name, constructor_name);
        assert_eq!(
            binding.kind,
            BindingKind::Ctor {
                data: shape,
                tag: if constructor_name == "Circle" { 0 } else { 1 },
            }
        );
        assert_eq!(out.bindings.get(*tester).unwrap().module, binding.module);
    }

    let Stmt::Expr(Expr::Return(ret)) = &function(&load, "outside").body.as_ref().unwrap().stmts[0]
    else {
        panic!("outside does not return a call")
    };
    let Expr::Call(call) = ret.value.as_ref() else {
        panic!("outside does not return a call: {:?}", ret.value)
    };
    let Expr::Name(name) = call.callee.as_ref() else {
        panic!("outside does not call a name: {:?}", call.callee)
    };
    let (outside, outside_binding) = reference(&out, name.id);
    let BindingKind::Tester { constructor } = outside_binding.kind else {
        panic!("outside does not call a tester: {outside_binding:?}")
    };
    assert_eq!(outside_binding.name, "isCircle");
    assert_eq!(
        out.bindings.get(constructor).unwrap().name,
        "Circle",
        "outside calls the wrong constructor"
    );

    let TypeExpr::Refined(refined) = function(&load, "inside").params[0]
        .ty
        .as_ref()
        .expect("inside has no parameter type")
    else {
        panic!("inside parameter is not refined")
    };
    let Expr::Call(call) = refined.pred.as_ref() else {
        panic!("predicate is not a call: {:?}", refined.pred)
    };
    let Expr::Name(name) = call.callee.as_ref() else {
        panic!("predicate does not call a name: {:?}", call.callee)
    };
    let (inside, inside_binding) = reference(&out, name.id);
    assert_eq!(inside, outside);
    assert_eq!(inside_binding.kind, outside_binding.kind);
}

#[test]
fn tester_name_collision_is_an_error() {
    // 生成する判定の関数の名前は、同じモジュールの関数の名前空間を使う。同じ名前の
    // 関数があると、どちらを引くか決まらないので誤りにする。
    let source = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction isCircle(value: Shape) -> Boolean\n  return true\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0306);
    assert_eq!(primary(&load, &out, DiagCode::E0306), "isCircle");
    assert_eq!(d.secondary.len(), 1, "{d:?}");
    assert_eq!(snippet(&load, d.secondary[0].span), "Shape");
    // 相手が生成の関数であることを、宣言の表の data・構成子・生成の名前で示す。
    assert_eq!(
        d.secondary[0].text,
        "this data generates the constructor test `Shape.isCircle`"
    );
    assert_eq!(
        d.notes,
        [
            "`Shape.isCircle` tests for the constructor `Circle`; a constructor test generated for a data type takes its name `isCircle` in the module's function namespace"
        ]
    );
    let helps: Vec<_> = d.helps.iter().map(|help| help.message.as_str()).collect();
    assert_eq!(
        helps,
        ["rename `isCircle`, or rename the constructor `Circle`"]
    );

    // 衝突しない名前は通り、判定の関数の呼び出しはそのまま解ける。
    let source = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction isOther(value: Shape) -> Boolean\n  return Shape.isCircle(value)\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let Stmt::Expr(Expr::Return(ret)) = &function(&load, "isOther").body.as_ref().unwrap().stmts[0]
    else {
        panic!("isOther does not return a call")
    };
    let Expr::Call(call) = ret.value.as_ref() else {
        panic!("isOther does not return a call: {:?}", ret.value)
    };
    let Expr::Name(name) = call.callee.as_ref() else {
        panic!("isOther does not call a name: {:?}", call.callee)
    };
    assert!(matches!(
        reference(&out, name.id).1.kind,
        BindingKind::Tester { .. }
    ));
}

#[test]
fn lambda_in_refinement_keeps_outer_parameter_scope() {
    // 関数の引数の型の篩の述語の中のラムダを解いた後も、外側の引数の文脈で
    // 後の引数の参照を検査する。ラムダの署名の文脈を外へ残すと、ラムダより後の
    // 参照が検査されずに通る。
    let source = "function f(x: Integer{v | (lambda(q: Integer) return q end lambda) = v and 0 < y}, y: Integer) -> Unit\n  return ()\nend function";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = diagnostic(&out, DiagCode::E0342);
    assert_eq!(primary(&load, &out, DiagCode::E0342), "y");
    assert_eq!(d.secondary.len(), 1, "{d:?}");
    assert_eq!(snippet(&load, d.secondary[0].span), "y");
}

#[test]
fn range_parameter_mixes_with_several_closed_atoms() {
    // 名前を含む角括弧でも、閉じた原子を複数書ける。効果は原子ごとに展開し、
    // 名前は一つずつ、閉じた原子は今の幅（path は文字列一つ、endpoint はホストと
    // ポートの組）ごとに分ける。名前だけの原子は範囲の表に載せない。
    let source = "import Benitoite.Unofficial.IO.File\nfunction read[range R: path]() -> Unit uses File.Read[R, \"/a/**\", \"/b/**\"]\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let read = function(&load, "read");
    let uses = read.uses.as_ref().expect("expected uses");
    let [name_effect, first, second] = uses.effects.as_slice() else {
        panic!("expected three effects: {:?}", uses.effects);
    };
    let scope = name_effect
        .scope
        .as_deref()
        .expect("expected scope arguments");
    let [name] = scope.selected() else {
        panic!("expected one name: {:?}", scope.selected());
    };
    let crate::syntax::ast::ScopeArgKind::Name { name: text, id } = &name.kind else {
        panic!("expected a name: {:?}", name);
    };
    assert_eq!(text, "R");
    let (_, binding) = reference(&out, *id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    assert!(out.scopes.get(name_effect.id).is_none(), "{:?}", out.scopes);
    for (effect, expected) in [(first, "[\"/a/**\"]"), (second, "[\"/b/**\"]")] {
        let range = out
            .scopes
            .get(effect.id)
            .unwrap_or_else(|| panic!("missing closed range for {effect:?}: {:?}", out.scopes));
        assert_eq!(range.suffix(), expected);
    }

    // endpoint の混在も、ホストとポートの組ごとに展開する。
    let source = "import Benitoite.Unofficial.Network.Http\nfunction request[range E: endpoint](request: Http.RequestIn[E]) -> Unit uses Http.Connect[E, \"a.example\", 443, \"b.example\", 80..81]\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    clean(&out);
    let request = function(&load, "request");
    let uses = request.uses.as_ref().expect("expected uses");
    let [name_effect, first, second] = uses.effects.as_slice() else {
        panic!("expected three effects: {:?}", uses.effects);
    };
    let scope = name_effect
        .scope
        .as_deref()
        .expect("expected scope arguments");
    let [name] = scope.selected() else {
        panic!("expected one name: {:?}", scope.selected());
    };
    let crate::syntax::ast::ScopeArgKind::Name { name: text, id } = &name.kind else {
        panic!("expected a name: {:?}", name);
    };
    assert_eq!(text, "E");
    let (_, binding) = reference(&out, *id);
    assert!(matches!(binding.kind, BindingKind::RangeParam { .. }));
    assert!(out.scopes.get(name_effect.id).is_none(), "{:?}", out.scopes);
    for (effect, expected) in [
        (first, "[\"a.example\", 443]"),
        (second, "[\"b.example\", 80..81]"),
    ] {
        let range = out
            .scopes
            .get(effect.id)
            .unwrap_or_else(|| panic!("missing closed range for {effect:?}: {:?}", out.scopes));
        assert_eq!(range.suffix(), expected);
    }
}

#[test]
fn alias_closed_range_argument_is_accepted() {
    use crate::types::scope::{PathPattern, Range};
    let source = "import Benitoite.Unofficial.Scope\ntype MyPath[range R: path] = Scope.PathIn[R]\nfunction f(p: MyPath[\"/data/**\"]) -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    let f = function(&load, "f");
    let Some(TypeExpr::Named(named)) = &f.params[0].ty else {
        panic!("parameter is not a named type: {:?}", f.params[0].ty);
    };
    let range = out
        .scopes
        .get(named.id)
        .unwrap_or_else(|| panic!("no normalized scope for {:?}", named.path));
    assert_eq!(
        range,
        &crate::types::scope::expr::RangeExpr::Absolute(Range::Path(
            PathPattern::parse("/data/**").unwrap()
        ))
    );
}

// 解決の公開出力で起点を保つ。文字列解析だけの試験では表への保存を確かめられない。
#[test]
fn relative_effect_argument_is_rooted() {
    use crate::types::scope::PathPattern;
    use crate::types::scope::expr::{PathBase, RangeExpr};
    let cases = [
        // Lean: parsePathPatternText → parseBasedRest .root
        ("data/**", Some((PathBase::Root, "/data/**")), false),
        // Lean: parsePathPatternText → parseBasedRest .root
        ("./data/a", Some((PathBase::Root, "/data/a")), false),
        // Lean: parsePathPatternText → parseBasedRest .root ""
        (".", Some((PathBase::Root, "/")), false),
        // Lean: pathBasePrefixes, parseBasedRest
        ("{cwd}/x", Some((PathBase::Cwd, "/x")), false),
        // Lean: pathBasePrefixes, parseBasedRest
        ("~/x", Some((PathBase::Home, "/x")), false),
        // Lean: pathBasePrefixes, parseBasedRest
        ("{work}/out/**", Some((PathBase::Work, "/out/**")), false),
        // Lean: parsePathPatternText (.secrets)
        ("{secrets}", None, false),
        // Lean: parseBasedRest（親要素を拒否）
        ("data/../invalid", None, true),
    ];
    for (text, based, rejected) in cases {
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nfunction sample() -> Unit uses File.Read[\"{text}\"]\n ()\nend function\n"
        );
        let (load, out, _) = resolve_files(&[("main.bnt", &source)]);
        if rejected {
            assert_eq!(out.diagnostics.len(), 1, "{text}: {:?}", out.diagnostics);
            assert_eq!(out.diagnostics[0].code, Some(DiagCode::E0520));
            assert!(out.scopes.iter().next().is_none());
            continue;
        }
        clean(&out);
        let effect = &function(&load, "sample").uses.as_ref().unwrap().effects[0];
        let expected = based.map_or(RangeExpr::Secrets, |(base, stem)| {
            RangeExpr::Based(base, PathPattern::parse(stem).unwrap())
        });
        assert_eq!(out.scopes.get(effect.id), Some(&expected), "{text}");
    }
}

#[test]
fn based_range_on_host_kind_is_rejected() {
    // 端点のホスト成分で起点・secrets を受けない。
    for text in [
        // Lean: parseHostPatternText
        "{cwd}/x",
        // Lean: parseHostPatternText
        "~/x",
        // Lean: parseHostPatternText
        "{work}/out/**",
        // Lean: parseHostPatternText
        "{secrets}",
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Network.Http\nfunction sample() -> Unit uses Http.Connect[\"{text}\", 443]\n ()\nend function\n"
        );
        let (_, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1, "{text}: {:?}", out.diagnostics);
        assert_eq!(out.diagnostics[0].code, Some(DiagCode::E0520));
    }
}

#[test]
fn invalid_relative_argument_is_rejected() {
    let cases = [
        // Lean: parseBasedRest, parseAbsolutePathPattern
        "a/../b",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "a/./b",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "a//b",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "data/",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "data/*",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "~user/x",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "{base}/a",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "{root}/",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "{secrets}/x",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "a\\b",
        // Lean: parsePathPatternText, parseBasedRest, parseAbsolutePathPattern
        "",
    ];
    for text in cases {
        let literal = crate::base::literal::quoted(text.chars(), '"');
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nfunction sample() -> Unit uses File.Read[{literal}]\n ()\nend function\n"
        );
        let (_, out, _) = resolve_files(&[("main.bnt", &source)]);
        assert_eq!(out.diagnostics.len(), 1, "{text}: {:?}", out.diagnostics);
        assert_eq!(out.diagnostics[0].code, Some(DiagCode::E0520));
        assert!(out.scopes.iter().next().is_none());
    }
}

#[test]
fn nested_function_type_parameters_are_visible() {
    let source = "function f(g: function(x: Integer, y: Integer{r | x < r}) -> Integer{r | r <= x}) -> Unit\n  ()\nend function\n";
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    let f = function(&load, "f");
    let Some(TypeExpr::Fn(function_type)) = f.params.first().and_then(|param| param.ty.as_ref())
    else {
        panic!("parameter is not a function type: {:?}", f.params[0].ty);
    };
    let TypeExpr::Refined(ret) = function_type.ret.as_ref() else {
        panic!("result is not a refined type: {:?}", function_type.ret);
    };
    let Expr::Binary(comparison) = ret.pred.as_ref() else {
        panic!("result predicate is not a comparison: {:?}", ret.pred);
    };
    let Expr::Name(x) = comparison.rhs.as_ref() else {
        panic!("right side is not a name: {:?}", comparison.rhs);
    };
    let binding = out
        .refs
        .get(x.id)
        .copied()
        .unwrap_or_else(|| panic!("the parameter x is not resolved"));
    let binding = out
        .bindings
        .get(binding)
        .unwrap_or_else(|| panic!("the parameter binding is missing"));
    assert_eq!(binding.name, "x");
    assert!(matches!(binding.kind, BindingKind::Local(LocalKind::Param)));
    assert_eq!(binding.span, Some(function_type.param_names[0].span));

    let later = "function f(g: function(x: Integer{r | n < r}, n: Integer) -> Unit) -> Unit\n  ()\nend function\n";
    let (_, out, _) = resolve_files(&[("main.bnt", later)]);
    assert!(
        out.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(DiagCode::E0342)),
        "{:?}",
        out.diagnostics
    );

    let binder =
        "function f(g: function(x: Integer) -> Integer{x | x <= 1}) -> Unit\n  ()\nend function\n";
    let (_, out, _) = resolve_files(&[("main.bnt", binder)]);
    assert!(
        out.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(DiagCode::E0341)),
        "{:?}",
        out.diagnostics
    );

    let outer_later = "function f(g: function() -> Integer{r | r <= n}, n: Integer) -> Unit\n  ()\nend function\n";
    let (_, out, _) = resolve_files(&[("main.bnt", outer_later)]);
    assert!(
        out.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(DiagCode::E0342)),
        "{:?}",
        out.diagnostics
    );
}
