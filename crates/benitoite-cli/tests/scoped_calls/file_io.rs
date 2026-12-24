//! File の実際の単一対象の署名から、入力・潜在効果・節へ渡す範囲を確かめる。
//! 関門: 仮の宣言表の単体検査では、本番の登録漏れと通常 IR の再検査に届かない。
//! 本番の差し込み口を増やさず、六操作を表にして同じ公開入口を通す。

use super::{check, pipeline};
use benitoite_core::types::builtin::{BuiltinEffectId, BuiltinTypeId, RangeIndex};
use benitoite_core::types::scope::{Kind, PathPattern, Range};
use benitoite_core::types::signature::IoShape;
use benitoite_core::types::{EffectName, Ty, TyCon};
use std::path::PathBuf;

const IMPORTS: &str = "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Scope\n";

fn accepted(source: &str) -> pipeline::CheckedProgram {
    let result = check(source);
    assert!(
        !result.diagnostics.iter().any(|d| d.is_error()),
        "{source}\n{:?}",
        result.diagnostics
    );
    let program = result.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    assert!(
        benitoite_core::ir::check::check_program(&core).is_empty(),
        "{source}"
    );
    program
}

fn errors(source: &str, expected: &[&str]) {
    let result = check(source);
    let actual: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code.unwrap().info().id)
        .collect();
    assert_eq!(actual, expected, "{source}\n{:?}", result.diagnostics);
}

