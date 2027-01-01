//! パターンの位置に置いた定数の文字列の値の評価と、内部の述語・義務への流れを確かめる。
//! 利用者の面の `String.matches` はまだ無いので、試験の中だけで標準の名前を付けた
//! 関数を型の述語に置き、`regexMatch`・`regexPattern` を含む原子まで下ろす。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::diag::DiagCode as C;
use crate::diag::Diagnostic;
use crate::modules::LoadOutput;
use crate::resolve::ResolveOutput;
use crate::resolve::test_support::resolve_files;
use crate::string_pattern::{DEPTH_LIMIT, ParseErrorReason, SIZE_LIMIT, parse};
use crate::syntax::ast::{Expr, Item};
use crate::typeck::consts::{PatternString, pattern_string};
use crate::typeck::decls::Decls;
use crate::typeck::test_support::check_files;
use crate::typeck::typecheck;

fn typecheck_files(files: &[(&str, &str)]) -> (LoadOutput, ResolveOutput, Vec<Diagnostic>) {
    let (load, out, _) = resolve_files(files);
    assert!(
        load.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        load.diagnostics
    );
    assert!(
        out.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        out.diagnostics
    );
    let (_, diagnostics) = typecheck(&load.modules, &load.asts, &load.sources, &out, false);
    (load, out, diagnostics)
}

fn evaluate_constant(files: &[(&str, &str)], name: &str) -> String {
    match constant_pattern(files, name) {
        PatternString::Known { value, .. } => value,
        PatternString::Unknown => panic!("{name}: 定数式として評価できない"),
        PatternString::BudgetExceeded => panic!("{name}: 値の評価の上限を超えた"),
        PatternString::Invalid => panic!("{name}: 定数式の評価が失敗した"),
    }
}

fn constant_pattern(files: &[(&str, &str)], name: &str) -> PatternString {
    let (load, out, _, diagnostics) = check_files(files, false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let decls = Decls::new(&load.modules, &load.asts, &load.sources, &out);
    pattern_string(&decls, find_constant(&load, name))
}

fn find_constant<'a>(load: &'a LoadOutput, name: &str) -> &'a Expr {
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|top| match &top.item {
            Item::Const(c) if c.name.text == name => Some(&c.value),
            Item::Fn(_)
            | Item::Const(_)
            | Item::Data(_)
            | Item::Alias(_)
            | Item::ExternalType(_)
            | Item::Record(_)
            | Item::Trait(_)
            | Item::Effect(_)
            | Item::Impl(_)
            | Item::Error(_) => None,
        })
        .unwrap_or_else(|| panic!("定数 {name} が無い"))
}

fn pattern_outcome(result: PatternString) -> Result<String, &'static str> {
    match result {
        PatternString::Known { value, .. } => Ok(value),
        PatternString::Unknown => Err("unknown"),
        PatternString::BudgetExceeded => Err("budget"),
        PatternString::Invalid => Err("invalid"),
    }
}

fn closed_pattern_value(value: &str) -> bool {
    use crate::proof::steps::{NoRecord, Phase, with_meter};
    let pattern =
        crate::types::refine::regex_pattern_app(crate::types::refine::Term::String(value.into()));
    let predicate = crate::types::refine::Pred::Compare {
        sort: crate::types::refine::Sort::Boolean,
        op: crate::types::refine::Comparison::Eq,
        left: pattern,
        right: crate::types::refine::Term::Boolean(true),
    };
    with_meter(u64::MAX, NoRecord, |meter| {
        crate::proof::closed::closed_true(&predicate, Phase::Search, meter)
    })
    .0
    .unwrap()
}

#[test]
fn closed_regex_match_evaluates_constant_pattern_values() {
    use crate::proof::steps::{NoRecord, Phase, with_meter};
    use crate::types::refine::{Comparison, Pred, Sort, Term, regex_match_app};
    let predicate = |text: &str, pattern: &str| Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: regex_match_app(Term::String(text.into()), Term::String(pattern.into())),
        right: Term::Boolean(true),
    };
    let evaluate = |pred: &Pred| {
        with_meter(u64::MAX, NoRecord, |meter| {
            crate::proof::closed::eval_pred(pred, Phase::Search, meter)
        })
        .0
        .unwrap()
    };
    assert_eq!(evaluate(&predicate("123", "[0-9]+")), Some(true));
    assert_eq!(evaluate(&predicate("abc", "[0-9]+")), Some(false));
    assert_eq!(evaluate(&predicate("v12", "v[0-9]+")), Some(true));
    assert_eq!(evaluate(&predicate("123", "[")), Some(false));
}

#[test]
fn constant_pattern_values_are_evaluated_from_source() {
    let source = String::from(
        r#"const digits: String = "[0-9]+"
const date: String = digits + "-" + digits
const tagged: String = "v${digits}"
const empty: String = ""
const emoji: String = "😀"
const escaped: String = "\n\t\\\"\$"
const multiline: String = """
    line1
      line2
    """
const year: Integer = 4
const flag: Boolean = true
const letter: Character = 'あ'
const numeric: String = "[0-9]{${year}}"
const scalar: String = "${flag}-${letter}"
const nested: String = date + ":" + tagged
type One = refinement(v: String) where v = "x"
const annotated: One = "x"
"#,
    );
    let files = [("main.bnt", source.as_str())];
    assert_eq!(evaluate_constant(&files, "digits"), "[0-9]+");
    assert_eq!(evaluate_constant(&files, "date"), "[0-9]+-[0-9]+");
    assert_eq!(evaluate_constant(&files, "tagged"), "v[0-9]+");
    assert_eq!(evaluate_constant(&files, "empty"), "");
    assert_eq!(evaluate_constant(&files, "emoji"), "😀");
    assert_eq!(evaluate_constant(&files, "escaped"), "\n\t\\\"$");
    assert_eq!(evaluate_constant(&files, "multiline"), "line1\n  line2\n");
    assert_eq!(evaluate_constant(&files, "numeric"), "[0-9]{4}");
    assert_eq!(evaluate_constant(&files, "scalar"), "true-あ");
    assert_eq!(evaluate_constant(&files, "nested"), "[0-9]+-[0-9]+:v[0-9]+");
    assert_eq!(evaluate_constant(&files, "annotated"), "x");
}

