//! 正規表現のパターンの診断と、型の述語の中の変数のパターンの検査を確かめる。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::base::Span;
use crate::diag::DiagCode as C;
use crate::diag::Diagnostic;
use crate::modules::LoadOutput;
use crate::string_pattern::{DEPTH_LIMIT, REPEAT_LIMIT, SIZE_LIMIT};
use crate::typeck::test_support::check_files;

fn check(source: &str) -> (LoadOutput, Vec<Diagnostic>) {
    let (load, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    (load, diagnostics)
}

fn source_at(load: &LoadOutput, span: Span) -> &str {
    let text = load.sources.get(span.file).unwrap().text();
    let start = usize::try_from(span.start.0).unwrap();
    let end = usize::try_from(span.end.0).unwrap();
    std::str::from_utf8(&text[start..end]).unwrap()
}

fn errors(diagnostics: &[Diagnostic]) -> Vec<&Diagnostic> {
    diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect()
}

fn e0482(diagnostics: &[Diagnostic]) -> Vec<&Diagnostic> {
    errors(diagnostics)
        .into_iter()
        .filter(|diagnostic| diagnostic.code == Some(C::E0482))
        .collect()
}

#[test]
fn e0482_literal_reasons_positions_helps_and_edits() {
    let malformed = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"[\")\nend function\n";
    let (load, diagnostics) = check(malformed);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let diag = diags[0];
    assert_eq!(
        diag.message,
        "invalid regular expression pattern: malformed pattern"
    );
    assert_eq!(diag.primary.as_ref().unwrap().text, "invalid pattern");
    assert_eq!(source_at(&load, diag.primary.as_ref().unwrap().span), "\"");
    assert!(diag.secondary.is_empty());
    assert!(diag.helps.iter().all(|help| help.edits.is_empty()));
    assert!(
        diag.helps[0]
            .message
            .contains("close each group, character class, and repetition")
    );

    let nested = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"a**\")\nend function\n";
    let (load, diagnostics) = check(nested);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let diag = diags[0];
    assert_eq!(
        diag.message,
        "invalid regular expression pattern: repetition operators cannot be stacked"
    );
    let primary = diag.primary.as_ref().unwrap();
    assert_eq!(source_at(&load, primary.span), "*");
    assert_eq!(diag.helps[0].edits.len(), 1);
    assert_eq!(source_at(&load, diag.helps[0].edits[0].span), "*");
    assert_eq!(diag.helps[0].edits[0].replacement, "");
    assert!(diag.helps[0].message.contains("`a**` as `a*`"));

    for (pattern, source_char, replacement, help_fragment) in [
        (r#""\\d""#, "d", Some("[0-9]"), "instead of `\\d`"),
        (r#""\\w""#, "w", Some("[A-Za-z0-9_]"), "instead of `\\w`"),
        (r#""\\s""#, "s", Some(r"[ \\t\\n\\r]"), "instead of `\\s`"),
    ] {
        let source = format!(
            "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: {pattern})\nend function\n"
        );
        let (load, diagnostics) = check(&source);
        let diags = e0482(&diagnostics);
        assert_eq!(diags.len(), 1, "{pattern}: {diagnostics:#?}");
        let diag = diags[0];
        assert_eq!(
            diag.message,
            "invalid regular expression pattern: pattern uses syntax outside the supported dialect"
        );
        let primary = diag.primary.as_ref().unwrap();
        assert_eq!(source_at(&load, primary.span), source_char, "{pattern}");
        assert!(
            diag.helps[0].message.contains(help_fragment),
            "{pattern}: {:#?}",
            diag.helps
        );
        let edits = &diag.helps[0].edits;
        assert_eq!(edits.len(), 1, "{pattern}");
        assert_eq!(
            source_at(&load, edits[0].span),
            &pattern[1..pattern.len() - 1]
        );
        assert_eq!(&edits[0].replacement, replacement.unwrap());
    }

    let anchors = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"^a$\")\nend function\n";
    let (load, diagnostics) = check(anchors);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let diag = diags[0];
    assert!(
        diag.helps[0]
            .message
            .contains("always matched against the whole text")
    );
    let edits = &diag.helps[0].edits;
    assert_eq!(edits.len(), 2);
    assert_eq!(source_at(&load, edits[0].span), "^");
    assert_eq!(source_at(&load, edits[1].span), "$");
    assert!(edits.iter().all(|edit| edit.replacement.is_empty()));

    let set = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"[a&&b]\")\nend function\n";
    let (_, diagnostics) = check(set);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert!(diags[0].helps[0].message.contains("only once"));
    assert!(diags[0].helps[0].edits.is_empty());

    let size = format!(
        "type P = refinement(s: String) where String.matches(text: s, pattern: \"{}\")\n",
        "a".repeat(usize::try_from(SIZE_LIMIT).unwrap() + 1)
    );
    let (_, diagnostics) = check(&size);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert!(diags[0].message.contains(&SIZE_LIMIT.to_string()));

    let depth = format!(
        "type P = refinement(s: String) where String.matches(text: s, pattern: \"{}a{}\")\n",
        "(".repeat(DEPTH_LIMIT + 1),
        ")".repeat(DEPTH_LIMIT + 1),
    );
    let (_, diagnostics) = check(&depth);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert!(diags[0].message.contains(&DEPTH_LIMIT.to_string()));

    let repeat = format!(
        "type P = refinement(s: String) where String.matches(text: s, pattern: \"a{{{}}}\")\n",
        REPEAT_LIMIT + 1
    );
    let (_, diagnostics) = check(&repeat);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert!(diags[0].message.contains(&REPEAT_LIMIT.to_string()));
}

#[test]
fn e0482_constant_origins_and_omission() {
    let mut source = String::from("const k0: String = \"[\"\n");
    for level in 1..=8 {
        source.push_str(&format!(
            "const k{level}: String = k{} + \"a\"\n",
            level - 1
        ));
    }
    source.push_str(
        "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: k8)\nend function\n",
    );
    let (load, diagnostics) = check(&source);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let diag = diags[0];
    let primary = diag.primary.as_ref().unwrap();
    assert_eq!(source_at(&load, primary.span), "k8");
    assert_eq!(diag.secondary.len(), 8);
    assert!(
        diag.secondary
            .iter()
            .all(|label| label.text == "constant declared here")
    );
    assert!(
        diag.notes
            .iter()
            .any(|note| note == "1 other constant declarations omitted"),
        "{:#?}",
        diag.notes
    );

    let concat = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"[\" + \"a\")\nend function\n";
    let (load, diagnostics) = check(concat);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "\"[\" + \"a\""
    );
    assert!(diags[0].secondary.is_empty());
}

#[test]
fn e0482_type_predicate_literals_and_constants() {
    let literal = "type P = refinement(s: String) where String.matches(text: s, pattern: \"[\")\n";
    let (load, diagnostics) = check(literal);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "\""
    );
    assert_eq!(diags[0].primary.as_ref().unwrap().text, "invalid pattern");

    let constant = "const k: String = \"[\"\ntype P = refinement(s: String) where String.matches(text: s, pattern: k)\n";
    let (load, diagnostics) = check(constant);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "k"
    );
    assert_eq!(diags[0].secondary.len(), 1);
    assert_eq!(source_at(&load, diags[0].secondary[0].span), "k");

    let is_pattern_literal = "type P = refinement(s: String) where String.isPattern(\"[\")\n";
    let (_, diagnostics) = check(is_pattern_literal);
    assert!(e0482(&diagnostics).is_empty(), "{diagnostics:#?}");

    let variable = "type P = refinement(s: String) where String.isPattern(s)\n";
    let (_, diagnostics) = check(variable);
    assert!(errors(&diagnostics).is_empty(), "{diagnostics:#?}");

    let invalid_constant = "const bad: String = \"${127s8 + 1s8}\"\ntype P = refinement(s: String) where String.matches(text: s, pattern: bad)\n";
    let (_, diagnostics) = check(invalid_constant);
    assert!(
        errors(&diagnostics)
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0435)),
        "{diagnostics:#?}"
    );
    assert!(e0482(&diagnostics).is_empty(), "{diagnostics:#?}");

    let mut budget = String::from("const c0: String = \"x\"\n");
    for level in 1..=25 {
        budget.push_str(&format!(
            "const c{level}: String = c{} + c{}\n",
            level - 1,
            level - 1
        ));
    }
    budget.push_str("type P = refinement(s: String) where String.matches(text: s, pattern: c25)\n");
    let (_, diagnostics) = check(&budget);
    assert!(
        errors(&diagnostics)
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0435)),
        "{diagnostics:#?}"
    );
    assert!(e0482(&diagnostics).is_empty(), "{diagnostics:#?}");
}

