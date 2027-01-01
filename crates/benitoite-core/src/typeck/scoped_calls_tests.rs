//! 単一対象の標準署名の具体化を、実際の本体の型検査で確かめる（設計書 02-05）。
// 関門: 対象の型から潜在効果へ同じ範囲を渡し、具体化の失敗を内部診断にする契約を守る。
// 既存の登録に Single がなく、通常の統合検査ではこの経路に入らない。
// 読み込み・名前解決・制約生成・solver は本物を使い、本番の登録や差し込み口を増やさない。
#![allow(clippy::unwrap_used, clippy::panic)]

use super::context::{Body, lift};
use super::decls::{Decls, Scope};
use super::{TypeckOutput, collect_declarations, generate};
use crate::diag::data::{ScopeDefinition, ScopeRange};
use crate::diag::{Diagnostic, ReportKind};
use crate::resolve::test_support::resolve_files;
use crate::syntax::ast::Item;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId, RangeIndex};
use crate::types::scope::{Kind, PathPattern, Range};
use crate::types::signature::{IoShape, RangeAdmission, RangeSignature};
use crate::types::{EffectName, EffectSet, Ty, TyCon};

/// E0519 の `data` の Scope の値。理由・番号・上限は人向けの注記でなくここから読む。
fn scope_data(diagnostic: &Diagnostic) -> Option<&crate::diag::data::ScopeData> {
    match diagnostic.data.as_deref() {
        Some(crate::diag::data::DiagData::Scope(data)) => Some(data),
        Some(crate::diag::data::DiagData::MissingArms(_)) | None => None,
    }
}

const ALL_SCOPE: ScopeRange = ScopeRange::Fixed(crate::types::scope::expr::RangeExpr::TOP);

/// E0519 の理由の名前。
fn scope_reason(diagnostic: &Diagnostic) -> Option<&'static str> {
    scope_data(diagnostic).map(|data| data.reason.name())
}

/// E0519 の人向けの文（主文・ラベル・注記・修正案）に、比較のための内部の語と、主モジュールの
/// 空の名前による先頭の点が残っていないこと。
fn assert_plain_scope_text(diagnostic: &Diagnostic) {
    let texts = std::iter::once(diagnostic.message.as_str())
        .chain(diagnostic.primary.iter().map(|label| label.text.as_str()))
        .chain(diagnostic.secondary.iter().map(|label| label.text.as_str()))
        .chain(diagnostic.notes.iter().map(String::as_str))
        .chain(diagnostic.helps.iter().map(|help| help.message.as_str()));
    for text in texts {
        for word in [
            "requiredUpperBound",
            "knownUpperBound",
            "uncoveredAtom",
            "surface preorder",
        ] {
            assert!(!text.contains(word), "{word}: {text}");
        }
        assert!(
            !text
                .as_bytes()
                .windows(3)
                .any(|w| matches!(w, [b'`', b'.', next] if next.is_ascii_alphabetic())),
            "leading dot: {text}"
        );
    }
}