#[test]
fn constant_patterns_reach_type_predicates_and_obligations() {
    let source = String::from(
        r#"const digits: String = "[0-9]+"
const date: String = digits + "-" + digits
const tagged: String = "v${digits}"
const year: Integer = 4
const yearly: String = "[0-9]{${year}}"
const escapedPattern: String = "[0-9]+\\n"
const badDigits: String = "abc"
const badTagged: String = "x12"
const badYearly: String = "123"
type Low = refinement(s: String) where String.matches(text: s, pattern: digits)
type Date = refinement(s: String) where String.matches(text: s, pattern: date)
type Tagged = refinement(s: String) where String.matches(text: s, pattern: tagged)
type Yearly = refinement(s: String) where String.matches(text: s, pattern: yearly)
type Escaped = refinement(s: String) where String.matches(text: s, pattern: escapedPattern)
type Pattern = refinement(p: String) where String.isPattern(p)
function needLow(s: Low) -> Unit
  ()
end function
function needDate(s: Date) -> Unit
  ()
end function
function needTagged(s: Tagged) -> Unit
  ()
end function
function needYearly(s: Yearly) -> Unit
  ()
end function
function needEscaped(s: Escaped) -> Unit
  ()
end function
function needPattern(p: Pattern) -> Unit
  ()
end function
function accepted() -> Unit
  needLow(s: "123")
  needDate(s: "12-34")
  needTagged(s: "v12")
  needYearly(s: "1234")
  needEscaped(s: "12\n")
  needPattern(p: digits)
  needPattern(p: date)
  needPattern(p: tagged)
  needPattern(p: yearly)
  ()
end function
function rejectedText() -> Unit
  needLow(s: badDigits)
  needTagged(s: badTagged)
  needYearly(s: badYearly)
  ()
end function
"#,
    );
    let (_, _, diagnostics) = typecheck_files(&[("main.bnt", source.as_str())]);
    let errors = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    // 印の付いた定数の式はリテラルと同じ道を通るため、拒否の形もリテラルの
    // "abc" を渡したときと同じになる。
    assert_eq!(errors, vec![Some(C::E0474); 3], "{diagnostics:#?}");
}

#[test]
fn constant_values_flow_only_into_pattern_reading_goals() {
    let source = String::from(
        r#"const digits: String = "[0-9]+"
const text: String = "123"
const lower: String = "abc"
const badPattern: String = "["
const notPattern: String = "("
function needText(s: refinement(v: String) where String.matches(text: v, pattern: digits)) -> Unit
  ()
end function
function needPattern(p: refinement(v: String) where String.isPattern(v)) -> Unit
  ()
end function
function needChars(s: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit
  ()
end function
function needEqual(s: refinement(v: String) where v = "abc") -> Unit
  ()
end function
function returnText() -> refinement(v: String) where String.matches(text: v, pattern: digits)
  return text
end function
function bindText() -> Unit
  bind x: refinement(v: String) where String.matches(text: v, pattern: digits) <- text
  ()
end function
function accepted() -> Unit
  needText(s: text)
  needText(s: "1" + "23")
  needText(s: "1${"23"}")
  needPattern(p: digits)
  needPattern(p: "a" + "b")
  ()
end function
function rejected() -> Unit
  needPattern(p: badPattern)
  needPattern(p: notPattern)
  needChars(s: lower)
  needEqual(s: lower)
  ()
end function
"#,
    );
    let (_, _, diagnostics) = typecheck_files(&[("main.bnt", source.as_str())]);
    let errors = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    // パターンを読む目標（regexMatch・regexPattern）だけが定数の値を受け取り、
    // 誤ったパターンは E0482 になる。charactersIn と等号の目標は、これまでどおり
    // 定数の値を渡さない。
    assert_eq!(
        errors,
        vec![
            Some(C::E0482),
            Some(C::E0482),
            Some(C::E0474),
            Some(C::E0474)
        ],
        "{diagnostics:#?}"
    );
}

#[test]
fn annotated_and_imported_constants_are_available_as_patterns() {
    let helper = "public const digits: String = \"[0-9]+\"\npublic const date: String = digits + \"-\" + digits\n";
    let main = String::from(
        r#"import Helper as H
type Pattern = refinement(p: String) where String.isPattern(p)
type Low = refinement(s: String) where String.matches(text: s, pattern: H.digits)
type Date = refinement(s: String) where String.matches(text: s, pattern: H.date)
const low: Low = "123"
const lowConcat: Low = "1" + "23"
const lowInterpolated: Low = "1${"23"}"
type FromLow = refinement(s: String) where String.matches(text: s, pattern: lowConcat)
type FromInterpolated = refinement(s: String) where String.matches(text: s, pattern: lowInterpolated)
function needLow(s: Low) -> Unit
  ()
end function
function needDate(s: Date) -> Unit
  ()
end function
function needPattern(p: Pattern) -> Unit
  ()
end function
function needFromLow(s: FromLow) -> Unit
  ()
end function
function needFromInterpolated(s: FromInterpolated) -> Unit
  ()
end function
function accepted() -> Unit
  needLow(s: "123")
  needDate(s: "12-34")
  needFromLow(s: "123")
  needFromInterpolated(s: "123")
  needPattern(p: H.digits)
  needPattern(p: H.date)
  needPattern(p: low)
  ()
end function
"#,
    );
    let (_, _, diagnostics) =
        typecheck_files(&[("main.bnt", main.as_str()), ("Helper.bnt", helper)]);
    let errors = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "{diagnostics:#?}");
}