#[test]
fn type_predicates_accept_proven_variable_patterns() {
    let source = r#"
function f(p: refinement(v: String) where String.isPattern(v), s: refinement(t: String) where String.matches(text: t, pattern: p)) -> Unit
  ()
end function

function transform(p: refinement(v: String) where String.isPattern(v), s: refinement(t: String) where String.matches(text: t, pattern: p)) -> refinement(t: String) where String.matches(text: t, pattern: p)
  return s
end function

type AliasPattern(p: refinement(v: String) where String.isPattern(v)) = refinement(s: String) where String.matches(text: s, pattern: p)

type SameBinder = refinement(p: String) where String.isPattern(p) and String.matches(text: "a", pattern: p)

type FnType = function(p: refinement(v: String) where String.isPattern(v), s: refinement(t: String) where String.matches(text: t, pattern: p)) -> Unit

record Pair
  first: refinement(p: String) where String.isPattern(p)
  second: refinement(s: String) where String.matches(text: s, pattern: first)
end record

function branch(p: String, t: String) -> Unit
  if String.isPattern(p) then
    if String.matches(text: t, pattern: p) then
      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t
      ()
    else ()
    end if
  else ()
  end if
end function

function fromSource(source: String) -> Unit
  match String.parsePattern(source) with
    case Result.Ok(p) ->
      if String.matches(text: "a", pattern: p) then
        bind s: refinement(t: String) where String.matches(text: t, pattern: p) <- "a"
        ()
      else ()
      end if
    case Result.Error(_) -> ()
  end match
end function

function use() -> Unit
  f(p: "[0-9]+", s: "123")
  ()
end function
"#;
    let (_, diagnostics) = check(source);
    assert!(errors(&diagnostics).is_empty(), "{diagnostics:#?}");
}

