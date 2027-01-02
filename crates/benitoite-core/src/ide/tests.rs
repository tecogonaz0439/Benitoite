//! 問い合わせの本体の試験: ファイルの分け方とファイルの鍵、対象の字面、コードの探索の検査の切り替え、
//! 結果の合わせ方。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::Path;

use super::target::{TargetSpec, parse};
use super::workspace::{FileClass, classify, file_key};
use super::{MessageKind, Severity, Stage, Status};

fn module(name: &[&str]) -> FileClass {
    FileClass::Module {
        name: name.iter().map(|s| (*s).to_owned()).collect(),
    }
}

const ENTRY: FileClass = FileClass::Entry {
    stdlib_prefixed: false,
};

#[test]
fn files_with_every_segment_uppercase_are_modules() {
    assert_eq!(classify(&["Lib", "Price.bnt"]), module(&["Lib", "Price"]));
    assert_eq!(classify(&["Price.bnt"]), module(&["Price"]));
    assert_eq!(classify(&["A_1", "B2.bnt"]), module(&["A_1", "B2"]));
}

#[test]
fn files_with_a_lowercase_segment_are_entries() {
    // 根の main.bnt、試験のファイル、小文字のディレクトリの下のファイルは import できない
    assert_eq!(classify(&["main.bnt"]), ENTRY);
    assert_eq!(classify(&["tests", "price_test.bnt"]), ENTRY);
    assert_eq!(classify(&["lib", "Util.bnt"]), ENTRY);
    assert_eq!(classify(&["Lib", "util.bnt"]), ENTRY);
    // 段の字の決まりは import の探索と同じ（ハイフンは段に使えない）
    assert_eq!(classify(&["Lib", "Price-2.bnt"]), ENTRY);
    assert_eq!(classify(&["Lib", "Price.txt"]), ENTRY);
    assert_eq!(classify(&[]), ENTRY);
}

#[test]
fn files_under_the_stdlib_root_are_entries_with_a_warning() {
    let prefixed = FileClass::Entry {
        stdlib_prefixed: true,
    };
    assert_eq!(classify(&["Benitoite.bnt"]), prefixed);
    assert_eq!(classify(&["Benitoite", "Foo.bnt"]), prefixed);
    // 先頭の段だけを見る
    assert_eq!(
        classify(&["Lib", "Benitoite.bnt"]),
        module(&["Lib", "Benitoite"])
    );
    // 小文字の段を含めば、警告の無い入口のファイル
    assert_eq!(classify(&["Benitoite", "foo.bnt"]), ENTRY);
}

#[test]
fn file_keys_do_not_depend_on_how_the_root_is_written() {
    let key = Some("Lib/Price.bnt".to_owned());
    assert_eq!(file_key(Path::new("."), Path::new("./Lib/Price.bnt")), key);
    assert_eq!(file_key(Path::new("."), Path::new("Lib/Price.bnt")), key);
    assert_eq!(file_key(Path::new(""), Path::new("Lib/Price.bnt")), key);
    assert_eq!(
        file_key(
            Path::new("./shop/"),
            Path::new("shop/Lib/../Lib/./Price.bnt")
        ),
        key
    );
    assert_eq!(
        file_key(Path::new("/w/shop"), Path::new("/w/shop/Lib/Price.bnt")),
        key
    );
}

#[test]
fn file_keys_reject_paths_outside_the_root() {
    assert_eq!(
        file_key(Path::new("shop"), Path::new("other/Lib.bnt")),
        None
    );
    assert_eq!(
        file_key(Path::new("shop"), Path::new("shop/../Lib.bnt")),
        None
    );
    assert_eq!(file_key(Path::new("shop"), Path::new("shop")), None);
    assert_eq!(file_key(Path::new("."), Path::new("../Lib.bnt")), None);
    // 絶対のパスと相対のパスは混ぜない
    assert_eq!(
        file_key(Path::new("/shop"), Path::new("shop/Lib.bnt")),
        None
    );
}

#[test]
fn file_keys_accept_a_relative_root_that_starts_with_parent_segments() {
    // `--root=../shop` で集めたパスは根の字面を接頭辞に持つ。先頭の `..` を根の外と取り違えない
    let key = Some("Lib/Price.bnt".to_owned());
    assert_eq!(
        file_key(Path::new("../shop"), Path::new("../shop/Lib/Price.bnt")),
        key
    );
    assert_eq!(
        file_key(
            Path::new("../../w/shop/"),
            Path::new("../../w/shop/./Lib/Price.bnt")
        ),
        key
    );
    assert_eq!(
        file_key(Path::new("../shop"), Path::new("../shop/../Lib.bnt")),
        None
    );
    assert_eq!(
        file_key(Path::new("../shop"), Path::new("../other/Lib.bnt")),
        None
    );
    assert_eq!(file_key(Path::new("../shop"), Path::new("Lib.bnt")), None);
}

fn position(path: &str, line: u32, column: Option<u32>) -> TargetSpec {
    TargetSpec::Position {
        path: path.to_owned(),
        line,
        column,
    }
}

fn name(segments: &[&str]) -> TargetSpec {
    TargetSpec::Name {
        segments: segments.iter().map(|s| (*s).to_owned()).collect(),
    }
}

#[test]
fn targets_with_a_slash_or_a_bnt_suffix_are_positions() {
    assert_eq!(
        parse("Lib/Price.bnt:9:17"),
        position("Lib/Price.bnt", 9, Some(17))
    );
    assert_eq!(parse("Lib/Price.bnt:9"), position("Lib/Price.bnt", 9, None));
    assert_eq!(parse("main.bnt:5:23"), position("main.bnt", 5, Some(23)));
    assert_eq!(
        parse("Lib/Price.bnt"),
        TargetSpec::File {
            path: "Lib/Price.bnt".to_owned()
        }
    );
    assert_eq!(
        parse("tests/"),
        TargetSpec::File {
            path: "tests/".to_owned()
        }
    );
    // 数でない末尾は外さず、ファイルの字面として残す（ファイルが無ければ fileNotInWorkspace）
    assert_eq!(
        parse("Lib/Price.bnt:x"),
        TargetSpec::File {
            path: "Lib/Price.bnt:x".to_owned()
        }
    );
    // 外すのは二つまで
    assert_eq!(parse("a/b.bnt:1:2:3"), position("a/b.bnt:1", 2, Some(3)));
    // `bnt` という名前の宣言の修飾名は位置の形として読む
    assert_eq!(
        parse("Lib.bnt"),
        TargetSpec::File {
            path: "Lib.bnt".to_owned()
        }
    );
}

#[test]
fn other_targets_are_names() {
    assert_eq!(parse("Lib.Price.total"), name(&["Lib", "Price", "total"]));
    assert_eq!(parse("total"), name(&["total"]));
    assert_eq!(parse("Shape.isCircle"), name(&["Shape", "isCircle"]));
    // 数を付けても `.bnt` で終わらず `/` も無ければ名前の形（段の字に `:` は使えない）
    assert_eq!(parse("total:3"), TargetSpec::Malformed);
    assert_eq!(parse("Lib..total"), TargetSpec::Malformed);
    assert_eq!(parse(""), TargetSpec::Malformed);
    assert_eq!(parse(".total"), TargetSpec::Malformed);
}

#[test]
fn implementation_functions_keep_the_type_text() {
    let impl_fn = |class: &[&str], ty: &str, function: &str| TargetSpec::ImplFunction {
        class: class.iter().map(|s| (*s).to_owned()).collect(),
        ty: ty.to_owned(),
        function: function.to_owned(),
    };
    assert_eq!(
        parse("Describe[Integer].describe"),
        impl_fn(&["Describe"], "Integer", "describe")
    );
    assert_eq!(parse("Show[List].show"), impl_fn(&["Show"], "List", "show"));
    assert_eq!(
        parse("Lib.Show[List[T]].show"),
        impl_fn(&["Lib", "Show"], "List[T]", "show")
    );
    assert_eq!(parse("Show[List[T].show"), TargetSpec::Malformed);
    assert_eq!(parse("Show[].show"), TargetSpec::Malformed);
    assert_eq!(parse("Show[List]show"), TargetSpec::Malformed);
    assert_eq!(parse("Show[List].show.x"), TargetSpec::Malformed);
}

#[test]
fn slashes_inside_brackets_do_not_make_a_position() {
    // 型の中の範囲（`File.Read["/data/**"]`）の `/` は、実装の中の関数の名前の一部である
    assert_eq!(
        parse("Describe[File.Read[\"/data/**\"]].describe"),
        TargetSpec::ImplFunction {
            class: vec!["Describe".to_owned()],
            ty: "File.Read[\"/data/**\"]".to_owned(),
            function: "describe".to_owned(),
        }
    );
    // 角括弧の外の `/` は位置の形
    assert_eq!(parse("a[b]/c.bnt:1"), position("a[b]/c.bnt", 1, None));
    assert_eq!(
        parse("Lib/[x"),
        TargetSpec::File {
            path: "Lib/[x".to_owned()
        }
    );
}

fn locate(text: &str, line: u32, column: Option<u32>) -> Option<u32> {
    let source = crate::base::Source::new(
        "a.bnt".to_owned(),
        crate::base::SourceKind::User,
        text.as_bytes().to_vec(),
    );
    super::target::locate(&source, line, column).map(|pos| pos.0)
}

#[test]
fn positions_count_columns_in_code_points() {
    let text = "bind a <- 1\n  \"日本\" x\r\nlast";
    assert_eq!(locate(text, 1, Some(1)), Some(0));
    assert_eq!(locate(text, 1, Some(6)), Some(5));
    assert_eq!(locate(text, 1, None), Some(0));
    // 行の末尾（改行の前）までは位置として受け付ける
    assert_eq!(locate(text, 1, Some(12)), Some(11));
    assert_eq!(locate(text, 1, Some(13)), None);
    // 「日本」の後の `"` は 6 列目、`x` は 8 列目（バイトでは 2 + 1 + 6 + 1 + 1 = 11 番目）
    assert_eq!(locate(text, 2, Some(6)), Some(12 + 9));
    assert_eq!(locate(text, 2, Some(8)), Some(12 + 11));
    assert_eq!(locate(text, 3, Some(4)), Some(text.len() as u32 - 1));
    assert_eq!(locate(text, 3, Some(6)), None);
    assert_eq!(locate(text, 4, None), None);
    assert_eq!(locate(text, 0, None), None);
    assert_eq!(locate(text, 2, Some(0)), None);
    // 最後の改行の後の空の行は 1 列目だけ
    assert_eq!(locate("a\n", 2, Some(1)), Some(2));
    assert_eq!(locate("a\n", 2, Some(2)), None);
    assert_eq!(locate("a\n", 3, None), None);
    // 先頭の BOM は列に数えない
    assert_eq!(locate("\u{feff}ab", 1, Some(2)), Some(4));
}

#[test]
fn positions_skip_the_bom_and_the_carriage_return_of_a_line_end() {
    // 字句解析器は BOM を読み飛ばすので、1 行 1 列は BOM の後を指す
    assert_eq!(locate("\u{feff}ab", 1, Some(1)), Some(3));
    assert_eq!(locate("\u{feff}ab", 1, None), Some(3));
    assert_eq!(locate("\u{feff}ab\ncd", 2, Some(1)), Some(6));
    // CR LF の行の末尾は CR の前。CR を 1 列と数えない
    assert_eq!(locate("abc\r\nd", 1, Some(4)), Some(3));
    assert_eq!(locate("abc\r\nd", 1, Some(5)), None);
    assert_eq!(locate("abc\r\nd", 2, Some(1)), Some(5));
    // LF の前に無い CR は行の中の文字として数える（`Source::line_col` と同じ）
    assert_eq!(locate("a\rb", 1, Some(3)), Some(2));
    // 多バイトの文字の後の列（`é` は 2 バイト、`日` は 3 バイト）
    assert_eq!(locate("é日x\n", 1, Some(2)), Some(2));
    assert_eq!(locate("é日x\n", 1, Some(3)), Some(5));
    assert_eq!(locate("é日x\n", 1, Some(4)), Some(6));
    assert_eq!(locate("é日x\n", 1, Some(5)), None);
}

#[test]
fn positions_count_invalid_bytes_as_line_col_does() {
    let source = crate::base::Source::new(
        "a.bnt".to_owned(),
        crate::base::SourceKind::User,
        b"a\xFFb\n\xE3\x81z".to_vec(),
    );
    let at = |line, column| super::target::locate(&source, line, Some(column)).map(|pos| pos.0);
    assert_eq!(at(1, 2), Some(1));
    assert_eq!(at(1, 3), Some(2));
    assert_eq!(at(2, 2), Some(5));
    assert_eq!(at(2, 3), Some(6));
}

#[test]
fn stages_order_from_the_earliest() {
    assert!(Stage::Parse < Stage::Resolve);
    assert!(Stage::Resolve < Stage::Typecheck);
    assert!(Stage::Typecheck < Stage::Checked);
    let names: Vec<_> = [
        Stage::Parse,
        Stage::Resolve,
        Stage::Typecheck,
        Stage::Checked,
    ]
    .into_iter()
    .map(Stage::as_str)
    .collect();
    assert_eq!(names, ["parse", "resolve", "typecheck", "checked"]);
}

#[test]
fn message_kinds_have_stable_names_and_severities() {
    use MessageKind::*;
    let all = [
        (NotFound, "notFound", Severity::Error),
        (Ambiguous, "ambiguous", Severity::Error),
        (NoNameAtPosition, "noNameAtPosition", Severity::Error),
        (FileNotInWorkspace, "fileNotInWorkspace", Severity::Error),
        (InvalidName, "invalidName", Severity::Error),
        (Unrenamable, "unrenamable", Severity::Error),
        (PostCheckFailed, "postCheckFailed", Severity::Error),
        (ReferencesChanged, "referencesChanged", Severity::Error),
        (WorkspaceChanged, "workspaceChanged", Severity::Error),
        (InvalidTypeQuery, "invalidTypeQuery", Severity::Error),
        (WriteFailed, "writeFailed", Severity::Error),
        (PublicRenamed, "publicRenamed", Severity::Warning),
        (StdlibPrefixedFile, "stdlibPrefixedFile", Severity::Warning),
        (
            DependencyAliasFailed,
            "dependencyAliasFailed",
            Severity::Warning,
        ),
    ];
    for (kind, text, severity) in all {
        assert_eq!(kind.as_str(), text);
        assert_eq!(kind.severity(), severity);
    }
}

#[test]
fn statuses_have_stable_names() {
    let names: Vec<_> = [
        Status::Ok,
        Status::QueryError,
        Status::CheckError,
        Status::UsageError,
        Status::InternalError,
    ]
    .into_iter()
    .map(Status::as_str)
    .collect();
    assert_eq!(
        names,
        [
            "ok",
            "queryError",
            "checkError",
            "usageError",
            "internalError"
        ]
    );
}

mod switch {
    //! コードの探索の検査の切り替えを入れても入れなくても、診断・参照の表・型の表が同じであること。
    //! 切り替えを入れたときだけ、誤りで止まった段までの表が残ること。

    use crate::ide::Stage;
    use crate::pipeline::{
        CheckOptions, CheckRequest, CheckResult, check_reachable_with_details, memory_entry,
    };

    fn check(source: &str, ide: bool) -> CheckResult {
        let (entry, fs) = memory_entry(&[("main.bnt", source.as_bytes())]);
        let request = CheckRequest {
            ide,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&entry, &fs, request).0
    }

    // 型検査の出力のうち、順の決まった表を全て比べる。HashMap と HashSet を持つ欄（推論の控え、
    // 合流の手引きの定義ごとの表、`narrowed`）は Debug の順が揺れるので、並べ替えられるものは並べ替えて
    // 比べ、ほかは除く。
    fn typeck_tables(types: &crate::typeck::TypeckOutput) -> Vec<(&'static str, String)> {
        let mut narrowed: Vec<String> = types.narrowed.iter().map(|s| format!("{s:?}")).collect();
        narrowed.sort();
        vec![
            ("expr_types", format!("{:?}", types.expr_types)),
            ("decl_types", format!("{:?}", types.decl_types)),
            ("call_plans", format!("{:?}", types.call_plans)),
            ("type_args", format!("{:?}", types.type_args)),
            (
                "refine_obligations",
                format!("{:?}", types.refine_obligations),
            ),
            (
                "related_binding_types",
                format!("{:?}", types.related_binding_types),
            ),
            ("lambda_effects", format!("{:?}", types.lambda_effects)),
            ("operand_types", format!("{:?}", types.operand_types)),
            ("interp_types", format!("{:?}", types.interp_types)),
            ("refine_results", format!("{:?}", types.refine_results)),
            ("refine_leaves", format!("{:?}", types.refine_leaves)),
            ("testers", format!("{:?}", types.testers)),
            ("call_ranges", format!("{:?}", types.call_ranges)),
            ("builders", format!("{:?}", types.builders)),
            ("builder_ops", format!("{:?}", types.builder_ops)),
            ("join_guides", format!("{:?}", types.join_guides)),
            (
                "exit_return_types",
                format!("{:?}", types.exit_return_types),
            ),
            ("dicts", format!("{:?}", types.dicts)),
            ("try_kinds", format!("{:?}", types.try_kinds)),
            ("handlers", format!("{:?}", types.handlers)),
            ("lit_values", format!("{:?}", types.lit_values)),
            (
                "pattern_constants",
                format!("{:?}", types.pattern_constants),
            ),
            (
                "predicate_pattern_constants",
                format!("{:?}", types.predicate_pattern_constants),
            ),
            ("range_bounds", format!("{:?}", types.range_bounds)),
            ("alias_types", format!("{:?}", types.alias_types)),
            (
                "alias_declarations",
                format!("{:?}", types.alias_declarations),
            ),
            ("range_signatures", format!("{:?}", types.range_signatures)),
            ("condition_work", format!("{:?}", types.condition_work)),
            ("proof_steps", format!("{:?}", types.proof_steps)),
            (
                "selected_body_proof_steps",
                format!("{:?}", types.selected_body_proof_steps),
            ),
            (
                "selected_constant_proof_steps",
                format!("{:?}", types.selected_constant_proof_steps),
            ),
            (
                "record_refinements",
                format!("{:?}", types.record_refinements),
            ),
            (
                "record_field_types",
                format!("{:?}", types.record_field_types),
            ),
            (
                "effective_effects",
                format!("{:?}", types.effective_effects),
            ),
            ("consts", format!("{:?}", types.consts)),
            ("data_variances", format!("{:?}", types.data_variances)),
            ("traits", format!("{:?}", types.traits)),
            ("impls", format!("{:?}", types.impls)),
            ("skipped_bodies", format!("{:?}", types.skipped_bodies)),
            ("effects", format!("{:?}", types.effects)),
            ("main", format!("{:?}", types.main)),
            (
                "inference_failed_definitions",
                format!("{:?}", types.inference_failed_definitions),
            ),
            ("narrowed", narrowed.join(",")),
        ]
    }

    fn same_with_and_without_switch(source: &str) -> CheckResult {
        let plain = check(source, false);
        let ide = check(source, true);
        assert!(plain.ide.is_none());
        assert_eq!(
            format!("{:?}", plain.diagnostics),
            format!("{:?}", ide.diagnostics)
        );
        assert_eq!(plain.program.is_some(), ide.program.is_some());
        if let (Some(a), Some(b)) = (&plain.program, &ide.program) {
            assert_eq!(format!("{:?}", a.resolved), format!("{:?}", b.resolved));
            assert_eq!(typeck_tables(&a.types), typeck_tables(&b.types));
            // コードの探索の検査は、型検査と義務の要約の後に展開の後の本体の文を捨てる。ほかは同じであること
            let mut plain_asts = a.asts.clone();
            crate::ide::index::drop_bodies(&mut plain_asts);
            assert_eq!(format!("{plain_asts:?}"), format!("{:?}", b.asts));
        }
        ide
    }

    fn check_external(source: &str, skip_external_check: bool) -> CheckResult {
        let (entry, fs) = memory_entry(&[("main.bnt", source.as_bytes())]);
        let request = CheckRequest {
            ide: true,
            skip_external_check,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&entry, &fs, request).0
    }

    #[test]
    fn skipping_the_external_check_needs_no_checker_and_keeps_the_tables() {
        // 外部の関数があるのに照合器を渡さないと、照合を省かない検査は処理系の不具合の診断を出す
        let source = "@external(\"wasm\", \"x.wasm\", \"f\")
function f() -> Integer

function g() -> Integer
  return f()
end function
";
        let checked = check_external(source, false);
        assert!(checked.program.is_none());
        assert_eq!(checked.diagnostics.len(), 1, "{:?}", checked.diagnostics);
        assert_eq!(
            checked.diagnostics.first().map(|d| d.kind),
            Some(crate::diag::ReportKind::Internal)
        );
        assert_eq!(stage(&checked), Stage::Typecheck);
        let skipped = check_external(source, true);
        assert!(skipped.diagnostics.is_empty(), "{:?}", skipped.diagnostics);
        assert_eq!(stage(&skipped), Stage::Checked);
        let (Some(partial), Some(program)) = (
            checked.ide.as_ref().unwrap().partial.as_ref(),
            skipped.program.as_ref(),
        ) else {
            panic!("tables are missing");
        };
        // 照合は表を変えないので、省いた検査と止まった検査の表は同じ
        assert_eq!(
            format!("{:?}", partial.resolved.as_ref().unwrap()),
            format!("{:?}", program.resolved)
        );
        assert_eq!(
            typeck_tables(partial.types.as_ref().unwrap()),
            typeck_tables(&program.types)
        );
        // 外部の関数の無いプログラムでは、照合を省いても省かなくても同じ
        let plain = "function g() -> Integer\n  return 1\nend function\n";
        let a = check_external(plain, false);
        let b = check_external(plain, true);
        assert_eq!(
            format!("{:?}", a.diagnostics),
            format!("{:?}", b.diagnostics)
        );
        assert_eq!(
            typeck_tables(&a.program.as_ref().unwrap().types),
            typeck_tables(&b.program.as_ref().unwrap().types)
        );
    }