#[test]
fn cyclic_constants_are_rejected_before_pattern_evaluation() {
    let source = String::from("const a: String = b\nconst b: String = a\n");
    let (load, out, _) = {
        let (load, out, _) = resolve_files(&[("main.bnt", source.as_str())]);
        (load, out, ())
    };
    assert!(load.diagnostics.iter().all(|d| !d.is_error()));
    assert!(
        out.diagnostics.iter().any(|d| d.code == Some(C::E0437)),
        "{:?}",
        out.diagnostics
    );
}

#[test]
fn invalid_and_oversized_patterns_compute_values_but_are_not_patterns() {
    let valid_size = "a".repeat(usize::try_from(SIZE_LIMIT).unwrap());
    let oversized = "a".repeat(usize::try_from(SIZE_LIMIT).unwrap() + 1);
    let valid_depth = format!("{}a{}", "(".repeat(DEPTH_LIMIT), ")".repeat(DEPTH_LIMIT));
    let too_deep = format!(
        "{}a{}",
        "(".repeat(DEPTH_LIMIT + 1),
        ")".repeat(DEPTH_LIMIT + 1)
    );
    let source = format!(
        r#"const invalid: String = "["
const validSize: String = "{valid_size}"
const oversized: String = "{oversized}"
const validDepth: String = "{valid_depth}"
const tooDeep: String = "{too_deep}"
"#
    );
    let files = [("main.bnt", source.as_str())];
    let value = evaluate_constant(&files, "invalid");
    assert_eq!(value, "[");
    assert_eq!(evaluate_constant(&files, "validSize").len(), 4096);
    assert_eq!(evaluate_constant(&files, "oversized").len(), 4097);
    assert_eq!(evaluate_constant(&files, "validDepth"), valid_depth);
    assert_eq!(evaluate_constant(&files, "tooDeep"), too_deep);

    let mut arena = crate::string_pattern::RegexArena::new();
    assert!(parse(&mut arena, &value).is_err());
    assert!(parse(&mut arena, &valid_size).is_ok());
    assert_eq!(
        parse(&mut arena, &oversized).unwrap_err().reason,
        ParseErrorReason::SizeLimit
    );
    assert!(parse(&mut arena, &valid_depth).is_ok());
    assert_eq!(
        parse(&mut arena, &too_deep).unwrap_err().reason,
        ParseErrorReason::DepthLimit
    );
    assert!(!closed_pattern_value(&value));
    assert!(closed_pattern_value(&valid_size));
    assert!(!closed_pattern_value(&oversized));
    assert!(closed_pattern_value(&valid_depth));
    assert!(!closed_pattern_value(&too_deep));
}

