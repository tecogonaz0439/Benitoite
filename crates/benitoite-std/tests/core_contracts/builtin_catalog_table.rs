use benitoite_core::builtin_catalog::table::{
    EntryKind, IO_BUILTINS_WITHOUT_OPERATION, ListPatternOp, RangePosition, StandardNames,
    builtin_intrinsic, builtin_kind, builtin_precise_scheme, builtin_range_positions,
    builtin_range_signature, builtin_scheme, builtin_signature_valid,
};
use benitoite_core::builtin_catalog::{BuiltinId, Capability, builtin_decl, lookup_builtin};
use benitoite_core::ir::core_ir::OperatorKind;
use benitoite_core::types::Scheme;
use benitoite_core::types::builtin::BuiltinTypeId;

#[test]
fn precise_scheme_bases_match_declarations() {
    let (load, mut resolved, _) = benitoite_core::resolve::test_support::resolve_files(&[(
        "main.bnt",
        "function main() -> Unit\n  ()\nend function",
    )]);
    assert!(load.diagnostics.is_empty(), "{:?}", load.diagnostics);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let names = StandardNames::from_resolved(&resolved).unwrap();
    // 実際の .bnt の宣言を通常の関数として読むことで、精密な表の採用前の
    // scheme を公開の型検査の入口から得る。表の出力同士は比較しない。
    for name in ["Benitoite.List.head", "Benitoite.List.tail"] {
        let binding = resolved.stdlib(name).unwrap();
        let mut definition = resolved.bindings.get(binding).unwrap().clone();
        definition.kind = benitoite_core::resolve::BindingKind::Fn;
        resolved.bindings.insert(binding, definition);
    }
    let (out, diagnostics) = benitoite_core::typeck::typecheck(
        &load.modules,
        &load.asts,
        &load.sources,
        &resolved,
        false,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let mut found = Vec::new();
    for decl in benitoite_std::builtins::funcs::PARTS
        .iter()
        .flat_map(|part| part.iter())
    {
        let id = lookup_builtin(decl.name).unwrap();
        if let Some(mut precise) = builtin_precise_scheme(id, &names) {
            precise.ret = precise.ret.erase_refinements();
            let binding = resolved
                .stdlib(&format!("Benitoite.{}", decl.name))
                .unwrap();
            assert_eq!(Some(&precise), out.decl_types.get(binding), "{}", decl.name);
            found.push(decl.name);
        }
    }
    assert_eq!(found, ["List.head", "List.tail"]);
    // Lean: StandardHeadTail.builtins.sig。表の外の組込みに精密な行を足さない。
    assert!(builtin_precise_scheme(lookup_builtin("List.append").unwrap(), &names).is_none());
    assert!(builtin_precise_scheme(BuiltinId(u16::MAX), &names).is_none());
}

fn range_positioned_builtin_schemes() -> Vec<(&'static str, Scheme)> {
    let (_, resolved, out, diagnostics) = benitoite_core::typeck::test_support::check_files(
        &[(
            "inventory.bnt",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\n",
        )],
        false,
    );
    assert!(
        !diagnostics
            .iter()
            .any(benitoite_core::diag::Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    let mut found = Vec::new();
    for decl in benitoite_std::builtins::funcs::PARTS
        .iter()
        .flat_map(|part| part.iter())
    {
        let id = lookup_builtin(decl.name).unwrap();
        if builtin_range_positions(id).unwrap().is_empty() {
            continue;
        }
        let name = if decl.name.starts_with("Benitoite.") {
            decl.name.to_owned()
        } else if decl.name.starts_with("Http.") {
            format!("Benitoite.Network.{}", decl.name)
        } else {
            format!("Benitoite.{}", decl.name)
        };
        let binding = resolved
            .stdlib(&name)
            .unwrap_or_else(|| panic!("missing {name}"));
        let scheme = out.decl_types.get(binding).unwrap();
        let signature = builtin_range_signature(id).unwrap();
        assert!(builtin_signature_valid(id, scheme), "{name}: {scheme:?}");
        assert_eq!(
            out.range_signatures.get(binding),
            Some(&signature),
            "{name}"
        );
        found.push((decl.name, scheme.clone()));
    }
    found
}

// 範囲位置の登録は署名の具体化を左右する。登録された全入口を実際の標準宣言と照合する。
#[test]
fn range_positioned_builtins_are_inventoried() {
    use benitoite_core::types::signature::RangeAdmission;
    let mut found = range_positioned_builtin_schemes()
        .into_iter()
        .map(|(name, _)| name)
        .collect::<Vec<_>>();
    // 範囲を値の引数から得る公開の組み込みを名前で照合する。件数が同じ別の入口への置き換えも検出する。
    let mut expected = [
        "Benitoite.IO.File.readTextIn",
        "Benitoite.IO.File.readBytesIn",
        "Benitoite.IO.File.writeTextIn",
        "Benitoite.IO.File.appendTextIn",
        "Benitoite.IO.File.writeBytesIn",
        "Benitoite.IO.File.appendBytesIn",
        "Benitoite.Network.Http.sendIn",
        "Scope.checkPathIn",
        "Scope.pathInValue",
        "Scope.widenPathIn",
        "Http.checkRequestIn",
        "Http.requestInValue",
        "Http.widenRequestIn",
        "Scope.checkPathInAt",
    ];
    found.sort_unstable();
    expected.sort_unstable();
    assert_eq!(found, expected);
    let at = lookup_builtin("Scope.checkPathInAt").unwrap();
    assert!(matches!(
        builtin_range_positions(at),
        Some([(RangePosition::ReturnArgument(0), BuiltinTypeId::PATH_IN)])
    ));
    assert_eq!(
        builtin_range_signature(at).unwrap().admission,
        RangeAdmission::Any
    );
    // 範囲位置を持たない標準宣言へ、範囲変数を誤って導入しない。
    let plain = lookup_builtin("Scope.checkPath").unwrap();
    assert!(builtin_range_signature(plain).unwrap().kinds.is_empty());
}

#[test]
fn range_positioned_builtins_have_no_type_arguments() {
    // 範囲を値の引数から得る組み込みは、範囲だけを具体化すれば呼び出せる。型引数を要しないことを確かめる。
    let schemes = range_positioned_builtin_schemes();
    assert_eq!(schemes.len(), 14);
    for (name, scheme) in schemes {
        assert!(scheme.type_params.is_empty(), "{name}: {scheme:?}");
        assert!(scheme.effect_params.is_empty(), "{name}: {scheme:?}");
    }
}

#[test]
fn table_names_parts_capabilities_and_schemes_are_consistent() {
    let lengths = [
        43, 15, 15, 5, 19, 1, 9, 8, 19, 4, 3, 2, 4, 1, 5, 2, 2, 6, 6, 2, 2, 4, 7, 2, 7, 7, 2, 16,
        2, 2, 3, 2, 13, 6, 3, 9, 10, 3, 12, 5, 11, 4, 1, 7, 1, 1, 18, 15, 5, 35, 45, 11, 16, 39, 8,
        4, 6, 14, 3, 6, 1, 1, 1, 1,
    ];
    // `Builtins.CoreAssumptions.pathBases_membership`: 発行だけを操作なしの IO にする。
    assert_eq!(
        IO_BUILTINS_WITHOUT_OPERATION,
        ["Benitoite.IO.Process.pathBases"]
    );
    assert_eq!(
        benitoite_std::builtins::funcs::PARTS
            .iter()
            .map(|part| part.len())
            .collect::<Vec<_>>(),
        lengths
    );
    let mut names = std::collections::BTreeSet::new();
    let mut capabilities = [0; 3];
    for decl in benitoite_std::builtins::funcs::PARTS
        .iter()
        .flat_map(|part| part.iter())
    {
        assert!(names.insert(decl.name), "duplicate {}", decl.name);
        let id = lookup_builtin(decl.name).unwrap();
        assert_eq!(builtin_decl(id).unwrap().name, decl.name);
        let kind = builtin_kind(id).unwrap();
        assert_eq!(
            decl.capability == Capability::Io,
            decl.name.starts_with("Benitoite.")
        );
        let segments = decl
            .name
            .trim_start_matches('%')
            .split('.')
            .collect::<Vec<_>>();
        assert!(
            segments
                .iter()
                .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        );
        assert!(
            matches!(kind, EntryKind::Format { .. })
                || segments
                    .last()
                    .unwrap()
                    .starts_with(|c: char| c.is_ascii_lowercase())
        );
        if !decl.name.starts_with('%') {
            assert!(segments.len() >= 2);
        }
        match decl.capability {
            Capability::Pure => capabilities[0] += 1,
            Capability::State => capabilities[1] += 1,
            Capability::Io => capabilities[2] += 1,
        }
        let scheme = builtin_scheme(id);
        assert_eq!(scheme.is_some(), decl.name.starts_with('%'));
        if let Some(scheme) = scheme {
            assert!(builtin_signature_valid(id, &scheme));
            assert_eq!(scheme.params.len(), usize::from(decl.arity));
            let expected_names = match kind {
                EntryKind::Operator {
                    op: OperatorKind::Neg,
                    ..
                }
                | EntryKind::Interpolation { .. } => vec!["value"],
                EntryKind::Operator { .. } | EntryKind::Equality { .. } => {
                    vec!["left", "right"]
                }
                EntryKind::ListPattern(ListPatternOp::Length) => vec!["xs"],
                EntryKind::ListPattern(ListPatternOp::Get(_)) => vec!["xs", "index"],
                EntryKind::ListPattern(ListPatternOp::Slice) => vec!["xs", "front", "back"],
                EntryKind::Format { .. } => vec![
                    "value",
                    "kind",
                    "align",
                    "sign",
                    "alternate",
                    "zero",
                    "width",
                    "precision",
                ],
                EntryKind::Declared | EntryKind::EffectOp => panic!("source declaration"),
            };
            assert_eq!(scheme.param_names, expected_names);
            assert_eq!(scheme.param_names.len(), scheme.params.len());
            assert!(scheme.effects.is_empty());
            assert!(scheme.effect_params.is_empty());
            assert!(scheme.class_constraints.is_empty());
            assert!(!scheme.wrote_io_all);
        }
        assert_eq!(
            matches!(kind, EntryKind::Declared),
            (!decl.name.starts_with('%') && !decl.name.starts_with("Benitoite."))
                || IO_BUILTINS_WITHOUT_OPERATION.contains(&decl.name)
        );
    }
    assert_eq!(lengths.len(), 64);
    assert_eq!(names.len(), 542);
    assert_eq!(capabilities, [459, 16, 67]);
    assert_eq!(
        lookup_builtin("Benitoite.IO.Process.pathBases"),
        Some(BuiltinId(539))
    );
    assert!(lookup_builtin("missing.name").is_none());
    let invalid = BuiltinId(u16::MAX);
    assert!(builtin_decl(invalid).is_none());
    assert!(builtin_kind(invalid).is_none());
    assert!(builtin_intrinsic(invalid).is_none());
    assert!(builtin_scheme(invalid).is_none());
    assert!(builtin_range_signature(invalid).is_none());
}

#[test]
fn u3_declarations_match_the_frozen_interface() {
    use Capability::{Io, Pure, State};
    // 名前・権限・引数の数・部分内の順を確かめる。ソースとの照合だけでは
    // 宣言とソースを一緒に変えた誤りを捕まえられないため、独立した期待の一覧を持つ。
    let expected: &[&[(&str, Capability, u16)]] = &[
        &[
            ("Character.isAlphabetic", Pure, 1),
            ("Character.isNumeric", Pure, 1),
            ("Character.isWhitespace", Pure, 1),
            ("Character.isUppercase", Pure, 1),
            ("Character.isLowercase", Pure, 1),
            ("Character.toUppercase", Pure, 1),
            ("Character.toLowercase", Pure, 1),
        ],
        &[
            ("String.toUppercase", Pure, 1),
            ("String.toLowercase", Pure, 1),
        ],
        &[
            ("Map.get", Pure, 2),
            ("Map.set", Pure, 3),
            ("Map.remove", Pure, 2),
            ("Map.contains", Pure, 2),
            ("Map.size", Pure, 1),
            ("Map.keys", Pure, 1),
            ("Map.values", Pure, 1),
        ],
        &[
            ("Set.contains", Pure, 2),
            ("Set.add", Pure, 2),
            ("Set.remove", Pure, 2),
            ("Set.size", Pure, 1),
            ("Set.union", Pure, 2),
            ("Set.intersection", Pure, 2),
            ("Set.difference", Pure, 2),
        ],
        &[("String.toUTF8", Pure, 1), ("String.fromUTF8", Pure, 1)],
        &[
            ("Bytes.empty", Pure, 0),
            ("Bytes.fromList", Pure, 1),
            ("Bytes.fromIntegers", Pure, 1),
            ("Bytes.fromHex", Pure, 1),
            ("Bytes.fromBinary", Pure, 1),
            ("Bytes.toList", Pure, 1),
            ("Bytes.toHex", Pure, 1),
            ("Bytes.toBinary", Pure, 1),
            ("Bytes.length", Pure, 1),
            ("Bytes.get", Pure, 2),
            ("Bytes.slice", Pure, 3),
            ("Bytes.concatenate", Pure, 2),
            ("Bytes.readUnsigned", Pure, 4),
            ("Bytes.readSigned", Pure, 4),
            ("Bytes.fromUnsigned", Pure, 3),
            ("Bytes.fromSigned", Pure, 3),
        ],
        &[
            ("NetworkError.kind", Pure, 1),
            ("NetworkError.message", Pure, 1),
        ],
        &[
            ("Benitoite.IO.Console.readAllLines", Io, 0),
            ("Benitoite.IO.Console.readAllBytes", Io, 0),
        ],
        &[
            ("Benitoite.IO.Process.scriptDirectory", Io, 0),
            ("Benitoite.IO.Process.environmentVariable", Io, 1),
            ("Benitoite.IO.Process.workingDirectory", Io, 0),
        ],
        &[
            ("Benitoite.IO.Clock.now", Io, 0),
            ("Benitoite.IO.Clock.localOffsetMinutes", Io, 0),
        ],
        &[
            ("Benitoite.IO.File.readBytes", Io, 1),
            ("Benitoite.IO.File.readLines", Io, 1),
            ("Benitoite.IO.File.exists", Io, 1),
            ("Benitoite.IO.File.info", Io, 1),
            ("Benitoite.IO.File.listDirectory", Io, 1),
            ("Benitoite.IO.File.walk", Io, 1),
            ("Benitoite.IO.File.canonicalize", Io, 1),
            ("Benitoite.IO.File.writeBytes", Io, 2),
            ("Benitoite.IO.File.appendBytes", Io, 2),
            ("Benitoite.IO.File.createDirectory", Io, 1),
            ("Benitoite.IO.File.remove", Io, 1),
            ("Benitoite.IO.File.removeTree", Io, 1),
            ("Benitoite.IO.File.rename", Io, 2),
        ],
        &[
            ("Benitoite.IO.File.readChunk", Io, 2),
            ("Benitoite.IO.File.openWriter", Io, 2),
            ("Benitoite.IO.File.write", Io, 2),
            ("Benitoite.IO.File.writeLine", Io, 2),
            ("Benitoite.IO.File.writeChunk", Io, 2),
            ("IO.File.closeWriter", State, 1),
        ],
        &[
            ("Benitoite.IO.Process.run", Io, 1),
            ("Benitoite.IO.Process.runAttached", Io, 1),
            ("Benitoite.IO.Process.shell", Io, 1),
        ],
        &[
            ("Benitoite.IO.Random.integer", Io, 2),
            ("Benitoite.IO.Random.float", Io, 0),
            ("Benitoite.IO.Random.boolean", Io, 0),
            ("Benitoite.IO.Random.shuffle", Io, 1),
            ("Benitoite.IO.Random.choose", Io, 1),
            ("IO.Random.fromSeed", Pure, 1),
            ("IO.Random.nextInteger", Pure, 3),
            ("IO.Random.nextFloat", Pure, 1),
            ("IO.Random.shuffleWith", Pure, 2),
        ],
        &[
            ("Path.join", Pure, 2),
            ("Path.joinAll", Pure, 1),
            ("Path.parent", Pure, 1),
            ("Path.fileName", Pure, 1),
            ("Path.stem", Pure, 1),
            ("Path.extension", Pure, 1),
            ("Path.withExtension", Pure, 2),
            ("Path.isAbsolute", Pure, 1),
            ("Path.components", Pure, 1),
            ("Path.normalize", Pure, 1),
        ],
        &[
            ("Json.parse", Pure, 1),
            ("Json.stringify", Pure, 1),
            ("Json.stringifyPretty", Pure, 1),
        ],
        &[
            ("Regex.compile", Pure, 1),
            ("Regex.isMatch", Pure, 2),
            ("Regex.find", Pure, 2),
            ("Regex.matchText", Pure, 1),
            ("Regex.matchByteStart", Pure, 1),
            ("Regex.matchByteEnd", Pure, 1),
            ("Regex.group", Pure, 2),
            ("Regex.namedGroup", Pure, 2),
            ("Regex.replaceFirst", Pure, 3),
            ("Regex.findAt", Pure, 4),
            ("Regex.spanAt", Pure, 4),
            ("Regex.maxStringBytes", Pure, 0),
        ],
        &[
            ("Csv.parse", Pure, 1),
            ("Csv.parseWith", Pure, 2),
            ("Csv.parseWithHeader", Pure, 1),
            ("Csv.format", Pure, 1),
            ("Csv.formatWith", Pure, 2),
        ],
        &[
            ("Time.fromUnixSeconds", Pure, 1),
            ("Time.fromUnixMilliseconds", Pure, 1),
            ("Time.toUnixSeconds", Pure, 1),
            ("Time.toUnixMilliseconds", Pure, 1),
            ("Time.addMilliseconds", Pure, 2),
            ("Time.differenceMilliseconds", Pure, 2),
            ("Time.toDateTime", Pure, 2),
            ("Time.fromDateTime", Pure, 1),
            ("Time.formatISO8601", Pure, 2),
            ("Time.parseISO8601", Pure, 1),
            ("Time.format", Pure, 3),
        ],
        &[
            ("Encoding.base64Encode", Pure, 1),
            ("Encoding.base64Decode", Pure, 1),
            ("Encoding.base64UrlEncode", Pure, 1),
            ("Encoding.base64UrlDecode", Pure, 1),
        ],
        &[("Hash.sha256", Pure, 1)],
        &[
            ("Benitoite.Network.Http.listen", Io, 2),
            ("Benitoite.Network.Http.listenerPort", Io, 1),
            ("Benitoite.Network.Http.accept", Io, 1),
            ("Benitoite.Network.Http.respond", Io, 2),
            ("Network.Http.requestOf", State, 1),
            ("Network.Http.closeListener", State, 1),
            ("Network.Http.closeExchange", State, 1),
        ],
        &[("Network.Http.pathSegments", Pure, 1)],
        &[("Benitoite.Network.Http.send", Io, 1)],
    ];
    let actual = &benitoite_std::builtins::funcs::PARTS[22..46];
    assert_eq!(actual.len(), expected.len());
    assert_eq!(expected.iter().map(|part| part.len()).sum::<usize>(), 136);
    for (actual, expected) in actual.iter().zip(expected) {
        assert_eq!(
            actual
                .iter()
                .map(|d| (d.name, d.capability, d.arity))
                .collect::<Vec<_>>(),
            *expected
        );
    }
}