    fn stage(result: &CheckResult) -> Stage {
        result.ide.as_ref().map(|ide| ide.stage).unwrap()
    }

    // 名前 `name` のトップレベルの関数の、エフェクトの出どころの表の節（種類、呼び出しがあるか、捕まえたか）。
    fn origins_of(
        result: &CheckResult,
        name: &str,
    ) -> Vec<(crate::typeck::EffectOriginKind, bool, bool)> {
        let program = result.program.as_ref().unwrap();
        let binding = program
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| {
                binding.name == name && binding.kind == crate::resolve::BindingKind::Fn
            })
            .map(|(id, _)| id)
            .unwrap();
        program
            .types
            .ide_effect_origins
            .get(&binding)
            .unwrap()
            .as_ref()
            .unwrap()
            .iter()
            .map(|origin| {
                (
                    origin.kind,
                    origin.call.is_some(),
                    origin.handled_by.is_some(),
                )
            })
            .collect()
    }

    #[test]
    fn class_constraint_positions_are_kept_only_with_the_switch() {
        let source = "trait Speak[T]
  function speak(value: T) -> Unit
  function both[U: Speak](value: T, other: U) -> Unit
end trait

trait Loud[T: Speak]
  function loud(value: T) -> Unit
end trait

effect Say
  function say[T: Speak](value: T) -> Unit
end effect

implement Speak[Integer]
  function speak(value: Integer) -> Unit
    return ()
  end function

  function both[U: Speak](value: Integer, other: U) -> Unit
    return ()
  end function
end implement

implement[T: Speak] Speak[Option[T]]
  function speak(value: Option[T]) -> Unit
    return ()
  end function

  function both[U: Speak](value: Option[T], other: U) -> Unit
    return ()
  end function
end implement

function mixed[A: equality & Speak & Loud, effect E, B: Speak](a: A, f: function() -> Unit uses E, b: B) -> Unit uses E
  return ()
end function

function main() -> Unit
  handle say(value: 1) with
    case say(value) ->
      Speak.speak(value: value)
      resume(())
  end handle
end function
";
        let plain = check(source, false);
        assert_eq!(plain.error_count(), 0, "{:?}", plain.diagnostics);
        let types = &plain.program.as_ref().unwrap().types;
        assert_eq!(types.ide_class_constraint_spans.iter().count(), 0);
        assert_eq!(types.ide_clause_constraint_spans.iter().count(), 0);
        let result = same_with_and_without_switch(source);
        let program = result.program.as_ref().unwrap();
        let text = |span: crate::base::Span| {
            let start = usize::try_from(span.start.0).unwrap();
            let end = usize::try_from(span.end.0).unwrap();
            format!("{}@{start}", &source[start..end])
        };
        let at = |needle: &str, nth: usize| {
            let start = source.match_indices(needle).nth(nth).unwrap().0;
            format!("{needle}@{start}")
        };
        let spans_of = |name: &str, kind: fn(&crate::resolve::BindingKind) -> bool| {
            let found: Vec<Vec<String>> = program
                .resolved
                .bindings
                .iter()
                .filter(|(_, binding)| binding.name == name && kind(&binding.kind))
                .map(|(id, _)| {
                    program
                        .types
                        .ide_class_constraint_spans
                        .get(id)
                        .map(|spans| spans.iter().map(|span| text(*span)).collect())
                        .unwrap_or_else(|| vec!["(none)".to_owned()])
                })
                .collect();
            found
        };
        use crate::resolve::BindingKind;
        // 型の制約と同じ順（型パラメータの順、その中は書いた順。組み込みの制約とエフェクトの変数は数えない）
        assert_eq!(
            spans_of("mixed", |kind| *kind == BindingKind::Fn),
            [vec![at("Speak", 9), at("Loud", 1), at("Speak", 10)]]
        );
        // 実装の中の関数は、実装の型パラメータの制約を先にする
        let mut both = spans_of("both", |kind| matches!(kind, BindingKind::ImplFn { .. }));
        both.sort_by_key(Vec::len);
        assert_eq!(
            both,
            [vec![at("Speak", 5)], vec![at("Speak", 6), at("Speak", 8)],]
        );
        // 操作は宣言の制約を控え、型クラスのメソッドは控えない
        assert_eq!(
            spans_of("say", |kind| matches!(kind, BindingKind::Op { .. })),
            [vec![at("Speak", 3)]]
        );
        assert_eq!(
            spans_of("both", |kind| matches!(kind, BindingKind::Method { .. })),
            [vec!["(none)".to_owned()]]
        );
        // 制約の無い関数と実装の中の関数は控えない
        assert_eq!(
            spans_of("main", |kind| *kind == BindingKind::Fn),
            [vec!["(none)".to_owned()]]
        );
        let mut speak = spans_of("speak", |kind| matches!(kind, BindingKind::ImplFn { .. }));
        speak.sort();
        assert_eq!(speak, [vec!["(none)".to_owned()], vec![at("Speak", 6)]]);
        // `handle` の節は、操作の宣言の制約の位置を控える
        let clauses: Vec<Vec<String>> = program
            .types
            .ide_clause_constraint_spans
            .iter()
            .map(|(_, spans)| spans.iter().map(|span| text(*span)).collect())
            .collect();
        assert_eq!(clauses, [vec![at("Speak", 3)]]);
    }

    #[test]
    fn effect_origins_are_kept_only_with_the_switch() {
        use crate::typeck::EffectOriginKind::{Call, Die, Instantiation};
        let source = "import Benitoite.Unofficial.IO.Process

effect Log
  function log(message: String) -> Unit
end effect

function say() -> Unit uses Log
  log(\"a\")
end function

function quiet() -> Unit
  handle say() with
    case log(message) -> resume(())
  end handle
end function

function twice[effect E](f: function() -> Unit uses E) -> Unit uses E
  f()
  f()
end function

function both(r: Result[Integer, String]) -> Integer uses Log, Process.Exit
  twice(f: say)
  bind g <- lambda() return say() end lambda
  return try r or die(\"bad\")
end function

function pure() -> Lazy[Integer]
  return lazy 1 + 1 end lazy
end function
";
        let plain = check(source, false);
        assert!(
            plain
                .program
                .as_ref()
                .unwrap()
                .types
                .ide_effect_origins
                .is_empty()
        );
        let result = same_with_and_without_switch(source);
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        // 操作の呼び出し、捕まえた呼び出し、関数の値の引数、`try ... or die`
        assert_eq!(origins_of(&result, "say"), [(Call, false, false)]);
        assert_eq!(origins_of(&result, "quiet"), [(Call, false, true)]);
        let mut both = origins_of(&result, "both");
        both.sort();
        assert_eq!(both, [(Instantiation, true, false), (Die, false, false)]);
        // 呼ばれないラムダの潜在のエフェクトと `lazy` の本体は、本体の出どころにしない
        assert!(origins_of(&result, "pure").is_empty());
        let types = &result.program.as_ref().unwrap().types;
        assert_eq!(types.ide_lambda_effect_origins.iter().count(), 1);
    }

    // 名前 `name` のトップレベルの関数か実装の中の関数の束縛。
    fn function_binding(result: &CheckResult, name: &str) -> crate::base::BindingId {
        let program = result.program.as_ref().unwrap();
        program
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| {
                binding.name == name
                    && matches!(
                        binding.kind,
                        crate::resolve::BindingKind::Fn
                            | crate::resolve::BindingKind::ImplFn { .. }
                    )
            })
            .map(|(id, _)| id)
            .unwrap()
    }

    // 名前が同じエフェクトか（範囲は比べない）。
    fn same_effect(left: &crate::types::EffectName, right: &crate::types::EffectName) -> bool {
        use crate::types::EffectName::{Builtin, User};
        match (left, right) {
            (Builtin(left, _), Builtin(right, _)) => left == right,
            (User(left, _), User(right, _)) => left == right,
            (Builtin(..), User(..)) | (User(..), Builtin(..)) => false,
        }
    }

    // 本体のエフェクトの行の解いた状態が控えた由来（要素ごとの位置）が、出どころの表の、同じ要素の節の
    // 一つの位置と一致する。直接の呼び出し・操作・具体化・`with`・`or die`・型クラスのメソッドで確かめる。
    // 関数の値の呼び出しの先のラムダ（`bind g <- lambda() ... end lambda` の後の `g()`）は、解いた状態は
    // ラムダの本体の呼び出しを由来にするが、表は一番外の呼び出し `g()` の節にまとめるので、例外である。
    #[test]
    fn solved_effect_origins_are_nodes_of_the_origin_table() {
        let source = "import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process

effect Log
  function log(message: String) -> Unit
end effect

trait Speak[T]
  function speak(value: T) -> Unit uses Console.Write
end trait

implement Speak[Integer]
  function speak(value: Integer) -> Unit uses Console.Write
    Console.writeLine(\"${value}\")
  end function
end implement

function say() -> Unit uses Log
  log(\"a\")
end function

function twice[effect E](f: function() -> Unit uses E) -> Unit uses E
  f()
  f()
end function

function direct() -> Unit uses Log
  say()
end function

function operation() -> Unit uses Console.Write
  Console.writeLine(\"x\")
end function

function instantiated() -> Unit uses Log
  twice(f: say)
end function

function first(path: String) -> Result[String, String] uses File.Read, State
  with input = try File.openReader(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) do
    bind line <- try File.readLine(input) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda)
    return Result.Ok(Option.unwrapOr(o: line, fallback: \"\"))
  end with
end function

function value(r: Result[Integer, String]) -> Integer uses Process.Exit
  return try r or die(\"bad\")
end function

function method[T: Speak](x: T) -> Unit uses Console.Write
  Speak.speak(value: x)
end function

function local() -> Unit uses Console.Write
  bind g <- lambda() return Console.writeLine(\"in lambda\") end lambda
  g()
end function
";
        let result = check(source, true);
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        let types = &result.program.as_ref().unwrap().types;
        let table = |name: &str| {
            let binding = function_binding(&result, name);
            let origins = types
                .ide_effect_origins
                .get(&binding)
                .unwrap()
                .clone()
                .unwrap();
            let state = types
                .ide_effect_state_origins
                .get(&binding)
                .unwrap()
                .clone();
            (origins, state)
        };
        let kinds = |origins: &[crate::typeck::EffectOrigin]| {
            let mut kinds: Vec<_> = origins.iter().map(|origin| origin.kind).collect();
            kinds.sort();
            kinds.dedup();
            kinds
        };
        use crate::typeck::EffectOriginKind::{Call, Die, Instantiation, With};
        for (name, expected) in [
            ("direct", vec![Call]),
            ("operation", vec![Call]),
            ("instantiated", vec![Instantiation]),
            ("first", vec![Call, With]),
            ("value", vec![Die]),
            ("method", vec![Call]),
        ] {
            let (origins, state) = table(name);
            assert_eq!(kinds(&origins), expected, "{name}: {origins:?}");
            assert!(!state.is_empty(), "{name}");
            for (effect, span) in &state {
                assert!(
                    origins.iter().any(|origin| origin.span == *span
                        && origin
                            .effect
                            .names
                            .iter()
                            .any(|other| same_effect(effect, other))),
                    "{name}: the solved origin {effect:?} at {span:?} is not a node of {origins:?}"
                );
            }
        }
        // 例外: 表は `g()` の節にまとめ、解いた状態はラムダの本体の呼び出しを由来にする
        let (origins, state) = table("local");
        assert_eq!(kinds(&origins), [Call]);
        assert_eq!(origins.len(), 1);
        assert_eq!(state.len(), 1);
        assert!(state.iter().all(|(_, span)| origins[0].span != *span));
    }

    #[test]
    fn checked_programs_keep_their_tables_in_the_program() {
        let result = same_with_and_without_switch(
            "import Benitoite.Unofficial.SourceLocation

function count() -> Integer
  bind location <- SourceLocation.here()
  return List.length(xs: [1, 2])
end function
",
        );
        assert!(result.program.is_some());
        assert_eq!(stage(&result), Stage::Checked);
        assert!(result.ide.as_ref().unwrap().partial.is_none());
    }

    #[test]
    fn the_index_marks_the_bindings_that_expansion_added() {
        // 値でない引数 `[1, 2]` は隠れた局所の束縛 `$n` へ出る
        let source = "function count() -> Integer
  bind xs <- [3]
  return List.length(xs: List.reverse(xs: [1, 2]))
end function
";
        let result = same_with_and_without_switch(source);
        assert!(check(source, false).ide.is_none());
        let index = result.ide.as_ref().unwrap().index.as_ref().unwrap();
        let program = result.program.as_ref().unwrap();
        let mut hidden = 0;
        for (id, binding) in program.resolved.bindings.iter() {
            let expanded = binding
                .name
                .starts_with(crate::pipeline::hoist::HIDDEN_PREFIX);
            assert_eq!(index.is_expanded_binding(id), expanded, "{}", binding.name);
            hidden += usize::from(expanded);
        }
        assert!(hidden > 0);
        assert!(
            program
                .resolved
                .bindings
                .iter()
                .any(|(id, binding)| binding.name == "xs" && !index.is_expanded_binding(id))
        );
        // 名前解決で止まっても、解決できた名前を引けるよう索引を作る。構文の誤りで止まると索引は無い
        let stopped = check(
            "function count() -> Integer\n  return missing\nend function\n",
            true,
        );
        assert!(stopped.ide.as_ref().unwrap().index.is_some());
        let parse = check("function count( -> Integer\n", true);
        assert!(parse.ide.as_ref().unwrap().index.is_none());
    }

    #[test]
    fn hoisted_arguments_stay_in_the_index_at_their_positions() {
        // 結果型が引数を読む `keep` の値でない引数（呼び出し `three()` と二項の式 `1 + 2`）は、隠れた局所の
        // 束縛へ出る。展開の前の索引は、その位置に隠れた束縛の名前でなく元の式を持ち、元の式の型は型検査の
        // 表にある（`hover` が元の式の型を示すため）
        let source = "function keep(x: Integer) -> refinement(r: Integer) where r = x
  return x
end function

function three() -> Integer
  return 3
end function

function main() -> Unit
  bind y <- keep(x: three())
  bind z <- keep(x: 1 + 2)
end function
";
        let result = same_with_and_without_switch(source);
        let index = result.ide.as_ref().unwrap().index.as_ref().unwrap();
        let program = result.program.as_ref().unwrap();
        let hidden = program
            .resolved
            .bindings
            .iter()
            .filter(|(_, binding)| {
                binding
                    .name
                    .starts_with(crate::pipeline::hoist::HIDDEN_PREFIX)
            })
            .count();
        assert_eq!(hidden, 2);
        let file = result.entry.unwrap();
        let names = crate::types::TyNames {
            bindings: &program.resolved.bindings,
            adts: &program.types.adts,
            effects: &program.types.effects,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        };
        // 呼び出しの括弧と二項の式の演算子の位置で引く
        let cases = [
            ("three()", 5, "call", "Integer"),
            ("1 + 2", 2, "binary", "Integer"),
        ];
        for (text, offset, syntax, ty) in cases {
            let at = u32::try_from(source.rfind(text).unwrap() + offset).unwrap();
            let site = index.expr_at(file, crate::base::BytePos(at)).unwrap();
            assert_eq!(site.syntax, syntax, "{text}");
            let found = program.types.expr_types.get(site.node).unwrap();
            assert_eq!(found.base().show(&names), ty, "{text}");
        }
    }

    #[test]
    fn syntax_errors_keep_the_recovered_ast() {
        let result = same_with_and_without_switch(
            "function count( -> Integer
  return 1
end function
",
        );
        assert!(result.error_count() > 0);
        assert_eq!(stage(&result), Stage::Parse);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        assert!(!partial.asts.is_empty());
        assert!(partial.resolved.is_none());
        assert!(partial.types.is_none());
    }

    #[test]
    fn name_errors_keep_the_resolver_output() {
        let result = same_with_and_without_switch(
            "function count() -> Integer
  return missing(x: 1)
end function
",
        );
        assert!(result.error_count() > 0);
        assert_eq!(stage(&result), Stage::Resolve);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        assert!(partial.resolved.is_some());
        assert!(partial.types.is_none());
    }

    #[test]
    fn type_errors_keep_the_typechecker_output() {
        let result = same_with_and_without_switch(
            "function helper(count: Integer) -> Integer
  return count + 1
end function

function use() -> Integer
  return helper(count: \"one\")
end function
",
        );
        assert!(result.error_count() > 0);
        assert_eq!(stage(&result), Stage::Typecheck);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        assert!(partial.resolved.is_some());
        assert!(
            partial
                .types
                .as_ref()
                .is_some_and(|t| t.decl_types.iter().next().is_some())
        );
    }

    #[test]
    fn denied_warnings_move_the_tables_out_of_the_program() {
        // 警告を誤りにすると `program` は `None` になる。表は止まった段の表として残し、段も合わせる
        // 警告だけを出すプログラム（W0501）。警告を誤りにしなければ誤りは無い
        let source = "function idle() -> Unit uses IO.All
  return ()
end function
";
        let (entry, fs) = memory_entry(&[("main.bnt", source.as_bytes())]);
        let request = |deny_warnings| CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings,
            })
        };
        let allowed = check_reachable_with_details(&entry, &fs, request(false)).0;
        assert_eq!(allowed.error_count(), 0, "{:?}", allowed.diagnostics);
        assert!(
            allowed
                .diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::W0501)),
            "{:?}",
            allowed.diagnostics
        );
        assert!(allowed.program.is_some());
        let result = check_reachable_with_details(&entry, &fs, request(true)).0;
        assert!(result.error_count() > 0, "{:?}", result.diagnostics);
        assert!(result.program.is_none());
        assert_eq!(stage(&result), Stage::Typecheck);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        assert!(partial.resolved.is_some());
        assert!(partial.types.is_some());
        assert!(result.ide.as_ref().unwrap().index.is_some());
    }

    #[test]
    fn refinement_errors_keep_the_obligations() {
        let result = same_with_and_without_switch(
            "function withTax(price: refinement(v: Integer) where 0 <= v) -> Integer
  return price
end function

function discount(price: Integer, cut: Integer) -> Integer
  return withTax(price: price - cut)
end function
",
        );
        assert!(result.error_count() > 0);
        assert_eq!(stage(&result), Stage::Typecheck);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        let types = partial.types.as_ref().unwrap();
        assert!(!types.refine_obligations.is_empty());
    }

    // 義務の表示の表の判定が、既定の検査の診断と一致すること。反例か候補不足の判定の義務の位置には
    // E0474、手数の打ち切りの位置には E0475 があり、証明できた義務の位置にはどちらも無い。逆に、判定した
    // 義務の E0474 と E0475 は、どれも表の証明できなかった義務の位置にある。E0474 の求める条件と既知の
    // 事実の注記は、表の求める条件と事実と同じ文である。隠れた束縛（`$1`）を読む事実は描かずに数える
    #[test]
    fn obligation_verdicts_match_the_diagnostics() {
        use crate::typeck::IdeVerdict;
        let source = "function withTax(price: refinement(v: Integer) where 0 <= v, rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return price + price * rate div 100
end function

function discount(price: Integer, cut: Integer) -> Integer
  return withTax(price: price - cut, rate: 10)
end function

function keep(x: Integer) -> refinement(r: Integer) where r = x
  return x
end function

function three() -> Integer
  return 3
end function

function hidden() -> Integer
  bind y: refinement(v: Integer) where 0 <= v <- keep(x: three())
  return y
end function

function divided(x: Integer, y: refinement(v: Integer) where 0 < v) -> refinement(r: Integer) where 0 <= r
  return x mod y
end function

@proofSteps(1)
function tight(a: refinement(v: Integer) where 0 <= v, b: refinement(v: Integer) where 0 <= v) -> refinement(r: Integer) where 0 <= r
  return a * b + a + b
end function

function positive(x: refinement(v: Integer) where 0 <= v) -> refinement(r: Integer) where 0 <= r and r <= x
  return x
end function

function apply(f: function(x: refinement(v: Integer) where 1 <= v) -> refinement(r: Integer) where 0 <= r, x: refinement(v: Integer) where 1 <= v) -> Integer
  return f(x: x)
end function

function useApply(seed: refinement(v: Integer) where 2 <= v) -> Integer
  return apply(f: positive, x: seed)
end function
";
        // 既定の検査は表を作らない（誤りがあるので表を残す欄も無い）
        assert!(check(source, false).ide.is_none());
        let result = same_with_and_without_switch(source);
        let partial = result.ide.as_ref().unwrap().partial.as_ref().unwrap();
        let types = partial.types.as_ref().unwrap();
        let shown = &types.ide_obligations;
        let at = |code: crate::diag::DiagCode, span: crate::base::Span| {
            result.diagnostics.iter().find(|diagnostic| {
                diagnostic.code == Some(code)
                    && diagnostic
                        .primary
                        .as_ref()
                        .is_some_and(|label| label.span == span)
            })
        };
        let mut verdicts: Vec<IdeVerdict> = shown.iter().filter_map(|item| item.verdict).collect();
        verdicts.sort_by_key(|verdict| verdict.as_str());
        verdicts.dedup();
        assert_eq!(
            verdicts,
            [
                IdeVerdict::Proved,
                IdeVerdict::Refuted,
                IdeVerdict::StepsExceeded,
                IdeVerdict::Unproved,
            ]
        );
        for item in shown {
            let refuted = at(crate::diag::DiagCode::E0474, item.span);
            let cut = at(crate::diag::DiagCode::E0475, item.span);
            match item.verdict {
                Some(IdeVerdict::Refuted | IdeVerdict::Unproved) => {
                    let diagnostic = refuted.unwrap();
                    let requires = item.requires.as_ref().unwrap();
                    assert!(
                        diagnostic
                            .notes
                            .iter()
                            .any(|note| note.contains(&format!("`{requires}`"))),
                        "{:?} {item:?}",
                        diagnostic.notes
                    );
                    let known = item.known.as_ref().unwrap();
                    let mut parts: Vec<String> =
                        known.shown.iter().map(|fact| format!("`{fact}`")).collect();
                    if known.hidden != 0 {
                        parts.push(format!(
                            "{} that refer to call arguments or unnamed values",
                            known.hidden
                        ));
                    }
                    let facts = format!("known facts: {}", parts.join(", "));
                    assert!(
                        diagnostic.notes.iter().any(|note| note.contains(&facts)),
                        "{:?} {facts}",
                        diagnostic.notes
                    );
                    assert!(
                        item.counterexample.is_some() || item.verdict == Some(IdeVerdict::Unproved)
                    );
                }
                Some(IdeVerdict::StepsExceeded) => assert!(cut.is_some(), "{item:?}"),
                Some(IdeVerdict::Proved) => {
                    assert!(refuted.is_none() && cut.is_none(), "{item:?}");
                    assert!(item.counterexample.is_none());
                }
                None => {}
            }
        }
        for diagnostic in &result.diagnostics {
            if !matches!(
                diagnostic.code,
                Some(crate::diag::DiagCode::E0474 | crate::diag::DiagCode::E0475)
            ) {
                continue;
            }
            let span = diagnostic.primary.as_ref().unwrap().span;
            assert!(
                shown
                    .iter()
                    .any(|item| item.span == span
                        && !matches!(item.verdict, Some(IdeVerdict::Proved))),
                "{diagnostic:?}"
            );
        }
        // 値の項の経路で証明できた義務（`rate: 10`）は、自己と値が等しい事実を先頭に示す
        let text_of = |needle: &str| {
            let start = u32::try_from(source.find(needle).unwrap()).unwrap();
            shown
                .iter()
                .find(|item| item.span.start.0 == start)
                .unwrap_or_else(|| panic!("{needle} {shown:?}"))
        };
        let rate = text_of("10)");
        assert_eq!(rate.verdict, Some(IdeVerdict::Proved));
        assert_eq!(rate.requires.as_deref(), Some("0 <= r and r <= 100"));
        assert_eq!(
            rate.known
                .as_ref()
                .unwrap()
                .shown
                .first()
                .map(String::as_str),
            Some("r = 10")
        );
        // 値が局所の束縛の義務（`x: seed`）も、その名前で示す
        let seed = text_of("seed)");
        assert_eq!(seed.verdict, Some(IdeVerdict::Proved));
        assert_eq!(
            seed.known
                .as_ref()
                .unwrap()
                .shown
                .first()
                .map(String::as_str),
            Some("v = seed")
        );
        // 葉が二つの義務（関数の型の引数 `f: positive`）は、文脈の事実を一度だけ示す: 描けない事実の数は、
        // 同じ呼び出しの次の引数の義務（`x: seed`）の事実のうち自己の分を除いたものと同じで、葉の数だけ重ならない。
        // 葉の自己（`v`・`r`）の事実も混ぜない
        let function = text_of("positive, x");
        assert_eq!(function.verdict, Some(IdeVerdict::Proved));
        let function_known = function.known.as_ref().unwrap();
        let seed_known = seed.known.as_ref().unwrap();
        assert_eq!(function_known.hidden, seed_known.hidden);
        assert_eq!(function_known.shown, ["2 <= seed"]);
        assert!(
            function_known
                .shown
                .iter()
                .all(|fact| !fact.contains('v') && !fact.contains('r')),
            "{function_known:?}"
        );
        // 隠れた束縛 `$1` を読む事実は、名前の無い値として描かずに数える
        let hidden = shown
            .iter()
            .find(|item| item.kind == "bindAnnotation")
            .unwrap();
        assert_eq!(hidden.verdict, Some(IdeVerdict::Refuted));
        assert!(hidden.known.as_ref().unwrap().hidden > 0);
        assert!(
            hidden
                .known
                .as_ref()
                .unwrap()
                .shown
                .iter()
                .all(|fact| !fact.contains('$'))
        );
    }

    #[test]
    fn long_context_acceptance_shows_the_adopted_facts() {
        use crate::typeck::IdeVerdict;
        // 腕の事実と対象の型の事実が矛盾する腕の義務（`need(n: 0)`）は、絞った前提では矛盾を引けず、全節の前提の
        // 試しで受理する。引数が多く、文脈の節の数が記録する文脈の上限（16）を超えるので、記録する義務の文脈は
        // 絞った文脈になる。受理の行の事実は、判定を決めた全節の試しの文脈から引く: 対象の型の事実 `b = true` と、
        // 腕の事実（match の対象の値を読むので、名前の無い値の事実として数える）が出る。絞った文脈から引くと、
        // 自己の事実 `v = 0` だけになる
        let params: Vec<String> = (1..=17).map(|i| format!("a{i}: Integer")).collect();
        let source = format!(
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f({}, b: refinement(x: Boolean) where x = true) -> Unit
  match b with
    case true -> ()
    case false -> need(n: 0)
  end match
end function
",
            params.join(", ")
        );
        let result = same_with_and_without_switch(&source);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|diagnostic| !diagnostic.is_error()),
            "{:?}",
            result.diagnostics
        );
        // 誤りの無いプログラムは、表をプログラムの側に持つ
        let shown = &result.program.as_ref().unwrap().types.ide_obligations;
        let start = u32::try_from(source.find("0)").unwrap()).unwrap();
        let item = shown
            .iter()
            .find(|item| item.span.start.0 == start)
            .unwrap_or_else(|| panic!("{shown:?}"));
        assert_eq!(item.verdict, Some(IdeVerdict::Proved), "{item:?}");
        let known = item.known.as_ref().unwrap();
        assert_eq!(known.shown, ["v = 0", "b = true"], "{known:?}");
        assert!(known.hidden > 0, "{known:?}");
    }
}