#[test]
fn source_value_evaluation_matches_checked_constant_values() {
    let source = r#"const literal: String = "abc"
const concat: String = "a" + "bc" + "d"
const interpolated: String = "v${literal}-${concat}"
const integer: String = "${-4}"
const boolean: String = "${true}"
const character: String = "${'あ'}"
const nested: String = interpolated + character
"#;
    let (load, resolved, typed, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let decls = Decls::new(&load.modules, &load.asts, &load.sources, &resolved);
    let expressions: std::collections::BTreeMap<_, _> = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .filter_map(|top| {
            if let Item::Const(c) = &top.item {
                Some((c.name.text.clone(), &c.value))
            } else {
                None
            }
        })
        .collect();
    let checked: std::collections::BTreeMap<_, _> = typed
        .consts
        .iter()
        .filter_map(|(id, value)| {
            let binding = resolved.bindings.get(id)?;
            Some((binding.name.clone(), value.clone()))
        })
        .collect();
    for (name, expression) in &expressions {
        let pattern = pattern_string(&decls, expression);
        let PatternString::Known { value, .. } = pattern else {
            panic!("{name}: pattern_string failed");
        };
        let crate::types::ConstValue::String(expected) = checked.get(name).unwrap() else {
            panic!("{name}: checked value is not a string");
        };
        assert_eq!(&value, expected, "{name}");
    }
}

#[test]
fn pattern_values_cover_integer_widths_negatives_and_string_formats() {
    let source = r#"const i8min: String = "${-128s8}"
const i8max: String = "${127s8}"
const i16min: String = "${-32768s16}"
const i32max: String = "${2147483647s32}"
const i64min: String = "${-9223372036854775808}"
const u16max: String = "${65535u16}"
const u32max: String = "${4294967295u32}"
const u64max: String = "${18446744073709551615u64}"
const byteMax: String = "${255u8}"
const arithmetic: String = "${12s8 + 2s8} ${12s8 - 2s8} ${12s8 * 2s8} ${-12s8}"
const base: Integer = 7
const computed: Integer = base * 3 - 1
const negative: Integer = -base
const fromNames: String = "${computed}:${negative}"
const floatLiteral: String = "${1.5} ${-1.5} ${1.5f32} ${-1.5f32} ${1.5m} ${-1.5m}"
const formatted: String = "${"ab":5s}|${"ab":<5}|${"ab":>5s}|${"ab":^5s}|${"ab":s}"
const nested: String = "${"a" + "b"}|${"x${1 + 2}"}"
"#;
    let files = [("main.bnt", source)];
    assert_eq!(evaluate_constant(&files, "i8min"), "-128");
    assert_eq!(evaluate_constant(&files, "i8max"), "127");
    assert_eq!(evaluate_constant(&files, "i16min"), "-32768");
    assert_eq!(evaluate_constant(&files, "i32max"), "2147483647");
    assert_eq!(evaluate_constant(&files, "i64min"), "-9223372036854775808");
    assert_eq!(evaluate_constant(&files, "u16max"), "65535");
    assert_eq!(evaluate_constant(&files, "u32max"), "4294967295");
    assert_eq!(evaluate_constant(&files, "u64max"), "18446744073709551615");
    assert_eq!(evaluate_constant(&files, "byteMax"), "255");
    assert_eq!(evaluate_constant(&files, "arithmetic"), "14 10 24 -12");
    assert_eq!(evaluate_constant(&files, "fromNames"), "20:-7");
    assert_eq!(
        evaluate_constant(&files, "floatLiteral"),
        "1.5 -1.5 1.5 -1.5 1.5 -1.5"
    );
    assert_eq!(
        evaluate_constant(&files, "formatted"),
        "ab   |ab   |   ab| ab  |ab"
    );
    assert_eq!(evaluate_constant(&files, "nested"), "ab|x3");
}

#[test]
fn out_of_range_constant_shapes_are_unknown() {
    let source = r#"const compared: String = "${1 = 1}"
const less: String = "${1 < 2}"
const logicalAnd: String = "${true and false}"
const logicalOr: String = "${false or true}"
const logicalNot: String = "${not true}"
const floatSum: String = "${1.5 + 2.5}"
const float32Sum: String = "${1.5f32 + 2.5f32}"
const decimalSum: String = "${1.5m + 2.5m}"
const divided: String = "${6.0 / 2.0}"
const quotient: String = "${6 div 2}"
const remainder: String = "${6 mod 2}"
const numericFormat: String = "${1:d}"
const paddedFormat: String = "${1:5}"
"#;
    let files = [("main.bnt", source)];
    for name in [
        "compared",
        "less",
        "logicalAnd",
        "logicalOr",
        "logicalNot",
        "floatSum",
        "float32Sum",
        "decimalSum",
        "divided",
        "quotient",
        "remainder",
        "numericFormat",
        "paddedFormat",
    ] {
        assert!(
            matches!(constant_pattern(&files, name), PatternString::Unknown),
            "{name}"
        );
    }
}

#[test]
fn out_of_range_pattern_values_are_rejected_by_typechecking() {
    let mut source = String::new();
    source.push_str(
        r#"const compared: String = "${1 = 1}"
const less: String = "${1 < 2}"
const logicalAnd: String = "${true and false}"
const logicalOr: String = "${false or true}"
const logicalNot: String = "${not true}"
const floatSum: String = "${1.5 + 2.5}"
const float32Sum: String = "${1.5f32 + 2.5f32}"
const decimalSum: String = "${1.5m + 2.5m}"
const divided: String = "${6.0 / 2.0}"
const quotient: String = "${6 div 2}"
const remainder: String = "${6 mod 2}"
const numericFormat: String = "${1:d}"
const paddedFormat: String = "${1:5}"
type Pattern = refinement(p: String) where String.isPattern(p)
function copy(s: String) -> String
  return s
end function
function needPattern(p: Pattern) -> Unit
  ()
end function
function rejected() -> Unit
  needPattern(p: compared)
  needPattern(p: less)
  needPattern(p: logicalAnd)
  needPattern(p: logicalOr)
  needPattern(p: logicalNot)
  needPattern(p: floatSum)
  needPattern(p: float32Sum)
  needPattern(p: decimalSum)
  needPattern(p: divided)
  needPattern(p: quotient)
  needPattern(p: remainder)
  needPattern(p: numericFormat)
  needPattern(p: paddedFormat)
  needPattern(p: if true then "${1:d}" else "${1:d}" end if)
  needPattern(p: match 1 with
    case 1 -> "${1:d}"
    case _ -> "${1:d}"
  end match)
  needPattern(p: copy(s: "a"))
  ()
end function
"#,
    );
    let (_, _, diagnostics) = typecheck_files(&[("main.bnt", source.as_str())]);
    let errors = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    assert_eq!(errors.len(), 18, "{diagnostics:#?}");
    assert!(
        errors.iter().all(|code| *code == Some(C::E0482)),
        "{diagnostics:#?}"
    );
}

#[test]
fn out_of_range_pattern_predicate_arguments_are_rejected() {
    let mut source = String::new();
    source.push_str(
        r#"function copy(s: String) -> String
  return s
end function
type IfPattern = refinement(s: String) where String.matches(text: s, pattern: if true then "a" else "b" end if)
type MatchPattern = refinement(s: String) where
  String.matches(text: s, pattern: match 1 with
  case 1 -> "a"
  case _ -> "b"
end match)
end refinement
type CallPattern = refinement(s: String) where String.matches(text: s, pattern: copy(s: "a"))
"#,
    );
    let (_, _, diagnostics) = typecheck_files(&[("main.bnt", source.as_str())]);
    let errors = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    assert_eq!(errors, vec![Some(C::E0469); 3], "{diagnostics:#?}");
}

#[test]
fn pattern_evaluation_does_not_depend_on_checked_output() {
    let source = r#"const base: String = "ab"
const concatenated: String = base + "cd"
const interpolated: String = "v${base}-${"xy"}"
const count: Integer = 3
const computed: Integer = count * 2 + 1
const rendered: String = "${computed}"
const formatted: String = "${base:>4s}"
"#;
    let (load, resolved, typed, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let names = [
        "base",
        "concatenated",
        "interpolated",
        "rendered",
        "formatted",
    ];
    let mut decls = Decls::new(&load.modules, &load.asts, &load.sources, &resolved);
    let values = |decls: &Decls<'_>| -> Vec<Result<String, &'static str>> {
        names
            .iter()
            .map(|name| pattern_outcome(pattern_string(decls, find_constant(&load, name))))
            .collect()
    };
    let expected = vec![
        Ok("ab".to_string()),
        Ok("abcd".to_string()),
        Ok("vab-xy".to_string()),
        Ok("7".to_string()),
        Ok("  ab".to_string()),
    ];
    let before = values(&decls);
    assert_eq!(before, expected);
    decls.out = typed;
    assert!(decls.out.consts.iter().next().is_some());
    let with_output = values(&decls);
    assert_eq!(before, with_output);
    decls.out.consts = Default::default();
    let without_consts = values(&decls);
    assert_eq!(before, without_consts);
}

#[test]
fn out_of_range_integer_negatives_and_overflow_classify_unknown_and_invalid() {
    let source = r#"const negUnsigned: UnsignedInteger16 = -1u16
const negByte: Byte = -1u8
const overflow: Integer8 = 127s8 + 1s8
const byteSum: String = "${1u8 + 2u8}"
"#;
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert!(load.diagnostics.iter().all(|d| !d.is_error()));
    let decls = Decls::new(&load.modules, &load.asts, &load.sources, &out);
    assert!(matches!(
        pattern_string(&decls, find_constant(&load, "negUnsigned")),
        PatternString::Unknown
    ));
    assert!(matches!(
        pattern_string(&decls, find_constant(&load, "negByte")),
        PatternString::Unknown
    ));
    assert!(matches!(
        pattern_string(&decls, find_constant(&load, "overflow")),
        PatternString::Invalid
    ));
    assert!(matches!(
        pattern_string(&decls, find_constant(&load, "byteSum")),
        PatternString::Unknown
    ));
}

#[test]
fn twenty_five_doubled_constants_exceed_the_evaluation_budget() {
    let mut source = String::from("const c0: String = \"x\"\n");
    for level in 1..=25 {
        source.push_str(&format!(
            "const c{level}: String = c{} + c{}\n",
            level - 1,
            level - 1
        ));
    }
    let (load, out, _) = resolve_files(&[("main.bnt", source.as_str())]);
    assert!(load.diagnostics.iter().all(|d| !d.is_error()));
    let decls = Decls::new(&load.modules, &load.asts, &load.sources, &out);
    assert!(matches!(
        pattern_string(&decls, find_constant(&load, "c25")),
        PatternString::BudgetExceeded
    ));
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.is_error() && d.code == Some(C::E0435)),
        "{diagnostics:#?}"
    );
}