// 関門: return の内側の射影に、文の位置だけの引数型の選択を広げない。
// Lean の実入口は CheckAccept.checkProgramAccepted → acceptDef →
// OpenScopeAccept.acceptBody を通る。contextsExpr は returnE の内側へ文脈を渡さない。
#[test]
fn u1_parameter_projection_follows_lean_entry() {
    let rows = [
        // 新の期待＝拒否（Lean も拒否）。OpenScopeAccept.contextsExpr / selectExpr、
        // ScopeAccept.acceptCall、ScopeSound.productionRules（ScopeSound.lean）。
        // returnE の内側では選択がなく、argIndex の Top を非 Top の契約が覆えない。
        (
            "absolute path parameter",
            "Scope.PathIn[\"/data/**\"]",
            "return Scope.pathInValue(path: path)",
            Some("E0519"),
        ),
        // 新の期待＝拒否（Lean も拒否）。OpenScopeAccept.contextsExpr / selectExpr、
        // ScopeAccept.acceptCall / acceptOccurrence、ScopeSound.productionRules。
        // 起点付きでも returnE の中に型の文脈はなく、unknownSource になる。
        (
            "cwd-relative path parameter",
            "Scope.PathIn[\"{cwd}/data/**\"]",
            "return Scope.pathInValue(path: path)",
            Some("E0519"),
        ),
        // Lean: OpenScopeAccept.contextsBlock は新しい束縛を none とし、
        // ScopeAccept.acceptRange が未知の局所の非 Top の射影を拒否する。
        (
            "local annotation is not a parameter source",
            "Scope.PathIn[\"/data/**\"]",
            "bind alias: Scope.PathIn[\"/data/**\"] <- path\n return Scope.pathInValue(path: alias)",
            Some("E0519"),
        ),
        // Lean: CheckAccept.checkProgramAccepted の型付け、CheckInferCertificates.leFuel。
        // Top を狭い型へ暗黙に渡す根拠は無い。
        (
            "top cannot acquire a narrow annotation",
            "Scope.PathIn",
            "bind narrow: Scope.PathIn[\"/data/a\"] <- path\n return \"unused\"",
            Some("E0401"),
        ),
    ];
    let mut failures = Vec::new();
    for (name, input, body, expected) in rows {
        let source =
            format!("{IMPORTS}function sample(path: {input}) -> String\n {body}\nend function");
        let result = check(&source);
        let actual: Vec<_> = result
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code.unwrap().info().id)
            .collect();
        if actual != expected.into_iter().collect::<Vec<_>>() {
            failures.push(format!("{name}: {source}\n{:?}", result.diagnostics));
        } else if expected == Some("E0519") {
            assert!(
                result
                    .diagnostics
                    .iter()
                    .filter(|d| d.is_error())
                    .all(|d| super::scope_reason(d) == Some("unknownSource")),
                "{name}: {:?}",
                result.diagnostics
            );
        } else if expected.is_none() {
            let core = pipeline::desugar_checked(&result.program.unwrap()).unwrap();
            assert!(
                benitoite_core::ir::check::check_program(&core).is_empty(),
                "{name}"
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn u1_expression_positions_follow_lean_entry() {
    // 元の関数引数、局所の保存値、一般の引数式を区別する。呼び出し結果を保存した場合はここでは扱わない。
    for (name, input, output, body, expected) in [
        // Lean: OpenScopeAccept.contextsExpr / selectExpr、ScopeAccept.acceptCall。
        // returnE と一般の引数式の中では局所の事実も元の引数型も選べない。
        (
            "nested keep result",
            "Scope.PathIn[\"/data/a\"]",
            "String",
            "return Scope.pathInValue(path: keep(path: path))",
            Some("E0519"),
        ),
        // 新の期待＝拒否（Lean も拒否）。ScopeSignatures.pathIn は opaque である。
        // CheckInferCertificates.leFuel / CheckSubtyping.LeCertificate.check の convert は
        // 異なる添字の opaque を同一視しない。Ty.LeQ.scoped は適用できない。
        (
            "covariant return",
            "Scope.PathIn[\"/data/a\"]",
            "Scope.PathIn[\"/data/**\"]",
            "return path",
            Some("E0401"),
        ),
        // Lean: CheckInferCertificates.leFuel / CheckSubtyping.LeCertificate.check。
        (
            "narrowing return",
            "Scope.PathIn[\"/data/**\"]",
            "Scope.PathIn[\"/data/a\"]",
            "return path",
            Some("E0401"),
        ),
        // Lean: OpenScopeAccept.contextsExpr / selectExpr、ScopeAccept.acceptCall。
        (
            "list element",
            "Scope.PathIn[\"/data/**\"]",
            "List[String]",
            "return [Scope.pathInValue(path: path)]",
            Some("E0519"),
        ),
        // Lean: OpenScopeAccept.contextsExpr、ScopeAccept.acceptOccurrence、E_PipeCallDirect。
        (
            "pipe",
            "Scope.PathIn[\"/data/**\"]",
            "String",
            "return path |> Scope.pathInValue()",
            Some("E0519"),
        ),
        // Lean: OpenScopeAccept.contextsExpr / selectExpr、ScopeAccept.acceptCall。
        (
            "interpolation",
            "Scope.PathIn[\"/data/**\"]",
            "String",
            "return \"${Scope.pathInValue(path: path)}\"",
            Some("E0519"),
        ),
        // Lean: E_CallDirect / CheckInferCertificates.leFuel。公開の Top の結果に狭い型を付けない。
        // 入力も Top として hide の引数の不一致を避け、結果の狭めだけを観測する。
        (
            "public Top result",
            "Scope.PathIn",
            "String",
            "bind top <- hide(path: path)\n bind narrow: Scope.PathIn[\"/data/a\"] <- top\n return \"unused\"",
            Some("E0401"),
        ),
        // Lean: CheckInferCertificates.leFuel。String と opaque の PathIn を暗黙に変換しない。
        (
            "string is not PathIn",
            "String",
            "Scope.PathIn[\"/data/a\"]",
            "return path",
            Some("E0401"),
        ),
        // Lean: CheckInferCertificates.leFuel。Top から狭い公開結果を作らない。
        (
            "Top return",
            "Scope.PathIn",
            "Scope.PathIn[\"/data/a\"]",
            "return path",
            Some("E0401"),
        ),
    ] {
        let source = format!(
            "{IMPORTS}function keep(path: Scope.PathIn[\"/data/a\"]) -> Scope.PathIn[\"/data/a\"]\n return path\nend function\nfunction hide(path: Scope.PathIn) -> Scope.PathIn\n return path\nend function\nfunction sample(path: {input}) -> {output}\n {body}\nend function"
        );
        if let Some(code) = expected {
            errors(&source, &[code]);
            if code == "E0519" {
                let result = check(&source);
                assert!(
                    result
                        .diagnostics
                        .iter()
                        .filter(|d| d.is_error())
                        .all(|d| super::scope_reason(d) == Some("unknownSource")),
                    "{name}: {:?}",
                    result.diagnostics
                );
            }
        } else {
            accepted(&source);
        }
    }
}

#[test]
fn u1_io_indices_follow_input_before_widening() {
    for (name, input, effect, body, expected) in [
        // Lean: ScopeSignatures.readTextIn / io_op、E_CallDirect、Eff.Covers。
        // File は ScopeSound.productionRules の対象外で、returnE 内でも入力の型を使う。
        (
            "inferred absolute range",
            "[\"/data/a\"]",
            "[\"/data/**\"]",
            "return File.readTextIn(path: path)",
            Some("[\"/data/a\"]"),
        ),
        // Lean: ScopeSignatures.readTextIn、RangeExpr.Covers (.based)、parsePathPatternText。
        (
            "inferred range based at data/a",
            "[\"data/a\"]",
            "[\"data/**\"]",
            "return File.readTextIn(path: path)",
            Some("[\"{root}/data/a\"]"),
        ),
        // 新の期待＝拒否（Lean も拒否）。ScopeSignatures.pathIn は opaque。
        // CheckInferCertificates.leFuel は opaque の異なる添字の保存を断る。
        (
            "wide value stored in a narrow slot",
            "[\"/data/a\"]",
            "[\"/data/**\"]",
            "bind wide: Scope.PathIn[\"/data/**\"] <- path\n return File.readTextIn(path: wide)",
            None,
        ),
        // Lean: Eff.Covers / Atom.Covers。狭い許容効果から入力の Top を逆算しない。
        (
            "Top cannot supply a narrow input",
            "",
            "[\"/data/**\"]",
            "return File.readTextIn(path: path)",
            None,
        ),
        // Lean: E_Prim / ScopeSignatures.readTextIn、SignatureInstance。期待する入力で具体化する。
        (
            "annotated function value",
            "[\"/data/a\"]",
            "[\"/data/**\"]",
            "bind f: function(path: Scope.PathIn[\"/data/a\"]) -> Result[String, IOError] uses File.Read[\"/data/a\"] <- File.readTextIn\n return f(path: path)",
            Some("[\"/data/a\"]"),
        ),
        // Lean: E_Prim / SignatureInstance、E_Call。後の入力からも同じ一つの範囲を選ぶ。
        (
            "inferred function value",
            "[\"/data/a\"]",
            "[\"/data/**\"]",
            "bind f <- File.readTextIn\n return f(path: path)",
            Some("[\"/data/a\"]"),
        ),
    ] {
        let source = format!(
            "{IMPORTS}function sample(path: Scope.PathIn{input}) -> Result[String, IOError] uses File.Read{effect}\n {body}\nend function"
        );
        if let Some(expected) = expected {
            let program = accepted(&source);
            let binding = program
                .resolved
                .stdlib("Benitoite.IO.File.readTextIn")
                .unwrap();
            let heads: Vec<_> = program
                .resolved
                .refs
                .iter()
                .filter_map(|(node, target)| (*target == binding).then_some(node))
                .collect();
            assert_eq!(heads.len(), 1, "{name}");
            let ranges = program.types.call_ranges.get(heads[0]).unwrap();
            assert_eq!(ranges.len(), 1, "{name}");
            assert_eq!(ranges[0].suffix(), expected, "{name}");
        } else if name == "wide value stored in a narrow slot" {
            // 失敗した初期化から続く IO の診断数は契約に含めず、保存位置の型不一致を確かめる。
            let checked = check(&source);
            assert!(
                checked.diagnostics.iter().any(|d| d.code
                    == Some(benitoite_core::diag::DiagCode::E0401)
                    && d.primary.as_ref().is_some_and(|label| {
                        let span = label.span;
                        source.get(
                            usize::try_from(span.start.0).unwrap()
                                ..usize::try_from(span.end.0).unwrap(),
                        ) == Some("path")
                    })),
                "{name}: {:?}",
                checked.diagnostics
            );
            assert!(
                checked
                    .diagnostics
                    .iter()
                    .all(|d| d.kind != benitoite_core::diag::ReportKind::Internal)
            );
        } else {
            errors(&source, &["E0519"]);
            // Lean: Eff.Covers は拒否を決める。必須の判定の CoverFailure の理由は課さない。
        }
    }
}

#[test]
fn u1_stored_io_inputs_keep_their_contract() {
    for (name, body) in [
        // Lean: TelClosure.apply / ScopedCallContracts.single_inputs。callback の実入力を使う。
        (
            "callback",
            "bind invoke <- lambda(f: function(path: Scope.PathIn[\"/data/a\"]) -> Result[String, IOError] uses File.Read[\"/data/a\"]) -> Result[String, IOError] uses File.Read[\"/data/a\"]\n return f(path: path)\n end lambda\n return invoke(f: File.readTextIn)",
        ),
        // Lean: HasTypeVQ.con_field / HasTypeVsQ.get。ADT の同じ欄の型を保つ。
        (
            "ADT",
            "bind saved <- Option.Some(path)\n return match saved with\n case Option.Some(value) -> File.readTextIn(path: value)\n case Option.None -> Result.Ok(\"none\")\n end match",
        ),
        // Lean: HasTypeEachQ.member / HasTypeVQ.list_element_facts。任意要素の同じ添字を保つ。
        (
            "List",
            "bind saved <- [path]\n return match saved with\n case [value, ..] -> File.readTextIn(path: value)\n case [] -> Result.Ok(\"none\")\n end match",
        ),
        // Lean: StoreOk.ref_cell / HasTypeVQ.reference_cell_inputs。読み出した実セルの型を使う。
        (
            "Reference",
            "bind saved <- Reference.new(path)\n return File.readTextIn(path: Reference.get(saved))",
        ),
        // Lean: StoreOk.lazy_cell。未評価の thunk を対象とせず force の結果を渡す。
        (
            "Lazy",
            "bind saved <- lazy path end lazy\n return File.readTextIn(path: Lazy.force(saved))",
        ),
    ] {
        let source = format!(
            "{IMPORTS}function sample(path: Scope.PathIn[\"/data/a\"]) -> Result[String, IOError] uses File.Read[\"/data/a\"], State\n {body}\nend function"
        );
        let program = accepted(&source);
        let binding = program
            .resolved
            .stdlib("Benitoite.IO.File.readTextIn")
            .unwrap();
        let heads: Vec<_> = program
            .resolved
            .refs
            .iter()
            .filter_map(|(node, target)| (*target == binding).then_some(node))
            .collect();
        assert_eq!(heads.len(), 1, "{name}");
        let ranges = program.types.call_ranges.get(heads[0]).unwrap();
        assert_eq!(ranges.len(), 1, "{name}");
        assert_eq!(ranges[0].suffix(), "[\"/data/a\"]", "{name}");
        // 同じ表の拒否の対照。許容効果だけを別対象へ替えても、入力を逆算しない。
        // Lean: Eff.Covers / Atom.Covers、ScopedTargetExamples.incomparable。
        let rejected = source.replace(
            "uses File.Read[\"/data/a\"], State",
            "uses File.Read[\"/other/a\"], State",
        );
        errors(&rejected, &["E0519"]);
    }
}

#[test]
fn u1_incomparable_function_inputs_are_rejected() {
    // Lean の CheckInfer.joinType / inferLe / CheckSubtyping.LeCertificate.checkAs に従い、合流した型から範囲を推論する。
    // 同じ名前・結果型を持つ関数を使い、opaque の異なる入力添字だけを比較不能にする。
    // 結果型の違い又は許容効果の漏れによる拒否で代用しない。
    let source = format!(
        r#"{IMPORTS}function left(path: Scope.PathIn["/left/a"]) -> Result[String, IOError] uses File.Read
 return File.readTextIn(path: path)
end function
function right(path: Scope.PathIn["/right/a"]) -> Result[String, IOError] uses File.Read
 return File.readTextIn(path: path)
end function
function sample(flag: Boolean) -> Unit
 bind f <- if flag then left else right end if
 return ()
end function"#
    );
    errors(&source, &["E0401"]);
}

#[test]
fn file_single_target_signatures_follow_inputs_and_expected_function_inputs() {
    let narrow = Range::Path(PathPattern::parse("/data/**").unwrap());
    for (name, extra, result_type, effect) in [
        ("readTextIn", "", "String", BuiltinEffectId::FILE_READ),
        ("readBytesIn", "", "Bytes", BuiltinEffectId::FILE_READ),
        (
            "writeTextIn",
            ", text: String",
            "Unit",
            BuiltinEffectId::FILE_WRITE,
        ),
        (
            "appendTextIn",
            ", text: String",
            "Unit",
            BuiltinEffectId::FILE_WRITE,
        ),
        (
            "writeBytesIn",
            ", content: Bytes",
            "Unit",
            BuiltinEffectId::FILE_WRITE,
        ),
        (
            "appendBytesIn",
            ", content: Bytes",
            "Unit",
            BuiltinEffectId::FILE_WRITE,
        ),
    ] {
        let effect_name = if effect == BuiltinEffectId::FILE_READ {
            "Read"
        } else {
            "Write"
        };
        let args = match extra {
            ", text: String" => ", text: text",
            ", content: Bytes" => ", content: content",
            _ => "",
        };
        let direct = format!(
            "function sample(path: Scope.PathIn[\"/data/**\"]{extra}) -> Result[{result_type}, IOError] uses File.{effect_name}[\"/data/**\"]\n return File.{name}(path: path{args})\nend function"
        );
        let expected_function = format!(
            "function sample() -> function(path: Scope.PathIn[\"/data/**\"]{extra}) -> Result[{result_type}, IOError] uses File.{effect_name}[\"/data/**\"]\n return File.{name}\nend function"
        );
        let unannotated =
            format!("function sample() -> Unit\n bind operation <- File.{name}\n ()\nend function");
        for (body, expected) in [
            (direct, narrow.clone()),
            (expected_function, narrow.clone()),
            (unannotated, Range::Top),
        ] {
            let source = format!("{IMPORTS}{body}");
            let program = accepted(&source);
            let binding = program
                .resolved
                .stdlib(&format!("Benitoite.IO.File.{name}"))
                .unwrap();
            let scheme = program.types.decl_types.get(binding).unwrap();
            let signature = program.types.range_signatures.get(binding).unwrap();
            assert_eq!(signature.kinds, [Kind::Path]);
            assert_eq!(signature.range_count(), 1);
            assert_eq!(
                signature.shape,
                IoShape::Single {
                    kind: Kind::Path,
                    position: 0
                }
            );
            assert!(
                matches!(scheme.params.first(), Some(Ty::Con(TyCon::Builtin(BuiltinTypeId::PATH_IN), args, ix)) if args.is_empty() && ix == &RangeIndex::var(0))
            );
            assert_eq!(
                scheme.effects.names,
                [EffectName::Builtin(effect, RangeIndex::var(0))]
            );
            let heads: Vec<_> = program
                .resolved
                .refs
                .iter()
                .filter_map(|(node, target)| (*target == binding).then_some(node))
                .collect();
            assert_eq!(heads.len(), 1, "{source}: {heads:?}");
            let head = heads[0];
            assert_eq!(
                program.types.call_ranges.get(head),
                Some(&vec![RangeIndex::fixed(expected.clone())]),
                "{source}"
            );
            let Ty::Fn(function) = program.types.expr_types.get(head).unwrap() else {
                panic!("operation must have a function type: {source}");
            };
            assert_eq!(
                function.params.first(),
                Some(&Ty::Con(
                    TyCon::Builtin(BuiltinTypeId::PATH_IN),
                    vec![],
                    RangeIndex::fixed(expected.clone())
                )),
                "{source}"
            );
            assert_eq!(
                function.effects.names,
                [EffectName::Builtin(effect, RangeIndex::fixed(expected))],
                "{source}"
            );
            assert!(function.effects.vars.is_empty(), "{source}");
        }
        let wrong_input = format!(
            "{IMPORTS}function sample(path: String{extra}) -> Result[{result_type}, IOError] uses File.{effect_name}\n return File.{name}(path: path{args})\nend function"
        );
        errors(&wrong_input, &["E0401"]);
    }
    let aliased = r#"import Benitoite.Unofficial.IO.File as Files
import Benitoite.Unofficial.Scope
function sample(path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses Files.Read["/data/**"]
 return Files.readTextIn(path: path)
end function"#;
    // 組み込みのエフェクトを宣言するモジュールは改名できない。
    errors(aliased, &["E0339"]);
}

#[test]
fn file_io_constraints_choose_check_indices_and_top_cannot_be_narrowed_afterward() {
    for (annotation, indirect, expected_suffix) in [
        (
            ": Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]",
            false,
            "[\"/data/**\"]",
        ),
        ("", false, "[\"/data/**\"]"),
        ("", true, ""),
    ] {
        let invocation = if indirect {
            "readTop(path: checkedPath)"
        } else {
            "File.readTextIn(path: checkedPath)"
        };
        let top_callee = if indirect {
            "function readTop(path: Scope.PathIn) -> Result[String, IOError] uses File.Read\n return File.readTextIn(path: path)\nend function\n"
        } else {
            ""
        };
        let source = format!(
            r#"{IMPORTS}{top_callee}function sample(path: String) -> Result[String, IOError] uses File.Read
 bind checked{annotation} <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(checkedPath) ->
  {invocation}
 case Result.Error(_) -> Result.Ok("failed check")
 end match
end function"#
        );
        let program = accepted(&source);
        let ranges: Vec<_> = program
            .types
            .call_ranges
            .iter()
            .filter(|(_, ranges)| !ranges.is_empty())
            .collect();
        assert_eq!(ranges.len(), 2, "{source}: {ranges:?}");
        assert!(
            ranges
                .iter()
                .all(|(_, ranges)| ranges.len() == 1 && ranges[0].suffix() == expected_suffix),
            "{source}: {ranges:?}"
        );
        if indirect {
            let rejected = source.replace("readTop(path: checkedPath)", "bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: checkedPath)\n readTop(path: checkedPath)");
            errors(&rejected, &["E0519"]);
            let result = check(&rejected);
            assert!(
                result
                    .diagnostics
                    .iter()
                    .any(|d| d.is_error() && super::scope_reason(d) == Some("notCovered")),
                "{rejected}\n{:?}",
                result.diagnostics
            );
        }
    }
}

#[test]
fn file_handler_clause_projection_and_widen_require_local_facts_for_non_top() {
    for (index, clause, expected_reason) in [
        // 新の期待＝拒否（Lean も拒否）。OpenScopeAccept.contextsExpr は handleE を辿らず、
        // ScopeLower.analyzeClauses / ScopeState.Run.enter は空の事実で始める。
        // ScopeAccept.acceptCall / acceptRange が非 Top を unknownSource で断る。
        (
            "[\"/data/a\"]",
            "bind text <- Scope.pathInValue(path: captured)\n resume(Result.Ok(text))",
            Some("unknownSource"),
        ),
        // Lean: 同じ contextsExpr / analyzeClauses / Run.enter / acceptRange。明示 API でも保持値の射影に非 Top の由来が要る。
        (
            "[\"/data/a\"]",
            "bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: captured)\n resume(Result.Ok(\"wide\"))",
            Some("unknownSource"),
        ),
        // Lean: ScopeAccept.acceptRange_top。Top の射影は事実を要しない。
        (
            "",
            "bind text <- Scope.pathInValue(path: captured)\n resume(Result.Ok(text))",
            None,
        ),
        // Lean: ScopeAccept.acceptRange_top、ScopeSignatures.admitsR の Top 自身の被覆。
        (
            "",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: captured)\n resume(Result.Ok(\"wide\"))",
            None,
        ),
        // Lean: ScopeAccept.acceptRange。Top を非 Top の契約が覆う証拠はない。
        (
            "",
            "bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: captured)\n resume(Result.Ok(\"wide\"))",
            Some("unknownSource"),
        ),
    ] {
        let source = format!(
            "{IMPORTS}function sample(path: Scope.PathIn{index}) -> Result[String, IOError] uses File.Read{index}\n return handle File.readTextIn(path: path) with\n case File.readTextIn(captured) ->\n {clause}\n end handle\nend function"
        );
        if let Some(reason) = expected_reason {
            errors(&source, &["E0519"]);
            let result = check(&source);
            assert!(
                result
                    .diagnostics
                    .iter()
                    .any(|d| d.is_error() && super::scope_reason(d) == Some(reason)),
                "{source}\n{:?}",
                result.diagnostics
            );
        } else {
            accepted(&source);
        }
    }
}

#[test]
fn u1_path_clause_implicit_widening_is_rejected() {
    // Lean の ScopeSignatures.pathIn の型と CheckInferCertificates.leFuel の範囲引数の比較に従う。
    // opaque の入力添字が不変であるため、暗黙拡大の保存自体を断る。
    errors(
        &format!(
            r#"{IMPORTS}function sample(path: Scope.PathIn["/data/a"]) -> Result[String, IOError] uses File.Read["/data/a"]
 return handle File.readTextIn(path: path) with
 case File.readTextIn(captured) ->
  bind wide: Scope.PathIn["/data/**"] <- captured
  resume(Result.Ok("unused"))
 end handle
end function"#
        ),
        &["E0401"],
    );
}

#[test]
fn file_handler_unhandled_write_is_accepted_but_captured_index_is_invariant() {
    let source = format!(
        r#"{IMPORTS}effect Tick
 function tick() -> Unit
end effect
function sample(path: Scope.PathIn["/data/a.txt"]) -> Unit uses File.Write["/data/**"]
 return handle
  bind _ <- File.writeTextIn(path: path, text: "x")
  tick()
 with
 case tick() -> resume(())
 end handle
end function"#
    );
    accepted(&source);
    for (index, expected) in [("/data/a.txt", &[][..]), ("/data/**", &["E0401"][..])] {
        let source = format!(
            r#"{IMPORTS}function accept(path: Scope.PathIn["{index}"], text: String) -> Result[Unit, IOError]
 return Result.Ok(())
end function
function sample(path: Scope.PathIn["/data/a.txt"]) -> Result[Unit, IOError] uses File.Write["/data/**"]
 return handle File.writeTextIn(path: path, text: "x") with
 case File.writeTextIn(captured, text) -> resume(accept(path: captured, text: text))
 end handle
end function"#
        );
        errors(&source, expected);
        if expected.is_empty() {
            accepted(&source);
        }
    }
}

#[test]
fn file_handler_clause_io_on_another_path_remains_outside_the_handle() {
    let source = |effect| {
        format!(
            r#"{IMPORTS}function sample(protectedPath: Scope.PathIn["/data/a"], other: Scope.PathIn["/logs/a"]) -> Result[Unit, IOError] uses {effect}
 return handle File.writeTextIn(path: protectedPath, text: "x") with
 case File.writeTextIn(captured, text) ->
  bind result <- File.writeTextIn(path: other, text: text)
  resume(result)
 case File.writeText(path, text) -> Result.Ok(())
 case File.appendText(path, text) -> Result.Ok(())
 case File.writeBytes(path, content) -> Result.Ok(())
 case File.appendBytes(path, content) -> Result.Ok(())
 case File.appendTextIn(path, text) -> Result.Ok(())
 case File.writeBytesIn(path, content) -> Result.Ok(())
 case File.appendBytesIn(path, content) -> Result.Ok(())
 case File.createDirectory(path) -> Result.Ok(())
 case File.remove(path) -> Result.Ok(())
 case File.removeTree(path) -> Result.Ok(())
 case File.rename(from, to) -> Result.Ok(())
 case File.openWriter(path, mode) -> Result.Ok(())
 case File.write(writer, text) -> Result.Ok(())
 case File.writeLine(writer, text) -> Result.Ok(())
 case File.writeChunk(writer, content) -> Result.Ok(())
 end handle
end function"#
        )
    };
    accepted(&source("File.Write[\"/logs/a\"]"));
    errors(&source("File.Write[\"/data/a\"]"), &["E0519"]);
}

#[test]
fn file_single_target_operations_work_in_implementation_methods_with_dictionaries() {
    let source = format!(
        r#"{IMPORTS}import Benitoite.Trait
trait Read[T]
 function read(value: T, path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
end trait
implement Read[String]
 function read(value: String, path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
  bind _ <- Trait.Show.show(value)
  return File.readTextIn(path: path)
 end function
end implement
function sample(path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
 return Read.read(value: "read", path: path)
end function"#
    );
    accepted(&source);
    let bad = source.replace("value: \"read\"", "value: 1");
    errors(&bad, &["E0705"]);
}

// 実ファイルの内容で対象の取り違えを観測し、プロセス全体の cwd は変更しない。
// IO の時点では再解決せず、At の保持対象を使うことを確かめる（設計書 03-06「Scope」）。
struct FileTargets {
    root: PathBuf,
    cwd: PathBuf,
    decoy: PathBuf,
}

impl FileTargets {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "benitoite-scoped-file-{name}-{}",
            std::process::id()
        ));
        let cwd = root.join("data");
        let decoy = root.join("decoy");
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::create_dir_all(&decoy).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
            cwd: cwd.canonicalize().unwrap(),
            decoy: decoy.canonicalize().unwrap(),
        }
    }

    fn reset(&self) {
        std::fs::write(self.root.join("a"), "root decoy").unwrap();
        std::fs::write(self.cwd.join("a"), "cwd target").unwrap();
        std::fs::write(self.decoy.join("a"), "io decoy").unwrap();
    }
}

impl Drop for FileTargets {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.root);
    }
}

fn compile_file_io(source: &str) -> benitoite_core::bytecode::program::CompiledProgram {
    let checked = pipeline::check_text(
        "file-at.bnt",
        source.as_bytes(),
        pipeline::CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(
        checked.error_count(),
        0,
        "{source}\n{:?}",
        checked.diagnostics
    );
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    assert!(benitoite_core::ir::check::check_program(&core).is_empty());
    let compiled = pipeline::compile(&core, checked.sources, &program.types.narrowed).unwrap();
    benitoite_core::bytecode::verify::verify(&compiled).unwrap();
    compiled
}

fn run_file_io(
    compiled: &benitoite_core::bytecode::program::CompiledProgram,
    targets: &FileTargets,
    working_directory: &std::path::Path,
    mode: benitoite_vm::vm::ExecMode,
) -> benitoite_vm::runtime::run::RunEnd {
    use benitoite_core::types::scope::{Path, expr::PathEnv};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
    use benitoite_vm::vm::VmConfig;

    run::run_program(
        compiled,
        RunEnv {
            builtins: benitoite_std::builtins::funcs::PARTS,
            externals: None,
            input: RunInput {
                path_env: PathEnv::new(
                    Path::parse(targets.root.to_str().unwrap()).unwrap(),
                    Path::parse(targets.cwd.to_str().unwrap()).unwrap(),
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap(),
                arguments: vec![],
                working_directory: working_directory.into(),
                script_directory: targets.root.clone(),
            },
            stdin: StdinSource::Empty,
            stdout: OutputTarget::Capture(Default::default()),
            stderr: OutputTarget::Capture(Default::default()),
            interrupt: Box::new(NoInterrupt),
            parts: None,
            http_proxy: None,
            mode,
            vm: VmConfig::default(),
            heap: HeapConfig::default(),
            dev_panic_after_first_write: false,
            profiler: None,
        },
    )
}

#[test]
fn at_value_reads_and_writes_same_target() {
    use benitoite_vm::runtime::run::EndKind;
    use benitoite_vm::vm::ExecMode;

    let targets = FileTargets::new("at");
    // ScopedIOResponse.ioResponse: 観測するのは最初の保持対象。返却値と実ファイルで照合する。
    for (operation, arguments, render, observation, content) in [
        // ScopedIOResponse.Operation.readText / Payload.text
        ("readTextIn", "", "value", "cwd target", "cwd target"),
        // ScopedIOResponse.Operation.readBytes / Payload.bytes
        (
            "readBytesIn",
            "",
            "Bytes.toHex(value)",
            "63776420746172676574",
            "cwd target",
        ),
        // ScopedIOResponse.Operation.writeText / Payload.unit
        ("writeTextIn", ", text: \"new\"", "\"done\"", "done", "new"),
        // ScopedIOResponse.Operation.appendText / Payload.unit
        (
            "appendTextIn",
            ", text: \"+\"",
            "\"done\"",
            "done",
            "cwd target+",
        ),
        // ScopedIOResponse.Operation.writeBytes / Payload.unit
        (
            "writeBytesIn",
            ", content: String.toUTF8(\"new\")",
            "\"done\"",
            "done",
            "new",
        ),
        // ScopedIOResponse.Operation.appendBytes / Payload.unit
        (
            "appendBytesIn",
            ", content: String.toUTF8(\"+\")",
            "\"done\"",
            "done",
            "cwd target+",
        ),
    ] {
        let effect = if operation.starts_with("read") {
            "Read"
        } else {
            "Write"
        };
        let source = format!(
            r#"{IMPORTS}import Benitoite.Unofficial.IO.Process
function main() -> Result[Unit, String] uses Process.Environment, File.{effect}["data/**"]
 bind bases <- Process.pathBases()
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "a")
 return match checked with
 case Result.Ok(path) ->
  bind result <- File.{operation}(path: path{arguments})
  match result with
  case Result.Ok(value) -> Result.Error({render})
  case Result.Error(_) -> Result.Error("io error")
  end match
 case Result.Error(_) -> Result.Error("scope error")
 end match
end function"#
        );
        let compiled = compile_file_io(&source);
        for mode in [ExecMode::Direct, ExecMode::Request] {
            // 同じ σ の通常実行に加え、IO 側の cwd が異なっても絶対パスを保つことを確かめる。
            for io_cwd in [&targets.cwd, &targets.decoy] {
                targets.reset();
                let end = run_file_io(&compiled, &targets, io_cwd, mode);
                assert_eq!(end.end, EndKind::MainError, "{operation} {mode:?}: {end:?}");
                assert_eq!(
                    end.main_error.as_deref(),
                    Some(observation),
                    "{operation} {mode:?}: {end:?}"
                );
                assert_eq!(end.exit_code, 1, "{operation} {mode:?}: {end:?}");
                assert!(end.reports.is_empty(), "{operation} {mode:?}: {end:?}");
                assert_eq!(
                    std::fs::read(targets.cwd.join("a")).unwrap(),
                    content.as_bytes(),
                    "{operation} {mode:?}"
                );
                assert_eq!(
                    std::fs::read(targets.root.join("a")).unwrap(),
                    b"root decoy",
                    "{operation} {mode:?}"
                );
                assert_eq!(
                    std::fs::read(targets.decoy.join("a")).unwrap(),
                    b"io decoy",
                    "{operation} {mode:?}"
                );
            }
        }
    }
}

#[test]
fn based_effect_covers_at_value() {
    for (pattern, expected) in [
        // RangeExpr.Covers の based/based の腕: 裸の pattern と効果はともに root を基準とする。
        ("data/**", &[][..]),
        // RangeExpr.Covers: 異なる起点の腕は偽。解決先が一致し得ても被覆しない。
        ("{cwd}/data/**", &["E0519"][..]),
    ] {
        let source = format!(
            r#"{IMPORTS}function sample(bases: Scope.PathBases, target: String) -> Result[String, IOError] uses File.Read["data/**"]
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{pattern}", path: target)
 return match checked with
 case Result.Ok(path) -> File.readTextIn(path: path)
 case Result.Error(_) -> Result.Ok("scope error")
 end match
end function"#
        );
        errors(&source, expected);
        if expected.is_empty() {
            accepted(&source);
        } else {
            let checked = check(&source);
            let diagnostic = checked.diagnostics.iter().find(|d| d.is_error()).unwrap();
            assert!(
                super::scope_reason(diagnostic) == Some("notCovered"),
                "{diagnostic:?}"
            );
            assert!(diagnostic.message.contains("File.Read"), "{diagnostic:?}");
            assert!(
                diagnostic.message.contains("{cwd}/data/**"),
                "{diagnostic:?}"
            );
        }
    }
}

#[test]
fn legacy_file_relative_meaning_is_unchanged() {
    use benitoite_vm::runtime::run::EndKind;
    use benitoite_vm::vm::ExecMode;

    let targets = FileTargets::new("legacy");
    let source = format!(
        r#"{IMPORTS}function main() -> Result[Unit, String] uses File.Read
 bind result <- File.readText("a")
 return match result with
 case Result.Ok(text) -> Result.Error(text)
 case Result.Error(_) -> Result.Error("io error")
 end match
end function"#
    );
    let compiled = compile_file_io(&source);
    for mode in [ExecMode::Direct, ExecMode::Request] {
        targets.reset();
        let end = run_file_io(&compiled, &targets, &targets.cwd, mode);
        assert_eq!(end.end, EndKind::MainError, "{mode:?}: {end:?}");
        assert_eq!(
            end.main_error.as_deref(),
            Some("cwd target"),
            "{mode:?}: {end:?}"
        );
        assert_eq!(end.exit_code, 1, "{mode:?}: {end:?}");
        assert!(end.reports.is_empty(), "{mode:?}: {end:?}");
    }
}