// 起点の解決先が等しくても、型と効果の契約は起点の名前で区別する。
// 型検査の公開境界で、値の部分型と効果の包含を同じ範囲で確かめる。
#[test]
fn different_bases_are_not_identified_even_when_equal() {
    use crate::diag::DiagCode as C;
    use crate::types::scope::Path;
    use crate::types::scope::expr::{PathBase, PathEnv, RangeExpr};

    let env = PathEnv::new(
        Path::parse("/").unwrap(),
        Path::parse("/").unwrap(),
        None,
        None,
        None,
        None,
    )
    .unwrap();
    let exact = PathPattern::parse("/data/a").unwrap();
    assert_eq!(
        RangeExpr::Based(PathBase::Root, exact.clone()).resolve(&env),
        RangeExpr::Based(PathBase::Cwd, exact).resolve(&env),
    );
    let rows = [
        // Lean: RangeExpr.Covers (.based)。
        ("same root", "{root}/data/a", Some("{root}/data/**"), true),
        // Lean: RangeExpr.Covers (.based), root と cwd は異なる。
        (
            "equal resolution, different bases",
            "{root}/data/a",
            Some("{cwd}/data/**"),
            false,
        ),
        // Lean: RangeExpr.Covers, based と absolute は異なる。
        (
            "absolute destination",
            "{root}/data/a",
            Some("/data/**"),
            false,
        ),
        // Lean: RangeExpr.Covers, absolute と based は異なる。
        ("absolute source", "/data/a", Some("{root}/data/**"), false),
        // Lean: RangeExpr.top_covers。
        ("based to top", "{root}/data/a", None, true),
        // Lean: RangeExpr.Covers (.secrets)。
        ("secrets itself", "{secrets}", Some("{secrets}"), true),
        // Lean: RangeExpr.top_covers。
        ("secrets to top", "{secrets}", None, true),
        // Lean: RangeExpr.Covers, secrets と based は異なる。
        ("secrets to based", "{secrets}", Some("{root}/**"), false),
    ];
    for (name, from, to, accepted) in rows {
        let parse = |text| crate::types::scope::text::parse_pattern_text(Kind::Path, text).unwrap();
        let path = |expr| {
            Ty::Con(
                TyCon::Builtin(BuiltinTypeId::PATH_IN),
                vec![],
                RangeIndex::fixed_expr(expr),
            )
        };
        let source = path(parse(from));
        let destination = path(to.map(parse).unwrap_or(RangeExpr::TOP));
        // Lean: Ty.LeQ.scoped, RangeIx.Covers。範囲の持ち主の型検査の公開境界で比べる。
        let decomposed =
            super::refine_check::decompose(&source, &destination, &crate::base::BindingMap::new());
        assert_eq!(
            decomposed.is_ok(),
            accepted,
            "{name}/subtype: {decomposed:?}"
        );

        let to = to.map(|text| format!("[\"{text}\"]")).unwrap_or_default();
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nfunction sample(action: function() -> Unit uses File.Read[\"{from}\"]) -> Unit uses File.Read{to}\n return action()\nend function\n"
        );
        let (_, _, _, diagnostics) =
            super::test_support::check_files(&[("based-cover.bnt", &source)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if accepted {
            assert!(errors.is_empty(), "{name}/effect: {diagnostics:#?}");
        } else {
            assert!(!errors.is_empty(), "{name}/effect: unexpectedly accepted");
            assert!(
                errors
                    .iter()
                    .all(|d| d.code == Some(C::E0519) && d.kind != ReportKind::Internal),
                "{name}/effect: {diagnostics:#?}"
            );
        }
    }
}

// 隣接するポートの原子を合わせれば覆えても、被覆は一原子ずつ判定する。
// 範囲の単体判定だけでは、効果の列をまとめて扱う退行を検出できない。
#[test]
fn split_cover_is_not_inferred() {
    use crate::diag::DiagCode as C;
    let rows = [
        // Lean: Eff.Covers, Atom.Covers, RangeExpr.Covers（和を作らない）。
        (
            "split ports",
            "Http.Connect[\"api.example.com\", 0..4], Http.Connect[\"api.example.com\", 5..9]",
            false,
        ),
        // Lean: Eff.Covers, Atom.Covers（後の一原子で全体を覆う）。
        (
            "whole in second atom",
            "Http.Connect[\"api.example.com\", 0..4], Http.Connect[\"api.example.com\", 0..9]",
            true,
        ),
        // Lean: RangeExpr.top_covers。
        ("top", "Http.Connect", true),
    ];
    for (name, uses, accepted) in rows {
        let source = format!(
            "import Benitoite.Unofficial.Network.Http\nfunction sample(action: function() -> Unit uses Http.Connect[\"api.example.com\", 0..9]) -> Unit uses {uses}\n return action()\nend function\n"
        );
        let (_, _, _, diagnostics) =
            super::test_support::check_files(&[("split-cover.bnt", &source)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if accepted {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        } else {
            assert!(!errors.is_empty(), "{name}: unexpectedly accepted");
            assert!(
                errors
                    .iter()
                    .all(|d| d.code == Some(C::E0519) && d.kind != ReportKind::Internal),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

// 型検査の公開出力で、解決した式を効果・値型・別名の具体化まで保つ。
// 解決だけの試験では fixed の読者が式を捨てる退行に届かない。
#[test]
fn based_index_reaches_typed_effect() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    let cases = [
        // Lean: parsePathPatternText, RangeExpr.FitsKind
        (
            "data/**",
            Some(RangeExpr::Based(
                PathBase::Root,
                PathPattern::parse("/data/**").unwrap(),
            )),
        ),
        // Lean: pathBasePrefixes, parseBasedRest
        (
            "{cwd}/out/**",
            Some(RangeExpr::Based(
                PathBase::Cwd,
                PathPattern::parse("/out/**").unwrap(),
            )),
        ),
        // Lean: parsePathPatternText (.secrets), RangeExpr.FitsKind
        ("{secrets}", Some(RangeExpr::Secrets)),
        // Lean: parseBasedRest（親要素を拒否）
        ("a/../b", None),
    ];
    for (pattern, expected) in cases {
        let source = format!(
            r#"import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
type Selected[range R: path] = Scope.PathIn[R]
function sample(path: Scope.PathIn["{pattern}"], selected: Selected["{pattern}"]) -> Scope.PathIn["{pattern}"] uses File.Read["{pattern}"]
 return path
end function
"#
        );
        let checked = crate::pipeline::check_text(
            "based-index.bnt",
            source.as_bytes(),
            crate::pipeline::CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let Some(expected) = expected else {
            assert!(
                checked
                    .diagnostics
                    .iter()
                    .any(|d| d.code == Some(crate::diag::DiagCode::E0520)),
                "{:?}",
                checked.diagnostics
            );
            assert!(checked.program.is_none());
            continue;
        };
        assert!(
            !checked.diagnostics.iter().any(Diagnostic::is_error),
            "{:?}",
            checked.diagnostics
        );
        let program = checked.program.unwrap();
        let (binding, _) = program
            .resolved
            .bindings
            .iter()
            .find(|(_, b)| b.name == "sample")
            .unwrap();
        let scheme = program.types.decl_types.get(binding).unwrap();
        let index = RangeIndex::fixed_expr(expected);
        let path = Ty::Con(
            TyCon::Builtin(BuiltinTypeId::PATH_IN),
            vec![],
            index.clone(),
        );
        assert_eq!(scheme.params, vec![path.clone(), path.clone()], "{pattern}");
        assert_eq!(scheme.ret, path, "{pattern}");
        assert_eq!(
            scheme.effects.names,
            vec![EffectName::Builtin(BuiltinEffectId::FILE_READ, index)],
            "{pattern}"
        );
    }
}

fn fixture(
    source: &str,
    fail_instantiation: bool,
) -> (TypeckOutput, Vec<Diagnostic>, crate::base::NodeId, Vec<Ty>) {
    let source =
        format!("import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Scope\n{source}");
    let (load, resolved, _) = resolve_files(&[("single-target.bnt", &source)]);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let (out, diagnostics) =
        collect_declarations(&load.modules, &load.asts, &load.sources, &resolved);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let mut decls = Decls::new(&load.modules, &load.asts, &load.sources, &resolved);
    decls.out = out;
    let binding = resolved.stdlib("Benitoite.IO.File.readText").unwrap();
    // テストの宣言表だけに仮の Single 署名を置く。大域の組み込み表は変えない。
    let mut scheme = decls.out.decl_types.get(binding).unwrap().clone();
    scheme.params = vec![Ty::Con(
        TyCon::Builtin(BuiltinTypeId::PATH_IN),
        vec![],
        RangeIndex::var(0),
    )];
    scheme.effects = EffectSet {
        names: vec![EffectName::Builtin(
            BuiltinEffectId::FILE_READ,
            RangeIndex::var(0),
        )],
        ..EffectSet::empty()
    };
    let signature = RangeSignature {
        kinds: vec![Kind::Path],
        admission: RangeAdmission::Any,
        shape: IoShape::Single {
            kind: Kind::Path,
            position: 0,
        },
    };
    assert!(signature.signature_valid(&scheme, true));
    decls.out.decl_types.insert(binding, scheme);
    decls
        .out
        .range_signatures
        .insert(binding, signature.clone());
    decls.scope_inputs = super::scope::Inputs::collect(
        &load.asts,
        &load.modules,
        &resolved,
        &decls.out.decl_types,
        &decls.out.impls,
    );
    decls.out.scope_inputs = std::mem::take(&mut decls.scope_inputs).finish();
    let function = load
        .asts
        .iter()
        .flat_map(|ast| &ast.decls)
        .find_map(|top| match &top.item {
            Item::Fn(function) if function.name.text == "sample" => Some(function),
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
        .unwrap();
    let head = resolved
        .refs
        .iter()
        .find_map(|(node, target)| (*target == binding).then_some(node))
        .unwrap();
    if fail_instantiation {
        let owner = *resolved.decls.get(function.id).unwrap();
        let scheme = decls.out.decl_types.get(owner).unwrap().clone();
        let module = resolved.bindings.get(owner).unwrap().module;
        let mut body = Body::new(&mut decls, module, Scope::default(), scheme);
        body.push_value_context(super::infer::ValueCtxEntry::Fact {
            pred: crate::types::refine::Pred::True,
            append: true,
        });
        for (parameter, ty) in function.params.iter().zip(body.scheme.params.clone()) {
            body.locals
                .insert(*resolved.decls.get(parameter.id).unwrap(), lift(&ty));
        }
        body.block(function.body.as_ref().unwrap());
        // 形の取得時は有効だった宣言を破損させ、解決時の再具体化だけを失敗させる。
        let mut invalid = signature;
        invalid.kinds.clear();
        body.decls.out.range_signatures.insert(binding, invalid);
        body.solve();
        body.finish();
    } else {
        generate::check_function(&mut decls, function);
    }
    let captured = resolved
        .decls
        .iter()
        .filter_map(|(node, binding)| {
            (resolved.bindings.get(*binding).unwrap().name == "captured")
                .then(|| decls.out.expr_types.get(node).cloned())
                .flatten()
        })
        .collect();
    (decls.out, decls.diagnostics, head, captured)
}

#[test]
fn single_target_io_uses_argument_or_expected_input_and_defaults_to_top() {
    let narrow = Range::Path(PathPattern::parse("/data/**").unwrap());
    for (source, expected) in [
        (
            r#"function sample(path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
 return File.readText(path: path)
end function"#,
            narrow.clone(),
        ),
        (
            r#"function sample() -> function(path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
 return File.readText
end function"#,
            narrow,
        ),
        (
            r#"function sample() -> Unit
 bind read <- File.readText
end function"#,
            Range::Top,
        ),
    ] {
        let (out, diagnostics, head, _) = fixture(source, false);
        assert!(
            !diagnostics.iter().any(Diagnostic::is_error),
            "{source}\n{diagnostics:?}"
        );
        assert_eq!(
            out.call_ranges.get(head),
            Some(&vec![RangeIndex::fixed(expected.clone())])
        );
        let Ty::Fn(function) = out.expr_types.get(head).unwrap() else {
            panic!("operation head must retain a function type");
        };
        assert_eq!(
            function.params,
            [Ty::Con(
                TyCon::Builtin(BuiltinTypeId::PATH_IN),
                vec![],
                RangeIndex::fixed(expected.clone()),
            )]
        );
        assert_eq!(
            function.effects.names,
            [EffectName::Builtin(
                BuiltinEffectId::FILE_READ,
                RangeIndex::fixed(expected),
            )]
        );
        assert!(function.effects.vars.is_empty());
    }

    let (_, diagnostics, _, _) = fixture(
        r#"function sample(path: Scope.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
 return File.readText(path: path)
end function"#,
        true,
    );
    assert!(
        diagnostics.iter().any(|diagnostic| {
            diagnostic.is_error()
                && diagnostic.kind == ReportKind::Internal
                && diagnostic.notes.iter().any(|note| {
                    note.contains("single-target operation scope instantiation was incomplete")
                })
        }),
        "{diagnostics:?}"
    );
}

// 関門: 節の引数の添字を、節や宣言上限から逆算せず保護本体から選ぶ。
// 登録済み操作には範囲変数がないため、上の本物の型検査の準備を共用する。
#[test]
fn handler_clause_index_comes_from_inferred_protected_body() {
    let narrow = Range::Path(PathPattern::parse("/data/a").unwrap());
    let cases = [
        (
            "single",
            "path: Scope.PathIn[\"/data/a\"]",
            "bind _ <- File.readText(path: path)\n1",
            "",
            narrow,
        ),
        (
            "multiple",
            "path: Scope.PathIn[\"/data/a\"], other: Scope.PathIn[\"/data/b\"]",
            "bind _ <- File.readText(path: path)\nbind _ <- File.readText(path: other)\n1",
            "",
            Range::Top,
        ),
        (
            "absent",
            "other: function() -> Unit uses File.Write[\"/data/a\"]",
            "other()\n1",
            "",
            Range::Top,
        ),
        (
            "row",
            "path: Scope.PathIn[\"/data/a\"], action: function() -> Unit uses E",
            "bind _ <- File.readText(path: path)\naction()\n1",
            "[effect E]",
            Range::Top,
        ),
        (
            "top",
            "path: Scope.PathIn",
            "bind _ <- File.readText(path: path)\n1",
            "",
            Range::Top,
        ),
    ];
    for (label, params, body, generics, expected) in cases {
        let source = format!(
            "function sample{generics}({params}) -> Integer uses IO.All{}\n return handle\n{body}\nwith\n case File.readText(captured) -> resume(Result.Ok(\"\"))\nend handle\nend function",
            if generics.is_empty() { "" } else { ", E" }
        );
        let (_, diagnostics, _, captured) = fixture(&source, false);
        assert!(
            !diagnostics.iter().any(Diagnostic::is_error),
            "{label}: {diagnostics:?}"
        );
        assert_eq!(
            captured,
            [Ty::Con(
                TyCon::Builtin(BuiltinTypeId::PATH_IN),
                vec![],
                RangeIndex::fixed(expected)
            )],
            "{label}"
        );
    }
}

#[test]
fn handler_index_waits_for_surrounding_inference() {
    let source = r#"function sample(path: Scope.PathIn["/data/a"], outside: function() -> Integer uses File.Read["/other/**"]) -> Integer uses IO.All
 bind run <- lambda(f)
  return handle
   bind _ <- File.readText(path: path)
   f()
  with
   case File.readText(captured) -> resume(Result.Ok(""))
  end handle
 end lambda
 return run(outside)
end function"#;
    let (_, diagnostics, _, captured) = fixture(source, false);
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:?}"
    );
    assert_eq!(
        captured,
        [Ty::Con(
            TyCon::Builtin(BuiltinTypeId::PATH_IN),
            vec![],
            RangeIndex::TOP
        )]
    );
}

#[test]
fn handler_defaults_follow_effect_dependencies_and_children_finish_first() {
    // 関門: 後で生成される別の節からも保護本体へ効果が届く。
    // 以前の入れ子・通常適用の例では、この遅い流入を確かめられない。
    let later_clause = r#"effect Ask
 function ask() -> Integer
end effect
function sample(path: Scope.PathIn["/data/a"], other: Scope.PathIn["/data/b"]) -> Integer uses IO.All
 bind run <- lambda(f)
  return handle
   bind _ <- File.readText(path: path)
   f()
  with
   case File.readText(captured) -> resume(Result.Ok(""))
  end handle
 end lambda
 return handle ask() with
  case ask() -> resume(run(lambda()
   bind _ <- File.readText(path: other)
   return 1
  end lambda))
 end handle
end function"#;
    let plain_call = later_clause
        .replace(
            "return handle ask() with\n  case ask() -> resume(run(lambda()",
            "return run(lambda()",
        )
        .replace("end lambda))\n end handle", "end lambda)");
    let cases = [
        ("later clause call", later_clause, Range::Top),
        ("plain later call", plain_call.as_str(), Range::Top),
        (
            "nested clauses",
            r#"effect Ask
 function ask() -> Integer
end effect
effect Next
 function next() -> Integer
end effect
function sample(path: Scope.PathIn["/data/a"], other: Scope.PathIn["/data/b"]) -> Integer uses IO.All
 return handle
  bind _ <- File.readText(path: path)
  handle ask() with
   case ask() -> handle next() with
    case next() ->
     bind _ <- File.readText(path: other)
     resume(1)
   end handle
  end handle
 with
  case File.readText(captured) -> resume(Result.Ok(""))
 end handle
end function"#,
            Range::Top,
        ),
        (
            "outside operation value",
            r#"function sample() -> Integer uses IO.All
 bind read <- File.readText
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: "/data/a")
 return handle
  match checked with
   case Result.Ok(path) -> bind _ <- read(path: path)
   case Result.Error(_) -> ()
  end match
  1
 with
  case File.readText(captured) -> resume(Result.Ok(""))
 end handle
end function"#,
            Range::Path(PathPattern::parse("/data/**").unwrap()),
        ),
        (
            "unused lambda",
            r#"function sample() -> Integer uses IO.All
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: "/data/a")
 return handle
  bind unused <- lambda()
   return match checked with
    case Result.Ok(path) -> File.readText(path: path)
    case Result.Error(_) -> Result.Ok("")
   end match
  end lambda
  1
 with
  case File.readText(captured) ->
   match checked with
    case Result.Ok(path) ->
     bind _: Scope.PathIn <- path
     resume(Result.Ok(""))
    case Result.Error(_) -> resume(Result.Ok(""))
   end match
 end handle
end function"#,
            Range::Top,
        ),
    ];
    for (label, source, expected) in cases {
        let (_, diagnostics, _, captured) = fixture(source, false);
        assert!(
            !diagnostics.iter().any(Diagnostic::is_error),
            "{label}: {diagnostics:?}"
        );
        assert_eq!(
            captured,
            [Ty::Con(
                TyCon::Builtin(BuiltinTypeId::PATH_IN),
                vec![],
                RangeIndex::fixed(expected)
            )],
            "{label}"
        );
    }

    // Top の引数を狭い範囲で扱う節は拒否する。/data/b の値が /data/a に化けない。
    let narrow_capture = later_clause.replace(
        "case File.readText(captured) -> resume(Result.Ok(\"\"))",
        "case File.readText(captured) ->\n    bind _: Scope.PathIn[\"/data/a\"] <- captured\n    resume(Result.Ok(\"\"))",
    );
    let (_, diagnostics, _, _) = fixture(&narrow_capture, false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    assert!(!errors.is_empty(), "a Top capture must not fit /data/a");
    assert!(
        errors.iter().all(|diagnostic| diagnostic
            .code
            .is_some_and(|code| code.info().id == "E0401")),
        "{diagnostics:?}"
    );
}

fn only_e0519(errors: &[&Diagnostic]) -> bool {
    !errors.is_empty()
        && errors.iter().all(|diagnostic| {
            diagnostic.is_error()
                && diagnostic.code == Some(crate::diag::DiagCode::E0519)
                && diagnostic.kind != ReportKind::Internal
        })
}

// 関門: 固定の Top が範囲変数を覆わないことを、Lean の `Atom.Covers`
// （`L/Atoms.lean`）と同じ判定で守る。`uses File.Read`（Top）を宣言した関数が、
// 範囲パラメータ R を範囲に持つ開いた組み込みへ値を渡す呼び出しは E0519 のままで、
// 呼出し元が同じ範囲変数を宣言していれば受理する。
#[test]
fn top_caller_with_range_variable_follows_lean() {
    let cases = [
        (
            "top does not cover the caller's range variable",
            r#"function sample[range R: path](path: Scope.PathIn[R]) -> String uses File.Read
  bind _ <- File.readText(path: path)
  return ""
end function"#,
            true,
        ),
        (
            "the caller's range variable covers itself",
            r#"function sample[range R: path](path: Scope.PathIn[R]) -> String uses File.Read[R]
  bind _ <- File.readText(path: path)
  return ""
end function"#,
            false,
        ),
    ];
    for (label, source, rejected) in cases {
        let (out, diagnostics, head, _) = fixture(source, false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .collect();
        if rejected {
            assert!(only_e0519(&errors), "{label}: {diagnostics:?}");
        } else {
            assert!(errors.is_empty(), "{label}: {diagnostics:?}");
            assert_eq!(
                out.call_ranges.get(head),
                Some(&vec![RangeIndex::var(0)]),
                "{label}"
            );
        }
    }
}

// 関門: 範囲を推論する向き（範囲は引数の型から一度だけ選び、結果型や宣言した効果から
// 逆算しない）で、match の腕の束縛を開いた範囲の組み込みへ渡す形を読む。腕の
// 束縛の型が対象の型の範囲変数 R なので受理し、範囲変数を含まない型（Top）や
// 呼出し元が覆わない固定の範囲、Top の効果では E0519 で断る。
#[test]
fn match_binding_to_open_builtin_follows_o074() {
    let table = |uses: &str, scrutinee: &str| {
        format!(
            r#"function sample[range R: path](values: Option[{scrutinee}]) -> String uses {uses}
  match values with
    case Option.Some(path) -> bind _ <- File.readText(path: path)
    case Option.None -> ()
  end match
  return ""
end function"#
        )
    };
    let (out, diagnostics, head, _) = fixture(&table("File.Read[R]", "Scope.PathIn[R]"), false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:?}"
    );
    assert_eq!(
        out.call_ranges.get(head),
        Some(&vec![RangeIndex::var(0)]),
        "the arm binding carries the scrutinee's range variable"
    );
    for (label, source) in [
        (
            "a Top scrutinee does not give the caller's range",
            table("File.Read[R]", "Scope.PathIn"),
        ),
        (
            "a fixed caller scope does not cover the arm binding's range variable",
            table("File.Read[\"/other/**\"]", "Scope.PathIn[R]"),
        ),
        (
            "Top uses does not cover the arm binding's range variable",
            table("File.Read", "Scope.PathIn[R]"),
        ),
    ] {
        let (_, diagnostics, _, _) = fixture(&source, false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .collect();
        assert!(only_e0519(&errors), "{label}: {diagnostics:?}");
    }
}

// 関門: 呼び出しの結果の型が範囲変数を持てば、開いた範囲の組み込みへの引数として
// その範囲を使う。結果型が Top なら、宣言した効果から範囲を逆算せず E0519 で断る
// （設計書 02-05「Inputs for mandatory Scope checking」）。
#[test]
fn call_result_to_open_builtin_follows_o074() {
    let header = r#"function pick[range Q: path](first: Scope.PathIn[Q], second: Scope.PathIn[Q]) -> Scope.PathIn[Q]
  return first
end function
function make(path: Scope.PathIn) -> Scope.PathIn
  return path
end function
"#;
    let with_range = format!(
        r#"{header}function sample[range R: path](first: Scope.PathIn[R], second: Scope.PathIn[R]) -> String uses File.Read[R]
  bind _ <- File.readText(path: pick(first: first, second: second))
  return ""
end function"#
    );
    let (out, diagnostics, head, _) = fixture(&with_range, false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:?}"
    );
    assert_eq!(
        out.call_ranges.get(head),
        Some(&vec![RangeIndex::var(0)]),
        "the range-variable result keeps R"
    );

    let top_result = format!(
        r#"{header}function sample[range R: path](first: Scope.PathIn[R], top: Scope.PathIn) -> String uses File.Read[R]
  bind _ <- File.readText(path: make(path: top))
  return ""
end function"#
    );
    let (_, diagnostics, _, _) = fixture(&top_result, false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    assert!(
        only_e0519(&errors),
        "a Top result must not take the caller's range from the uses annotation: {diagnostics:?}"
    );

    let top_caller = format!(
        r#"{header}function sample(first: Scope.PathIn, top: Scope.PathIn) -> String uses File.Read
  bind _ <- File.readText(path: make(path: top))
  return ""
end function"#
    );
    let (out, diagnostics, _, _) = fixture(&top_caller, false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:?}"
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges.as_slice() == [RangeIndex::TOP]),
        "{:?}",
        out.call_ranges
    );
}

// At の主な境界は通常ソースの型検査の出力と診断である。実行の本体は呼ばない。
fn at_call_indices(source: &str, name: &str) -> (Vec<RangeIndex>, Vec<Diagnostic>) {
    let source = format!("import Benitoite.Unofficial.Scope\n{source}");
    let (_, resolved, out, diagnostics) =
        super::test_support::check_files(&[("at.bnt", &source)], false);
    let binding = resolved
        .stdlib(&format!("Benitoite.Scope.{name}"))
        .unwrap_or_else(|| panic!("{source}\n{diagnostics:#?}"));
    let indices = resolved
        .refs
        .iter()
        .filter(|(_, target)| **target == binding)
        .filter_map(|(node, _)| out.call_ranges.get(node))
        .flatten()
        .cloned()
        .collect();
    (indices, diagnostics)
}

#[test]
fn at_literal_pattern_selects_based_index() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    let rows = [
        // Lean: AtCallAdmissible.mk, parsePatternText / parsePathPatternText。
        (
            "data/**",
            Some(RangeExpr::Based(
                PathBase::Root,
                PathPattern::parse("/data/**").unwrap(),
            )),
        ),
        // Lean: AtCallAdmissible.mk, parseBasedRest。
        (
            "{cwd}/data/**",
            Some(RangeExpr::Based(
                PathBase::Cwd,
                PathPattern::parse("/data/**").unwrap(),
            )),
        ),
        // Lean: AtCallAdmissible.mk, RangeExpr.FitsKind (.secrets)。
        ("{secrets}", Some(RangeExpr::Secrets)),
        // Lean: parseBasedRest は親要素を拒否する。
        ("data/../x", None),
    ];
    for (pattern, expected) in rows {
        let source = format!(
            r#"function sample(bases: Scope.PathBases, path: String) -> Unit
 bind _ <- Scope.checkPathInAt(bases: bases, pattern: "{pattern}", path: path)
 ()
end function"#
        );
        let (indices, diagnostics) = at_call_indices(&source, "checkPathInAt");
        if let Some(expected) = expected {
            assert!(
                !diagnostics.iter().any(Diagnostic::is_error),
                "{pattern}: {diagnostics:#?}"
            );
            assert_eq!(indices, [RangeIndex::fixed_expr(expected)], "{pattern}");
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.code == Some(crate::diag::DiagCode::E0459)),
                "{pattern}: {diagnostics:#?}"
            );
        }
    }
}

#[test]
fn at_dynamic_pattern_uses_expected_index() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    let based = RangeIndex::fixed_expr(RangeExpr::Based(
        PathBase::Root,
        PathPattern::parse("/data/**").unwrap(),
    ));
    let rows = [
        // Lean: AtCallAdmissible.text、結果の注釈の閉じた添字。
        (
            "return annotation",
            "",
            "[\"data/**\"]",
            "pattern",
            false,
            Some(based.clone()),
        ),
        // Lean: AtCallAdmissible.text、束縛の注釈から一度だけ決める。
        (
            "binding annotation",
            "",
            "[\"data/**\"]",
            "pattern",
            true,
            Some(based.clone()),
        ),
        // Lean: AtCallAdmissibleR.instR、全ての R の具体化について検査する。
        (
            "range parameter",
            "[range R: path]",
            "[R]",
            "pattern",
            false,
            Some(RangeIndex::var(0)),
        ),
        // Lean: AtCallAdmissible.mk、期待型の添字を選ぶ。既知の pattern の添字を
        // 期待型で置き換えない、という古い規則は使わない。
        (
            "conflicting literal",
            "",
            "[\"{cwd}/data/**\"]",
            "\"data/**\"",
            false,
            Some(RangeIndex::fixed_expr(RangeExpr::Based(
                PathBase::Cwd,
                PathPattern::parse("/data/**").unwrap(),
            ))),
        ),
        // Lean: AtCallAdmissible.mk、期待型の添字をリテラルの pattern より先に選ぶ。
        (
            "expected wider than literal",
            "",
            "[\"{root}/**\"]",
            "\"{root}/data/**\"",
            true,
            Some(RangeIndex::fixed_expr(RangeExpr::Based(
                PathBase::Root,
                PathPattern::parse("/**").unwrap(),
            ))),
        ),
        // Lean: AtCallAdmissible.mk、戻り値の狭い添字を選ぶ。実行時は両方を検査する。
        (
            "expected narrower than literal",
            "",
            "[\"{root}/data/a/**\"]",
            "\"{root}/data/**\"",
            false,
            Some(RangeIndex::fixed_expr(RangeExpr::Based(
                PathBase::Root,
                PathPattern::parse("/data/a/**").unwrap(),
            ))),
        ),
        // Lean: AtCallAdmissible.mk、起点の違う期待型の添字を選ぶ。
        (
            "expected different base",
            "",
            "[\"{cwd}/**\"]",
            "\"{root}/data/**\"",
            false,
            Some(RangeIndex::fixed_expr(RangeExpr::Based(
                PathBase::Cwd,
                PathPattern::parse("/**").unwrap(),
            ))),
        ),
        // Lean: AtCallAdmissibleR.instR、範囲パラメータを期待型の添字にする。
        (
            "range parameter from expected literal",
            "[range R: path]",
            "[R]",
            "\"{root}/data/**\"",
            false,
            Some(RangeIndex::var(0)),
        ),
    ];
    for (name, parameters, index, pattern, binding, expected) in rows {
        let call = format!("Scope.checkPathInAt(bases: bases, pattern: {pattern}, path: path)");
        let body = if binding {
            format!(
                "bind checked: Result[Scope.PathIn{index}, Scope.ScopeError] <- {call}\n return checked"
            )
        } else {
            format!("return {call}")
        };
        let source = format!(
            r#"function sample{parameters}(bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn{index}, Scope.ScopeError]
 {body}
end function"#
        );
        let (indices, diagnostics) = at_call_indices(&source, "checkPathInAt");
        if let Some(expected) = expected {
            assert!(
                !diagnostics.iter().any(Diagnostic::is_error),
                "{name}: {diagnostics:#?}"
            );
            assert_eq!(indices, [expected], "{name}");
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.code == Some(crate::diag::DiagCode::E0401)),
                "{name}: {diagnostics:#?}"
            );
        }
    }
    // Lean: AtCallAdmissibleR.instR、呼び出しの範囲パラメータを他の引数から具体化する。
    let (indices, diagnostics) = at_call_indices(
        r#"function consume[range R: path](witness: Scope.PathIn[R], checked: Result[Scope.PathIn[R], Scope.ScopeError]) -> Unit
 ()
end function
function sample(bases: Scope.PathBases, pattern: String, path: String, witness: Scope.PathIn["data/**"]) -> Unit
 consume(witness: witness, checked: Scope.checkPathInAt(bases: bases, pattern: pattern, path: path))
end function"#,
        "checkPathInAt",
    );
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    assert_eq!(indices, [based]);
}

#[test]
fn at_dynamic_pattern_without_expectation_is_top() {
    // Lean: AtCallAdmissible.text、index.fixed Top。効果は添字の根拠にしない。
    let (indices, diagnostics) = at_call_indices(
        r#"function sample(bases: Scope.PathBases, pattern: String, path: String) -> Unit
 bind _ <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 ()
end function"#,
        "checkPathInAt",
    );
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    assert_eq!(indices, [RangeIndex::TOP]);
}

#[test]
fn at_argument_position_selects_expected_index() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    // Lean: AtCallAdmissible.mk、引数の位置の狭い期待型の添字を選ぶ。
    let (indices, diagnostics) = at_call_indices(
        r#"function keep(checked: Result[Scope.PathIn["{root}/**"], Scope.ScopeError]) -> Unit
 ()
end function
function sample(bases: Scope.PathBases, path: String) -> Unit
 keep(checked: Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path))
end function"#,
        "checkPathInAt",
    );
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    assert_eq!(
        indices,
        [RangeIndex::fixed_expr(RangeExpr::Based(
            PathBase::Root,
            PathPattern::parse("/**").unwrap(),
        ))]
    );
}

