//! 篩の述語の中の標準の組の要素の取り出し（設計書 01-06「Refinement types」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::base::BindingId;
use crate::diag::{DiagCode as C, Diagnostic};
use crate::modules::LoadOutput;
use crate::proof::steps::{NoRecord, Phase, with_meter};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::Item;
use crate::typeck::TypeckOutput;
use crate::typeck::refine_projections::{
    DATA_PROJECTIONS, data_projection, projection_constructor,
};
use crate::typeck::test_support::check_files;
use crate::types::refine::{ConName, Term, TermVar};
use crate::types::{Ty, TyCon};

const MAIN: &str = "function main() -> Unit\n  ()\nend function\n";

fn check(source: &str) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    let text = format!("{source}\n{MAIN}");
    check_files(&[("main.bnt", text.as_str())], true)
}

fn errors(diagnostics: &[Diagnostic]) -> Vec<C> {
    diagnostics
        .iter()
        .filter(|d| d.is_error())
        .filter_map(|d| d.code)
        .collect()
}

fn function_binding(load: &LoadOutput, resolved: &ResolveOutput, name: &str) -> BindingId {
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item
                && function.name.text == name
            {
                resolved.decls.get(function.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {name} が無い"))
}

// 表の五行が、標準の宣言の関数・引数名・構成子・欄の位置と合う。取り出しの関数の結果の型が
// 構成子のその位置の欄の型（型パラメータ）と同じであることで、位置が本体の取り出しと合うことを
// 確かめる。
#[test]
fn table_rows_match_the_standard_declarations() {
    let (_, resolved, out, diagnostics) = check("");
    assert_eq!(errors(&diagnostics), vec![]);
    assert_eq!(DATA_PROJECTIONS.len(), 5);
    for row in DATA_PROJECTIONS {
        let function = resolved.stdlib(row.function).unwrap();
        let found = data_projection(&resolved, function).unwrap();
        assert_eq!(
            (found.function, found.constructor, found.position),
            (row.function, row.constructor, row.position)
        );
        let scheme = out.decl_types.get(function).unwrap();
        assert_eq!(
            scheme.param_names,
            vec![row.parameter.to_owned()],
            "{}",
            row.function
        );
        let constructor = projection_constructor(&resolved, row).unwrap();
        let BindingKind::Ctor { data, .. } = resolved.bindings.get(constructor).unwrap().kind
        else {
            panic!("{} は構成子でない", row.constructor);
        };
        let ctor = out
            .adts
            .get(data)
            .unwrap()
            .ctors
            .iter()
            .find(|ctor| ctor.binding == constructor)
            .unwrap();
        let field = &ctor.fields[usize::try_from(row.position).unwrap()];
        assert_eq!(&scheme.ret, field, "{}", row.function);
        let Ty::Con(TyCon::Adt(owner), _, _) = &scheme.params[0] else {
            panic!("{} の引数が data でない", row.function);
        };
        assert_eq!(*owner, data, "{}", row.function);
    }
}

// 篩の述語の閉じた評価は、構成子の値の欄を読む。本体の取り出しの結果（golden
// `refinement-pair-elements-run` の実行時の出力）と同じ真偽になる。
#[test]
fn lowered_projections_evaluate_the_constructor_fields() {
    let source = "\
function f1(p: refinement(x: Pair[Integer, Integer]) where Pair.first(x) = 10) -> Unit
  ()
end function
function f2(p: refinement(x: Pair[Integer, Integer]) where Pair.second(x) = 10) -> Unit
  ()
end function
function f3(t: refinement(x: Triple[Integer, Integer, Integer]) where Triple.first(x) = 10) -> Unit
  ()
end function
function f4(t: refinement(x: Triple[Integer, Integer, Integer]) where Triple.second(x) = 10) -> Unit
  ()
end function
function f5(t: refinement(x: Triple[Integer, Integer, Integer]) where Triple.third(x) = 30) -> Unit
  ()
end function";
    let (load, resolved, out, diagnostics) = check(source);
    assert_eq!(errors(&diagnostics), vec![]);
    let value = |constructor: &str, fields: &[i128]| Term::DataValue {
        constructor: ConName::declared(resolved.stdlib(constructor).unwrap()),
        fields: fields.iter().map(|n| Some(Term::Integer(*n))).collect(),
    };
    let pair = value("Benitoite.Pair.Pair", &[10, 20]);
    let triple = value("Benitoite.Triple.Triple", &[10, 20, 30]);
    for (name, value, expected) in [
        ("f1", &pair, true),
        ("f2", &pair, false),
        ("f3", &triple, true),
        ("f4", &triple, false),
        ("f5", &triple, true),
    ] {
        let binding = function_binding(&load, &resolved, name);
        let Ty::Refined(refined) = &out.decl_types.get(binding).unwrap().params[0] else {
            panic!("{name} の引数が篩の型でない");
        };
        let assignment = [(TermVar::Bound(0), value.clone())];
        let result = with_meter(u64::MAX, NoRecord, |meter| {
            crate::proof::closed::eval_pred_with(refined.pred(), &assignment, Phase::Search, meter)
        })
        .0
        .unwrap();
        assert_eq!(result, Some(expected), "{name}");
    }
}

// 連鎖・measure・名前付きの引数・型引数の幅は受理する。
#[test]
fn projections_compose_with_fields_measures_and_labels() {
    let source = "\
record Span
  low: Integer
  high: Integer
end record
type Inside = refinement(p: Pair[Integer, Span]) where Span.low(Pair.second(p)) <= Pair.first(p) and Pair.first(p) <= Span.high(Pair.second(p))
type Nested = refinement(p: Pair[Pair[Integer, Integer], Integer]) where Pair.first(Pair.first(p: p)) < Pair.second(p: p)
type Counted = refinement(p: Pair[List[Integer], Integer]) where List.length(Pair.first(p)) = Pair.second(p)
type Narrow = refinement(p: Pair[Integer8, Integer8]) where Pair.first(p) < Pair.second(p)
type Last = refinement(t: Triple[Integer, Integer, Integer]) where Triple.third(t: t) < 3
function count(p: Counted) -> refinement(n: Integer) where 0 <= n
  match p with
    case Pair(_, n) -> return n
  end match
end function";
    let (_, _, _, diagnostics) = check(source);
    assert_eq!(errors(&diagnostics), vec![]);
}

// 多相の欄の幅は型引数を代入して読む。幅の違う比較は E0401 である（record の欄も同じ）。
#[test]
fn projection_widths_follow_the_type_arguments() {
    let source = "\
record Two[A, B]
  a: A
  b: B
end record
type Mixed = refinement(t: Two[Integer8, Integer]) where Two.a(t) < Two.b(t)
type MixedPair = refinement(p: Pair[Integer8, Integer]) where Pair.first(p) < Pair.second(p)
type Same = refinement(t: Two[Integer8, Integer8]) where Two.a(t) < Two.b(t)";
    let (_, _, _, diagnostics) = check(source);
    assert_eq!(errors(&diagnostics), vec![C::E0401, C::E0401]);
}

// 誤った引数名は E0451、利用者の同名の関数は E0469（関数の呼出し）、sort の無い要素を値に
// 使うと E0469 である。
#[test]
fn projection_rejections_keep_their_codes() {
    let label = "type Bad = refinement(p: Pair[Integer, Integer]) where Pair.first(t: p) < 3";
    let (_, _, _, diagnostics) = check(label);
    assert_eq!(errors(&diagnostics), vec![C::E0451]);
    let user = "\
function first(p: Pair[Integer, Integer]) -> Integer
  match p with
    case Pair(a, _) -> return a
  end match
end function
type Small = refinement(p: Pair[Integer, Integer]) where first(p) < 3";
    let (_, _, _, diagnostics) = check(user);
    assert_eq!(errors(&diagnostics), vec![C::E0469]);
    let function = "\
type F = refinement(p: Pair[function(x: Integer) -> Integer, Integer]) where 0 < Pair.second(p)
type G = refinement(p: Pair[function(x: Integer) -> Integer, Integer]) where Pair.first(p) = Pair.first(p)";
    let (_, _, _, diagnostics) = check(function);
    assert_eq!(errors(&diagnostics), vec![C::E0469]);
}

// 本体の取り出しの呼出しの結果は欄の事実を持たない。E0474 に `match` の腕の案内を一つずつ
// 付け、`bind` のパターンは示さない。取り出しを呼ばない定義には付けない。
#[test]
fn body_projection_calls_suggest_match_arms() {
    let source = "\
type Ordered = refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)
function gap(p: Ordered) -> refinement(g: Integer) where 0 <= g
  return Pair.second(p) - Pair.first(p)
end function
function plain(n: Integer) -> refinement(g: Integer) where 0 <= g
  return n
end function";
    let (_, _, _, diagnostics) = check(source);
    let rejected: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|d| d.code == Some(C::E0474))
        .collect();
    assert_eq!(rejected.len(), 2);
    let suggestions = |d: &Diagnostic| {
        d.helps
            .iter()
            .filter(|help| help.message.contains("`match` arm"))
            .map(|help| help.message.clone())
            .collect::<Vec<_>>()
    };
    let [gap, plain] = rejected.as_slice() else {
        panic!("E0474 が二つでない");
    };
    let gap = suggestions(gap);
    assert_eq!(gap.len(), 1, "{gap:?}");
    assert!(gap[0].contains("`Pair.first`"), "{gap:?}");
    assert!(gap[0].contains("`case Pair(a, b) -> ...`"), "{gap:?}");
    assert!(!gap[0].contains("bind"), "{gap:?}");
    assert_eq!(suggestions(plain), Vec::<String>::new());
}

fn projection_help(d: &Diagnostic) -> bool {
    d.helps
        .iter()
        .any(|help| help.message.contains("`match` arm"))
}

// 案内は、満たせなかった値が本体の取り出しの呼出しの結果に由来する E0474 にだけ付ける。同じ定義で
// 別の値に取り出しを呼んでいても、無関係な E0474 には付けない。
#[test]
fn projection_guidance_follows_the_rejected_value() {
    let need = "\
function needPos(x: refinement(n: Integer) where 0 < n) -> Integer
  return x
end function";
    for (body, expected) in [
        ("  bind a <- Pair.first(p)\n  return needPos(y) + a", false),
        ("  bind a <- Pair.first(p)\n  return needPos(a) + y", true),
        (
            "  bind a: Integer <- Pair.first(p)\n  return needPos(a) + y",
            true,
        ),
    ] {
        let source = format!(
            "{need}\nfunction f(p: Pair[Integer, Integer], y: Integer) -> Integer\n{body}\nend function"
        );
        let (_, _, _, diagnostics) = check(&source);
        let rejected: Vec<&Diagnostic> = diagnostics
            .iter()
            .filter(|d| d.code == Some(C::E0474))
            .collect();
        assert_eq!(rejected.len(), 1, "{body}: {diagnostics:?}");
        assert_eq!(projection_help(rejected[0]), expected, "{body}");
    }
}

// 入れ子の取り出し、接尾辞の付いた幅の整数、別名の import からの取り出しを篩の中で読む。幅の違う
// 整数と幅の外の整数は E0401 である。
#[test]
fn projections_read_nesting_widths_and_aliases() {
    let source = "\
import Benitoite.Pair as P
type Inner = refinement(p: Pair[Pair[Integer, Integer], Integer]) where Pair.second(Pair.first(p)) < Pair.second(p)
type Aliased = refinement(p: Pair[Integer, Integer]) where P.first(p) <= P.second(p)
type Small = refinement(p: Pair[Integer8, Integer]) where Pair.first(p) = 1s8";
    let (_, _, _, diagnostics) = check(source);
    assert_eq!(errors(&diagnostics), Vec::<C>::new(), "{diagnostics:?}");
    let widths = "\
type Wide = refinement(p: Pair[Integer8, Integer]) where Pair.first(p) = 1s64
type Far = refinement(p: Pair[Integer8, Integer]) where Pair.first(p) = 200";
    let (_, _, _, diagnostics) = check(widths);
    assert_eq!(errors(&diagnostics), vec![C::E0401, C::E0401]);
}

// 利用者のモジュールの `first` は、組の取り出しと同じ形で呼んでも標準の取り出しではない（E0469）。
#[test]
fn user_modules_named_like_the_tuples_are_not_projections() {
    let module = "\
public function first(p: Pair[Integer, Integer]) -> Integer
  match p with
    case Pair(a, _) -> return a
  end match
end function
";
    let main = format!(
        "import Tuples as T\ntype Small = refinement(p: Pair[Integer, Integer]) where T.first(p) < 3\n{MAIN}"
    );
    let (_, _, _, diagnostics) =
        check_files(&[("main.bnt", main.as_str()), ("Tuples.bnt", module)], true);
    assert_eq!(errors(&diagnostics), vec![C::E0469], "{diagnostics:?}");
}