mod snapshots {
    //! 入口ごとのプログラムの結果の合わせ方。

    use crate::ide::Stage;
    use crate::ide::snapshot::{Snapshot, answer_stage, program_for_file};
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    const PRICE: &str = "public function total(price: Integer) -> Integer
  return price
end function
";

    // 最初のファイルを入口に、プロジェクトの形で検査する。
    fn snapshot(entry: Option<&str>, files: &[(&str, &str)]) -> Snapshot {
        let bytes: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&bytes, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(entry.map(str::to_owned), result)
    }

    fn main_program(main: &str) -> Snapshot {
        snapshot(
            Some("main.bnt"),
            &[("main.bnt", main), ("Lib/Price.bnt", PRICE)],
        )
    }

    fn workspace_program(price: &str) -> Snapshot {
        snapshot(
            None,
            &[
                ("\0workspace", "import Lib.Price as M1\n"),
                ("Lib/Price.bnt", price),
            ],
        )
    }

    mod names {
        //! 名前の形の対象の解決（修飾名、最後の段だけのモジュールの名前、修飾しない名前、標準ライブラリ）。

        use super::snapshot;
        use crate::ide::snapshot::Snapshot;
        use crate::ide::symbols::{NameResolution, resolve_name};

        const SHAPES: &str = "public data Shape
  Circle(Float)
  Square(Float)
end data
";

        fn workspace() -> Vec<Snapshot> {
            let price = super::PRICE;
            let main = "import Lib.Price

function main() -> Unit
  bind x <- Price.total(price: 1)
  ()
end function
";
            vec![
                snapshot(
                    Some("main.bnt"),
                    &[("main.bnt", main), ("Lib/Price.bnt", price)],
                ),
                snapshot(
                    None,
                    &[
                        (
                            "\0workspace",
                            "import Lib.Price as M1\nimport Lib.Shapes as M2\nimport Other.Price as M3\n",
                        ),
                        ("Lib/Price.bnt", price),
                        ("Lib/Shapes.bnt", SHAPES),
                        ("Other/Price.bnt", price),
                    ],
                ),
            ]
        }

        fn resolve(snapshots: &[Snapshot], text: &str) -> NameResolution {
            let segments: Vec<String> = text.split('.').map(str::to_owned).collect();
            resolve_name(snapshots, &segments)
        }

        fn found(snapshots: &[Snapshot], text: &str) -> (usize, String, String) {
            match resolve(snapshots, text) {
                NameResolution::Found(candidate) => {
                    let snapshot = snapshots.get(candidate.snapshot).unwrap();
                    let binding = &snapshot
                        .result
                        .program
                        .as_ref()
                        .unwrap()
                        .resolved
                        .bindings
                        .get(candidate.binding)
                        .unwrap()
                        .name;
                    (candidate.snapshot, candidate.key, binding.clone())
                }
                other @ (NameResolution::NotFound | NameResolution::Ambiguous(_)) => {
                    panic!("{text}: {other:?}")
                }
            }
        }

        fn ambiguous(snapshots: &[Snapshot], text: &str) -> Vec<String> {
            match resolve(snapshots, text) {
                NameResolution::Ambiguous(candidates) => candidates
                    .into_iter()
                    .map(|candidate| candidate.key)
                    .collect(),
                other @ (NameResolution::NotFound | NameResolution::Found(_)) => {
                    panic!("{text}: {other:?}")
                }
            }
        }

        #[test]
        fn qualified_names_find_one_declaration_across_programs() {
            let snapshots = workspace();
            // 二つのプログラムが読む宣言は一つに数え、仮の入口のプログラムの束縛で答える
            assert_eq!(
                found(&snapshots, "Lib.Price.total"),
                (1, "Lib/Price.bnt".to_owned(), "total".to_owned())
            );
            assert_eq!(
                found(&snapshots, "Lib.Shapes.Shape.Circle"),
                (1, "Lib/Shapes.bnt".to_owned(), "Circle".to_owned())
            );
            assert_eq!(
                found(&snapshots, "Shapes.Shape.isCircle"),
                (1, "Lib/Shapes.bnt".to_owned(), "isCircle".to_owned())
            );
            assert_eq!(
                found(&snapshots, "main"),
                (0, "main.bnt".to_owned(), "main".to_owned())
            );
        }

        #[test]
        fn short_module_names_and_unqualified_names_may_be_ambiguous() {
            let snapshots = workspace();
            assert_eq!(
                ambiguous(&snapshots, "Price.total"),
                ["Lib/Price.bnt", "Other/Price.bnt"]
            );
            assert_eq!(
                ambiguous(&snapshots, "total"),
                ["Lib/Price.bnt", "Other/Price.bnt"]
            );
            // 完全な名前に当たれば、最後の段だけの字面は探さない
            assert_eq!(found(&snapshots, "Other.Price.total").1, "Other/Price.bnt");
        }

        #[test]
        fn members_locals_and_missing_names_are_not_found_unqualified() {
            let snapshots = workspace();
            for text in [
                "Circle",
                "isCircle",
                "price",
                "x",
                "map",
                "Lib.Price.missing",
                "Nope.total",
            ] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
        }

        #[test]
        fn standard_library_names_may_omit_the_root() {
            let snapshots = workspace();
            let (index, key, name) = found(&snapshots, "List.map");
            assert_eq!((index, name.as_str()), (1, "map"));
            assert!(
                key.starts_with(crate::ide::snapshot::STDLIB_KEY_PREFIX),
                "{key}"
            );
            assert_eq!(found(&snapshots, "Benitoite.List.map"), (index, key, name));
            assert!(matches!(
                resolve(&snapshots, "Option.Some"),
                NameResolution::Found(_)
            ));
        }

        fn candidate(snapshots: &[Snapshot], text: &str) -> crate::ide::symbols::Candidate {
            match resolve(snapshots, text) {
                NameResolution::Found(candidate) => candidate,
                other @ (NameResolution::NotFound | NameResolution::Ambiguous(_)) => {
                    panic!("{text}: {other:?}")
                }
            }
        }

        #[test]
        fn testers_have_no_location_and_derive_from_their_constructor() {
            use crate::ide::symbols::{DeclKey, declaration_key};
            let mut snapshots = workspace();
            // 判定の関数を二つのプログラムが読んでも、一つの宣言に数える
            snapshots.push(snapshot(
                Some("tests/shape_test.bnt"),
                &[
                    (
                        "tests/shape_test.bnt",
                        "import Lib.Shapes\n\nfunction round() -> Boolean\n  return Shapes.Shape.isCircle(Shapes.Shape.Circle(1.0))\nend function\n",
                    ),
                    ("Lib/Shapes.bnt", SHAPES),
                ],
            ));
            assert_eq!(
                snapshots.last().unwrap().stage(),
                crate::ide::Stage::Checked
            );
            let circle = candidate(&snapshots, "Lib.Shapes.Shape.Circle");
            let tester = candidate(&snapshots, "Shapes.Shape.isCircle");
            assert!(circle.span.is_some());
            assert_eq!(circle.derived_from, None);
            assert_eq!(tester.span, None);
            assert_eq!(tester.derived_from, circle.span);
            let circle_key = declaration_key(&snapshots, &circle).unwrap();
            let tester_key = declaration_key(&snapshots, &tester).unwrap();
            assert_ne!(circle_key, tester_key);
            // 判定の関数は、元の構成子の宣言の場所で数える
            assert_eq!(
                tester_key,
                DeclKey::Derived {
                    key: "Lib/Shapes.bnt".to_owned(),
                    start: circle.span.unwrap().start.0,
                }
            );
            assert!(matches!(circle_key, DeclKey::Node { ref key, .. } if key == "Lib/Shapes.bnt"));
        }

        #[test]
        fn table_declarations_without_a_name_position_are_found() {
            // 組み込みの型・エフェクト・`Failure.raise` は束縛の表に名前の位置を持たない。
            // 非公式のモジュール `Failure` は、読み込んだプログラムがあるときだけ引ける
            let mut snapshots = workspace();
            snapshots.push(snapshot(
                Some("tests/fail_test.bnt"),
                &[(
                    "tests/fail_test.bnt",
                    "import Benitoite.Unofficial.Failure\n\nfunction one() -> Integer\n  return 1\nend function\n",
                )],
            ));
            for (text, name) in [
                ("Failure.Fail", "Fail"),
                ("Benitoite.Unit", "Unit"),
                ("Benitoite.State", "State"),
                ("Integer.Integer", "Integer"),
                ("Benitoite.Integer.Integer", "Integer"),
                ("Failure.raise", "raise"),
                ("Benitoite.Unofficial.Failure.raise", "raise"),
                ("IO.All", "All"),
            ] {
                let (_, key, found) = found(&snapshots, text);
                assert_eq!(found, name, "{text}");
                assert!(
                    key.starts_with(crate::ide::snapshot::STDLIB_KEY_PREFIX),
                    "{text}: {key}"
                );
            }
        }

        #[test]
        fn root_names_have_the_key_of_the_standard_library_root() {
            // `Unit` と `State` は標準ライブラリの根の直下の名前で、`Benitoite.Integer` のファイルの宣言でない
            use crate::ide::symbols::{DeclKey, declaration_key};
            let snapshots = workspace();
            for (text, name, kind) in [
                ("Benitoite.Unit", "Unit", "builtinType"),
                ("Benitoite.State", "State", "builtinEffect"),
            ] {
                let found = candidate(&snapshots, text);
                assert_eq!(found.key, "stdlib:Benitoite", "{text}");
                assert_eq!(found.span, None, "{text}");
                // 答えに使うプログラムは、全てのプログラムのうち同じ段なら仮の入口
                assert_eq!(found.snapshot, 1, "{text}");
                assert_eq!(
                    declaration_key(&snapshots, &found),
                    Some(DeclKey::Table {
                        module: "Benitoite".to_owned(),
                        name: name.to_owned(),
                        kind,
                    }),
                    "{text}"
                );
            }
        }

        #[test]
        fn the_namespace_root_has_the_key_of_the_standard_library_root() {
            use crate::ide::symbols::{DeclKey, binding_candidate, declaration_key};
            let snapshots = workspace();
            let resolved = &snapshots[1].result.program.as_ref().unwrap().resolved;
            let (root, _) = resolved
                .bindings
                .iter()
                .find(|(_, binding)| binding.kind == crate::resolve::BindingKind::NamespaceRoot)
                .unwrap();
            let found = binding_candidate(&snapshots, 1, root).unwrap();
            assert_eq!(found.key, "stdlib:Benitoite");
            assert_eq!(
                declaration_key(&snapshots, &found),
                Some(DeclKey::Table {
                    module: "Benitoite".to_owned(),
                    name: "Benitoite".to_owned(),
                    kind: "namespaceRoot",
                })
            );
            // 位置の形から作る記号と名前の形から引く記号は、同じ宣言の鍵になる
            let unit = candidate(&snapshots, "Benitoite.Unit");
            let from_binding = binding_candidate(&snapshots, unit.snapshot, unit.binding).unwrap();
            assert_eq!(from_binding, unit);
        }

        #[test]
        fn table_declarations_have_one_key_in_every_program() {
            // 二つのプログラムが読む表の宣言は、名前の引き方によらず一つの宣言に数える
            use crate::ide::symbols::{DeclKey, declaration_key};
            let program = |entry: &str| {
                snapshot(
                    Some(entry),
                    &[(
                        entry,
                        "import Benitoite.Unofficial.Failure\n\nfunction one() -> Integer\n  return 1\nend function\n",
                    )],
                )
            };
            let snapshots = vec![
                program("tests/fail_test.bnt"),
                program("tests/other_test.bnt"),
            ];
            for (text, module, name, kind) in [
                (
                    "Failure.raise",
                    "Benitoite.Failure",
                    "Fail.raise",
                    "operation",
                ),
                (
                    "Benitoite.Unofficial.Failure.raise",
                    "Benitoite.Failure",
                    "Fail.raise",
                    "operation",
                ),
                ("Failure.Fail", "Benitoite.Failure", "Fail", "effect"),
                ("IO.All", "Benitoite.IO", "All", "builtinEffect"),
                (
                    "Benitoite.Integer.Integer",
                    "Benitoite.Integer",
                    "Integer",
                    "builtinType",
                ),
            ] {
                let found = candidate(&snapshots, text);
                assert_eq!(
                    declaration_key(&snapshots, &found),
                    Some(DeclKey::Table {
                        module: module.to_owned(),
                        name: name.to_owned(),
                        kind,
                    }),
                    "{text}"
                );
            }
        }

        #[test]
        fn testers_of_two_entry_files_are_two_declarations() {
            // 入口のファイルはモジュールの名前を持たないので、二つの入口のファイルの同じ名前の
            // 判定の関数を、構成子の宣言で分ける
            let shapes = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\n\nfunction one() -> Boolean\n  return Shape.isCircle(Shape.Circle(1.0))\nend function\n";
            let snapshots = vec![
                snapshot(Some("main.bnt"), &[("main.bnt", shapes)]),
                snapshot(
                    Some("tests/shape_test.bnt"),
                    &[("tests/shape_test.bnt", shapes)],
                ),
            ];
            for snapshot in &snapshots {
                assert_eq!(
                    snapshot.stage(),
                    crate::ide::Stage::Checked,
                    "{:?}",
                    snapshot.result.diagnostics
                );
            }
            for text in ["Shape.Circle", "Shape.isCircle"] {
                assert_eq!(
                    ambiguous(&snapshots, text),
                    ["main.bnt", "tests/shape_test.bnt"],
                    "{text}"
                );
            }
        }

        #[test]
        fn unofficial_modules_are_found_by_their_import_names() {
            let mut snapshots = workspace();
            // 非公式のモジュールは、読み込むプログラムがあるときだけ引ける（`IO.Console` は prelude の
            // モジュールが内部で読むので、`Failure` で確かめる）
            for text in [
                "Benitoite.Unofficial.Failure.raise",
                "Benitoite.Failure.raise",
            ] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
            snapshots.push(snapshot(
                Some("tools/hello.bnt"),
                &[(
                    "tools/hello.bnt",
                    "import Benitoite.Unofficial.Failure\nimport Benitoite.Unofficial.IO.Console\n\nfunction hello() -> Unit uses Console.Write\n  Console.writeLine(text: \"hello\")\nend function\n",
                )],
            ));
            assert_eq!(
                snapshots.last().unwrap().stage(),
                crate::ide::Stage::Checked,
                "{:?}",
                snapshots.last().unwrap().result.diagnostics
            );
            let console = found(&snapshots, "Benitoite.Unofficial.IO.Console.writeLine");
            assert_eq!(console.2, "writeLine");
            assert_eq!(console.1, "stdlib:Benitoite.IO.Console");
            // 最後の段だけのモジュールの名前（ワークスペースのモジュールと同じ決まり）
            assert_eq!(found(&snapshots, "Console.writeLine"), console);
            let raise = found(&snapshots, "Benitoite.Unofficial.Failure.raise");
            assert_eq!(found(&snapshots, "Failure.raise"), raise);
            // prelude でない非公式のモジュールは、`Unofficial` を付けない名前で引かない（言語は
            // `import Benitoite.Failure` を断る）。`Benitoite.` を省いた字面に `Unofficial` を付けた形も、
            // `import` に書けないので受けない
            for text in [
                "Benitoite.Failure.raise",
                "Benitoite.IO.Console.writeLine",
                "IO.Console.writeLine",
                "Unofficial.IO.Console.writeLine",
                "Unofficial.Failure.raise",
            ] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
            // prelude の非公式のモジュールは、`Unofficial` を付けた名前でも付けない名前でも引ける
            let info = found(&snapshots, "Benitoite.Log.info");
            assert_eq!(info.2, "info");
            assert_eq!(info.1, "stdlib:Benitoite.Log");
            for text in ["Benitoite.Unofficial.Log.info", "Log.info"] {
                assert_eq!(found(&snapshots, text), info, "{text}");
            }
            // 公式のモジュールに `Unofficial` を付けた名前は引かない
            for text in [
                "Benitoite.Unofficial.List.map",
                "Benitoite.Unofficial.String",
                "Benitoite.Unofficial.Option.Some",
                "Benitoite.Unofficial.Unit",
            ] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
        }