#[test]
fn type_predicates_reject_unproved_variable_patterns() {
    let cases = [
        r#"function f(p: String, s: refinement(t: String) where String.matches(text: t, pattern: p)) -> Unit
  ()
end function
"#,
        r#"type P = refinement(p: String) where String.matches(text: "a", pattern: p) and String.isPattern(p)
"#,
        r#"type P = refinement(p: String) where String.isPattern(p) or String.matches(text: "a", pattern: p)
"#,
        r#"function f(p: String, q: String) -> Unit
  if String.isPattern(p) then
    ()
  else
    bind s: refinement(t: String) where String.matches(text: t, pattern: p) <- q
    ()
  end if
end function
"#,
        r#"function f(p: refinement(v: String) where String.isPattern(v), q: String, s: refinement(t: String) where String.matches(text: t, pattern: q)) -> Unit
  ()
end function
"#,
    ];
    for source in cases {
        let (_, diagnostics) = check(source);
        assert_eq!(e0482(&diagnostics).len(), 1, "{source}\n{diagnostics:#?}");
    }
    let (load, diagnostics) = check(cases[1]);
    let diags = e0482(&diagnostics);
    assert!(
        diags[0]
            .helps
            .iter()
            .any(|help| help.message.contains("condition before `String.matches`"))
    );
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "p"
    );
}

#[test]
fn ordinary_pattern_obligations_use_e0482_only_for_pattern_goals() {
    let unknown = "function f(pattern: String, text: String) -> Boolean\n  return String.matches(text: text, pattern: pattern)\nend function\n";
    let (load, diagnostics) = check(unknown);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        diags[0].message,
        "invalid regular expression pattern: cannot prove that the pattern value is valid"
    );
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "pattern"
    );
    assert!(diags[0].secondary.is_empty());
    assert!(
        diags[0]
            .helps
            .iter()
            .any(|help| help.message.contains("String.isPattern(p)"))
    );

    let interpolated = "const bad: String = \"[\"\nfunction f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"${bad}\")\nend function\n";
    let (load, diagnostics) = check(interpolated);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "\"${bad}\""
    );
    assert_eq!(diags[0].secondary.len(), 1);
    assert_eq!(source_at(&load, diags[0].secondary[0].span), "bad");

    let late = "type Pattern = refinement(p: String) where String.isPattern(p)\nconst plain: String = \"[0-9]+\"\nfunction many(ps: List[Pattern]) -> Unit\n  ()\nend function\nfunction use() -> Unit\n  many(ps: [plain])\n  ()\nend function\n";
    let (load, diagnostics) = check(late);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        diags[0].message,
        "invalid regular expression pattern: cannot prove that the pattern value is valid"
    );
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "plain"
    );
    assert_eq!(diags[0].secondary.len(), 1);
    assert!(
        diags[0]
            .helps
            .iter()
            .any(|help| help.message.contains("as the constant's type"))
    );

    let mixed = "function need(s: refinement(p: String) where String.isPattern(p) and String.characterCount(p) < 10) -> Unit\n  ()\nend function\nfunction use() -> Unit\n  need(s: \"[\")\n  ()\nend function\n";
    let (_, diagnostics) = check(mixed);
    assert!(e0482(&diagnostics).is_empty(), "{diagnostics:#?}");
    assert!(
        errors(&diagnostics)
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );

    let is_pattern_call =
        "function f() -> Boolean\n  return String.isPattern(\"[\")\nend function\n";
    let (_, diagnostics) = check(is_pattern_call);
    assert!(errors(&diagnostics).is_empty(), "{diagnostics:#?}");
}