#[test]
fn at_declared_top_is_selected_in_argument_and_return_positions() {
    // Lean: AtCallAdmissible.mk、宣言した引数・戻り値の Top を期待型の添字に選ぶ。
    let parameter = r#"function keep(checked: Result[Scope.PathIn, Scope.ScopeError]) -> Unit
 ()
end function
function sample(bases: Scope.PathBases, path: String) -> Unit
 keep(checked: Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path))
end function"#;
    let result = r#"function sample(bases: Scope.PathBases, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path)
end function"#;
    for (name, source) in [("argument", parameter), ("return", result)] {
        let (indices, diagnostics) = at_call_indices(source, "checkPathInAt");
        assert!(
            !diagnostics.iter().any(Diagnostic::is_error),
            "{name}: {diagnostics:#?}"
        );
        assert_eq!(indices, [RangeIndex::TOP], "{name}");
    }
}

#[test]
fn at_unannotated_literal_keeps_index_through_widening() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    // Lean: AtCallAdmissible.mk、注釈の無いリテラルの添字を保ち、拡大を同じ由来で通す。
    let (indices, diagnostics) = at_call_indices(
        r#"function sample(bases: Scope.PathBases, path: String) -> String
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn["{root}/**"] <- Scope.widenPathIn(path: value)
  Scope.pathInValue(path: wide)
 case Result.Error(_) -> "missing"
 end match
end function"#,
        "checkPathInAt",
    );
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    assert_eq!(
        indices,
        [RangeIndex::fixed_expr(RangeExpr::Based(
            PathBase::Root,
            PathPattern::parse("/data/**").unwrap(),
        ))]
    );
}