/// 標準の名前を付けた判定の関数で型検査し、出力も返す。
fn typecheck_labeled(
    files: &[(&str, &str)],
) -> (
    LoadOutput,
    ResolveOutput,
    crate::typeck::TypeckOutput,
    Vec<Diagnostic>,
) {
    let (load, out, _) = resolve_files(files);
    assert!(
        load.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        load.diagnostics
    );
    assert!(
        out.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        out.diagnostics
    );
    let (typed, diagnostics) = typecheck(&load.modules, &load.asts, &load.sources, &out, false);
    (load, out, typed, diagnostics)
}

fn marked_pattern_constants(
    files: &[(&str, &str)],
) -> (
    LoadOutput,
    ResolveOutput,
    crate::typeck::TypeckOutput,
    crate::ir::core_ir::CoreProgram,
) {
    let (load, out, typed, diagnostics) = typecheck_labeled(files);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let core = crate::ir::desugar::desugar(&load.modules, &load.asts, &out, &typed)
        .unwrap_or_else(|error| panic!("{error:#?}"));
    (load, out, typed, core)
}

/// 核の値を元位置と番号を除いて比べるための形。
fn core_value_shape(value: &crate::ir::core_ir::CoreVal) -> String {
    match &value.kind {
        crate::ir::core_ir::ValKind::Const(crate::ir::core_ir::Const::Str(text)) => {
            format!("str({text:?})")
        }
        crate::ir::core_ir::ValKind::Const(other) => format!("const({other:?})"),
        crate::ir::core_ir::ValKind::ConstRef(binding) => format!("constRef({})", binding.0),
        crate::ir::core_ir::ValKind::Var(var) => format!("var({})", var.0),
        crate::ir::core_ir::ValKind::TopFn { .. } => "topFn".to_owned(),
        crate::ir::core_ir::ValKind::Builtin { .. }
        | crate::ir::core_ir::ValKind::External { .. }
        | crate::ir::core_ir::ValKind::RefineCheck { .. }
        | crate::ir::core_ir::ValKind::Op { .. }
        | crate::ir::core_ir::ValKind::Lambda(_)
        | crate::ir::core_ir::ValKind::Ctor { .. }
        | crate::ir::core_ir::ValKind::List(_) => "other".to_owned(),
    }
}

fn core_comp_shape(comp: &crate::ir::core_ir::Comp) -> String {
    match &comp.kind {
        crate::ir::core_ir::CompKind::Return(value)
        | crate::ir::core_ir::CompKind::Escape(value) => {
            format!("return({})", core_value_shape(value))
        }
        crate::ir::core_ir::CompKind::App {
            func, dicts, args, ..
        } => format!(
            "app({}, dicts={}, args=[{}])",
            core_value_shape(func),
            dicts.len(),
            args.iter()
                .map(core_value_shape)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        crate::ir::core_ir::CompKind::Let { var, bound, body } => format!(
            "let({}, {}, {})",
            var.id.0,
            core_comp_shape(bound),
            core_comp_shape(body)
        ),
        crate::ir::core_ir::CompKind::If {
            cond,
            then_branch,
            else_branch,
        } => format!(
            "if({}, {}, {})",
            core_value_shape(cond),
            core_comp_shape(then_branch),
            core_comp_shape(else_branch)
        ),
        crate::ir::core_ir::CompKind::Match {
            scrutinee, arms, ..
        } => format!(
            "match({}, [{}])",
            core_value_shape(scrutinee),
            arms.iter()
                .map(|arm| core_comp_shape(&arm.body))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other @ (crate::ir::core_ir::CompKind::BuilderLet { .. }
        | crate::ir::core_ir::CompKind::BuilderOp { .. }
        | crate::ir::core_ir::CompKind::Method(_)
        | crate::ir::core_ir::CompKind::Use { .. }
        | crate::ir::core_ir::CompKind::Lazy { .. }
        | crate::ir::core_ir::CompKind::Handle(_)
        | crate::ir::core_ir::CompKind::Resume { .. }) => format!("other({other:?})"),
    }
}

fn user_def<'a>(
    core: &'a crate::ir::core_ir::CoreProgram,
    name: &str,
) -> &'a crate::ir::core_ir::CoreDef {
    core.defs
        .iter()
        .find(|definition| definition.name == name)
        .unwrap_or_else(|| panic!("定義 {name} が無い"))
}