#[test]
fn exhausted_pattern_obligations_report_invalid_constants_as_e0482() {
    let malformed = format!(
        "function probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: \"{}[\")\nend function\n",
        "a".repeat(150)
    );
    let (load, diagnostics) = check(&malformed);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0482],
        "{diagnostics:#?}"
    );
    let diags = e0482(&diagnostics);
    assert_eq!(
        diags[0].message,
        "invalid regular expression pattern: malformed pattern"
    );
    let primary = diags[0].primary.as_ref().unwrap();
    assert_eq!(primary.text, "invalid pattern");
    assert_eq!(source_at(&load, primary.span), "\"");
    assert!(diags[0].secondary.is_empty());

    let size = format!(
        "function probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: \"{}\")\nend function\n",
        "a".repeat(usize::try_from(SIZE_LIMIT).unwrap() + 1)
    );
    let (_, diagnostics) = check(&size);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0482],
        "{diagnostics:#?}"
    );
    assert_eq!(
        e0482(&diagnostics)[0].message,
        format!(
            "invalid regular expression pattern: pattern exceeds the size limit of {SIZE_LIMIT}"
        )
    );

    let depth = format!(
        "function probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: \"{}a{}\")\nend function\n",
        "(".repeat(DEPTH_LIMIT + 1),
        ")".repeat(DEPTH_LIMIT + 1),
    );
    let (_, diagnostics) = check(&depth);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0482],
        "{diagnostics:#?}"
    );
    assert_eq!(
        e0482(&diagnostics)[0].message,
        format!(
            "invalid regular expression pattern: pattern exceeds the nesting depth limit of {DEPTH_LIMIT}"
        )
    );

    let limited_malformed = format!(
        "@proofSteps(1000)\nfunction probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: \"{}[\")\nend function\n",
        "a".repeat(10)
    );
    let (_, diagnostics) = check(&limited_malformed);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0482],
        "{diagnostics:#?}"
    );
    assert_eq!(
        e0482(&diagnostics)[0].message,
        "invalid regular expression pattern: malformed pattern"
    );

    let mut concatenation = String::from("prefix");
    for _ in 0..200 {
        concatenation.push_str(" + \"a\"");
    }
    let constant = format!(
        "const prefix: String = \"(\"\nconst bad: String = {concatenation}\nfunction probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: bad)\nend function\n"
    );
    let (load, diagnostics) = check(&constant);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0482],
        "{diagnostics:#?}"
    );
    let diags = e0482(&diagnostics);
    assert_eq!(
        diags[0].message,
        "invalid regular expression pattern: malformed pattern"
    );
    assert_eq!(
        source_at(&load, diags[0].primary.as_ref().unwrap().span),
        "bad"
    );
    assert_eq!(diags[0].secondary.len(), 2, "{diagnostics:#?}");
    let origins: Vec<&str> = diags[0]
        .secondary
        .iter()
        .map(|label| {
            assert_eq!(label.text, "constant declared here");
            source_at(&load, label.span)
        })
        .collect();
    assert!(origins.contains(&"prefix"), "{origins:?}");
    assert!(origins.contains(&"bad"), "{origins:?}");

    let correct = format!(
        "@proofSteps(100)\nfunction probe(text: String) -> Boolean\n  return String.matches(text: text, pattern: \"{}\")\nend function\n",
        "a".repeat(100)
    );
    let (_, diagnostics) = check(&correct);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0475],
        "{diagnostics:#?}"
    );

    let refined_argument = "@proofSteps(100)\nfunction probe(p: refinement(v: String) where String.isPattern(v)) -> Boolean\n  return String.matches(text: \"a\", pattern: p)\nend function\n";
    let (_, diagnostics) = check(refined_argument);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0475],
        "{diagnostics:#?}"
    );
    assert!(e0482(&diagnostics).is_empty(), "{diagnostics:#?}");
}