#[test]
fn at_later_annotation_selects_expected_index() {
    use crate::types::scope::expr::{PathBase, RangeExpr};
    // Lean: AtCallAdmissible.mk、束縛の後の注釈から期待型の添字を選ぶ。
    let (indices, diagnostics) = at_call_indices(
        r#"function sample(bases: Scope.PathBases, path: String) -> Unit
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path)
 bind later: Result[Scope.PathIn["{root}/**"], Scope.ScopeError] <- checked
 ()
end function"#,
        "checkPathInAt",
    );
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    assert_eq!(
        indices,
        [RangeIndex::fixed_expr(RangeExpr::Based(
            PathBase::Root,
            PathPattern::parse("/**").unwrap(),
        ))]
    );
}

#[test]
fn at_partial_application_does_not_select_expected_index() {
    use crate::diag::DiagCode;
    // Lean: AtCallAdmissible.text、穴のある部分適用は狭い添字を推論しない。
    let (_, diagnostics) = at_call_indices(
        r#"function sample(bases: Scope.PathBases) -> Unit
 bind k: function(path: String) -> Result[Scope.PathIn["{root}/**"], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: _)
 ()
end function"#,
        "checkPathInAt",
    );
    assert!(
        diagnostics.iter().any(|d| d.code == Some(DiagCode::E0401)),
        "{diagnostics:#?}"
    );
}

#[test]
fn at_invalid_literal_is_rejected_with_expected_annotation() {
    use crate::diag::DiagCode;
    // Lean: parsePatternText、形式不良のリテラルは期待型があっても E0459。
    let (_, diagnostics) = at_call_indices(
        r#"function sample(bases: Scope.PathBases, path: String) -> Result[Scope.PathIn["{root}/**"], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: "data/../x", path: path)
end function"#,
        "checkPathInAt",
    );
    assert!(
        diagnostics.iter().any(|d| d.code == Some(DiagCode::E0459)),
        "{diagnostics:#?}"
    );
}

#[test]
fn legacy_dynamic_pattern_rule_is_unchanged() {
    // Lean: 旧 checkRule.required は動的な条件を unknownSource にする（探り p06）。
    let (_, diagnostics) = at_call_indices(
        r#"function sample(pattern: String, path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: pattern, path: path)
end function"#,
        "checkPathIn",
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0519)
                && scope_reason(d) == Some("unknownSource")),
        "{diagnostics:#?}"
    );
}