#[test]
fn marked_pattern_constant_equals_written_literal_in_core_and_queries() {
    let constant = String::from(
        r#"const digits: String = "[0-9]" + "+"
function needPattern(p: refinement(v: String) where String.isPattern(v)) -> Unit
  ()
end function
function viaConstant() -> Unit
  needPattern(p: digits)
end function
"#,
    );
    let literal = String::from(
        r#"function needPattern(p: refinement(v: String) where String.isPattern(v)) -> Unit
  ()
end function
function viaLiteral() -> Unit
  needPattern(p: "[0-9]+")
end function
"#,
    );
    let (_, _, constant_typed, constant_core) =
        marked_pattern_constants(&[("main.bnt", constant.as_str())]);
    let (_, _, literal_typed, literal_core) =
        marked_pattern_constants(&[("main.bnt", literal.as_str())]);
    assert_eq!(constant_typed.pattern_constants.iter().count(), 1);
    assert!(
        constant_typed
            .pattern_constants
            .iter()
            .any(|(_, value)| value.as_ref() == "[0-9]+")
    );
    assert_eq!(literal_typed.pattern_constants.iter().count(), 0);
    let constant_shape = core_comp_shape(&user_def(&constant_core, "viaConstant").body);
    let literal_shape = core_comp_shape(&user_def(&literal_core, "viaLiteral").body);
    assert_eq!(constant_shape, literal_shape);
    assert!(
        constant_shape.contains("str(\"[0-9]+\")"),
        "{constant_shape}"
    );
    assert!(!constant_shape.contains("constRef"), "{constant_shape}");
    assert_eq!(
        constant_typed.refine_leaves.len(),
        literal_typed.refine_leaves.len()
    );
    assert_eq!(
        constant_typed.refine_obligations.len(),
        literal_typed.refine_obligations.len()
    );
    assert_eq!(
        constant_typed.condition_work.len(),
        literal_typed.condition_work.len()
    );
}

#[test]
fn pattern_constants_are_marked_at_every_flow_position() {
    let source = String::from(
        r#"type Pattern = refinement(v: String) where String.isPattern(v)
function needPattern(p: Pattern) -> Unit
  ()
end function
function markedArgument() -> Unit
  needPattern(p: "a" + "")
  ()
end function
function markedReturn() -> Pattern
  return "b" + ""
end function
function markedBind() -> Unit
  bind p: Pattern <- "c" + ""
  ()
end function
function markedIf(flag: Boolean) -> Pattern
  return if flag then "d" + "" else "e" + "" end if
end function
function markedMatch(n: Integer) -> Pattern
  return match n with
  case 0 -> "f" + ""
  case _ -> "g" + ""
  end match
end function
const markedConst: Pattern = "h" + ""
function markedParen() -> Unit
  needPattern(p: ("i" + ""))
  ()
end function
"#,
    );
    let (_, _, typed, _) = marked_pattern_constants(&[("main.bnt", source.as_str())]);
    let mut values: Vec<&str> = typed
        .pattern_constants
        .iter()
        .map(|(_, value)| value.as_ref())
        .collect();
    values.sort_unstable();
    assert_eq!(
        values,
        vec!["a", "b", "c", "d", "e", "f", "g", "h", "i"],
        "{:#?}",
        typed.pattern_constants
    );
}

#[test]
fn unmarked_constants_keep_const_ref_in_core() {
    let source = String::from(
        r#"const greeting: String = "Hello"
function use() -> String
  return greeting
end function
"#,
    );
    let (_, _, typed, core) = marked_pattern_constants(&[("main.bnt", source.as_str())]);
    assert_eq!(typed.pattern_constants.iter().count(), 0);
    let shape = core_comp_shape(&user_def(&core, "use").body);
    assert!(shape.starts_with("return(constRef("), "{shape}");
    assert!(!shape.contains("str("), "{shape}");
}

fn core_value_string_arc(value: &crate::ir::core_ir::CoreVal, out: &mut Vec<std::sync::Arc<str>>) {
    if let crate::ir::core_ir::ValKind::Const(crate::ir::core_ir::Const::Str(text)) = &value.kind {
        out.push(std::sync::Arc::<str>::clone(text));
    }
}

fn core_string_arcs(comp: &crate::ir::core_ir::Comp, out: &mut Vec<std::sync::Arc<str>>) {
    match &comp.kind {
        crate::ir::core_ir::CompKind::Return(value)
        | crate::ir::core_ir::CompKind::Escape(value) => core_value_string_arc(value, out),
        crate::ir::core_ir::CompKind::App { args, .. } => {
            for arg in args {
                core_value_string_arc(arg, out);
            }
        }
        crate::ir::core_ir::CompKind::Let { bound, body, .. } => {
            core_string_arcs(bound, out);
            core_string_arcs(body, out);
        }
        crate::ir::core_ir::CompKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            core_string_arcs(then_branch, out);
            core_string_arcs(else_branch, out);
        }
        crate::ir::core_ir::CompKind::Match { arms, .. } => {
            for arm in arms {
                core_string_arcs(&arm.body, out);
            }
        }
        crate::ir::core_ir::CompKind::BuilderLet { .. }
        | crate::ir::core_ir::CompKind::BuilderOp { .. }
        | crate::ir::core_ir::CompKind::Method(_)
        | crate::ir::core_ir::CompKind::Use { .. }
        | crate::ir::core_ir::CompKind::Lazy { .. }
        | crate::ir::core_ir::CompKind::Handle(_)
        | crate::ir::core_ir::CompKind::Resume { .. } => {}
    }
}