        #[test]
        fn standard_types_are_found_by_the_name_of_their_module() {
            // 言語が型の位置で `Benitoite.String` を型 `String` と読むのと同じ形
            let snapshots = workspace();
            for (text, full) in [
                ("Benitoite.String", "Benitoite.String.String"),
                ("Benitoite.Integer", "Benitoite.Integer.Integer"),
                ("Benitoite.Option", "Benitoite.Option.Option"),
            ] {
                let expected = found(&snapshots, full);
                assert_eq!(found(&snapshots, text), expected, "{text}");
                assert_eq!(found(&snapshots, &full["Benitoite.".len()..]), expected);
            }
            // 同名の型を持たないモジュールの名前は宣言でない。修飾しない型の名前は引かない
            for text in ["Benitoite.IO", "Benitoite.Assert", "String", "Option"] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
        }

        fn kind(snapshots: &[Snapshot], text: &str) -> crate::resolve::BindingKind {
            let found = candidate(snapshots, text);
            snapshots
                .get(found.snapshot)
                .unwrap()
                .result
                .program
                .as_ref()
                .unwrap()
                .resolved
                .bindings
                .get(found.binding)
                .unwrap()
                .kind
        }

        #[test]
        fn types_named_after_their_module_with_a_same_named_constructor() {
            // `data Pair` は `Pair(A, B)` の構成子を持つ。完全な名前 `Benitoite.Pair.Pair` は構成子を指し、
            // モジュールの名前 `Benitoite.Pair` は型を指す
            use crate::ide::symbols::declaration_key;
            use crate::resolve::BindingKind;
            let snapshots = workspace();
            for module in ["Pair", "Triple"] {
                let ty = format!("Benitoite.{module}");
                assert_eq!(kind(&snapshots, &ty), BindingKind::Data, "{ty}");
                let data = candidate(&snapshots, &ty);
                assert!(data.key.ends_with(&format!("Benitoite.{module}")), "{ty}");
                for text in [
                    format!("Benitoite.{module}.{module}"),
                    format!("{module}.{module}"),
                ] {
                    assert!(
                        matches!(kind(&snapshots, &text), BindingKind::Ctor { .. }),
                        "{text}"
                    );
                    let constructor = candidate(&snapshots, &text);
                    assert_ne!(
                        declaration_key(&snapshots, &constructor),
                        declaration_key(&snapshots, &data),
                        "{text}"
                    );
                }
                // 修飾しない型の名前は引かない（ワークスペースの宣言だけを探す）
                assert_eq!(resolve(&snapshots, module), NameResolution::NotFound);
            }
        }

        #[test]
        fn every_standard_type_named_after_its_module_is_found_by_the_module_name() {
            // 全ての標準ライブラリのモジュールを読むプログラムで、モジュールの最後の段と同じ名前の型・
            // 型クラス・エフェクトが、モジュールの名前（非公式のモジュールは `import` に書く名前）で引ける
            use crate::modules::ModuleKind;
            let imports: String = crate::prelude::STDLIB
                .iter()
                .filter(|source| !source.prelude)
                .map(|source| {
                    let unofficial = if source.unofficial { "Unofficial." } else { "" };
                    format!("import Benitoite.{unofficial}{}\n", source.path.join("."))
                })
                .collect();
            let main = format!("{imports}\nfunction one() -> Integer\n  return 1\nend function\n");
            let snapshots = vec![snapshot(Some("main.bnt"), &[("main.bnt", main.as_str())])];
            let first = snapshots.first().unwrap();
            assert_eq!(
                first.stage(),
                crate::ide::Stage::Checked,
                "{:?}",
                first.result.diagnostics
            );
            let program = first.result.program.as_ref().unwrap();
            let mut checked = Vec::new();
            for info in program.modules.iter() {
                if !matches!(info.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
                    continue;
                }
                let Some(last) = info.name.0.last() else {
                    continue;
                };
                let Some(id) = program
                    .resolved
                    .exports
                    .get(&info.id)
                    .and_then(|exports| exports.get(last))
                else {
                    continue;
                };
                let binding = program.resolved.bindings.get(*id).unwrap();
                if !matches!(
                    binding.kind,
                    crate::resolve::BindingKind::Data
                        | crate::resolve::BindingKind::BuiltinType(_)
                        | crate::resolve::BindingKind::Alias
                        | crate::resolve::BindingKind::Record
                        | crate::resolve::BindingKind::Trait
                        | crate::resolve::BindingKind::Effect
                        | crate::resolve::BindingKind::BuiltinEffect(_)
                ) {
                    continue;
                }
                let path = info.name.0.get(1..).unwrap().join(".");
                let unofficial = crate::prelude::STDLIB
                    .iter()
                    .any(|source| source.unofficial && source.path.join(".") == path);
                let text = if unofficial {
                    format!("Benitoite.Unofficial.{path}")
                } else {
                    format!("Benitoite.{path}")
                };
                let found = candidate(&snapshots, &text);
                assert_eq!(found.binding, *id, "{text}");
                checked.push(text);
            }
            // `Pair`・`Triple`（構成子が完全な名前を占める型）と、ほかの型を一つ以上確かめた
            for text in [
                "Benitoite.Pair",
                "Benitoite.Triple",
                "Benitoite.Option",
                "Benitoite.Unofficial.NonEmptyList",
                "Benitoite.Unofficial.Log",
            ] {
                assert!(
                    checked.iter().any(|name| name == text),
                    "{text}: {checked:?}"
                );
            }
        }

        #[test]
        fn unofficial_types_are_found_by_their_import_names() {
            // prelude でない非公式のモジュールの型（`NonEmptyList`）は `import` に書く名前でだけ引き、
            // prelude の非公式のモジュールの型（エフェクト `Log`）は両方の名前で引く
            let mut snapshots = workspace();
            assert_eq!(
                resolve(&snapshots, "Benitoite.Unofficial.NonEmptyList"),
                NameResolution::NotFound
            );
            snapshots.push(snapshot(
                Some("tools/nonempty.bnt"),
                &[(
                    "tools/nonempty.bnt",
                    "import Benitoite.Unofficial.NonEmptyList\n\nfunction one(values: NonEmptyList[Integer]) -> Integer\n  return NonEmptyList.head(values)\nend function\n",
                )],
            ));
            assert_eq!(
                snapshots.last().unwrap().stage(),
                crate::ide::Stage::Checked,
                "{:?}",
                snapshots.last().unwrap().result.diagnostics
            );
            let list = found(&snapshots, "Benitoite.Unofficial.NonEmptyList");
            assert_eq!(list.1, "stdlib:Benitoite.NonEmptyList");
            assert_eq!(list.2, "NonEmptyList");
            for text in [
                "Benitoite.Unofficial.NonEmptyList.NonEmptyList",
                "NonEmptyList.NonEmptyList",
            ] {
                assert_eq!(found(&snapshots, text), list, "{text}");
            }
            for text in [
                "Benitoite.NonEmptyList",
                "Benitoite.NonEmptyList.NonEmptyList",
                "NonEmptyList",
            ] {
                assert_eq!(
                    resolve(&snapshots, text),
                    NameResolution::NotFound,
                    "{text}"
                );
            }
            let log = found(&snapshots, "Benitoite.Log");
            assert_eq!(log.2, "Log");
            for text in [
                "Benitoite.Unofficial.Log",
                "Benitoite.Log.Log",
                "Benitoite.Unofficial.Log.Log",
            ] {
                assert_eq!(found(&snapshots, text), log, "{text}");
            }
        }
    }

    const MAIN: &str = "import Lib.Price

function main() -> Unit
  bind x <- Price.total(price: 1)
  ()
end function
";

    #[test]
    fn programs_record_the_workspace_files_they_read() {
        let main = main_program(MAIN);
        assert_eq!(main.stage(), Stage::Checked);
        assert!(main.reads("main.bnt"));
        assert!(main.reads("Lib/Price.bnt"));
        assert!(main.files.keys().any(|key| key.starts_with("stdlib:")));
        let workspace = workspace_program(PRICE);
        assert!(workspace.reads("Lib/Price.bnt"));
        // 仮の入口そのものはワークスペースのファイルの鍵を持たない
        assert!(!workspace.files.keys().any(|key| key.contains('\0')));
    }

    #[test]
    fn module_files_prefer_the_workspace_program_at_the_same_stage() {
        let snapshots = [main_program(MAIN), workspace_program(PRICE)];
        let chosen = program_for_file(&snapshots, "Lib/Price.bnt", true).unwrap();
        assert!(chosen.entry.is_none());
        let chosen = program_for_file(&snapshots, "main.bnt", false).unwrap();
        assert_eq!(chosen.entry.as_deref(), Some("main.bnt"));
        assert!(program_for_file(&snapshots, "Lib/Other.bnt", true).is_none());
    }

    #[test]
    fn the_program_that_went_further_answers_for_a_file() {
        // 入口のファイルの構文の誤りで止まったプログラムは、モジュールのファイルを読んでいても選ばれない。
        let broken_main = main_program("import Lib.Price\nfunction main( -> Unit\n");
        assert_eq!(broken_main.stage(), Stage::Parse);
        let snapshots = [broken_main, workspace_program(PRICE)];
        let chosen = program_for_file(&snapshots, "Lib/Price.bnt", true).unwrap();
        assert!(chosen.entry.is_none());
        // 仮の入口が型検査で止まり、入口のプログラムが全ての段を通れば、入口のプログラムを正とする
        // （仮の入口だけが読む別のモジュールの誤りで止まるとき）。
        let typed = snapshot(
            None,
            &[
                (
                    "\0workspace",
                    "import Lib.Price as M1\nimport Lib.Bad as M2\n",
                ),
                ("Lib/Price.bnt", PRICE),
                (
                    "Lib/Bad.bnt",
                    "function bad() -> Integer\n  return \"x\"\nend function\n",
                ),
            ],
        );
        assert_eq!(typed.stage(), Stage::Typecheck);
        let snapshots = [main_program(MAIN), typed];
        let chosen = program_for_file(&snapshots, "Lib/Price.bnt", true).unwrap();
        assert_eq!(chosen.entry.as_deref(), Some("main.bnt"));
    }

    #[test]
    fn the_answer_stage_is_the_earliest_one() {
        let snapshots = [main_program(MAIN), workspace_program("function x( ->\n")];
        assert_eq!(answer_stage(&snapshots), (Stage::Parse, false));
        assert_eq!(
            answer_stage(snapshots.get(..1).unwrap()),
            (Stage::Checked, true)
        );
        assert_eq!(answer_stage(&[]), (Stage::Checked, true));
    }
}

mod hashes {
    //! 依存のハッシュの照合に失敗して入口の `import` を読まなかったことを、読み込みの判定から写す。

    use crate::diag::DiagCode;
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, CheckResult, check_reachable_with_details,
        memory_entry_with_form,
    };

    fn check(main: &str) -> CheckResult {
        let files: [(&str, &[u8]); 3] = [
            ("main.bnt", main.as_bytes()),
            (
                "dep/package.bnt",
                b"language \"0.0.15\"\npackage Sample\nend package\n",
            ),
            ("Lib/Price.bnt", b"public const rate: Integer = 1\n"),
        ];
        let (spec, fs) = memory_entry_with_form(&files, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&spec, &fs, request).0
    }

    fn skipped(result: &CheckResult) -> bool {
        result.ide.as_ref().unwrap().imports_skipped_for_hashes
    }

    #[test]
    fn a_hash_mismatch_is_recorded_when_imports_are_not_read() {
        let main = format!(
            "dependency Dep\npath \"dep\"\nhash \"sha256:{}\"\nend dependency\nimport Lib.Price\n",
            "0".repeat(64),
        );
        let result = check(&main);
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.code == Some(DiagCode::E0919))
        );
        assert!(skipped(&result));
    }

    #[test]
    fn other_errors_do_not_set_the_hash_flag() {
        let result = check("import Lib.Price\nimport Lib.Missing\n");
        assert!(result.error_count() > 0);
        assert!(!skipped(&result));
        let result = check("import Lib.Price\n");
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        assert!(!skipped(&result));
    }
}

mod positions {
    //! 展開の前の名前の位置の索引と、位置の形の対象の引き当て。

    use crate::base::NodeId;
    use crate::ide::index::NamePart;
    use crate::ide::position::{PositionResolution, resolve_position};
    use crate::ide::snapshot::Snapshot;
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    const MAIN: &str = "import Benitoite.Unofficial.SourceLocation

function helper(count: Integer) -> Integer
  return count + 1
end function

function apply(f: function(x: Integer) -> Integer, value: Integer) -> Integer
  return f(x: value)
end function

function use() -> Integer
  bind location <- SourceLocation.here()
  return List.length(xs: List.reverse(xs: [helper(count: 1), 2]))
end function
";

    fn program(main: &str) -> Snapshot {
        let (spec, fs) =
            memory_entry_with_form(&[("main.bnt", main.as_bytes())], EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(Some("main.bnt".to_owned()), result)
    }

    // `needle` の `nth` 番目（0 から）の出現の始まりから `skip` 文字先の行と列。
    fn at(snapshot: &Snapshot, needle: &str, nth: usize, skip: u32) -> (u32, u32) {
        let source = snapshot.source("main.bnt").unwrap();
        let text = std::str::from_utf8(source.text()).unwrap();
        let start = text.match_indices(needle).nth(nth).unwrap().0;
        let place = source.line_col(crate::base::BytePos(start as u32));
        (place.line, place.column + skip)
    }

    fn name_at(snapshot: &Snapshot, (line, column): (u32, u32)) -> PositionResolution {
        resolve_position(snapshot, "main.bnt", line, Some(column))
    }

    fn binding_name(snapshot: &Snapshot, resolution: &PositionResolution) -> Option<String> {
        let PositionResolution::Name { binding, .. } = resolution else {
            panic!("{resolution:?}");
        };
        let program = snapshot.result.program.as_ref().unwrap();
        binding.map(|id| program.resolved.bindings.get(id).unwrap().name.clone())
    }

    fn part(resolution: &PositionResolution) -> NamePart {
        let PositionResolution::Name { site, .. } = resolution else {
            panic!("{resolution:?}");
        };
        site.part
    }

    #[test]
    fn names_are_found_in_half_open_ranges() {
        let snapshot = program(MAIN);
        assert_eq!(
            snapshot.stage(),
            crate::ide::Stage::Checked,
            "{:?}",
            snapshot.result.diagnostics
        );
        // 名前の始まりと最後の文字は名前に当たり、名前の直後の `(` は当たらない
        for skip in [0, 5] {
            let found = name_at(&snapshot, at(&snapshot, "helper(count: 1)", 0, skip));
            assert_eq!(binding_name(&snapshot, &found).as_deref(), Some("helper"));
            assert_eq!(
                part(&found),
                NamePart::Segment {
                    index: 0,
                    last: true
                }
            );
        }
        assert_eq!(
            name_at(&snapshot, at(&snapshot, "helper(count: 1)", 0, 6)),
            PositionResolution::NoName
        );
        // 修飾名の途中の段は、段ごとの参照の表を作るまで束縛を引かない
        let list = name_at(&snapshot, at(&snapshot, "List.length", 0, 0));
        assert_eq!(
            part(&list),
            NamePart::Segment {
                index: 0,
                last: false
            }
        );
        assert_eq!(binding_name(&snapshot, &list), None);
        let length = name_at(&snapshot, at(&snapshot, "List.length", 0, 5));
        assert_eq!(binding_name(&snapshot, &length).as_deref(), Some("length"));
        // 宣言した仮引数の名前と引数のラベル
        let declared = name_at(&snapshot, at(&snapshot, "count: Integer", 0, 2));
        assert_eq!(part(&declared), NamePart::Parameter);
        assert_eq!(binding_name(&snapshot, &declared).as_deref(), Some("count"));
        let label = name_at(&snapshot, at(&snapshot, "count: 1", 0, 0));
        assert!(matches!(part(&label), NamePart::Label { arg: 0 }));
        // 関数型の引数の名前は AST のノードを持たず、束縛の位置から補う
        let param = name_at(&snapshot, at(&snapshot, "x: Integer", 0, 0));
        assert_eq!(part(&param), NamePart::FnTypeParam);
        assert_eq!(binding_name(&snapshot, &param).as_deref(), Some("x"));
        // 空白とファイルの外
        assert_eq!(
            name_at(&snapshot, at(&snapshot, "  return count", 0, 0)),
            PositionResolution::NoName
        );
        assert_eq!(
            resolve_position(&snapshot, "main.bnt", 99, Some(1)),
            PositionResolution::OutsideFile
        );
        assert_eq!(
            resolve_position(&snapshot, "Lib/Missing.bnt", 1, Some(1)),
            PositionResolution::Unavailable
        );
    }

    #[test]
    fn a_line_target_names_the_declaration_on_the_line() {
        let snapshot = program(MAIN);
        let (line, _) = at(&snapshot, "function use()", 0, 0);
        let found = resolve_position(&snapshot, "main.bnt", line, None);
        assert_eq!(binding_name(&snapshot, &found).as_deref(), Some("use"));
        // 仮引数は行の宣言に数えないので、関数と引数の名前のある行は関数に決まる
        let (line, _) = at(&snapshot, "function helper", 0, 0);
        let found = resolve_position(&snapshot, "main.bnt", line, None);
        assert_eq!(binding_name(&snapshot, &found).as_deref(), Some("helper"));
        let (line, _) = at(&snapshot, "end function", 0, 0);
        assert_eq!(
            resolve_position(&snapshot, "main.bnt", line, None),
            PositionResolution::NoName
        );
    }

    #[test]
    fn the_index_is_built_before_the_expansions() {
        let snapshot = program(MAIN);
        let index = snapshot
            .result
            .ide
            .as_ref()
            .unwrap()
            .index
            .as_ref()
            .unwrap();
        let program = snapshot.result.program.as_ref().unwrap();
        // 展開で消える `here` の名前は索引にあり、参照の表で `here` を引ける
        let here = name_at(&snapshot, at(&snapshot, "here()", 0, 0));
        assert_eq!(binding_name(&snapshot, &here).as_deref(), Some("here"));
        // 展開が `here` の呼び出しのノードに足したレコードの型への参照は、名前のノードでないので逆に引かない
        let location: Vec<NodeId> = program
            .resolved
            .refs
            .iter()
            .filter(|(_, binding)| {
                program.resolved.bindings.get(**binding).unwrap().name == "Location"
            })
            .map(|(node, _)| node)
            .collect();
        // 標準ライブラリの本文の `Location` の名前は名前のノードである。利用者のファイルの名前のノードは
        // `Location` を指さず、呼び出しのノードへの項目は名前のノードでない
        let file = *snapshot.files.get("main.bnt").unwrap();
        assert!(location.iter().any(|node| !index.has_name_node(*node)));
        assert!(
            index
                .names(file)
                .iter()
                .all(|site| site.node.is_none_or(|node| !location.contains(&node)))
        );
        // 値でない引数を出した隠れた束縛は、どの名前からも引かれない
        for site in index.names(file) {
            let (line, column) = {
                let place = snapshot
                    .source("main.bnt")
                    .unwrap()
                    .line_col(site.span.start);
                (place.line, place.column)
            };
            let found = name_at(&snapshot, (line, column));
            if let Some(name) = binding_name(&snapshot, &found) {
                assert!(
                    !name.starts_with(crate::pipeline::hoist::HIDDEN_PREFIX),
                    "{name}"
                );
            }
        }
        assert!(program.resolved.bindings.iter().any(|(id, binding)| {
            binding
                .name
                .starts_with(crate::pipeline::hoist::HIDDEN_PREFIX)
                && index.is_expanded_binding(id)
        }));
    }

    const LINES: &str = "data Shape
  Circle(Float)
  Square(Float)
end data

public function total(prices: List[Integer], rate: Integer) -> Integer
  return rate
end function

data Box[T]
  Item(T)
end data

function size(shape: Shape) -> Float
  match shape with
    case Shape.Circle(r), Shape.Square(r) -> return r
  end match
end function
";

    // 行 `line_text` の始まる行の `path:line` の対象。
    fn line_target(snapshot: &Snapshot, line_text: &str) -> PositionResolution {
        let (line, _) = at(snapshot, line_text, 0, 0);
        resolve_position(snapshot, "main.bnt", line, None)
    }

    #[test]
    fn a_line_target_counts_declarations_but_not_parameters() {
        let snapshot = program(LINES);
        assert_eq!(
            snapshot.stage(),
            crate::ide::Stage::Checked,
            "{:?}",
            snapshot.result.diagnostics
        );
        // 仮引数・型引数・`match` の腕の二つ目の選択肢の変数は数えない
        for (line_text, name) in [
            ("public function total", "total"),
            ("data Box[T]", "Box"),
            ("function size", "size"),
            ("case Shape.Circle(r)", "r"),
            ("  Item(T)", "Item"),
        ] {
            let found = line_target(&snapshot, line_text);
            assert_eq!(
                binding_name(&snapshot, &found).as_deref(),
                Some(name),
                "{line_text}: {found:?}"
            );
        }
        // 列を書けば、仮引数の名前も引ける
        let rate = name_at(&snapshot, at(&snapshot, "rate: Integer", 0, 0));
        assert_eq!(binding_name(&snapshot, &rate).as_deref(), Some("rate"));
    }

    #[test]
    fn implementation_function_references_are_name_nodes() {
        // 実装の中の関数は、宣言の名前（`ImplFn.decl`）のほかに、型クラスのメソッドへの参照の
        // ノード（`ImplFn.id`）を持つ。参照の表を逆に引くとき、この参照も名前のノードに数える
        let snapshot = program(
            "trait Describe[T]\n  function describe(value: T) -> String\nend trait\n\nimplement Describe[Integer]\n  function describe(value: Integer) -> String\n    return \"integer\"\n  end function\nend implement\n",
        );
        assert_eq!(
            snapshot.stage(),
            crate::ide::Stage::Checked,
            "{:?}",
            snapshot.result.diagnostics
        );
        let program = snapshot.result.program.as_ref().unwrap();
        let index = snapshot
            .result
            .ide
            .as_ref()
            .unwrap()
            .index
            .as_ref()
            .unwrap();
        let file = *snapshot.files.get("main.bnt").unwrap();
        let functions: Vec<&crate::syntax::ast::ImplFn> = program
            .asts
            .iter()
            .filter(|module| module.file == file)
            .flat_map(|module| &module.decls)
            .filter_map(|decl| {
                if let crate::syntax::ast::Item::Impl(implementation) = &decl.item {
                    Some(&implementation.fns)
                } else {
                    None
                }
            })
            .flatten()
            .collect();
        let [function] = functions.as_slice() else {
            panic!("{functions:?}");
        };
        let method = program.resolved.refs.get(function.id).unwrap();
        assert_eq!(
            program.resolved.bindings.get(*method).unwrap().name,
            "describe"
        );
        assert!(index.has_name_node(function.id));
        assert!(index.has_name_node(function.decl.id));
        // 宣言のノードから参照のノードを引ける
        assert_eq!(index.impl_reference(function.decl.id), Some(function.id));
        // 位置の形は、実装の中の関数の宣言を引く
        let declared = name_at(&snapshot, at(&snapshot, "describe(value: Integer)", 0, 0));
        let PositionResolution::Name { binding, .. } = declared else {
            panic!("{declared:?}");
        };
        assert!(matches!(
            program
                .resolved
                .bindings
                .get(binding.unwrap())
                .unwrap()
                .kind,
            crate::resolve::BindingKind::ImplFn { .. }
        ));
    }

    #[test]
    fn effects_expanded_from_one_name_share_one_name_site() {
        // `File.Read["/a", "/b"]` は構文解析で同じ名前の位置の二つのエフェクトに分かれる。
        // 索引は名前の位置を一つにし、二つのノードを名前のノードに数える
        let snapshot = program(
            "import Benitoite.Unofficial.IO.File\n\nfunction read() -> Unit uses File.Read[\"/a\", \"/b\"]\n  ()\nend function\n",
        );
        assert_ne!(snapshot.stage(), crate::ide::Stage::Parse);
        let ide = snapshot.result.ide.as_ref().unwrap();
        let index = ide.index.as_ref().unwrap();
        let asts = match (&snapshot.result.program, &ide.partial) {
            (Some(program), _) => &program.asts,
            (None, Some(partial)) => &partial.asts,
            (None, None) => panic!("no tables"),
        };
        let file = *snapshot.files.get("main.bnt").unwrap();
        let effects: Vec<&crate::syntax::ast::EffectRef> = asts
            .iter()
            .filter(|module| module.file == file)
            .flat_map(|module| &module.decls)
            .filter_map(|decl| {
                if let crate::syntax::ast::Item::Fn(function) = &decl.item {
                    function.uses.as_ref()
                } else {
                    None
                }
            })
            .flat_map(|uses| &uses.effects)
            .collect();
        assert_eq!(effects.len(), 2, "{effects:?}");
        for effect in &effects {
            assert!(index.has_name_node(effect.id));
            for name in &effect.path {
                let sites = index
                    .names(file)
                    .iter()
                    .filter(|site| site.span == name.span)
                    .count();
                assert_eq!(sites, 1, "{}", name.text);
            }
        }
        // 名前の位置は重ならない
        let names = index.names(file);
        assert!(
            names
                .windows(2)
                .all(|pair| pair[0].span.end <= pair[1].span.start),
            "{names:?}"
        );
    }

    #[test]
    fn names_resolved_before_a_name_error_can_be_found() {
        // 名前の解決の誤りで止まっても、解決できた名前は位置で引ける
        let snapshot = program(
            "function helper(count: Integer) -> Integer\n  return count + missing\nend function\n",
        );
        assert_eq!(snapshot.stage(), crate::ide::Stage::Resolve);
        let found = resolve_position(&snapshot, "main.bnt", 2, Some(10));
        let PositionResolution::Name { binding, .. } = found else {
            panic!("{found:?}");
        };
        let partial = snapshot
            .result
            .ide
            .as_ref()
            .unwrap()
            .partial
            .as_ref()
            .unwrap();
        let resolved = partial.resolved.as_ref().unwrap();
        assert_eq!(
            resolved.bindings.get(binding.unwrap()).unwrap().name,
            "count"
        );
        // 解決できなかった名前は、名前の位置にあるが束縛を持たない
        let missing = resolve_position(&snapshot, "main.bnt", 2, Some(18));
        assert!(
            matches!(missing, PositionResolution::Name { binding: None, .. }),
            "{missing:?}"
        );
    }
}

mod impls {
    //! 実装の中の関数の名前の形（`Describe[Integer].describe`）の解決。