fn pipeline_diagnostics(
    source: &str,
) -> (std::sync::Arc<crate::base::SourceTable>, Vec<Diagnostic>) {
    let checked = crate::pipeline::check_text(
        "main.bnt",
        source.as_bytes(),
        crate::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    (checked.sources, checked.diagnostics)
}

#[test]
fn body_annotation_positions_agree_between_annotated_and_plain_forms() {
    let table = [
        (
            "ok_if",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_if_and",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) and n > 0 then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) and n > 0 then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_if_and_r",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if n > 0 and String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if n > 0 and String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_if_paren",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if (String.isPattern(p)) then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if (String.isPattern(p)) then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_elseif",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if n < 0 then\n    ()\n  else if String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if n < 0 then\n    ()\n  else if String.isPattern(p) then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_pipe",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if p |> String.isPattern then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if p |> String.isPattern then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_matches_fact",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) and String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) and String.matches(text: t, pattern: p) then\n    ()\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_bind_bool",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  bind ok <- String.isPattern(p)\n  if ok then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  bind ok <- String.isPattern(p)\n  if ok then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_bind_alias",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind q <- p\n    if String.matches(text: t, pattern: q) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: q) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind q <- p\n    if String.matches(text: t, pattern: q) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_bind_annot",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind q: refinement(v: String) where String.isPattern(v) <- p\n    if String.matches(text: t, pattern: q) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: q) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind q: refinement(v: String) where String.isPattern(v) <- p\n    if String.matches(text: t, pattern: q) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_guard",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  match n with\n    case k if String.isPattern(p) ->\n      if String.matches(text: t, pattern: p) then\n        bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n        ()\n      else ()\n      end if\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  match n with\n    case k if String.isPattern(p) ->\n      if String.matches(text: t, pattern: p) then\n        ()\n      else ()\n      end if\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_list",
            "function f(ps: List[refinement(v: String) where String.isPattern(v)], t: String) -> Unit\n  match ps with\n    case [p, ..rest] ->\n      if String.matches(text: t, pattern: p) then\n        bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n        ()\n      else ()\n      end if\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(ps: List[refinement(v: String) where String.isPattern(v)], t: String) -> Unit\n  match ps with\n    case [p, ..rest] ->\n      if String.matches(text: t, pattern: p) then\n        ()\n      else ()\n      end if\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_fnresult",
            "function g() -> refinement(v: String) where String.isPattern(v)\n  return \"a\"\nend function\nfunction f(t: String) -> Unit\n  bind p <- g()\n  if String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function g() -> refinement(v: String) where String.isPattern(v)\n  return \"a\"\nend function\nfunction f(t: String) -> Unit\n  bind p <- g()\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_parse",
            "function f(a: String, t: String) -> Unit\n  match String.parsePattern(a) with\n    case Result.Ok(p) ->\n      if String.matches(text: t, pattern: p) then\n        bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n        ()\n      else ()\n      end if\n    case Result.Error(_) -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(a: String, t: String) -> Unit\n  match String.parsePattern(a) with\n    case Result.Ok(p) ->\n      if String.matches(text: t, pattern: p) then\n        ()\n      else ()\n      end if\n    case Result.Error(_) -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_parse_try",
            "function f(a: String, t: String) -> Result[Unit, String.PatternError]\n  bind p <- try String.parsePattern(a)\n  if String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else ()\n  end if\n  return Result.Ok(())\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(a: String, t: String) -> Result[Unit, String.PatternError]\n  bind p <- try String.parsePattern(a)\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\n  return Result.Ok(())\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_lambda",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind g <- lambda(u: String)\n      if String.matches(text: u, pattern: p) then\n        bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- u\n        ()\n      else ()\n      end if\n    end lambda\n    g(t)\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    bind g <- lambda(u: String)\n      if String.matches(text: u, pattern: p) then\n        ()\n      else ()\n      end if\n    end lambda\n    g(t)\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
        (
            "ok_return",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    return ()\n  end if\n  if String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    return ()\n  end if\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            false,
        ),
        (
            "ok_return_or",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) or n < 0 then\n    return ()\n  end if\n  if String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) or n < 0 then\n    return ()\n  end if\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            false,
        ),
        (
            "ok_if_eq_true",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) = true then\n    if String.matches(text: t, pattern: p) then\n      bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) = true then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            false,
        ),
        (
            "ok_record_field",
            "record R\n  pat: refinement(v: String) where String.isPattern(v)\nend record\nfunction f(r: R, t: String) -> Unit\n  bind p <- R.pat(r)\n  if String.matches(text: t, pattern: p) then\n    bind s: refinement(x: String) where String.matches(text: x, pattern: p) <- t\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            "record R\n  pat: refinement(v: String) where String.isPattern(v)\nend record\nfunction f(r: R, t: String) -> Unit\n  bind p <- R.pat(r)\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            false,
        ),
    ];
    for (name, annotated, plain, accepted) in table {
        let (_, annotated_diagnostics) = check(annotated);
        let (_, plain_diagnostics) = check(plain);
        let annotated_errors = errors(&annotated_diagnostics);
        let plain_errors = errors(&plain_diagnostics);
        assert_eq!(
            annotated_errors.is_empty(),
            accepted,
            "{name} annotated: {annotated_diagnostics:#?}"
        );
        assert_eq!(
            plain_errors.is_empty(),
            accepted,
            "{name} plain: {plain_diagnostics:#?}"
        );
        assert_eq!(
            annotated_errors.is_empty(),
            plain_errors.is_empty(),
            "{name} pair"
        );
        if !accepted {
            assert!(
                e0482(&annotated_diagnostics).len() == 1,
                "{name} annotated: {annotated_diagnostics:#?}"
            );
            assert!(
                e0482(&plain_diagnostics).len() == 1,
                "{name} plain: {plain_diagnostics:#?}"
            );
        }
    }
}