#[test]
fn repeated_constant_uses_share_the_marked_value() {
    let source = String::from(
        r#"const shared: String = "a" + "b"
function needPattern(p: refinement(v: String) where String.isPattern(v)) -> Unit
  ()
end function
function one() -> Unit
  needPattern(p: shared)
  ()
end function
function two() -> Unit
  needPattern(p: (shared))
  ()
end function
function three() -> Unit
  needPattern(p: shared)
  ()
end function
"#,
    );
    let (_, _, typed, core) = marked_pattern_constants(&[("main.bnt", source.as_str())]);
    let map_values: Vec<_> = typed
        .pattern_constants
        .iter()
        .map(|(_, value)| std::sync::Arc::<str>::clone(value))
        .collect();
    assert_eq!(map_values.len(), 3);
    assert_eq!(map_values[0].as_ref(), "ab");
    assert!(
        map_values[1..]
            .iter()
            .all(|value| std::sync::Arc::ptr_eq(&map_values[0], value))
    );
    let mut arcs = Vec::new();
    for name in ["one", "two", "three"] {
        core_string_arcs(&user_def(&core, name).body, &mut arcs);
    }
    assert_eq!(arcs.len(), 3);
    assert!(
        arcs.iter()
            .all(|value| std::sync::Arc::ptr_eq(&map_values[0], value))
    );
}

/// 行き先の型がその場で分かる位置で、定数のパターンとリテラルのパターンが
/// 同じ核になることを確かめる。
#[test]
fn constant_patterns_in_known_destination_positions_match_literals() {
    let head = r#"type Pattern = refinement(p: String) where String.isPattern(p)
const digits: String = "[0-9]" + "+"
record Rule
  name: String
  pattern: Pattern
end record
effect Ask
  function get() -> Pattern
end effect
function needPattern(p: Pattern) -> Unit
  ()
end function
function two(p: Pattern, n: Integer) -> Unit
  ()
end function
function depReturn(p: Pattern) -> refinement(v: String) where String.characterCount(v) = String.characterCount(p)
  return p
end function
function many(ps: List[Pattern]) -> Unit
  ()
end function
"#;
    let cases: &[(&str, &str, &str)] = &[
        (
            "pipe-call",
            "function use() -> Unit\n  @P |> needPattern()\nend function\n",
            "use",
        ),
        (
            "pipe-name",
            "function use() -> Unit\n  @P |> needPattern\nend function\n",
            "use",
        ),
        (
            "pipe-two",
            "function use() -> Unit\n  @P |> two(n: 1)\nend function\n",
            "use",
        ),
        (
            "partial",
            "function use() -> Unit\n  bind f <- two(p: @P, n: _)\n  f(1)\nend function\n",
            "use",
        ),
        (
            "dependent-return",
            "function use() -> String\n  return @P |> depReturn\nend function\n",
            "use",
        ),
        (
            "record",
            "function use() -> Rule\n  return Rule(name: \"x\", pattern: @P)\nend function\n",
            "use",
        ),
        (
            "record-local",
            "function use() -> Rule\n  bind r <- Rule(name: \"x\", pattern: @P)\n  return r\nend function\n",
            "use",
        ),
        (
            "record-update",
            "function use(r: Rule) -> Rule\n  return Rule(..r, pattern: @P)\nend function\n",
            "use",
        ),
        (
            "handle-body",
            "function use() -> Pattern\n  return handle @P with\n    case get() -> resume(\"[0-9]+\")\n  end handle\nend function\n",
            "use",
        ),
        (
            "handle-clause",
            "function use() -> Pattern\n  return handle get() with\n    case get() -> @P\n  end handle\nend function\n",
            "use",
        ),
        (
            "resume",
            "function use() -> Pattern\n  return handle get() with\n    case get() -> resume(@P)\n  end handle\nend function\n",
            "use",
        ),
    ];
    let strip =
        regex::Regex::new(r"Span \{[^}]*\}|VarId\(\d+\)|NodeId\(\d+\)|BindingId\(\d+\)").unwrap();
    for (name, body, function) in cases {
        let literal = format!("{head}{}", body.replace("@P", "\"[0-9]+\""));
        let constant = format!("{head}{}", body.replace("@P", "digits"));
        let (_, _, literal_typed, literal_core) =
            marked_pattern_constants(&[("main.bnt", literal.as_str())]);
        let (_, _, constant_typed, constant_core) =
            marked_pattern_constants(&[("main.bnt", constant.as_str())]);
        assert_eq!(
            literal_typed.pattern_constants.iter().count(),
            0,
            "{name}: literal"
        );
        assert!(
            constant_typed.pattern_constants.iter().count() > 0,
            "{name}: constant was not marked"
        );
        let literal_shape = strip
            .replace_all(
                &format!("{:?}", user_def(&literal_core, function).body),
                "_",
            )
            .into_owned();
        let constant_shape = strip
            .replace_all(
                &format!("{:?}", user_def(&constant_core, function).body),
                "_",
            )
            .into_owned();
        assert_eq!(literal_shape, constant_shape, "{name}");
    }
}