    use crate::ide::impls::resolve_impl_function;
    use crate::ide::snapshot::Snapshot;
    use crate::ide::symbols::NameResolution;
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    const DESCRIBE: &str = "public trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[Integer]
  function describe(value: Integer) -> String
    return \"integer\"
  end function
end implement

implement[T] Describe[List[T]]
  function describe(value: List[T]) -> String
    return \"list\"
  end function
end implement

implement[K, V] Describe[Map[K, V]]
  function describe(value: Map[K, V]) -> String
    return \"map\"
  end function
end implement
";

    fn snapshot(entry: Option<&str>, files: &[(&str, &str)]) -> Snapshot {
        let bytes: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&bytes, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(entry.map(str::to_owned), result)
    }

    fn workspace() -> Vec<Snapshot> {
        let snapshots = vec![
            snapshot(
                Some("tests/describe_test.bnt"),
                &[
                    (
                        "tests/describe_test.bnt",
                        "import Lib.Describe\n\nfunction one() -> String\n  return Describe.Describe.describe(value: 1)\nend function\n",
                    ),
                    ("Lib/Describe.bnt", DESCRIBE),
                ],
            ),
            snapshot(
                None,
                &[
                    ("\0workspace", "import Lib.Describe as M1\n"),
                    ("Lib/Describe.bnt", DESCRIBE),
                ],
            ),
        ];
        for snapshot in &snapshots {
            assert_eq!(
                snapshot.stage(),
                crate::ide::Stage::Checked,
                "{:?}",
                snapshot.result.diagnostics
            );
        }
        snapshots
    }

    fn resolve(snapshots: &[Snapshot], text: &str) -> NameResolution {
        let crate::ide::target::TargetSpec::ImplFunction {
            class,
            ty,
            function,
        } = crate::ide::target::parse(text)
        else {
            panic!("{text} is not an implementation function");
        };
        resolve_impl_function(snapshots, &class, &ty, &function)
    }

    // 当たった実装の中の関数の、ファイルの鍵と名前の行。
    fn found(snapshots: &[Snapshot], text: &str) -> (String, u32) {
        let NameResolution::Found(candidate) = resolve(snapshots, text) else {
            panic!("{text}: {:?}", resolve(snapshots, text));
        };
        let snapshot = snapshots.get(candidate.snapshot).unwrap();
        let source = snapshot.source(&candidate.key).unwrap();
        let span = candidate.span.unwrap();
        let binding = snapshot
            .result
            .program
            .as_ref()
            .unwrap()
            .resolved
            .bindings
            .get(candidate.binding)
            .unwrap();
        assert_eq!(binding.name, "describe");
        assert!(matches!(
            binding.kind,
            crate::resolve::BindingKind::ImplFn { .. }
        ));
        (candidate.key, source.line_col(span.start).line)
    }