#[test]
fn syntax_errors_and_fact_limits_stay_as_they_are() {
    for source in [
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    ()\n  else\n    ()\n  end if\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.matches(text: t, pattern: p) then\n    ()\n  else ()\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) or b then\n    if String.matches(text: t, pattern: p) then ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  bind ok <- String.isPattern(p) or b\n  if ok then\n    if String.matches(text: t, pattern: p) then ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\n",
        "function f(p: String, q: String, t: String) -> Unit\n  if String.isPattern(q) then\n    if String.matches(text: t, pattern: p) then ()\n    else ()\n    end if\n  else\n    ()\n  end if\nend function\n",
    ] {
        let (_, diagnostics) = check(source);
        assert_eq!(
            error_codes(&diagnostics),
            vec![C::E0482],
            "{diagnostics:#?}"
        );
    }
    let syntax_forms = [
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    ()\n  else if n < 0 then\n    ()\n  else\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    ()\n  else\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    ()\n  else\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
    ];
    let corrected_forms = [
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    ()\n  else if n < 0 then\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  else\n    ()\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if not String.isPattern(p) then\n    ()\n  else\n    ()\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
        "function f(p: String, t: String, n: Integer, b: Boolean) -> Unit\n  if String.isPattern(p) then\n    ()\n  else\n    ()\n    if String.matches(text: t, pattern: p) then\n      ()\n    else ()\n    end if\n  end if\nend function\n",
    ];
    for source in syntax_forms {
        let (_, diagnostics) = check(source);
        assert!(
            error_codes(&diagnostics).contains(&C::E0201),
            "{diagnostics:#?}"
        );
    }
    for source in corrected_forms {
        let (_, diagnostics) = check(source);
        assert!(
            error_codes(&diagnostics).contains(&C::E0482)
                && !error_codes(&diagnostics).contains(&C::E0201),
            "{diagnostics:#?}"
        );
    }
}

fn error_codes(diagnostics: &[Diagnostic]) -> Vec<C> {
    errors(diagnostics)
        .iter()
        .filter_map(|diagnostic| diagnostic.code)
        .collect()
}

#[test]
fn body_annotation_is_checked_without_other_obligations() {
    let source = "function f(p: String) -> Unit\n  bind _ <- lambda(x: refinement(y: String) where String.matches(text: y, pattern: p))\n    ()\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, resolved, mut out, diagnostics) = check_files(&[("main.bnt", source)], false);
    crate::typeck::test_support::retain_user_refinements(&load.modules, &resolved, &mut out);
    assert!(
        out.refine_obligations.is_empty(),
        "fixture must have no refinement obligations: {:#?}",
        out.refine_obligations
    );
    assert_eq!(e0482(&diagnostics).len(), 1, "{diagnostics:#?}");
}

#[test]
fn match_bound_integer_annotations_are_accepted_and_wrong_values_rejected() {
    for source in [
        "function f(a: Option[Integer]) -> Unit\n  match a with\n    case Option.Some(n) ->\n      bind x: refinement(v: Integer) where v = n <- n\n      ()\n    case Option.None -> ()\n  end match\nend function\n",
        "function g() -> Result[Integer, String]\n  return Result.Ok(1)\nend function\nfunction f() -> Unit\n  match g() with\n    case Result.Ok(n) ->\n      bind x: refinement(v: Integer) where v = n <- n\n      ()\n    case Result.Error(_) -> ()\n  end match\nend function\n",
        "function f(xs: List[Integer]) -> Unit\n  match xs with\n    case [n, ..rest] ->\n      bind x: refinement(v: Integer) where v = n <- n\n      ()\n    case _ -> ()\n  end match\nend function\n",
        "function f(a: Option[Option[Integer]]) -> Unit\n  match a with\n    case Option.Some(Option.Some(n)) ->\n      bind x: refinement(v: Integer) where v = n <- n\n      ()\n    case _ -> ()\n  end match\nend function\n",
        "function g() -> Result[Integer, String]\n  return Result.Ok(1)\nend function\nfunction f() -> Result[Unit, String]\n  bind n <- try g()\n  bind x: refinement(v: Integer) where v = n <- n\n  return Result.Ok(())\nend function\n",
        "function f() -> Unit\n  match Option.Some(1) with\n    case Option.Some(n) ->\n      bind x: refinement(v: Integer) where v = n <- n\n      ()\n    case Option.None -> ()\n  end match\nend function\n",
    ] {
        let (_, diagnostics) = check(source);
        assert!(
            errors(&diagnostics).is_empty(),
            "{source}\n{diagnostics:#?}"
        );
    }
    let wrong = "function f(a: Option[Integer]) -> Unit\n  match a with\n    case Option.Some(n) ->\n      bind x: refinement(v: Integer) where v = n <- 5\n      ()\n    case _ -> ()\n  end match\nend function\n";
    let (_, diagnostics) = check(wrong);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0474],
        "{diagnostics:#?}"
    );
}

