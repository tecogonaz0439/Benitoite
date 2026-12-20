//! 正規表現のパターンの誤りの型を、利用者のプログラムから確かめる。
//! `Json.ParseError` の試験（`testdata/patterns/d7-stdlib-extensible.bnt` と `l21_json.rs`）に
//! 並べる、拡張可能な型の網羅性、欄の読み出し、部分的な束縛の検査である。
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use benitoite_core::diag::DiagCode;
use benitoite_core::pipeline::{self, CheckOptions};

fn check(source: &str) -> pipeline::CheckResult {
    pipeline::check_text(
        "string_pattern_api.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
}

#[test]
fn pattern_reason_match_needs_catch_all() {
    let exhaustive = r#"
import Benitoite.String

function classify(reason: String.PatternErrorReason) -> Unit
  return match reason with
    case String.PatternErrorReason.Malformed -> ()
    case String.PatternErrorReason.OutsideDialect -> ()
    case String.PatternErrorReason.NestedQuantifier -> ()
    case String.PatternErrorReason.RepeatLimit -> ()
    case String.PatternErrorReason.SizeLimit -> ()
    case String.PatternErrorReason.DepthLimit -> ()
  end match
end function

function main() -> Unit
  ()
end function
"#;
    let checked = check(exhaustive);
    let errors: Vec<_> = checked
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", checked.diagnostics);
    assert_eq!(errors[0].code, Some(DiagCode::E0601));
    assert!(errors[0].message.contains("does not cover every value"));

    let catch_all = exhaustive.replace(
        "    case String.PatternErrorReason.DepthLimit -> ()\n",
        "    case String.PatternErrorReason.DepthLimit -> ()\n    case _ -> ()\n",
    );
    let checked = check(&catch_all);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
}

#[test]
fn pattern_error_fields_are_readable_and_bind_requires_match() {
    let readable = r#"
import Benitoite.String

function position(error: String.PatternError) -> Integer
  return String.PatternError.position(error)
end function

function reason(error: String.PatternError) -> String.PatternErrorReason
  return String.PatternError.reason(error)
end function

function main() -> Unit
  ()
end function
"#;
    let checked = check(readable);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);

    let partial_bind = r#"
import Benitoite.String

function position(error: String.PatternError) -> Integer
  bind String.PatternError(position: p, ..) <- error
  return p
end function

function main() -> Unit
  ()
end function
"#;
    let checked = check(partial_bind);
    let errors: Vec<_> = checked
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", checked.diagnostics);
    assert_eq!(errors[0].code, Some(DiagCode::E0607));
    assert!(errors[0].message.contains("does not match every value"));
}