    #[test]
    fn implementation_functions_match_the_written_type() {
        let snapshots = workspace();
        let integer = ("Lib/Describe.bnt".to_owned(), 6);
        let list = ("Lib/Describe.bnt".to_owned(), 12);
        let map = ("Lib/Describe.bnt".to_owned(), 18);
        // 二つのプログラムが読む宣言は一つに数える
        assert_eq!(found(&snapshots, "Describe[Integer].describe"), integer);
        assert_eq!(
            found(&snapshots, "Lib.Describe.Describe[Integer].describe"),
            integer
        );
        assert_eq!(
            found(&snapshots, "Describe.Describe[Integer].describe"),
            integer
        );
        // 実装の型引数の名前は型の変数として一対一に当てる
        assert_eq!(found(&snapshots, "Describe[List[T]].describe"), list);
        assert_eq!(found(&snapshots, "Describe[Map[K, V]].describe"), map);
        // 型の構成子の名前だけ
        assert_eq!(found(&snapshots, "Describe[List].describe"), list);
        assert_eq!(found(&snapshots, "Describe[Map].describe"), map);
        for text in [
            // 具体の型を書いたときは、型の変数を持つ実装を具体化して合わせない
            "Describe[List[Integer]].describe",
            // 一対一でない対応
            "Describe[Map[K, K]].describe",
            // 実装の型引数でない名前は、型の名前として引く
            "Describe[List[U]].describe",
            "Describe[Map[A, B]].describe",
            "Describe[Boolean].describe",
            "Describe[Integer].missing",
            "Missing[Integer].describe",
            // 型として読めない字面
            "Describe[List[,]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }

    #[test]
    fn the_program_that_went_further_answers_for_implementation_functions() {
        // 入口のファイルが型の誤りで止まり、仮の入口が通れば、仮の入口のプログラムで答える
        let snapshots = vec![
            snapshot(
                Some("tests/describe_test.bnt"),
                &[
                    (
                        "tests/describe_test.bnt",
                        "import Lib.Describe\n\nfunction one() -> Integer\n  return \"x\"\nend function\n",
                    ),
                    ("Lib/Describe.bnt", DESCRIBE),
                ],
            ),
            snapshot(
                None,
                &[
                    ("\0workspace", "import Lib.Describe as M1\n"),
                    ("Lib/Describe.bnt", DESCRIBE),
                ],
            ),
        ];
        assert_eq!(
            snapshots.first().unwrap().stage(),
            crate::ide::Stage::Typecheck
        );
        let NameResolution::Found(candidate) = resolve(&snapshots, "Describe[Integer].describe")
        else {
            panic!("not found");
        };
        assert_eq!(candidate.snapshot, 1);
    }

    const USERS: &str = "import Lib.A
import Lib.B
import Benitoite.Unofficial.Scope

public trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[Integer]
  function describe(value: Integer) -> String
    return \"integer\"
  end function
end implement

implement[T] Describe[List[T]]
  function describe(value: List[T]) -> String
    return \"list\"
  end function
end implement

implement Describe[A.User]
  function describe(value: A.User) -> String
    return \"a\"
  end function
end implement

implement Describe[B.User]
  function describe(value: B.User) -> String
    return \"b\"
  end function
end implement

implement Describe[Scope.PathIn[\"/data/**\"]]
  function describe(value: Scope.PathIn[\"/data/**\"]) -> String
    return \"path\"
  end function
end implement
";

    fn users() -> Vec<Snapshot> {
        let user = "public record User\n  name: String\nend record\n";
        let snapshot = snapshot(
            None,
            &[
                (
                    "\0workspace",
                    "import Lib.A as M1\nimport Lib.B as M2\nimport Lib.Describe as M3\nimport Lib.T as M4\n",
                ),
                ("Lib/A.bnt", user),
                ("Lib/B.bnt", user),
                ("Lib/Describe.bnt", USERS),
                // 実装の型引数と同じ名前の型が、別のファイルにある
                ("Lib/T.bnt", "public data T\n  Made(Integer)\nend data\n"),
            ],
        );
        assert_eq!(
            snapshot.stage(),
            crate::ide::Stage::Checked,
            "{:?}",
            snapshot.result.diagnostics
        );
        vec![snapshot]
    }

    #[test]
    fn written_type_names_are_type_parameters_or_visible_types() {
        let snapshots = users();
        let line = |text: &str| found(&snapshots, text).1;
        // 実装の型引数と同じ名前は型の変数として当てる
        assert_eq!(line("Describe[List[T]].describe"), 16);
        assert_eq!(line("Describe[List].describe"), 16);
        // 修飾した型の名前は修飾の段まで比べる
        assert_eq!(line("Describe[A.User].describe"), 22);
        assert_eq!(line("Describe[Lib.A.User].describe"), 22);
        assert_eq!(line("Describe[B.User].describe"), 28);
        assert_eq!(line("Describe[Integer].describe"), 10);
        assert_eq!(line("Describe[Benitoite.Integer].describe"), 10);
        assert_eq!(line("Describe[Integer.Integer].describe"), 10);
        // 範囲の引数は字面で合わせる
        assert_eq!(line("Describe[Scope.PathIn[\"/data/**\"]].describe"), 34);
        assert_eq!(
            line("Describe[Benitoite.Unofficial.Scope.PathIn[\"/data/**\"]].describe"),
            34
        );
        // 型の構成子の名前だけなら、範囲の引数を問わない
        assert_eq!(line("Describe[Scope.PathIn].describe"), 34);
        let NameResolution::Ambiguous(users) = resolve(&snapshots, "Describe[User].describe")
        else {
            panic!("not ambiguous");
        };
        assert_eq!(users.len(), 2);
        for text in [
            // 実装の型引数でも見える型でもない名前
            "Describe[List[NoSuchType]].describe",
            "Describe[List[U]].describe",
            // 修飾の段が違う
            "Describe[Wrong.Integer].describe",
            "Describe[Wrong.User].describe",
            "Describe[C.User].describe",
            // 範囲の引数が違う
            "Describe[Scope.PathIn[\"/other/**\"]].describe",
            "Describe[Wrong.PathIn].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }

    #[test]
    fn function_types_compare_their_effects_and_named_types_their_value_arguments() {
        let fns = "public trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[List[function(x: Integer) -> Integer uses IO.All]]
  function describe(value: List[function(x: Integer) -> Integer uses IO.All]) -> String
    return \"effectful\"
  end function
end implement

type Bounded(n: Integer) = refinement(i: Integer) where i = n

implement Describe[Option[Bounded(3)]]
  function describe(value: Option[Bounded(3)]) -> String
    return \"bounded\"
  end function
end implement
";
        let snapshots = vec![snapshot(
            None,
            &[
                ("\0workspace", "import Lib.Fns as M1\n"),
                ("Lib/Fns.bnt", fns),
            ],
        )];
        let NameResolution::Found(candidate) = resolve(
            &snapshots,
            "Describe[List[function(x: Integer) -> Integer uses IO.All]].describe",
        ) else {
            panic!(
                "{:?} {:?}",
                resolve(
                    &snapshots,
                    "Describe[List[function(x: Integer) -> Integer uses IO.All]].describe"
                ),
                snapshots.first().unwrap().result.diagnostics
            );
        };
        assert_eq!(candidate.key, "Lib/Fns.bnt");
        // 値の引数は字句の並びで比べる
        for text in [
            "Describe[Option[Bounded(3)]].describe",
            "Describe[Option[Bounded( 3 )]].describe",
        ] {
            assert!(
                matches!(resolve(&snapshots, text), NameResolution::Found(_)),
                "{text}: {:?}",
                resolve(&snapshots, text)
            );
        }
        for text in [
            "Describe[Option[Bounded(4)]].describe",
            "Describe[Option[Bounded]].describe",
            "Describe[List[function(x: Integer) -> Integer]].describe",
            "Describe[List[function(x: Integer) -> Integer uses IO.Console]].describe",
            "Describe[List[function(y: Integer) -> Integer uses IO.All]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }

    // 仮の入口と `Lib/Describe.bnt` の一つのプログラム。`rejected` は、言語が実装の頭の形を断る符号
    // （空なら誤りなく通る）。断られたプログラムも型検査の段まで進むので、その段の表で答える。
    fn describe_workspace(
        describe: &str,
        others: &[(&str, &str)],
        rejected: &[crate::diag::DiagCode],
    ) -> Vec<Snapshot> {
        let mut entry = String::from("import Lib.Describe as M1\n");
        let mut files = vec![("Lib/Describe.bnt", describe)];
        for (index, (path, text)) in others.iter().enumerate() {
            let module = path.trim_end_matches(".bnt").replace('/', ".");
            entry.push_str(&format!("import {module} as M{}\n", index + 2));
            files.push((*path, *text));
        }
        let mut all = vec![("\0workspace", entry.as_str())];
        all.extend(files);
        let snapshot = snapshot(None, &all);
        let codes: Vec<_> = snapshot
            .result
            .diagnostics
            .iter()
            .filter_map(|diagnostic| diagnostic.code)
            .collect();
        if rejected.is_empty() {
            assert_eq!(
                snapshot.stage(),
                crate::ide::Stage::Checked,
                "{:?}",
                snapshot.result.diagnostics
            );
        } else {
            assert_eq!(
                snapshot.stage(),
                crate::ide::Stage::Typecheck,
                "{:?}",
                snapshot.result.diagnostics
            );
            assert!(
                !codes.is_empty() && codes.iter().all(|code| rejected.contains(code)),
                "{:?}",
                snapshot.result.diagnostics
            );
        }
        vec![snapshot]
    }

    #[test]
    fn types_named_after_their_module_match_implementations() {
        // `Pair`・`Triple` は、標準ライブラリの名前の索引で完全な名前を同じ名前の構成子が占める型
        let describe = "public trait Describe[T]
  function describe(value: T) -> String
end trait

implement[A, B] Describe[Pair[A, B]]
  function describe(value: Pair[A, B]) -> String
    return \"pair\"
  end function
end implement

implement[A, B, C] Describe[Triple[A, B, C]]
  function describe(value: Triple[A, B, C]) -> String
    return \"triple\"
  end function
end implement
";
        let snapshots = describe_workspace(describe, &[], &[]);
        let line = |text: &str| -> u32 {
            let NameResolution::Found(candidate) = resolve(&snapshots, text) else {
                panic!("{text}: {:?}", resolve(&snapshots, text));
            };
            let snapshot = snapshots.get(candidate.snapshot).unwrap();
            let source = snapshot.source(&candidate.key).unwrap();
            source.line_col(candidate.span.unwrap().start).line
        };
        for text in [
            "Describe[Pair[A, B]].describe",
            "Describe[Pair[B, A]].describe",
            "Describe[Benitoite.Pair[A, B]].describe",
            "Describe[Pair].describe",
            "Describe[Benitoite.Pair].describe",
        ] {
            assert_eq!(line(text), 6, "{text}");
        }
        for text in [
            "Describe[Triple[A, B, C]].describe",
            "Describe[Benitoite.Triple[A, B, C]].describe",
            "Describe[Triple].describe",
        ] {
            assert_eq!(line(text), 12, "{text}");
        }
        for text in [
            "Describe[Pair[A, A]].describe",
            "Describe[Pair[Integer, String]].describe",
            "Describe[Triple[A, B]].describe",
            "Describe[Wrong.Pair[A, B]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }

    #[test]
    fn types_of_imported_standard_modules_match_implementations_unqualified() {
        // prelude でない標準ライブラリのモジュールと同じ名前の型（`NonEmptyList`）は、そのモジュールを
        // 読み込んだプログラムで、型の位置と同じく修飾せずに書ける。`NonEmptyList` は篩型の別名なので、
        // 言語はこの実装を E0479 で断る。型検査の段の表で答える
        let describe = "import Benitoite.Unofficial.NonEmptyList

public trait Describe[T]
  function describe(value: T) -> String
end trait

implement[T] Describe[NonEmptyList[T]]
  function describe(value: NonEmptyList[T]) -> String
    return \"nonempty\"
  end function
end implement
";
        let snapshots = describe_workspace(describe, &[], &[crate::diag::DiagCode::E0479]);
        for text in [
            "Describe[NonEmptyList[T]].describe",
            "Describe[NonEmptyList].describe",
            "Describe[Benitoite.Unofficial.NonEmptyList[T]].describe",
            "Describe[NonEmptyList.NonEmptyList[T]].describe",
        ] {
            assert!(
                matches!(resolve(&snapshots, text), NameResolution::Found(_)),
                "{text}: {:?}",
                resolve(&snapshots, text)
            );
        }
        for text in [
            // prelude でない非公式のモジュールは `Unofficial` を付けない名前で書けない
            "Describe[Benitoite.NonEmptyList[T]].describe",
            "Describe[List[T]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
        // 名前の形の決まりは変わらない: 修飾しない名前は、ワークスペースの宣言だけを探す
        assert_eq!(
            crate::ide::symbols::resolve_name(&snapshots, &["NonEmptyList".to_owned()]),
            NameResolution::NotFound
        );
    }

    #[test]
    fn standard_modules_that_a_program_does_not_read_add_no_visible_types() {
        // 型の名前の引き方の表は、プログラムが読んだモジュールの束縛から作る。`NonEmptyList` を
        // `import` しないプログラムでは、修飾しない `NonEmptyList` はどの束縛も指さない
        use crate::ide::symbols::TypeNames;
        let names = |snapshot: &Snapshot| -> Vec<String> {
            let program = snapshot.result.program.as_ref().unwrap();
            let types = TypeNames::new(&program.modules, &program.resolved);
            program
                .resolved
                .bindings
                .iter()
                .filter(|(id, _)| types.names(*id, &["NonEmptyList".to_owned()]))
                .map(|(_, binding)| binding.name.clone())
                .collect()
        };
        let without = describe_workspace(DESCRIBE, &[], &[]);
        assert_eq!(names(without.first().unwrap()), Vec::<String>::new());
        let with = describe_workspace(
            DESCRIBE,
            &[(
                "Lib/Nonempty.bnt",
                "import Benitoite.Unofficial.NonEmptyList\n\npublic function one(values: NonEmptyList[Integer]) -> Integer\n  return NonEmptyList.head(values)\nend function\n",
            )],
            &[],
        );
        assert_eq!(names(with.first().unwrap()), ["NonEmptyList"]);
    }

    #[test]
    fn value_arguments_compare_their_tokens_across_line_breaks() {
        // 言語は、型引数でない型を実装の頭の型の引数にした実装（E0712）と篩型の別名（E0479）を断る。
        // 型検査の段の表で答える
        let describe = "public trait Describe[T]
  function describe(value: T) -> String
end trait

type Bounded(n: Integer) = refinement(i: Integer) where i = n

implement Describe[Option[Bounded(
  3
)]]
  function describe(value: Option[Bounded(
    3
  )]) -> String
    return \"three\"
  end function
end implement

implement Describe[List[Bounded(1 +
  2)]]
  function describe(value: List[Bounded(1 +
    2)]) -> String
    return \"sum\"
  end function
end implement
";
        let snapshots = describe_workspace(
            describe,
            &[],
            &[crate::diag::DiagCode::E0479, crate::diag::DiagCode::E0712],
        );
        for text in [
            "Describe[Option[Bounded(3)]].describe",
            "Describe[List[Bounded(1 + 2)]].describe",
            "Describe[List[Bounded(1+2)]].describe",
        ] {
            assert!(
                matches!(resolve(&snapshots, text), NameResolution::Found(_)),
                "{text}: {:?}",
                resolve(&snapshots, text)
            );
        }
        for text in [
            "Describe[Option[Bounded(4)]].describe",
            "Describe[List[Bounded(3)]].describe",
            "Describe[List[Bounded(2 + 1)]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }

    #[test]
    fn effects_with_the_same_name_from_two_modules_are_matched_in_any_order() {
        // 修飾しない `Audit` は二つのモジュールの `Audit` のどちらも指す。書いた一つ目の `Audit` を
        // 実装の一つ目の `A.Audit` に当てると、二つ目の `A.Audit` が当たる先が残らない。別の組を試せば当たる。
        // 言語は、関数型を頭の型の引数にした実装を E0712 で断る（エフェクトの並びは、断られる実装の頭の
        // 型にだけ書ける）。型検査の段の表で答える
        let audit = "public effect Audit\n  function note(message: String) -> Unit\nend effect\n";
        let describe = "import Lib.A
import Lib.B

public trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[List[function(x: Integer) -> Integer uses A.Audit, B.Audit]]
  function describe(value: List[function(x: Integer) -> Integer uses A.Audit, B.Audit]) -> String
    return \"audited\"
  end function
end implement
";
        let snapshots = describe_workspace(
            describe,
            &[("Lib/A.bnt", audit), ("Lib/B.bnt", audit)],
            &[crate::diag::DiagCode::E0712],
        );
        for text in [
            "Describe[List[function(x: Integer) -> Integer uses Audit, A.Audit]].describe",
            "Describe[List[function(x: Integer) -> Integer uses Audit, B.Audit]].describe",
            "Describe[List[function(x: Integer) -> Integer uses B.Audit, A.Audit]].describe",
            "Describe[List[function(x: Integer) -> Integer uses B.Audit, Audit]].describe",
        ] {
            assert!(
                matches!(resolve(&snapshots, text), NameResolution::Found(_)),
                "{text}: {:?}",
                resolve(&snapshots, text)
            );
        }
        for text in [
            "Describe[List[function(x: Integer) -> Integer uses A.Audit, A.Audit]].describe",
            "Describe[List[function(x: Integer) -> Integer uses A.Audit]].describe",
            "Describe[List[function(x: Integer) -> Integer uses C.Audit, A.Audit]].describe",
        ] {
            assert_eq!(
                resolve(&snapshots, text),
                NameResolution::NotFound,
                "{text}"
            );
        }
    }
}

mod relocate {
    //! 仮の入口を指す診断の扱い。

    use crate::diag::DiagCode;
    use crate::ide::relocate::{WorkspaceDiagnostic, classify};
    use crate::ide::snapshot::Snapshot;
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    // 仮の入口と同じ形の本文を入口に置いて検査し、診断の符号と扱いを並べる。
    fn classified(
        entry: &str,
        files: &[(&str, &str)],
    ) -> Vec<(Option<DiagCode>, WorkspaceDiagnostic)> {
        let mut all: Vec<(&str, &[u8])> = vec![("\0workspace", entry.as_bytes())];
        all.extend(files.iter().map(|(path, text)| (*path, text.as_bytes())));
        let (spec, fs) = memory_entry_with_form(&all, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        let snapshot = Snapshot::new(None, result);
        snapshot
            .result
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code, classify(&snapshot, diagnostic)))
            .collect()
    }

    const PRICE: (&str, &str) = ("Lib/Price.bnt", "public const rate: Integer = 1\n");

    #[test]
    fn errors_of_an_import_line_move_to_its_module_file() {
        // 2 行目の `import` のファイルが無い
        assert_eq!(
            classified(
                "import Lib.Price as M1\nimport Lib.Missing as M2\n",
                &[PRICE]
            ),
            [(
                Some(DiagCode::E0318),
                WorkspaceDiagnostic::Relocated { import: 1 }
            )]
        );
    }

    #[test]
    fn errors_of_the_text_made_by_ide_are_internal() {
        // `ide` が選んだ別名の重なり
        let found = classified(
            "import Lib.Price as M1\nimport Lib.Other as M1\n",
            &[
                PRICE,
                ("Lib/Other.bnt", "public const other: Integer = 2\n"),
            ],
        );
        assert!(
            found.contains(&(Some(DiagCode::E0323), WorkspaceDiagnostic::Internal)),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .all(|(_, handling)| *handling == WorkspaceDiagnostic::Internal),
            "{found:?}"
        );
        // 仮の入口の構文の誤り
        let found = classified("import Lib.Price as\n", &[PRICE]);
        assert!(!found.is_empty());
        assert!(
            found
                .iter()
                .all(|(_, handling)| *handling == WorkspaceDiagnostic::Internal),
            "{found:?}"
        );
    }

    #[test]
    fn diagnostics_of_module_files_are_kept() {
        let found = classified(
            "import Lib.Price as M1\n",
            &[("Lib/Price.bnt", "public const rate: Integer = missing\n")],
        );
        assert_eq!(found, [(Some(DiagCode::E0301), WorkspaceDiagnostic::Kept)]);
    }

    fn workspace_snapshot(entry: Option<&str>, files: &[(&str, &str)]) -> Snapshot {
        let all: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&all, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(entry.map(str::to_owned), result)
    }

    #[test]
    fn only_the_workspace_entry_has_its_diagnostics_moved() {
        // 入口のファイルのプログラムの診断は、仮の入口の扱いをしない
        let snapshot = workspace_snapshot(
            Some("main.bnt"),
            &[("main.bnt", "import Lib.Missing\n"), PRICE],
        );
        let codes: Vec<_> = snapshot
            .result
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code, classify(&snapshot, diagnostic)))
            .collect();
        assert_eq!(codes, [(Some(DiagCode::E0318), WorkspaceDiagnostic::Kept)]);
    }

    // 根の外を指すシンボリックリンクと、依存のパッケージの中のファイルを指すシンボリックリンク。
    // ワークスペースの集め方はリンクを辿らないので普通は仮の入口に入らないが、入ったときも
    // 仮の入口の `import` の行の誤りとして、そのファイルへ移す。
    struct LinkFs {
        inner: crate::pipeline::MemoryFs,
        links: Vec<(std::path::PathBuf, std::path::PathBuf)>,
    }

    impl crate::modules::ModuleFs for LinkFs {
        fn read_file(&self, path: &std::path::Path) -> std::io::Result<Vec<u8>> {
            crate::modules::ModuleFs::read_file(&self.inner, &self.canonicalize(path)?)
        }
        fn list_dir(
            &self,
            dir: &std::path::Path,
        ) -> std::io::Result<Vec<crate::modules::DirEntryName>> {
            // リンクの項目も、ディレクトリの一覧に名前として出す
            let mut entries = crate::modules::ModuleFs::list_dir(&self.inner, dir)?;
            for (link, _) in &self.links {
                if link.parent() == Some(dir)
                    && let Some(name) = link.file_name().and_then(|name| name.to_str())
                {
                    entries.push(crate::modules::DirEntryName {
                        name: name.to_owned(),
                        is_dir: false,
                    });
                }
            }
            Ok(entries)
        }
        fn canonicalize(&self, path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
            Ok(self
                .links
                .iter()
                .find(|(link, _)| link == path)
                .map_or_else(|| path.to_path_buf(), |(_, target)| target.clone()))
        }
    }

    fn linked(
        files: &[(&str, &str)],
        link: (&str, &str),
    ) -> Vec<(Option<DiagCode>, WorkspaceDiagnostic)> {
        let all: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, inner) = memory_entry_with_form(&all, EntryForm::Project);
        let fs = LinkFs {
            inner,
            links: vec![(spec.root.join(link.0), std::path::PathBuf::from(link.1))],
        };
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        let snapshot = Snapshot::new(None, result);
        snapshot
            .result
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code, classify(&snapshot, diagnostic)))
            .collect()
    }

    #[test]
    fn symlinks_out_of_the_root_or_into_a_dependency_move_to_the_link() {
        let outside = linked(
            &[
                (
                    "\0workspace",
                    "import Lib.Price as M1\nimport Lib.Link as M2\n",
                ),
                PRICE,
                ("/outside/Link.bnt", "public const other: Integer = 2\n"),
            ],
            ("Lib/Link.bnt", "/outside/Link.bnt"),
        );
        assert_eq!(
            outside,
            [(
                Some(DiagCode::E0319),
                WorkspaceDiagnostic::Relocated { import: 1 }
            )]
        );
        let dependency = linked(
            &[
                ("\0workspace", "import Lib.Link as M1\n"),
                // 一覧に `Lib` のディレクトリを出すためのファイル
                PRICE,
                (
                    "package.bnt",
                    "dependency Dep\n  path \"deps/dep\"\nend dependency\n",
                ),
                (
                    "deps/dep/package.bnt",
                    "language \"0.0.15\"\npackage Dep\nend package\n",
                ),
                ("deps/dep/Slug.bnt", "public const slug: Integer = 1\n"),
            ],
            ("Lib/Link.bnt", "/root/deps/dep/Slug.bnt"),
        );
        assert_eq!(
            dependency,
            [(
                Some(DiagCode::E0921),
                WorkspaceDiagnostic::Relocated { import: 0 }
            )]
        );
    }

    #[test]
    fn warnings_and_internal_errors_at_the_workspace_entry() {
        use crate::base::{BytePos, Span};
        use crate::diag::{DiagBuilder, ReportKind, Severity};
        let snapshot =
            workspace_snapshot(None, &[("\0workspace", "import Lib.Price as M1\n"), PRICE]);
        assert!(snapshot.result.diagnostics.is_empty());
        let span = Span {
            file: snapshot.entry_file().unwrap(),
            start: BytePos(7),
            end: BytePos(16),
        };
        // 仮の入口を指す警告は捨てる
        let warning = DiagBuilder::new(DiagCode::W0301)
            .arg("name", "Lib.Price")
            .primary(span)
            .build();
        assert_eq!(warning.severity, Severity::Warning);
        assert_eq!(classify(&snapshot, &warning), WorkspaceDiagnostic::Dropped);
        // 処理系の不具合は、符号によらず `ide` の不具合として示す
        let internal = DiagBuilder::new(DiagCode::E0318)
            .arg("module", "Lib.Price")
            .kind(ReportKind::Internal)
            .primary(span)
            .build();
        assert_eq!(
            classify(&snapshot, &internal),
            WorkspaceDiagnostic::Internal
        );
    }
}

mod merging {
    //! 全てのプログラムの診断の合わせ方（`ide::diagnostics::merge`）と、ファイルの鍵。

    use std::path::PathBuf;

    use crate::diag::{DiagBuilder, DiagCode, Diagnostic, ReportKind};
    use crate::ide::diagnostics::{Handling, merge};
    use crate::ide::snapshot::{DependencyFile, FileKey, FileKeyNames, Snapshot};
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    fn snapshot(entry: Option<&str>, files: &[(&str, &str)]) -> Snapshot {
        let all: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&all, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(entry.map(str::to_owned), result)
    }

    const BROKEN: (&str, &str) = (
        "Lib/Price.bnt",
        "public function broken() -> Integer\n  return \"text\"\nend function\n",
    );

    // 入口のファイル `a.bnt` と仮の入口が、同じ誤りのあるモジュールを読む。
    fn two_programs() -> Vec<Snapshot> {
        vec![
            snapshot(Some("a.bnt"), &[("a.bnt", "import Lib.Price\n"), BROKEN]),
            snapshot(None, &[("\0workspace", "import Lib.Price as M1\n"), BROKEN]),
        ]
    }

    fn codes(snapshots: &[Snapshot]) -> Vec<Option<DiagCode>> {
        snapshots
            .iter()
            .flat_map(|snapshot| &snapshot.result.diagnostics)
            .map(|diagnostic| diagnostic.code)
            .collect()
    }

    #[test]
    fn the_same_diagnostic_of_two_programs_is_one_result_with_both_entries() {
        let snapshots = two_programs();
        assert_eq!(
            codes(&snapshots),
            [Some(DiagCode::E0401), Some(DiagCode::E0401)]
        );
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        assert!(!merged.internal);
        let [only] = merged.diagnostics.as_slice() else {
            panic!("{:?}", merged.diagnostics);
        };
        // 仮の入口（`None`）を先に並べる
        assert_eq!(only.entries, [None, Some("a.bnt".to_owned())]);
        assert_eq!(only.file_key.as_deref(), Some("Lib/Price.bnt"));
        assert!(!only.relocated);
        assert!(only.start < only.end);
    }

    #[test]
    fn notes_are_merged_without_repeating() {
        let mut snapshots = two_programs();
        let added = "only in the workspace entry".to_owned();
        for diagnostic in &mut snapshots[1].result.diagnostics {
            diagnostic.add_note(added.clone());
        }
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        let [only] = merged.diagnostics.as_slice() else {
            panic!("{:?}", merged.diagnostics);
        };
        let notes = &only.diagnostic.notes;
        assert_eq!(notes.iter().filter(|note| **note == added).count(), 1);
        assert_eq!(notes.last(), Some(&added));
        assert_eq!(
            notes.len(),
            snapshots[0].result.diagnostics[0].notes.len() + 1
        );
    }

    // 同じファイルの同じ位置の誤りと警告は、警告を先に出したプログラムがあっても誤りを先に並べる。
    // 位置が先の警告は、誤りより先に並ぶ（並びはファイル、位置、重さの順）。
    #[test]
    fn errors_come_before_warnings_at_the_same_place_of_a_file() {
        let mut snapshots = two_programs();
        let error = snapshots[1].result.diagnostics[0].clone();
        let mut warning = error.clone();
        warning.severity = crate::diag::Severity::Warning;
        warning.code = Some(DiagCode::W0401);
        warning.message = "this divides by zero".to_owned();
        let mut earlier = warning.clone();
        if let Some(label) = earlier.primary.as_mut() {
            label.span.start = crate::base::BytePos(0);
            label.span.end = crate::base::BytePos(1);
        }
        snapshots[1].result.diagnostics = vec![warning, error, earlier];
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        let found: Vec<(Option<DiagCode>, u32)> = merged
            .diagnostics
            .iter()
            .map(|merged| (merged.diagnostic.code, merged.start))
            .collect();
        let start = merged.diagnostics[1].start;
        assert!(start > 0);
        assert_eq!(
            found,
            [
                (Some(DiagCode::W0401), 0),
                (Some(DiagCode::E0401), start),
                (Some(DiagCode::W0401), start),
            ]
        );
    }

    #[test]
    fn diagnostics_that_differ_only_in_the_primary_label_stay_apart() {
        // 型の表示はラベルにある（E0401 の文言は固定）ので、ラベルの違う診断は入口ごとに別の結果にする
        let mut snapshots = two_programs();
        for diagnostic in &mut snapshots[0].result.diagnostics {
            let primary = diagnostic.primary.as_mut().unwrap();
            primary.text = "expected `Integer`, found `Text`".to_owned();
        }
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        let found: Vec<(Vec<Option<String>>, String)> = merged
            .diagnostics
            .iter()
            .map(|merged| {
                (
                    merged.entries.clone(),
                    merged.diagnostic.primary.as_ref().unwrap().text.clone(),
                )
            })
            .collect();
        // 同じ位置・符号・文言なので、並びはラベルの順になる
        assert_eq!(
            found,
            [
                (vec![None], "expected `Integer`, found `String`".to_owned()),
                (
                    vec![Some("a.bnt".to_owned())],
                    "expected `Integer`, found `Text`".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn dropped_diagnostics_are_left_out() {
        let snapshots = two_programs();
        let merged = merge(&snapshots, |_, _| Handling::Drop);
        assert!(merged.diagnostics.is_empty());
        assert!(!merged.internal);
    }

    #[test]
    fn internal_handling_and_internal_reports_make_the_answer_internal() {
        let snapshots = two_programs();
        // `ide` が作った文の誤りとして扱った診断は示したうえで、報告を処理系の不具合にする
        let merged = merge(&snapshots, |program, _| {
            if program == 1 {
                Handling::Internal
            } else {
                Handling::Keep
            }
        });
        assert!(merged.internal);
        assert_eq!(merged.diagnostics.len(), 1);
        // 処理系の不具合の報告（段の中の panic を受けた報告など）は、扱いによらず処理系の不具合にする
        let mut snapshots = two_programs();
        let internal: Diagnostic = DiagBuilder::new(DiagCode::E0401)
            .kind(ReportKind::Internal)
            .build();
        snapshots[0].result.diagnostics.push(internal);
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        assert!(merged.internal);
        assert_eq!(merged.diagnostics.len(), 2);
        // 主の位置の無い診断を先に並べる
        assert_eq!(merged.diagnostics[0].file_key, None);
    }

    #[test]
    fn moved_diagnostics_lose_their_places_and_get_the_note() {
        let snapshots = vec![snapshot(
            None,
            &[("\0workspace", "import Lib.Missing as M1\n")],
        )];
        assert_eq!(codes(&snapshots), [Some(DiagCode::E0318)]);
        let merged = merge(&snapshots, |_, _| Handling::Move {
            key: "Lib/Missing.bnt".to_owned(),
            note: "moved".to_owned(),
        });
        let [moved] = merged.diagnostics.as_slice() else {
            panic!("{:?}", merged.diagnostics);
        };
        assert!(moved.relocated);
        assert_eq!(moved.file_key.as_deref(), Some("Lib/Missing.bnt"));
        assert_eq!((moved.start, moved.end), (0, 0));
        assert!(moved.diagnostic.primary.is_none());
        assert!(moved.diagnostic.secondary.is_empty());
        assert!(
            moved
                .diagnostic
                .helps
                .iter()
                .all(|help| help.edits.is_empty())
        );
        assert_eq!(
            moved.diagnostic.notes.last().map(String::as_str),
            Some("moved")
        );
        assert_eq!(moved.entries, [None]);
    }

    const MONEY: &str = "language \"0.0.15\"\npackage Money\nend package\n";
    const CALC: &str = "public function total() -> Integer\n  return \"x\"\nend function\n";

    // 入口 `entry` が別名 `alias` で `deps/<dir>` の依存を読む。
    fn dependency_program(entry: &str, alias: &str, dir: &str) -> Snapshot {
        let main = format!(
            "dependency {alias}\n  path \"deps/{dir}\"\nend dependency\n\nimport {alias}.Calc\n"
        );
        let config = format!("deps/{dir}/package.bnt");
        let calc = format!("deps/{dir}/Calc.bnt");
        snapshot(
            Some(entry),
            &[(entry, &main), (&config, MONEY), (&calc, CALC)],
        )
    }

    fn dependency_key(dir: &str, path: &str) -> FileKey {
        FileKey::Dependency(DependencyFile {
            package: "Money".to_owned(),
            root: PathBuf::from(format!("/root/deps/{dir}")),
            path: path.to_owned(),
        })
    }

    #[test]
    fn dependency_files_are_keyed_by_the_package_name_and_the_root() {
        let program = dependency_program("a.bnt", "Cash", "one");
        let mut keys: Vec<&FileKey> = program
            .keys
            .values()
            .filter(|key| matches!(key, FileKey::Dependency(_)))
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                &dependency_key("one", "Calc.bnt"),
                &dependency_key("one", "package.bnt")
            ]
        );
        // 名前と位置の対象を引く表には、依存のファイルを置かない
        assert!(program.files.keys().all(|key| !key.contains("Calc")));
        let [diagnostic] = program.result.diagnostics.as_slice() else {
            panic!("{:?}", program.result.diagnostics);
        };
        let file = diagnostic.primary.as_ref().unwrap().span.file;
        assert_eq!(
            program.file_key(file),
            Some(&dependency_key("one", "Calc.bnt"))
        );
        let names = FileKeyNames::new(std::slice::from_ref(&program));
        assert_eq!(
            names.name(&dependency_key("one", "Calc.bnt")),
            "dep:Money/Calc.bnt"
        );
        assert_eq!(names.name(&FileKey::Plain("a.bnt".to_owned())), "a.bnt");
    }

    #[test]
    fn the_root_configuration_and_the_standard_library_have_plain_keys() {
        let program = snapshot(
            Some("main.bnt"),
            &[
                ("main.bnt", "import Lib.Price\n"),
                ("package.bnt", "language \"0.0.15\"\n"),
                BROKEN,
            ],
        );
        let plain: Vec<&str> = program
            .keys
            .values()
            .filter_map(|key| match key {
                FileKey::Plain(text) => Some(text.as_str()),
                FileKey::Dependency(_) => None,
            })
            .collect();
        for key in ["main.bnt", "Lib/Price.bnt", "package.bnt"] {
            assert!(plain.contains(&key), "{plain:?}");
        }
        assert!(
            plain.iter().any(|key| key.starts_with("stdlib:")),
            "{plain:?}"
        );
        // 根の設定のファイルは、名前と位置の対象を引く表に置かない
        assert!(!program.files.contains_key("package.bnt"));
    }

    #[test]
    fn same_named_packages_at_different_roots_are_numbered_by_root() {
        let snapshots = vec![
            dependency_program("b.bnt", "Money", "two"),
            dependency_program("a.bnt", "Money", "one"),
        ];
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        let found: Vec<(Option<&str>, &[Option<String>])> = merged
            .diagnostics
            .iter()
            .map(|merged| (merged.file_key.as_deref(), merged.entries.as_slice()))
            .collect();
        assert_eq!(
            found,
            [
                (
                    Some("dep:Money#1/Calc.bnt"),
                    &[Some("a.bnt".to_owned())][..]
                ),
                (
                    Some("dep:Money#2/Calc.bnt"),
                    &[Some("b.bnt".to_owned())][..]
                ),
            ]
        );
    }

    // `package` の宣言の無い依存の根を、入口 A が別名 `Money`（別の根の本物の `Money` とぶつかる）で、
    // 入口 B が別名 `Cash` で読んでも、ぶつからない `Cash` の鍵には番号を付けない。
    #[test]
    fn only_the_colliding_names_of_a_root_are_numbered() {
        let key = |package: &str, dir: &str| {
            FileKey::Dependency(DependencyFile {
                package: package.to_owned(),
                root: PathBuf::from(format!("/root/deps/{dir}")),
                path: "package.bnt".to_owned(),
            })
        };
        let keys = [
            key("Money", "nopkg"),
            key("Money", "one"),
            key("Cash", "nopkg"),
        ];
        let names = FileKeyNames::from_keys(&keys);
        let [nopkg_money, money, nopkg_cash] = keys.map(|key| names.name(&key));
        assert_eq!(nopkg_money, "dep:Money#1/package.bnt");
        assert_eq!(money, "dep:Money#2/package.bnt");
        assert_eq!(nopkg_cash, "dep:Cash/package.bnt");
    }

    #[test]
    fn one_root_under_two_aliases_is_one_file() {
        let snapshots = vec![
            dependency_program("a.bnt", "Money", "one"),
            dependency_program("b.bnt", "Cash", "one"),
        ];
        let merged = merge(&snapshots, |_, _| Handling::Keep);
        let [only] = merged.diagnostics.as_slice() else {
            panic!("{:?}", merged.diagnostics);
        };
        assert_eq!(only.file_key.as_deref(), Some("dep:Money/Calc.bnt"));
        assert_eq!(
            only.entries,
            [Some("a.bnt".to_owned()), Some("b.bnt".to_owned())]
        );
    }
}

mod symbol_names {
    //! 記号の正準の名前（`module` と `qualifiedName`）が、名前の形の対象として同じ宣言に戻ること。

    use crate::ide::snapshot::Snapshot;
    use crate::ide::symbols::{
        NameResolution, binding_candidate, declaration_key, resolve_name, symbol_name,
    };
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    // 標準ライブラリの prelude でない全てのモジュールを読むプログラム。
    fn all_stdlib() -> Vec<Snapshot> {
        let mut main = String::new();
        for source in crate::prelude::STDLIB
            .iter()
            .filter(|source| !source.prelude)
        {
            let unofficial = if source.unofficial { "Unofficial." } else { "" };
            main.push_str(&format!(
                "import Benitoite.{unofficial}{}\n",
                source.path.join(".")
            ));
        }
        main.push_str("function main() -> Unit\n  ()\nend function\n");
        let (spec, fs) =
            memory_entry_with_form(&[("main.bnt", main.as_bytes())], EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        assert!(
            result.program.is_some(),
            "{main}{:?}",
            result
                .diagnostics
                .iter()
                .map(|d| (d.code, d.message.clone()))
                .collect::<Vec<_>>()
        );
        vec![Snapshot::new(Some("main.bnt".to_owned()), result)]
    }

    #[test]
    fn every_standard_library_name_resolves_back_to_its_declaration() {
        let snapshots = all_stdlib();
        let resolved = &snapshots[0].result.program.as_ref().unwrap().resolved;
        let mut names = std::collections::BTreeMap::new();
        let mut checked = 0;
        for (binding, _) in resolved.bindings.iter() {
            let Some(candidate) = binding_candidate(&snapshots, 0, binding) else {
                continue;
            };
            if !candidate.key.starts_with("stdlib:") {
                continue;
            }
            let Some(name) = symbol_name(&snapshots, &candidate) else {
                continue;
            };
            let key = declaration_key(&snapshots, &candidate);
            let segments: Vec<String> = name.qualified.split('.').map(str::to_owned).collect();
            match resolve_name(&snapshots, &segments) {
                NameResolution::Found(found) => {
                    assert_eq!(
                        declaration_key(&snapshots, &found),
                        key,
                        "{}",
                        name.qualified
                    );
                }
                other @ (NameResolution::NotFound | NameResolution::Ambiguous(_)) => {
                    panic!("{}: {other:?}", name.qualified)
                }
            }
            checked += 1;
            names.insert(name.qualified.clone(), name.module.clone());
        }
        assert!(checked > 100, "{checked}");
        for (qualified, module) in [
            ("Benitoite.Pair", "Benitoite.Pair"),
            ("Benitoite.Triple", "Benitoite.Triple"),
            ("Benitoite.Option.Some", "Benitoite.Option"),
            ("Benitoite.Result.Ok", "Benitoite.Result"),
            ("Benitoite.Unofficial.Log.emit", "Benitoite.Unofficial.Log"),
            (
                "Benitoite.Unofficial.Failure.raise",
                "Benitoite.Unofficial.Failure",
            ),
            ("Benitoite.Unit", "Benitoite"),
        ] {
            assert_eq!(
                names.get(qualified),
                Some(&Some(module.to_owned())),
                "{qualified}"
            );
        }
    }

    // 読んだモジュールの宣言の欄（記号から作るもの）と、読まなかったモジュールの宣言の欄（埋め込みのソース
    // から作るもの）の比べる部分: 名前、修飾名、モジュール、種類、公開の水準、`@opaque`、名前の位置の行と列、
    // 説明、シグネチャ。
    type Fields = (
        String,
        String,
        Option<String>,
        &'static str,
        &'static str,
        bool,
        Option<(u32, u32, u32, u32)>,
        Option<String>,
        Option<String>,
    );

    #[test]
    fn source_members_agree_with_the_checked_members_of_every_unread_module() {
        use crate::ide::doc::{module_members, modules, source_members};
        use crate::ide::query::symbol;
        let snapshots = all_stdlib();
        let read = modules(&snapshots);
        let unread = modules(&[]);
        let mut compared = 0;
        for module in unread.iter().filter(|module| module.read_only) {
            let Some(checked) = read.iter().find(|other| other.name == module.name) else {
                panic!("{}", module.name);
            };
            assert!(checked.snapshot.is_some(), "{}", module.name);
            let expected: Vec<Fields> = module_members(&snapshots, checked)
                .iter()
                .filter_map(|candidate| symbol(&snapshots, candidate))
                .map(|found| {
                    let location = found.span.map(|span| {
                        let source = snapshots[found.snapshot]
                            .result
                            .sources
                            .get(span.file)
                            .unwrap();
                        let (start, end) = (source.line_col(span.start), source.line_col(span.end));
                        (start.line, start.column, end.line, end.column)
                    });
                    (
                        found.name,
                        found.names.qualified,
                        found.names.module,
                        found.kind,
                        found.visibility.as_str(),
                        found.opaque,
                        location,
                        found.doc,
                        found.signature,
                    )
                })
                .collect();
            let actual: Vec<Fields> = source_members(module)
                .into_iter()
                .map(|member| {
                    (
                        member.name,
                        member.names.qualified,
                        member.names.module,
                        member.kind,
                        member.visibility.as_str(),
                        member.opaque,
                        member
                            .location
                            .map(|(start, end)| (start.line, start.column, end.line, end.column)),
                        member.doc,
                        member.signature,
                    )
                })
                .collect();
            assert_eq!(actual, expected, "{}", module.name);
            compared += expected.len();
        }
        assert!(compared > 100, "{compared}");
    }

    #[test]
    fn unread_declarations_are_found_by_the_names_of_the_name_form() {
        use crate::ide::doc::{modules, source_declaration};
        let unread = modules(&[]);
        let found = |written: &str| -> Vec<String> {
            source_declaration(&unread, written)
                .into_iter()
                .map(|member| member.names.qualified)
                .collect()
        };
        let compile = vec!["Benitoite.Unofficial.Regex.compile".to_owned()];
        assert_eq!(found("Benitoite.Unofficial.Regex.compile"), compile);
        assert_eq!(found("Regex.compile"), compile);
        // 非公式のモジュールは `Unofficial` を付けない名前で読めない
        assert_eq!(found("Benitoite.Regex.compile"), Vec::<String>::new());
        assert_eq!(found("Unofficial.Regex.compile"), Vec::<String>::new());
        assert_eq!(
            found("Benitoite.Unofficial.Regex.nothing"),
            Vec::<String>::new()
        );
        assert_eq!(
            found("Benitoite.Unofficial.Failure.raise"),
            vec!["Benitoite.Unofficial.Failure.raise".to_owned()]
        );
    }

    #[test]
    fn workspace_names_join_the_module_and_the_declaration() {
        let price = "public data Shape\n  Circle(Float)\nend data\n";
        let main = "import Lib.Shapes\n\nfunction main() -> Unit\n  ()\nend function\n";
        let (spec, fs) = memory_entry_with_form(
            &[
                ("main.bnt", main.as_bytes()),
                ("Lib/Shapes.bnt", price.as_bytes()),
            ],
            EntryForm::Project,
        );
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        let snapshots = vec![Snapshot::new(Some("main.bnt".to_owned()), result)];
        let mut found = Vec::new();
        for text in [
            "Lib.Shapes.Shape.Circle",
            "Lib.Shapes.Shape.isCircle",
            "main",
        ] {
            let segments: Vec<String> = text.split('.').map(str::to_owned).collect();
            let NameResolution::Found(candidate) = resolve_name(&snapshots, &segments) else {
                panic!("{text}");
            };
            let name = symbol_name(&snapshots, &candidate).unwrap();
            found.push((name.module, name.qualified));
        }
        assert_eq!(
            found,
            [
                (
                    Some("Lib.Shapes".to_owned()),
                    "Lib.Shapes.Shape.Circle".to_owned()
                ),
                (
                    Some("Lib.Shapes".to_owned()),
                    "Lib.Shapes.Shape.isCircle".to_owned()
                ),
                (None, "main".to_owned()),
            ]
        );
    }
}

mod reference_index {
    //! 参照の索引: 段ごとの参照の表、呼び出しのラベル、判定の関数、囲む宣言、展開の名前を数えないこと。

    use crate::ide::index::{Enclosing, Role};
    use crate::ide::references::ReferenceIndex;
    use crate::pipeline::{
        CheckOptions, CheckRequest, CheckResult, check_reachable_with_details, memory_entry,
    };

    fn check(source: &str) -> CheckResult {
        let (entry, fs) = memory_entry(&[("main.bnt", source.as_bytes())]);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&entry, &fs, request).0
    }

    // 束縛の名前 `name`（種類 `kind` の最初のもの）を使う所の（字面, 使い方, テストの中か）。
    fn uses(source: &str, name: &str, kind: &str) -> Vec<(String, Role, Option<bool>)> {
        let result = check(source);
        let program = result.program.as_ref().unwrap_or_else(|| {
            panic!(
                "{:?}",
                result
                    .diagnostics
                    .iter()
                    .map(|d| (d.code, d.message.clone()))
                    .collect::<Vec<_>>()
            )
        });
        let stages = result.ide.as_ref().unwrap();
        let index = stages.index.as_ref().unwrap();
        let references = ReferenceIndex::build(index, &program.resolved, Some(&program.types));
        let entry = program
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| binding.name == "main")
            .and_then(|(_, binding)| binding.span)
            .map(|span| span.file);
        // 入口のファイルの束縛を選ぶ（標準ライブラリにも同じ名前の局所の束縛がある）。モジュールの束縛は
        // 名前の位置を持たないので、入口のファイルのものが無ければ最初のものにする
        let named = |binding: &crate::resolve::Binding| {
            binding.name == name && crate::ide::symbols::kind_name(binding.kind) == kind
        };
        let (binding, _) = program
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| named(binding) && binding.span.map(|span| span.file) == entry)
            .or_else(|| {
                program
                    .resolved
                    .bindings
                    .iter()
                    .find(|(_, binding)| named(binding))
            })
            .unwrap_or_else(|| panic!("{name}"));
        references
            .uses_of(binding)
            .iter()
            .filter(|found| Some(found.span.file) == entry)
            .map(|found| {
                let start = usize::try_from(found.span.start.0).unwrap();
                let end = usize::try_from(found.span.end.0).unwrap();
                let test = match found.enclosing {
                    Some(Enclosing::Decl { test, .. }) => Some(test),
                    Some(Enclosing::Impl { .. }) => Some(false),
                    None => None,
                };
                (source[start..end].to_owned(), found.role, test)
            })
            .collect()
    }

    const SHAPES: &str = "data Shape
  Circle(Float)
  Square(Float)
end data

function area(shape: Shape, scale: Float) -> Float
  return match shape with
    case Shape.Circle(r), Shape.Square(r) -> r * scale
  end match
end function

function main() -> Unit
  bind s <- Shape.Circle(1.0)
  bind a <- area(shape: s, scale: 2.0)
  bind b <- s |> area(scale: 3.0)
  bind f <- area(shape: _, scale: 4.0)
  bind round <- Shape.isCircle(s)
  ()
end function

@test
function circlesAreCircles() -> Unit
  bind round <- Shape.isCircle(Shape.Circle(2.0))
  ()
end function
";

    #[test]
    fn qualified_names_count_every_segment() {
        let found = uses(SHAPES, "Shape", "data");
        let texts: Vec<(&str, Role)> = found
            .iter()
            .map(|(text, role, _)| (text.as_str(), *role))
            .collect();
        assert_eq!(
            texts,
            [
                ("Shape", Role::Type),
                ("Shape", Role::Type),
                ("Shape", Role::Type),
                ("Shape", Role::Type),
                ("Shape", Role::Type),
                ("Shape", Role::Type),
                ("Shape", Role::Type),
            ]
        );
    }

    #[test]
    fn labels_are_counted_for_direct_pipe_and_partial_calls() {
        let found = uses(SHAPES, "scale", "local");
        let labels: Vec<&str> = found
            .iter()
            .filter(|(_, role, _)| *role == Role::Label)
            .map(|(text, _, _)| text.as_str())
            .collect();
        assert_eq!(labels, ["scale", "scale", "scale"]);
        // 本体の中の値の使用も数える
        assert!(found.iter().any(|(_, role, _)| *role == Role::Value));
    }

    #[test]
    fn testers_and_test_functions_are_marked() {
        let found = uses(SHAPES, "isCircle", "tester");
        assert_eq!(
            found,
            [
                ("isCircle".to_owned(), Role::Tester, Some(false)),
                ("isCircle".to_owned(), Role::Tester, Some(true)),
            ]
        );
    }

    #[test]
    fn alternative_pattern_variables_are_both_counted() {
        let found = uses(SHAPES, "r", "local");
        let texts: Vec<&str> = found.iter().map(|(text, _, _)| text.as_str()).collect();
        // 二つ目の選択肢の変数と、本体の使用（一つ目の選択肢の変数は宣言）
        assert_eq!(texts, ["r", "r"]);
    }

    #[test]
    fn expansion_bindings_and_import_declarations_are_not_counted() {
        let source = "import Benitoite.StringBuilder as SB

function main() -> Unit uses State
  bind b: SB <- SB.new()
  SB.append(builder: b, text: \"x\")
  bind here <- SourceLocation.here()
  ()
end function
";
        let found = uses(source, "SB", "module");
        let texts: Vec<(&str, Role)> = found
            .iter()
            .map(|(text, role, _)| (text.as_str(), *role))
            .collect();
        assert_eq!(texts.len(), 3, "{texts:?}");
        assert!(texts.iter().all(|(text, _)| *text == "SB"));
        // 展開の後の `Location` への参照は、`here()` の呼び出しのノードに付くので数えない
        let location = uses(source, "Location", "record");
        assert!(location.is_empty(), "{location:?}");
    }

    #[test]
    fn builder_locals_and_imports_without_an_alias_are_counted() {
        let source = "import Benitoite.StringBuilder

function main() -> Unit uses State
  bind b: StringBuilder <- StringBuilder.new()
  StringBuilder.append(builder: b, text: \"x\")
  ()
end function
";
        let module: Vec<(String, Role)> = uses(source, "StringBuilder", "module")
            .into_iter()
            .map(|(text, role, _)| (text, role))
            .collect();
        assert_eq!(
            module,
            [
                ("StringBuilder".to_owned(), Role::Type),
                ("StringBuilder".to_owned(), Role::Value),
                ("StringBuilder".to_owned(), Role::Value),
            ]
        );
        let local: Vec<(String, Role)> = uses(source, "b", "local")
            .into_iter()
            .map(|(text, role, _)| (text, role))
            .collect();
        assert_eq!(local, [("b".to_owned(), Role::Value)]);
    }

    const METHODS: &str = "trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[Integer]
  function describe(value: Integer) -> String
    return \"integer\"
  end function
end implement

effect Emit
  function emit(item: Integer) -> Unit
end effect

function send() -> Unit uses Emit
  emit(item: 1)
end function

function run() -> Unit
  return handle send() with
    case emit(item) -> resume(())
  end handle
end function

function count() -> Integer
  bind total <- 1
  shadow total <- total + 1
  return total
end function

function main() -> Unit
  bind text <- Describe.describe(value: 1)
  ()
end function
";

    #[test]
    fn labels_of_trait_methods_and_effect_operations_are_counted() {
        let method: Vec<(String, Role)> = uses(METHODS, "value", "local")
            .into_iter()
            .map(|(text, role, _)| (text, role))
            .collect();
        assert_eq!(method, [("value".to_owned(), Role::Label)]);
        let operation: Vec<(String, Role)> = uses(METHODS, "item", "local")
            .into_iter()
            .map(|(text, role, _)| (text, role))
            .collect();
        assert_eq!(operation, [("item".to_owned(), Role::Label)]);
        // 型クラスのメソッドの使用と、実装の中の関数の名前
        let describe: Vec<(String, Role)> = uses(METHODS, "describe", "method")
            .into_iter()
            .map(|(text, role, _)| (text, role))
            .collect();
        assert_eq!(
            describe,
            [
                ("describe".to_owned(), Role::Implementation),
                ("describe".to_owned(), Role::Call),
            ]
        );
        // `implement` の頭の型クラスの名前と、メソッドの修飾名の途中の段（型クラスなので型として数える）
        let class: Vec<Role> = uses(METHODS, "Describe", "trait")
            .into_iter()
            .map(|(_, role, _)| role)
            .collect();
        assert_eq!(class, [Role::Implementation, Role::Type]);
    }

    #[test]
    fn shadowed_bindings_keep_their_own_uses() {
        // 最初の `total` は `shadow` の右辺でだけ使い、`return` の `total` は `shadow` の束縛を指す
        let first = uses(METHODS, "total", "local");
        assert_eq!(first.len(), 1, "{first:?}");
        assert_eq!(first[0].1, Role::Value);
    }
}

mod merged_references {
    //! 三つのプログラムが一つのモジュールを読むときの、使う所の合わせ方と、位置の形の対象の束縛。

    use crate::ide::index::Role;
    use crate::ide::position::{PositionResolution, resolve_position};
    use crate::ide::references::{merged_declaration, merged_uses, reference_counts, site_binding};
    use crate::ide::snapshot::{FileKey, Snapshot};
    use crate::ide::symbols::{NameResolution, declaration_key, resolve_name};
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    const PRICE: &str = "public function total(price: Integer) -> Integer
  return price
end function

public function twice(price: Integer) -> Integer
  return total(price: price) + total(price: price)
end function
";

    fn snapshot(entry: Option<&str>, files: &[(&str, &str)]) -> Snapshot {
        let bytes: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&bytes, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        let result = check_reachable_with_details(&spec, &fs, request).0;
        Snapshot::new(entry.map(str::to_owned), result)
    }

    fn workspace() -> Vec<Snapshot> {
        let main = "import Lib.Price

function main() -> Unit
  bind x <- Price.total(price: 1)
  ()
end function
";
        let report = "import Lib.Price as P

function report() -> Integer
  return P.total(price: 2)
end function
";
        vec![
            snapshot(
                Some("main.bnt"),
                &[("main.bnt", main), ("Lib/Price.bnt", PRICE)],
            ),
            snapshot(
                Some("report.bnt"),
                &[("report.bnt", report), ("Lib/Price.bnt", PRICE)],
            ),
            snapshot(
                None,
                &[
                    ("\0workspace", "import Lib.Price as M1\n"),
                    ("Lib/Price.bnt", PRICE),
                ],
            ),
        ]
    }

    fn plain(key: &FileKey) -> &str {
        match key {
            FileKey::Plain(text) => text,
            FileKey::Dependency(_) => "dependency",
        }
    }

    #[test]
    fn uses_read_by_several_programs_are_listed_once_with_their_entries() {
        let snapshots = workspace();
        let NameResolution::Found(candidate) = resolve_name(
            &snapshots,
            &["Lib".to_owned(), "Price".to_owned(), "total".to_owned()],
        ) else {
            panic!("Lib.Price.total");
        };
        let key = declaration_key(&snapshots, &candidate).unwrap();
        let uses = merged_uses(&snapshots, &key);
        let found: Vec<(&str, Role, Option<&str>, Vec<usize>)> = uses
            .iter()
            .map(|found| {
                (
                    plain(&found.file),
                    found.role,
                    found.enclosing.as_deref(),
                    found.entries.clone(),
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                (
                    "Lib/Price.bnt",
                    Role::Call,
                    Some("Lib.Price.twice"),
                    vec![0, 1, 2]
                ),
                (
                    "Lib/Price.bnt",
                    Role::Call,
                    Some("Lib.Price.twice"),
                    vec![0, 1, 2]
                ),
                ("main.bnt", Role::Call, Some("main"), vec![0]),
                ("report.bnt", Role::Call, Some("report"), vec![1]),
            ]
        );
        // 同じ所を二度数えない
        let mut places: Vec<(&str, u32)> = uses
            .iter()
            .map(|found| (plain(&found.file), found.start))
            .collect();
        places.dedup();
        assert_eq!(places.len(), uses.len());
    }

    #[test]
    fn positions_on_middle_segments_and_labels_find_their_bindings() {
        let snapshots = workspace();
        let snapshot = &snapshots[0];
        let stages = snapshot.result.ide.as_ref().unwrap();
        let index = stages.index.as_ref().unwrap();
        let program = snapshot.result.program.as_ref().unwrap();
        let name = |line: u32, column: u32| {
            let PositionResolution::Name { site, binding } =
                resolve_position(snapshot, "main.bnt", line, Some(column))
            else {
                panic!("{line}:{column}");
            };
            let binding = site_binding(
                index,
                &program.resolved,
                Some(&program.types),
                &site,
                binding,
            )
            .unwrap_or_else(|| panic!("{line}:{column}"));
            let found = program.resolved.bindings.get(binding).unwrap();
            (
                found.name.clone(),
                crate::ide::symbols::kind_name(found.kind),
            )
        };
        // `Price.total(price: 1)` の `Price`・`total`・`price`
        assert_eq!(name(4, 13), ("Price".to_owned(), "module"));
        assert_eq!(name(4, 19), ("total".to_owned(), "function"));
        assert_eq!(name(4, 25), ("price".to_owned(), "local"));
    }

    fn found(snapshots: &[Snapshot], name: &str) -> crate::ide::symbols::DeclKey {
        let segments: Vec<String> = name.split('.').map(str::to_owned).collect();
        let NameResolution::Found(candidate) = resolve_name(snapshots, &segments) else {
            panic!("{name}");
        };
        declaration_key(snapshots, &candidate).unwrap()
    }

    #[test]
    fn reference_counts_agree_with_the_merged_uses_of_every_declaration() {
        let snapshots = workspace();
        let counts = reference_counts(&snapshots);
        assert_eq!(counts.get(&found(&snapshots, "Lib.Price.total")), Some(&4));
        assert!(!counts.contains_key(&found(&snapshots, "Lib.Price.twice")));
        for (key, count) in &counts {
            assert_eq!(merged_uses(&snapshots, key).len(), *count, "{key:?}");
        }
    }

    const AREAS: &str = "trait Area[T]
  function area(x: T) -> Integer
end trait

data Sq
  Sq(Integer)
end data

data Tri
  Tri(Integer)
end data

implement Area[Sq]
  function area(x: Sq) -> Integer
    return match x with
      case Sq(n) -> twice(n: n)
    end match
  end function
end implement

implement Area[Tri]
  function area(x: Tri) -> Integer
    return match x with
      case Tri(n) -> twice(n: n)
    end match
  end function
end implement

function twice(n: Integer) -> Integer
  bind m <- n
  return m + m
end function
";

    #[test]
    fn uses_in_two_implementations_are_named_by_the_class_and_the_type() {
        let snapshots = vec![snapshot(Some("main.bnt"), &[("main.bnt", AREAS)])];
        let uses = merged_uses(&snapshots, &found(&snapshots, "twice"));
        let names: Vec<Option<&str>> = uses
            .iter()
            .map(|found| found.enclosing.as_deref())
            .collect();
        assert_eq!(names, [Some("Area[Sq].area"), Some("Area[Tri].area")]);
        // 二つの実装の同じ名前の関数は、囲む宣言の位置で分かれる
        assert_ne!(uses[0].enclosing_start, uses[1].enclosing_start);
    }

    #[test]
    fn declarations_have_their_enclosing_declaration_and_entries() {
        let snapshots = workspace();
        let top = merged_declaration(&snapshots, &found(&snapshots, "Lib.Price.total")).unwrap();
        assert_eq!(top.enclosing, None);
        assert_eq!(top.entries, [0, 1, 2]);
        let areas = vec![snapshot(Some("main.bnt"), &[("main.bnt", AREAS)])];
        let stages = areas[0].result.ide.as_ref().unwrap();
        let index = stages.index.as_ref().unwrap();
        let program = areas[0].result.program.as_ref().unwrap();
        // `bind m <- n` の `m`
        let PositionResolution::Name { site, binding } =
            resolve_position(&areas[0], "main.bnt", 30, Some(8))
        else {
            panic!("m");
        };
        let binding = site_binding(
            index,
            &program.resolved,
            Some(&program.types),
            &site,
            binding,
        )
        .unwrap();
        let candidate = crate::ide::symbols::binding_candidate(&areas, 0, binding).unwrap();
        let key = declaration_key(&areas, &candidate).unwrap();
        let local = merged_declaration(&areas, &key).unwrap();
        assert_eq!(local.enclosing.as_deref(), Some("twice"));
        assert_eq!(local.entries, [0]);
    }

    #[test]
    fn testers_in_refinement_predicates_are_testers() {
        let source = "data Shape
  Circle(Float)
  Square(Float)
end data

function round(s: Shape) -> refinement(b: Boolean) where b = Shape.isCircle(s)
  return Shape.isCircle(s)
end function
";
        let snapshots = vec![snapshot(Some("main.bnt"), &[("main.bnt", source)])];
        let roles: Vec<Role> = merged_uses(&snapshots, &found(&snapshots, "Shape.Circle"))
            .iter()
            .map(|found| found.role)
            .collect();
        assert_eq!(roles, [Role::Tester, Role::Tester]);
    }
}

mod declarations {
    //! 宣言の取り出し（`doc` と同梱の Skill の文書の生成が共有する）とグロブの照合。

    use crate::base::{FileId, IdGen, SourceKind};
    use crate::ide::declaration::{declaration_head, first_sentence, signature_at};
    use crate::ide::doc::glob_match;

    fn parsed(source: &str) -> crate::syntax::ast::Module {
        let bytes = source.as_bytes();
        let lexed = crate::syntax::lexer::lex(FileId(0), bytes);
        crate::syntax::parser::parse(
            FileId(0),
            SourceKind::Prelude,
            bytes,
            crate::syntax::newline::resolve_newlines(lexed.tokens),
            lexed.comments,
            lexed.pending,
            &mut IdGen::new(),
        )
        .module
    }

    const SOURCE: &str = "/// Shown.
@opaque
public data Secret
  Secret(Integer)
end data

public(package) function inner(x: Integer) -> Integer uses State
  return x
end function

function local(x: Integer) -> Integer
  return x
end function

public trait Show[T]
  function show(value: T) -> String
end trait
";

    #[test]
    fn heads_start_at_public_or_the_declaration_and_keep_the_type_attributes() {
        let module = parsed(SOURCE);
        let heads: Vec<Option<String>> = module
            .decls
            .iter()
            .map(|decl| declaration_head(SOURCE, decl))
            .collect();
        assert_eq!(
            heads,
            [
                Some("@opaque\npublic data Secret\n  Secret(Integer)\nend data".to_owned()),
                Some("public(package) function inner(x: Integer) -> Integer uses State".to_owned()),
                Some("function local(x: Integer) -> Integer".to_owned()),
                Some(
                    "public trait Show[T]\n  function show(value: T) -> String\nend trait"
                        .to_owned()
                ),
            ]
        );
    }

    #[test]
    fn members_have_their_own_signatures() {
        let module = parsed(SOURCE);
        let asts = [module];
        let span_of = |text: &str, nth: usize| {
            let start = SOURCE.match_indices(text).nth(nth).unwrap().0;
            crate::base::Span {
                file: FileId(0),
                start: crate::base::BytePos(u32::try_from(start).unwrap()),
                end: crate::base::BytePos(u32::try_from(start + text.len()).unwrap()),
            }
        };
        assert_eq!(
            signature_at(&asts, SOURCE, span_of("Secret", 1)).as_deref(),
            Some("Secret(Integer)")
        );
        assert_eq!(
            signature_at(&asts, SOURCE, span_of("show", 0)).as_deref(),
            Some("function show(value: T) -> String")
        );
        // 引数の名前は宣言の頭を持たない
        assert_eq!(signature_at(&asts, SOURCE, span_of("x", 0)), None);
    }

    #[test]
    fn first_sentences_do_not_escape_table_bars() {
        assert_eq!(
            first_sentence("Pipes `a | b` work. More."),
            "Pipes `a | b` work."
        );
        assert_eq!(first_sentence("a | b"), "a | b");
    }

    #[test]
    fn globs_match_any_characters_including_dots() {
        assert!(glob_match("*total*", "Lib.Price.total"));
        assert!(glob_match("String.*replace*", "String.replaceAll"));
        assert!(!glob_match("String.*replace*", "Benitoite.String.replace"));
        assert!(glob_match("Lib.*", "Lib.Price.total"));
        assert!(!glob_match("ab*b", "ab"));
        assert!(glob_match("*", ""));
        assert!(glob_match("exact", "exact"));
        assert!(!glob_match("exact", "exactly"));
    }
}

#[test]
fn rename_edits_rewrite_and_map_positions_back() {
    use super::rename::{Edit, FileEdits};
    let file = FileEdits {
        key: "main.bnt".to_owned(),
        source: b"bind rate <- rate + 1 // rate".to_vec(),
        edits: vec![
            Edit {
                start: 5,
                end: 9,
                before: "rate".to_owned(),
                after: "taxRate".to_owned(),
            },
            Edit {
                start: 13,
                end: 17,
                before: "rate".to_owned(),
                after: "r".to_owned(),
            },
        ],
    };
    assert_eq!(file.rewritten(), b"bind taxRate <- r + 1 // rate".to_vec());
    // 編集の前の位置は変わらず、編集の名前の始まりと終わりは前の名前の始まりと終わりに、後ろは長さの差だけ戻る
    assert_eq!(file.back(0), 0);
    assert_eq!(file.back(5), 5);
    assert_eq!(file.back(8), 5);
    assert_eq!(file.back(12), 9);
    assert_eq!(file.back(16), 13);
    assert_eq!(file.back(17), 17);
    assert_eq!(file.back(14), 11);
    assert_eq!(file.back(18), 18);
    assert_eq!(file.back(25), 25);
}

#[test]
fn rename_mentions_skip_escapes_in_literals() {
    use super::rename::blank_escapes;
    // `\n`・`\t`・`\u{6E}` は語に数えない。エスケープの外の `n` は残る
    assert_eq!(blank_escapes(br"n:\n${n}\t"), b"n:  ${n}  ".to_vec());
    assert_eq!(blank_escapes(br"\u{6E}n"), b"      n".to_vec());
    assert_eq!(blank_escapes(br"\\n"), b"  n".to_vec());
    assert_eq!(blank_escapes(br"tail\"), b"tail ".to_vec());
}

mod partial_effects {
    //! 部分適用の固定の引数のエフェクトの出どころ（パイプの右辺、すぐに呼ぶ形、名前に束縛した形、呼ぶ式の型が
    //! 後で決まる形）。

    use crate::ide::effects::{EffectsTarget, OriginNode, effects};
    use crate::ide::snapshot::Snapshot;
    use crate::ide::symbols::{NameResolution, resolve_name};
    use crate::modules::EntryForm;
    use crate::pipeline::{
        CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
    };

    const SOURCE: &str = "import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.Console

effect Num
  function num() -> Integer
end effect

effect Say
  function say(value: Integer, extra: Integer) -> Unit
end effect

function counted() -> Integer uses Console.Write
  Console.writeLine(\"count\")
  return 1
end function

function add(x: Integer, y: Integer) -> Integer
  return x + y
end function

function shown(n: Integer, extra: Integer) -> Integer uses Console.Write
  Console.writeLine(\"${n} ${extra}\")
  return n
end function

function make(n: Integer) -> (function(value: Integer, extra: Integer) -> Unit uses Console.Write)
  return lambda(value: Integer, extra: Integer) -> Unit uses Console.Write
    return Console.writeLine(\"${n} ${value} ${extra}\")
  end lambda
end function

function checked(value: Integer, extra: Integer) -> Unit uses Failure.Fail[String]
  if value > extra then
    Failure.raise(\"too large\")
  end if
end function

function limit() -> Integer uses Failure.Fail[String]
  return Failure.raise(\"no limit\")
end function

function named() -> Integer uses Console.Write
  bind h <- add(x: _, y: counted())
  return h(1)
end function

function latePipe() -> Unit uses Console.Write, Num
  1 |> make(n: 1)(value: _, extra: num())
end function

function lateBind() -> Unit uses Console.Write, Num
  bind h <- make(n: 1)(value: _, extra: num())
  h(1)
end function

function spin(x: Integer, extra: Integer) -> Unit uses Console.Write, Num
  if x > 0 then
    x - 1 |> spin(x: _, extra: num())
  end if
  Console.writeLine(\"spin\")
end function

function later() -> Unit uses Say, Num
  1 |> say(extra: num(), value: _)
end function

function parenthesized() -> Unit uses Say, Num
  1 |> (say(value: _, extra: num()))
end function

function nested() -> Unit uses Say, Num, Console.Write
  1 |> say(value: _, extra: 2 |> shown(n: _, extra: num()))
end function

function immediate() -> Unit uses Say, Num
  say(value: _, extra: num())(1)
end function

function failures() -> Unit uses Failure.Fail[String]
  1 |> checked(value: _, extra: limit())
end function

function code() -> Integer uses Failure.Fail[Integer]
  return Failure.raise(7)
end function

function caught() -> Unit uses Failure.Fail[String]
  1 |> checked(value: _, extra: handle code() with
    case Failure.raise(error) -> error
  end handle)
end function

function apply[effect E](value: Integer, f: function(value: Integer) -> Unit uses E) -> Unit uses E
  f(value)
end function

function twice[effect E](f: function() -> Integer uses E) -> Integer uses E
  bind a <- f()
  return a + f()
end function

function sayIt(value: Integer) -> Unit uses Console.Write
  Console.writeLine(\"${value}\")
end function

function sayNum() -> Integer uses Num
  return num()
end function

function applied() -> Unit uses Console.Write
  1 |> apply(value: _, f: sayIt)
end function

function inner() -> Unit uses Say, Num
  1 |> say(value: _, extra: twice(f: sayNum))
end function

function passed() -> Unit uses Say, Num
  apply(value: 1, f: say(value: _, extra: num()))
end function

effect Log
  function log() -> Unit
end effect

function makeLogged(n: Integer) -> (function(value: Integer, extra: Integer) -> Unit uses Console.Write) uses Log
  log()
  return make(n: n)
end function

function lateLogged() -> Unit uses Console.Write, Num, Log
  1 |> makeLogged(n: 1)(value: _, extra: num())
end function

function lateIf(flag: Boolean) -> Unit uses Console.Write, Num
  bind h <- if flag then
    lambda(value: Integer) -> Unit uses Console.Write, Num
      return Console.writeLine(\"${value}\")
    end lambda
  else
    make(n: 1)(value: _, extra: num())
  end if
  h(1)
end function
";

    fn check(source: &str) -> crate::pipeline::CheckResult {
        let (spec, fs) =
            memory_entry_with_form(&[("main.bnt", source.as_bytes())], EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&spec, &fs, request).0
    }

    fn program() -> Snapshot {
        let result = check(SOURCE);
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        Snapshot::new(Some("main.bnt".to_owned()), result)
    }

    // 関数 `name` の出どころを、「エフェクト 種類 節の位置の字句の最初の行」で並べ、捕まえた節には `handled` を
    // 添える（辿った子は字下げして続ける）。
    fn origins(snapshot: &Snapshot, name: &str, depth: u32) -> Vec<String> {
        let snapshots = std::slice::from_ref(snapshot);
        let NameResolution::Found(candidate) = resolve_name(snapshots, &[name.to_owned()]) else {
            panic!("{name} is not found");
        };
        let found = effects(snapshots, &EffectsTarget::Function(candidate), depth, None).unwrap();
        let mut out = Vec::new();
        for entry in found.effects.unwrap() {
            for node in &entry.origins {
                push(&entry.effect, node, 0, &mut out);
            }
        }
        out
    }

    fn push(effect: &str, node: &OriginNode, level: usize, out: &mut Vec<String>) {
        let start = usize::try_from(node.span.start.0).unwrap();
        let end = usize::try_from(node.span.end.0).unwrap();
        let text = SOURCE[start..end].lines().next().unwrap_or("");
        let handled = if node.handled_by.is_some() {
            " handled"
        } else {
            ""
        };
        out.push(format!(
            "{}{effect} {:?} {text}{handled}",
            "  ".repeat(level),
            node.kind,
        ));
        for child in node.children.iter().flatten() {
            push(effect, child, level + 1, out);
        }
    }

    #[test]
    fn a_partial_application_bound_to_a_name_is_reported_where_it_is_called() {
        let snapshot = program();
        assert_eq!(origins(&snapshot, "named", 1), ["Console.Write Call h(1)"]);
        // 呼ぶ式の型が後で決まる部分適用も、束縛の右辺に節を出さない
        assert_eq!(
            origins(&snapshot, "lateBind", 1),
            ["Console.Write Call h(1)", "Num Call h(1)"]
        );
    }

    #[test]
    fn fixed_arguments_of_a_late_partial_application_on_a_pipe_are_reported_once() {
        let snapshot = program();
        assert_eq!(
            origins(&snapshot, "latePipe", 1),
            [
                "Console.Write Call 1 |> make(n: 1)(value: _, extra: num())",
                "Num Operation num()",
            ]
        );
    }

    #[test]
    fn a_recursive_body_call_keeps_its_fixed_argument_apart() {
        let snapshot = program();
        assert_eq!(
            origins(&snapshot, "spin", 2),
            [
                "Console.Write Recursive x - 1 |> spin(x: _, extra: num())",
                "Console.Write Operation Console.writeLine(\"spin\")",
                "Num Recursive x - 1 |> spin(x: _, extra: num())",
                "Num Operation num()",
            ]
        );
    }

    #[test]
    fn fixed_arguments_are_apart_in_other_shapes_of_the_partial_application() {
        let snapshot = program();
        // 穴が先頭でない部分適用
        assert_eq!(
            origins(&snapshot, "later", 1),
            [
                "Num Operation num()",
                "Say Operation 1 |> say(extra: num(), value: _)",
            ]
        );
        // 括弧で囲んだ右辺
        assert_eq!(
            origins(&snapshot, "parenthesized", 1),
            [
                "Num Operation num()",
                "Say Operation 1 |> (say(value: _, extra: num()))",
            ]
        );
        // 固定の引数の中のパイプの部分適用
        assert_eq!(
            origins(&snapshot, "nested", 1),
            [
                "Console.Write Call 2 |> shown(n: _, extra: num())",
                "Num Operation num()",
                "Say Operation 1 |> say(value: _, extra: 2 |> shown(n: _, extra: num()))",
            ]
        );
        // 部分適用をすぐに呼ぶ式。呼ぶ式が名前でないので、本体の呼び出しは関数の値の呼び出しの節になる
        assert_eq!(
            origins(&snapshot, "immediate", 1),
            [
                "Num Operation num()",
                "Say Call say(value: _, extra: num())(1)",
            ]
        );
    }

    #[test]
    fn failures_of_the_body_call_and_of_a_fixed_argument_are_apart() {
        let snapshot = program();
        assert_eq!(
            origins(&snapshot, "failures", 1),
            [
                "Failure.Fail[String] Call 1 |> checked(value: _, extra: limit())",
                "Failure.Fail[String] Call limit()",
            ]
        );
        // 固定の引数の中の `handle` が受け止めた `Failure.Fail[Integer]` は、本体の呼び出しの
        // `Failure.Fail[String]` と分かれ、外へ出ない
        assert_eq!(
            origins(&snapshot, "caught", 1),
            [
                "Failure.Fail[Integer] Call code() handled",
                "Failure.Fail[String] Call 1 |> checked(value: _, extra: handle code() with",
            ]
        );
        // 失敗の型が違う固定の引数を受け止めないと、宣言が一つの失敗の型だけでも、部分適用のラムダの潜在の
        // エフェクトが二つの失敗の型を持つので、検査が部分適用の位置で断る
        let other = format!(
            "{SOURCE}\nfunction mixed() -> Unit uses Failure.Fail[String]\n  1 |> checked(value: _, extra: code())\nend function\n"
        );
        let rejected = check(&other);
        let partial = "checked(value: _, extra: code())";
        assert!(
            rejected.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == Some(crate::diag::DiagCode::E0514)
                    && diagnostic.primary.as_ref().is_some_and(|label| {
                        let start = usize::try_from(label.span.start.0).unwrap();
                        let end = usize::try_from(label.span.end.0).unwrap();
                        other.get(start..end) == Some(partial)
                    })
            }),
            "{:?}",
            rejected.diagnostics
        );
    }

    #[test]
    fn instantiations_inside_a_partial_application_are_kept() {
        let snapshot = program();
        // 本体の呼び出しのエフェクト変数を、固定の引数の関数の値が決める
        assert_eq!(
            origins(&snapshot, "applied", 1),
            ["Console.Write Instantiation sayIt"]
        );
        // 固定の引数の中の呼び出しのエフェクト変数を、その引数が決める
        assert_eq!(
            origins(&snapshot, "inner", 1),
            [
                "Num Instantiation sayNum",
                "Say Operation 1 |> say(value: _, extra: twice(f: sayNum))",
            ]
        );
        // 引数に渡した部分適用は、その引数の具体化の節にまとめる
        assert_eq!(
            origins(&snapshot, "passed", 1),
            [
                "Num Instantiation say(value: _, extra: num())",
                "Say Instantiation say(value: _, extra: num())",
            ]
        );
    }

    #[test]
    fn a_late_partial_application_whose_callee_has_effects_keeps_them_at_the_callee() {
        let snapshot = program();
        assert_eq!(
            origins(&snapshot, "lateLogged", 1),
            [
                "Console.Write Call 1 |> makeLogged(n: 1)(value: _, extra: num())",
                "Log Call makeLogged(n: 1)",
                "Num Operation num()",
            ]
        );
        // `if` の分岐にラムダと後で決まる部分適用を並べて名前に束縛しても、`h(1)` の節だけになる
        assert_eq!(
            origins(&snapshot, "lateIf", 1),
            ["Console.Write Call h(1)", "Num Call h(1)"]
        );
    }
}