#[test]
fn pattern_edits_forbid_meaning_changes_and_fix_dialect_at_once() {
    for pattern in ["a+*", "a?*", "a?+", "a{2}{3}"] {
        let source = format!(
            "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"{pattern}\")\nend function\n"
        );
        let (_, diagnostics) = check(&source);
        let diags = e0482(&diagnostics);
        assert_eq!(diags.len(), 1, "{pattern}: {diagnostics:#?}");
        assert!(
            diags[0].helps[0].edits.is_empty(),
            "{pattern}: {:#?}",
            diags[0].helps
        );
    }
    for (pattern, expected) in [
        ("a**", "a*"),
        ("a++", "a+"),
        ("a??", "a?"),
        ("a*?", "a*"),
        ("a+?", "a+"),
        ("a*+", "a*"),
    ] {
        let source = format!(
            "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"{pattern}\")\nend function\n"
        );
        let (_, diagnostics) = check(&source);
        let diags = e0482(&diagnostics);
        assert_eq!(diags.len(), 1, "{pattern}: {diagnostics:#?}");
        let edits = &diags[0].helps[0].edits;
        assert_eq!(edits.len(), 1, "{pattern}");
        let mut fixed = source.clone();
        let span = edits[0].span;
        let start = usize::try_from(span.start.0).unwrap();
        let end = usize::try_from(span.end.0).unwrap();
        fixed.replace_range(start..end, &edits[0].replacement);
        assert!(
            fixed.contains(&format!("pattern: \"{expected}\"")),
            "{pattern}: {fixed}"
        );
    }

    for (pattern, source_pattern, expected_edits) in [
        (
            "^\\d+$",
            "\"^\\\\d+$\"",
            vec![("^", ""), ("\\\\d", "[0-9]"), ("$", "")],
        ),
        (
            "\\d{3}-\\d{4}",
            "\"\\\\d{3}-\\\\d{4}\"",
            vec![("\\\\d", "[0-9]"), ("\\\\d", "[0-9]")],
        ),
    ] {
        let source = format!(
            "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: {source_pattern})\nend function\n"
        );
        let (load, diagnostics) = check(&source);
        let diags = e0482(&diagnostics);
        assert_eq!(diags.len(), 1, "{pattern}: {diagnostics:#?}");
        let edits = &diags[0].helps[0].edits;
        assert_eq!(edits.len(), expected_edits.len(), "{pattern}");
        for (edit, (span, replacement)) in edits.iter().zip(&expected_edits) {
            assert_eq!(source_at(&load, edit.span), *span, "{pattern}");
            assert_eq!(&edit.replacement, replacement, "{pattern}");
        }
        let mut fixed = source;
        for edit in edits.iter().rev() {
            let start = usize::try_from(edit.span.start.0).unwrap();
            let end = usize::try_from(edit.span.end.0).unwrap();
            fixed.replace_range(start..end, &edit.replacement);
        }
        let (_, fixed_diagnostics) = check(&fixed);
        assert!(
            errors(&fixed_diagnostics).is_empty(),
            "{pattern}: {fixed}\n{fixed_diagnostics:#?}"
        );
    }

    let escaped = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"^a\\\\$\")\nend function\n";
    let (load, diagnostics) = check(escaped);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let edits = &diags[0].helps[0].edits;
    assert_eq!(edits.len(), 1);
    assert_eq!(source_at(&load, edits[0].span), "^");
    assert_eq!(edits[0].replacement, "");

    let raw = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: r\"\\d+\")\nend function\n";
    let (load, diagnostics) = check(raw);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    let edits = &diags[0].helps[0].edits;
    assert_eq!(edits.len(), 1);
    assert_eq!(source_at(&load, edits[0].span), "\\d");
    assert_eq!(edits[0].replacement, "[0-9]");
}

#[test]
fn interpolated_pattern_expression_is_evaluated_after_hoisting() {
    let source = "function f(t: String) -> Boolean\n  return String.matches(text: t, pattern: \"${\"a\"}[\")\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (sources, diagnostics) = pipeline_diagnostics(source);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        diags[0].message,
        "invalid regular expression pattern: malformed pattern"
    );
    let primary = diags[0].primary.as_ref().unwrap();
    assert_eq!(
        std::str::from_utf8(
            &sources.get(primary.span.file).unwrap().text()[usize::try_from(primary.span.start.0)
                .unwrap()
                ..usize::try_from(primary.span.end.0).unwrap()]
        )
        .unwrap(),
        "\"${\"a\"}[\""
    );
}