// 旧入口の成功型は、起点を解決しない絶対形に限る。型検査の診断で契約を守る。
// 既存の動的な条件の試験は、起点付きの期待型と診断の符号を検査していない。
#[test]
fn legacy_check_path_in_rejects_based_bound() {
    use crate::diag::DiagCode;
    let rows = [
        // Lean: ScopeLegacyContracts.checkPathIn (.absolute)。
        ("absolute", Some("/data/**"), true),
        // Lean: ScopeLegacyContracts.checkPathIn (.absolute .top)。
        ("top", None, true),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .root)。
        ("implicit root", Some("data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .root)。
        ("root", Some("{root}/data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .cwd)。
        ("cwd", Some("{cwd}/data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .home)。
        ("home", Some("{home}/data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .work)。
        ("work", Some("{work}/data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.based .tmp)。
        ("tmp", Some("{tmp}/data/**"), false),
        // Lean: ScopeLegacyContracts.checkPathIn (.secrets)。
        ("secrets", Some("{secrets}"), false),
    ];
    for (label, bound, accepted) in rows {
        let index = bound
            .map(|bound| format!("[\"{bound}\"]"))
            .unwrap_or_default();
        for body in [
            format!(
                r#"function sample(path: String) -> Result[Unit, String]
 bind p: Scope.PathIn{index} <- try Scope.checkPathIn(pattern: "/data/**", path: path) |> Result.mapError(r: _, f: lambda(error) return "scope" end lambda)
 bind _ <- p
 return Result.Ok(())
end function"#
            ),
            format!(
                r#"function sample(path: String) -> Result[Scope.PathIn{index}, Scope.ScopeError]
 return Scope.checkPathIn(pattern: "/data/**", path: path)
end function"#
            ),
        ] {
            let (indices, diagnostics) = at_call_indices(&body, "checkPathIn");
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            if accepted {
                assert!(errors.is_empty(), "{label}: {body}\n{diagnostics:#?}");
                let expected = bound
                    .map(|text| RangeIndex::fixed(Range::Path(PathPattern::parse(text).unwrap())))
                    .unwrap_or(RangeIndex::TOP);
                assert_eq!(indices, [expected], "{label}: {body}");
            } else {
                assert_eq!(errors.len(), 1, "{label}: {body}\n{diagnostics:#?}");
                assert_eq!(
                    errors.first().unwrap().code,
                    Some(DiagCode::E0520),
                    "{label}: {body}\n{diagnostics:#?}"
                );
                assert_eq!(errors.first().unwrap().kind, ReportKind::Check);
                assert!(
                    errors
                        .first()
                        .unwrap()
                        .message
                        .contains("Scope.checkPathIn")
                );
            }
        }
    }
}

#[test]
fn legacy_check_path_rejects_relative_literal() {
    use crate::diag::DiagCode;
    let rows = [
        // Lean: ScopeLegacyContracts.absolute_input。
        ("absolute", "/data/**", "/data/a", None),
        // Lean: ScopeLegacyContracts.checkPath / checkPathIn, PathPattern は絶対形。
        (
            "relative pattern",
            "data/**",
            "/data/a",
            Some(DiagCode::E0459),
        ),
        // Lean: ScopeLegacyContracts.checkPath / checkPathIn, PathPattern は絶対形。
        (
            "home pattern",
            "~/data/**",
            "/data/a",
            Some(DiagCode::E0459),
        ),
        // Lean: ScopeLegacyContracts.relative_rejected (.relativePath)。
        (
            "relative target",
            "/data/**",
            "data/a",
            Some(DiagCode::E0460),
        ),
        // Lean: ScopeLegacyContracts.relative_rejected (.relativePath)。
        ("dot target", "/data/**", "./data/a", Some(DiagCode::E0460)),
        // Lean: ScopeLegacyContracts.relative_rejected (.homePath)。
        ("home target", "/data/**", "~/data/a", Some(DiagCode::E0460)),
    ];
    for (label, pattern, path, expected) in rows {
        for name in ["checkPath", "checkPathIn"] {
            let source = format!(
                "import Benitoite.Unofficial.Scope\nfunction sample() -> Unit\n bind _ <- Scope.{name}(pattern: \"{pattern}\", path: \"{path}\")\n ()\nend function\n"
            );
            let (_, _, _, diagnostics) =
                super::test_support::check_files(&[("legacy-literal.bnt", &source)], false);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert_eq!(
                errors.iter().map(|d| d.code).collect::<Vec<_>>(),
                expected.into_iter().map(Some).collect::<Vec<_>>(),
                "{name}/{label}: {diagnostics:#?}",
            );
        }
    }
}

#[test]
fn legacy_check_stays_pure() {
    // Lean: ScopeLegacyContracts、TargetTable.checkPathIn.kind / eff。
    // uses の無いラムダを実際に呼び、推論した潜在効果が空であることも確かめる。
    let source = r#"import Benitoite.Unofficial.Scope
function sample(pattern: String, path: String) -> Unit
 bind check <- lambda() -> Unit
  bind _ <- Scope.checkPath(pattern: pattern, path: path)
  bind _ <- Scope.checkPathIn(pattern: pattern, path: path)
  bind _: Result[Scope.PathIn["/data/**"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/**", path: path)
  ()
 end lambda
 check()
end function"#;
    let (loaded, resolved, out, diagnostics) =
        super::test_support::check_files(&[("legacy-pure.bnt", source)], false);
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    for name in ["checkPath", "checkPathIn"] {
        let binding = resolved
            .stdlib(&format!("Benitoite.Scope.{name}"))
            .unwrap_or_else(|| panic!("{source}\n{diagnostics:#?}"));
        assert_eq!(
            out.decl_types.get(binding).unwrap().effects,
            EffectSet::empty()
        );
    }
    let function = loaded
        .asts
        .iter()
        .flat_map(|ast| &ast.decls)
        .find_map(|top| {
            if let Item::Fn(function) = &top.item
                && function.name.text == "sample"
            {
                Some(function)
            } else {
                None
            }
        })
        .unwrap();
    let Some(crate::syntax::ast::Stmt::Bind(bind)) = function.body.as_ref().unwrap().stmts.first()
    else {
        panic!("expected the lambda binding");
    };
    let crate::syntax::ast::Expr::Lambda(lambda) = &bind.value else {
        panic!("expected the lambda");
    };
    assert_eq!(out.lambda_effects.get(lambda.id), Some(&EffectSet::empty()));
}

#[test]
fn at_requires_path_bases_argument() {
    let rows = [
        // Lean: AtCallAdmissible.text、bases は pathBases 型を持つ。
        ("correct", "Scope.PathBases", "bases: bases, ", true),
        // Lean: AtCallAdmissible.text の bases の前提を満たさない。
        ("wrong type", "String", "bases: bases, ", false),
        // 公開署名は bases を省略できない。
        ("missing", "Scope.PathBases", "", false),
    ];
    for (name, ty, argument, accepted) in rows {
        let source = format!(
            r#"function sample(bases: {ty}, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt({argument}pattern: pattern, path: path)
end function"#
        );
        let (_, diagnostics) = at_call_indices(&source, "checkPathInAt");
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if accepted {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        } else {
            assert!(
                !errors.is_empty() && errors.iter().all(|d| d.kind != ReportKind::Internal),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

#[test]
fn at_value_projected_inside_expression() {
    // 関門: 型検査の公開境界で式内の直接使用と、未知の由来の拒否を守る。
    let rows = [
        // Lean: AtCallAdmissible.text / projectRule、構成子内の直接射影。
        (
            "constructor argument",
            "Result.Ok(Scope.pathInValue(path: value))",
            None,
        ),
        // Lean: AtCallAdmissible.text / checkedAt、構成子内の match で成功値を束縛する。
        (
            "match inside constructor",
            "Scope.pathInValue(path: value)",
            None,
        ),
        // Lean: AtCallAdmissible.text / projectRule、関数の引数。
        (
            "function argument",
            "Result.Ok(identity(text: Scope.pathInValue(path: value)))",
            None,
        ),
        // Lean: AtCallAdmissible.text / projectRule、match の腕。
        (
            "match arm",
            "Result.Ok(match true with\n case true -> Scope.pathInValue(path: value)\n case false -> \"unused\"\n end match)",
            None,
        ),
        // Lean: E_PipeCallDirect / projectRule、パイプの左辺の成功値を読む。
        (
            "pipe projection",
            "Result.Ok(value |> Scope.pathInValue())",
            None,
        ),
        // Lean: E_PipeCallDirect / projectRule / RangeExpr.top_covers。
        (
            "pipe widening",
            "Result.Ok(top(path: value |> Scope.widenPathIn()))",
            None,
        ),
        // Lean: E_PipeCallDirect / Required.unknown、未知の狭い値を受けない。
        (
            "unknown pipe projection",
            "Result.Ok(other |> Scope.pathInValue())",
            Some("unknownSource"),
        ),
        // Lean: E_PipeCallDirect / projectRule、別の起点への拡大を受けない。
        (
            "different pipe widening",
            "Result.Ok(narrow(path: value |> Scope.widenPathIn()))",
            Some("notCovered"),
        ),
        // Lean: E_TryResult / projectRule、try の入力の内側の射影。
        (
            "try projection",
            "Result.Ok(try Result.Ok(Scope.pathInValue(path: value)))",
            None,
        ),
        // Lean: E_TryResult / projectRule、try の入力の内側の拡大。
        (
            "try widening",
            "Result.Ok(top(path: try Result.Ok(Scope.widenPathIn(path: value))))",
            None,
        ),
        // Lean: E_TryResult / Required.unknown。
        (
            "unknown try projection",
            "Result.Ok(try Result.Ok(Scope.pathInValue(path: other)))",
            Some("unknownSource"),
        ),
        // Lean: E_TryResult / RangeExpr.Covers。
        (
            "different try widening",
            "Result.Ok(narrow(path: try Result.Ok(Scope.widenPathIn(path: value))))",
            Some("notCovered"),
        ),
        // Lean: E_Lam / ScopeLower.analyzeExpr、ラムダ自身の本体で由来を得る。
        (
            "lambda projection",
            "Result.Ok(Scope.pathInValue(path: value))",
            None,
        ),
        // Lean: E_Lam / projectRule。
        (
            "lambda widening",
            "Result.Ok(top(path: Scope.widenPathIn(path: value)))",
            None,
        ),
        // Lean: E_Lam / Required.unknown。
        (
            "lambda unknown projection",
            "Result.Ok(Scope.pathInValue(path: other))",
            Some("unknownSource"),
        ),
        // Lean: E_Lam / RangeExpr.Covers。
        (
            "lambda different widening",
            "Result.Ok(narrow(path: Scope.widenPathIn(path: value)))",
            Some("notCovered"),
        ),
        // Lean: CheckInfer.inferExprFuel (.interpolation) / projectRule、入力の収集と読み取り位置が一致する。
        (
            "interpolation",
            r#"Result.Ok("${Scope.pathInValue(path: value)}")"#,
            None,
        ),
        // Lean: CheckInfer.inferExprFuel (.record) / projectRule。
        (
            "record field",
            "Result.Ok(Rendered.text(Rendered(text: Scope.pathInValue(path: value))))",
            None,
        ),
        // Lean: CheckInfer.inferExprFuel (.binary) / projectRule。
        (
            "binary operand",
            r#"Result.Ok(if Scope.pathInValue(path: value) = "a" then "yes" else "no" end if)"#,
            None,
        ),
        // Lean: E_If / ScopeLower.analyzeExpr (.elseIf)、条件と枝の双方を読む。
        (
            "else-if",
            r#"Result.Ok(if false then "unused" else if Scope.pathInValue(path: value) = "a" then Scope.pathInValue(path: value) else "other" end if)"#,
            None,
        ),
        // Lean: AtCallAdmissibleR.instR / RangeExpr.top_covers、式内で Top へ拡大。
        (
            "top widening",
            "Result.Ok(top(path: Scope.widenPathIn(path: value)))",
            None,
        ),
        // Lean: projectRule / Required.unknown、Top の引数は未知でも受ける。
        (
            "unknown top projection",
            "Result.Ok(Scope.pathInValue(path: unscoped))",
            None,
        ),
        // Lean: projectRule は直接の規則だけに作用する。部分適用は従来の Top の関数値。
        (
            "partial application stays ordinary",
            "bind project <- Scope.pathInValue(_)\n Result.Ok(project(unscoped))",
            None,
        ),
        // Lean: projectRule / Required.unknown、狭い注釈だけでは由来を作らない。
        (
            "unknown narrow projection",
            "Result.Ok(Scope.pathInValue(path: other))",
            Some("unknownSource"),
        ),
        // Lean: projectRule / Required.unknown、未知の値の拡大も Top を要求する。
        (
            "unknown narrow widening",
            "Result.Ok(top(path: Scope.widenPathIn(path: other)))",
            Some("unknownSource"),
        ),
        // Lean: RangeExpr.Covers、異なる起点・変数・互いに素の絶対形は覆わない。
        (
            "different index widening",
            "Result.Ok(narrow(path: Scope.widenPathIn(path: value)))",
            Some("notCovered"),
        ),
    ];
    for (context, api, parameters, pattern, annotation, selected, destination) in [
        (
            "legacy literal",
            "checkPathIn",
            "",
            "\"/data/a\"",
            "",
            Some("/data/a"),
            "\"/other/**\"",
        ),
        (
            "At absolute literal",
            "checkPathInAt",
            "",
            "\"/data/a\"",
            "",
            Some("/data/a"),
            "\"/other/**\"",
        ),
        (
            "At absolute expected",
            "checkPathInAt",
            "",
            "pattern",
            ": Result[Scope.PathIn[\"/data/a\"], Scope.ScopeError]",
            Some("/data/a"),
            "\"/other/**\"",
        ),
        (
            "At based literal",
            "checkPathInAt",
            "",
            "\"{root}/data/a\"",
            "",
            Some("{root}/data/a"),
            "\"{cwd}/data/**\"",
        ),
        (
            "At based expected",
            "checkPathInAt",
            "",
            "pattern",
            ": Result[Scope.PathIn[\"{root}/data/a\"], Scope.ScopeError]",
            Some("{root}/data/a"),
            "\"{cwd}/data/**\"",
        ),
        (
            "At secrets literal",
            "checkPathInAt",
            "",
            "\"{secrets}\"",
            "",
            Some("{secrets}"),
            "\"{root}/**\"",
        ),
    ] {
        for (label, action, rejection) in rows {
            let index = selected.map_or("R".into(), |text| format!("\"{text}\""));
            let bases = if api == "checkPathInAt" {
                "bases: bases, "
            } else {
                ""
            };
            let source = format!(
                r#"record Rendered
 text: String
end record
function identity(text: String) -> String
 return text
end function
function top(path: Scope.PathIn) -> String
 return "top"
end function
function narrow(path: Scope.PathIn[{destination}]) -> String
 return "narrow"
end function
function sample{parameters}(bases: Scope.PathBases, pattern: String, path: String, other: Scope.PathIn[{index}], unscoped: Scope.PathIn) -> Result[String, Scope.ScopeError]
 bind checked{annotation} <- Scope.{api}({bases}pattern: {pattern}, path: path)
 return match checked with
 case Result.Ok(value) -> {action}
 case Result.Error(error) -> Result.Error(error)
 end match
end function"#
            );
            let source = if label == "match inside constructor" {
                source
                    .replace(
                        "return match checked with",
                        "return Result.Ok(match checked with",
                    )
                    .replace(
                        "case Result.Error(error) -> Result.Error(error)",
                        "case Result.Error(_) -> \"error\"",
                    )
                    .replace("end match\nend function", "end match)\nend function")
            } else {
                source
            };
            let source = if label.starts_with("lambda ") {
                source.replace(
                    " bind checked",
                    " return invoke(actions: [lambda() -> Result[String, Scope.ScopeError]\n bind checked",
                ).replace("end match\nend function", "end match\n end lambda])\nend function")
                + "\nfunction invoke(actions: List[function() -> Result[String, Scope.ScopeError]]) -> Result[String, Scope.ScopeError]\n return match actions with\n case [action] -> action()\n case _ -> Result.Ok(\"empty\")\n end match\nend function\n"
            } else {
                source
            };
            let (indices, diagnostics) = at_call_indices(&source, api);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert!(
                errors.iter().all(|d| d.kind != ReportKind::Internal),
                "{context}/{label}: {diagnostics:#?}"
            );
            if let Some(reason) = rejection {
                assert!(
                    errors
                        .iter()
                        .any(|d| d.code == Some(crate::diag::DiagCode::E0519)
                            && (context == "legacy literal" || scope_reason(d) == Some(reason))),
                    "{context}/{label}: {diagnostics:#?}"
                );
            } else {
                assert!(errors.is_empty(), "{context}/{label}: {diagnostics:#?}");
                if api == "checkPathInAt" {
                    let expected = selected.map_or_else(
                        || RangeIndex::var(0),
                        |text| {
                            RangeIndex::fixed_expr(
                                crate::types::scope::text::parse_pattern_text(Kind::Path, text)
                                    .unwrap(),
                            )
                        },
                    );
                    assert_eq!(indices, [expected], "{context}/{label}");
                }
            }
        }
    }
}

#[test]
fn at_projection_and_widening_preserve_provenance_and_base() {
    // 関門: At だけの由来の接続と、異なる起点・未知の値の拒否を本番の型検査で守る。
    // 実行の統合試験は、未知の引数や起点を変える拡大の診断を確かめない。
    let rows = [
        // Lean: AtCallAdmissible.mk / RangeExpr.Covers.refl。
        (
            "literal projection",
            "",
            "\"{root}/data/a\"",
            "",
            "bind projected <- Scope.pathInValue(path: value)\n return projected",
            None,
        ),
        // Lean: AtCallAdmissible.text / RangeExpr.Covers.refl。
        (
            "dynamic projection",
            "",
            "pattern",
            ": Result[Scope.PathIn[\"{root}/data/a\"], Scope.ScopeError]",
            "bind projected <- Scope.pathInValue(path: value)\n return projected",
            None,
        ),
        // Lean: RangeExpr.Covers の based の腕、同じ起点の exact を tree が覆う。
        (
            "same base widening",
            "",
            "\"{root}/data/a\"",
            "",
            "bind wide: Scope.PathIn[\"{root}/data/**\"] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n return projected",
            None,
        ),
        // Lean: RangeExpr.top_covers。
        (
            "top widening",
            "",
            "\"{root}/data/a\"",
            "",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n return projected",
            None,
        ),
        // Lean: RangeExpr.Covers の based の腕は起点の一致を要求する。
        (
            "different base",
            "",
            "\"{root}/data/a\"",
            "",
            "bind wide: Scope.PathIn[\"{cwd}/data/**\"] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n return projected",
            Some("notCovered"),
        ),
        // Lean: RangeExpr.Covers、期待型の広い添字から狭い添字へは拡大できない。
        (
            "narrow projection from expected",
            "",
            "\"{root}/data/**\"",
            ": Result[Scope.PathIn[\"{root}/**\"], Scope.ScopeError]",
            "bind narrow: Scope.PathIn[\"{root}/data/**\"] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: narrow)\n return projected",
            Some("notCovered"),
        ),
        // Lean: RangeExpr.Covers、絶対形と起点付きは相互に覆わない。
        (
            "absolute destination",
            "",
            "\"{root}/data/a\"",
            "",
            "bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n return projected",
            Some("notCovered"),
        ),
        // Lean: projectRule / Required.unknown、引数の型だけでは由来を作らない。
        (
            "unknown projection",
            ", other: Scope.PathIn[\"{root}/data/a\"]",
            "\"{root}/data/a\"",
            "",
            "bind projected <- Scope.pathInValue(path: other)\n return projected",
            Some("unknownSource"),
        ),
        // Lean: projectRule / Required.unknown、拡大でも未知の由来を認めない。
        (
            "unknown widening",
            ", other: Scope.PathIn[\"{root}/data/a\"]",
            "\"{root}/data/a\"",
            "",
            "bind wide: Scope.PathIn[\"{root}/data/**\"] <- Scope.widenPathIn(path: other)\n bind projected <- Scope.pathInValue(path: wide)\n return projected",
            Some("unknownSource"),
        ),
    ];
    for (name, extra, pattern, annotation, action, rejection) in rows {
        let source = format!(
            r#"function sample(bases: Scope.PathBases, pattern: String{extra}) -> String
 bind checked{annotation} <- Scope.checkPathInAt(bases: bases, pattern: {pattern}, path: "a")
 return match checked with
 case Result.Ok(value) ->
 {action}
 case Result.Error(_) -> "error"
 end match
end function"#
        );
        let (_, diagnostics) = at_call_indices(&source, "checkPathInAt");
        if let Some(reason) = rejection {
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.code == Some(crate::diag::DiagCode::E0519)
                        && scope_reason(d) == Some(reason)),
                "{name}: {diagnostics:#?}"
            );
            assert!(
                !diagnostics.iter().any(|d| d.code.is_none() && d.is_error()),
                "{name}: {diagnostics:#?}"
            );
        } else {
            assert!(
                !diagnostics.iter().any(Diagnostic::is_error),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

#[test]
fn at_range_variable_index_projection_and_widening() {
    // 関門: 型検査の公開境界で、選んだ添字・由来と利用者の診断を観測する。
    let rows = [
        // Lean: AtCallAdmissibleR.instR / RangeIx.Covers (.var, .var)。
        (
            "projection",
            "bind projected <- Scope.pathInValue(path: value)\n projected",
            None,
        ),
        // Lean: AtCallAdmissibleR.instR / RangeIx.Covers の反射。
        (
            "same variable widening",
            "bind wide: Scope.PathIn[R] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n projected",
            None,
        ),
        // Lean: AtCallAdmissibleR.instR / RangeExpr.top_covers（全ての具体化）。
        (
            "top widening",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n projected",
            None,
        ),
        // Lean: AtCallAdmissibleR.instR / RangeIx.Covers、異なる変数は覆わない。
        (
            "different variable widening",
            "bind wide: Scope.PathIn[S] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n projected",
            Some("notCovered"),
        ),
        // Lean: AtCallAdmissibleR.instR、固定の非 Top は全ての R を覆わない。
        (
            "fixed narrow widening",
            "bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: value)\n bind projected <- Scope.pathInValue(path: wide)\n projected",
            Some("notCovered"),
        ),
        // Lean: projectRule / Required.unknown、引数の型だけでは由来を作らない。
        (
            "unknown projection",
            "bind projected <- Scope.pathInValue(path: witness)\n projected",
            Some(""),
        ),
    ];
    for (label, action, rejection) in rows {
        let body = format!(
            r#"bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 bind rendered <- match checked with
 case Result.Ok(value) ->
 {action}
 case Result.Error(_) -> "error"
 end match"#
        );
        // 節の範囲変数にはソース上の名前が無い。実際の節引数から普通の
        // 多相関数の入力制約を通して添字を決め、At の元の Result の由来を保つ。
        let clause_body = body
            .replace("checked: Result[Scope.PathIn[R], Scope.ScopeError]", "checked")
            .replace(" bind rendered", " bind _ <- expectChecked(witness: witness, checked: checked)\n bind rendered")
            .replace("bind wide: Scope.PathIn[R] <- Scope.widenPathIn(path: value)", "bind wide <- Scope.widenPathIn(path: value)\n bind _ <- sameRange(witness: witness, path: wide)")
            .replace("bind wide: Scope.PathIn[S] <- Scope.widenPathIn(path: value)", "bind wide <- Scope.widenPathIn(path: value)\n bind _ <- sameRange(witness: other, path: wide)");
        for (context, source) in [
            (
                "parameter",
                format!(
                    r#"function checkUnder[range R: path, range S: path](witness: Scope.PathIn[R], other: Scope.PathIn[S], bases: Scope.PathBases, pattern: String, path: String) -> String
 {body}
 return rendered
end function"#
                ),
            ),
            // Lean: AtCallAdmissibleR.instR、節の剛な範囲変数も全ての具体化で判定する。
            (
                "rigid clause",
                format!(
                    r#"function expectChecked[range R: path](witness: Scope.PathIn[R], checked: Result[Scope.PathIn[R], Scope.ScopeError]) -> Unit
 ()
end function
function sameRange[range R: path](witness: Scope.PathIn[R], path: Scope.PathIn[R]) -> Unit
 ()
end function
effect Source
 function fetch[range R: path, range S: path](witness: Scope.PathIn[R], other: Scope.PathIn[S]) -> String
end effect
function sample(first: Scope.PathIn, second: Scope.PathIn, bases: Scope.PathBases, pattern: String, path: String) -> String
 return handle
 fetch(witness: first, other: second)
 with
 case fetch(witness, other) ->
 {clause_body}
 resume(rendered)
 end handle
end function"#
                ),
            ),
        ] {
            let (indices, diagnostics) = at_call_indices(&source, "checkPathInAt");
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert!(
                errors.iter().all(|d| d.kind != ReportKind::Internal),
                "{label}/{context}: {diagnostics:#?}"
            );
            if let Some(reason) = rejection {
                assert!(
                    !errors.is_empty(),
                    "{label}/{context}: unexpectedly accepted"
                );
                assert!(
                    errors
                        .iter()
                        .all(|d| d.code == Some(crate::diag::DiagCode::E0519)),
                    "{label}/{context}: {diagnostics:#?}"
                );
                if !reason.is_empty() {
                    assert!(
                        errors.iter().any(|d| scope_reason(d) == Some(reason)),
                        "{label}/{context}: {diagnostics:#?}"
                    );
                }
            } else {
                assert!(errors.is_empty(), "{label}/{context}: {diagnostics:#?}");
                assert_eq!(indices.len(), 1, "{label}/{context}");
                let index = indices.first().unwrap();
                if context == "parameter" {
                    assert_eq!(index, &RangeIndex::var(0), "{label}");
                } else {
                    assert!(
                        index
                            .clause_variable()
                            .is_some_and(|(_, i, kind)| i == 0 && kind == Kind::Path),
                        "{label}: {index:?}"
                    );
                }
                if label.contains("widening") {
                    let (widened, _) = at_call_indices(&source, "widenPathIn");
                    assert_eq!(widened.first(), Some(index), "{label}/{context}");
                    assert_eq!(
                        widened.get(1),
                        Some(if label == "top widening" {
                            &RangeIndex::TOP
                        } else {
                            index
                        }),
                        "{label}/{context}"
                    );
                }
            }
        }
    }
}

#[test]
fn legacy_check_path_in_range_variable_index() {
    for (label, pattern) in [
        // Lean: ScopeLegacyContracts.checkPathIn / RangeIx.Covers、絶対形でも全ての R は覆わない。
        ("literal", "\"/data/**\""),
        // Lean: checkPathInRule / Required.unknown、動的な旧入口は R を証明しない。
        ("dynamic", "pattern"),
    ] {
        for binding in [false, true] {
            let call = format!("Scope.checkPathIn(pattern: {pattern}, path: path)");
            let body = if binding {
                format!("bind p: Scope.PathIn[R] <- try {call}\n return Result.Ok(p)")
            } else {
                format!("return {call}")
            };
            let source = format!(
                r#"function sample[range R: path](pattern: String, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]
 {body}
end function"#
            );
            let (_, diagnostics) = at_call_indices(&source, "checkPathIn");
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert!(
                !errors.is_empty(),
                "{label}/{binding}: unexpectedly accepted"
            );
            assert!(
                errors
                    .iter()
                    .all(|d| d.code == Some(crate::diag::DiagCode::E0519)
                        && d.kind != ReportKind::Internal),
                "{label}/{binding}: {diagnostics:#?}"
            );
        }
    }
}

// 関門: 型検査の公開境界で、範囲の具体化の情報源と結果の篩の独立性を守る。
#[test]
fn range_parameter_from_expected_result_type() {
    use crate::diag::{DiagCode as C, ReportKind};
    let rows = [
        // Lean: CheckArguments.head (.funName) / Tel.instR / E_CallDirect / B_Bind。
        (
            "annotation",
            "",
            "bind checked: Result[Scope.PathIn[\"/a/**\"], Scope.ScopeError] <- checkUnder(bases: bases, path: path)\n return ()",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / Tel.instR / E_ReturnTail。
        (
            "return",
            "",
            "return checkUnder(bases: bases, path: path)",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / Tel.instR / CheckInfer.valTelInfo。
        (
            "argument",
            "",
            "return consume(checked: checkUnder(bases: bases, path: path))",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / RangeIx.Covers。同じ起点の添字をそのまま具体化する。
        (
            "based",
            "",
            "bind checked: Result[Scope.PathIn[\"{root}/a/**\"], Scope.ScopeError] <- checkUnder(bases: bases, path: path)\n return ()",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / RangeIx.Covers。secrets を絶対形へ変えない。
        (
            "secrets",
            "",
            "bind checked: Result[Scope.PathIn[\"{secrets}\"], Scope.ScopeError] <- checkUnder(bases: bases, path: path)\n return ()",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / RangeExpr.top_covers。明記された Top は具体化である。
        (
            "explicit top",
            "",
            "bind checked: Result[Scope.PathIn, Scope.ScopeError] <- checkUnder(bases: bases, path: path)\n return ()",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / Tel.instR。決まった入力の R を保ち、結果の S だけを補う。
        (
            "mixed input and result",
            "",
            "bind checked: Result[Scope.PathIn[\"/b/**\"], Scope.ScopeError] <- mixed(witness: witness, bases: bases, path: path)\n return ()",
            None,
        ),
        // Lean: CheckArguments.head (.funName)。明示する範囲の候補が無ければ導出を作れない。
        (
            "no expectation",
            "",
            "bind checked <- checkUnder(bases: bases, path: path)\n return ()",
            Some(C::E0519),
        ),
        // Lean: CheckArguments.head (.funName)。許容効果は範囲の具体化を指定しない。
        (
            "allowed effect only",
            " uses File.Read[\"/a/**\"]",
            "bind checked <- checkUnder(bases: bases, path: path)\n return ()",
            Some(C::E0519),
        ),
    ];
    for (name, uses, body, rejection) in rows {
        let ret = if name == "return" {
            "Result[Scope.PathIn[\"/a/**\"], Scope.ScopeError]"
        } else {
            "Unit"
        };
        let source = format!(
            r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
function checkUnder[range R: path](bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: path, path: path)
end function
function mixed[range R: path, range S: path](witness: Scope.PathIn[R], bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[S], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: path, path: path)
end function
function consume(checked: Result[Scope.PathIn["/a/**"], Scope.ScopeError]) -> Unit
 return ()
end function
function sample(witness: Scope.PathIn["/a/**"], bases: Scope.PathBases, path: String) -> {ret}{uses}
 {body}
end function
"#
        );
        let (_, _, _, diagnostics) =
            super::test_support::check_files(&[("expected-range.bnt", &source)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            errors.iter().all(|d| d.kind != ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        if let Some(code) = rejection {
            assert!(
                !errors.is_empty() && errors.iter().all(|d| d.code == Some(code)),
                "{name}: {diagnostics:#?}"
            );
        } else {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        }
    }
    for (caller, parameters, index) in [
        ("without caller range", "", "\"/a/**\""),
        ("with caller range", "[range R: path]", "R"),
    ] {
        for (position, outer, argument) in [
            // Lean: CheckArguments.head (.funName) / Tel.instR、宣言の S は呼出し元の R ではない。
            (
                "result",
                "function outer[range S: path](witness: Scope.PathIn[S], checked: Result[Scope.PathIn[S], Scope.ScopeError]) -> Unit\n return ()\nend function",
                "checkUnder(bases: bases, path: path)",
            ),
            // 関数値の具体化でも、宣言の S と呼出し元の R を区別する
            // （Lean の `E_Fun` と `CheckArguments.head`。設計書 01-06「Scoped opaque standard types」）。
            (
                "function value",
                "function outer[range S: path](witness: Scope.PathIn[S], checked: function(bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[S], Scope.ScopeError]) -> Unit\n return ()\nend function",
                "checkUnder",
            ),
        ] {
            let source = format!(
                r#"import Benitoite.Unofficial.Scope
function checkUnder[range T: path](bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[T], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: path, path: path)
end function
{outer}
function sample{parameters}(witness: Scope.PathIn[{index}], bases: Scope.PathBases, path: String) -> Unit
 return outer(witness: witness, checked: {argument})
end function
"#
            );
            let (_, _, _, diagnostics) =
                super::test_support::check_files(&[("expected-declaration.bnt", &source)], false);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert!(
                !errors.is_empty()
                    && errors
                        .iter()
                        .all(|d| d.code == Some(C::E0519) && d.kind != ReportKind::Internal),
                "{caller}/{position}: {diagnostics:#?}"
            );
            assert!(
                errors
                    .iter()
                    .any(|d| d.primary.as_ref().is_some_and(|label| {
                        let span = label.span;
                        source.get(
                            usize::try_from(span.start.0).unwrap()
                                ..usize::try_from(span.end.0).unwrap(),
                        ) == Some(argument)
                    })),
                "{caller}/{position}: inner argument was not rejected: {diagnostics:#?}"
            );
        }
    }
    let rows = [
        // Lean: CheckArguments.head (.funName) / Ty.LeQ.scoped。入力と一致する期待の下でも、入力の範囲を保つ。
        (
            "input agrees with expectation",
            "Scope.PathIn[\"/a/**\"]",
            "identity(value: value)",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / Ty.LeQ.scoped。同じ R を互いに覆わない範囲へ具体化しない。
        (
            "input conflicts with expectation",
            "Scope.PathIn[\"/b/**\"]",
            "identity(value: value)",
            Some(C::E0401),
        ),
        // Lean: CheckArguments.head (.funName) / E_CallDirect。内側の呼び出しの結果を待ってから引数の R を選ぶ。
        (
            "deferred input wins",
            "Scope.PathIn[\"/a/**\"]",
            "identity(value: identity(value: value))",
            None,
        ),
        // Lean: CheckArguments.head (.funName) / E_CallDirect。待った入力と期待が違えば、入力を上書きせず断る。
        (
            "deferred input conflict",
            "Scope.PathIn[\"/b/**\"]",
            "identity(value: identity(value: value))",
            Some(C::E0401),
        ),
    ];
    for (name, target, call, rejection) in rows {
        let source = format!(
            r#"import Benitoite.Unofficial.Scope
function identity[range R: path](value: Scope.PathIn[R]) -> Scope.PathIn[R]
 return value
end function
function sample(value: Scope.PathIn["/a/**"]) -> Unit
 bind checked: {target} <- {call}
 return ()
end function
"#
        );
        let (_, resolved, out, diagnostics) =
            super::test_support::check_files(&[("expected-input.bnt", &source)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            errors.iter().all(|d| d.kind != ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        if let Some(code) = rejection {
            assert!(
                !errors.is_empty() && errors.iter().all(|d| d.code == Some(code)),
                "{name}: {diagnostics:#?}"
            );
        } else {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        }
        {
            let indices: Vec<_> = out
                .call_plans
                .iter()
                .filter(|(_, plan)| {
                    plan.direct_callee
                        .and_then(|binding| resolved.bindings.get(binding))
                        .is_some_and(|binding| binding.name == "identity")
                })
                .filter_map(|(node, _)| out.call_ranges.get(node))
                .collect();
            assert!(!indices.is_empty(), "{name}: no instantiations");
            for indices in indices {
                assert_eq!(
                    indices,
                    &[RangeIndex::fixed(crate::types::scope::Range::Path(
                        PathPattern::parse("/a/**").unwrap()
                    ))],
                    "{name}"
                );
            }
        }
    }
    let rows = [
        // Lean: CheckArguments.head (.funName)。宣言した効果と許容効果だけでは範囲を選べない。
        (
            "declared effect only",
            r#"function action[range R: path]() -> Unit uses File.Read[R]
 return ()
end function
function sample() -> Unit uses File.Read["/a/**"]
 return action()
end function"#,
            C::E0519,
        ),
        // Lean: CheckArguments.head (.funName)。返す関数の潜在効果も、結果型の範囲の候補にはしない。
        (
            "latent result effect",
            r#"function make[range R: path]() -> (function() -> Unit uses File.Read[R])
 return lambda() -> Unit uses File.Read[R] return () end lambda
end function
function sample() -> Unit
 bind action: function() -> Unit uses File.Read["/a/**"] <- make()
 return ()
end function"#,
            C::E0519,
        ),
        // Lean: CheckArguments.head (.funName) / Ty.LeQ.introduce。期待型の層を出どころへ写さない（設計書 02-05「Determining refinement layers」）。
        (
            "result refinement remains an obligation",
            r#"function make[range R: path](bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: path, path: path)
end function
function sample(bases: Scope.PathBases, path: String) -> Unit
 bind checked: Result[refinement(p: Scope.PathIn["/a/**"]) where false, Scope.ScopeError] <- make(bases: bases, path: path)
 return ()
end function"#,
            C::E0474,
        ),
    ];
    for (name, definitions, code) in rows {
        let source = format!(
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\n{definitions}"
        );
        let (_, _, _, diagnostics) =
            super::test_support::check_files(&[("expected-exclusions.bnt", &source)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            !errors.is_empty()
                && errors
                    .iter()
                    .all(|d| d.code == Some(code) && d.kind != ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
}

// 関門: 由来の未知や予算の超過で Top を要求した射影の元の型が、注釈のない At の結果で
// Top でない型に決まったとき、型の不一致（E0401）でなく、受理と同じ E0519 を出すことを守る。
// 主位置は射影の呼び出し、注記は理由・二つの上界・超えた解析、番号は確定した先行順である。
// 注釈を書いた既存の試験は受理の経路だけを通り、型の不一致からの差し替えを通らない
// （設計書 02-10「Internal representation of diagnostics」「JSON format」）。
#[test]
fn top_required_conflicts_are_reported_as_scope_rejections() {
    use crate::diag::DiagCode as C;
    use std::fmt::Write;

    let captured = r#"import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 return match checked with
 case Result.Ok(value) -> invoke(action: lambda() -> String
 bind captured <- value
 return Scope.pathInValue(path: captured)
 end lambda)
 case Result.Error(_) -> "missing"
 end match
end function
function invoke(action: function() -> String) -> String
 return action()
end function
"#;
    // 本体の操作数を超える注釈のない At の結果。At の検査 4,095 個（各 4）、最後の検査 4、
    // Ok の腕 2 で 16,384 を超える。入れ子を浅く保つため、検査を 32 個ずつ match の腕に置く。
    let mut budget = String::from(
        "import Benitoite.Unofficial.Scope\nfunction sample(bases: Scope.PathBases, input: String) -> String\n match 0 with\n",
    );
    for arm in 0..128 {
        writeln!(budget, " case {arm} ->").unwrap();
        // 変数の bind だけが At の転送と費用を持つ（`_` は持たない）。
        for index in 0..(if arm == 127 { 31 } else { 32 }) {
            writeln!(
                budget,
                r#"  bind padding{index} <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/a", path: input)"#
            )
            .unwrap();
        }
        budget.push_str("  ()\n");
    }
    budget.push_str(" case _ -> ()\n end match\n bind checked <- Scope.checkPathInAt(bases: bases, pattern: \"{root}/a\", path: input)\n return match checked with\n case Result.Ok(value) -> Scope.pathInValue(path: value)\n case Result.Error(_) -> \"missing\"\n end match\nend function\n");
    for (name, text, reason, budget_note, preorder) in [
        ("unknown", captured, "unknownSource", None, 13),
        (
            "budget",
            budget.as_str(),
            "budgetExceeded",
            Some("the At analysis of this definition exceeded the body operations limit (16,384)"),
            20614,
        ),
    ] {
        let (_, _, _, diagnostics) =
            crate::typeck::test_support::check_files(&[(".bnt", text)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        let [error] = errors.as_slice() else {
            panic!("{name}: {errors:#?}");
        };
        assert_eq!(error.code, Some(C::E0519), "{name}: {error:#?}");
        let span = error.primary.as_ref().unwrap().span;
        assert_eq!(
            text.get(span.start.0 as usize..span.end.0 as usize),
            Some("Scope.pathInValue"),
            "{name}"
        );
        // 機械の値は `data` に置き、人向けの注記は利用者の定義名と範囲の表示だけを示す。
        let data = scope_data(error).unwrap();
        assert_eq!(data.reason.name(), reason, "{name}");
        assert_eq!(
            data.required,
            Some(vec![ScopeRange::Fixed(
                crate::types::scope::text::parse_pattern_text(
                    crate::types::scope::Kind::Path,
                    "{root}/a"
                )
                .unwrap(),
            )]),
            "{name}"
        );
        assert_eq!(data.known, Some(vec![ALL_SCOPE]), "{name}");
        assert_eq!(
            data.definition,
            Some(ScopeDefinition::Named("sample".into())),
            "{name}"
        );
        assert_eq!(data.surface_preorder, Some(preorder), "{name}");
        assert_eq!(data.budget.is_empty(), budget_note.is_none(), "{name}");
        for note in [
            r#"the annotated scope is `["{root}/a"]`"#,
            "the scope selected for this call is Top (all targets)",
            "this call is in `sample`",
        ] {
            assert!(
                error.notes.iter().any(|n| n == note),
                "{name}: {note}: {error:#?}"
            );
        }
        assert_plain_scope_text(error);
        assert_eq!(
            error
                .notes
                .iter()
                .any(|note| budget_note.is_some_and(|text| note.starts_with(text))),
            budget_note.is_some(),
            "{name}: {error:#?}"
        );
    }
}

// 関門: 保留した Scope の拒否を E0519 にできないとき（ほかの型の誤りで補間の変換が決まらず、
// 番号を確定できないとき）に、内部の誤りで利用者の誤りを隠す退行を捕まえる。保留した E0401 を
// 出し、ほかの誤りも全て残す。補間を含まない既存の試験はこの経路を通らない
// （設計書 02-10「Internal representation of diagnostics」、02-05「Inputs for mandatory Scope checking」）。
#[test]
fn deferred_scope_rejections_fall_back_without_hiding_user_errors() {
    use crate::diag::{DiagCode as C, ReportKind};

    for (name, prelude, interpolation, arithmetic) in [
        (
            "string-sum",
            r#" bind bad <- 1 + "a""#,
            r#""v=${bad}""#,
            r#"1 + "a""#,
        ),
        ("float-sum", " bind w <- 1.5", r#""${w + 1}""#, "w + 1"),
    ] {
        let text = format!(
            r#"import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
{prelude}
 bind text <- {interpolation}
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/a", path: input)
 return match checked with
 case Result.Ok(value) -> invoke(action: lambda() -> String
 bind captured <- value
 return Scope.pathInValue(path: captured)
 end lambda)
 case Result.Error(_) -> text
 end match
end function
function invoke(action: function() -> String) -> String
 return action()
end function
"#
        );
        let (_, _, _, diagnostics) =
            crate::typeck::test_support::check_files(&[(".bnt", &text)], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            errors.iter().all(|d| d.kind != ReportKind::Internal),
            "{name}: {errors:#?}"
        );
        let spans: Vec<_> = errors
            .iter()
            .filter_map(|d| {
                let label = d.primary.as_ref()?;
                Some((
                    d.code,
                    text.get(label.span.start.0 as usize..label.span.end.0 as usize)?,
                ))
            })
            .collect();
        // 算術の誤り（主位置は式の一部）と、保留した射影の引数の E0401 がどちらも出る。
        assert!(
            spans
                .iter()
                .any(|(code, shown)| *code == Some(C::E0401) && arithmetic.contains(shown)),
            "{name}: {spans:?}"
        );
        assert!(
            spans.contains(&(Some(C::E0401), "captured"))
                || spans.contains(&(Some(C::E0519), "Scope.pathInValue")),
            "{name}: {spans:?}"
        );
    }
}

// 関門: 範囲パラメータを持つ操作の節の中で、由来のない節の引数を射影すると、範囲の許容の誤り
// （効果の被覆の文面の notCovered）でなく、必須の判定の E0519 unknownSource になることを守る。
// Lean は同じ位置を unknownSource で拒否する。既存の試験は注釈のない At の結果の場合だけを通る
// （設計書 02-10「Internal representation of diagnostics」）。
#[test]
fn clause_argument_projection_is_reported_as_unknown_source() {
    use crate::diag::DiagCode as C;

    let text =
        include_str!("../../../benitoite-cli/tests/desugar_export/at-entry/clause-argument.bnt");
    let (_, _, _, diagnostics) = crate::typeck::test_support::check_files(&[(".bnt", text)], false);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    let [error] = errors.as_slice() else {
        panic!("{errors:#?}");
    };
    assert_eq!(error.code, Some(C::E0519), "{error:#?}");
    assert_eq!(
        error.message,
        "the scope of the value given to `Scope.pathInValue` cannot be determined here, so Top (all targets) is used, and the annotated scope does not cover it"
    );
    let span = error.primary.as_ref().unwrap().span;
    assert_eq!(
        text.get(span.start.0 as usize..span.end.0 as usize),
        Some("Scope.pathInValue")
    );
    // 範囲変数は内部の番号でなく、操作の範囲パラメータの名前で示す。
    let data = scope_data(error).unwrap();
    assert_eq!(data.reason.name(), "unknownSource");
    assert_eq!(
        data.required,
        Some(vec![ScopeRange::Variable(
            crate::types::RangeVariableName {
                name: "R".into(),
                operation: None,
            }
        )])
    );
    assert_eq!(data.known, Some(vec![ALL_SCOPE]));
    assert_eq!(
        data.definition,
        Some(ScopeDefinition::Named("sample".into()))
    );
    assert_eq!(data.surface_preorder, Some(16));
    for note in [
        "the annotated scope is `[R]`",
        "the scope selected for this call is Top (all targets)",
        "this call is in `sample`",
    ] {
        assert!(error.notes.iter().any(|n| n == note), "{note}: {error:#?}");
    }
    assert_plain_scope_text(error);
}

// 関門: E0519 の機械の値を人向けの注記から `data` へ移したとき、比較の読み手が読んでいた値を
// 失わないことを守る。開始版の CLI が同じ入力に出した補足欄（`reason`・`requiredUpperBound`・
// `knownUpperBound`・`uncoveredAtom` と定義名・先行順の番号の注記）をそのまま期待に置き、`data` から
// 照合する。定義名は公開の形で示し、内部の鍵は再構成しない。効果の被覆・検査・射影・
// 拡大・範囲の許容、番号付けの停止と
// 予算の超過、実装のメソッドを含む（設計書 02-10「JSON format」）。
#[test]
fn scope_data_matches_the_start_version_fields() {
    use crate::diag::data::ScopeRole;

    fn generated(name: &str) -> String {
        let mut source = String::from("import Benitoite.Unofficial.Scope\n");
        match name {
            "numbering" | "numbering-unavailable" => {
                let depth = if name == "numbering" { 20 } else { 40 };
                source.push_str("const c0: Integer = 0\n");
                for index in 1..=depth {
                    source.push_str(&format!(
                        "const c{index}: Integer = c{} + c{}\n",
                        index - 1,
                        index - 1
                    ));
                }
                source.push_str(&format!("function sample(path: String) -> Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]\n bind _ <- c{depth}\n return Scope.checkPathIn(pattern: \"/data/**\", path: path)\nend function\n"));
            }
            _ => {
                source.push_str("function sample(path: String) -> Unit\n bind first <- Scope.checkPathIn(pattern: \"/data/**\", path: path)\n");
                for index in 0..511 {
                    source.push_str(&format!(
                        " bind kept{index} <- Scope.checkPathIn(pattern: \"/data/**\", path: path)\n"
                    ));
                }
                source.push_str(" match first with\n case Result.Ok(p) ->\n bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: p)\n ()\n case Result.Error(_) -> ()\n end match\n ()\nend function\n");
            }
        }
        source
    }

    // 旧来の補足欄に対応する値を照合する。全ての対象は旧の表示の語に戻す。
    fn start_version_fields(diagnostic: &Diagnostic) -> Vec<String> {
        let data = scope_data(diagnostic).unwrap();
        let top = |range: &ScopeRange| {
            if *range == ALL_SCOPE {
                "Top (all targets)".to_owned()
            } else {
                range.suffix()
            }
        };
        let join = |ranges: &[ScopeRange]| ranges.iter().map(top).collect::<Vec<_>>().join(", ");
        let mut fields = Vec::new();
        match data.role {
            // 範囲の許容の誤りは、開始版も補足欄を持たない。
            ScopeRole::Admission => {}
            ScopeRole::Effect => {
                let atom = data.uncovered_atom.as_deref().unwrap();
                let base = atom.split('[').next().unwrap();
                let atoms = |ranges: &[ScopeRange]| {
                    ranges
                        .iter()
                        .map(|range| format!("{base}{}", range.suffix()))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                fields.push(format!("reason: {}", data.reason.name()));
                fields.push(format!(
                    "requiredUpperBound: {}",
                    atoms(data.required.as_deref().unwrap())
                ));
                fields.push(format!(
                    "knownUpperBound: {}",
                    atoms(data.known.as_deref().unwrap())
                ));
                fields.push(format!("uncoveredAtom: {atom}"));
            }
            ScopeRole::Check | ScopeRole::Projection | ScopeRole::Widen => {
                fields.push(format!("reason: {}", data.reason.name()));
                let required = data.required.as_deref().unwrap();
                let shown = match required {
                    [source, destination] if data.role == ScopeRole::Widen => {
                        format!("source {}; destination {}", top(source), top(destination))
                    }
                    _ => join(required),
                };
                fields.push(format!("requiredUpperBound: {shown}"));
                if let Some(known) = data.known.as_deref() {
                    fields.push(format!("knownUpperBound: {}", join(known)));
                }
                let definition = match data.definition.as_ref().unwrap() {
                    ScopeDefinition::Named(name) => name.clone(),
                    ScopeDefinition::ImplementMethod(name) => {
                        format!("the method `{name}` of an implement block")
                    }
                };
                fields.push(match data.surface_preorder {
                    Some(preorder) => format!("scope call: {definition} at surface preorder {preorder}"),
                    None => {
                        format!("scope call: {definition}; budget exceeded; surface preorder unavailable")
                    }
                });
            }
        }
        fields
    }

    let cases: &[(&str, String, &str, &[&str])] = &[
        (
            "clause-argument",
            include_str!("../../../benitoite-cli/tests/desugar_export/at-entry/clause-argument.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: [R]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 16"#],
        ),
        (
            "ctor-lambda-in-with",
            include_str!("../../../benitoite-cli/tests/desugar_export/at-entry/ctor-lambda-in-with.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["{root}/a"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 19"#],
        ),
        (
            "range-param-var",
            include_str!("../../../benitoite-cli/tests/desugar_export/at-entry/range-param-var.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: [R]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 1"#],
        ),
        (
            "effect-atomic",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/effect-atomic.bnt").to_owned(),
            "atomicCoverOnly",
            &[r#"reason: atomicCoverOnly"#, r#"requiredUpperBound: File.Read["/backup/**"], File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
        (
            "effect-not-covered",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/effect-not-covered.bnt").to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
        (
            "effect-top-exceeded",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/effect-top-exceeded.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: File.Read["/**"]"#, r#"knownUpperBound: File.Read"#, r#"uncoveredAtom: File.Read"#],
        ),
        (
            "effect-top",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/effect-top.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: File.Read["/**"]"#, r#"knownUpperBound: File.Read"#, r#"uncoveredAtom: File.Read"#],
        ),
        (
            "atomic-cover-only",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/report-inputs/atomic-cover-only.bnt").to_owned(),
            "atomicCoverOnly",
            &[r#"reason: atomicCoverOnly"#, r#"requiredUpperBound: File.Read["/backup/**"], File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
        (
            "budget-exceeded",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/report-inputs/budget-exceeded.bnt").to_owned(),
            "budgetExceeded",
            &[r#"reason: budgetExceeded"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 2053"#],
        ),
        (
            "not-covered",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/report-inputs/not-covered.bnt").to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
        (
            "unknown-source",
            include_str!("../../../benitoite-cli/tests/desugar_export/range-sources/report-inputs/unknown-source.bnt").to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["/data/a"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 0"#],
        ),
        (
            "at-captured",
            r#"import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 return match checked with
 case Result.Ok(value) -> invoke(action: lambda() -> String
 bind captured <- value
 return Scope.pathInValue(path: captured)
 end lambda)
 case Result.Error(_) -> "missing"
 end match
end function
function invoke(action: function() -> String) -> String
 return action()
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["{root}/a"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 13"#],
        ),
        (
            "check-not-covered",
            r#"import Benitoite.Unofficial.Scope
function sample(path: String) -> Result[Scope.PathIn["/data/a"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: "/data/**", path: path)
end function
"#.to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: ["/data/a"]"#, r#"knownUpperBound: ["/data/**"]"#, r#"scope call: sample at surface preorder 1"#],
        ),
        (
            "effect-shrink",
            r#"import Benitoite.Unofficial.IO.File
function apply(f: function() -> Unit uses File.Read["/data/input"]) -> Unit uses File.Read["/data/input"]
  f()
end function
function main() -> Unit uses File.Read["/data/**"]
  bind g <- lambda() -> Unit uses File.Read["/data/**"]
    ()
  end lambda
  apply(f: g)
end function
"#.to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: File.Read["/data/input"]"#, r#"knownUpperBound: File.Read["/data/**"]"#, r#"uncoveredAtom: File.Read["/data/**"]"#],
        ),
        (
            "endpoint-effect",
            r#"import Benitoite.Unofficial.Network.Http
function callee() -> Unit uses Http.Connect
end function
function sample() -> Unit uses Http.Connect["a.example", 0..4, "a.example", 5..9]
 callee()
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: Http.Connect["a.example", 0..4], Http.Connect["a.example", 5..9]"#, r#"knownUpperBound: Http.Connect"#, r#"uncoveredAtom: Http.Connect"#],
        ),
        (
            "impl-only",
            r#"import Benitoite.Unofficial.Scope
trait Project[T]
 function project(value: T) -> String
end trait
implement Project[Scope.PathIn["/data/**"]]
 function project(value: Scope.PathIn["/data/**"]) -> String
  return Scope.pathInValue(path: value)
 end function
end implement
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: the method `project` of an implement block at surface preorder 1"#],
        ),
        (
            "impl-ordinary",
            r#"import Benitoite.Unofficial.Scope
trait Project[T]
 function project(value: T) -> String
end trait
implement Project[Scope.PathIn["/data/**"]]
 function project(value: Scope.PathIn["/data/**"]) -> String
  return Scope.pathInValue(path: value)
 end function
end implement
function ordinary(value: Scope.PathIn["/data/**"]) -> String
 return Scope.pathInValue(path: value)
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: ordinary at surface preorder 1"#],
        ),
        (
            "known-source",
            r#"import Benitoite.Unofficial.Scope
function sample(raw: String) -> Unit
 bind checked: Result[Scope.PathIn["/data/**"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/**", path: raw)
 match checked with
 case Result.Ok(value) ->
  bind extracted: Scope.PathIn["/data/a"] <- Scope.widenPathIn(path: value)
  ()
 case Result.Error(_) -> ()
 end match
end function
"#.to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: source ["/data/**"]; destination ["/data/a"]"#, r#"knownUpperBound: ["/data/**"]"#, r#"scope call: sample at surface preorder 6"#],
        ),
        (
            "numbering-unavailable",
            generated("numbering-unavailable"),
            "budgetExceeded",
            &[r#"reason: budgetExceeded"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample; budget exceeded; surface preorder unavailable"#],
        ),
        (
            "numbering",
            generated("numbering"),
            "budgetExceeded",
            &[r#"reason: budgetExceeded"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample; budget exceeded; surface preorder unavailable"#],
        ),
        (
            "one-atom",
            r#"import Benitoite.Unofficial.IO.File
function callee() -> Unit uses File.Read["/**"]
end function
function sample() -> Unit uses File.Read["/data/**"]
 callee()
end function
"#.to_owned(),
            "notCovered",
            &[r#"reason: notCovered"#, r#"requiredUpperBound: File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
        (
            "ranges-effect",
            r#"import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
function sample[range R: path, range S: path](a: Scope.PathIn[R], b: Scope.PathIn[S]) -> Unit uses File.Read[S]
 bind _ <- File.readTextIn(path: a)
 return ()
end function
"#.to_owned(),
            "notCovered",
            &[],
        ),
        (
            "request-widen",
            r#"import Benitoite.Unofficial.Network.Http
function sample(raw: Http.RequestIn["api.example.com", 443]) -> Unit
 bind value: Http.RequestIn["a.example.com", 443] <- Http.widenRequestIn(request: raw)
 ()
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: source ["api.example.com", 443]; destination ["a.example.com", 443]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 0"#],
        ),
        (
            "retained-budget",
            generated("retained-budget"),
            "budgetExceeded",
            &[r#"reason: budgetExceeded"#, r#"requiredUpperBound: source Top (all targets); destination ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 2050"#],
        ),
        (
            "returned-contract",
            r#"import Benitoite.Unofficial.Scope
function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: path, path: path)
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: ["/data/**"]"#, r#"knownUpperBound: Top (all targets)"#, r#"scope call: sample at surface preorder 1"#],
        ),
        (
            "top-effect",
            r#"import Benitoite.Unofficial.IO.File
function sample() -> Result[String, IOError] uses File.Read["/**"]
 return File.readText(path: "/data/a")
end function
"#.to_owned(),
            "unknownSource",
            &[r#"reason: unknownSource"#, r#"requiredUpperBound: File.Read["/**"]"#, r#"knownUpperBound: File.Read"#, r#"uncoveredAtom: File.Read"#],
        ),
        (
            "two-atoms",
            r#"import Benitoite.Unofficial.IO.File
function callee() -> Unit uses File.Read["/**"]
end function
function sample() -> Unit uses File.Read["/data/**", "/backup/**"]
 callee()
end function
"#.to_owned(),
            "atomicCoverOnly",
            &[r#"reason: atomicCoverOnly"#, r#"requiredUpperBound: File.Read["/backup/**"], File.Read["/data/**"]"#, r#"knownUpperBound: File.Read["/**"]"#, r#"uncoveredAtom: File.Read["/**"]"#],
        ),
    ];
    for (name, source, reason, fields) in cases {
        let (_, _, _, diagnostics) =
            crate::typeck::test_support::check_files(&[(".bnt", source.as_str())], false);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        let [error] = errors.as_slice() else {
            panic!("{name}: {errors:#?}");
        };
        assert_eq!(error.code, Some(crate::diag::DiagCode::E0519), "{name}");
        assert!(!error.message.contains(reason), "{name}: {error:#?}");
        assert_eq!(scope_reason(error), Some(*reason), "{name}");
        assert_eq!(start_version_fields(error), *fields, "{name}: {error:#?}");
        assert_plain_scope_text(error);
    }
}