/// 行き先の型が後で決まる位置では、注釈の無い定数をパターンに使えない。
/// 型にパターンの篩を書いた定数なら使える。
#[test]
fn pattern_constants_at_late_destinations_need_annotations() {
    let head = r#"type Pattern = refinement(p: String) where String.isPattern(p)
const plain: String = "[0-9]" + "+"
const annotated: Pattern = "[0-9]" + "+"
function needPattern(p: Pattern) -> Unit
  ()
end function
function many(ps: List[Pattern]) -> Unit
  ()
end function
function maybe(p: Option[Pattern]) -> Unit
  ()
end function
"#;
    let unannotated = [
        "function use() -> Unit\n  many(ps: [plain])\nend function\n",
        "function use() -> Unit\n  maybe(p: Option.Some(plain))\nend function\n",
        "function use() -> Unit\n  bind p <- plain\n  needPattern(p: p)\nend function\n",
        "function use(b: Boolean) -> Unit\n  needPattern(p: if b then plain else \"a\" end if)\nend function\n",
    ];
    for body in unannotated {
        let (_, _, diagnostics) =
            typecheck_files(&[("main.bnt", format!("{head}{body}").as_str())]);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(!errors.is_empty(), "{body}");
        assert!(
            errors.iter().all(|d| matches!(d.code, Some(C::E0482))),
            "{body}: {errors:#?}"
        );
    }
    let annotated = [
        "function use() -> Unit\n  many(ps: [annotated])\nend function\n",
        "function use() -> Unit\n  maybe(p: Option.Some(annotated))\nend function\n",
        "function use() -> Unit\n  bind p <- annotated\n  needPattern(p: p)\nend function\n",
        "function use(b: Boolean) -> Unit\n  needPattern(p: if b then annotated else \"a\" end if)\nend function\n",
    ];
    for body in annotated {
        let (_, _, diagnostics) =
            typecheck_files(&[("main.bnt", format!("{head}{body}").as_str())]);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{body}: {diagnostics:#?}"
        );
    }
}

#[test]
fn predicate_pattern_constants_are_recorded_once_for_each_type_position() {
    let helper = "public const imported: String = \"m\"\n";
    let main = String::from(
        r#"import Helper as H
const named: String = "n"
const concatenated: String = "c" + "1"
const interpolated: String = "i${named}"
const combined2: String = "d" + "2"
type AliasPattern = refinement(s: String) where String.matches(text: s, pattern: named)
record Holder
  field: refinement(v: String) where String.matches(text: v, pattern: interpolated)
end record
function takeArgument(x: refinement(v: String) where String.matches(text: v, pattern: concatenated)) -> Unit
  ()
end function
function produceResult() -> refinement(v: String) where String.matches(text: v, pattern: H.imported)
  return "m"
end function
function bindAnnotated() -> Unit
  bind x: refinement(v: String) where String.matches(text: v, pattern: combined2) <- "d2"
  ()
end function
function useAlias(x: AliasPattern) -> Unit
  ()
end function
function useHolder(h: Holder) -> Unit
  ()
end function
"#,
    );
    let (_, _, typed, diagnostics) =
        typecheck_labeled(&[("main.bnt", main.as_str()), ("Helper.bnt", helper)]);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let mut values: Vec<String> = typed
        .predicate_pattern_constants
        .iter()
        .map(|(_, value)| value.to_string())
        .collect();
    values.sort();
    assert_eq!(values, ["c1", "d2", "in", "m", "n"]);
}

#[test]
fn predicate_pattern_constants_are_empty_for_literals_and_non_pattern_types() {
    let source = r#"type LiteralOnly = refinement(s: String) where String.matches(text: s, pattern: "[0-9]+")
type NonPattern = refinement(s: String) where String.characterCount(s) > 0
function use(x: LiteralOnly, y: NonPattern) -> Unit
  ()
end function
"#;
    let (_, _, typed, diagnostics) = typecheck_labeled(&[("main.bnt", source)]);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(typed.predicate_pattern_constants.iter().count(), 0);
}

#[test]
fn regex_byte_length_examples_are_accepted_or_rejected_as_expected() {
    let accepted = [
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]{64}")) -> refinement(s: String) where String.byteLength(s) = 64
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]{64}")) -> refinement(s: String) where String.byteLength(s) <= 64
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]{64}")) -> refinement(s: String) where String.characterCount(s) = 64
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]{64}")) -> refinement(s: String) where String.byteLength(s) >= 64
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.charactersIn(text: s, minimum: '0', maximum: 'f') and String.characterCount(s) = 64) -> refinement(s: String) where String.byteLength(s) = 64
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]{64}")) -> refinement(s: String) where String.charactersIn(text: s, minimum: '0', maximum: 'f')
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[あ-ん]{2}")) -> refinement(s: String) where String.byteLength(s) = 6
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[a-zあ-ん]{2}")) -> refinement(s: String) where String.byteLength(s) <= 6
  return h
end function
"#,
    ];
    for (index, source) in accepted.into_iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "accepted example {index}: {diagnostics:#?}"
        );
    }
    let rejected = [
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[a-zあ-ん]{2}")) -> refinement(s: String) where String.byteLength(s) = 2
  return h
end function
"#,
        r#"function f(h: refinement(s: String) where String.matches(text: s, pattern: "[0-9a-f]+")) -> refinement(s: String) where String.byteLength(s) = 64
  return h
end function
"#,
    ];
    for (index, source) in rejected.into_iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect();
        assert_eq!(
            errors,
            vec![Some(C::E0474)],
            "rejected example {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn variable_pattern_names_are_not_recorded_as_predicate_constants() {
    let source = r#"type Pattern = refinement(p: String) where String.isPattern(p)
function keep(pattern: Pattern, text: refinement(s: String) where String.matches(text: s, pattern: pattern)) -> Unit
  ()
end function
"#;
    let (_, _, typed, diagnostics) = typecheck_labeled(&[("main.bnt", source)]);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(typed.predicate_pattern_constants.iter().count(), 0);
}