#[test]
fn untyped_lambda_argument_in_predicate_is_e0469() {
    let source = "function f() -> Unit\n  bind g <- lambda(n)\n    bind a: refinement(x: String) where String.matches(text: x, pattern: n) <- \"a\"\n    bind b: refinement(x: String) where String.isPattern(n) <- \"a\"\n    bind c: refinement(x: String) where String.charactersIn(text: n, minimum: '0', maximum: '9') <- \"1\"\n    ()\n  end lambda\n  g(1)\n  ()\nend function\n";
    let (_, diagnostics) = check(source);
    let codes = error_codes(&diagnostics);
    assert_eq!(
        codes,
        vec![C::E0469, C::E0469, C::E0469],
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn nested_quantifier_edits_ignore_escapes_and_character_classes() {
    for (source_pattern, expected) in [
        (r#"r"\**a**""#, r#"r"\**a*""#),
        (r#""[*+]a**""#, r#""[*+]a*""#),
    ] {
        let source = format!(
            "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: {source_pattern})\nend function\n"
        );
        let (_, diagnostics) = check(&source);
        let diags = e0482(&diagnostics);
        assert_eq!(diags.len(), 1, "{source_pattern}: {diagnostics:#?}");
        let edits = &diags[0].helps[0].edits;
        assert_eq!(edits.len(), 1, "{source_pattern}: {:#?}", diags[0].helps);
        let mut fixed = source;
        let span = edits[0].span;
        let start = usize::try_from(span.start.0).unwrap();
        let end = usize::try_from(span.end.0).unwrap();
        fixed.replace_range(start..end, &edits[0].replacement);
        assert!(
            fixed.contains(&format!("pattern: {expected}")),
            "{source_pattern}: {fixed}"
        );
    }
    // 重ねた記号の並びを直しても、後ろの誤りが残るときは案内を出さない。
    let trailing = "function f() -> Boolean\n  return String.matches(text: \"a\", pattern: \"a**b++\")\nend function\n";
    let (_, diagnostics) = check(trailing);
    let diags = e0482(&diagnostics);
    assert_eq!(diags.len(), 1, "{diagnostics:#?}");
    assert!(diags[0].helps[0].edits.is_empty(), "{:#?}", diags[0].helps);
}

#[test]
fn known_invalid_patterns_are_e0482_before_proof_regardless_of_facts() {
    let contradictory = "function f(n: refinement(v: Integer) where v < 0 and 0 <= v, s: String) -> Boolean\n  return String.matches(text: s, pattern: \"a**\")\nend function\n";
    let cases = [
        contradictory.to_string(),
        "const bad: String = \"a**\"\nfunction f(n: refinement(v: Integer) where v < 0 and 0 <= v, s: String) -> Boolean\n  return String.matches(text: s, pattern: bad)\nend function\n".to_string(),
        "function f(n: refinement(v: Integer) where v < 0 and 0 <= v, s: String) -> Boolean\n  return String.matches(text: s, pattern: \"a*\" + \"*\")\nend function\n".to_string(),
        "function f(n: refinement(v: Integer) where v < 0 and 0 <= v, s: String) -> Boolean\n  return String.matches(text: s, pattern: \"${\"a*\"}*\")\nend function\n".to_string(),
        "function f(s: String) -> Boolean\n  return String.matches(text: s, pattern: \"a**\")\nend function\n".to_string(),
        "@proofSteps(1)\nfunction f(n: refinement(v: Integer) where v < 0 and 0 <= v, s: String) -> Boolean\n  return String.matches(text: s, pattern: \"a**\")\nend function\n".to_string(),
    ];
    for (index, source) in cases.iter().enumerate() {
        let (_, diagnostics) = check(source);
        let codes = error_codes(&diagnostics);
        assert_eq!(codes, vec![C::E0482], "case {index}: {diagnostics:#?}");
    }
    let accepted =
        "function f() -> Boolean\n  return String.isPattern(text: \"a**\")\nend function\n";
    let (_, diagnostics) = check(accepted);
    assert!(errors(&diagnostics).is_empty(), "{diagnostics:#?}");
    let predicate = crate::types::refine::Pred::Compare {
        sort: crate::types::refine::Sort::Boolean,
        op: crate::types::refine::Comparison::Eq,
        left: crate::types::refine::regex_pattern_app(crate::types::refine::Term::String(
            "a**".into(),
        )),
        right: crate::types::refine::Term::Boolean(true),
    };
    let value = crate::proof::steps::with_meter(u64::MAX, crate::proof::steps::NoRecord, |meter| {
        crate::proof::closed::closed_true(&predicate, crate::proof::steps::Phase::Search, meter)
    });
    assert_eq!(value.0, Ok(false));
}
