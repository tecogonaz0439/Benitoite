//! 篩の述語の式を型の項へ写す（設計書 01-06「Scoped opaque standard types」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::base::{BindingId, BytePos, FileId, ModuleId, NodeId, Span};
use crate::diag::DiagCode as C;
use crate::modules::LoadOutput;
use crate::resolve::test_support::resolve_files;
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::{BinOp, BinaryExpr, Expr, Item, LitExpr, TypeExpr, UnitExpr};
use crate::typeck::infer::{
    Constraint, IRefinedTy, ITy, ReasonKind, RefineObligation, ValueCtxEntry, ValueCtxId,
};
use crate::typeck::refine_lower::{self, TermNames};
use crate::typeck::resolved_index::ResolvedIndex;
use crate::typeck::test_support::{check_files, check_user_files};
use crate::typeck::{RefineOutcome, TypeckOutput};
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId as B, RangeIndex};
use crate::types::refine::{
    BinderName, Comparison, ConName, FieldRef, FloatClass, FloatWidth, Measure, Pred, Sort,
    SortCtx, Term, TermVar,
};
use crate::types::scope::{HostPattern, Kind, PathPattern, Range};
use crate::types::{EffectName, Scheme, Ty, TyCon};
use std::sync::Arc;

/// 構文解析と名前解決を通した AST と、その解決の出力。
fn resolve(source: &str) -> (LoadOutput, ResolveOutput) {
    let (load, out, _) = resolve_files(&[("main.bnt", source)]);
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    (load, out)
}
/// 各関数の引数 `q` の篩 `{v | v = <term>}` の右辺を、一つのソースにまとめて用意する。
fn source_with_terms(terms: &[&str]) -> String {
    let mut source = String::from(
        "record Inner\n  value: Integer\nend record\nrecord Outer\n  inner: Inner\n  items: List[Integer]\n  name: String\nend record\n",
    );
    for (index, term) in terms.iter().enumerate() {
        source.push_str(&format!(
            "function f{index}(x: Integer, n: Integer, r: Outer, q: refinement(v: Integer) where v = {term}) -> Unit\n  return ()\nend function\n"
        ));
    }
    source
}
/// 関数 `target` の引数 `q` の篩の述語の右辺。
fn predicate_rhs<'a>(load: &'a LoadOutput, target: &str) -> &'a Expr {
    let declaration = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item {
                (function.name.text == target).then_some(function)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {target} が無い"));
    let parameter = declaration
        .params
        .iter()
        .find(|parameter| parameter.name.text == "q")
        .unwrap_or_else(|| panic!("引数 q が無い"));
    let Some(TypeExpr::Refined(refined)) = &parameter.ty else {
        panic!("引数 q の型が篩でない");
    };
    let Expr::Binary(comparison) = refined.pred.as_ref() else {
        panic!("述語が比較でない");
    };
    assert_eq!(comparison.op, BinOp::Eq);
    comparison.rhs.as_ref()
}
/// 述語を一つずつ持つ関数のソース。判定の呼び出しの名前の表を試すため、標準にまだ無い
/// 判定の関数と同じ名前の関数を利用者の所に置き、テストで標準の名前へ対応づける。
fn source_with_predicates(predicates: &[&str]) -> String {
    let mut source = String::from(
        "record Inner\n  value: Integer\nend record\nrecord Outer\n  inner: Inner\n  items: List[Integer]\n  name: String\nend record\ndata Shape\n  Circle(Integer)\n  Square(Integer)\nend data\nfunction charactersIn(text: String, minimum: Character, maximum: Character) -> Boolean\n  return false\nend function\nfunction pathMatches(pattern: String, path: String) -> Boolean\n  return false\nend function\nfunction hostMatches(pattern: String, host: String) -> Boolean\n  return false\nend function\n",
    );
    for (index, predicate) in predicates.iter().enumerate() {
        source.push_str(&format!(
            "function g{index}(x: Integer, n: Integer, r: Outer, sh: Shape, p: String, h: String, q: refinement(v: Integer) where {predicate}) -> Unit\n  return ()\nend function\n"
        ));
    }
    source
}
/// 関数 `target` の引数 `q` の篩の述語そのもの。
fn predicate_expr<'a>(load: &'a LoadOutput, target: &str) -> &'a Expr {
    let declaration = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item {
                (function.name.text == target).then_some(function)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {target} が無い"));
    let parameter = declaration
        .params
        .iter()
        .find(|parameter| parameter.name.text == "q")
        .unwrap_or_else(|| panic!("引数 q が無い"));
    let Some(TypeExpr::Refined(refined)) = &parameter.ty else {
        panic!("引数 q の型が篩でない");
    };
    refined.pred.as_ref()
}
/// 利用者の所に置いた判定の関数を、標準ライブラリの宣言として扱う。
///
/// 標準にまだ関数が無い名前を、呼び出しの表と引数の形の検査だけ試すための準備である。
fn label_standard(out: &mut ResolveOutput, name: &str, full_name: &str) {
    let id = out
        .bindings
        .iter()
        .find_map(|(id, binding)| {
            (binding.name == name && binding.kind == BindingKind::Fn).then_some(id)
        })
        .unwrap_or_else(|| panic!("関数 {name} が無い"));
    out.stdlib_names.insert(full_name.to_string(), id);
}
fn constructor(out: &ResolveOutput, name: &str) -> crate::base::BindingId {
    out.bindings
        .iter()
        .find_map(|(id, binding)| {
            (binding.name == name && matches!(binding.kind, BindingKind::Ctor { .. })).then_some(id)
        })
        .unwrap_or_else(|| panic!("構成子 {name} が無い"))
}
/// 述語の中の名前を項の変数と欄へ対応づける、テストのための文脈。
struct TestNames {
    variables: Vec<(
        crate::base::BindingId,
        TermVar,
        Sort,
        Option<crate::types::builtin::BuiltinTypeId>,
    )>,
    fields: Vec<(crate::base::BindingId, FieldRef)>,
    nominal: Option<crate::base::BindingId>,
}
impl SortCtx for TestNames {
    fn bound(&self, index: u32) -> Option<Sort> {
        self.variables.iter().find_map(|(_, variable, sort, _)| {
            (*variable == TermVar::Bound(index)).then(|| sort.clone())
        })
    }

    fn local(&self, id: crate::base::BindingId) -> Option<Sort> {
        self.variables.iter().find_map(|(_, variable, sort, _)| {
            (*variable == TermVar::Local(id)).then(|| sort.clone())
        })
    }
}
impl TermNames for TestNames {
    fn variable(&self, binding: crate::base::BindingId) -> Option<TermVar> {
        self.variables
            .iter()
            .find_map(|(id, variable, _, _)| (*id == binding).then(|| variable.clone()))
    }

    fn field(
        &self,
        binding: crate::base::BindingId,
        _receiver: Option<&crate::types::refine::Term>,
    ) -> Option<FieldRef> {
        self.fields
            .iter()
            .find_map(|(id, field)| (*id == binding).then(|| field.clone()))
    }

    fn nominal(
        &self,
        _term: &crate::types::refine::Term,
    ) -> Option<(crate::base::BindingId, Vec<crate::types::Ty>)> {
        self.nominal.map(|data| (data, Vec::new()))
    }

    fn constructor_data(
        &self,
        _constructor: crate::base::BindingId,
    ) -> Option<crate::base::BindingId> {
        self.nominal
    }

    fn field_receiver_ok(
        &self,
        _reference: &FieldRef,
        _receiver: &crate::types::refine::Term,
    ) -> bool {
        true
    }

    fn constructor_receiver_ok(
        &self,
        _constructor: crate::base::BindingId,
        _receiver: &crate::types::refine::Term,
    ) -> bool {
        true
    }

    fn integer_width(&self, variable: &TermVar) -> Option<crate::types::builtin::BuiltinTypeId> {
        self.variables.iter().find_map(|(_, candidate, _, width)| {
            (candidate == variable).then_some(*width).flatten()
        })
    }

    fn field_integer_width(
        &self,
        reference: &FieldRef,
        _receiver: &crate::types::refine::Term,
    ) -> Option<crate::types::builtin::BuiltinTypeId> {
        if reference.result == Sort::Integer {
            Some(crate::types::builtin::BuiltinTypeId::INTEGER)
        } else {
            None
        }
    }
}
/// 関数 `target` の宣言に出てくる束縛の番号を、値の束縛の深さへ写す。
///
/// 標準ライブラリにも同じ名前の局所があるので、名前ではなく宣言のノードから束縛を引く。
fn names_for(
    load: &LoadOutput,
    out: &ResolveOutput,
    target: &str,
    parameters: &[(&str, Sort)],
) -> TestNames {
    let declaration = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item {
                (function.name.text == target).then_some(function)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {target} が無い"));
    let refined = declaration
        .params
        .iter()
        .find(|parameter| parameter.name.text == "q")
        .and_then(|parameter| match &parameter.ty {
            Some(TypeExpr::Refined(refined)) => Some(refined),
            _ => None,
        })
        .unwrap_or_else(|| panic!("引数 q の型が篩でない"));
    let binder_id = out
        .decls
        .get(refined.id)
        .copied()
        .unwrap_or_else(|| panic!("束縛名の束縛が無い"));
    let mut variables = vec![(
        binder_id,
        TermVar::Bound(0),
        Sort::Integer,
        Some(crate::types::builtin::BuiltinTypeId::INTEGER),
    )];
    for (index, (name, sort)) in parameters.iter().enumerate() {
        let parameter = declaration
            .params
            .iter()
            .find(|parameter| parameter.name.text == *name)
            .unwrap_or_else(|| panic!("引数 {name} が無い"));
        let id = out
            .decls
            .get(parameter.id)
            .copied()
            .unwrap_or_else(|| panic!("引数 {name} の束縛が無い"));
        let depth = u32::try_from(parameters.len() - index).unwrap();
        let width = if *sort == Sort::Integer {
            Some(crate::types::builtin::BuiltinTypeId::INTEGER)
        } else {
            None
        };
        variables.push((id, TermVar::Bound(depth), sort.clone(), width));
    }
    let fields: Vec<(crate::base::BindingId, FieldRef)> = out
        .bindings
        .iter()
        .filter_map(|(id, binding)| {
            if let BindingKind::Field { record, index } = binding.kind {
                Some((
                    id,
                    FieldRef {
                        owner: record,
                        constructor: record,
                        position: index,
                        result: field_sort(&binding.name),
                    },
                ))
            } else {
                None
            }
        })
        .collect();
    let nominal = fields.first().map(|(_, field)| field.owner).or_else(|| {
        out.bindings.iter().find_map(|(_, binding)| {
            if let BindingKind::Ctor { data, .. } = binding.kind {
                Some(data)
            } else {
                None
            }
        })
    });
    TestNames {
        variables,
        fields,
        nominal,
    }
}
/// 幅のテストのための文脈。束縛名と引数の整数の幅を明示する。
fn width_names_for(
    load: &LoadOutput,
    out: &ResolveOutput,
    target: &str,
    parameters: &[(&str, B)],
    base: B,
) -> TestNames {
    let declaration = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item {
                (function.name.text == target).then_some(function)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {target} が無い"));
    let refined = declaration
        .params
        .iter()
        .find(|parameter| parameter.name.text == "q")
        .and_then(|parameter| match &parameter.ty {
            Some(TypeExpr::Refined(refined)) => Some(refined),
            _ => None,
        })
        .unwrap_or_else(|| panic!("引数 q の型が篩でない"));
    let binder_id = out
        .decls
        .get(refined.id)
        .copied()
        .unwrap_or_else(|| panic!("束縛名の束縛が無い"));
    let mut variables = vec![(binder_id, TermVar::Bound(0), Sort::Integer, Some(base))];
    for (index, (name, width)) in parameters.iter().enumerate() {
        let parameter = declaration
            .params
            .iter()
            .find(|parameter| parameter.name.text == *name)
            .unwrap_or_else(|| panic!("引数 {name} が無い"));
        let id = out
            .decls
            .get(parameter.id)
            .copied()
            .unwrap_or_else(|| panic!("引数 {name} の束縛が無い"));
        let depth = u32::try_from(parameters.len() - index).unwrap();
        variables.push((id, TermVar::Bound(depth), Sort::Integer, Some(*width)));
    }
    TestNames {
        variables,
        fields: Vec::new(),
        nominal: None,
    }
}
/// テストの record の欄の sort。
fn field_sort(name: &str) -> Sort {
    match name {
        "inner" => Sort::Data,
        "items" => Sort::List,
        "name" => Sort::String,
        _ => Sort::Integer,
    }
}
fn field_ref(out: &ResolveOutput, name: &str) -> FieldRef {
    let binding = out
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == name && matches!(binding.kind, BindingKind::Field { .. })
        })
        .map(|(_, binding)| binding)
        .unwrap_or_else(|| panic!("欄 {name} が無い"));
    let BindingKind::Field { record, index } = binding.kind else {
        panic!("欄 {name} が欄でない");
    };
    FieldRef {
        owner: record,
        constructor: record,
        position: index,
        result: field_sort(name),
    }
}
fn var(index: u32) -> Term {
    Term::Var(TermVar::Bound(index))
}
fn integer_ty() -> Ty {
    Ty::Con(
        TyCon::Builtin(B::INTEGER),
        Vec::new(),
        crate::types::builtin::RangeIndex::TOP,
    )
}
fn boolean_ty() -> Ty {
    Ty::Con(
        TyCon::Builtin(B::BOOLEAN),
        Vec::new(),
        crate::types::builtin::RangeIndex::TOP,
    )
}
fn list_ty(element: Ty) -> Ty {
    Ty::Con(
        TyCon::Builtin(B::LIST),
        vec![element],
        crate::types::builtin::RangeIndex::TOP,
    )
}
fn refined_ty(base: Ty, binder: &str, pred: Pred) -> Ty {
    Ty::refined(base, BinderName(binder.to_string()), pred)
}
/// 関数 `name` を型検査し、その署名の型を取り出す。
fn checked_scheme(source: &str, name: &str) -> (LoadOutput, ResolveOutput, TypeckOutput, Scheme) {
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let binding = load
        .asts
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
        .unwrap_or_else(|| panic!("関数 {name} が無い"));
    let scheme = out
        .decl_types
        .get(binding)
        .cloned()
        .unwrap_or_else(|| panic!("関数 {name} の署名が無い"));
    (load, resolved, out, scheme)
}
// 関門: 本物の標準宣言の可視性を名前解決で確かめる。組込みの直接の呼び出しでは
// private の誤りを検出できないので、利用者のファイルからの入口で守る。
#[test]
fn private_replace_values_is_not_callable() {
    let rows = [
        // Lean: StandardModel.Primitive.name / signature の p278。
        ("Map.values(m)", false),
        // Lean: StandardMapReplaceValues.signature / StandardModel.Primitive.name の p076。
        ("Map.replaceValues(m: m, values: [])", true),
    ];
    for (call, private) in rows {
        let source = format!(
            "function probe(m: Map[Integer, Integer]) -> Unit\n  bind _ <- {call}\n  ()\nend function\n"
        );
        let (load, resolved, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(load.diagnostics.is_empty(), "{diagnostics:#?}");
        if private {
            assert_eq!(resolved.diagnostics.len(), 1, "{diagnostics:#?}");
            let diagnostic = &resolved.diagnostics[0];
            // 名前解決は、別のモジュールの private な宣言を E0330 で断る。
            assert_eq!(diagnostic.code, Some(C::E0330), "{diagnostics:#?}");
        } else {
            assert!(
                diagnostics.iter().all(|d| !d.is_error()),
                "{diagnostics:#?}"
            );
        }
    }
}
// 関門: 依存する篩を持つ本物の非公開宣言を型検査し、Lean の署名と比較する。
// 本体の直接の試験では前の引数を参照する篩の脱落や番号の違いを検出できない。
#[test]
fn replace_values_signature_matches_lean() {
    use crate::types::{BuiltinConstraint, EffectSet, ParamKind, TypeParamInfo};

    let (_, _, _, actual) = checked_scheme(
        "function main() -> Unit\n  ()\nend function\n",
        "replaceValues",
    );
    let map = |value| {
        Ty::Con(
            TyCon::Builtin(B::MAP),
            vec![Ty::Param(0), value],
            RangeIndex::TOP,
        )
    };
    let measure = |kind, index| Term::Measure(kind, Box::new(var(index)));
    // Lean: StandardMapReplaceValues.signature。values の時点で m は Bound(1)、
    // 結果の時点で m は Bound(2)。期待は Lean の tel の番号から定める。
    let expected = Scheme {
        type_params: vec![
            TypeParamInfo {
                name: "K".into(),
                kind: ParamKind::Value,
                builtin: Some(BuiltinConstraint::Key),
            },
            TypeParamInfo {
                name: "V".into(),
                kind: ParamKind::Value,
                builtin: None,
            },
            TypeParamInfo {
                name: "U".into(),
                kind: ParamKind::Value,
                builtin: None,
            },
        ],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        param_names: vec!["m".into(), "values".into()],
        params: vec![
            map(Ty::Param(1)),
            refined_ty(
                list_ty(Ty::Param(2)),
                "vs",
                Pred::Eq(
                    measure(Measure::ListLength, 0),
                    measure(Measure::MapSize, 1),
                ),
            ),
        ],
        ret: refined_ty(
            map(Ty::Param(2)),
            "r",
            Pred::Eq(measure(Measure::MapSize, 0), measure(Measure::MapSize, 2)),
        ),
        effects: EffectSet::default(),
        wrote_io_all: false,
    };
    assert_eq!(actual, expected);
}
// 門: 篩の項に書ける形が、型の項の形へ黙って落ちずに写ることを守る。
// 表の行は、束縛名・引数・全幅の整数・文字・小数・真偽値・単位・文字列・
// 加算・減算・単項負号・定数倍・measure・欄の射影である。
#[test]
fn linear_terms_are_lowered() {
    let terms: Vec<&str> = vec![
        "v",
        "x",
        "n",
        "r",
        "42",
        "-42",
        "9223372036854775807",
        "-9223372036854775808",
        "18446744073709551615u64",
        "127s8",
        "255u8",
        "1.5",
        "-1.5",
        "1.5f32",
        "1.25m",
        "true",
        "()",
        "\"abc\"",
        "'a'",
        "v + 1",
        "v - 1",
        "-v",
        "2 * v",
        "v * 2s8",
        "String.byteLength(Outer.name(r))",
        "Outer.inner(r)",
        "Inner.value(Outer.inner(r))",
        "List.length(Outer.items(r))",
    ];
    let (load, out) = resolve(&source_with_terms(&terms));
    let expected: Vec<Term> = vec![
        var(0),
        var(3),
        var(2),
        var(1),
        Term::Integer(42),
        Term::Integer(-42),
        Term::Integer(i128::from(i64::MAX)),
        Term::Integer(i128::from(i64::MIN)),
        Term::Integer(i128::from(u64::MAX)),
        Term::Integer(127),
        Term::Integer(255),
        Term::Float64(1.5_f64.to_bits()),
        Term::Float64((-1.5_f64).to_bits()),
        Term::Float32(1.5_f32.to_bits()),
        Term::Decimal {
            coefficient: 125,
            scale: 2,
        },
        Term::Boolean(true),
        Term::Unit,
        Term::String(Arc::from("abc")),
        Term::Character('a'),
        Term::Add(Box::new(var(0)), Box::new(Term::Integer(1))),
        Term::Add(Box::new(var(0)), Box::new(Term::Integer(-1))),
        Term::Neg(Box::new(var(0))),
        Term::Scale(2, Box::new(var(0))),
        Term::Scale(2, Box::new(var(0))),
        Term::Measure(
            Measure::StringBytes,
            Box::new(Term::Field(field_ref(&out, "name"), Box::new(var(1)))),
        ),
        Term::Field(field_ref(&out, "inner"), Box::new(var(1))),
        Term::Field(
            field_ref(&out, "value"),
            Box::new(Term::Field(field_ref(&out, "inner"), Box::new(var(1)))),
        ),
        Term::Measure(
            Measure::ListLength,
            Box::new(Term::Field(field_ref(&out, "items"), Box::new(var(1)))),
        ),
    ];
    assert_eq!(terms.len(), expected.len());
    for (index, (source_term, expected)) in terms.iter().zip(expected.iter()).enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        let actual = match refine_lower::term(&ResolvedIndex::new(&out), &names, expr) {
            Ok(term) => term,
            Err(diagnostic) => panic!("{source_term}: {diagnostic:?}"),
        };
        assert_eq!(&actual, expected, "{source_term}");
    }
}
// 門: 幅の外の整数の定数が、その位置の幅の誤りになり、上端・下端ちょうどの定数が
// 通ることを守る。
#[test]
fn constant_outside_width_is_rejected() {
    let rows: Vec<(&str, Option<C>)> = vec![
        ("127s8", None),
        ("-128s8", None),
        ("255u8", None),
        ("65535u16", None),
        ("4294967295u32", None),
        ("18446744073709551615u64", None),
        ("9223372036854775807", None),
        ("-9223372036854775808", None),
        ("v - 127s8", None),
        ("-(127s8)", None),
        ("-(9223372036854775807)", None),
        ("128s8", Some(C::E0447)),
        ("-129s8", Some(C::E0447)),
        ("256u8", Some(C::E0446)),
        ("65536u16", Some(C::E0447)),
        ("4294967296u32", Some(C::E0447)),
        ("18446744073709551616u64", Some(C::E0447)),
        ("9223372036854775808", Some(C::E0408)),
        ("-9223372036854775809", Some(C::E0408)),
        ("v - 128s8", Some(C::E0447)),
        ("v - 9223372036854775808", Some(C::E0408)),
        ("-(128s8)", Some(C::E0447)),
        ("-(9223372036854775808)", Some(C::E0408)),
        ("-1u8", Some(C::E0405)),
    ];
    let terms: Vec<&str> = rows.iter().map(|(term, _)| *term).collect();
    let (load, out) = resolve(&source_with_terms(&terms));
    for (index, (source_term, expected)) in rows.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        let actual = refine_lower::term(&ResolvedIndex::new(&out), &names, expr);
        match expected {
            None => assert!(actual.is_ok(), "{source_term}: {actual:?}"),
            Some(code) => match actual {
                Ok(term) => panic!("{source_term}: {term:?}"),
                Err(diagnostic) => assert_eq!(diagnostic.code, Some(*code), "{source_term}"),
            },
        }
    }
}
// 門: 篩の中で評価できない式が、理由を区別した誤りになることを守る。
#[test]
fn div_in_refinement_is_rejected_with_reason() {
    let rows = [
        ("v div x", "div"),
        ("v mod x", "mod"),
        ("v div 0", "div"),
        ("v mod 0", "mod"),
        ("v div (0 - 0)", "div"),
        ("v mod (2 - 2)", "mod"),
        ("v / 2", "/"),
        ("v * x", "*"),
        ("String.trim(\"a\")", "a function call"),
        ("if true then 1 else 2 end if", "if"),
        ("match v with case _ -> 1 end match", "match"),
        ("lambda() return 1 end lambda", "lambda"),
    ];
    let terms: Vec<&str> = rows.iter().map(|(term, _)| *term).collect();
    let (load, out) = resolve(&source_with_terms(&terms));
    for (index, (source_term, reason)) in rows.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        match refine_lower::term(&ResolvedIndex::new(&out), &names, expr) {
            Ok(term) => panic!("{source_term}: {term:?}"),
            Err(diagnostic) => {
                assert_eq!(diagnostic.code, Some(C::E0469), "{source_term}");
                assert!(
                    diagnostic.message.contains(reason),
                    "{source_term}: {}",
                    diagnostic.message
                );
            }
        }
    }
}

#[test]
fn div_mod_with_constant_divisor_are_lowered() {
    let rows = [
        "v div 2",
        "v mod 2",
        "v div (1 + 1)",
        "v mod (0 - 1)",
        "v mod (2 * 3)",
        "(v + 1) mod 2",
    ];
    let terms: Vec<&str> = rows.to_vec();
    let (load, out) = resolve(&source_with_terms(&terms));
    for (index, source_term) in rows.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        let term = refine_lower::term(&ResolvedIndex::new(&out), &names, expr)
            .unwrap_or_else(|diagnostic| panic!("{source_term}: {}", diagnostic.message));
        assert!(
            matches!(term, Term::App { ref head, .. }
                if matches!(head.symbol, crate::types::refine::SymbolRef::Builtin(
                    crate::types::refine::LogicBuiltin::IntDiv
                        | crate::types::refine::LogicBuiltin::IntMod))),
            "{source_term}: {term:?}"
        );
    }
}
// 門: 記号の適用の引数が署名の引数の sort と合わない述語を E0401 で断り、
// div・mod の右辺のリテラルを畳む前にも幅を照らす。
#[test]
fn predicate_app_argument_sorts_and_divisor_widths_are_checked() {
    let bad = [
        "function f(s: String) -> refinement(v: Integer) where s div 2 = 0\n  return 0\nend function\nfunction main() -> Unit\n  ()\nend function",
        "record R\n  text: String\nend record\nfunction f(r: R) -> refinement(v: Integer) where R.text(r) div 2 = 0\n  return 0\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function f(xs: List[Integer]) -> refinement(v: Integer) where (List.length(xs) + \"a\") mod 2 = 0\n  return 0\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function f(x: refinement(v: Integer8) where v mod (200 - 198) = 0) -> Integer8\n  return 0s8\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in bad {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0401)),
            "{source}\n{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{source}\n{diagnostics:#?}"
        );
    }
    let good = "function f(x: refinement(v: Integer8) where v mod (2 - 1) = 0) -> Integer8\n  return 0s8\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", good)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

// 門: measure の引数に入れ子の measure や関数呼び出しを書けないことを守る。
#[test]
fn nested_measure_is_rejected() {
    let rows = [
        "String.byteLength(String.trim(\"a\"))",
        "String.byteLength(String.characterCount(\"a\"))",
        "List.length(v + 1)",
    ];
    let (load, out) = resolve(&source_with_terms(&rows));
    for (index, source_term) in rows.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        match refine_lower::term(&ResolvedIndex::new(&out), &names, expr) {
            Ok(term) => panic!("{source_term}: {term:?}"),
            Err(diagnostic) => assert_eq!(diagnostic.code, Some(C::E0470), "{source_term}"),
        }
    }
}
// 門: 一つの束縛を複数の標準の完全名が指すとき、昇順で先の名前が measure でなくても、
// measure の名前で写すことを守る。束縛から完全名への逆引きの表が名前を一つしか
// 持たない退行を捕まえる（実際の標準ライブラリには重なる名前が無いので、既存の試験では届かない）。
#[test]
fn measure_is_found_among_several_standard_names() {
    let mut source = source_with_terms(&["count(Outer.items(r))"]);
    source.push_str("function count(xs: List[Integer]) -> Integer\n  return 0\nend function\n");
    let (load, mut out) = resolve(&source);
    label_standard(&mut out, "count", "Benitoite.Aaa.count");
    label_standard(&mut out, "count", "Benitoite.List.length");
    let names = names_for(
        &load,
        &out,
        "f0",
        &[
            ("x", Sort::Integer),
            ("n", Sort::Integer),
            ("r", Sort::Data),
        ],
    );
    let actual = match refine_lower::term(
        &ResolvedIndex::new(&out),
        &names,
        predicate_rhs(&load, "f0"),
    ) {
        Ok(term) => term,
        Err(diagnostic) => panic!("{diagnostic:?}"),
    };
    assert_eq!(
        actual,
        Term::Measure(
            Measure::ListLength,
            Box::new(Term::Field(field_ref(&out, "items"), Box::new(var(1)))),
        )
    );
}
// 門: 公開の射影の欄の連鎖は measure の入れ子ではなく、Term::Field の入れ子に写ることを守る。
#[test]
fn projection_route_is_not_a_nested_measure() {
    let rows = ["Inner.value(Outer.inner(r))", "List.length(Outer.items(r))"];
    let (load, out) = resolve(&source_with_terms(&rows));
    let expected = [
        Term::Field(
            field_ref(&out, "value"),
            Box::new(Term::Field(field_ref(&out, "inner"), Box::new(var(1)))),
        ),
        Term::Measure(
            Measure::ListLength,
            Box::new(Term::Field(field_ref(&out, "items"), Box::new(var(1)))),
        ),
    ];
    for (index, source_term) in rows.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("f{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
            ],
        );
        let expr = predicate_rhs(&load, &format!("f{index}"));
        let actual = match refine_lower::term(&ResolvedIndex::new(&out), &names, expr) {
            Ok(term) => term,
            Err(diagnostic) => panic!("{source_term}: {diagnostic:?}"),
        };
        assert_eq!(&actual, &expected[index], "{source_term}");
    }
}
fn comparison_leaf(term: Term) -> Pred {
    Pred::Eq(var(0), term)
}
fn and_chain(leaves: &[Pred]) -> Pred {
    let mut values = leaves.iter();
    let Some(first) = values.next() else {
        return Pred::True;
    };
    let mut value = first.clone();
    for next in values {
        value = Pred::And(Box::new(value), Box::new(next.clone()));
    }
    value
}
fn or_chain(leaves: &[Pred]) -> Pred {
    let mut values = leaves.iter();
    let Some(first) = values.next() else {
        return Pred::False;
    };
    let mut value = first.clone();
    for next in values {
        value = Pred::Or(Box::new(value), Box::new(next.clone()));
    }
    value
}
// 関門: 比較 6 種と and・or・not・true・false が Pred へ写り、同じ演算子の長い連なりを
// 写せることを守る。判定の呼び出しの表の行も、同じ表で確かめる。
#[test]
fn comparison_and_logic_are_lowered() {
    let long_count = if cfg!(feature = "gc-stress") {
        400
    } else {
        900
    };
    let long_predicate = (0..long_count)
        .map(|_| "v = 0")
        .collect::<Vec<_>>()
        .join(" and ");
    let mut predicates: Vec<String> = vec![
        "v = 3".into(),
        "v <> 3".into(),
        "v < 3".into(),
        "v <= 3".into(),
        "v > 3".into(),
        "v >= 3".into(),
        "1.5 < 2.5".into(),
        "'a' <= 'z'".into(),
        "1.0m = 1.00m".into(),
        "true = false".into(),
        "\"a\" = \"b\"".into(),
        "() = ()".into(),
        "1 < 2 and 3 < 4".into(),
        "1 < 2 or 3 < 4".into(),
        "not (1 < 2)".into(),
        "true".into(),
        "false".into(),
        "v = 0 and v = 1 and v = 2".into(),
        "v = 0 or v = 1 or v = 2".into(),
        "Shape.isCircle(sh)".into(),
        "charactersIn(text: \"abc\", minimum: 'a', maximum: 'z')".into(),
        "Float.isNaN(1.5)".into(),
        "Inner.value(Outer.inner(r)) = 0".into(),
        "List.length(Outer.items(r)) = 0".into(),
    ];
    predicates.push(long_predicate);
    let predicate_refs: Vec<&str> = predicates.iter().map(String::as_str).collect();
    let (load, mut out) = resolve(&source_with_predicates(&predicate_refs));
    label_standard(&mut out, "charactersIn", "Benitoite.String.charactersIn");
    let circle = constructor(&out, "Circle");
    let long_leaf = comparison_leaf(Term::Integer(0));
    let long_expected = and_chain(&vec![long_leaf; long_count]);
    let expected: Vec<Pred> = vec![
        Pred::Eq(var(0), Term::Integer(3)),
        Pred::Not(Box::new(Pred::Eq(var(0), Term::Integer(3)))),
        Pred::Lt(var(0), Term::Integer(3)),
        Pred::Le(var(0), Term::Integer(3)),
        Pred::Lt(Term::Integer(3), var(0)),
        Pred::Le(Term::Integer(3), var(0)),
        Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Lt,
            left: Term::Float64(1.5_f64.to_bits()),
            right: Term::Float64(2.5_f64.to_bits()),
        },
        Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Le,
            left: Term::Character('a'),
            right: Term::Character('z'),
        },
        Pred::Compare {
            sort: Sort::Decimal,
            op: Comparison::Eq,
            left: Term::Decimal {
                coefficient: 10,
                scale: 1,
            },
            right: Term::Decimal {
                coefficient: 100,
                scale: 2,
            },
        },
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: Term::Boolean(true),
            right: Term::Boolean(false),
        },
        Pred::Compare {
            sort: Sort::String,
            op: Comparison::Eq,
            left: Term::String(Arc::from("a")),
            right: Term::String(Arc::from("b")),
        },
        Pred::Compare {
            sort: Sort::Unit,
            op: Comparison::Eq,
            left: Term::Unit,
            right: Term::Unit,
        },
        Pred::And(
            Box::new(Pred::Lt(Term::Integer(1), Term::Integer(2))),
            Box::new(Pred::Lt(Term::Integer(3), Term::Integer(4))),
        ),
        Pred::Or(
            Box::new(Pred::Lt(Term::Integer(1), Term::Integer(2))),
            Box::new(Pred::Lt(Term::Integer(3), Term::Integer(4))),
        ),
        Pred::Not(Box::new(Pred::Lt(Term::Integer(1), Term::Integer(2)))),
        Pred::True,
        Pred::False,
        and_chain(&[
            comparison_leaf(Term::Integer(0)),
            comparison_leaf(Term::Integer(1)),
            comparison_leaf(Term::Integer(2)),
        ]),
        or_chain(&[
            comparison_leaf(Term::Integer(0)),
            comparison_leaf(Term::Integer(1)),
            comparison_leaf(Term::Integer(2)),
        ]),
        Pred::ConstructorIs {
            value: var(3),
            constructor: ConName::declared(circle),
        },
        Pred::CharactersIn {
            text: Term::String(Arc::from("abc")),
            lo: 'a',
            hi: 'z',
        },
        Pred::FloatClass {
            width: FloatWidth::Binary64,
            class: FloatClass::Nan,
            value: Term::Float64(1.5_f64.to_bits()),
        },
        Pred::Eq(
            Term::Field(
                field_ref(&out, "value"),
                Box::new(Term::Field(field_ref(&out, "inner"), Box::new(var(4)))),
            ),
            Term::Integer(0),
        ),
        Pred::Eq(
            Term::Measure(
                Measure::ListLength,
                Box::new(Term::Field(field_ref(&out, "items"), Box::new(var(4)))),
            ),
            Term::Integer(0),
        ),
        long_expected,
    ];
    assert_eq!(predicates.len(), expected.len());
    for (index, expected) in expected.iter().enumerate() {
        let names = names_for(
            &load,
            &out,
            &format!("g{index}"),
            &[
                ("x", Sort::Integer),
                ("n", Sort::Integer),
                ("r", Sort::Data),
                ("sh", Sort::Data),
                ("p", Sort::String),
                ("h", Sort::String),
            ],
        );
        let actual = match refine_lower::predicate(
            &ResolvedIndex::new(&out),
            &names,
            predicate_expr(&load, &format!("g{index}")),
        ) {
            Ok(predicate) => predicate,
            Err(diagnostic) => panic!("{}: {diagnostic:?}", predicates[index]),
        };
        assert_eq!(&actual, expected, "{}", predicates[index]);
    }

    // 構文解析は一つの二項演算の連なりを MAX_DEPTH で抑えるので、数千項の `and` は
    // ソースからは作れない。写しのループが長さで積み重ならないことは、AST を直接組んで確かめる。
    let span = crate::base::Span {
        file: crate::base::FileId(0),
        start: crate::base::BytePos(0),
        end: crate::base::BytePos(0),
    };
    let leaf = Expr::Lit(LitExpr {
        id: crate::base::NodeId(0),
        span,
        lit: crate::syntax::ast::Literal::Bool(true),
    });
    let mut chain = leaf.clone();
    let synthetic = if cfg!(feature = "gc-stress") {
        500
    } else {
        3_000
    };
    for _ in 1..synthetic {
        chain = Expr::Binary(BinaryExpr {
            id: crate::base::NodeId(0),
            span,
            op: BinOp::And,
            op_span: span,
            lhs: Box::new(chain),
            rhs: Box::new(leaf.clone()),
        });
    }
    let names = TestNames {
        variables: Vec::new(),
        fields: Vec::new(),
        nominal: None,
    };
    let actual = match refine_lower::predicate(
        &ResolvedIndex::new(&ResolveOutput::default()),
        &names,
        &chain,
    ) {
        Ok(predicate) => predicate,
        Err(diagnostic) => panic!("{diagnostic:?}"),
    };
    assert_eq!(actual, and_chain(&vec![Pred::True; synthetic]));
}
const NAN: &[FloatClass] = &[FloatClass::Nan];
const FINITE: &[FloatClass] = &[FloatClass::Finite];
const INFINITE: &[FloatClass] = &[FloatClass::PositiveInfinity, FloatClass::NegativeInfinity];
const POSITIVE_INFINITY: &[FloatClass] = &[FloatClass::PositiveInfinity];
const NEGATIVE_INFINITY: &[FloatClass] = &[FloatClass::NegativeInfinity];
const POSITIVE_ZERO: &[FloatClass] = &[FloatClass::PositiveZero];
const NEGATIVE_ZERO: &[FloatClass] = &[FloatClass::NegativeZero];
// 関門: Float・Float32 の分類の名前が、Lean の floatClassesOf・floatWidthOf の
// 一対一の表に対応することを守る。標準にまだ無い名前も表として確かめる。
#[test]
fn float_class_names_map_one_to_one() {
    let rows: Vec<(&str, &str, FloatWidth, &[FloatClass])> = vec![
        ("Float", "isNaN", FloatWidth::Binary64, NAN),
        ("Float", "isFinite", FloatWidth::Binary64, FINITE),
        ("Float", "isInfinite", FloatWidth::Binary64, INFINITE),
        (
            "Float",
            "isPositiveInfinity",
            FloatWidth::Binary64,
            POSITIVE_INFINITY,
        ),
        (
            "Float",
            "isNegativeInfinity",
            FloatWidth::Binary64,
            NEGATIVE_INFINITY,
        ),
        (
            "Float",
            "isPositiveZero",
            FloatWidth::Binary64,
            POSITIVE_ZERO,
        ),
        (
            "Float",
            "isNegativeZero",
            FloatWidth::Binary64,
            NEGATIVE_ZERO,
        ),
        ("Float32", "isNaN", FloatWidth::Binary32, NAN),
        ("Float32", "isFinite", FloatWidth::Binary32, FINITE),
        ("Float32", "isInfinite", FloatWidth::Binary32, INFINITE),
        (
            "Float32",
            "isPositiveInfinity",
            FloatWidth::Binary32,
            POSITIVE_INFINITY,
        ),
        (
            "Float32",
            "isNegativeInfinity",
            FloatWidth::Binary32,
            NEGATIVE_INFINITY,
        ),
        (
            "Float32",
            "isPositiveZero",
            FloatWidth::Binary32,
            POSITIVE_ZERO,
        ),
        (
            "Float32",
            "isNegativeZero",
            FloatWidth::Binary32,
            NEGATIVE_ZERO,
        ),
    ];
    for (module, name, expected_width, expected_classes) in rows {
        let (width, classes) = refine_lower::float_classes_of(module, name)
            .unwrap_or_else(|| panic!("{module}.{name} が表に無い"));
        assert_eq!(width, expected_width, "{module}.{name}");
        assert_eq!(classes, expected_classes, "{module}.{name}");
    }
    assert!(refine_lower::float_classes_of("Float", "isUnknown").is_none());
}
// 関門: Scope.pathMatches・Scope.hostMatches のリテラルの pattern が Member へ写り、
// pattern がリテラルでない形は理由付きの誤りになることを守る。
#[test]
fn path_matches_literal_absolute_pattern_maps_to_member() {
    let predicates = [
        "pathMatches(pattern: \"/data/**\", path: p)",
        "pathMatches(pattern: p, path: p)",
        "hostMatches(pattern: \"example.com\", host: h)",
    ];
    let (load, mut out) = resolve(&source_with_predicates(&predicates));
    label_standard(&mut out, "pathMatches", "Benitoite.Scope.pathMatches");
    label_standard(&mut out, "hostMatches", "Benitoite.Scope.hostMatches");
    let parameters = [
        ("x", Sort::Integer),
        ("n", Sort::Integer),
        ("r", Sort::Data),
        ("sh", Sort::Data),
        ("p", Sort::String),
        ("h", Sort::String),
    ];
    let names = names_for(&load, &out, "g0", &parameters);
    let actual = match refine_lower::predicate(
        &ResolvedIndex::new(&out),
        &names,
        predicate_expr(&load, "g0"),
    ) {
        Ok(predicate) => predicate,
        Err(diagnostic) => panic!("{diagnostic:?}"),
    };
    assert_eq!(
        actual,
        Pred::Member {
            kind: Kind::Path,
            value: var(2),
            range: Range::Path(PathPattern::parse("/data/**").unwrap()),
        }
    );
    let names = names_for(&load, &out, "g1", &parameters);
    match refine_lower::predicate(
        &ResolvedIndex::new(&out),
        &names,
        predicate_expr(&load, "g1"),
    ) {
        Ok(predicate) => panic!("{predicate:?}"),
        Err(diagnostic) => {
            assert_eq!(diagnostic.code, Some(C::E0469));
            assert!(
                diagnostic.message.contains("string literal"),
                "{}",
                diagnostic.message
            );
        }
    }
    let names = names_for(&load, &out, "g2", &parameters);
    let actual = match refine_lower::predicate(
        &ResolvedIndex::new(&out),
        &names,
        predicate_expr(&load, "g2"),
    ) {
        Ok(predicate) => predicate,
        Err(diagnostic) => panic!("{diagnostic:?}"),
    };
    assert_eq!(
        actual,
        Pred::Member {
            kind: Kind::Host,
            value: var(1),
            range: Range::Host(HostPattern::parse("example.com").unwrap()),
        }
    );
}
// 関門: 幅・符号・Byte・他の数の暗黙の変換が要る比較を断り、同じ幅の比較を通すことを守る。
type WidthRow<'a> = (&'a str, &'a str, &'a str, &'a [(&'a str, B)], B, Option<C>);
#[test]
fn implicit_width_conversion_is_rejected() {
    let rows: Vec<WidthRow<'_>> = vec![
        (
            "a: Integer8, b: Integer",
            "Integer8",
            "v < b",
            &[("a", B::INTEGER8), ("b", B::INTEGER)],
            B::INTEGER8,
            Some(C::E0401),
        ),
        (
            "a: Integer8, b: Integer8",
            "Integer8",
            "v < b",
            &[("a", B::INTEGER8), ("b", B::INTEGER8)],
            B::INTEGER8,
            None,
        ),
        (
            "a: Integer8",
            "Integer8",
            "v < 200",
            &[("a", B::INTEGER8)],
            B::INTEGER8,
            Some(C::E0401),
        ),
        (
            "a: Integer8",
            "Integer8",
            "v < 100",
            &[("a", B::INTEGER8)],
            B::INTEGER8,
            None,
        ),
        (
            "a: Byte",
            "Byte",
            "v < 255",
            &[("a", B::BYTE)],
            B::BYTE,
            None,
        ),
        (
            "a: Byte",
            "Byte",
            "v = -1",
            &[("a", B::BYTE)],
            B::BYTE,
            Some(C::E0401),
        ),
        (
            "a: Integer",
            "Integer",
            "v < 1.0",
            &[("a", B::INTEGER)],
            B::INTEGER,
            Some(C::E0401),
        ),
        (
            "a: Integer, b: Integer",
            "Integer",
            "v < b",
            &[("a", B::INTEGER), ("b", B::INTEGER)],
            B::INTEGER,
            None,
        ),
        (
            "a: Integer8",
            "Integer8",
            "v + 200 = 0",
            &[("a", B::INTEGER8)],
            B::INTEGER8,
            Some(C::E0401),
        ),
        (
            "a: Integer8",
            "Integer8",
            "v + 1 = 0",
            &[("a", B::INTEGER8)],
            B::INTEGER8,
            None,
        ),
        (
            "a: Integer8",
            "Integer8",
            "v + 1s64 = 0",
            &[("a", B::INTEGER8)],
            B::INTEGER8,
            Some(C::E0401),
        ),
        (
            "a: Integer",
            "Integer",
            "1.5 < 2.5",
            &[("a", B::INTEGER)],
            B::INTEGER,
            None,
        ),
        (
            "a: Integer",
            "Integer",
            "v = 1u8",
            &[("a", B::INTEGER)],
            B::INTEGER,
            Some(C::E0401),
        ),
        (
            "a: Integer",
            "Integer",
            "v = \"x\"",
            &[("a", B::INTEGER)],
            B::INTEGER,
            Some(C::E0401),
        ),
        (
            "a: Integer",
            "Integer",
            "1s64 + 2s64 = 3s64",
            &[("a", B::INTEGER)],
            B::INTEGER,
            None,
        ),
        (
            "a: Integer",
            "Integer",
            "1s64 + 2s64 = 1s8",
            &[("a", B::INTEGER)],
            B::INTEGER,
            Some(C::E0401),
        ),
    ];
    let mut source = String::new();
    for (index, (parameters, base, predicate, _, _, _)) in rows.iter().enumerate() {
        source.push_str(&format!(
            "function w{index}({parameters}, q: refinement(v: {base}) where {predicate}) -> Unit\n  return ()\nend function\n"
        ));
    }
    let (load, out) = resolve(&source);
    for (index, (_, _, _, parameters, base, expected)) in rows.iter().enumerate() {
        let names = width_names_for(&load, &out, &format!("w{index}"), parameters, *base);
        let actual = refine_lower::predicate(
            &ResolvedIndex::new(&out),
            &names,
            predicate_expr(&load, &format!("w{index}")),
        );
        match expected {
            None => assert!(actual.is_ok(), "w{index}: {actual:?}"),
            Some(code) => match actual {
                Ok(predicate) => panic!("w{index}: {predicate:?}"),
                Err(diagnostic) => assert_eq!(diagnostic.code, Some(*code), "w{index}"),
            },
        }
    }

    // Boolean の順序比較は、比較の種類が許されない誤りになる。
    let source =
        "function b0(q: refinement(v: Boolean) where v < true) -> Unit\n  return ()\nend function";
    let (load, out) = resolve(source);
    let refined = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item
                && function.name.text == "b0"
            {
                function.params.iter().find_map(|parameter| {
                    if let Some(TypeExpr::Refined(refined)) = &parameter.ty {
                        Some(refined)
                    } else {
                        None
                    }
                })
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("b0 の篩が無い"));
    let binder = out
        .decls
        .get(refined.id)
        .copied()
        .unwrap_or_else(|| panic!("束縛名の束縛が無い"));
    let names = TestNames {
        variables: vec![(binder, TermVar::Bound(0), Sort::Boolean, None)],
        fields: Vec::new(),
        nominal: None,
    };
    let actual = refine_lower::predicate(
        &ResolvedIndex::new(&out),
        &names,
        predicate_expr(&load, "b0"),
    );
    match actual {
        Ok(predicate) => panic!("{predicate:?}"),
        Err(diagnostic) => assert_eq!(diagnostic.code, Some(C::E0406)),
    }
}
// 関門: 相対形の path の pattern を専用の理由で断り、絶対形を通すことを守る。
#[test]
fn relative_path_pattern_in_refinement_is_rejected() {
    let predicates = [
        "pathMatches(pattern: \"data/**\", path: p)",
        "pathMatches(pattern: \"./data/**\", path: p)",
        "pathMatches(pattern: \"/data/**\", path: p)",
    ];
    let (load, mut out) = resolve(&source_with_predicates(&predicates));
    label_standard(&mut out, "pathMatches", "Benitoite.Scope.pathMatches");
    let parameters = [
        ("x", Sort::Integer),
        ("n", Sort::Integer),
        ("r", Sort::Data),
        ("sh", Sort::Data),
        ("p", Sort::String),
        ("h", Sort::String),
    ];
    for index in [0, 1] {
        let names = names_for(&load, &out, &format!("g{index}"), &parameters);
        match refine_lower::predicate(
            &ResolvedIndex::new(&out),
            &names,
            predicate_expr(&load, &format!("g{index}")),
        ) {
            Ok(predicate) => panic!("{predicate:?}"),
            Err(diagnostic) => {
                assert_eq!(diagnostic.code, Some(C::E0469), "g{index}");
                assert!(
                    diagnostic.message.contains("relative"),
                    "{}",
                    diagnostic.message
                );
                // 相対形は実行時に起点の表と照らす At の入口へ案内する（03-06「Scope」）。
                assert!(
                    diagnostic
                        .helps
                        .iter()
                        .any(|help| help.message.contains("Scope.checkPathInAt")),
                    "{:?}",
                    diagnostic.helps
                );
            }
        }
    }
    let names = names_for(&load, &out, "g2", &parameters);
    let actual = match refine_lower::predicate(
        &ResolvedIndex::new(&out),
        &names,
        predicate_expr(&load, "g2"),
    ) {
        Ok(predicate) => predicate,
        Err(diagnostic) => panic!("{diagnostic:?}"),
    };
    assert_eq!(
        actual,
        Pred::Member {
            kind: Kind::Path,
            value: var(2),
            range: Range::Path(PathPattern::parse("/data/**").unwrap()),
        }
    );
}
// 関門: 関数の引数の型の中の値の番号を、前の引数だけを数えて付けることを守る。
// 別名 `Bounded(n)` の展開と、後続するリストの要素型にも同じ番号付けを求める。
#[test]
fn dependent_parameter_index_inside_nested_refinement() {
    let source = "type Bounded(n: Integer) = refinement(i: Integer) where 0 <= i and i < n\nfunction f(xs: List[Integer], n: refinement(k: Integer) where k <= List.length(xs), p: Bounded(n), q: List[refinement(y: Integer) where y <= n]) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    let n = scheme
        .params
        .get(1)
        .unwrap_or_else(|| panic!("引数 n が無い"));
    assert_eq!(
        n,
        &refined_ty(
            integer_ty(),
            "k",
            Pred::Le(var(0), Term::Measure(Measure::ListLength, Box::new(var(1))),),
        )
    );
    let p = scheme
        .params
        .get(2)
        .unwrap_or_else(|| panic!("引数 p が無い"));
    assert_eq!(
        p,
        &refined_ty(
            integer_ty(),
            "i",
            Pred::And(
                Box::new(Pred::Le(Term::Integer(0), var(0))),
                Box::new(Pred::Lt(var(0), var(1))),
            ),
        )
    );
    let q = scheme
        .params
        .get(3)
        .unwrap_or_else(|| panic!("引数 q が無い"));
    assert_eq!(
        q,
        &list_ty(refined_ty(integer_ty(), "y", Pred::Le(var(0), var(2)),))
    );
    match scheme.fn_ty() {
        Ty::Fn(function) => assert!(function.is_dependent()),
        Ty::Con(..) | Ty::Refined(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
            panic!("関数型でない")
        }
    }
}
// 関門: 外側の篩の束縛が、基の型の内側の篩の番号に入らないことを守る。
#[test]
fn dependent_parameter_index_outside_refinement() {
    let source = "function f(xs: List[Integer], n: Integer, q: refinement(ys: List[refinement(y: Integer) where y <= n]) where List.length(ys) = n) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    let q = scheme
        .params
        .get(2)
        .unwrap_or_else(|| panic!("引数 q が無い"));
    let Ty::Refined(outer) = q else {
        panic!("引数 q が篩型でない");
    };
    assert_eq!(
        outer.pred(),
        &Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(1),)
    );
    let Ty::Con(TyCon::Builtin(B::LIST), elements, _) = outer.base() else {
        panic!("基が List でない");
    };
    let Some(inner) = elements.first() else {
        panic!("List の要素が無い");
    };
    let Ty::Refined(inner) = inner else {
        panic!("要素が篩型でない");
    };
    // 0 は内側の束縛 y、1 は n。外側の束縛 ys は基の型の外なので数えない。
    assert_eq!(inner.pred(), &Pred::Le(var(0), var(1)));
}
// 関門: 結果型の篩では全ての引数を数え、最後の引数が番号 0 になることを守る。
#[test]
fn result_type_index_counts_all_parameters() {
    let source = "trait C[T]\n  function f(xs: List[Integer], n: Integer, q: List[Integer], v: T) -> refinement(ys: List[Integer]) where List.length(ys) = n\nend trait\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let method = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Trait(trait_decl) = &declaration.item {
                trait_decl
                    .methods
                    .iter()
                    .find(|method| method.name.text == "f")
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("メソッド f が無い"));
    let binding = resolved
        .decls
        .get(method.id)
        .copied()
        .unwrap_or_else(|| panic!("メソッド f の束縛が無い"));
    let scheme = out
        .decl_types
        .get(binding)
        .unwrap_or_else(|| panic!("メソッド f の署名が無い"));
    assert_eq!(
        scheme.ret,
        refined_ty(
            list_ty(integer_ty()),
            "ys",
            Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(3),),
        )
    );
    match scheme.fn_ty() {
        Ty::Fn(function) => assert!(function.is_dependent()),
        Ty::Con(..) | Ty::Refined(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
            panic!("関数型でない")
        }
    }
}
// 関門: 範囲パラメータを宣言の順の番号と種類で範囲の表に載せ、範囲付きの値の型と
// 効果の位置に範囲変数を置くことを守る。混在の効果も閉じた原子を落とさない。
#[test]
fn range_parameters_are_numbered_in_order() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\nfunction f[range R: path, range E: endpoint](path: Scope.PathIn[R], request: Http.RequestIn[E]) -> Unit uses File.Read[R, \"/tmp/**\"], Http.Connect[E]\n  ()\nend function\nfunction plain() -> Unit\n  ()\nend function\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let binding = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item
                && function.name.text == "f"
            {
                resolved.decls.get(function.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 f が無い"));
    let signature = out
        .range_signatures
        .get(binding)
        .unwrap_or_else(|| panic!("関数 f の範囲の表が無い"));
    assert_eq!(signature.kinds, vec![Kind::Path, Kind::Endpoint]);
    let scheme = out
        .decl_types
        .get(binding)
        .unwrap_or_else(|| panic!("関数 f の署名が無い"));
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), path_args, path_index)) = scheme.params.first()
    else {
        panic!("引数 path の型が Scope.PathIn でない");
    };
    assert!(path_args.is_empty());
    assert_eq!(path_index, &RangeIndex::var(0));
    let Some(Ty::Con(TyCon::Builtin(B::REQUEST_IN), request_args, request_index)) =
        scheme.params.get(1)
    else {
        panic!("引数 request の型が Http.RequestIn でない");
    };
    assert!(request_args.is_empty());
    assert_eq!(request_index, &RangeIndex::var(1));
    assert!(scheme.effects.names.iter().any(|effect| {
        effect == &EffectName::Builtin(BuiltinEffectId::FILE_READ, RangeIndex::var(0))
    }));
    assert!(scheme.effects.names.iter().any(|effect| {
        effect
            == &EffectName::Builtin(
                BuiltinEffectId::FILE_READ,
                RangeIndex::fixed(Range::Path(PathPattern::parse("/tmp/**").unwrap())),
            )
    }));
    assert!(scheme.effects.names.iter().any(|effect| {
        effect == &EffectName::Builtin(BuiltinEffectId::HTTP_CONNECT, RangeIndex::var(1))
    }));
}
// 関門: `@proofSteps(n)` がトップレベルの関数の宣言の束縛を鍵にして表に載り、
// 付けない関数は載らないことを守る。
#[test]
fn proof_steps_only_on_top_level_functions() {
    let source = "@proofSteps(10)\nfunction f(x: Integer) -> Unit\n  ()\nend function\nfunction plain() -> Unit\n  ()\nend function\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let binding = |name: &str| {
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
    };
    let f = out
        .proof_steps
        .get(binding("f"))
        .unwrap_or_else(|| panic!("関数 f の手数が無い"));
    assert_eq!(f.value, 10);
    assert!(out.proof_steps.get(binding("plain")).is_none());

    // トップレベルでない関数を含む宣言への指定は、構文の位置の誤りになる。
    let misplaced = "@proofSteps(10)\nimplement Show[Integer]\n  function show(x: Integer) -> String\n    return Integer.toString(x)\n  end function\nend implement\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", misplaced)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0802)),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲パラメータを持つ利用者の関数を値として使う位置で、期待型が範囲を
// 一つに決めるときだけ、その範囲で具体化して受理することを守る（Lean の `E_Fun`、
// 設計書 01-06「Scoped opaque standard types」）。
#[test]
fn range_function_value_is_instantiated_at_use() {
    let base = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](path: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction consume(callback: function(path: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n  ()\nend function\n";
    let fixed = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/data/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let forms = [
        ("named argument", "consume(callback: read)"),
        ("positional argument", "consume(read)"),
    ];
    for (what, call) in forms {
        let source = format!(
            "{base}function sample() -> Unit uses File.Read[\"/data/**\"]\n  {call}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{what}: {diagnostics:#?}"
        );
        // 名前の式の型に、宣言の範囲変数（`RangeIndex::var`）を残さない。
        let name = name_node_in(&load, "sample", "read");
        let ty = out
            .expr_types
            .get(name)
            .unwrap_or_else(|| panic!("{what}: read の型が記録されていない"));
        let Ty::Fn(function) = ty else {
            panic!("{what}: read の型が関数型でない: {ty:#?}");
        };
        let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, index)) = function.params.first() else {
            panic!("{what}: path の型が Scope.PathIn でない");
        };
        assert_eq!(index, &fixed, "{what}");
        assert!(
            function
                .effects
                .names
                .iter()
                .all(|name| name.index().variable().is_none()),
            "{what}: {function:#?}"
        );
        assert!(
            function
                .effects
                .names
                .iter()
                .any(|name| name == &EffectName::Builtin(BuiltinEffectId::FILE_READ, fixed.clone())),
            "{what}: {function:#?}"
        );
        // 参照の位置で決めた一つの範囲の列を、名前の式を鍵にして残す。
        assert_eq!(
            out.call_ranges.get(name),
            Some(&vec![fixed.clone()]),
            "{what}"
        );
    }
    // 範囲パラメータを持つ関数の本体では、呼出し元が宣言した範囲の変数も
    // 値の範囲として使える（Lean の `E_Fun` の開いた列。設計書 01-06「Scoped opaque standard types」）。
    let caller_range = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](path: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction outer[range S: path](p: Scope.PathIn[S]) -> Unit uses File.Read[S]\n  bind apply <- lambda(f: function(path: Scope.PathIn[S]) -> Unit uses File.Read[S]) -> Unit\n    ()\n  end lambda\n  apply(f: read)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", caller_range)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let name = name_node_in(&load, "outer", "read");
    let ty = out
        .expr_types
        .get(name)
        .unwrap_or_else(|| panic!("read の型が記録されていない"));
    let Ty::Fn(function) = ty else {
        panic!("read の型が関数型でない: {ty:#?}");
    };
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, index)) = function.params.first() else {
        panic!("path の型が Scope.PathIn でない");
    };
    assert_eq!(
        index,
        &RangeIndex::var(0),
        "the value keeps the caller's one range variable"
    );
    assert_eq!(out.call_ranges.get(name), Some(&vec![RangeIndex::var(0)]));
}
// 関門: 範囲パラメータを持つ利用者の関数を、範囲を一つに決められない位置で
// 値として使う形を、Top に広げず、処理系の不具合でもなく既存の範囲の誤りで
// 断ることを守る（Lean の `E_Fun`。設計書 01-06「Scoped opaque standard types」、
// 02-10「Internal representation of diagnostics」の `undeterminedRange`）。
#[test]
fn range_function_value_without_range_is_rejected() {
    let base = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](path: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\n";
    let forms = [
        (
            "local binding",
            "function sample(path: Scope.PathIn) -> Unit uses File.Read\n  bind g <- read\n  g(path: path)\nend function",
        ),
        (
            "function argument",
            "function consume(callback: function(path: Scope.PathIn) -> Unit uses File.Read) -> Unit\n  ()\nend function\nfunction sample(path: Scope.PathIn) -> Unit\n  consume(callback: read)\nend function",
        ),
        (
            "record field",
            "record Holder\n  callback: function(path: Scope.PathIn) -> Unit uses File.Read\nend record\nfunction sample(path: Scope.PathIn) -> Unit uses File.Read\n  bind holder <- Holder(callback: read)\n  bind callback <- Holder.callback(holder)\n  callback(path: path)\nend function",
        ),
        (
            "name-only pipe",
            "function sample(path: Scope.PathIn) -> Unit uses File.Read\n  path |> read\nend function",
        ),
        (
            // 外側の期待型（ここでは consume の引数の関数型）を、入れ子の式の
            // 値の位置の範囲の決定に漏らさない。
            "lambda body",
            "function consume(callback: function(path: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n  ()\nend function\nfunction sample() -> Unit uses File.Read[\"/data/**\"]\n  consume(callback: lambda(path)\n    bind _ <- read\n    ()\n  end lambda)\nend function",
        ),
    ];
    for (what, form) in forms {
        let source = format!("{base}{form}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
    }
}
// 関門: 範囲が効果だけに現れる関数の呼び出しを、結果や許容効果から範囲を逆算せず、
// 処理系の不具合でなく既存の範囲の誤りで断ることを守る（設計書 02-05「Inputs for mandatory Scope checking」）。
#[test]
fn effect_only_range_call_is_rejected_without_internal_error() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction tick[range R: path]() -> Unit uses File.Read[R]\n  ()\nend function\nfunction main() -> Unit\n  bind _ <- tick()\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}
// 関門: 節の剛な範囲の変数が、範囲パラメータを持つ関数の値を通って節の外へ
// 漏れないことを守る。期待型が範囲を一つに決める値は節の中でも受理し、その型に
// 節の範囲の変数を残さない。決められない値は節の中でも断る（設計書 02-05「Inputs for mandatory Scope checking」）。
#[test]
fn clause_range_does_not_escape_through_function_value() {
    let base = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction read[range R: path](path: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction consume(callback: function(path: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n  ()\nend function\n";
    // 期待型が固定の範囲を決める値は、節の中でも受理する。値の型に節の範囲の
    // 変数（`RangeIndex::clause_var`）は残らない。
    let accepted = format!(
        "{base}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      consume(callback: read)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let name = name_node_in(&load, "handled", "read");
    let ty = out
        .expr_types
        .get(name)
        .unwrap_or_else(|| panic!("read の型が記録されていない"));
    assert!(
        !ty_contains_clause_range(ty),
        "the function value must not keep the clause range: {ty:#?}"
    );
    // 範囲を決められない値は、節の剛な範囲の変数を値の型に写さずに断る。
    let rejected = [
        (
            "local binding",
            "      bind f <- read\n      f(path: path)\n",
        ),
        ("name-only pipe", "      path |> read\n"),
    ];
    for (what, body) in rejected {
        let source = format!(
            "{base}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n{body}      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
        // 値の名前の式に、節の範囲の変数を持つ型を記録しない。
        let name = name_node_in(&load, "handled", "read");
        if let Some(ty) = out.expr_types.get(name) {
            assert!(
                !ty_contains_clause_range(ty),
                "{what}: the rejected value must not keep the clause range: {ty:#?}"
            );
        }
    }
}
/// 型に節の剛な範囲の変数を含むか。節の外へ値が漏れる形の判定に使う。
fn ty_contains_clause_range(ty: &Ty) -> bool {
    match ty {
        Ty::Con(_, args, index) => {
            index.clause_variable().is_some() || args.iter().any(ty_contains_clause_range)
        }
        Ty::Refined(refined) => ty_contains_clause_range(refined.base()),
        Ty::Fn(function) => {
            function.params.iter().any(ty_contains_clause_range)
                || ty_contains_clause_range(&function.ret)
                || function
                    .effects
                    .names
                    .iter()
                    .any(|name| name.index().clause_variable().is_some())
                || function
                    .effects
                    .failures
                    .iter()
                    .any(ty_contains_clause_range)
        }
        Ty::App(_, args) => args.iter().any(ty_contains_clause_range),
        Ty::Param(_) | Ty::Rigid { .. } => false,
    }
}
// 関門: 別名の値引数を、宣言の順と名前の対応に従って本体の篩へ置換することを守る。
#[test]
fn alias_value_argument_is_substituted() {
    let source = "type Window[T](n: Integer) = refinement(xs: List[T]) where List.length(xs) = n\nfunction f(n: Integer, w: Window[Integer](n)) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    assert_eq!(
        scheme.params.get(1),
        Some(&refined_ty(
            list_ty(integer_ty()),
            "xs",
            Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(1),),
        ))
    );

    let source = "type Range2(lo: Integer, hi: Integer) = refinement(x: Integer) where lo <= x and x < hi\nfunction f(lo: Integer, hi: Integer, r: Range2(hi: hi, lo: lo)) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    assert_eq!(
        scheme.params.get(2),
        Some(&refined_ty(
            integer_ty(),
            "x",
            Pred::And(
                Box::new(Pred::Le(var(2), var(0))),
                Box::new(Pred::Lt(var(0), var(1))),
            ),
        ))
    );
}
// 関門: Lean の windowAlias の例を、値引数の置換の後の篩の型として作ることを守る。
#[test]
fn refined_alias_expands_like_lean_window_example() {
    let source = "type Window(n: Integer) = refinement(x: Integer) where 0 <= x and x < n\nfunction f(w: Window(10)) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    assert_eq!(
        scheme.params.first(),
        Some(&refined_ty(
            integer_ty(),
            "x",
            Pred::And(
                Box::new(Pred::Le(Term::Integer(0), var(0))),
                Box::new(Pred::Lt(var(0), Term::Integer(10))),
            ),
        ))
    );
}
// 関門: Lean の pathAlias の例を、範囲の変数と閉じた範囲の両方で
// Scope.PathIn の添字へ写すことを守る。
#[test]
fn range_parameter_alias_expands_like_lean_path_alias() {
    let source = "import Benitoite.Unofficial.Scope\ntype MyPath[range R: path] = Scope.PathIn[R]\nfunction f[range S: path](p: MyPath[S]) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    assert_eq!(
        scheme.params.first(),
        Some(&Ty::Con(
            TyCon::Builtin(B::PATH_IN),
            Vec::new(),
            RangeIndex::var(0),
        ))
    );

    let source = "import Benitoite.Unofficial.Scope\ntype MyPath[range R: path] = Scope.PathIn[R]\nfunction f(p: MyPath[\"/data/**\"]) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    assert_eq!(
        scheme.params.first(),
        Some(&Ty::Con(
            TyCon::Builtin(B::PATH_IN),
            Vec::new(),
            RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap())),
        ))
    );
}
// 関門: 範囲の実引数の種類が別名の範囲パラメータと合わない形を断ることを守る。
#[test]
fn alias_range_argument_kind_mismatch_is_rejected() {
    let source = "import Benitoite.Unofficial.Scope\ntype MyPath[range R: path] = Scope.PathIn[R]\nfunction f[range E: endpoint](p: MyPath[E]) -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0520)),
        "{diagnostics:#?}"
    );
}
// 関門: 入れ子の関数型の引数を、その関数型の前の引数・結果型の篩の番号へ
// 付け、依存する関数型として確定することを守る。
#[test]
fn nested_function_type_index_counts_its_own_parameters() {
    let source = "function f(n: Integer, g: function(x: Integer, y: refinement(r: Integer) where x < r) -> refinement(r: Integer) where r <= y and r <= n) -> Unit\n  ()\nend function";
    let (_, _, _, scheme) = checked_scheme(source, "f");
    let Some(Ty::Fn(function)) = scheme.params.get(1) else {
        panic!("引数 g の型が関数型でない");
    };
    assert_eq!(function.params.first(), Some(&integer_ty()));
    assert_eq!(
        function.params.get(1),
        Some(&refined_ty(integer_ty(), "r", Pred::Lt(var(1), var(0)),))
    );
    assert_eq!(
        function.ret,
        refined_ty(
            integer_ty(),
            "r",
            Pred::And(
                Box::new(Pred::Le(var(0), var(1))),
                Box::new(Pred::Le(var(0), var(3))),
            ),
        )
    );
    assert!(function.is_dependent());
}
// 関門: 値引数を持つ別名の型引数が、使う位置の局所の値を参照する形だけを断り、
// 自己完結した篩型と、値引数を持たない別名の型引数は受けることを守る。
#[test]
fn alias_type_argument_capturing_a_local_value_is_rejected() {
    let alias = "type Window[T](n: Integer) = refinement(xs: List[T]) where List.length(xs) = n\n";
    let capturing = format!(
        "{alias}function f(limit: Integer, xs: Window[refinement(x: Integer) where x <= limit](3)) -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", capturing.as_str())], false);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0471))
        .unwrap_or_else(|| panic!("capture is not rejected: {diagnostics:#?}"));
    assert!(
        diagnostic
            .primary
            .as_ref()
            .is_some_and(|label| label.text.contains("local value")),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostic
            .secondary
            .iter()
            .any(|label| label.text.contains("alias value parameter")),
        "{diagnostics:#?}"
    );

    let no_value = "type F[T] = function(y: Integer) -> T\nfunction g(n: Integer, h: F[refinement(v: Integer) where v < n]) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", no_value)], false);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0471))
        .unwrap_or_else(|| panic!("no-value alias capture is not rejected: {diagnostics:#?}"));
    assert!(
        diagnostic
            .helps
            .iter()
            .any(|help| help.message.contains("do not refer")),
        "{diagnostics:#?}"
    );
    assert!(diagnostic.secondary.is_empty(), "{diagnostics:#?}");

    for source in [
        format!(
            "{alias}function g(xs: Window[refinement(x: Integer) where 0 <= x](3)) -> Unit\n  ()\nend function"
        ),
        "type Plain[T] = List[T]\nfunction h(limit: Integer, xs: Plain[refinement(x: Integer) where 0 <= x]) -> Unit\n  ()\nend function".to_string(),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
}
// 関門: 値引数の型が型パラメータのときは、篩の sort を持たないので宣言で断る。
#[test]
fn alias_value_parameter_type_without_sort_is_rejected() {
    let source = "type W[T](x: T) = refinement(i: Integer) where 0 <= i\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0472)),
        "{diagnostics:#?}"
    );
}
// 関門: record の欄の篩を、全体の値の欄の観測へ移した述語にすることを守る。
#[test]
fn record_refinement_matches_lean_field_env() {
    let source = "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Record(record) = &declaration.item
                && record.name.text == "Span"
            {
                resolved.decls.get(record.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("record Span が無い"));
    let expected = Pred::Le(
        Term::Field(
            FieldRef {
                owner: record,
                constructor: record,
                position: 0,
                result: Sort::Integer,
            },
            Box::new(var(0)),
        ),
        Term::Field(
            FieldRef {
                owner: record,
                constructor: record,
                position: 1,
                result: Sort::Integer,
            },
            Box::new(var(0)),
        ),
    );
    assert_eq!(out.record_refinements.get(record), Some(&expected));
}
// 関門: Checked* の宣言案が Lean の契約と構造で一致し、不正な構築を断ることを守る。
#[test]
fn range_checked_records_match_lean_predicates() {
    let declarations = r#"
import Benitoite.Unofficial.Range
@opaque
public record CheckedInteger
  minimum: Integer
  maximum: Integer
  value: refinement(v: Integer) where minimum <= v and v <= maximum
end record

@opaque
public record CheckedLength[T]
  minimum: Integer
  maximum: Integer
  length: Integer
  values: refinement(xs: List[T]) where length = List.length(xs) and minimum <= length and length <= maximum
end record

@opaque
public record CheckedIndex[T]
  values: List[T]
  index: refinement(i: Integer) where 0 <= i and i < List.length(values)
  element: T
end record
"#;
    fn field(record: BindingId, position: u32, result: Sort) -> Term {
        Term::Field(
            FieldRef {
                owner: record,
                constructor: record,
                position,
                result,
            },
            Box::new(var(0)),
        )
    }
    enum Expected {
        Predicate(fn(BindingId) -> Pred),
        Reject(C),
    }
    let cases = [
        // InternalContracts.checkedIntegerType（StandardSafeContracts.lean）。
        (
            "CheckedInteger",
            "()",
            Expected::Predicate(|record| {
                Pred::And(
                    Box::new(Pred::Le(
                        field(record, 0, Sort::Integer),
                        field(record, 2, Sort::Integer),
                    )),
                    Box::new(Pred::Le(
                        field(record, 2, Sort::Integer),
                        field(record, 1, Sort::Integer),
                    )),
                )
            }),
        ),
        // InternalContracts.checkedLengthType。等号の向きと右入れ子も契約に含む。
        (
            "CheckedLength",
            "()",
            Expected::Predicate(|record| {
                Pred::And(
                    Box::new(Pred::Eq(
                        field(record, 2, Sort::Integer),
                        Term::Measure(Measure::ListLength, Box::new(field(record, 3, Sort::List))),
                    )),
                    Box::new(Pred::And(
                        Box::new(Pred::Le(
                            field(record, 0, Sort::Integer),
                            field(record, 2, Sort::Integer),
                        )),
                        Box::new(Pred::Le(
                            field(record, 2, Sort::Integer),
                            field(record, 1, Sort::Integer),
                        )),
                    )),
                )
            }),
        ),
        // InternalContracts.checkedIndexType。element と values の関係は含めない。
        (
            "CheckedIndex",
            "()",
            Expected::Predicate(|record| {
                Pred::And(
                    Box::new(Pred::Le(Term::Integer(0), field(record, 1, Sort::Integer))),
                    Box::new(Pred::Lt(
                        field(record, 1, Sort::Integer),
                        Term::Measure(Measure::ListLength, Box::new(field(record, 0, Sort::List))),
                    )),
                )
            }),
        ),
        // InternalContracts.checkedIntegerType の 1 <= 0 は満たせない。
        (
            "CheckedInteger",
            "bind _ <- CheckedInteger(minimum: 1, maximum: 0, value: 0)\n  ()",
            Expected::Reject(C::E0474),
        ),
    ];
    for (name, body, expected) in cases {
        let source = format!("{declarations}\nfunction main() -> Unit\n  {body}\nend function\n");
        let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        match expected {
            Expected::Predicate(predicate) => {
                assert!(diagnostics.is_empty(), "{name}: {diagnostics:#?}");
                let record = load
                    .asts
                    .iter()
                    .flat_map(|module| &module.decls)
                    .find_map(|declaration| {
                        if let Item::Record(record) = &declaration.item
                            && record.name.text == name
                        {
                            resolved.decls.get(record.id).copied()
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| panic!("record {name} が無い"));
                assert_eq!(
                    out.record_refinements.get(record),
                    Some(&predicate(record)),
                    "{name}"
                );
                // 実際の標準の宣言にも、同じ Lean の述語が付くことを照合する。
                let standard = resolved.stdlib(&format!("Benitoite.Range.{name}")).unwrap();
                assert_eq!(
                    out.record_refinements.get(standard),
                    Some(&predicate(standard))
                );
                // accessorRet の欄の観測も実際の標準の表で照合する。
                let (position, sort) = match name {
                    "CheckedInteger" => (2, Sort::Integer),
                    "CheckedLength" => (3, Sort::List),
                    "CheckedIndex" => (1, Sort::Integer),
                    _ => panic!("表に無い record: {name}"),
                };
                let accessor = resolved
                    .bindings
                    .iter()
                    .find_map(|(id, binding)| {
                        matches!(binding.kind, BindingKind::Field { record, index }
                            if record == standard && index == position)
                        .then_some(id)
                    })
                    .unwrap();
                let observed = Term::Field(
                    FieldRef {
                        owner: standard,
                        constructor: standard,
                        position,
                        result: sort.clone(),
                    },
                    Box::new(var(1)),
                );
                let relation = if sort == Sort::List {
                    Pred::And(
                        Box::new(Pred::Eq(
                            Term::Measure(Measure::ListLength, Box::new(var(0))),
                            Term::Measure(Measure::ListLength, Box::new(observed.clone())),
                        )),
                        Box::new(Pred::ObsEq(Sort::List, var(0), observed)),
                    )
                } else {
                    Pred::Eq(var(0), observed)
                };
                assert_eq!(out.record_refinements.get(accessor), Some(&relation));
            }
            Expected::Reject(code) => {
                // 欄と全体の篩の義務は別々に診断し得るため、件数は契約に含めない。
                assert!(!diagnostics.is_empty(), "{name}: {body}");
                for diagnostic in &diagnostics {
                    assert_eq!(diagnostic.code, Some(code), "{diagnostics:#?}");
                }
            }
        }
    }
}
// 関門: 構成子の欄の型が篩を除いた基の型だけを持つことを守る。
#[test]
fn ctor_fields_keep_only_base_types() {
    let source = "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Record(record) = &declaration.item
                && record.name.text == "Span"
            {
                resolved.decls.get(record.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("record Span が無い"));
    let adt = out
        .adts
        .get(record)
        .unwrap_or_else(|| panic!("record Span の ADT が無い"));
    let ctor = adt
        .ctors
        .first()
        .unwrap_or_else(|| panic!("record Span の構成子が無い"));
    assert_eq!(ctor.fields, vec![integer_ty(), integer_ty()]);
    assert_eq!(
        out.decl_types
            .get(record)
            .map(|scheme| scheme.params.clone()),
        Some(vec![integer_ty(), integer_ty()])
    );
}
// 関門: 判定の関数の結果型が Lean の testerPred と同じ番号を持つことを守る。
#[test]
fn tester_scheme_has_lean_tester_pred() {
    let source = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let data = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Data(data) = &declaration.item
                && data.name.text == "Shape"
            {
                resolved.decls.get(data.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("data Shape が無い"));
    let circle = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Data(data) = &declaration.item
                && data.name.text == "Shape"
            {
                data.variants
                    .iter()
                    .find(|variant| variant.name.text == "Circle")
                    .and_then(|variant| resolved.decls.get(variant.id).copied())
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("構成子 Circle が無い"));
    let tester = resolved
        .bindings
        .iter()
        .find_map(|(id, binding)| {
            matches!(binding.kind, BindingKind::Tester { constructor } if constructor == circle)
                .then_some(id)
        })
        .unwrap_or_else(|| panic!("Shape.isCircle の束縛が無い"));
    assert_eq!(
        out.testers.get(tester),
        Some(&crate::typeck::TesterInfo {
            data,
            constructor: circle,
        })
    );
    let scheme = out
        .decl_types
        .get(tester)
        .unwrap_or_else(|| panic!("Shape.isCircle の型が無い"));
    let is_true = Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: var(0),
        right: Term::Boolean(true),
    };
    let is_circle = Pred::ConstructorIs {
        value: var(1),
        constructor: ConName::declared(circle),
    };
    assert_eq!(
        scheme.ret,
        refined_ty(
            boolean_ty(),
            "r",
            Pred::Or(
                Box::new(Pred::And(
                    Box::new(is_true.clone()),
                    Box::new(is_circle.clone()),
                )),
                Box::new(Pred::And(
                    Box::new(Pred::Not(Box::new(is_true))),
                    Box::new(Pred::Not(Box::new(is_circle))),
                )),
            ),
        )
    );
    assert_eq!(scheme.param_names, vec!["value".to_string()]);
    assert_eq!(
        scheme.params.first(),
        Some(&Ty::Con(TyCon::Adt(data), Vec::new(), RangeIndex::TOP,))
    );
}
// 関門: record を関数より後に宣言しても、関数の署名の述語で欄を読めることを守る。
#[test]
fn record_declared_after_function_is_visible_in_signature() {
    let source = "function f(s: Span, x: refinement(v: Integer) where v <= Span.high(s)) -> Unit\n  ()\nend function\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Record(record) = &declaration.item
                && record.name.text == "Span"
            {
                resolved.decls.get(record.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("record Span が無い"));
    let f = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item
                && function.name.text == "f"
            {
                resolved.decls.get(function.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 f が無い"));
    let scheme = out
        .decl_types
        .get(f)
        .unwrap_or_else(|| panic!("関数 f の署名が無い"));
    assert_eq!(
        scheme.params.get(1),
        Some(&refined_ty(
            integer_ty(),
            "v",
            Pred::Le(
                var(0),
                Term::Field(
                    FieldRef {
                        owner: record,
                        constructor: record,
                        position: 1,
                        result: Sort::Integer,
                    },
                    Box::new(var(1)),
                ),
            ),
        ))
    );
}
// 関門: 全体の篩を持つ record の構築・更新・構成子の値は、処理系の不具合ではなく
// 全体の篩の義務で判定する（Lean の `E_RecordRefined`・`E_RecordUpdateRefined`）。
// 構築は欄の値のスロットを欄の項にした篩を判定し、満たせば受理、満たさなければ
// E0474 にする。更新は書き換えない欄を元の値の欄の観測で束縛し、全体の篩を
// 確かめ直す。元の値の全体の篩は事実にしない。
#[test]
fn record_with_refinement_construction_is_decided_by_obligations() {
    let setup =
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n";
    // Lean の `E_RecordRefined` の `Entails` は、欄の値のスロットを欄の項にした
    // 全体の篩を、欄の値の関係から判定する。
    let accepted = format!(
        "{setup}function f() -> Unit\n  bind _ <- Span(low: 3, high: 5)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 欄の値が全体の篩を満たさない構築（3 <= 5 は満たすが 5 <= 3 は満たさない）と、
    // 書き換えない欄を元の値から観測する更新は、全体の篩を証明できず E0474 になる。
    // 元の値の全体の篩（`s: refinement(x: Span) where ...`）を事実にすると、2 行目が誤って受理される。
    for source in [
        format!(
            "{setup}function f() -> Unit\n  bind _ <- Span(low: 5, high: 3)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
        format!(
            "{setup}function f(s: Span) -> Unit\n  bind _ <- Span(..s, high: 3)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
        format!(
            "{setup}function f(s: refinement(x: Span) where Span.low(x) <= Span.high(x)) -> Unit\n  bind _ <- Span(..s, high: 3)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
    }

    // record の構成子を値として使う形は、依存する結果の関数型として型付ける
    // （設計書 02-05「Position checks」）。構築を書かずに束縛するだけなら受理する。
    for source in [
        format!(
            "{setup}function f() -> Unit\n  bind ctor <- Span\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
        "record Plain\n  low: Integer\n  high: Integer\nend record\nfunction f() -> Unit\n  bind _ <- Plain(low: 5, high: 3)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function".to_string(),
        format!(
            "{setup}function f(s: Span) -> Integer\n  return Span.high(s)\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
}
// 関門: 依存する篩の呼び出しと関数値の流れを、値の変数が指す先まで含めて判定する。
// 依存する篩の値の事実が揃わない呼び出しは E0474 で断り、同じ関数型の流れは受理する。
#[test]
fn dependent_refinement_equality_keeps_value_binding_identity() {
    // 実引数の x は `v < n` を持つが、呼び出しの n=0 の値の項はまだ引数の文脈の
    // 事実になっていない。`v < 0` を導けないので
    // E0474 であり、値の変数が指す先を取り違えればこの行が受理に変わる。
    let call = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  f(n: 0, x: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let result = "function f(n: Integer, value: refinement(r: Integer) where r < n) -> refinement(r: Integer) where r < n\n  return value\nend function\nfunction g(n: Integer, value: refinement(r: Integer) where r < n) -> refinement(r: Integer) where r < n\n  return f(n: n, value: value)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", call)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    // .16b: 名前付きの引数の呼び出しの結果を期待型の位置へ流す形は、呼び出しの
    // 解決の後に、閉じる前の結果型（`r < ArgSlot(value)`）を全引数の文脈の下で
    // 期待型（`r < n`）へ比べる（Lean の `S/CheckInfer.lean` の `.call` の腕の
    // `exprAs`）。引数 `value` の型 `refinement(r: Integer) where r < n` から `r < n` を導けるので
    // 受理する。
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", result)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    // 閉じた結果から導けない行き先は、義務を落とさず E0474 で断る。
    let wrong = "function f(n: Integer, value: refinement(r: Integer) where r < n) -> refinement(r: Integer) where r < n\n  return value\nend function\nfunction g(n: Integer, value: refinement(r: Integer) where r < n) -> refinement(r: Integer) where 0 < r\n  return f(n: n, value: value)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", wrong)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 依存する篩を持つ関数型の流れは、同じ関数型なら値の番号も同じなので受理する。
    let function_value = "function g(f: function(n: Integer) -> refinement(r: Integer) where r < n) -> Unit\n  ()\nend function\nfunction h(f: function(n: Integer) -> refinement(r: Integer) where r < n) -> Unit\n  g(f: f)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", function_value)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let source = "function f(x: Integer) -> Unit\n  ()\nend function\nfunction g(x: Integer) -> Unit\n  f(x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: uses の範囲の群に範囲パラメータと閉じた原子が混ざる形を、TOP に広げて
// 受理しないことを守る。閉じた原子と範囲パラメータはそれぞれの範囲になる。
#[test]
fn mixed_range_group_in_uses_is_not_widened() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction f[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[\"/tmp/**\", R]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let binding = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(function) = &declaration.item
                && function.name.text == "f"
            {
                resolved.decls.get(function.id).copied()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 f が無い"));
    let scheme = out
        .decl_types
        .get(binding)
        .unwrap_or_else(|| panic!("関数 f の署名が無い"));
    let ranges: Vec<_> = scheme
        .effects
        .names
        .iter()
        .filter_map(|effect| match effect {
            EffectName::Builtin(BuiltinEffectId::FILE_READ, index) => Some(index),
            EffectName::Builtin(_, _) | EffectName::User(_, _) => None,
        })
        .collect();
    assert_eq!(ranges.len(), 2, "{:?}", scheme.effects.names);
    assert!(ranges.iter().any(|index| **index == RangeIndex::var(0)));
    assert!(ranges.iter().all(|index| **index != RangeIndex::TOP));

    let pair = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction f[range R: path, range S: path](p: Scope.PathIn[R], q: Scope.PathIn[S]) -> Unit uses File.Read[R, S]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", pair)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
fn test_body<'a>(
    decls: &'a mut crate::typeck::decls::Decls<'a>,
) -> crate::typeck::context::Body<'a, 'a> {
    let mut body = crate::typeck::context::Body::new(
        decls,
        ModuleId(0),
        crate::typeck::decls::Scope::default(),
        crate::typeck::decls::scheme(vec![], crate::typeck::decls::unit()),
    );
    body.push_value_context(ValueCtxEntry::Fact {
        pred: Pred::True,
        append: true,
    });
    body
}
fn test_expr() -> Expr {
    Expr::Unit(UnitExpr {
        id: NodeId(0),
        span: Span {
            file: FileId(0),
            start: BytePos(0),
            end: BytePos(0),
        },
    })
}
fn integer_ity() -> ITy {
    ITy::Con(
        TyCon::Builtin(B::INTEGER),
        Vec::new(),
        crate::types::builtin::RangeIndex::TOP,
    )
}
fn integer_refined_ity() -> ITy {
    ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::Lt(var(0), Term::Integer(0)).into(),
    }))
}
// 関門: 篩の付いた注釈への Flow が、同じ理由の義務をちょうど一つ作ることを守る。
#[test]
fn annotation_with_refinement_adds_one_refine_obligation() {
    let (load, out, _) =
        resolve_files(&[("main.bnt", "function f() -> Unit\n  ()\nend function\n")]);
    let mut decls =
        crate::typeck::decls::Decls::new(&load.modules, &load.asts, &load.sources, &out);
    let mut body = test_body(&mut decls);
    body.locals.insert(BindingId(7), integer_ity());
    body.push_value_context(ValueCtxEntry::Binding {
        binding: BindingId(7),
        ty: integer_ity(),
    });
    let from = integer_ity();
    let to = integer_refined_ity();
    crate::typeck::generate::flow(
        &mut body,
        from.clone(),
        to.clone(),
        &test_expr(),
        ReasonKind::BindAnnotation,
        None,
        true,
    );
    assert_eq!(body.refine_obligations.len(), 1);
    let obligation: &RefineObligation = body
        .refine_obligations
        .first()
        .unwrap_or_else(|| panic!("義務が無い"));
    assert_eq!(obligation.from, from);
    assert_eq!(obligation.to, to);
    assert_eq!(obligation.reason.kind, ReasonKind::BindAnnotation);
    let chain = body.value_context_chain_refs(obligation.ctx);
    assert!(
        chain.iter().any(|entry| matches!(
            entry,
            ValueCtxEntry::Binding { binding, .. } if *binding == BindingId(7)
        )),
        "{chain:?}"
    );
}
// 関門: 篩型から篩の無い型への Flow が、確定後の選別で義務を残さず
// 受理されることを守る。生成の時点では全ての流れに義務の記録を作る。
#[test]
fn flow_to_unrefined_type_keeps_no_outcome() {
    let (load, out, _) =
        resolve_files(&[("main.bnt", "function f() -> Unit\n  ()\nend function\n")]);
    let mut decls =
        crate::typeck::decls::Decls::new(&load.modules, &load.asts, &load.sources, &out);
    let mut body = test_body(&mut decls);
    crate::typeck::generate::flow(
        &mut body,
        integer_refined_ity(),
        integer_ity(),
        &test_expr(),
        ReasonKind::BindAnnotation,
        None,
        true,
    );
    // 行き先が篩を持たないので、確定後の選別では義務にならない。
    // 生成の時点では、行き先が後で篩型に決まる場合に備えて記録する。
    assert_eq!(body.refine_obligations.len(), 1);
    assert_eq!(body.refine_obligations[0].to, integer_ity());
    assert!(
        body.constraints
            .iter()
            .any(|constraint| matches!(constraint, Constraint::Flow { .. }))
    );

    let source = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction f(s: Shape) -> Unit\n  if Shape.isCircle(s) then\n    ()\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 値の文脈の表が、内側の束縛から親を辿れる形で並ぶことを守る。
#[test]
fn value_context_lists_bindings_in_scope() {
    let (load, out, _) =
        resolve_files(&[("main.bnt", "function f() -> Unit\n  ()\nend function\n")]);
    let mut decls =
        crate::typeck::decls::Decls::new(&load.modules, &load.asts, &load.sources, &out);
    let mut body = test_body(&mut decls);
    body.locals.insert(BindingId(1), integer_ity());
    body.locals.insert(BindingId(2), integer_refined_ity());
    body.push_value_context(ValueCtxEntry::Fact {
        pred: Pred::True,
        append: true,
    });
    body.push_value_context(ValueCtxEntry::Binding {
        binding: BindingId(1),
        ty: integer_ity(),
    });
    body.push_value_context(ValueCtxEntry::Binding {
        binding: BindingId(2),
        ty: integer_refined_ity(),
    });
    let context = body.value_context.unwrap_or_else(|| panic!("context"));
    let chain = body.value_context_chain_refs(context);
    let bindings: Vec<_> = chain
        .iter()
        .filter_map(|entry| match entry {
            ValueCtxEntry::Binding { binding, .. } => Some(*binding),
            ValueCtxEntry::Arg { .. } | ValueCtxEntry::Fact { .. } => None,
        })
        .collect();
    assert_eq!(bindings, vec![BindingId(2), BindingId(1)]);
    assert!(matches!(chain.first(), Some(ValueCtxEntry::Binding { .. })));
    assert!(matches!(chain.last(), Some(ValueCtxEntry::Fact { .. })));
    let _: ValueCtxId = context;
}
// 関門: 別名の型引数の中の欄の取り出しの頭を局所の値として数えず、
// 欄の名前を直接参照した形だけを E0471 で断ることを守る。
#[test]
fn alias_type_argument_projection_head_is_not_captured() {
    let accepted = "type Box[T] = List[T]\nrecord Span\n  low: Integer\nend record\nfunction f(input: Box[refinement(x: Span) where Span.low(x) <= 3]) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected = "type Box[T] = List[T]\nrecord Span\n  low: Integer\n  high: Box[refinement(v: Integer) where low <= v]\nend record\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0471)),
        "{diagnostics:#?}"
    );
}
// 関門: 依存する引数の期待型が、前の引数を ArgSlot へ置き換え、
// 結果型も同じ置換を受けることを守る。
#[test]
fn dependent_argument_expected_type_uses_arg_slots() {
    let call = NodeId(7);
    let parameter = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::Lt(var(0), Term::Var(TermVar::Bound(1))).into(),
    }));
    let expected = crate::typeck::calls::bind_parameter_for_test(call, 1, &parameter);
    assert_eq!(
        expected,
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::ArgSlot { call, index: 0 })).into(),
        }))
    );

    let third = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::Lt(var(0), Term::Var(TermVar::Bound(1))).into(),
    }));
    assert_eq!(
        crate::typeck::calls::bind_parameter_for_test(call, 2, &third),
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::ArgSlot { call, index: 1 })).into(),
        }))
    );
    let result = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("r".into()),
        pred: Pred::Lt(var(0), Term::Var(TermVar::Bound(1))).into(),
    }));
    assert_eq!(
        crate::typeck::calls::bind_result_for_test(call, 1, &result),
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("r".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::ArgSlot { call, index: 0 })).into(),
        }))
    );

    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> refinement(r: Integer) where r < n\n  return n\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  f(n: n, x: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 篩の引数への呼び出しが義務を作り、解く段が無い間は止まること。
#[test]
fn call_argument_with_refinement_adds_obligation() {
    let source = "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction g(x: Integer) -> Unit\n  f(0)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );

    let plain = "function f(x: Integer) -> Unit\n  ()\nend function\nfunction g(x: Integer) -> Unit\n  f(5)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", plain)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 利用者の範囲パラメータが呼び出しごとに具体化され、閉じた呼び出しは
// 閉じた列、呼出し元の範囲変数は開いた列として残ることを守る。
#[test]
fn user_range_parameter_is_instantiated_per_call() {
    let source = "import Benitoite.Unofficial.Scope\nfunction f[range R: path](p: Scope.PathIn[R]) -> Unit\n  ()\nend function\nfunction callData(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  f(p: p)\nend function\nfunction callTmp(p: Scope.PathIn[\"/tmp/**\"]) -> Unit\n  f(p: p)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let data = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/data/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let tmp = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/tmp/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![data.clone()])
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![tmp.clone()])
    );
}
#[test]
fn open_call_range_keeps_caller_range_variable() {
    let source = "import Benitoite.Unofficial.Scope\nfunction f[range R: path](p: Scope.PathIn[R]) -> Unit\n  ()\nend function\nfunction outer[range R: path](p: Scope.PathIn[R]) -> Unit\n  f(p: p)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![RangeIndex::var(0)]),
        "{:?}",
        out.call_ranges
    );
}
// 関門: 名前付きの引数でも、範囲パラメータの具体化が宣言の順の位置で
// 対応し、呼び出しの効果の範囲を入れ替えないことを守る。
#[test]
fn named_arguments_instantiate_ranges_by_declaration_position() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction copy[range R: path, range S: path](from: Scope.PathIn[R], to: Scope.PathIn[S]) -> Unit uses File.Read[R], File.Write[S]\n  ()\nend function\nfunction reversed(from: Scope.PathIn[\"/a/**\"], to: Scope.PathIn[\"/b/**\"]) -> Unit uses File.Read[\"/a/**\"], File.Write[\"/b/**\"]\n  copy(to: to, from: from)\nend function\nfunction ordered(from: Scope.PathIn[\"/a/**\"], to: Scope.PathIn[\"/b/**\"]) -> Unit uses File.Read[\"/a/**\"], File.Write[\"/b/**\"]\n  copy(from: from, to: to)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let a = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/a/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let b = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/b/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let expected = vec![a.clone(), b.clone()];
    let matching = out
        .call_ranges
        .iter()
        .filter(|(_, ranges)| ranges.as_slice() == expected.as_slice())
        .count();
    assert_eq!(matching, 2, "{:?}", out.call_ranges);
    assert!(
        out.call_ranges
            .iter()
            .all(|(_, ranges)| ranges.as_slice() != [b.clone(), a.clone()]),
        "the reversed call ranges must not appear: {:?}",
        out.call_ranges
    );
}
// 関門: 範囲変数を含む組み込み呼び出しの許容を、呼出し元の範囲文脈の
// 全ての具体化について確かめ、成り立つ形だけを受けることを守る。
#[test]
fn open_range_builtin_call_is_admitted_for_all_instantiations() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![RangeIndex::var(0)]),
        "{:?}",
        out.call_ranges
    );
}
#[test]
fn open_range_builtin_call_failing_some_instantiation_is_rejected() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[\"/a/**\"]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲の無い TOP の引数を、呼出し元の範囲変数へ読み替えないことを守る。
#[test]
fn top_range_argument_is_not_narrowed_to_caller_range() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\n";
    let accepted = format!(
        "{header}function read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected = format!(
        "{header}function read[range R: path](p: Scope.PathIn[R], q: Scope.PathIn) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: q)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
    let piped = format!(
        "{header}function read[range R: path](p: Scope.PathIn[R], q: Scope.PathIn) -> String uses File.Read[R]\n  bind _ <- q |> File.readTextIn\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", piped.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}
// 関門: 篩型の等号が基の単一化と述語の正規形で決まり、連言の
// 組み方だけが違う述語を同じものとして比べることを守る。
#[test]
fn equal_refined_types_compare_after_norm() {
    let (load, out, _) =
        resolve_files(&[("main.bnt", "function f() -> Unit\n  ()\nend function\n")]);
    let mut decls =
        crate::typeck::decls::Decls::new(&load.modules, &load.asts, &load.sources, &out);
    let mut body = test_body(&mut decls);
    let a = Pred::Lt(var(0), Term::Integer(10));
    let b = Pred::Le(var(0), Term::Integer(20));
    let c = Pred::True;
    let left = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::And(
            Box::new(Pred::And(Box::new(a.clone()), Box::new(b.clone()))),
            Box::new(c.clone()),
        )
        .into(),
    }));
    let right = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::And(
            Box::new(a.clone()),
            Box::new(Pred::And(Box::new(b.clone()), Box::new(c.clone()))),
        )
        .into(),
    }));
    let different = ITy::Refined(Box::new(IRefinedTy {
        base: integer_ity(),
        binder: BinderName("v".into()),
        pred: Pred::And(Box::new(a), Box::new(c)).into(),
    }));
    let reason = crate::typeck::context::reason(
        Span {
            file: FileId(0),
            start: BytePos(0),
            end: BytePos(0),
        },
        ReasonKind::BindAnnotation,
    );
    assert!(layered_equal(&mut body, &left, &right, &reason));
    assert!(!layered_equal(&mut body, &left, &different, &reason));
}
// 関門: 自由な値を持つ篩型どうしの等号が、正規化後の構造の等号で決まり、
// 値の変数の指す先（局所の束縛と `ArgSlot`）の違いを混同しないことを守る。
#[test]
fn dependent_refinements_compare_after_normalization() {
    let (load, out, _) =
        resolve_files(&[("main.bnt", "function f() -> Unit\n  ()\nend function\n")]);
    let mut decls =
        crate::typeck::decls::Decls::new(&load.modules, &load.asts, &load.sources, &out);
    let mut body = test_body(&mut decls);
    let local = |binding| {
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::Local(binding))).into(),
        }))
    };
    let slot = |call| {
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::ArgSlot { call, index: 0 })).into(),
        }))
    };
    let reason = crate::typeck::context::reason(
        Span {
            file: FileId(0),
            start: BytePos(0),
            end: BytePos(0),
        },
        ReasonKind::BindAnnotation,
    );
    // 同じ局所を指す二つの注釈は等しい（Lean の `Ty.LeQ.convert`）。
    assert!(layered_equal(
        &mut body,
        &local(BindingId(7)),
        &local(BindingId(7)),
        &reason
    ));
    // 別の局所を指す注釈は等しくない（`Ty.LeQ.convert` の `a.norm = b.norm` が成り立たない）。
    assert!(!layered_equal(
        &mut body,
        &local(BindingId(7)),
        &local(BindingId(8)),
        &reason
    ));
    // 同じ呼び出しの同じスロットを指す注釈は等しい（Lean の `Ty.LeQ.convert`）。
    assert!(layered_equal(
        &mut body,
        &slot(NodeId(9)),
        &slot(NodeId(9)),
        &reason
    ));
    // 別の呼び出しの `ArgSlot` を指す注釈は等しくない（`a.norm = b.norm` が成り立たない）。
    assert!(!layered_equal(
        &mut body,
        &slot(NodeId(9)),
        &slot(NodeId(10)),
        &reason
    ));
    let bound = |index| {
        ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(0), Term::Var(TermVar::Bound(index))).into(),
        }))
    };
    // 深さの違う `Bound` を指す二つの篩型は等しくない（`a.norm = b.norm` が成り立たない）。
    // 型変数へ結ぶ型は、内側で束縛されない番号を持つ篩を落としてから結ぶので、
    // 同じ番号が別の値の文脈を指す型がこの等号へ届かない（設計書 01-12「Refinement normal forms and constraint interpretation」）。
    assert!(!layered_equal(&mut body, &bound(1), &bound(2), &reason));
    // 同じ番号どうしは構造の等号で等しい。`(Refined, Refined)` の等号は、同じ値の
    // 文脈で読む注釈の組だけが渡す（設計書 01-12「Refinement normal forms and constraint interpretation」）。
    assert!(layered_equal(&mut body, &bound(1), &bound(1), &reason));
}
/// 正規形の等号は第二相で読む。芯の単一化だけを呼ぶと述語を検査しないため、
/// 既存の行を、生成した Equal が最後まで通る本番の入口へ移す。
fn layered_equal(
    body: &mut crate::typeck::context::Body<'_, '_>,
    left: &ITy,
    right: &ITy,
    reason: &crate::typeck::infer::Reason,
) -> bool {
    let mut solver = crate::typeck::solve::Solver::default();
    let start = body.diagnostics.len();
    solver.solve(
        body,
        vec![crate::typeck::infer::Constraint::Equal {
            expected: left.clone(),
            found: right.clone(),
            reason: reason.clone(),
        }],
    );
    let diagnostics = body.diagnostics.split_off(start);
    assert!(
        diagnostics
            .iter()
            .all(|d| matches!(d.code, Some(C::E0401 | C::E0474))),
        "{diagnostics:#?}"
    );
    diagnostics.is_empty()
}
fn type_contains_variable(ty: &Ty) -> bool {
    match ty {
        Ty::Param(_) | Ty::Rigid { .. } => true,
        Ty::Con(_, args, _) | Ty::App(_, args) => args.iter().any(type_contains_variable),
        Ty::Fn(function) => {
            function.params.iter().any(type_contains_variable)
                || type_contains_variable(&function.ret)
        }
        Ty::Refined(refined) => type_contains_variable(refined.base()),
    }
}
// 関門: 解いた義務の出力に型変数が残らないことを守る。
#[test]
fn refine_outcomes_contain_no_type_variables() {
    let source = "function f(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- x\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(!out.refine_obligations.is_empty(), "{out:#?}");
    for outcome in &out.refine_obligations {
        assert!(!type_contains_variable(&outcome.from), "{outcome:#?}");
        assert!(!type_contains_variable(&outcome.to), "{outcome:#?}");
        for entry in &outcome.ctx {
            match entry {
                crate::typeck::OutCtxEntry::Binding { ty, .. }
                | crate::typeck::OutCtxEntry::Arg { ty, .. } => {
                    assert!(!type_contains_variable(ty), "{outcome:#?}");
                }
                crate::typeck::OutCtxEntry::Fact { .. } => {}
            }
        }
    }
}
// 関門: 義務が残る定義を正しい符号で断り、義務を作らない形は通すことを守る。
#[test]
fn undecided_obligation_is_rejected_with_a_diagnostic() {
    // 名前付きの引数の並べ替えは、全ての引数を先に積むので文脈は欠けない。位置 1 の
    // 引数の型が参照する位置 0 の `ArgSlot` の値は `v < n` を満たすと限らないので、
    // 判定は E0474 である。入れ子の篩も構造の分解で判定し、要素の値について
    // `0 < v` の事実が無いので E0474 である。
    for (what, source) in [
        (
            "named reorder",
            "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "nested refinement",
            "function f(xs: List[Integer]) -> Unit\n  bind ys: List[refinement(v: Integer) where 0 < v] <- xs\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code == Some(C::E0474) || !diagnostic.is_error()),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
    }

    for source in [
        "function f(x: refinement(v: Integer) where 0 < v) -> Integer\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
}
// 関門: 範囲を具体化した利用者の関数の呼び出しでも、呼び出し先の効果を
// 呼出し元の効果へ結び、宣言の欠けを E0501 で断ることを守る。
#[test]
fn user_range_call_effects_must_be_declared_by_caller() {
    for source in [
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction caller(p: Scope.PathIn[\"/data/**\"]) -> String\n  bind _ <- read(p: p)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function",
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction outer[range R: path](p: Scope.PathIn[R]) -> String\n  bind _ <- read(p: p)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function",
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0501)),
            "{diagnostics:#?}"
        );
    }
}
// 関門: 名前付きの引数の順を入れ替えて呼出し元の uses を一つ欠いた形を断る。
#[test]
fn named_argument_order_missing_effect_is_rejected() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction copy[range R: path, range S: path](from: Scope.PathIn[R], to: Scope.PathIn[S]) -> Unit uses File.Read[R], File.Write[S]\n  ()\nend function\nfunction caller(from: Scope.PathIn[\"/a/**\"], to: Scope.PathIn[\"/b/**\"]) -> Unit uses File.Read[\"/a/**\"]\n  copy(to: to, from: from)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0501)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("File.Write[\"/b/**\"]")),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲パラメータを持つ利用者の関数の部分適用を、範囲の決まらない
// 呼び出しとして断ることを守る。
#[test]
fn user_range_partial_application_is_rejected() {
    let source = "import Benitoite.Unofficial.Scope\nfunction read[range R: path](p: Scope.PathIn[R]) -> Unit\n  ()\nend function\nfunction caller() -> Unit\n  bind _ <- read(_)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲パラメータの外の値を、引数の篩の束縛名へ捕獲しないことを守る。
#[test]
fn dependent_function_argument_does_not_capture_outer_value() {
    let source = "function h(n: Integer, f: function(x: refinement(v: Integer) where v < n) -> Unit) -> Unit\n  f(5)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    // `n` は任意の整数なので `5 < n` は証明できず、Lean もこの呼び出しを断る。
    // 番号の写し違いで問い合わせが壊れていた間は未接続の符号（当時）だった。
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let to = out
        .refine_obligations
        .iter()
        .flat_map(|outcome| std::iter::once(&outcome.to))
        .find_map(|ty| match ty {
            Ty::Refined(refined) => Some(refined.pred().clone()),
            Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
        })
        .unwrap_or_else(|| panic!("obligation target is not refined: {out:#?}"));
    let n = parameter_binding(&load, &resolved, "h", "n");
    // 入れ子の関数型の中の `n` は、宣言の署名の番号のまま外の引数の番号へ写らず、
    // 本体の局所 `Local(n)` へ移る（Lean の `bindParams` と `FunDecl.tel`）。
    assert_eq!(to, Pred::Lt(var(0), Term::Var(TermVar::Local(n))), "{to:?}");
}
// 関門: 開いた範囲の組み込みを呼ぶラムダを、効果の無い関数型へ渡す形が
// 閉じた範囲の形と同じく E0401 で断られることを守る。
#[test]
fn open_range_lambda_effect_reaches_function_type() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction runPure(f: function() -> Unit) -> Unit\n  f()\nend function\n";
    for (what, source) in [
        (
            "open",
            format!(
                "{header}function leak[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  runPure(f: lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function"
            ),
        ),
        (
            "closed",
            format!(
                "{header}function leak(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n  runPure(f: lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function"
            ),
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0401)),
            "{what}: {diagnostics:#?}"
        );
    }
}
// 関門: 呼び出しの義務の文脈に、その呼び出しで既に評価した引数が入ることを守る。
#[test]
fn refine_obligation_context_records_evaluated_args() {
    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  f(n: n, x: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| matches!(outcome.to, Ty::Refined(_)))
        .unwrap_or_else(|| panic!("no refined obligation: {out:#?}"));
    assert!(
        outcome
            .ctx
            .iter()
            .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 0, .. })),
        "{outcome:#?}"
    );
    assert!(
        outcome
            .ctx
            .iter()
            .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Binding { .. })),
        "{outcome:#?}"
    );
}
// 関門: 本体の注釈の局所の値が TermVar::Local になり、束縛の番号で
// 別の値を指さないことを守る。
#[test]
fn body_annotation_uses_local_value_ids() {
    let source = "function f(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where v < x <- 0\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| matches!(outcome.to, Ty::Refined(_)))
        .unwrap_or_else(|| panic!("no refined obligation: {out:#?}"));
    let Ty::Refined(refined) = &outcome.to else {
        unreachable!()
    };
    match refined.pred() {
        Pred::Lt(left, right) => {
            assert!(
                matches!(left, Term::Var(TermVar::Bound(0))),
                "{:?}",
                refined.pred()
            );
            assert!(
                matches!(right, Term::Var(TermVar::Local(_))),
                "{:?}",
                refined.pred()
            );
        }
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(..)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..)
        | Pred::And(..)
        | Pred::Or(..)
        | Pred::Not(_) => panic!("unexpected predicate {:?}", refined.pred()),
    }
}
// 関門: 義務の理由と文脈が、注釈・戻り値・位置の引数・名前付きの引数の
// 各形で期待どおりに記録されることを守る。
#[test]
fn refine_obligations_record_reasons_and_contexts() {
    // 各列の期待は Lean の規則で決める。`bind y: refinement(v: Integer) where 0 < v <- x`（x は Integer）は
    // 0 < x が成り立たないので E0474、`return 0` は 0 < 0 が成り立たないので E0474、
    // 引数のリテラル 5 は値の項の関係がまだ無いので E0474、名前付きの引数の並べ替えは
    // 全ての引数の文脈で判定するが、`x` の値が `v < n` を満たすと限らないので E0474 である。
    let rows = [
        (
            "bind",
            "function f(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- x\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            ReasonKind::BindAnnotation,
            Some(C::E0474),
        ),
        (
            "return",
            "function f(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 0\nend function\nfunction main() -> Unit\n  ()\nend function",
            ReasonKind::Return,
            Some(C::E0474),
        ),
        (
            "positional call",
            "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction g(x: Integer) -> Unit\n  f(0)\nend function\nfunction main() -> Unit\n  ()\nend function",
            ReasonKind::CallArg { index: 1 },
            Some(C::E0474),
        ),
        (
            "named call",
            "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function",
            ReasonKind::CallArg { index: 2 },
            Some(C::E0474),
        ),
    ];
    for (what, source, expected, expected_code) in rows {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        if let Some(code) = expected_code {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(code)),
                "{what}: {diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{what}: {diagnostics:#?}"
            );
        }
        // 値の式の引数には関係の型が付くので、行き先が篩を持たない引数も
        // 義務として残る。期待する理由の義務を全体から探す。
        let outcome = out
            .refine_obligations
            .iter()
            .find(|outcome| outcome.reason.kind == expected)
            .unwrap_or_else(|| panic!("{what}: {out:#?}"));
        assert!(
            outcome
                .ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Binding { .. })),
            "{what}: {outcome:#?}"
        );
    }
}
// 関門: 名前付きの引数の義務が、書いた順ではなく全引数を積んだ文脈で作られることを守る。
#[test]
fn named_argument_obligations_see_all_arguments() {
    // Lean の `E_CallDirect` は `ValsTel` を `bindParams Γ as`（全実引数）の下で
    // 検査する。先に書いた引数の義務からも、後に書いた引数の `ArgSlot` が見えなければ、
    // `f(x: x, n: n)` の `x` の篩 `v < n` は証明できない。
    let source = "function f(n: refinement(v: Integer) where 0 < v, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: refinement(v: Integer) where v = 2, x: refinement(v: Integer) where v = 1) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let mut seen = 0;
    for (number, outcome) in out.refine_obligations.iter().enumerate() {
        let ReasonKind::CallArg { index } = outcome.reason.kind else {
            continue;
        };
        if index != 1 && index != 2 {
            continue;
        }
        seen += 1;
        for slot in [0u32, 1] {
            assert!(
                outcome.ctx.iter().any(|entry| matches!(
                    entry,
                    crate::typeck::OutCtxEntry::Arg { index, .. } if *index == slot
                )),
                "argument {slot} is missing from the context: {outcome:#?}"
            );
        }
        let result = out
            .refine_results
            .iter()
            .find(|result| usize::try_from(result.obligation).ok() == Some(number))
            .unwrap_or_else(|| panic!("the obligation has no result: {out:#?}"));
        assert!(
            matches!(
                result.verdict,
                crate::typeck::refine_check::RefineVerdict::Accepted { .. }
            ),
            "argument {index}: {result:#?}"
        );
    }
    assert_eq!(seen, 2, "{out:#?}");
}
// 関門: 前の枝の束縛と呼び出しより後の束縛を、義務の文脈に入れないことを守る。
#[test]
fn refine_obligation_context_excludes_closed_and_later_bindings() {
    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  if true then\n    bind before: refinement(v: Integer) where 0 < v <- x\n  else\n    ()\n  end if\n  f(x: x, n: n)\n  bind after: refinement(v: Integer) where 0 < v <- x\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|d| d.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| matches!(outcome.reason.kind, ReasonKind::CallArg { .. }))
        .unwrap_or_else(|| panic!("no call obligation: {out:#?}"));
    let names: Vec<_> = outcome
        .ctx
        .iter()
        .filter_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding { binding, .. } => resolved
                .bindings
                .get(*binding)
                .map(|binding| binding.name.clone()),
            crate::typeck::OutCtxEntry::Arg { .. } | crate::typeck::OutCtxEntry::Fact { .. } => {
                None
            }
        })
        .collect();
    assert!(!names.iter().any(|name| name == "before"), "{names:?}");
    assert!(!names.iter().any(|name| name == "after"), "{names:?}");
}
// 関門: 本体の注釈で、篩の束縛名と関数型の引数は Bound のまま、局所だけが
// Local になり、署名と同じ注釈が E0401 にならないことを守る。
#[test]
fn body_annotation_matches_signature_representation() {
    let source = "function g(n: Integer, h: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit\n  bind k: function(x: refinement(v: Integer) where 0 < v) -> Unit <- h\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != Some(C::E0401)),
        "{diagnostics:#?}"
    );
    let lambda = "function run(f: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit\n  ()\nend function\nfunction g(n: Integer) -> Unit\n  run(f: lambda(x: refinement(v: Integer) where 0 < v) -> Unit\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", lambda)], false);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != Some(C::E0401)),
        "{diagnostics:#?}"
    );
}
// 関門: 署名の引数の型の中の前の引数への参照を、本体の局所の束縛へ移し、
// 本体の注釈と同じ形で比べることを守る（Lean の `bindParams` と `FunDecl.tel`）。
#[test]
fn body_parameter_types_refer_to_local_parameters() {
    let source = "function f(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- 0\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let n = parameter_binding(&load, &resolved, "f", "n");
    let xs = parameter_binding(&load, &resolved, "f", "xs");
    let outcome = outcome_with(
        &out,
        function_binding(&load, &resolved, "f"),
        &ReasonKind::BindAnnotation,
    );
    let ty = context_type(outcome, xs);
    let Ty::Con(_, args, _) = ty else {
        panic!("xs の型がリストでない: {ty:?}");
    };
    let [element] = args.as_slice() else {
        panic!("xs の要素が一つでない: {ty:?}");
    };
    let Ty::Refined(refined) = element else {
        panic!("xs の要素が篩型でない: {ty:?}");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Lt(var(0), Term::Var(TermVar::Local(n))),
        "{refined:#?}"
    );
}
// 関門: 署名の結果型の中の引数への参照を、本体の局所の束縛へ移し、
// return の行き先が本体の局所の番号で書かれることを守る（Lean の `FunDecl.tel`）。
#[test]
fn body_result_type_refers_to_local_parameters() {
    let source = "function f(n: Integer, x: Integer) -> refinement(v: Integer) where v < n\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let n = parameter_binding(&load, &resolved, "f", "n");
    let outcome = outcome_with(
        &out,
        function_binding(&load, &resolved, "f"),
        &ReasonKind::Return,
    );
    let Ty::Refined(refined) = &outcome.to else {
        panic!("return の行き先が篩型でない: {outcome:#?}");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Lt(var(0), Term::Var(TermVar::Local(n))),
        "{refined:#?}"
    );
}
// 関門: 注釈付きのラムダの引数と結果型でも、前の引数への参照が本体の局所の
// 束縛になり、署名の型と同じ規約で比べられることを守る
// （Lean の `bindParams` と `FunDecl.tel`）。
#[test]
fn lambda_parameter_types_refer_to_local_parameters() {
    let source = "function f() -> Unit\n  bind g <- lambda(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> (refinement(v: Integer) where v < n)\n    bind y: refinement(v: Integer) where 0 < v <- 0\n    return n\n  end lambda\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let def = function_binding(&load, &resolved, "f");
    let bound = outcome_with(&out, def, &ReasonKind::BindAnnotation);
    let n = context_binding(bound, &resolved, "n");
    let xs = context_binding(bound, &resolved, "xs");
    // 行: 引数の型（Lean の `bindParams` と `FunDecl.tel`）。
    let ty = context_type(bound, xs);
    let Ty::Con(_, args, _) = ty else {
        panic!("xs の型がリストでない: {ty:?}");
    };
    let [element] = args.as_slice() else {
        panic!("xs の要素が一つでない: {ty:?}");
    };
    let Ty::Refined(refined) = element else {
        panic!("xs の要素が篩型でない: {ty:?}");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Lt(var(0), Term::Var(TermVar::Local(n))),
        "{refined:#?}"
    );
    // 行: 結果型（Lean の `FunDecl.tel` の `.done`）。
    let returned = out
        .refine_obligations
        .iter()
        .find(|outcome| {
            outcome.def == def
                && outcome.reason.kind == ReasonKind::Return
                && matches!(outcome.to, Ty::Refined(_))
        })
        .unwrap_or_else(|| panic!("ラムダの結果型の義務が無い: {out:#?}"));
    let Ty::Refined(refined) = &returned.to else {
        unreachable!()
    };
    assert_eq!(
        refined.pred(),
        &Pred::Lt(var(0), Term::Var(TermVar::Local(n))),
        "{refined:#?}"
    );
}
// 関門: 呼出し元自身の範囲変数を持つ関数値の呼び出しを、範囲の具体化が
// 要らないものとして受理することを守る。
#[test]
fn caller_range_function_value_call_is_accepted() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction outer[range R: path](p: Scope.PathIn[R], f: function(q: Scope.PathIn[R]) -> Unit uses File.Read[R]) -> Unit uses File.Read[R]\n  f(p)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let local = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  bind g <- lambda(q: Scope.PathIn[R]) -> Unit uses File.Read[R]\n    bind _ <- File.readTextIn(path: q)\n    return ()\n  end lambda\n  g(p)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", local)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 束縛を経た値を位置の引数・名前付きの引数で渡す呼び出しが、
// 解く段の zonk の後で範囲を決めて受理されることを守る。
#[test]
fn bound_range_value_call_is_resolved_after_zonk() {
    for call in ["read(q)", "read(p: q)"] {
        let source = format!(
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction caller(p: Scope.PathIn[\"/data/**\"]) -> String uses File.Read[\"/data/**\"]\n  bind q <- p\n  bind _ <- {call}\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{call}: {diagnostics:#?}"
        );
    }
}
// 関門: match の腕の束縛が腕の後の義務の文脈へ漏れないことを守る。
#[test]
fn refine_obligation_context_excludes_match_arm_bindings() {
    let source = "function g(n: Integer, o: Option[Integer]) -> Unit\n  match o with\n  case Option.Some(a) -> ()\n  case Option.None -> ()\n  end match\n  bind y: refinement(v: Integer) where 0 < v <- n\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| matches!(outcome.reason.kind, ReasonKind::BindAnnotation))
        .unwrap_or_else(|| panic!("no bind obligation: {out:#?}"));
    let names: Vec<_> = outcome
        .ctx
        .iter()
        .filter_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding { binding, .. } => resolved
                .bindings
                .get(*binding)
                .map(|binding| binding.name.clone()),
            crate::typeck::OutCtxEntry::Arg { .. } | crate::typeck::OutCtxEntry::Fact { .. } => {
                None
            }
        })
        .collect();
    assert!(!names.iter().any(|name| name == "a"), "{names:?}");
}
// 関門: 束縛を経た範囲の値を組み込みへ渡す形が、型検査を通ることを守る。
#[test]
fn bound_range_value_reaches_open_builtin_call() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction rd[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind q <- p\n  bind _ <- File.readTextIn(path: q)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 束縛を経た範囲の値でも、宣言の効果が覆わなければ E0519 で断る。
#[test]
fn bound_range_value_with_uncovered_effect_is_rejected() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction rd[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[\"/other/**\"]\n  bind q <- p\n  bind _ <- File.readTextIn(path: q)\n  return \"\"\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲が実引数から決まる部分適用とパイプを受理し、uses の欠けは断る。
#[test]
fn user_range_partial_and_pipe_are_accepted_when_ranges_are_determined() {
    let accepted = [
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction size[range R: path](p: Scope.PathIn[R], k: Integer) -> Integer uses File.Read[R]\n  return k\nend function\nfunction rd[range R: path](p: Scope.PathIn[R]) -> Integer uses File.Read[R]\n  bind f <- size(p: p, k: _)\n  return f(k: 7)\nend function\nfunction main() -> Unit\n  ()\nend function",
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction size[range R: path](p: Scope.PathIn[R], k: Integer) -> Integer uses File.Read[R]\n  return k\nend function\nfunction rd[range R: path](p: Scope.PathIn[R]) -> Integer uses File.Read[R]\n  return p |> size(k: 7)\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 結果型にも範囲が現れ、固定した引数から範囲が決まる部分適用。
        "import Benitoite.Unofficial.Scope\neffect Source\n  function keep[range R: path](p: Scope.PathIn[R], n: Integer) -> Scope.PathIn[R]\nend effect\nfunction use(p: Scope.PathIn[\"/data/**\"]) -> Unit uses Source\n  bind f <- keep(p: p, n: _)\n  bind _ <- f(n: 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 同じ形をメソッドでも確かめる。
        "import Benitoite.Unofficial.Scope\ntrait Store[T]\n  function keep[range R: path](target: T, p: Scope.PathIn[R], n: Integer) -> Scope.PathIn[R]\nend trait\nimplement Store[Integer]\n  function keep[range R: path](target: Integer, p: Scope.PathIn[R], n: Integer) -> Scope.PathIn[R]\n    return p\n  end function\nend implement\nfunction use(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind f <- Store.keep(target: 1, p: p, n: _)\n  bind _ <- f(n: 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in accepted {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
    let rejected = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction size[range R: path](p: Scope.PathIn[R], k: Integer) -> Integer uses File.Read[R]\n  return k\nend function\nfunction caller(p: Scope.PathIn[\"/tmp/**\"], k: Integer) -> Integer\n  return p |> size(k: k)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0501)),
        "{diagnostics:#?}"
    );
}
// 関門: record の射影を使う篩が、別名と record の宣言の順に依存せずに
// 変換でき、互いを要する循環は利用者向けの誤りで断ることを守る。
#[test]
fn record_projection_refinements_resolve_in_declaration_order() {
    let accepted = [
        "record A\n  n: Integer\nend record\ntype PositiveA = refinement(x: A) where 0 < A.n(x)\nfunction main() -> Unit\n  ()\nend function",
        "type PositiveA = refinement(x: A) where 0 < A.n(x)\nrecord A\n  n: Integer\nend record\nfunction main() -> Unit\n  ()\nend function",
        "record B\n  boxed: refinement(x: A) where 0 < A.n(x)\nend record\nrecord A\n  n: Integer\nend record\nfunction main() -> Unit\n  ()\nend function",
        "type PositiveA = refinement(x: A) where 0 < A.n(x)\nrecord B\n  value: PositiveA\nend record\nrecord A\n  n: Integer\nend record\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in accepted {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{source}\n{diagnostics:#?}"
        );
    }
    let cycle = "type P = refinement(x: A) where 0 < A.n(x)\nrecord A\n  n: Integer\n  other: P\nend record\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", cycle)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0431)),
        "{diagnostics:#?}"
    );
}
// 関門: 部分適用の結果型を結んだ後も、呼出し元の型引数の中の範囲変数を
// 呼出し先の範囲で読み替えないことを守る。
#[test]
fn partial_application_keeps_the_callers_range_in_type_arguments() {
    let accepted = "import Benitoite.Unofficial.Scope\nfunction both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T\n  return x\nend function\nfunction outer[range R: path](e: Scope.PathIn[\"/etc/**\"], r: Scope.PathIn[R]) -> Scope.PathIn[R]\n  bind f: function(x: Scope.PathIn[R]) -> Scope.PathIn[R] <- both(p: e, x: _)\n  return f(x: r)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let rejected = [
        "import Benitoite.Unofficial.Scope\nfunction both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T\n  return x\nend function\nfunction outer[range R: path](e: Scope.PathIn[\"/etc/**\"], r: Scope.PathIn[R]) -> Scope.PathIn[R]\n  return both(p: e, x: e)\nend function\nfunction main() -> Unit\n  ()\nend function",
        "import Benitoite.Unofficial.Scope\nfunction both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T\n  return x\nend function\nfunction outer[range R: path](e: Scope.PathIn[\"/etc/**\"], r: Scope.PathIn[R]) -> Scope.PathIn[R]\n  bind f: function(x: Scope.PathIn[R]) -> Scope.PathIn[R] <- both(p: e, x: _)\n  return f(x: e)\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
}
// 関門: 関数型の潜在エフェクトから範囲を決め、候補が一つに決まらない形と
// 種類の合わない形は利用者向けの誤りで断ることを守る。
#[test]
fn function_type_latent_effects_determine_ranges() {
    let accepted = "import Benitoite.Unofficial.IO.File\nfunction invoke[range R: path](f: function() -> Unit uses File.Read[R]) -> Unit uses File.Read[R]\n  f()\nend function\nfunction read() -> Unit uses File.Read[\"/data/**\"]\n  ()\nend function\nfunction main() -> Unit uses File.Read[\"/data/**\"]\n  invoke(f: read)\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let rejected = [
        "import Benitoite.Unofficial.Scope\nfunction invoke[range R: path](f: function(a: Scope.PathIn[R], b: Scope.PathIn[R]) -> Unit) -> Unit\n  ()\nend function\nfunction readBoth(a: Scope.PathIn[\"/a/**\"], b: Scope.PathIn[\"/b/**\"]) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  invoke(f: readBoth)\nend function",
        "import Benitoite.Unofficial.IO.File\nfunction invoke[range R: host](f: function() -> Unit uses File.Read[R]) -> Unit\n  ()\nend function\nfunction read() -> Unit uses File.Read[\"/data/**\"]\n  ()\nend function\nfunction main() -> Unit\n  invoke(f: read)\nend function",
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| !(diagnostic.is_error() && diagnostic.code.is_none())),
            "{diagnostics:#?}"
        );
    }
}
// 関門: ラムダの中の開いた組み込みは、外側の定義ではなくそのラムダが
// 宣言した潜在エフェクトと比べることを守る。
#[test]
fn lambda_open_effects_use_the_innermost_declared_effect() {
    let accepted = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction defer[range R: path](p: Scope.PathIn[R]) -> (function() -> Unit uses File.Read[R])\n  return lambda() -> Unit uses File.Read[R]\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let rejected = [
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction defer[range R: path](p: Scope.PathIn[R]) -> (function() -> Unit)\n  return lambda() -> Unit\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda\nend function\nfunction main() -> Unit\n  ()\nend function",
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction defer[range R: path](p: Scope.PathIn[R]) -> (function() -> Unit uses File.Read[R]) uses File.Read[R]\n  return lambda() -> Unit uses File.Read[\"/tmp/**\"]\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "{diagnostics:#?}"
        );
    }
}
// 関門: `uses` を書かないラムダの中の開いた範囲の組み込みを、解いた後の
// ラムダの潜在エフェクトで検査することを守る（設計書 01-12「Lists, lambdas,
// conditionals, and match」のラムダの潜在エフェクト。Lean の `E_Lam` は本体を潜在
// エフェクトで型付け、注釈の無い潜在エフェクトは推論で埋まる）。
#[test]
fn unannotated_lambda_open_range_uses_inferred_effect() {
    let rows = [
        // Lean の E_Lam: 結果位置の注釈の関数型の効果 File.Read[R] と、本体の
        // 呼び出しから推論した潜在エフェクト File.Read[R] が同じ原子になる。
        (
            "returned with the declared effect",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction defer[range R: path](p: Scope.PathIn[R]) -> (function() -> Unit uses File.Read[R])\n  return lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda\nend function\nfunction main() -> Unit\n  ()\nend function",
            None,
        ),
        // Lean の E_Lam と E_Call: 引数の関数型の効果 File.Read[R] が、推論した
        // 潜在エフェクト File.Read[R] を覆う。
        (
            "higher-order argument",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction consume[range R: path](p: Scope.PathIn[R], f: function() -> Unit uses File.Read[R]) -> Unit uses File.Read[R]\n  f()\nend function\nfunction sample[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  consume(p: p, f: lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
            None,
        ),
        // Lean の E_Lam: ラムダ式の効果は空であり、呼ばない潜在エフェクトは
        // 外側の本体の効果へ流れない。潜在エフェクトは値の型に残る。
        (
            "discarded local",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction make[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  bind _ <- lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            None,
        ),
        // Lean の E_Lam と Atom.Covers: 期待の関数型の効果 File.Read は、開いた
        // 範囲の原子 File.Read[R] を覆わない。受理の行と同じ表に拒否の行を置く。
        (
            "pure expected function type",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction runPure(f: function() -> Unit) -> Unit\n  f()\nend function\nfunction leak[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  runPure(f: lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
            Some(C::E0401),
        ),
    ];
    for (what, source, rejected) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        if let Some(code) = rejected {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(code)),
                "{what}: {diagnostics:#?}"
            );
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| !diagnostic.is_error() || diagnostic.code == Some(code)),
                "{what}: {diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{what}: {diagnostics:#?}"
            );
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
    }
}
// 関門: 開いた範囲がラムダの潜在エフェクトの契約の外へ漏れる形を、`uses` を
// 書かないラムダでも受理しないことを守る。Lean の `E_Lam` と `Atom.Covers` は、
// 期待の関数型の効果の原子が開いた範囲の原子を覆わないので、この流れを
// 受理しない（設計書 01-06「Effect subsumption」）。
#[test]
fn unannotated_lambda_open_range_escaping_is_rejected() {
    let rows = [
        // 節が束縛した剛な範囲の変数を、Top の効果を宣言した関数型の引数へ
        // 渡す形。Lean の Atom.Covers は Top が節の範囲変数を覆わないとする。
        (
            "clause range into a Top contract",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction apply(g: function() -> Unit uses File.Read) -> Unit uses File.Read\n  g()\nend function\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      apply(g: lambda()\n        bind _ <- File.readTextIn(path: path)\n        return ()\n      end lambda)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        // 期待の関数型の効果 File.Read["/tmp/**"] が、開いた範囲の File.Read[R] を
        // 覆わない形。Lean の Atom.Covers は固定の範囲どうしで覆わない。
        (
            "narrower expected effect",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction run[range R: path](p: Scope.PathIn[R], f: function() -> Unit uses File.Read[\"/tmp/**\"]) -> Unit uses File.Read[R], File.Read[\"/tmp/**\"]\n  f()\nend function\nfunction caller[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R], File.Read[\"/tmp/**\"]\n  run(p: p, f: lambda()\n    bind _ <- File.readTextIn(path: p)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
    ];
    for (what, source) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| !diagnostic.is_error() || diagnostic.code == Some(C::E0519)),
            "{what}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
    }
}
// 関門: 解いた後のラムダの潜在エフェクトに解けない変数が残るなら、開いた範囲を
// 覆われたとみなさず E0519 で断ることを守る。Lean の `E_Lam` の潜在エフェクトを、
// 閉じた効果の集合として確かめられない形は受理しない（設計書 01-06
// 「Effect subsumption」）。
// 対照の行は、同じ形から抽象の効果変数を担う呼び出しだけを除いたものである。
#[test]
fn unresolved_lambda_effect_is_rejected() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\n";
    let wrap = |body: &str| {
        format!(
            "{header}function wrap[effect E, range R: path](p: Scope.PathIn[R], k: function() -> Unit uses E) -> Unit uses E, File.Read[R]\n  bind g <- lambda()\n    bind _ <- File.readTextIn(path: p)\n{body}    return ()\n  end lambda\n  g()\nend function\nfunction main() -> Unit\n  ()\nend function"
        )
    };
    for (what, body, rejected) in [
        // Lean の E_Lam: 潜在エフェクトには宣言の効果変数 E が残る。Rust は
        // この段で E を解けた効果の集合として扱えないので受理しない。
        ("abstract effect variable", "    k()\n", true),
        // 対照: E を担う呼び出しが無ければ、潜在エフェクトは File.Read[R] だけに
        // なり、開いた範囲を覆う（受理）。
        ("without the abstract effect", "", false),
    ] {
        let source = wrap(body);
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        if rejected {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0519)),
                "{what}: {diagnostics:#?}"
            );
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| !diagnostic.is_error() || diagnostic.code == Some(C::E0519)),
                "{what}: {diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{what}: {diagnostics:#?}"
            );
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
    }
}
// 関門: 演算の結果に篩を残さず、パイプの篩の位置への流れを E0474 で断る。
#[test]
fn arithmetic_pipe_and_resume_make_refine_obligations() {
    let pipe_cases = [
        "function need(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  (-x) |> need\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function need(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  (x - x) |> need\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in pipe_cases {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|d| d.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
    }
    let resume = "effect Positive\n  function positive() -> refinement(v: Integer) where 0 < v\nend effect\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Integer\n  return handle positive() with\n    case positive() -> resume(-x)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", resume)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );

    let plain = "function plain(x: Integer) -> Unit\n  ()\nend function\nfunction ok(x: refinement(v: Integer) where 0 < v) -> Unit\n  (x) |> plain\nend function\neffect Plain\n  function p() -> Integer\nend effect\nfunction okr() -> Integer\n  return handle p() with\n    case p() -> resume(1)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", plain)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 範囲パラメータを持つ main と @test を入口として断る。
#[test]
fn entry_functions_reject_range_parameters() {
    let main = "import Benitoite.Unofficial.Scope\nfunction main[range R: path]() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", main)], true);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0415)),
        "{diagnostics:#?}"
    );
    let test = "import Benitoite.Unofficial.Scope\n@test\nfunction t[range R: path]() -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", test)], false);
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0806)),
        "{diagnostics:#?}"
    );
}
// 関門: sort を持たない型を篩の値として観測する形と、別の名目型の欄・
// 構成子を使う形を E0469 で断り、観測しない形と正しい受け手を通す。
#[test]
fn refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver() {
    let rejected = [
        "data Shape\n  Circle\n  Square\nend data\nfunction bad[T](x: refinement(v: T) where Shape.isCircle(v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "data Shape\n  Circle\n  Square\nend data\nfunction bad(f: function() -> Unit, x: refinement(v: Integer) where Shape.isCircle(f)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 本体の注釈でも、sort を持たない局所を述語で観測すれば署名と同じ E0469 になる。
        "data Shape\n  Circle\n  Square\nend data\nfunction bad(f: function() -> Unit) -> Unit\n  bind y: refinement(v: Integer) where Shape.isCircle(f) <- 0\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function bad[T](x: T) -> Unit\n  bind y: refinement(v: Integer) where x = x <- 0\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "data Shape\n  Circle\n  Square\nend data\nfunction bad(f: function() -> Unit) -> Unit\n  bind g <- lambda(x: refinement(v: Integer) where Shape.isCircle(f)) return 0 end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "import Benitoite.ListBuilder as LB\ndata Shape\n  Circle\n  Square\nend data\nfunction bad(x: function() -> Unit) -> Unit\n  bind xs: LB[refinement(v: Integer) where Shape.isCircle(x)] <- LB.new()\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // sort を持たない組み込みの型（Lean の Ty.sort? が none）も Data で埋めない。
        "function bad(r: Reference[Integer], s: Reference[Integer], x: refinement(v: Integer) where r = s) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "record A\n  n: Integer\nend record\nrecord B\n  s: String\nend record\nfunction bad(x: refinement(v: B) where 0 < A.n(v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "data Shape\n  Circle\n  Square\nend data\ndata Color\n  Red\n  Blue\nend data\nfunction bad(x: refinement(v: Color) where Shape.isCircle(v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|d| d.code == Some(C::E0469)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|d| d.code != Some(C::E0406) && d.code.is_some()),
            "{diagnostics:#?}"
        );
    }
    let accepted = "record A\n  n: Integer\nend record\ndata Shape\n  Circle\n  Square\nend data\nfunction ok[T](x: refinement(v: T) where true) -> Unit\n  ()\nend function\nfunction okr(x: refinement(v: A) where 0 < A.n(v)) -> Unit\n  ()\nend function\nfunction oks(x: refinement(v: Shape) where Shape.isCircle(v)) -> Unit\n  ()\nend function\nfunction oki(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction okstr(s: refinement(v: String) where v = \"a\") -> Unit\n  ()\nend function\nfunction okl(xs: refinement(vs: List[Integer]) where List.length(vs) = 0) -> Unit\n  ()\nend function\nfunction okm(m: refinement(ms: Map[String, Integer]) where Map.size(ms) = 0) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
}
// 関門: 外部の結果の篩は受信時に検査し、宣言そのものは受理する。
#[test]
fn external_result_refinement_is_accepted() {
    // Lean: externalCheck / externalCheckedOutcome。引数側の義務の拒否も同じ表で保つ。
    for (result, call, expected) in [
        // Lean: externalCheck.refined。
        ("refinement(v: Integer) where 0 < v", "", None),
        // Lean: externalCheckEach。
        ("List[refinement(v: Integer) where 0 < v]", "", None),
        // Lean: E_CallExternal / externalCheckEach。空列の義務。
        ("Integer", "bind _ <- distance(a: [], b: \"x\")", None),
        // Lean: E_CallExternal。引数の篩の義務の拒否。
        (
            "Integer",
            "bind _ <- distance(a: [0], b: \"x\")",
            Some(C::E0474),
        ),
    ] {
        let source = format!(
            "@external(\"wasm\", \"wasm/fuzzy.wasm\", \"distance\")\nfunction distance(a: List[refinement(v: Integer) where 0 < v], b: String) -> {result}\nfunction main() -> Unit\n  {call}\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect();
        assert_eq!(
            errors,
            expected.map(Some).into_iter().collect::<Vec<_>>(),
            "{diagnostics:#?}"
        );
    }
}
/// 元のソースの範囲とちょうど一致する式のノード。`node_at` は同じ開始位置の
/// 内側の式で上書きされるので、結果の式そのものを選ぶために終わりも見る。
fn expression_at(load: &LoadOutput, start: usize, end: usize) -> NodeId {
    let mut found = None;
    let (Ok(start), Ok(end)) = (u32::try_from(start), u32::try_from(end)) else {
        panic!("expression range is outside the source");
    };
    for top in &load.asts[0].decls {
        if let Item::Fn(function) = &top.item
            && let Some(body) = &function.body
        {
            super::visit_block(body, &mut |node, span| {
                if span.start.0 == start && span.end.0 == end {
                    found = Some(node);
                }
            });
        }
    }
    found.unwrap_or_else(|| panic!("no expression node for {start}..{end}"))
}
// 関門: 演算の結果型が、比較・算術の型付けの精密な契約の範囲だけ篩を持ち、範囲外の
// 演算子・型では基の型になることを式の型で守る（設計書 02-05「Determining refinement layers」）。
#[test]
fn operator_results_follow_lean_precision() {
    let rows = [
        (
            "unary integer",
            "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n bind r <- -x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "-x",
            B::INTEGER,
            true,
        ),
        (
            "binary integer",
            "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n bind r <- x + x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "x + x",
            B::INTEGER,
            true,
        ),
        (
            "float division",
            "function f(x: refinement(v: Float) where 0.0 < v) -> Unit\n bind r <- x / x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "x / x",
            B::FLOAT,
            false,
        ),
        (
            "string concatenation",
            "function f(x: refinement(v: String) where v = \"a\") -> Unit\n bind r <- x + x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "x + x",
            B::STRING,
            false,
        ),
        (
            "integer8 negation",
            "function f(x: refinement(v: Integer8) where 0 < v) -> Unit\n bind r <- -x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "-x",
            B::INTEGER8,
            true,
        ),
        (
            "decimal negation",
            "function f(x: refinement(v: Decimal) where 0.0m < v) -> Unit\n bind r <- -x\n ()\nend function\nfunction main() -> Unit\n ()\nend function",
            "-x",
            B::DECIMAL,
            false,
        ),
    ];
    for (name, source, expression, base, refined) in rows {
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{name}: {diagnostics:#?}"
        );
        let Some(start) = source.find(expression) else {
            panic!("missing {expression}");
        };
        let node = expression_at(&load, start, start + expression.len());
        let ty = out
            .expr_types
            .get(node)
            .unwrap_or_else(|| panic!("{name}: the type is missing"));
        let found_base = match ty {
            Ty::Refined(refined_ty) => refined_ty.base(),
            base_ty @ (Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. }) => {
                base_ty
            }
        };
        assert_eq!(
            found_base,
            &Ty::Con(
                TyCon::Builtin(base),
                vec![],
                crate::types::builtin::RangeIndex::TOP,
            ),
            "{name}"
        );
        assert_eq!(ty.has_refinement(), refined, "{name}: {ty:?}");
    }
}
// 関門: 演算子の結果が基の型の戻り値へそのまま流れることを守る。精密な篩を
// 持つ結果も、基の型の位置では義務を残さない（設計書 02-05「Determining refinement layers」）。
#[test]
fn operator_results_flow_into_unrefined_returns() {
    let rows = [
        (
            "integer addition",
            "function f(x: refinement(v: Integer) where 0 < v) -> Integer\n  return x + 1\nend function\nfunction main() -> Unit\n  ()\nend function",
            "x + 1",
            B::INTEGER,
            true,
        ),
        (
            "boolean and",
            "function f(b: refinement(v: Boolean) where v = true) -> Boolean\n  return b and b\nend function\nfunction main() -> Unit\n  ()\nend function",
            "b and b",
            B::BOOLEAN,
            false,
        ),
    ];
    for (name, source, expression, base, refined) in rows {
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{name}: {diagnostics:#?}"
        );
        let Some(start) = source.find(expression) else {
            panic!("missing {expression}");
        };
        let node = expression_at(&load, start, start + expression.len());
        let ty = out
            .expr_types
            .get(node)
            .unwrap_or_else(|| panic!("{name}: the type is missing"));
        let found_base = match ty {
            Ty::Refined(refined_ty) => refined_ty.base(),
            base_ty @ (Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. }) => {
                base_ty
            }
        };
        assert_eq!(
            found_base,
            &Ty::Con(
                TyCon::Builtin(base),
                vec![],
                crate::types::builtin::RangeIndex::TOP,
            ),
            "{name}"
        );
        assert_eq!(ty.has_refinement(), refined, "{name}: {ty:?}");
    }
}
// 関門: 篩の位置へ値が届く反例を、Lean の規則で決めた判定（E0474・受理）で
// 断ることを守る。演算結果、入れ子の型、型変数の行き先を代表で並べる。
// 値の項の経路で述語が偽になる反例は E0474、値の項で述語が成り立つ行は受理である。
// ラムダの注釈の結果が自分の引数の局所を指す型を高階の引数へ渡す行だけは、その型を
// `Bound` にしていないため処理系の不具合になる。
#[test]
fn sweep_counterexamples_use_lean_decisions() {
    let rows = [
        (
            "unary in list",
            "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  needl([-x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "binary subtraction",
            "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  needl([x - x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "float negation",
            "function needl(xs: List[refinement(v: Float) where 0.0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Float) where 0.0 < v) -> Unit\n  needl([-x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "integer addition",
            "function needl(xs: List[refinement(v: Integer) where v < 10]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where v < 10) -> Unit\n  needl([x + x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "float division",
            "function needl(xs: List[refinement(v: Float) where 1.0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Float) where 1.0 < v) -> Unit\n  needl([x / x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "string concatenation",
            "function needl(xs: List[refinement(v: String) where v = \"a\"]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: String) where v = \"a\") -> Unit\n  needl([x + x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "integer8 negation",
            "function needl(xs: List[refinement(v: Integer8) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer8) where 0 < v) -> Unit\n  needl([-x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "decimal negation",
            "function needd(xs: List[refinement(v: Decimal) where 0.0m < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Decimal) where 0.0m < v) -> Unit\n  needd([-x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "option nesting",
            "function needo(o: Option[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  needo(Option.Some(-x))\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "generic record nesting",
            "record Box[A]\n  v: A\nend record\nfunction needb(b: Box[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  needb(Box(v: -x))\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "lazy nesting",
            "function needl(xs: List[Lazy[refinement(v: Integer) where 0 < v]]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  needl([lazy\n    -x\n  end lazy])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "function type nesting",
            "function need(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction hof(f: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit\n  ()\nend function\nfunction ok() -> Unit\n  hof(f: need)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "map result",
            "function bad(m: Map[String, refinement(v: Integer) where 0 < v], x: refinement(v: Integer) where 0 < v) -> Map[String, refinement(v: Integer) where 0 < v]\n  return Map.set(m: m, k: \"a\", value: x - x)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "if merge",
            "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v, c: Boolean) -> Unit\n  needl([if c then x else -x end if])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "match merge",
            "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v, c: Boolean) -> Unit\n  needl([match c with\n  case true -> x\n  case false -> x - x\n  end match])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "generic pick",
            "function pick[A](a: A, b: A) -> A\n  return b\nend function\nfunction bad(r: Reference[refinement(v: Integer) where 0 < v], x: refinement(v: Integer) where 0 < v) -> Unit uses State\n  Reference.set(reference: r, value: pick(a: x, b: -x))\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "unannotated lambda return",
            "function hof(f: function() -> refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  hof(f: lambda() return -x end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "annotated lambda list",
            "function bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind f: function() -> List[refinement(v: Integer) where 0 < v] <- lambda() return [-x] end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "update lambda",
            "function bad(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State\n  Reference.update(reference: r, f: lambda(value) return -value end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "body annotation reads sorted local",
            "function bad(n: Integer) -> Unit\n  bind y: refinement(v: Integer) where n < v <- n\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "lambda result reads parameter",
            "function bad() -> Unit\n  bind f <- lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "lambda result reads parameter in higher-order argument",
            "function hof(f: function(x: Integer) -> refinement(v: Integer) where x <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "operation argument",
            "effect E\n  function op(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\nend effect\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit uses E\n  op(xs: [-x])\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "resume",
            "effect E\n  function op() -> List[refinement(v: Integer) where 0 < v]\nend effect\nfunction bad(x: refinement(v: Integer) where 0 < v) -> List[refinement(v: Integer) where 0 < v]\n  return handle op() with\n    case op() -> resume([-x])\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
    ];
    #[derive(Debug)]
    enum Expected {
        Accept,
        Reject(C),
    }
    let mut mismatches = Vec::new();
    for (name, source) in rows {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        // 期待は Lean の規則で決める。値の項の経路や引数の流れで述語が成り立たない行は
        // E0474、値の項で `x <= x` が成り立つ行は受理である。ラムダの注釈の結果が
        // 自分の引数を指す型を高階の引数へ渡す行も、ラムダの値の型が引数を `Bound` で
        // 指すようになったので（Lean の `E_Lam` の `Tel` の数え方）、`E_Refine` の
        // `x <= x` を満たして受理になる。
        let expected = match name {
            "function type nesting"
            | "lambda result reads parameter"
            | "lambda result reads parameter in higher-order argument" => Expected::Accept,
            // E_CallDirect / rawTyEq: 合流で選んだ基の Integer と、参照の
            // 不変の型引数 refinement(v: Integer) where 0 < v は等しくない。第二相は
            // 固定の層との衝突を E0401 として報告する（設計書 02-05「Determining refinement layers」）。
            "generic pick" | "update lambda" => Expected::Reject(C::E0401),
            _ => Expected::Reject(C::E0474),
        };
        let matched = match &expected {
            Expected::Reject(code) => diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(*code)),
            Expected::Accept => {
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error())
                    && out.refine_results.iter().any(|result| {
                        matches!(
                            result.verdict,
                            crate::typeck::refine_check::RefineVerdict::Accepted { .. }
                        )
                    })
            }
        };
        if !matched {
            let codes: Vec<_> = diagnostics
                .iter()
                .filter_map(|diagnostic| diagnostic.code)
                .collect();
            mismatches.push(format!(
                "{name}: expected {expected:?}, got {codes:?}\n{diagnostics:#?}"
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n\n"));
}
// 関門: 結果型の篩を受理しても、引数の入れ子の篩の義務を呼び出し側に残す。
#[test]
fn external_argument_refinements_are_checked_by_caller() {
    let argument = "@external(\"wasm\", \"wasm/fuzzy.wasm\", \"distance\")\nfunction distance(a: List[refinement(v: Integer) where 0 < v], b: String) -> Integer\nfunction caller(xs: List[Integer], s: String) -> Unit\n  bind _ <- distance(a: xs, b: s)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", argument)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}
// 関門: 型クラスのメソッドが宣言した範囲パラメータを、宣言の順の番号と種類で
// 範囲の表に載せ、引数の型と効果の位置に範囲変数を置くことを守る。
#[test]
fn trait_method_range_parameters_are_numbered_in_order() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\ntrait Fetch[T]\n  function fetch[range R: path, range E: endpoint](target: T, path: Scope.PathIn[R], request: Http.RequestIn[E]) -> Unit uses File.Read[R], Http.Connect[E]\nend trait\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let method = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Trait(trait_decl) = &declaration.item
                && trait_decl.name.text == "Fetch"
            {
                trait_decl.methods.first()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("メソッド fetch が無い"));
    let binding = resolved
        .decls
        .get(method.id)
        .copied()
        .unwrap_or_else(|| panic!("メソッド fetch の束縛が無い"));
    let signature = out
        .range_signatures
        .get(binding)
        .unwrap_or_else(|| panic!("メソッド fetch の範囲の表が無い"));
    assert_eq!(signature.kinds, vec![Kind::Path, Kind::Endpoint]);
    let scheme = out
        .decl_types
        .get(binding)
        .unwrap_or_else(|| panic!("メソッド fetch の署名が無い"));
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, path_index)) = scheme.params.get(1) else {
        panic!("引数 path の型が Scope.PathIn でない");
    };
    assert_eq!(path_index, &RangeIndex::var(0));
    let Some(Ty::Con(TyCon::Builtin(B::REQUEST_IN), _, request_index)) = scheme.params.get(2)
    else {
        panic!("引数 request の型が Http.RequestIn でない");
    };
    assert_eq!(request_index, &RangeIndex::var(1));
    assert!(scheme.effects.names.iter().any(|effect| {
        effect == &EffectName::Builtin(BuiltinEffectId::FILE_READ, RangeIndex::var(0))
    }));
    assert!(scheme.effects.names.iter().any(|effect| {
        effect == &EffectName::Builtin(BuiltinEffectId::HTTP_CONNECT, RangeIndex::var(1))
    }));
}
// 関門: 実装のメソッドの範囲パラメータの個数が宣言と違う形（少ない・多い）を
// E0711 で断ることを守る。
#[test]
fn impl_method_range_parameter_count_mismatch_is_e0711() {
    let rows = [
        (
            "fewer",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Store[T]\n  function load[range R: path, range S: path](target: T, path: Scope.PathIn[R]) -> Unit uses File.Read[R], File.Write[S]\nend trait\nimplement Store[Integer]\n  function load[range R: path](target: Integer, path: Scope.PathIn[R]) -> Unit uses File.Read[R]\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "more",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Store[T]\n  function load[range R: path](target: T, path: Scope.PathIn[R]) -> Unit uses File.Read[R]\nend trait\nimplement Store[Integer]\n  function load[range R: path, range S: path](target: Integer, path: Scope.PathIn[R]) -> Unit uses File.Read[R], File.Write[S]\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "added",
            "trait Store[T]\n  function load(target: T) -> Unit\nend trait\nimplement Store[Integer]\n  function load[range R: path](target: Integer) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function",
        ),
    ];
    for (name, source) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .collect();
        assert_eq!(errors.len(), 1, "{name}: {diagnostics:#?}");
        assert_eq!(errors[0].code, Some(C::E0711), "{name}: {diagnostics:#?}");
    }
}
// 関門: 実装のメソッドの範囲パラメータの種類が宣言と違う形と、同じ種類の並びを
// 入れ替えた形を E0711 で断ることを守る。
#[test]
fn impl_method_range_parameter_kind_mismatch_is_e0711() {
    let rows = [
        (
            "kind",
            "trait Store[T]\n  function load[range R: path](target: T) -> Unit\nend trait\nimplement Store[Integer]\n  function load[range R: endpoint](target: Integer) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "order",
            "trait Store[T]\n  function load[range R: path, range E: endpoint](target: T) -> Unit\nend trait\nimplement Store[Integer]\n  function load[range R: endpoint, range E: path](target: Integer) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function",
        ),
    ];
    for (name, source) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .collect();
        assert_eq!(errors.len(), 1, "{name}: {diagnostics:#?}");
        assert_eq!(errors[0].code, Some(C::E0711), "{name}: {diagnostics:#?}");
    }
}
// 関門: 実装のメソッドの範囲変数を含む効果が宣言の効果の部分集合かを、宣言と
// 同じ効果は受理し、含まれない効果は E0711 で断ることを守る。
#[test]
fn impl_method_effect_with_range_variable_is_subset_of_declaration() {
    let base = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Store[T]\n  function load[range R: path](target: T, path: Scope.PathIn[R]) -> Unit uses File.Read[R]\nend trait\nimplement Store[Integer]\n  function load[range S: path](target: Integer, path: Scope.PathIn[S]) -> Unit uses ";
    let accepted = format!(
        "{base}File.Read[S]\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let rejected = format!(
        "{base}File.Write[S]\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &rejected)], false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    assert_eq!(errors.len(), 1, "{diagnostics:#?}");
    assert_eq!(errors[0].code, Some(C::E0711), "{diagnostics:#?}");
}
// 関門: 利用者のエフェクトの操作が宣言した範囲パラメータを、宣言の順の番号と種類で
// 範囲の表に載せ、引数の型の位置に範囲変数を置くことを守る。
#[test]
fn effect_operation_range_parameters_are_numbered_in_order() {
    let source = "import Benitoite.Unofficial.Scope\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let operation = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Effect(effect) = &declaration.item
                && effect.name.text == "Source"
            {
                effect.ops.first()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("操作 fetch が無い"));
    let binding = resolved
        .decls
        .get(operation.id)
        .copied()
        .unwrap_or_else(|| panic!("操作 fetch の束縛が無い"));
    let signature = out
        .range_signatures
        .get(binding)
        .unwrap_or_else(|| panic!("操作 fetch の範囲の表が無い"));
    assert_eq!(signature.kinds, vec![Kind::Path]);
    let scheme = out
        .decl_types
        .get(binding)
        .unwrap_or_else(|| panic!("操作 fetch の署名が無い"));
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, path_index)) = scheme.params.first() else {
        panic!("引数 path の型が Scope.PathIn でない");
    };
    assert_eq!(path_index, &RangeIndex::var(0));
}
// 関門: 範囲の位置に置いた範囲変数の種類が、その位置の求める種類と一致することを、
// 関数の引数と効果、Http の位置、型クラスのメソッド、実装のメソッド、操作、
// 型の別名の本体、本体の注釈の各経路で守る。位置の求める種類は、標準の名前が
// 持つ種類の表から引く（設計書 02-05「Representation of types and effects」）。
#[test]
fn range_variable_kind_must_match_scope_position() {
    let imports = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\n";
    let rows = [
        (
            "function argument",
            "function f[range R: endpoint](p: Scope.PathIn[R]) -> Unit\n  ()\nend function\n",
            "function f[range R: path](p: Scope.PathIn[R]) -> Unit\n  ()\nend function\n",
        ),
        (
            "function uses",
            "function f[range R: endpoint]() -> Unit uses File.Read[R]\n  ()\nend function\n",
            "function f[range R: path]() -> Unit uses File.Read[R]\n  ()\nend function\n",
        ),
        (
            "http request position",
            "function f[range R: path](p: Http.RequestIn[R]) -> Unit\n  ()\nend function\n",
            "function f[range R: endpoint](p: Http.RequestIn[R]) -> Unit\n  ()\nend function\n",
        ),
        (
            "http effect",
            "function f[range R: path]() -> Unit uses Http.Connect[R]\n  ()\nend function\n",
            "function f[range R: endpoint]() -> Unit uses Http.Connect[R]\n  ()\nend function\n",
        ),
        (
            "trait method",
            "trait Fetch[T]\n  function fetch[range R: endpoint](target: T, path: Scope.PathIn[R]) -> Unit\nend trait\n",
            "trait Fetch[T]\n  function fetch[range R: path](target: T, path: Scope.PathIn[R]) -> Unit\nend trait\n",
        ),
        (
            "impl method",
            "trait Fetch[T]\n  function fetch[range R: endpoint](target: T, path: Scope.PathIn[R]) -> Unit\nend trait\nimplement Fetch[Integer]\n  function fetch[range R: endpoint](target: Integer, path: Scope.PathIn[R]) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function\n",
            "trait Fetch[T]\n  function fetch[range R: path](target: T, path: Scope.PathIn[R]) -> Unit\nend trait\nimplement Fetch[Integer]\n  function fetch[range R: path](target: Integer, path: Scope.PathIn[R]) -> Unit\n    ()\n  end function\nend implement\nfunction main() -> Unit\n  ()\nend function\n",
        ),
        (
            "effect operation",
            "effect Source\n  function fetch[range R: endpoint](path: Scope.PathIn[R]) -> Unit\nend effect\n",
            "effect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n",
        ),
        (
            "alias body",
            "type MyPath[range R: endpoint] = Scope.PathIn[R]\n",
            "type MyPath[range R: path] = Scope.PathIn[R]\n",
        ),
        (
            "body annotation",
            "function f[range R: path, range E: endpoint](q: Scope.PathIn[R]) -> Unit\n  bind p: Scope.PathIn[E] <- q\n  ()\nend function\n",
            "function f[range R: path](q: Scope.PathIn[R]) -> Unit\n  bind p: Scope.PathIn[R] <- q\n  ()\nend function\n",
        ),
    ];
    for (what, mismatched, matched) in rows {
        let source = format!("{imports}{mismatched}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0520)),
            "{what}: {diagnostics:#?}"
        );
        let source = format!("{imports}{matched}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{what}: {diagnostics:#?}"
        );
    }
}
/// 関数 `function` の本体で、名前の最後が `last` の式のノードを返す。
fn name_node_in(load: &LoadOutput, function: &str, last: &str) -> NodeId {
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(f) = &declaration.item
                && f.name.text == function
            {
                let mut found = None;
                crate::typeck::consts::visit_block(
                    f.body.as_ref().unwrap_or_else(|| panic!("本体が無い")),
                    &mut |expression| {
                        if let Expr::Name(name) = expression
                            && name.path.last().is_some_and(|name| name.text == last)
                        {
                            found = Some(name.id);
                        }
                    },
                );
                found
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {function} の本体に {last} の名前が無い"))
}
/// 関数 `function` の本体で最初に現れるラムダのノードを返す。
fn first_lambda_in(load: &LoadOutput, function: &str) -> NodeId {
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            if let Item::Fn(f) = &declaration.item
                && f.name.text == function
            {
                let mut found = None;
                crate::typeck::consts::visit_block(
                    f.body.as_ref().unwrap_or_else(|| panic!("本体が無い")),
                    &mut |expression| {
                        if let Expr::Lambda(lambda) = expression {
                            found = Some(lambda.id);
                        }
                    },
                );
                found
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("関数 {function} の本体にラムダが無い"))
}
// 関門: 型クラスのメソッドが宣言した範囲パラメータを、呼び出しの引数の
// 閉じた範囲ごとに具体化し、呼び出しの列を別々に残すことを守る。
#[test]
fn trait_method_range_parameter_is_instantiated_per_call() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nrecord Config\n  name: String\nend record\ntrait Store[T]\n  function load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]\nend trait\nimplement Store[Config]\n  function load[range R: path](target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]\n    return \"\"\n  end function\nend implement\nfunction readData(c: Config, p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n  bind _ <- Store.load(target: c, path: p)\n  ()\nend function\nfunction readTmp(c: Config, p: Scope.PathIn[\"/tmp/**\"]) -> Unit uses File.Read[\"/tmp/**\"]\n  bind _ <- Store.load(target: c, path: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let data = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/data/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let tmp = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/tmp/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![data.clone()]),
        "{:?}",
        out.call_ranges
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![tmp.clone()]),
        "{:?}",
        out.call_ranges
    );
}
// 関門: 利用者のエフェクトの操作が宣言した範囲パラメータを、呼び出しの
// 引数の閉じた範囲ごとに具体化し、呼び出しの列を別々に残すことを守る。
#[test]
fn effect_operation_range_parameter_is_instantiated_per_call() {
    let source = "import Benitoite.Unofficial.Scope\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> String\nend effect\nfunction readData(p: Scope.PathIn[\"/data/**\"]) -> Unit uses Source\n  bind _ <- fetch(path: p)\n  ()\nend function\nfunction readTmp(p: Scope.PathIn[\"/tmp/**\"]) -> Unit uses Source\n  bind _ <- fetch(path: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let data = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/data/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    let tmp = RangeIndex::fixed(Range::Path(
        PathPattern::parse("/tmp/**")
            .ok()
            .unwrap_or_else(|| panic!("path pattern")),
    ));
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![data.clone()]),
        "{:?}",
        out.call_ranges
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![tmp.clone()]),
        "{:?}",
        out.call_ranges
    );
}
// 関門: 範囲パラメータを持つメソッドを値として使う位置で、範囲を一つの
// 閉じた列に具体化し、範囲変数を値の型へ残さないことを守る。
#[test]
fn range_parameter_method_as_value_is_instantiated_at_reference() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nrecord Config\n  name: String\nend record\ntrait Store[T]\n  function load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]\nend trait\nimplement Store[Config]\n  function load[range R: path](target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]\n    return \"\"\n  end function\nend implement\nfunction apply(f: function(target: Config, path: Scope.PathIn) -> String uses File.Read, c: Config, p: Scope.PathIn) -> String uses File.Read\n  return f(target: c, path: p)\nend function\nfunction use(c: Config, p: Scope.PathIn) -> Unit uses File.Read\n  bind _ <- apply(f: Store.load, c: c, p: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let name = name_node_in(&load, "use", "load");
    let ty = out
        .expr_types
        .get(name)
        .unwrap_or_else(|| panic!("load の型が記録されていない"));
    let Ty::Fn(function) = ty else {
        panic!("load の型が関数型でない");
    };
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, index)) = function.params.get(1) else {
        panic!("path の型が Scope.PathIn でない");
    };
    assert_eq!(index, &RangeIndex::TOP);
    assert!(
        function
            .effects
            .names
            .iter()
            .any(|effect| effect
                == &EffectName::Builtin(BuiltinEffectId::FILE_READ, RangeIndex::TOP)),
        "{function:?}"
    );
    assert_eq!(
        out.call_ranges.get(name),
        Some(&vec![RangeIndex::TOP]),
        "the value reference must record its one closed range column"
    );
}
// 関門: 範囲パラメータを持つ操作を値として使う位置で、範囲を一つの
// 閉じた列に具体化し、範囲変数を値の型へ残さないことを守る。
#[test]
fn range_parameter_operation_as_value_is_instantiated_at_reference() {
    let source = "import Benitoite.Unofficial.Scope\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> String\nend effect\nfunction apply(f: function(path: Scope.PathIn) -> String uses Source, p: Scope.PathIn) -> String uses Source\n  return f(path: p)\nend function\nfunction use(p: Scope.PathIn) -> Unit uses Source\n  bind _ <- apply(f: fetch, p: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let name = name_node_in(&load, "use", "fetch");
    let ty = out
        .expr_types
        .get(name)
        .unwrap_or_else(|| panic!("fetch の型が記録されていない"));
    let Ty::Fn(function) = ty else {
        panic!("fetch の型が関数型でない");
    };
    let Some(Ty::Con(TyCon::Builtin(B::PATH_IN), _, index)) = function.params.first() else {
        panic!("path の型が Scope.PathIn でない");
    };
    assert_eq!(index, &RangeIndex::TOP);
    assert_eq!(
        out.call_ranges.get(name),
        Some(&vec![RangeIndex::TOP]),
        "the value reference must record its one closed range column"
    );
}
// 関門: 呼び出しの頭の式の中の入れ子の呼び出しの引数に置いたメソッド・操作の値も、
// 直接の頭ではないので参照の位置として一つの閉じた列（決める材料が無ければ Top）に
// 具体化し、宣言の範囲変数を呼び出し元の型へ持ち込まないことを守る。括弧で囲んだ
// 呼び出しの頭も、同じ値の位置として受理する。
#[test]
fn range_parameter_value_inside_call_head_uses_one_closed_range() {
    let prefix = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nrecord Config\n  name: String\nend record\ntrait Store[T]\n  function load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]\nend trait\nimplement Store[Config]\n  function load[range R: path](target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]\n    return \"\"\n  end function\nend implement\nfunction id[T](x: T) -> T\n  return x\nend function\n";
    let rows = [
        (
            "caller range",
            "function use[range R: path](c: Config, p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  bind _ <- id(x: Store.load)(target: c, path: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            true,
            "load",
        ),
        (
            "top caller",
            "function use(c: Config, p: Scope.PathIn) -> Unit uses File.Read\n  bind _ <- id(x: Store.load)(target: c, path: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
            "load",
        ),
        (
            "operation value",
            "effect Source\n  function get[range R: path]() -> Scope.PathIn[R]\nend effect\nfunction use() -> Unit uses Source\n  bind q <- id(x: get)()\n  bind _ <- q\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
            "get",
        ),
        (
            "parenthesized head",
            "function use(c: Config, p: Scope.PathIn) -> Unit uses File.Read\n  bind _ <- (Store.load)(target: c, path: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
            "load",
        ),
    ];
    for (what, body, rejected, last) in rows {
        let source = format!("{prefix}{body}");
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        if rejected {
            // 値が Top に具体化されるので、呼出し元の範囲 R の入力と、宣言した
            // File.Read[R] の効果に合わない。値の型に宣言の範囲変数は残らない。
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0519)),
                "{what}: {diagnostics:#?}"
            );
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0401)),
                "{what}: {diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{what}: {diagnostics:#?}"
            );
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
        // 値の位置の列は名前の式を鍵にして残り、脱糖が同じ列を読む。
        let name = name_node_in(&load, "use", last);
        assert_eq!(
            out.call_ranges.get(name),
            Some(&vec![RangeIndex::TOP]),
            "{what}"
        );
    }
}
// 関門: 利用者の操作の節の範囲パラメータを、節に固有の剛な範囲の変数として
// 節の本体の型に保ち、Top や閉じた範囲と取り違えないことを守る。
#[test]
fn clause_range_parameter_is_rigid_in_clause_body() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n";
    let accepted = format!(
        "{header}function expect[range S: path](q: Scope.PathIn[S]) -> Unit\n  ()\nend function\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      expect(q: path)\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 節の引数の範囲が Top に広がっていれば、呼び出しの列も Top になる。
    assert!(
        out.call_ranges.iter().any(|(_, ranges)| {
            ranges.len() == 1
                && ranges.first().is_some_and(|index| {
                    index
                        .clause_variable()
                        .is_some_and(|(_, index, kind)| index == 0 && kind == Kind::Path)
                })
        }),
        "{:?}",
        out.call_ranges
    );
    let rows = [
        (
            "top parameter",
            "function topExpect(q: Scope.PathIn) -> Unit\n  ()\nend function\n",
            "      topExpect(q: path)\n",
        ),
        (
            "fixed annotation",
            "",
            "      bind q: Scope.PathIn[\"/data/**\"] <- path\n",
        ),
    ];
    for (name, extra, call) in rows {
        let source = format!(
            "{header}{extra}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n{call}      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0401)),
            "{name}: {diagnostics:#?}"
        );
    }
}
// 関門: 節の本体で使う範囲のエフェクトを、ハンドラの外側では同名の Top の原子
// だけで覆えることを守る。固定の範囲は、より広い範囲でも覆わない。
#[test]
fn clause_range_effect_is_covered_only_by_top() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n";
    let handler = |uses: &str| {
        format!(
            "{header}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses {uses}\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
        )
    };
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", handler("File.Read").as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    for uses in ["File.Read[\"/**\"]", "File.Read[\"/data/**\"]"] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", handler(uses).as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{uses}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{uses}: {diagnostics:#?}"
        );
    }
}
// 関門: 範囲パラメータを持つ関数の本体の中の節で、外の関数の範囲変数と
// 節の剛な範囲の変数を区別して保つことを守る。
#[test]
fn clause_inside_range_function_keeps_both_contexts() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction expect[range S: path](q: Scope.PathIn[S]) -> Unit\n  ()\nend function\nfunction same[range A: path](x: Scope.PathIn[A], y: Scope.PathIn[A]) -> Unit\n  ()\nend function\n";
    let accepted = format!(
        "{header}function outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      expect(q: p)\n      expect(q: path)\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        out.call_ranges
            .iter()
            .any(|(_, ranges)| ranges == &vec![RangeIndex::var(0)]),
        "{:?}",
        out.call_ranges
    );
    assert!(
        out.call_ranges.iter().any(|(_, ranges)| {
            ranges.len() == 1
                && ranges
                    .first()
                    .is_some_and(|index| index.clause_variable().is_some())
        }),
        "{:?}",
        out.call_ranges
    );
    let rows = [
        (
            "outer only",
            "function outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "top only",
            "function outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: p)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
        (
            "mixed ranges",
            "function outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      same(x: path, y: p)\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
        ),
    ];
    for (name, source_body) in rows {
        let source = format!("{header}{source_body}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0519)),
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
}
// 関門: 節の resume の入力の型が操作の範囲パラメータを使い、Top の値で
// 置き換えられないことを守る。
#[test]
fn clause_resume_type_uses_operation_range_parameter() {
    let header = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R], top: Scope.PathIn) -> Scope.PathIn[R]\nend effect\n";
    let handler = |value: &str| {
        format!(
            "{header}function handled(p: Scope.PathIn[\"/data/**\"], t: Scope.PathIn) -> Scope.PathIn[\"/data/**\"] uses File.Read\n  return handle\n    fetch(path: p, top: t)\n  with\n    case fetch(path, top) ->\n      resume({value})\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
        )
    };
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", handler("path").as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", handler("top").as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
}
// 関門: 節の剛な範囲の変数が、関数型の中に残ったまま節の結果や handle の式の型へ
// 漏れる形を断ることを守る。型の単一化だけでは、関数型の引数と結果の両方に
// 同じ変数が現れると受理される。
#[test]
fn clause_range_variable_does_not_leak_into_handler_type() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction id[T](x: T) -> T\n  return x\nend function\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  bind _ <- handle\n    id(x: _)\n  with\n    case fetch(path) ->\n      lambda(x) return path end lambda\n  end handle\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}
// 関門: 節の剛な範囲の変数が、`return` の戻り値・失敗の型・節の外で作った型変数を
// 経て節の外へ漏れる形を断ることを守る。型パラメータの剛な型と同じ符号で断る。
#[test]
fn clause_range_variable_does_not_escape_the_clause() {
    let prefix = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n";
    let rows = [
        (
            "lambda return",
            C::E0401,
            Some("`Option[_]`, found `Option[Scope.PathIn[R]]`"),
            format!(
                "{prefix}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        return Option.Some(path)\n    end handle\n    return Option.None\n  end lambda\n  bind _ <- g()\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
            ),
        ),
        (
            "failure type",
            C::E0514,
            None,
            "import Benitoite.Unofficial.Failure\n".to_string()
                + &format!(
                    "{prefix}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        Failure.raise(error: path)\n    end handle\n  with\n    case Failure.raise(error) ->\n      bind _ <- File.readTextIn(path: error)\n      ()\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
                ),
        ),
        (
            "outer type variable",
            C::E0401,
            None,
            format!(
                "{prefix}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind f <- lambda(x)\n    bind _ <- x\n    ()\n  end lambda\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      f(x: path)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
            ),
        ),
        // 外の関数の範囲パラメータと節の範囲パラメータが同じ名前なら、節の操作の名前を
        // 添えて区別する（設計書 02-10「Displaying types」）。
        (
            "outer range parameter of the same name",
            C::E0401,
            Some("`Option[_]`, found `Option[Scope.PathIn[R of fetch]]`"),
            format!(
                "{prefix}function handled[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        return Option.Some(path)\n    end handle\n    return Option.None\n  end lambda\n  bind _ <- g()\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
            ),
        ),
    ];
    for (what, code, shown, source) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let reported = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == Some(code))
            .unwrap_or_else(|| panic!("{what}: {diagnostics:#?}"));
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
        // 節の範囲変数を内部の番号（`[rvar 0]`）で示さず、宣言の名前で示す。
        let text = format!("{diagnostics:?}");
        assert!(!text.contains("rvar"), "{what}: {text}");
        if let Some(shown) = shown {
            assert!(text.contains(shown), "{what}: {text}");
        }
        if code == C::E0401 {
            // 節の範囲パラメータを外へ出したことを、節と操作の名前を添えて示す。
            // 型パラメータの剛な型の逃げ出しと同じ形の注記にする。
            assert!(
                reported.notes.iter().any(|note| note
                    == "`R` is a range parameter of the operation `fetch`; a value of this type cannot leave the clause"),
                "{what}: {reported:#?}"
            );
        } else {
            // 失敗の型の逃げ出しも、範囲パラメータの名前と節を示し、節の中で捕える
            // 修正案を出す（失敗の型どうしの食い違いの文にしない）。
            assert_clause_failure_escape(reported, "range", "R", "Scope.PathIn[R]");
        }
    }
}
// 節が束縛したパラメータを含む失敗の型の E0514 が、主文・注記・節の位置・修正案で
// そのパラメータの名前を示すことを確かめる。値を埋め損ねた型板（`{param}` など）も
// 残さない。
fn assert_clause_failure_escape(
    reported: &crate::diag::Diagnostic,
    parameter_kind: &str,
    param: &str,
    failure: &str,
) {
    assert_eq!(
        reported.message,
        format!("failure type `{failure}` cannot leave the clause of `fetch`"),
        "{reported:#?}"
    );
    assert_eq!(
        reported.notes,
        [format!(
            "`{param}` is a {parameter_kind} parameter of the operation `fetch`; a failure of this type cannot leave the clause"
        )],
        "{reported:#?}"
    );
    assert!(
        reported
            .secondary
            .iter()
            .any(|label| label.text == "the clause of `fetch`"),
        "{reported:#?}"
    );
    let helps: Vec<_> = reported
        .helps
        .iter()
        .map(|help| help.message.as_str())
        .collect();
    assert_eq!(
        helps,
        [format!(
            "handle the failure inside the clause of `fetch`, or raise a value whose type does not mention `{param}`"
        )],
        "{reported:#?}"
    );
    let text = format!("{reported:?}");
    assert!(
        !text.contains("{param}") && !text.contains("{operation}"),
        "{text}"
    );
}
// 関門: 節の剛な範囲の変数を含む失敗の型と、関数型の潜在効果の原子が、効果の
// 変数を経て節の外へ流れないことを守る。型パラメータの剛な型と同じく、既存の
// 符号（E0401・E0514）で型検査の段に断る。
#[test]
fn clause_range_variable_does_not_escape_through_the_effect_variable() {
    let range = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Failure\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        Failure.raise(error: path)\n    end handle\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let type_parameter = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Failure\neffect Source\n  function fetch[T](value: T) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind g <- lambda()\n    handle\n      fetch(value: p)\n    with\n      case fetch(value) ->\n        Failure.raise(error: value)\n    end handle\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    // 節の中で作ったラムダの潜在効果（File.Read[節の範囲の変数]）が、失敗の型・
    // 外のラムダの引数の型・外のリストの要素の型・型パラメータを経て外へ出る形。
    let header = "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Failure\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction id[T](x: T) -> T\n  return x\nend function\n";
    let tail = "\nfunction rd[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let failure_function = format!(
        "{header}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        bind h <- lambda()\n          rd(p: path)\n        end lambda\n        Failure.raise(error: h)\n    end handle\n  end lambda\n  ()\nend function{tail}"
    );
    let outer_argument = format!(
        "{header}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  bind outer <- lambda(f)\n    f()\n  end lambda\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      outer(f: lambda()\n        rd(p: path)\n      end lambda)\n      resume(())\n  end handle\nend function{tail}"
    );
    let list_element = format!(
        "{header}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  bind xs <- []\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind h <- lambda()\n        rd(p: path)\n      end lambda\n      bind ys <- [h, ..xs]\n      resume(())\n  end handle\nend function{tail}"
    );
    let type_argument = format!(
        "{header}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        bind h <- id(x: lambda()\n          rd(p: path)\n        end lambda)\n        Failure.raise(error: h)\n    end handle\n  end lambda\n  ()\nend function{tail}"
    );
    for (what, code, source) in [
        ("range parameter", C::E0514, range.to_string()),
        ("type parameter", C::E0514, type_parameter.to_string()),
        (
            "failure type containing a function's potential effect",
            C::E0401,
            failure_function,
        ),
        ("outside lambda's argument type", C::E0401, outer_argument),
        ("outside list element type", C::E0401, list_element),
        ("type argument passed through id", C::E0401, type_argument),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let reported = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == Some(code))
            .unwrap_or_else(|| panic!("{what}: {diagnostics:#?}"));
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{what}: {diagnostics:#?}"
        );
        if what == "range parameter" {
            assert_clause_failure_escape(reported, "range", "R", "Scope.PathIn[R]");
        } else if what == "type parameter" {
            assert_clause_failure_escape(reported, "type", "T", "T");
        }
        if code == C::E0401 {
            // 関数型の潜在効果の原子の逃げ出しも、節の範囲パラメータの名前を添える。
            assert!(
                reported.notes.iter().any(|note| note
                    == "`R` is a range parameter of the operation `fetch`; a value of this type cannot leave the clause"),
                "{what}: {reported:#?}"
            );
        }
    }
}
// 関門: 節の本体の効果が handle の式の効果へ流れるとき、節の剛な範囲の変数の原子を
// 外の文脈の型に残さず、同名の Top の原子へ丸めることを守る。
#[test]
fn clause_range_effect_is_widened_to_top_outside_the_clause() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction apply(g: function() -> Unit uses File.Read) -> Unit uses File.Read\n  g()\nend function\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  bind g <- lambda()\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        bind _ <- File.readTextIn(path: path)\n        resume(())\n    end handle\n  end lambda\n  apply(g: g)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let lambda = first_lambda_in(&load, "handled");
    let Some(Ty::Fn(function)) = out.expr_types.get(lambda) else {
        panic!(
            "the lambda has no function type: {:?}",
            out.expr_types.get(lambda)
        );
    };
    assert!(
        function
            .effects
            .names
            .iter()
            .any(|name| name == &EffectName::Builtin(BuiltinEffectId::FILE_READ, RangeIndex::TOP)),
        "{:?}",
        function.effects
    );
    assert!(
        function
            .effects
            .names
            .iter()
            .all(|name| name.index().clause_variable().is_none()),
        "{:?}",
        function.effects
    );
}
// 関門: 節の中で作った関数値を、節の中でだけリスト・レコードの欄・データ型の欄・
// 失敗の型・操作の型引数へ入れて使う形を受理することを守る。制約の解決中に作る
// 効果の変数は、流入先の型変数の許す節の集合を引き継ぐ（設計書 01-06
// 「Typing effect declarations and handlers (first release)」）。
#[test]
fn clause_local_function_values_are_accepted_through_containers() {
    let prefix = "import Benitoite.Trait\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Failure\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\neffect Ping\n  function ping() -> Unit\nend effect\neffect Gen\n  function give[T](value: T) -> Unit\nend effect\neffect Gen2\n  function give2[T](value: T) -> Unit\nend effect\nrecord Box[T]\n  value: T\nend record\ndata Wrap[T]\n  Wrap(T)\nend data\nfunction rd[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let forms = [
        (
            "list forEach and fold",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind hs <- [lambda()\n        rd(p: path)\n      end lambda]\n      List.forEach(xs: hs, f: lambda(value) value())\n      bind initial <- 0\n      bind _ <- List.fold(xs: hs, initial: initial, f: lambda(acc, value)\n        value()\n        return acc\n      end lambda)\n      resume(())\n  end handle\nend function",
        ),
        (
            "record field",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind b <- Box(value: lambda()\n        rd(p: path)\n      end lambda)\n      bind f <- Box.value(b)\n      f()\n      resume(())\n  end handle\nend function",
        ),
        (
            "data field and match",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind w <- Wrap(lambda()\n        rd(p: path)\n      end lambda)\n      match w with\n      case Wrap(f) -> f()\n      end match\n      resume(())\n  end handle\nend function",
        ),
        (
            "failure container in toResult",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind h <- lambda()\n        rd(p: path)\n      end lambda\n      bind _ <- Failure.toResult(body: lambda()\n        Failure.raise(error: h)\n      end lambda)\n      resume(())\n  end handle\nend function",
        ),
        (
            "trait functor map",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind opt <- Trait.Functor.map(x: Option.Some(0), f: lambda(value)\n        return lambda()\n          rd(p: path)\n        end lambda\n      end lambda)\n      match opt with\n      case Option.Some(f) -> f()\n      case Option.None -> ()\n      end match\n      resume(())\n  end handle\nend function",
        ),
        (
            "outer operation type argument",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    handle\n      fetch(path: p)\n    with\n      case fetch(path) ->\n        bind h <- lambda()\n          rd(p: path)\n        end lambda\n        give(value: h)\n        resume(())\n    end handle\n  with\n    case give(value) ->\n      resume(())\n  end handle\nend function",
        ),
        (
            "list from the nested clause",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind xs <- []\n      handle\n        ping()\n      with\n        case ping() ->\n          bind h <- lambda()\n            rd(p: path)\n          end lambda\n          bind _ <- [h, ..xs]\n          resume(())\n      end handle\n      resume(())\n  end handle\nend function",
        ),
        (
            "failure type through a list (range)",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind h <- lambda()\n        Failure.raise(error: path)\n      end lambda\n      bind hs <- [h]\n      bind _ <- Failure.toResult(body: lambda()\n        List.forEach(xs: hs, f: lambda(value) value())\n      end lambda)\n      resume(())\n  end handle\nend function",
        ),
        (
            "failure type through a list (type parameter)",
            "function handled() -> Unit\n  handle\n    give2(value: 0)\n  with\n    case give2(v) ->\n      bind h <- lambda()\n        Failure.raise(error: v)\n      end lambda\n      bind hs <- [h]\n      bind _ <- Failure.toResult(body: lambda()\n        List.forEach(xs: hs, f: lambda(value) value())\n      end lambda)\n      resume(())\n  end handle\nend function",
        ),
    ];
    for (what, body) in forms {
        let source = format!("{prefix}{body}");
        let (load, resolved, types, diagnostics) =
            check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{what}: {diagnostics:#?}"
        );
        let core = crate::ir::desugar::desugar(&load.modules, &load.asts, &resolved, &types)
            .unwrap_or_else(|error| panic!("{what}: {error:#?}"));
        let errors = crate::ir::check::check_program(&core);
        assert!(errors.is_empty(), "{what}: {errors:#?}");
    }
}
/// 表の行の期待する値。局所と構成子の項は、読み込んだソースの束縛から作る。
enum ValueRowExpected {
    Local {
        function: &'static str,
        parameter: &'static str,
    },
    Constructor {
        data: &'static str,
        variant: &'static str,
    },
    Term(Term),
    Absent,
}
/// 値の項の表の一行。
struct ValueRow {
    /// 行の名前。
    name: &'static str,
    /// 対応する Lean の定義。`S/Desugar.lean` の `Expr.valueOf?` か `S/CheckInfer.lean`。
    lean: &'static str,
    /// 束縛を置いた関数の名前。
    function: &'static str,
    expected: ValueRowExpected,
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
fn parameter_binding(
    load: &LoadOutput,
    resolved: &ResolveOutput,
    function_name: &str,
    parameter_name: &str,
) -> BindingId {
    let function = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| match &declaration.item {
            Item::Fn(function) if function.name.text == function_name => Some(function.as_ref()),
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
        .unwrap_or_else(|| panic!("関数 {function_name} が無い"));
    function
        .params
        .iter()
        .find(|parameter| parameter.name.text == parameter_name)
        .and_then(|parameter| resolved.decls.get(parameter.id).copied())
        .unwrap_or_else(|| panic!("引数 {parameter_name} が無い"))
}
fn constructor_binding(
    load: &LoadOutput,
    resolved: &ResolveOutput,
    data: &str,
    variant: &str,
) -> BindingId {
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            let Item::Data(declaration) = &declaration.item else {
                return None;
            };
            if declaration.name.text != data {
                return None;
            }
            declaration
                .variants
                .iter()
                .find(|candidate| candidate.name.text == variant)
                .and_then(|candidate| resolved.decls.get(candidate.id).copied())
        })
        .unwrap_or_else(|| panic!("構成子 {data}.{variant} が無い"))
}
/// 指定した定義と理由の義務の出力。無ければ試験の失敗にする。
fn outcome_with<'a>(out: &'a TypeckOutput, def: BindingId, kind: &ReasonKind) -> &'a RefineOutcome {
    out.refine_obligations
        .iter()
        .find(|outcome| outcome.def == def && &outcome.reason.kind == kind)
        .unwrap_or_else(|| {
            panic!(
                "義務が無い: {def:?} {kind:?}\n{:#?}",
                out.refine_obligations
            )
        })
}
/// 義務の文脈の束縛のうち、名前が `name` のものの束縛番号。
fn context_binding(outcome: &RefineOutcome, resolved: &ResolveOutput, name: &str) -> BindingId {
    outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding { binding, .. } => resolved
                .bindings
                .get(*binding)
                .filter(|candidate| candidate.name.as_str() == name)
                .map(|_| *binding),
            crate::typeck::OutCtxEntry::Arg { .. } | crate::typeck::OutCtxEntry::Fact { .. } => {
                None
            }
        })
        .unwrap_or_else(|| panic!("義務の文脈に {name} が無い: {outcome:#?}"))
}
/// 義務の文脈の束縛 `binding` の確定した型。
fn context_type(outcome: &RefineOutcome, binding: BindingId) -> &Ty {
    outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding {
                binding: candidate,
                ty,
            } if *candidate == binding => Some(ty),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Arg { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .unwrap_or_else(|| panic!("義務の文脈に束縛 {binding:?} が無い: {outcome:#?}"))
}
// 関門: 篩を導入する位置（Lean の `coerceExpr` の `E_Refine`）の義務が、元の式の値の項を
// `Expr.valueOf?` と `Val.toTerm?` と同じ形で持つことを守る。局所はその束縛を指し、
// 整数・浮動小数点・十進のリテラルは確定した型の幅で項を作り、値の式でない式は None にする。
#[test]
fn obligation_value_term_follows_lean_value_of() {
    const SOURCE: &str = "data Shape\n  Circle\n  Square\nend data\nfunction same(x: Integer) -> Integer\n  return x\nend function\nfunction rowLocal(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- x\n  ()\nend function\nfunction rowInteger() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- 1\n  ()\nend function\nfunction rowNegInteger() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- -1\n  ()\nend function\nfunction rowNegInteger8() -> Unit\n  bind y: refinement(v: Integer8) where 0 < v <- -1s8\n  ()\nend function\nfunction rowNegFloat() -> Unit\n  bind y: refinement(v: Float) where 0.0 < v <- -1.5\n  ()\nend function\nfunction rowNegDecimal() -> Unit\n  bind y: refinement(v: Decimal) where 0.0m < v <- -1.25m\n  ()\nend function\nfunction rowUnit() -> Unit\n  bind y: refinement(v: Unit) where v = () <- ()\n  ()\nend function\nfunction rowCtor() -> Unit\n  bind y: refinement(v: Shape) where Shape.isCircle(v) <- Shape.Circle\n  ()\nend function\nfunction rowParen(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- (x)\n  ()\nend function\nfunction rowBinary(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- x + 1\n  ()\nend function\nfunction rowCall(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- same(x)\n  ()\nend function\n";
    // 表の行は単位の完了条件の並びに合わせる。Lean の定義名は行ごとに書く。
    let rows = [
        ValueRow {
            name: "局所",
            lean: "Expr.valueOf? の .local",
            function: "rowLocal",
            expected: ValueRowExpected::Local {
                function: "rowLocal",
                parameter: "x",
            },
        },
        ValueRow {
            name: "整数リテラル",
            lean: "Expr.valueOf? の .literal",
            function: "rowInteger",
            expected: ValueRowExpected::Term(Term::Integer(1)),
        },
        ValueRow {
            name: "負の整数リテラル",
            lean: "Expr.valueOf? の .negInt",
            function: "rowNegInteger",
            expected: ValueRowExpected::Term(Term::Integer(-1)),
        },
        ValueRow {
            name: "Integer8 の負号",
            lean: "Expr.valueOf? の .negInteger8",
            function: "rowNegInteger8",
            expected: ValueRowExpected::Term(Term::Integer(-1)),
        },
        ValueRow {
            name: "Float の負号",
            lean: "Expr.valueOf? の .negFloat",
            function: "rowNegFloat",
            expected: ValueRowExpected::Term(Term::Float64((-1.5_f64).to_bits())),
        },
        ValueRow {
            name: "Decimal の負号",
            lean: "Expr.valueOf? の .negDecimal",
            function: "rowNegDecimal",
            expected: ValueRowExpected::Term(Term::Decimal {
                coefficient: -125,
                scale: 2,
            }),
        },
        ValueRow {
            name: "Unit",
            lean: "Expr.valueOf? の .unit",
            function: "rowUnit",
            expected: ValueRowExpected::Term(Term::Unit),
        },
        ValueRow {
            name: "引数の無い構成子",
            lean: "Expr.valueOf? の .nullCon",
            function: "rowCtor",
            expected: ValueRowExpected::Constructor {
                data: "Shape",
                variant: "Circle",
            },
        },
        ValueRow {
            name: "括弧",
            lean: "E_Paren の exprAs と coerceExpr（中の式の位置に従う）",
            function: "rowParen",
            expected: ValueRowExpected::Local {
                function: "rowParen",
                parameter: "x",
            },
        },
        ValueRow {
            name: "二項演算",
            lean: "Expr.valueOf? の既定（coerceExpr の E_Sub）",
            function: "rowBinary",
            expected: ValueRowExpected::Absent,
        },
        ValueRow {
            name: "呼び出し",
            lean: "Expr.valueOf? の既定（coerceExpr の E_Sub）",
            function: "rowCall",
            expected: ValueRowExpected::Absent,
        },
    ];
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", SOURCE)], false);
    for row in rows {
        let def = function_binding(&load, &resolved, row.function);
        let outcome = outcome_with(&out, def, &ReasonKind::BindAnnotation);
        let expected = match row.expected {
            ValueRowExpected::Local {
                function,
                parameter,
            } => Some(Term::Var(TermVar::Local(parameter_binding(
                &load, &resolved, function, parameter,
            )))),
            ValueRowExpected::Constructor { data, variant } => Some(Term::DataValue {
                constructor: ConName::declared(constructor_binding(
                    &load, &resolved, data, variant,
                )),
                fields: Vec::new(),
            }),
            ValueRowExpected::Term(term) => Some(term),
            ValueRowExpected::Absent => None,
        };
        assert_eq!(
            outcome.value, expected,
            "行 {}（Lean の {}）\n{diagnostics:#?}",
            row.name, row.lean
        );
    }
}
// 関門: Lean の E_CallDirectValues は元の値を義務へ渡す。valueOf? が失敗する
// 呼び出しの引数と、E_List の要素は従来どおり新しい値へ束縛し、値の項を渡さない。
#[test]
fn argument_obligation_value_follows_direct_value_call() {
    const SOURCE: &str = "function takes(q: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction callArgument() -> Unit\n  takes(1)\n  ()\nend function\nfunction localArgument(x: refinement(v: Integer) where 0 < v) -> Unit\n  takes(x)\nend function\nfunction one() -> refinement(v: Integer) where 0 < v\n return 1\nend function\nfunction nonvalueArgument() -> Unit\n  takes(one())\nend function\nfunction listElement(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [x]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", SOURCE)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    for (function, value) in [
        ("callArgument", Some(Term::Integer(1))),
        (
            "localArgument",
            Some(Term::Var(TermVar::Local(parameter_binding(
                &load,
                &resolved,
                "localArgument",
                "x",
            )))),
        ),
        ("nonvalueArgument", None),
    ] {
        let argument = outcome_with(
            &out,
            function_binding(&load, &resolved, function),
            &ReasonKind::CallArg { index: 1 },
        );
        assert_eq!(argument.value, value, "{function}: {diagnostics:#?}");
    }
    let element = outcome_with(
        &out,
        function_binding(&load, &resolved, "listElement"),
        &ReasonKind::ListElement,
    );
    assert_eq!(element.value, None, "{diagnostics:#?}");
}
/// 指定した定義と理由の義務の出力をすべて返す。
fn outcomes_with<'a>(
    out: &'a TypeckOutput,
    def: BindingId,
    kind: &ReasonKind,
) -> Vec<&'a RefineOutcome> {
    out.refine_obligations
        .iter()
        .filter(|outcome| outcome.def == def && &outcome.reason.kind == kind)
        .collect()
}
// 関門: ブロックの末尾と return の位置（Lean の `B_Last`・`E_ReturnTail` の `coerceExpr`）の
// 義務が、元の式の値の項を持つことを守る。束縛の注釈の表と同じく、値の式でなければ None にし、
// 局所はその束縛、整数リテラルは幅を決めた定数の項にする。
#[test]
fn value_term_at_return_and_block_tail() {
    const SOURCE: &str = "function retLocal(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  return x\nend function\nfunction retLiteral() -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction tail(c: Boolean, x: refinement(v: Integer) where 0 < v) -> Unit\n  bind y <- if c then x else x end if\n  ()\nend function\neffect Positive\n  function positive() -> refinement(v: Integer) where 0 < v\nend effect\nfunction resumed() -> Integer\n  return handle positive() with\n    case positive() -> resume(1)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", SOURCE)], false);
    let x = |function: &str| {
        Term::Var(TermVar::Local(parameter_binding(
            &load, &resolved, function, "x",
        )))
    };

    let returned = outcome_with(
        &out,
        function_binding(&load, &resolved, "retLocal"),
        &ReasonKind::Return,
    );
    assert_eq!(returned.value, Some(x("retLocal")), "{diagnostics:#?}");

    let literal = outcome_with(
        &out,
        function_binding(&load, &resolved, "retLiteral"),
        &ReasonKind::Return,
    );
    assert_eq!(literal.value, Some(Term::Integer(1)), "{diagnostics:#?}");

    let branches = outcomes_with(
        &out,
        function_binding(&load, &resolved, "tail"),
        &ReasonKind::IfBranches,
    );
    assert_eq!(branches.len(), 2, "{diagnostics:#?}");
    for branch in branches {
        assert_eq!(branch.value, Some(x("tail")), "{diagnostics:#?}");
    }

    let resumed = outcome_with(
        &out,
        function_binding(&load, &resolved, "resumed"),
        &ReasonKind::Resume,
    );
    assert_eq!(resumed.value, Some(Term::Integer(1)), "{diagnostics:#?}");
}
#[test]
fn refine_outcomes_contain_no_unbound_slots() {
    // 呼び出しの結果型が引数のスロットを参照するとき、期待型の位置の義務はその
    // 呼び出しの全引数の文脈で検査し、ほかの位置の型は閉じる（設計書 02-05「Closing call result types」）。
    // 義務の型・文脈に、同じ義務の文脈から引けない `ArgSlot` が残ると
    // `UnboundVar(ArgSlot)` になるので、自由なスロットがないことを確かめる。
    let source = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction keep(x: Integer, n: Integer) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction k(m: Integer) -> refinement(v: Integer) where v <= m\n  return m\nend function\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needNonNegative(n: refinement(v: Integer) where 0 <= v) -> Unit\n  ()\nend function\nfunction f(n: Integer, x: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction use(fn_value: function(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v, p: refinement(v: Integer) where 0 < v) -> Unit\n  bind y <- fn_value(x: p)\n  needPositive(n: y)\n  ()\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind n: Integer <- 3\n  bind direct: refinement(v: Integer) where 0 < v <- inc(p)\n  bind value <- inc(p)\n  needPositive(n: value)\n  bind pipe <- 0 |> keep(n: 3)\n  needNonNegative(n: pipe)\n  bind applied <- p |> inc\n  needPositive(n: applied)\n  f(x: k(m: n), n: n)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        !out.refine_obligations.is_empty(),
        "the sample must create refinement obligations"
    );
    for outcome in &out.refine_obligations {
        for (call, index) in super::refine_check::outcome_arg_slots(outcome) {
            assert!(
                outcome.ctx.iter().any(|entry| matches!(
                    entry,
                    crate::typeck::OutCtxEntry::Arg {
                        call: present,
                        index: present_index,
                        ..
                    } if *present == call && *present_index == index
                )),
                "the slot {call:?}.{index} is not in the context: {outcome:#?}"
            );
        }
    }
}
// 関門: 型検査の公開出力で目標型と診断を守る。従来は check の宣言がなく、
// 既存の一般的な多相呼び出しでは入力と無関係な篩の許容を検査していない。
// 本番の読み込み・推論を通し、差し込み口を増やさない。
pub(super) fn refinement_check_result_comes_from_expected_type() {
    let rows = [
        // Lean: PublicNames.checkAdmits / RefinementCheck.signature。
        (
            "alias",
            "type Pos = refinement(x: Integer) where 0 < x",
            "Pos",
            "1",
            true,
        ),
        // Lean: PublicNames.checkAdmits。入れ子の篩は基の型の一致に含める。
        (
            "list",
            "",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
            "[1]",
            true,
        ),
        // Lean: PublicNames.checkAdmits。空のリストの要素型も期待から決まる。
        (
            "empty list",
            "",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
            "[]",
            true,
        ),
        // Lean: PublicNames.checkAdmits（p = Pred.truth）/ RefinementCheck.instantiated。
        ("bare", "", "Integer", "1", true),
        // Lean: PublicNames.checkAdmits。芯が異なる目標は truth でも一致しない。
        ("unrelated", "", "String", "1", false),
    ];
    for (label, declarations, target, value, accepted) in rows {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\n{declarations}\nfunction f() -> Result[{target}, Refinement.CheckError]\n return Refinement.check(value: {value})\nend function"
        );
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        if accepted {
            assert!(diagnostics.is_empty(), "{label}: {diagnostics:#?}");
            assert!(
                out.type_args.iter().any(|(_, a)| a.tys.get(1).is_some_and(
                    |t| matches!(t, crate::types::TypeArg::Ty(ty) if if label == "bare" {
                        *ty == crate::typeck::decls::basic(B::INTEGER)
                    } else { matches!(ty, Ty::Refined(_)) })
                )),
                "{label}"
            );
        } else {
            assert_eq!(diagnostics.len(), 1, "{label}: {diagnostics:#?}");
            assert_eq!(diagnostics[0].code, Some(C::E0401));
        }
    }
}
pub(super) fn refinement_check_widens_refined_input() {
    for (label, input, target, expression, expected) in [
        // Lean: RefinementCheck.signature / RefinementCheck.instantiated / PublicNames.checkAdmits。
        // T = Integer を選び、V_Sub.forget で Pos の値を渡す。
        (
            "different predicate",
            "Pos",
            "refinement(x: Integer) where x < 10",
            "Refinement.check(value: value)",
            None,
        ),
        // Lean: PublicNames.checkAdmits（p = Pred.truth）/ V_Sub.forget。
        (
            "bare target",
            "Pos",
            "Integer",
            "Refinement.check(value: value)",
            None,
        ),
        // Lean: RefinementCheck.signature / PublicNames.checkAdmits。関数値にも同じ T を選ぶ。
        (
            "function value",
            "Pos",
            "refinement(x: Integer) where x < 10",
            "(Refinement.check)(value: value)",
            None,
        ),
        // Lean: PublicNames.checkAdmits。篩を外しても芯が違う型は一致しない。
        (
            "unrelated core",
            "Pos",
            "String",
            "Refinement.check(value: value)",
            Some(C::E0401),
        ),
        // Lean: V_Sub / TypeArgsLe。T の内側の篩は部分型で外せる。
        (
            "forget inner refinement",
            "List[Pos]",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
            "Refinement.check(value: value)",
            None,
        ),
        // Lean: PublicNames.checkAdmits。T = List[Integer] と U の基 List[Pos] は異なる。
        // 外側の検査で内側の篩を作る型引数の組は許容されない。
        (
            "preserve inner obligation",
            "List[Integer]",
            "refinement(xs: List[Pos]) where 0 < List.length(xs)",
            "Refinement.check(value: value)",
            Some(C::E0401),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\ntype Pos = refinement(x: Integer) where 0 < x\nfunction f(value: {input}) -> Result[{target}, Refinement.CheckError]\n return {expression}\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        if expected.is_none() {
            assert!(diagnostics.is_empty(), "{label}: {diagnostics:#?}");
        } else {
            assert_eq!(diagnostics.len(), 1, "{label}: {diagnostics:#?}");
            assert_eq!(diagnostics[0].code, expected, "{label}: {diagnostics:#?}");
        }
    }
}
pub(super) fn refinement_check_needs_annotation_when_ambiguous() {
    for (label, declarations, body, expected) in [
        // Lean: RefinementCheck.signature。U が未確定なら注釈を求める。
        (
            "ambiguous",
            "",
            "bind _ <- Refinement.check(value: 1)",
            C::E0407,
        ),
        // Lean: Ty.Annotation / Pred.Sorted。注釈の誤りがあれば未確定の診断を重ねない。
        (
            "invalid annotation",
            "const limit: Integer = 5",
            "bind _: Result[refinement(x: Integer) where x < limit, Refinement.CheckError] <- Refinement.check(value: 1)",
            C::E0469,
        ),
        // Lean: Ty.Annotation / Pred.Sorted。局所の関数値には整数の sort が無い。
        // 注釈の誤りでも未確定の診断を重ねない。
        (
            "invalid local annotation",
            "",
            "bind limit <- lambda() -> Integer return 5 end lambda\nbind _: Result[refinement(x: Integer) where x < limit, Refinement.CheckError] <- Refinement.check(value: 1)",
            C::E0469,
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\n{declarations}\nfunction f() -> Unit\n {body}\n ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_eq!(diagnostics.len(), 1, "{label}: {diagnostics:#?}");
        assert_eq!(
            diagnostics[0].code,
            Some(expected),
            "{label}: {diagnostics:#?}"
        );
    }
}
pub(super) fn refinement_check_through_try_and_map_error() {
    let rows = [
        // Lean: RefinementCheck.signature / E_Try。結果の期待で U を決める。
        (
            "try",
            "function f(x: Integer) -> Result[Pos, Refinement.CheckError]\n bind y: Pos <- try Refinement.check(value: x)\n return Result.Ok(y)\nend function",
        ),
        // Lean: RefinementCheck.signature / E_PrimCall。mapError 越しの期待で U を決める。
        (
            "mapError",
            "function f(x: Integer) -> Result[Pos, String]\n return Result.mapError(r: Refinement.check(value: x), f: lambda(error) return Refinement.CheckError.expected(error))\nend function",
        ),
    ];
    for (label, body) in rows {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\ntype Pos = refinement(x: Integer) where 0 < x\n{body}"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(diagnostics.is_empty(), "{label}: {diagnostics:#?}");
    }
    // Lean: PublicNames.checkAdmits。拒否: mapError を通っても無関係な基の型は受けない。
    let (_, _, _, diagnostics) = check_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.Refinement\nfunction f() -> Result[refinement(s: String) where 0 < String.characterCount(s), String]\n return Result.mapError(r: Refinement.check(value: 1), f: lambda(error) return Refinement.CheckError.expected(error))\nend function",
        )],
        false,
    );
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
}
pub(super) fn refinement_check_rejects_unrelated_target() {
    let (_, _, _, diagnostics) = check_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.Refinement\nfunction f(x: Integer) -> Result[refinement(xs: List[Integer]) where 0 < List.length(xs), Refinement.CheckError]\n return Refinement.check(value: x)\nend function",
        )],
        false,
    );
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, Some(C::E0401));
}
#[test]
fn precise_builtin_schemes_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let option = resolved.stdlib("Benitoite.Option.Option").unwrap();
    let some = resolved.stdlib("Benitoite.Option.Some").unwrap();
    let none = resolved.stdlib("Benitoite.Option.None").unwrap();
    let length = |term| Term::Measure(Measure::ListLength, Box::new(term));
    let head = Pred::Or(
        Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
            value: var(0),
            constructor: ConName::declared(none),
        }))),
        Box::new(Pred::Eq(length(var(1)), Term::Integer(0))),
    );
    let tail = Pred::And(
        Box::new(head.clone()),
        Box::new(Pred::Or(
            Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                value: var(0),
                constructor: ConName::declared(some),
            }))),
            Box::new(Pred::Eq(
                length(Term::Field(
                    FieldRef {
                        owner: option,
                        constructor: some,
                        position: 0,
                        result: Sort::List,
                    },
                    Box::new(var(0)),
                )),
                Term::Add(Box::new(length(var(1))), Box::new(Term::Integer(-1))),
            )),
        )),
    );
    for (name, element, predicate) in [
        // Lean: StandardHeadTail.headSignature / headPredicate (.var 0) (.var 1).
        ("head", Ty::Param(0), head),
        // Lean: StandardHeadTail.tailSignature / tailPredicate / someField.
        ("tail", list_ty(Ty::Param(0)), tail),
    ] {
        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
        let expected = Scheme {
            param_names: vec!["xs".into()],
            type_params: vec![crate::types::TypeParamInfo {
                name: "T".into(),
                kind: crate::types::ParamKind::Value,
                builtin: None,
            }],
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            params: vec![list_ty(Ty::Param(0))],
            ret: refined_ty(
                Ty::Con(TyCon::Adt(option), vec![element], RangeIndex::TOP),
                "r",
                predicate,
            ),
            effects: crate::types::EffectSet::empty(),
            wrote_io_all: false,
        };
        assert_eq!(out.decl_types.get(binding), Some(&expected), "{name}");
    }
}
// append の精密な型は組込みの表でなく `.bnt` の宣言から採る（表層で書けるため。
// 表に行が無いことは builtins::table の試験が確かめる）。標準の実宣言を型検査した
// Scheme が Lean の署名と構造で一致することを確かめる。
#[test]
fn list_append_signature_matches_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let length = |term| Term::Measure(Measure::ListLength, Box::new(term));
    // Lean: StandardHeadTail.appendSignature / appendPredicate (.var 0) (.var 2)。
    // 結果が 0、後ろの引数 x が 1、前の引数 xs が 2 である。
    let predicate = Pred::Eq(
        length(var(0)),
        Term::Add(Box::new(length(var(2))), Box::new(Term::Integer(1))),
    );
    let binding = resolved.stdlib("Benitoite.List.append").unwrap();
    let expected = Scheme {
        param_names: vec!["xs".into(), "x".into()],
        type_params: vec![crate::types::TypeParamInfo {
            name: "T".into(),
            kind: crate::types::ParamKind::Value,
            builtin: None,
        }],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        // Lean: appendSignature の引数 [.list (.tvar 0), .tvar 0]。
        params: vec![list_ty(Ty::Param(0)), Ty::Param(0)],
        // Lean: appendSignature の結果 .refined (.list (.tvar 0)) (appendPredicate ...)。
        ret: refined_ty(list_ty(Ty::Param(0)), "r", predicate),
        effects: crate::types::EffectSet::empty(),
        wrote_io_all: false,
    };
    assert_eq!(out.decl_types.get(binding), Some(&expected));
}
#[test]
fn list_length_relation_signatures_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let length = |index| Term::Measure(Measure::ListLength, Box::new(var(index)));
    let result_true = Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: var(0),
        right: Term::Boolean(true),
    };
    let empty = Pred::Eq(length(1), Term::Integer(0));
    for (name, names, params, base, predicate) in [
        // Lean: StandardListLengthRelations.isEmptySignature / isEmptyPredicate / predicateIff。
        (
            "isEmpty",
            vec!["xs"],
            vec![list_ty(Ty::Param(0))],
            boolean_ty(),
            Pred::Or(
                Box::new(Pred::And(
                    Box::new(result_true.clone()),
                    Box::new(empty.clone()),
                )),
                Box::new(Pred::And(
                    Box::new(Pred::Not(Box::new(result_true))),
                    Box::new(Pred::Not(Box::new(empty))),
                )),
            ),
        ),
        // Lean: StandardListLengthRelations.prependSignature / prependPredicate (.var 0) (.var 2)。
        (
            "prepend",
            vec!["xs", "x"],
            vec![list_ty(Ty::Param(0)), Ty::Param(0)],
            list_ty(Ty::Param(0)),
            Pred::Eq(
                length(0),
                Term::Add(Box::new(length(2)), Box::new(Term::Integer(1))),
            ),
        ),
        // Lean: StandardListLengthRelations.concatenateSignature / concatenatePredicate。
        (
            "concatenate",
            vec!["xs", "ys"],
            vec![list_ty(Ty::Param(0)), list_ty(Ty::Param(0))],
            list_ty(Ty::Param(0)),
            Pred::Eq(
                length(0),
                Term::Add(Box::new(length(2)), Box::new(length(1))),
            ),
        ),
        // Lean: StandardListLengthRelations.reverseSignature / reversePredicate (.var 0) (.var 1)。
        (
            "reverse",
            vec!["xs"],
            vec![list_ty(Ty::Param(0))],
            list_ty(Ty::Param(0)),
            Pred::Eq(length(0), length(1)),
        ),
    ] {
        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
        let expected = Scheme {
            param_names: names.into_iter().map(String::from).collect(),
            type_params: vec![crate::types::TypeParamInfo {
                name: "T".into(),
                kind: crate::types::ParamKind::Value,
                builtin: None,
            }],
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            params,
            ret: refined_ty(base, "r", predicate),
            effects: crate::types::EffectSet::empty(),
            wrote_io_all: false,
        };
        assert_eq!(out.decl_types.get(binding), Some(&expected), "{name}");
    }
}
#[test]
fn list_map_filter_signatures_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_list_map_filter_signatures_match_lean(&resolved, &out);
}
fn assert_list_map_filter_signatures_match_lean(resolved: &ResolveOutput, out: &TypeckOutput) {
    let length = |index| Term::Measure(Measure::ListLength, Box::new(var(index)));
    // Lean: StandardModelPreciseList の relation filter。map は等号、filter は ≤ である。
    let relation = |filter: bool, left: Term, right: Term| {
        if filter {
            Pred::Le(left, right)
        } else {
            Pred::Eq(left, right)
        }
    };
    let value_param = |name: &str| crate::types::TypeParamInfo {
        name: name.into(),
        kind: crate::types::ParamKind::Value,
        builtin: None,
    };
    // Lean: Eff.row 0。署名の効果は行変数 E だけで、Fail と並ぶ行の条件を持たない。
    let row = crate::types::EffectSet {
        failures: vec![],
        names: vec![],
        vars: vec![crate::types::EffVar(0)],
    };
    let map = resolved.stdlib("Benitoite.List.map").unwrap();
    let list_module = resolved.bindings.get(map).unwrap().module;
    // mapFrom・filterFrom は非公開なので索引に無い。同じモジュールの束縛から引く。
    let binding = |name: &str| {
        resolved
            .bindings
            .iter()
            .find_map(|(id, b)| {
                (b.module == list_module && b.name == name && b.kind == BindingKind::Fn)
                    .then_some(id)
            })
            .unwrap()
    };
    for filter in [false, true] {
        // Lean: params filter（map は T・U の二つ、filter は T だけ）と output filter。
        let (type_params, output) = if filter {
            (vec![value_param("T")], Ty::Param(0))
        } else {
            (vec![value_param("T"), value_param("U")], Ty::Param(1))
        };
        // Lean: callback filter = .fn ["value"] [.tvar 0] (Boolean か .tvar 1) (Eff.row 0)。
        let callback = Ty::Fn(Box::new(crate::types::FnTy {
            param_names: vec!["value".into()],
            params: vec![Ty::Param(0)],
            ret: if filter {
                Ty::Con(TyCon::Builtin(B::BOOLEAN), vec![], RangeIndex::TOP)
            } else {
                Ty::Param(1)
            },
            effects: row.clone(),
        }));
        let callback_name = if filter { "p" } else { "f" };
        let scheme = |param_names: Vec<&str>, params: Vec<Ty>, ret: Ty| Scheme {
            param_names: param_names.into_iter().map(String::from).collect(),
            type_params: type_params.clone(),
            effect_params: vec!["E".into()],
            no_fail: vec![],
            class_constraints: vec![],
            params,
            ret,
            effects: row.clone(),
            wrote_io_all: false,
        };
        // Lean: publicTel filter（b103・b104）。結果が 0、f が 1、xs が 2 である。
        let public = scheme(
            vec!["xs", callback_name],
            vec![list_ty(Ty::Param(0)), callback.clone()],
            refined_ty(
                list_ty(output.clone()),
                "r",
                relation(filter, length(0), length(2)),
            ),
        );
        // Lean: fromTel filter（b101・b102）。n の篩は自身が 0、xs が 2 の `k = L(xs)`、
        // i の篩は自身が 0、n が 1 の `k <= n`、acc の篩は自身が 0、i が 1 の
        // invariant filter (.var 0) (.var 1)、結果は自身が 0、xs が 5 である。
        let from = scheme(
            vec!["xs", callback_name, "n", "i", "acc"],
            vec![
                list_ty(Ty::Param(0)),
                callback.clone(),
                refined_ty(integer_ty(), "k", Pred::Eq(var(0), length(2))),
                refined_ty(integer_ty(), "k", Pred::Le(var(0), var(1))),
                refined_ty(
                    list_ty(output.clone()),
                    "a",
                    relation(filter, length(0), var(1)),
                ),
            ],
            refined_ty(
                list_ty(output.clone()),
                "r",
                relation(filter, length(0), length(5)),
            ),
        );
        let (public_name, from_name) = if filter {
            ("filter", "filterFrom")
        } else {
            ("map", "mapFrom")
        };
        assert_eq!(
            out.decl_types.get(binding(public_name)),
            Some(&public),
            "{public_name}"
        );
        assert_eq!(
            out.decl_types.get(binding(from_name)),
            Some(&from),
            "{from_name}"
        );
    }
}
// 関門: 篩を持ちうる結果の呼び出しは、期待型の位置の流れを解決の後へ回す。その場合も
// 結果型の芯を先に行き先へ合わせ、callback の中の誤りを callback の中で報告する
// （設計書 02-05「Constraint solving」の手順 1、02-05「Error reporting and continuing checking」）。行の受理と拒否は、
// 芯を先に合わせない場合と同じである（位置だけを確かめる行と、判断の対照の行）。
#[test]
fn refined_result_calls_keep_argument_position_diagnostics() {
    let mymap = |result: &str| {
        format!(
            "function mymap[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where {result} uses E\n  return List.map(xs: xs, f: f)\nend function\n"
        )
    };
    let lambda = "lambda(value) return value + 1 end lambda";
    for (label, source, expected) in [
        // 標準の精密な List.map を return の位置で使う。
        (
            "List.map return",
            format!("function j(xs: List[Integer]) -> List[String]\n  return List.map(xs: xs, f: {lambda})\nend function\n"),
            Some("value + 1"),
        ),
        // 束縛の注釈の位置も同じ期待型の位置である。
        (
            "List.map annotation",
            format!("function k(xs: List[Integer]) -> Unit\n  bind ys: List[String] <- List.map(xs: xs, f: {lambda})\n  ()\nend function\n"),
            Some("value + 1"),
        ),
        // 引数を読む篩と読まない篩の両方の利用者の関数。
        (
            "dependent user result",
            format!("{}function j(xs: List[Integer]) -> List[String]\n  return mymap(xs: xs, f: {lambda})\nend function\n", mymap("List.length(r) = List.length(xs)")),
            Some("value + 1"),
        ),
        (
            "plain refined user result",
            format!("{}function j(xs: List[Integer]) -> List[String]\n  return mymap(xs: xs, f: {lambda})\nend function\n", mymap("0 <= List.length(r)")),
            Some("value + 1"),
        ),
        // 対照: 型構成子が違う食い違いは、引数によらないので return の位置で報告する。
        (
            "different constructor",
            format!("function j(xs: List[Integer]) -> Option[String]\n  return List.map(xs: xs, f: {lambda})\nend function\n"),
            Some("List.map("),
        ),
        // 対照: 正しい callback は受理する。
        (
            "matching callback",
            "function j(xs: List[Integer]) -> List[String]\n  return List.map(xs: xs, f: lambda(value) return Integer.toString(value) end lambda)\nend function\n".to_string(),
            None,
        ),
        // 対照: 行き先が不変の位置に篩を持たない Reference でも、結果の篩を落として受理しない。
        (
            "invariant reference",
            "import Benitoite.Reference\nfunction make(n: refinement(v: Integer) where 0 < v) -> Reference[refinement(v: Integer) where 0 < v] uses State\n  return Reference.new(value: n)\nend function\nfunction j() -> Reference[Integer] uses State\n  return make(n: 1)\nend function\n".to_string(),
            Some("make(n: 1)"),
        ),
    ] {
        let (load, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        let positions: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .map(|diagnostic| {
                let span = diagnostic.primary.as_ref().unwrap().span;
                let position = load.sources.get(span.file).unwrap().line_col(span.start);
                (diagnostic.code, position.line, position.column)
            })
            .collect();
        // 期待の位置は、指すべき字面の最初の出現の開始である（lambda の中の誤りなら
        // `value + 1`、return の位置なら返す式）。
        let expected: Vec<_> = expected
            .map(|needle| {
                let offset = source.find(needle).unwrap();
                let line = source[..offset].matches('\n').count() + 1;
                let column = offset - source[..offset].rfind('\n').map_or(0, |i| i + 1) + 1;
                (
                    Some(C::E0401),
                    u32::try_from(line).unwrap(),
                    u32::try_from(column).unwrap(),
                )
            })
            .into_iter()
            .collect();
        assert_eq!(positions, expected, "{label}: {diagnostics:#?}");
    }
}
#[test]
fn user_option_testers_in_refinements_remain_rejected() {
    for signature in [
        // Lean: PredicateEnv.standard。利用者の判定は公開の述語表に無い。
        "function f(o: refinement(v: Option[Integer]) where Option.isNone(v)) -> Unit",
        // Lean: PredicateEnv.standard / dependentFn。逆変の引数の位置にも開けない。
        "function f(k: function(o: refinement(v: Option[Integer]) where Option.isNone(v)) -> Unit) -> Unit",
    ] {
        let source = format!("{signature}\n  ()\nend function");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_eq!(diagnostics.len(), 1, "{source}: {diagnostics:#?}");
        assert_eq!(
            diagnostics[0].code,
            Some(C::E0469),
            "{source}: {diagnostics:#?}"
        );
    }
}
#[test]
fn precise_builtin_non_value_argument_facts_match_lean() {
    for (label, argument, setup, accepted) in [
        // Lean: CheckInfer.closeCallResult / CheckOuterValues.Slot.retainable。
        // 値でない式の引数スロットを参照する層は、呼び出しの外では残らない。
        ("non-value", "identity(xs: xs)", "", false),
        // Lean: 同定義。局所の変数なら元の値の長さに置き換えられる。
        ("local", "ys", "bind ys <- identity(xs: xs)", true),
    ] {
        let source = format!(
            r#"
function identity(xs: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs)
  return xs
end function
function empty(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> Unit
  ()
end function
function f(xs: List[Integer]) -> Unit
  {setup}
  bind o <- List.head(xs: {argument})
  match o with
    case Option.None -> empty(xs: xs)
    case Option.Some(_) -> ()
  end match
end function
"#
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        if accepted {
            assert!(diagnostics.is_empty(), "{label}: {diagnostics:#?}");
        } else {
            assert_eq!(diagnostics.len(), 1, "{label}: {diagnostics:#?}");
            assert_eq!(
                diagnostics[0].code,
                Some(C::E0474),
                "{label}: {diagnostics:#?}"
            );
        }
    }
}
#[test]
fn precise_builtin_inconsistent_declarations_are_internal_errors() {
    for name in ["Benitoite.List.head", "Benitoite.List.tail"] {
        let (load, mut resolved, _) = resolve_files(&[("main.bnt", "")]);
        let target = resolved.stdlib(name).unwrap();
        let other_name = if name.ends_with("head") {
            "Benitoite.List.tail"
        } else {
            "Benitoite.List.head"
        };
        let other = resolved.stdlib(other_name).unwrap();
        // 名前解決後の境界で、別の宣言の組込み番号を指す不整合を与える。
        // head と tail の基の違いを隠して通常の型へ戻してはならない。
        let wrong = resolved.bindings.get(other).unwrap().kind;
        let mut definition = resolved.bindings.get(target).unwrap().clone();
        definition.kind = wrong;
        resolved.bindings.insert(target, definition);
        let (_, diagnostics) =
            crate::typeck::typecheck(&load.modules, &load.asts, &load.sources, &resolved, false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.kind == crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
    for missing in [
        "Benitoite.Option.Option",
        "Benitoite.Option.Some",
        "Benitoite.Option.None",
    ] {
        let (load, mut resolved, _) = resolve_files(&[("main.bnt", "")]);
        resolved.stdlib_names.remove(missing);
        assert!(crate::builtin_catalog::table::StandardNames::from_resolved(&resolved).is_none());
        let (_, diagnostics) =
            crate::typeck::typecheck(&load.modules, &load.asts, &load.sources, &resolved, false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.kind == crate::diag::ReportKind::Internal),
            "{missing}: {diagnostics:#?}"
        );
    }
}
#[test]
fn precise_builtin_constructor_facts_are_used() {
    for (name, some_case, predicate, accepted) in [
        // Lean: StandardHeadTail.headPredicate。None の枝から入力が空だと分かる。
        ("head", "()", "List.length(v) = 0", true),
        // Lean: 同定義。None は長さ1を保証しない。
        ("head", "()", "List.length(v) = 1", false),
        // Lean: StandardHeadTail.tailPredicate / someField。Some の欄の長さは入力より1小さい。
        (
            "tail",
            "remaining(xs: xs, ys: ys)",
            "List.length(v) = 0",
            true,
        ),
        // Lean: 同定義。Some の欄は入力と同じ長さではない。
        ("tail", "wrong(xs: xs, ys: ys)", "List.length(v) = 0", false),
    ] {
        let source = format!(
            r#"
function empty(xs: refinement(v: List[Integer]) where {predicate}) -> Unit
  ()
end function
function remaining(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs) - 1) -> Unit
  ()
end function
function wrong(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Unit
  ()
end function
function f(xs: List[Integer]) -> Unit
  bind o <- List.{name}(xs: xs)
  match o with
    case Option.None -> empty(xs: xs)
    case Option.Some(ys) -> {some_case}
  end match
end function
"#
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        if accepted {
            assert!(diagnostics.is_empty(), "{name}: {diagnostics:#?}");
        } else {
            assert_eq!(diagnostics.len(), 1, "{name}: {diagnostics:#?}");
            assert_eq!(
                diagnostics[0].code,
                Some(C::E0474),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}
#[test]
fn precise_builtin_empty_tail_through_map_preserves_inference() {
    for (label, setup, argument) in [
        // Lean: StandardHeadTail.tailSignature の tvar 0 は任意の値の型。
        ("inferred element", "", "[]"),
        // Lean: 同じ依存列を Integer で具体化しても長さの述語は同じ。
        ("annotated element", "bind xs: List[Integer] <- []", "xs"),
    ] {
        let source = format!(
            "function main() -> Unit\n  {setup}\n  bind _ <- Option.map(o: List.tail(xs: {argument}), f: lambda(value) return List.length(xs: value) end lambda)\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], true);
        assert!(diagnostics.is_empty(), "{label}: {diagnostics:#?}");
    }
    // Lean: E_CallDirect / Ty.LeQ.refine。型引数の具体化でも長さの義務は残る。
    let source = "function need(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind _ <- Option.map(o: List.tail(xs: []), f: lambda(value) need(xs: value) end lambda)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], true);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, Some(C::E0474), "{diagnostics:#?}");
}
#[test]
fn precise_builtin_generic_refined_arguments_preserve_inference() {
    let declarations = r#"
function identity[T](x: T) -> T
  return x
end function
function wrap[T](xs: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs)
  return xs
end function
function count[T](xs: List[T]) -> Integer
  return List.length(xs: xs)
end function
function need(xs: refinement(r: List[Integer]) where 0 < List.length(r)) -> Unit
  ()
end function
"#;
    let mut failures = Vec::new();
    for (label, body, expected) in [
        // Lean: StandardHeadTail.tailSignature / headSignature、Ty.LeQ.refl。
        (
            "builtin identity",
            "bind a <- identity(x: List.tail(xs: []))\nbind b <- identity(x: List.head(xs: []))",
            None,
        ),
        // Lean: CheckFormation.instTel / Ty.LeQ.refl。利用者の依存する結果も同じ型引数で具体化する。
        ("wrap identity", "bind a <- identity(x: wrap(xs: []))", None),
        // Lean: Ty.LeQ.data / TypeArgsLe.covariant_cons / forget。構成子の型引数の篩も通常の変性で比べる。
        (
            "wrap map",
            "bind a <- Option.map(o: Option.Some(wrap(xs: [])), f: lambda(value) return List.length(xs: value) end lambda)",
            None,
        ),
        // Lean: Ty.LeQ.forget。同じ基の型へ忘れる義務は要素型によらない。
        (
            "wrap generic argument",
            "bind a <- count(xs: wrap(xs: []))",
            None,
        ),
        // Lean: Ty.LeQ.introduce / refine。反射や forget でない正の長さの要求は受理しない。
        (
            "reject identity",
            "need(xs: identity(x: wrap(xs: [])))",
            Some(C::E0474),
        ),
        // Lean: 同定義。総称の値を通しても callback の未証明の篩は受理しない。
        (
            "reject map",
            "bind a <- Option.map(o: Option.Some(wrap(xs: [])), f: lambda(value) need(xs: value) end lambda)",
            Some(C::E0474),
        ),
    ] {
        let source = format!("{declarations}\nfunction main() -> Unit\n{body}\nend function");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], true);
        let matches = if let Some(code) = expected {
            diagnostics.len() == 1 && diagnostics[0].code == Some(code)
        } else {
            diagnostics.is_empty()
        };
        if !matches {
            failures.push(format!("{label}: {diagnostics:#?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn float_classification_results_follow_lean_rows() {
    let rows = [
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isFinite", Some("Finite")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isInfinite", Some("infinite")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isPositiveInfinity", Some("PositiveInfinity")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isNegativeInfinity", Some("NegativeInfinity")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isPositiveZero", Some("PositiveZero")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float", "isNegativeZero", Some("NegativeZero")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isFinite", Some("Finite")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isInfinite", Some("infinite")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isPositiveInfinity", Some("PositiveInfinity")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isNegativeInfinity", Some("NegativeInfinity")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isPositiveZero", Some("PositiveZero")),
        // Lean: PredicateCalls.apiOfName / Entry.result / FloatTest.predicate.
        ("Float32", "isNegativeZero", Some("NegativeZero")),
        // Lean: PredicateCalls.apiOfName に isNaN の行は無い。
        ("Float", "isNaN", None),
        // Lean: PredicateCalls.apiOfName に isNaN の行は無い。
        ("Float32", "isNaN", None),
    ];
    for (index, (module, name, class)) in rows.into_iter().enumerate() {
        let argument = format!("classificationValue{index}");
        let expression = format!("{module}.{name}({argument})");
        let source = format!(
            "function f({argument}: {module}) -> Boolean\n return {expression}\nend function"
        );
        let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{expression}: {diagnostics:#?}"
        );
        let start = source.find(&expression).unwrap();
        let node = expression_at(&load, start, start + expression.len());
        let actual = out.expr_types.get(node).unwrap();
        let Some(class) = class else {
            assert_eq!(actual, &boolean_ty(), "{expression}");
            continue;
        };
        // 全ての引数が値の直接の呼び出しは、引数を束縛し直さず元の値で結果の篩を
        // 具体化する（Lean: Rules.E_CallDirectValues。設計書 02-05「Destination-driven type arguments and element types」）。
        let value = Term::Var(TermVar::Local(parameter_binding(
            &load, &resolved, "f", &argument,
        )));
        let width = if module == "Float" {
            FloatWidth::Binary64
        } else {
            FloatWidth::Binary32
        };
        let atom = |class| Pred::FloatClass {
            width: width.clone(),
            class,
            value: value.clone(),
        };
        let predicate = match class {
            "Finite" => atom(FloatClass::Finite),
            "PositiveInfinity" => atom(FloatClass::PositiveInfinity),
            "NegativeInfinity" => atom(FloatClass::NegativeInfinity),
            "PositiveZero" => atom(FloatClass::PositiveZero),
            "NegativeZero" => atom(FloatClass::NegativeZero),
            "infinite" => Pred::Or(
                Box::new(atom(FloatClass::PositiveInfinity)),
                Box::new(atom(FloatClass::NegativeInfinity)),
            ),
            _ => panic!("unknown expected class"),
        };
        let is_true = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: var(0),
            right: Term::Boolean(true),
        };
        let expected = refined_ty(
            boolean_ty(),
            "r",
            Pred::Or(
                Box::new(Pred::And(
                    Box::new(is_true.clone()),
                    Box::new(predicate.clone()),
                )),
                Box::new(Pred::And(
                    Box::new(Pred::Not(Box::new(is_true))),
                    Box::new(Pred::Not(Box::new(predicate))),
                )),
            ),
        );
        assert_eq!(actual, &expected, "{expression}");
        // Lean: Entry.result が呼び出しを精密にしても API.signature は Boolean。
        let declaration = resolved
            .stdlib_names
            .get(&format!("Benitoite.{module}.{name}"))
            .unwrap();
        assert_eq!(out.decl_types.get(*declaration).unwrap().ret, boolean_ty());
    }
    // Lean: PredicateCalls.resolvedCall は valueOf? と toTerm? の成功を要求する。
    for expression in ["Float.isFinite(Float.absolute(x))", "Float.isFinite(-x)"] {
        let source = format!("function f(x: Float) -> Boolean\n return {expression}\nend function");
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{diagnostics:#?}"
        );
        let start = source.find(expression).unwrap();
        assert_eq!(
            out.expr_types
                .get(expression_at(&load, start, start + expression.len())),
            Some(&boolean_ty())
        );
    }
    // Lean: E_CallDirect / API.inputs は異なる引数の sort を拒否する。
    let (_, _, _, diagnostics) = check_files(
        &[(
            "main.bnt",
            "function f() -> Boolean\n return Float.isFinite(\"bad\")\nend function",
        )],
        false,
    );
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
}
// 標準の実宣言を型検査した出力で、等号の向きと fromList の上限を守る。
#[test]
fn map_set_list_conversions_match_lean() {
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let rows = [
        // StandardCollectionPrecision.signature _ true true / predicate。
        (
            "Map",
            "fromList",
            Pred::Le(
                Term::Measure(Measure::MapSize, Box::new(var(0))),
                Term::Measure(Measure::ListLength, Box::new(var(1))),
            ),
        ),
        // StandardCollectionPrecision.signature _ true false / predicate。
        (
            "Map",
            "toList",
            Pred::Eq(
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                Term::Measure(Measure::MapSize, Box::new(var(1))),
            ),
        ),
        // StandardCollectionPrecision.signature _ false true / predicate。
        (
            "Set",
            "fromList",
            Pred::Le(
                Term::Measure(Measure::SetSize, Box::new(var(0))),
                Term::Measure(Measure::ListLength, Box::new(var(1))),
            ),
        ),
        // StandardCollectionPrecision.signature _ false false / predicate。
        (
            "Set",
            "toList",
            Pred::Eq(
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                Term::Measure(Measure::SetSize, Box::new(var(1))),
            ),
        ),
    ];
    for (module_name, function_name, expected) in rows {
        let builtin = format!("{module_name}.{function_name}");
        let function = load
            .asts
            .iter()
            .flat_map(|ast| &ast.decls)
            .find_map(|declaration| {
                let Item::Fn(function) = &declaration.item else {
                    return None;
                };
                declaration
                    .attrs
                    .iter()
                    .any(|attribute| {
                        attribute.name.text == "builtin"
                            && attribute.args.iter().any(|arg| arg.value == builtin)
                    })
                    .then_some(function)
            })
            .expect("standard function");
        let binding = resolved.decls.get(function.id).expect("resolved function");
        let scheme = out.decl_types.get(*binding).expect("standard signature");
        let Ty::Refined(result) = &scheme.ret else {
            panic!("{module_name}.{function_name}: missing result refinement");
        };
        assert_eq!(result.pred(), &expected, "{module_name}.{function_name}");
    }
}
// 型引数の選択は Lean へ渡す TypeArgs に現れ、元の値への義務は残る。
#[test]
fn inferred_type_arguments_follow_result_variance() {
    enum ArgumentShape {
        Base,
        Refined,
        Nested,
        FailureBase,
        FailureRefined,
    }
    let rows = [
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-reference-inline",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-reference-local",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind s <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-reference-annotation",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r: Reference[Set[Integer]] <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-value-annotation",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind s: Set[Integer] <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-map-reference",
            r###"import Benitoite.Reference
function use(pairs: List[Pair[String, Integer]]) -> Unit uses State
  bind r <- Reference.new(value: Map.fromList(pairs: pairs))
  Reference.set(reference: r, value: Map.empty())
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-map-key",
            r###"function need(m: Map[List[Pair[String, Integer]], Integer]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind nested <- Map.fromList([Pair(Map.toList(m: m), 1)])
  need(m: nested)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-map-key-local",
            r###"function need(m: Map[List[Pair[String, Integer]], Integer]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind key <- Map.toList(m: m)
  bind nested <- Map.fromList([Pair(key, 1)])
  need(m: nested)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-element",
            r###"function need(s: Set[List[Pair[String, Integer]]]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind nested <- Set.fromList([Map.toList(m: m)])
  need(s: nested)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-set-element-local",
            r###"function need(s: Set[List[Pair[String, Integer]]]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind key <- Map.toList(m: m)
  bind nested <- Set.fromList([key])
  need(s: nested)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-invariant-data",
            r###"import Benitoite.Reference
data Cell[T]
  Cell(Reference[T])
end data
function need(cell: Cell[Set[Integer]]) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit uses State
  bind cell <- Cell.Cell(Reference.new(value: Set.fromList(xs: xs)))
  need(cell: cell)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-function-argument",
            r###"function constant[T](value: T) -> function(ignored: T) -> T
  return lambda(ignored) return value end lambda
end function
function use(xs: List[Integer]) -> Unit
  bind f <- constant(value: Set.fromList(xs: xs))
  bind unused <- f(ignored: Set.empty())
  ()
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "constant",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-function-value-annotation",
            r###"function constant[T](value: T) -> function(ignored: T) -> T
  return lambda(ignored) return value end lambda
end function
function use(xs: List[Integer]) -> Unit
  bind s: Set[Integer] <- Set.fromList(xs: xs)
  bind f <- constant(value: s)
  bind unused <- f(ignored: Set.empty())
  ()
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "constant",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-polymorphic-positive",
            r###"function identity[T](value: T) -> T
  return value
end function
function use(xs: refinement(s: List[Integer]) where 0 < List.length(s)) -> refinement(s: List[Integer]) where 0 < List.length(s)
  bind ys <- identity(value: xs)
  return ys
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "identity",
            ArgumentShape::Refined,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-function-parameter-contravariance",
            r###"function need(f: function(value: Set[Integer]) -> Unit) -> Unit
  ()
end function
function narrow(value: refinement(s: Set[Integer]) where Set.size(s) = 1) -> Unit
  ()
end function
function use() -> Unit
  need(f: narrow)
end function
function main() -> Unit
  ()
end function
"###,
            Some(C::E0474),
            "",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "actual-explicit-refined-reference",
            r###"import Benitoite.Reference
function use(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State
  Reference.set(reference: r, value: 0)
end function
function main() -> Unit
  ()
end function
"###,
            Some(C::E0401),
            "",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "p3-no-expected-fact",
            r###"function need(value: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function identity[T](value: T) -> T
  return value
end function
function use(n: Integer) -> Unit
  need(value: identity(value: n))
end function
function main() -> Unit
  ()
end function
"###,
            Some(C::E0474),
            "",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "fixed annotation still chooses refinement",
            r###"import Benitoite.Reference
function use(s: refinement(v: Set[Integer]) where Set.size(v) = 1) -> Unit uses State
  bind r: Reference[refinement(v: Set[Integer]) where Set.size(v) = 1] <- Reference.new(value: s)
  ()
end function"###,
            None,
            "new",
            ArgumentShape::Refined,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "constructed invariant inner type is unchanged",
            r###"import Benitoite.Reference
function constant[T](value: T) -> function(ignored: T) -> T
  return lambda(ignored) return value end lambda
end function
function use(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind f <- constant(value: r)
  bind same <- f(ignored: r)
  ()
end function"###,
            None,
            "constant",
            ArgumentShape::Nested,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "source refinement remains after base type argument",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> refinement(s: Set[Integer]) where Set.size(s) <= List.length(xs) uses State
  bind s <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
  return s
end function"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "List append then replace",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: List.append(xs: xs, x: 1))
  Reference.set(reference: r, value: [])
end function"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "List map then replace",
            r###"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: List.map(xs: xs, f: lambda(value) return value end lambda))
  Reference.set(reference: r, value: [])
end function"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "Range value set element",
            r###"import Benitoite.Unofficial.Range
function need(s: Set[Integer]) -> Unit
  ()
end function
function use(c: Range.CheckedInteger) -> Unit
  need(s: Set.fromList([Range.value(c)]))
end function"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "List length contract with rejected element replacement",
            r###"function need(s: Set[Integer]) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  need(s: Set.fromList([List.length(xs)]))
end function"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "precise scalar set element",
            r###"function precise(n: Integer) -> refinement(v: Integer) where v = n
  return n
end function
function need(s: Set[Integer]) -> Unit
  ()
end function
function use(n: Integer) -> Unit
  bind value <- precise(n: n)
  bind s <- Set.fromList([value])
  need(s: s)
end function"###,
            None,
            "fromList",
            ArgumentShape::Base,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TelLe.param / TypeArgsLe.invariant_cons。
        (
            "precise list then replace",
            r###"import Benitoite.Reference
function precise(xs: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs)
  return xs
end function
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: precise(xs: xs))
  Reference.set(reference: r, value: [])
end function"###,
            None,
            "new",
            ArgumentShape::Base,
        ),
        // Lean: Reference の不変性。既存の中身から決まる T は選び直さない。
        (
            "invariant input fixes its inner argument",
            r#"import Benitoite.Reference
function keep[T](reference: Reference[T]) -> Reference[T]
  return reference
end function
function use(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind kept <- keep(reference: r)
  ()
end function"#,
            None,
            "keep",
            ArgumentShape::Refined,
        ),
        // Lean: TelLe.param。固定した callback の引数は型引数の既定で広げない。
        (
            "negative input fixes callback argument",
            r#"data Sink[T]
  Sink(function(value: T) -> Unit)
end data
function narrow(value: refinement(s: Set[Integer]) where Set.size(s) = 1) -> Unit
  ()
end function
function use() -> Unit
  bind sink <- Sink.Sink(narrow)
  ()
end function"#,
            None,
            "Sink",
            ArgumentShape::Refined,
        ),
        // Lean: E_Partial / TelLe.param。穴から作る関数の引数も生成する型に含む。
        (
            "partial call creates a negative position",
            r#"function choose[T](left: T, right: T) -> T
  return left
end function
function use(xs: List[Integer]) -> Unit
  bind f <- choose(left: Set.fromList(xs: xs), right: _)
  bind value <- f(right: Set.empty())
  ()
end function"#,
            None,
            "choose",
            ArgumentShape::Base,
        ),
        // Lean: NonEmptyPipeEntryExamples.pipeBoundDef ne の #guard
        // 「(3) 穴とパイプ T=NonEmptyList の受理」「(3) 証明書なしの受理」。
        (
            "pipe partial preserves a nonempty result before try",
            r#"import Benitoite.Unofficial.NonEmptyList
function source(xs: NonEmptyList.NonEmptyList[Integer]) -> Result[NonEmptyList.NonEmptyList[Integer], String]
  return Result.Ok(xs)
end function
function probe(xs: NonEmptyList.NonEmptyList[Integer]) -> Result[Integer, String]
  bind r <- source(xs: xs) |> Result.mapError(r: _, f: lambda(error: String) -> String return error end lambda)
  bind x <- try r or return
  return Result.Ok(NonEmptyList.head(value: x))
end function"#,
            None,
            "mapError",
            ArgumentShape::Refined,
        ),
        // Lean: NonEmptyPipeEntryExamples.pipeTryDef ne の #guard
        // 「(4) 一行の形 T=NonEmptyList の受理」「(4) 証明書なしの受理」。
        (
            "pipe partial preserves a nonempty result through try",
            r#"import Benitoite.Unofficial.NonEmptyList
function source(xs: NonEmptyList.NonEmptyList[Integer]) -> Result[NonEmptyList.NonEmptyList[Integer], String]
  return Result.Ok(xs)
end function
function probe(xs: NonEmptyList.NonEmptyList[Integer]) -> Result[Integer, String]
  bind x <- try source(xs: xs) |> Result.mapError(r: _, f: lambda(error: String) -> String return error end lambda) or return
  return Result.Ok(NonEmptyList.head(value: x))
end function"#,
            None,
            "mapError",
            ArgumentShape::Refined,
        ),
        // Lean: TelLe.param / Ty.LeQ.forget。生成する戻り値で T は負の位置にも現れる。
        // T=List のまま、slot limit を読む v<limit から既存の引数の 0<v は導けない。
        (
            "pipe partial still defaults a negative result argument",
            r#"import Benitoite.Unofficial.NonEmptyList
function constant[T](value: T) -> function(ignored: T, n: refinement(v: Integer) where 0 < v) -> T
  return lambda(ignored, n) return value end lambda
end function
function need(limit: Integer, f: function(ignored: List[Integer], n: refinement(v: Integer) where v < limit) -> List[Integer]) -> Unit
  ()
end function
function probe(xs: NonEmptyList.NonEmptyList[Integer], limit: Integer) -> Unit
  bind f <- xs |> constant(value: _)
  need(limit: limit, f: f)
end function"#,
            Some(C::E0474),
            "constant",
            ArgumentShape::Base,
        ),
        // Lean: E_Partial / TelLe.param / TypeArgsLe.invariant_cons。
        // Reference に保存した関数は外へ出る。T=List で別の値を渡せても、その結果は非空でない。
        (
            "partial stored in reference still defaults its argument",
            r#"import Benitoite.Reference
import Benitoite.Unofficial.NonEmptyList
function choose[T](left: T, right: T) -> T
  return left
end function
function probe(xs: NonEmptyList.NonEmptyList[Integer]) -> Integer uses State
  bind stored <- choose(left: xs, right: _) |> Reference.new(value: _)
  bind f <- Reference.get(reference: stored)
  bind value <- f(right: [])
  return NonEmptyList.head(value: value)
end function"#,
            Some(C::E0474),
            "choose",
            ArgumentShape::Base,
        ),
        // Lean: TypeArgsLe.contravariant_cons / TelLe.param。負を二度通る位置は正である。
        (
            "declared contravariance composes with function argument",
            r#"data Consumer[T]
  Consumer(function(value: T) -> Unit)
end data
function pack[T](seed: T) -> Consumer[function(argument: T) -> Unit]
  return Consumer.Consumer(lambda(value: function(argument: T) -> Unit) -> Unit return () end lambda)
end function
function use(xs: List[Integer]) -> Unit
  bind packed <- pack(seed: Set.fromList(xs: xs))
  ()
end function"#,
            None,
            "pack",
            ArgumentShape::Refined,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (accepts raiseIntegerMaterial) (a)。
        // 効果に現れる E も不変であり、未固定の頂上だけを基の型に既定化する。
        (
            "failure effect defaults its inferred type argument",
            r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) -> Failure.raise(String.characterCount(error))
  end handle
end function"#,
            None,
            "raise",
            ArgumentShape::FailureBase,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (accepts (closedMaterial threeTy threeTy)) (f)。
        (
            "failure effect preserves an explicitly fixed type argument",
            r#"import Benitoite.Unofficial.Failure
import Benitoite.Reference
function raiseStored[E](reference: Reference[E]) -> Integer uses Failure.Fail[E], State
  return Failure.raise(Reference.get(reference))
end function
function translated(saved: Reference[refinement(r: Integer) where r = 3]) -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3], State
  return raiseStored(reference: saved)
end function"#,
            None,
            "raiseStored",
            ArgumentShape::Refined,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial intTy threeTy)) (e)。
        (
            "failure effect does not forget an explicitly fixed type argument",
            r#"import Benitoite.Unofficial.Failure
import Benitoite.Reference
function raiseStored[E](reference: Reference[E]) -> Integer uses Failure.Fail[E], State
  return Failure.raise(Reference.get(reference))
end function
function translated(saved: Reference[refinement(r: Integer) where r = 3]) -> Integer uses Failure.Fail[Integer], State
  return raiseStored(reference: saved)
end function"#,
            Some(C::E0514),
            "raiseStored",
            ArgumentShape::Refined,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial threeTy intTy)) (g)。
        (
            "failure effect does not infer refinement from the declared effect",
            r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]
  return Failure.raise(3)
end function"#,
            Some(C::E0514),
            "raise",
            ArgumentShape::FailureBase,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (accepts (closedMaterial threeTy threeTy)) (f)。
        // 宣言の Fail の篩が E を固定するので、基の型へ既定化しない。
        (
            "failure effect keeps a type argument fixed by the declared effect",
            r#"import Benitoite.Unofficial.Failure
function fail(n: refinement(v: Integer) where 0 < v) -> Unit uses Failure.Fail[refinement(v: Integer) where 0 < v]
  return Failure.raise(n)
end function"#,
            None,
            "raise",
            ArgumentShape::FailureRefined,
        ),
        // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial threeTy intTy)) (g)。
        // 宣言の篩付きの Fail は、値 n の型（基の Integer）から決まる E を篩付きに変えない。
        // E = Integer と宣言の Fail の型が等しくないので E0514 で断る（値の義務の拒否ではない）。
        (
            "the declared refined failure does not refine an inferred base type argument",
            r#"import Benitoite.Unofficial.Failure
function fail(n: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where 0 < v]
  return Failure.raise(n)
end function"#,
            Some(C::E0514),
            "",
            ArgumentShape::FailureRefined,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TypeArgsLe.invariant_cons。
        // 定数を読む内側の層は、隠れた束縛を読まないので型引数に残り、取り出した値を
        // その篩つきの型で返せる。
        (
            "invariant nested constant layer is kept",
            r###"import Benitoite.Reference
function below(n: Integer) -> List[refinement(v: Integer) where v < n]
  return []
end function
function probe() -> List[refinement(v: Integer) where v < 3] uses State
  bind r <- Reference.new(value: below(n: 3))
  bind v <- Reference.get(reference: r)
  return v
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Nested,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TypeArgsLe.invariant_cons。
        // 隠れた束縛を読む内側の層は型引数で外側へ残らないので、別の値を書ける。
        // 書き出した型引数には依存列の項として残るが、交換では基の型になる。
        (
            "invariant nested hidden layer accepts replacement",
            r###"import Benitoite.Reference
function below(n: Integer) -> List[refinement(v: Integer) where v < n]
  return []
end function
function probe() -> Integer uses State
  bind xs <- below(n: 2 + 1)
  bind r <- Reference.new(value: xs)
  Reference.set(reference: r, value: [7, 8])
  bind v <- Reference.get(reference: r)
  return List.length(v)
end function
function main() -> Unit
  ()
end function
"###,
            None,
            "new",
            ArgumentShape::Nested,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget / TypeArgsLe.invariant_cons。
        // 名前の局所を読む内側の層は残るので、それを破る書き込みは断る。
        (
            "invariant nested named layer is kept",
            r###"import Benitoite.Reference
function below(n: Integer) -> List[refinement(v: Integer) where v < n]
  return []
end function
function probe(k: Integer) -> Unit uses State
  bind xs <- below(n: k)
  bind r <- Reference.new(value: xs)
  Reference.set(reference: r, value: [k + 10])
  ()
end function
function main() -> Unit
  ()
end function
"###,
            Some(C::E0401),
            "new",
            ArgumentShape::Nested,
        ),
    ];
    for (label, source, expected, callee, shape) in rows {
        let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{label}: {diagnostics:#?}"
        );
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if let Some(code) = expected {
            assert_eq!(
                errors.first().and_then(|d| d.code),
                Some(code),
                "{label}: {diagnostics:#?}"
            );
        } else {
            assert!(errors.is_empty(), "{label}: {diagnostics:#?}");
        }
        if expected.is_none() || !callee.is_empty() {
            let user_nodes =
                crate::typeck::test_support::function_expression_nodes(&load, FileId(0));
            let mut checked = 0;
            for (node, args) in out.type_args.iter() {
                if user_nodes.contains(&node)
                    && resolved
                        .refs
                        .get(node)
                        .and_then(|binding| resolved.bindings.get(*binding))
                        .is_some_and(|binding| binding.name == callee)
                {
                    // Failure.raise の型引数は T, E の順であり、この行は E を照合する。
                    let argument = if matches!(
                        shape,
                        ArgumentShape::FailureBase | ArgumentShape::FailureRefined
                    ) {
                        args.tys.get(1)
                    } else {
                        args.tys.first()
                    };
                    let Some(crate::types::TypeArg::Ty(ty)) = argument else {
                        panic!("{label}: missing type argument");
                    };
                    match shape {
                        ArgumentShape::Base | ArgumentShape::FailureBase => {
                            assert!(!ty.has_refinement(), "{label}: {ty:?}")
                        }
                        ArgumentShape::Refined | ArgumentShape::FailureRefined => {
                            assert!(matches!(ty, Ty::Refined(_)), "{label}: {ty:?}")
                        }
                        ArgumentShape::Nested => {
                            assert!(!matches!(ty, Ty::Refined(_)), "{label}: {ty:?}");
                            assert!(ty.has_refinement(), "{label}: {ty:?}");
                        }
                    }
                    checked += 1;
                }
            }
            assert!(
                checked > 0,
                "{label}: no matching type argument for {callee}"
            );
        }
    }
}
// 関門: StandardListLengthResponse.signature の実宣言と、局所の長さの推移の証明を守る。
#[test]
fn list_length_signature_and_local_return_certificate() {
    let source = r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(v: Integer) where v = List.length(xs)
  bind m: refinement(v: List[Integer]) where List.length(v) = List.length(xs) <- List.map(xs: xs, f: f)
  bind n: refinement(v: Integer) where v = List.length(m) <- List.length(xs: m)
  return n
end function"#;
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let binding = resolved.stdlib("Benitoite.List.length").unwrap();
    let signature = out.decl_types.get(binding).unwrap();
    // StandardListLengthResponse.predicate (.var 0) (.var 1)。
    assert_eq!(signature.params, vec![list_ty(Ty::Param(0))]);
    assert_eq!(
        signature.ret,
        refined_ty(
            integer_ty(),
            "r",
            Pred::Eq(var(0), Term::Measure(Measure::ListLength, Box::new(var(1))))
        )
    );
    // lengthMapLocalCertJson: return の実際の義務を、既存の観測口で取り出す。
    let def = function_binding(&load, &resolved, "probe");
    let outcome = outcome_with(&out, def, &ReasonKind::Return);
    let query = crate::typeck::refine_query::value_query(outcome)
        .unwrap()
        .unwrap();
    let limit = crate::proof::query::StepLimit::default_limit();
    let proof = crate::proof::decide::decide(&query, limit).unwrap();
    let crate::proof::outcome::Decision::Proved { certificate } = proof.decision else {
        panic!("return の含意を示せない: {proof:?}");
    };
    assert!(certificate.node_count() > 0);
    crate::proof::steps::with_meter(limit.value, crate::proof::steps::NoRecord, |meter| {
        crate::proof::kernel::check_certificate(&query.premises, &query.goal, &certificate, meter)
    })
    .0
    .unwrap();
}
// 関門: 公開の標準表の10行が、Lean の安全な入口の依存列と同じ引数・結果を持つ。
// record の metadata の存在と、実際の関数の宣言でその篩を使うことを区別する。
#[test]
fn range_projection_signatures_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(
        &[("main.bnt", "import Benitoite.Unofficial.Range\n")],
        false,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_range_projection_signatures_match_lean(&resolved, &out);
}
fn assert_range_projection_signatures_match_lean(resolved: &ResolveOutput, out: &TypeckOutput) {
    let field = |record, position, result, index| {
        Term::Field(
            FieldRef {
                owner: record,
                constructor: record,
                position,
                result,
            },
            Box::new(var(index)),
        )
    };
    let length = |term| Term::Measure(Measure::ListLength, Box::new(term));
    let and = |a, b| Pred::And(Box::new(a), Box::new(b));
    let mut mismatches = Vec::new();
    for (name, owner, generic, position) in [
        // Lean: InternalContracts.checkedIntegerProjection n 0。
        ("minimum", "CheckedInteger", false, 0),
        // Lean: InternalContracts.checkedIntegerProjection n 1。
        ("maximum", "CheckedInteger", false, 1),
        // Lean: InternalContracts.checkedIntegerProjection n 2。
        ("value", "CheckedInteger", false, 2),
        // Lean: InternalContracts.checkedLengthProjection n a 0。
        ("lengthMinimum", "CheckedLength", true, 0),
        // Lean: InternalContracts.checkedLengthProjection n a 1。
        ("lengthMaximum", "CheckedLength", true, 1),
        // Lean: InternalContracts.checkedLength n a。
        ("checkedLength", "CheckedLength", true, 2),
        // Lean: InternalContracts.checkedLengthValues n a。
        ("lengthValues", "CheckedLength", true, 3),
        // Lean: InternalContracts.checkedIndexProjection n a。
        ("indexValue", "CheckedIndex", true, 1),
        // Lean: InternalContracts.checkedIndexValues n a。
        ("indexValues", "CheckedIndex", true, 0),
        // Lean: InternalContracts.checkedGet n a。
        ("get", "CheckedIndex", true, 2),
    ] {
        let record = resolved
            .stdlib(&format!("Benitoite.Range.{owner}"))
            .unwrap();
        let binding = resolved.stdlib(&format!("Benitoite.Range.{name}")).unwrap();
        let actual = out.decl_types.get(binding).unwrap();
        let integer_field = |position| field(record, position, Sort::Integer, 1);
        let values = |position| field(record, position, Sort::List, 1);
        let result_predicate = match name {
            "minimum" | "maximum" | "value" | "lengthMinimum" | "lengthMaximum" => {
                Some(Pred::Eq(var(0), integer_field(position)))
            }
            "checkedLength" => Some(and(
                Pred::Eq(var(0), integer_field(2)),
                and(
                    Pred::Eq(var(0), length(values(3))),
                    and(
                        Pred::Le(integer_field(0), var(0)),
                        Pred::Le(var(0), integer_field(1)),
                    ),
                ),
            )),
            "lengthValues" => Some(and(
                Pred::Eq(length(var(0)), integer_field(2)),
                and(
                    Pred::Le(integer_field(0), length(var(0))),
                    Pred::Le(length(var(0)), integer_field(1)),
                ),
            )),
            "indexValue" => Some(and(
                Pred::Eq(var(0), integer_field(1)),
                and(
                    Pred::Le(Term::Integer(0), var(0)),
                    Pred::Lt(var(0), length(values(0))),
                ),
            )),
            "indexValues" => Some(Pred::Eq(length(var(0)), length(values(0)))),
            "get" => None,
            _ => panic!("表に無い射影: {name}"),
        };
        let base = match name {
            "lengthValues" | "indexValues" => list_ty(Ty::Param(0)),
            "get" => Ty::Param(0),
            _ => integer_ty(),
        };
        let ret = match result_predicate {
            Some(predicate) => refined_ty(base, "r", predicate),
            None => base,
        };
        assert_eq!(actual.ret, ret, "{name}: Lean の結果の述語");
        let args = if generic { vec![Ty::Param(0)] } else { vec![] };
        let nominal = Ty::Con(TyCon::Adt(record), args, RangeIndex::TOP);
        // checked*Type は全体の篩を持つ。binder の綴りは意味を変えない。
        let expected_argument = refined_ty(
            nominal,
            "value",
            out.record_refinements.get(record).unwrap().clone(),
        );
        if actual.params != vec![expected_argument.clone()] {
            mismatches.push(format!(
                "{name}: actual={:?}, Lean={expected_argument:?}",
                actual.params
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
// 関門: 標準の三型だけが、別名の準備を含む全ての使用位置で checked*Type を指す。
// 利用者の名目型まで精密化する一般化と、標準表の追加漏れを検出する。
#[test]
fn checked_names_denote_lean_refined_types() {
    let source = r#"import Benitoite.Unofficial.Range
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.NonEmptyList
type C = Range.CheckedInteger
record Holder
  checked: C
end record
@opaque
public record Local
  n: refinement(v: Integer) where 0 <= v
end record
function probe(c: C, index: Range.CheckedIndex[Integer], ordinary: Local) -> Option[Range.CheckedIndex[Integer]]
  bind d: Range.CheckedInteger <- c
  bind o: Option[Range.CheckedIndex[Integer]] <- Option.Some(index)
  bind _ <- d
  return o
end function
"#;
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let record = resolved.stdlib("Benitoite.Range.CheckedInteger").unwrap();
    let checked = refined_ty(
        Ty::Con(TyCon::Adt(record), vec![], RangeIndex::TOP),
        "value",
        out.record_refinements.get(record).unwrap().clone(),
    );
    // Lean: CheckedDataEntryExamples.standardHeaderJson / userHeaderJson。
    let probe = function_binding(&load, &resolved, "probe");
    assert_eq!(out.decl_types.get(probe).unwrap().params[0], checked);
    // 別名の展開は record の通常の検査より先でも同じ型を保つ。
    let function = load
        .asts
        .iter()
        .flat_map(|m| &m.decls)
        .find_map(|d| {
            if let Item::Fn(f) = &d.item
                && f.name.text == "probe"
            {
                Some(f)
            } else {
                None
            }
        })
        .unwrap();
    let crate::syntax::ast::Stmt::Bind(read) = &function.body.as_ref().unwrap().stmts[2] else {
        panic!("局所を読む束縛がない");
    };
    // Lean: CheckedDataEntryExamples.okBindingJson（注釈の保存）。
    assert_eq!(out.expr_types.get(read.value.id()), Some(&checked));
    let index = resolved.stdlib("Benitoite.Range.CheckedIndex").unwrap();
    let index_ty = refined_ty(
        Ty::Con(TyCon::Adt(index), vec![integer_ty()], RangeIndex::TOP),
        "value",
        out.record_refinements.get(index).unwrap().clone(),
    );
    let crate::syntax::ast::Stmt::Bind(bind) = &function.body.as_ref().unwrap().stmts[1] else {
        panic!("Some の束縛がない");
    };
    let Expr::Call(call) = &bind.value else {
        panic!("Some の呼び出しでない")
    };
    // Lean: CheckedDataEntryExamples.typeArgumentJson。
    assert_eq!(
        out.type_args.get(call.callee.id()).unwrap().tys,
        vec![crate::types::TypeArg::Ty(index_ty)]
    );
    let holder = load
        .asts
        .iter()
        .flat_map(|m| &m.decls)
        .find_map(|d| {
            if let Item::Record(r) = &d.item
                && r.name.text == "Holder"
            {
                resolved.decls.get(r.id).copied()
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(
        out.record_field_types.get(holder).unwrap().types,
        vec![checked]
    );
    // 利用者の opaque な record は、構築した値に篩があっても型の名前は基の data。
    assert!(matches!(
        out.decl_types.get(probe).unwrap().params[2],
        Ty::Con(TyCon::Adt(_), _, _)
    ));
    let names = crate::typeck::decls::STANDARD_CHECKED_RECORD_NAMES;
    let selected: std::collections::BTreeSet<_> = names
        .iter()
        .map(|name| resolved.stdlib(name).unwrap())
        .collect();
    let inventory: std::collections::BTreeSet<_> = resolved
        .bindings
        .iter()
        .filter_map(|(id, b)| {
            let standard = matches!(
                load.modules.get(b.module).unwrap().kind,
                crate::modules::ModuleKind::Stdlib | crate::modules::ModuleKind::Prelude
            );
            (standard
                && b.opaque
                && matches!(b.kind, BindingKind::Record)
                && out
                    .record_refinements
                    .get(id)
                    .is_some_and(|p| *p != Pred::True))
            .then_some(id)
        })
        .collect();
    assert_eq!(selected, inventory);
}
// 非公開の実宣言を型検査し、内部の表の署名とは独立した Lean の契約で守る。
#[test]
fn front_getter_signature_matches_lean() {
    let (_, _, _, actual) = checked_scheme("", "getFront");
    // Lean: StandardSafe.frontSig。引数・戻り値に篩はなく、型変数は一つで純粋である。
    let expected = Scheme {
        type_params: vec![crate::types::TypeParamInfo {
            name: "T".into(),
            kind: crate::types::ParamKind::Value,
            builtin: None,
        }],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        param_names: vec!["xs".into(), "index".into()],
        params: vec![list_ty(Ty::Param(0)), integer_ty()],
        ret: Ty::Param(0),
        effects: crate::types::EffectSet::empty(),
        wrote_io_all: false,
    };
    assert_eq!(actual, expected);
}
// 組込みの直接の試験では届かない、利用者からの非公開名の参照を守る。
#[test]
fn private_front_getter_is_not_callable() {
    for (call, private) in [
        // Lean: StandardModel.Primitive.signature の p259（従来の公開の Option の入口）。
        ("List.get(xs: xs, i: 0)", false),
        // Lean: StandardSafe.frontSig / Primitive.p377（標準の本体専用の入口）。
        ("List.getFront(xs: xs, index: 0)", true),
    ] {
        let source = format!(
            "function probe(xs: List[Integer]) -> Unit\n  bind _ <- {call}\n  ()\nend function\n"
        );
        let (load, resolved, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(load.diagnostics.is_empty(), "{diagnostics:#?}");
        if private {
            assert_eq!(resolved.diagnostics.len(), 1, "{diagnostics:#?}");
            assert_eq!(
                resolved.diagnostics[0].code,
                Some(C::E0330),
                "{diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|d| !d.is_error()),
                "{diagnostics:#?}"
            );
        }
    }
}
// 関門: 型検査の出力で、四つの公開関数の依存列・鍵の制約・効果を守る。
#[test]
fn map_set_higher_signatures_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_map_set_higher_signatures_match_lean(&resolved, &out);
}
fn assert_map_set_higher_signatures_match_lean(resolved: &ResolveOutput, out: &TypeckOutput) {
    use crate::types::{BuiltinConstraint, EffVar, EffectSet, FnTy, ParamKind, TypeParamInfo};

    let rows = [
        // Lean: higherTel true false / higherParams true false、Body.b108。
        (
            "Map",
            "map",
            false,
            vec![("K", true), ("V", false), ("U", false)],
        ),
        // Lean: higherTel true true / higherParams true true、Body.b109。
        ("Map", "filter", true, vec![("K", true), ("V", false)]),
        // Lean: higherTel false false / higherParams false false、Body.b110。
        ("Set", "map", false, vec![("T", true), ("U", true)]),
        // Lean: higherTel false true / higherParams false true、Body.b111。
        ("Set", "filter", true, vec![("T", true)]),
    ];
    for (module, name, filter, parameters) in rows {
        let map = module == "Map";
        let row = EffectSet {
            vars: vec![EffVar(0)],
            ..EffectSet::default()
        };
        let input = if map {
            Ty::Con(
                TyCon::Builtin(B::MAP),
                vec![Ty::Param(0), Ty::Param(1)],
                RangeIndex::TOP,
            )
        } else {
            Ty::Con(TyCon::Builtin(B::SET), vec![Ty::Param(0)], RangeIndex::TOP)
        };
        let output_element = Ty::Param(if filter {
            if map { 1 } else { 0 }
        } else if map {
            2
        } else {
            1
        });
        let output = if map {
            Ty::Con(
                TyCon::Builtin(B::MAP),
                vec![Ty::Param(0), output_element.clone()],
                RangeIndex::TOP,
            )
        } else {
            Ty::Con(
                TyCon::Builtin(B::SET),
                vec![output_element.clone()],
                RangeIndex::TOP,
            )
        };
        let callback = Ty::Fn(Box::new(FnTy {
            param_names: if map {
                vec!["key".into(), "value".into()]
            } else {
                vec!["value".into()]
            },
            params: if map {
                vec![Ty::Param(0), Ty::Param(1)]
            } else {
                vec![Ty::Param(0)]
            },
            ret: if filter {
                Ty::Con(TyCon::Builtin(B::BOOLEAN), vec![], RangeIndex::TOP)
            } else {
                output_element
            },
            effects: row.clone(),
        }));
        let measure = if map {
            Measure::MapSize
        } else {
            Measure::SetSize
        };
        let size = |index| Term::Measure(measure.clone(), Box::new(var(index)));
        // Lean: higherTel。結果が0、callbackが1、元のコレクションが2。
        let predicate = if map && !filter {
            Pred::Eq(size(0), size(2))
        } else {
            Pred::Le(size(0), size(2))
        };
        let expected = Scheme {
            type_params: parameters
                .into_iter()
                .map(|(name, key)| TypeParamInfo {
                    name: name.into(),
                    kind: ParamKind::Value,
                    builtin: key.then_some(BuiltinConstraint::Key),
                })
                .collect(),
            effect_params: vec!["E".into()],
            no_fail: vec![],
            class_constraints: vec![],
            param_names: vec![
                if map { "m".into() } else { "s".into() },
                if filter { "p".into() } else { "f".into() },
            ],
            params: vec![input, callback],
            ret: refined_ty(output, "r", predicate),
            effects: row,
            wrote_io_all: false,
        };
        let binding = resolved
            .stdlib(&format!("Benitoite.{module}.{name}"))
            .unwrap();
        assert_eq!(
            out.decl_types.get(binding),
            Some(&expected),
            "{module}.{name}"
        );
    }
}
// 関門: 非公開宣言の長さの義務を、可視性だけを変えた標準の模擬モジュールで
// 検査する。本番の標準の本体は含意の義務を作らないため、利用者の入口を使う。
#[test]
fn replace_values_rejects_filtered_values() {
    for filter in [false, true] {
        // Lean: StandardMapReplaceValues.signature の values の等号と
        // StandardModelPreciseList.publicTel。map は等号、filter は上限だけ。
        let expression = if filter {
            "List.filter(xs: pairs, p: lambda(value) return true end lambda)"
        } else {
            "List.map(xs: pairs, f: lambda(value) return value end lambda)"
        };
        let source = format!(
            "function probe(m: Map[Integer, Integer]) -> refinement(r: Map[Integer, Pair[Integer, Integer]]) where Map.size(r) = Map.size(m)\n  bind pairs <- Map.toList(m)\n  bind selected <- {expression}\n  return Map.replaceValues(m: m, values: selected)\nend function\n"
        );
        let (mut load, mut ids) = crate::modules::memfs::load_files(&[("main.bnt", &source)]);
        let map = load
            .modules
            .iter()
            .find(|module| module.name.0 == ["Benitoite", "Map"])
            .unwrap()
            .id;
        let declaration = load.asts.get_mut(usize::try_from(map.0).unwrap()).unwrap().decls.iter_mut().find(|declaration| {
            matches!(&declaration.item, Item::Fn(function) if function.name.text == "replaceValues")
        }).unwrap();
        // 本物の非公開宣言の型・属性・本体は保ち、試験の AST だけで参照を許す。
        declaration.public = Some(declaration.span);
        let resolved = crate::resolve::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
        assert!(
            resolved.diagnostics.is_empty(),
            "{:?}",
            resolved.diagnostics
        );
        let (_, diagnostics) =
            crate::typeck::typecheck(&load.modules, &load.asts, &load.sources, &resolved, false);
        let errors = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .collect::<Vec<_>>();
        if filter {
            assert_eq!(errors.len(), 1, "{diagnostics:#?}");
            assert_eq!(errors[0].code, Some(C::E0474), "{diagnostics:#?}");
        } else {
            assert!(errors.is_empty(), "{diagnostics:#?}");
        }
    }
}
// 関門: 型検査の公開の出力が、Lean の独立した9行の欄・観測の表と一致する。
#[test]
fn public_projections_follow_lean_rows() {
    // Lean: RangeProjectionEntryExamples.rows / projectionFields_names / projectionTermOf_rows。
    let rows = [
        // Lean: minimumRow。
        ("minimum", "CheckedInteger", "minimum", 0, Sort::Integer),
        // Lean: maximumRow。
        ("maximum", "CheckedInteger", "maximum", 1, Sort::Integer),
        // Lean: valueRow。
        ("value", "CheckedInteger", "value", 2, Sort::Integer),
        // Lean: lengthMinimumRow。
        (
            "lengthMinimum",
            "CheckedLength",
            "minimum",
            0,
            Sort::Integer,
        ),
        // Lean: lengthMaximumRow。
        (
            "lengthMaximum",
            "CheckedLength",
            "maximum",
            1,
            Sort::Integer,
        ),
        // Lean: checkedLengthRow。
        ("checkedLength", "CheckedLength", "length", 2, Sort::Integer),
        // Lean: lengthValuesRow。
        ("lengthValues", "CheckedLength", "values", 3, Sort::List),
        // Lean: indexValueRow。
        ("indexValue", "CheckedIndex", "index", 1, Sort::Integer),
        // Lean: indexValuesRow。
        ("indexValues", "CheckedIndex", "values", 0, Sort::List),
    ];
    let mut source = String::from("import Benitoite.Unofficial.Range\n");
    for (name, owner, _, _, sort) in &rows {
        let args = if *owner == "CheckedInteger" {
            ""
        } else {
            "[Integer]"
        };
        let observation = if *sort == Sort::List {
            format!("List.length(Range.{name}(c))")
        } else {
            format!("Range.{name}(c)")
        };
        source.push_str(&format!("function {name}(c: Range.{owner}{args}, q: refinement(r: Integer) where r = {observation}) -> Unit\n  return ()\nend function\n"));
    }
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(refine_lower::PUBLIC_PROJECTIONS.len(), rows.len());
    for (entry, (name, owner, field, position, sort)) in
        refine_lower::PUBLIC_PROJECTIONS.iter().zip(rows)
    {
        assert_eq!(entry.function, format!("Benitoite.Range.{name}"));
        assert_eq!(entry.record, format!("Benitoite.Range.{owner}"));
        assert_eq!(entry.field, field);
        assert_eq!(entry.parameter, "checked");
        let record = resolved
            .stdlib(&format!("Benitoite.Range.{owner}"))
            .unwrap();
        let projected = Term::Field(
            FieldRef {
                owner: record,
                constructor: record,
                position,
                result: sort.clone(),
            },
            Box::new(var(1)),
        );
        let observation = if sort == Sort::List {
            Term::Measure(Measure::ListLength, Box::new(projected))
        } else {
            projected
        };
        let binding = function_binding(&load, &resolved, name);
        assert_eq!(
            out.decl_types.get(binding).unwrap().params[1],
            refined_ty(integer_ty(), "r", Pred::Eq(var(0), observation)),
            "{name}"
        );
    }
}
// 関門: 公開名が通常側へ戻っても、両側の本体が個別に型付くことだけでは検出できない。
// 実際の名前解決から脱糖した定義を、独立した Lean の精密側の本体と照合する
// （設計書 07-04「Correspondence with 01-12」）。署名の全構造は各 *_signatures_match_lean が担う。
#[test]
fn collision_names_point_to_refined_definitions() {
    let (load, resolved, types, diagnostics) = check_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.Range\nimport Benitoite.Unofficial.NonEmptyList\n",
        )],
        false,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let core = crate::ir::desugar::desugar(&load.modules, &load.asts, &resolved, &types).unwrap();
    let list_from = |filter| {
        // Lean: StandardHeadTail.fromBody / inRange / afterCallback / appended / skipped。
        // 処理系の `%Integer.less`・`%Integer.add` は、Lean の本体では同じ δ を持つ精密な別名
        // `%Integer.less.refined`（lessName）・`%Integer.add.refined`（addName）である。
        let recurse = if filter {
            "List.filterFrom"
        } else {
            "List.mapFrom"
        };
        let append = format!(
            "let(%Integer.add(v3,Int(1)),let(List.append(v4,{}),{recurse}(v0,v1,v2,v8,v9)))",
            if filter { "v6" } else { "v7" }
        );
        let next = if filter {
            format!("if(v7,{append},let(%Integer.add(v3,Int(1)),{recurse}(v0,v1,v2,v8,v4)))")
        } else {
            append
        };
        format!(
            "let(%Integer.less(v3,v2),if(v5,let(List.getFront(v0,v3),let(v1(v6),{next})),ret(v4)))"
        )
    };
    let higher = |map, filter| {
        // Lean: StandardCollectionRefinedBodies.higherBody / StandardBodies.mapCallbackBody。
        let module = if map { "Map" } else { "Set" };
        let list_op = if filter { "filter" } else { "map" };
        let callback = if map {
            "lambda(v3;let(Pair.first(v3),let(Pair.second(v3),v1(v4,v5))))"
        } else {
            "v1"
        };
        let build = if map && !filter {
            "Map.replaceValues(v0,v3)".to_owned()
        } else {
            format!("{module}.fromList(v3)")
        };
        format!("let({module}.toList(v0),let(List.{list_op}(v2,{callback}),{build}))")
    };
    let field = |owner, position| format!("field({owner},{position},v0)");
    let rows = [
        // Lean: FunctionNames.collisionNames "List.filter" / collisionBody b104 / StandardHeadTail.publicBody true。
        (
            "List.filter",
            "let(List.length(v0),List.filterFrom(v0,v1,v2,Int(0),[]))".into(),
        ),
        // Lean: FunctionNames.collisionNames "List.filterFrom" / collisionBody b102 / StandardHeadTail.fromBody true。
        ("List.filterFrom", list_from(true)),
        // Lean: FunctionNames.collisionNames "List.map" / collisionBody b103 / StandardHeadTail.publicBody false。
        (
            "List.map",
            "let(List.length(v0),List.mapFrom(v0,v1,v2,Int(0),[]))".into(),
        ),
        // Lean: FunctionNames.collisionNames "List.mapFrom" / collisionBody b101 / StandardHeadTail.fromBody false。
        ("List.mapFrom", list_from(false)),
        // Lean: FunctionNames.collisionNames "Map.filter" / collisionBody b109 / higherBody true true。
        ("Map.filter", higher(true, true)),
        // Lean: FunctionNames.collisionNames "Map.map" / collisionBody b108 / higherBody true false。
        ("Map.map", higher(true, false)),
        // Lean: FunctionNames.collisionNames "NonEmptyList.map" / collisionBody b105 / StandardHeadTail.nonemptyBody。
        ("NonEmptyList.map", "List.map(v0,v1)".into()),
        // Lean: FunctionNames.collisionNames "Range.checkedLength" / collisionBody b097 / PreciseGetter.checkedLength.body。
        ("Range.checkedLength", field("Range.CheckedLength", 2)),
        // Lean: FunctionNames.collisionNames "Range.indexValue" / collisionBody b099 / PreciseGetter.indexValue.body。
        ("Range.indexValue", field("Range.CheckedIndex", 1)),
        // Lean: FunctionNames.collisionNames "Range.indexValues" / collisionBody b100 / PreciseGetter.indexValues.body。
        ("Range.indexValues", field("Range.CheckedIndex", 0)),
        // Lean: FunctionNames.collisionNames "Range.lengthMaximum" / collisionBody b096 / PreciseGetter.lengthMaximum.body。
        ("Range.lengthMaximum", field("Range.CheckedLength", 1)),
        // Lean: FunctionNames.collisionNames "Range.lengthMinimum" / collisionBody b095 / PreciseGetter.lengthMinimum.body。
        ("Range.lengthMinimum", field("Range.CheckedLength", 0)),
        // Lean: FunctionNames.collisionNames "Range.lengthValues" / collisionBody b098 / PreciseGetter.lengthValues.body。
        ("Range.lengthValues", field("Range.CheckedLength", 3)),
        // Lean: FunctionNames.collisionNames "Range.maximum" / collisionBody b093 / PreciseGetter.maximum.body。
        ("Range.maximum", field("Range.CheckedInteger", 1)),
        // Lean: FunctionNames.collisionNames "Range.minimum" / collisionBody b092 / PreciseGetter.minimum.body。
        ("Range.minimum", field("Range.CheckedInteger", 0)),
        // Lean: FunctionNames.collisionNames "Range.value" / collisionBody b094 / PreciseGetter.value.body。
        ("Range.value", field("Range.CheckedInteger", 2)),
        // Lean: FunctionNames.collisionNames "Set.filter" / collisionBody b111 / higherBody false true。
        ("Set.filter", higher(false, true)),
        // Lean: FunctionNames.collisionNames "Set.map" / collisionBody b110 / higherBody false false。
        ("Set.map", higher(false, false)),
    ];
    for (name, expected) in rows {
        let (module_name, local) = name.rsplit_once('.').unwrap();
        // 非公開の二補助も、公開関数から解決される同じモジュールの宣言を引く。
        let module = resolved
            .bindings
            .get(
                resolved
                    .stdlib(&format!(
                        "Benitoite.{module_name}.{}",
                        if module_name == "List" { "map" } else { local }
                    ))
                    .unwrap(),
            )
            .unwrap()
            .module;
        let binding = resolved
            .bindings
            .iter()
            .find(|(_, b)| b.module == module && b.name == local && b.kind == BindingKind::Fn)
            .unwrap()
            .0;
        if !name.ends_with("From") {
            assert_eq!(
                resolved.stdlib(&format!("Benitoite.{name}")),
                Some(binding),
                "{name}"
            );
        }
        let def = core.defs.iter().find(|d| d.binding == binding).unwrap();
        let scheme = types.decl_types.get(binding).unwrap();
        assert!(scheme.ret.has_refinement(), "{name}: 精密側の結果型");
        assert_eq!(
            def.ret,
            scheme.ret.erase_refinements(),
            "{name}: 実定義の結果型"
        );
        assert_eq!(
            def.params.iter().map(|p| p.ty.clone()).collect::<Vec<_>>(),
            scheme
                .params
                .iter()
                .map(Ty::erase_refinements)
                .collect::<Vec<_>>(),
            "{name}: 実定義の引数型"
        );
        assert_eq!(def.param_names, scheme.param_names, "{name}");
        let env = def
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, format!("v{i}")))
            .collect::<Vec<_>>();
        assert_eq!(
            collision_body_shape(&def.body, &env, &resolved, &load),
            expected,
            "{name}"
        );
    }
    // 署名の期待は、既存の独立した Lean の構造比較を同じ出力へ適用する。
    assert_list_map_filter_signatures_match_lean(&resolved, &types);
    assert_map_set_higher_signatures_match_lean(&resolved, &types);
    assert_range_projection_signatures_match_lean(&resolved, &types);
    eprintln!("collision bodies: 18 matched; List/Map/Set/Range telescopes: 17 matched");
    // Lean: b105.original → StandardHeadTail.nonemptyPublicRow → nonemptyPublicTel。
    // 別名の非空だけに期待を落とすと、入力と結果の長さの等号の欠落を見逃す。
    let length = |index| Term::Measure(Measure::ListLength, Box::new(var(index)));
    let positive = |index| Pred::Lt(Term::Integer(0), length(index));
    let row = crate::types::EffectSet {
        failures: vec![],
        names: vec![],
        vars: vec![crate::types::EffVar(0)],
    };
    let expected = Scheme {
        param_names: vec!["value".into(), "f".into()],
        type_params: ["T", "U"]
            .into_iter()
            .map(|name| crate::types::TypeParamInfo {
                name: name.into(),
                kind: crate::types::ParamKind::Value,
                builtin: None,
            })
            .collect(),
        effect_params: vec!["E".into()],
        no_fail: vec![],
        class_constraints: vec![],
        params: vec![
            refined_ty(list_ty(Ty::Param(0)), "xs", positive(0)),
            Ty::Fn(Box::new(crate::types::FnTy {
                param_names: vec!["value".into()],
                params: vec![Ty::Param(0)],
                ret: Ty::Param(1),
                effects: row.clone(),
            })),
        ],
        ret: refined_ty(
            list_ty(Ty::Param(1)),
            "r",
            Pred::And(
                Box::new(positive(0)),
                Box::new(Pred::Eq(length(0), length(2))),
            ),
        ),
        effects: row,
        wrote_io_all: false,
    };
    let map = resolved.stdlib("Benitoite.NonEmptyList.map").unwrap();
    assert_eq!(
        types.decl_types.get(map),
        Some(&expected),
        "NonEmptyList.map: b105 の精密な依存列"
    );
    // Lean: collisionBody の既定の枝は none。衝突でない名前を精密側へ誤配線しない。
    assert!(resolved.stdlib("Benitoite.List.map.refined").is_none());
    assert!(
        core.defs
            .iter()
            .all(|d| !d.name.ends_with(".ordinary") && !d.name.ends_with(".refined"))
    );
}
// 元位置・局所名・管理用の return 束縛を除く。呼出しの順・回数・引数・枝・捕捉は保持する。
// 未対応の計算を無視すると本体の比較を弱めるので、必ず失敗させる。
fn collision_body_shape(
    comp: &crate::ir::core_ir::Comp,
    env: &[(crate::ir::core_ir::VarId, String)],
    resolved: &ResolveOutput,
    load: &LoadOutput,
) -> String {
    use crate::ir::core_ir::*;
    let value = |v: &CoreVal| collision_value_shape(v, env, resolved, load);
    match &comp.kind {
        CompKind::Return(v) | CompKind::Escape(v) => format!("ret({})", value(v)),
        CompKind::Let { var, bound, body } => {
            let bound = collision_body_shape(bound, env, resolved, load);
            let mut inner = env.to_vec();
            if let Some(alias) = bound.strip_prefix("ret(").and_then(|s| s.strip_suffix(')')) {
                inner.push((var.id, alias.into()));
                return collision_body_shape(body, &inner, resolved, load);
            }
            let symbol = collision_next_symbol(env);
            inner.push((var.id, symbol.clone()));
            let body = collision_body_shape(body, &inner, resolved, load);
            if body == format!("ret({symbol})") {
                bound
            } else {
                format!("let({bound},{body})")
            }
        }
        CompKind::App {
            func,
            args,
            exit_report,
            ..
        } => {
            assert!(exit_report.is_none());
            let args = args.iter().map(value).collect::<Vec<_>>().join(",");
            if let ValKind::TopFn { def, .. } = &func.kind
                && let BindingKind::Field { record, index } =
                    resolved.bindings.get(*def).unwrap().kind
            {
                return format!(
                    "field({},{index},{args})",
                    collision_binding_name(record, resolved, load)
                );
            }
            format!("{}({args})", value(func))
        }
        CompKind::If {
            cond,
            then_branch,
            else_branch,
        } => format!(
            "if({},{},{})",
            value(cond),
            collision_body_shape(then_branch, env, resolved, load),
            collision_body_shape(else_branch, env, resolved, load)
        ),
        CompKind::Match {
            scrutinee,
            rows,
            arms,
        } => {
            assert_eq!(rows.len(), arms.len());
            let mut branches = vec![];
            for (i, row) in rows.iter().enumerate() {
                assert_eq!(usize::try_from(row.arm).unwrap(), i);
                let arm = &arms[i];
                assert!(arm.guard.is_none());
                let mut inner = env.to_vec();
                for var in &arm.vars {
                    inner.push((var.id, collision_next_symbol(&inner)));
                }
                let CorePat::Ctor { adt, tag, args } = &row.pattern else {
                    panic!("unexpected pattern: {:?}", row.pattern)
                };
                let constructor = resolved
                    .bindings
                    .iter()
                    .find(|(_, b)| {
                        b.kind
                            == BindingKind::Ctor {
                                data: *adt,
                                tag: *tag,
                            }
                    })
                    .unwrap()
                    .0;
                let captures = args
                    .iter()
                    .map(|p| match p {
                        CorePat::Var(id) => inner.iter().find(|(v, _)| v == id).unwrap().1.clone(),
                        CorePat::Wild => "_".into(),
                        CorePat::Const(_)
                        | CorePat::Ctor { .. }
                        | CorePat::Range { .. }
                        | CorePat::List { .. } => panic!("unexpected field pattern: {p:?}"),
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                branches.push(format!(
                    "{}({captures})=>{}",
                    collision_binding_name(constructor, resolved, load),
                    collision_body_shape(&arm.body, &inner, resolved, load)
                ));
            }
            format!("match({};{})", value(scrutinee), branches.join(";"))
        }
        other @ (CompKind::BuilderLet { .. }
        | CompKind::BuilderOp { .. }
        | CompKind::Method(_)
        | CompKind::Use { .. }
        | CompKind::Lazy { .. }
        | CompKind::Handle(_)
        | CompKind::Resume { .. }) => panic!("unexpected computation: {other:?}"),
    }
}
fn collision_binding_name(id: BindingId, resolved: &ResolveOutput, load: &LoadOutput) -> String {
    let binding = resolved.bindings.get(id).unwrap();
    let module = &load.modules.modules[usize::try_from(binding.module.0).unwrap()];
    format!(
        "{}.{}",
        module
            .name
            .0
            .iter()
            .skip(1)
            .cloned()
            .collect::<Vec<_>>()
            .join("."),
        binding.name
    )
}
fn collision_value_shape(
    value: &crate::ir::core_ir::CoreVal,
    env: &[(crate::ir::core_ir::VarId, String)],
    resolved: &ResolveOutput,
    load: &LoadOutput,
) -> String {
    use crate::ir::core_ir::*;
    match &value.kind {
        ValKind::Var(id) => env.iter().rev().find(|(v, _)| v == id).unwrap().1.clone(),
        ValKind::TopFn { def, .. } => collision_binding_name(*def, resolved, load),
        ValKind::Builtin { id, .. } => crate::builtin_catalog::builtin_decl(*id)
            .unwrap()
            .name
            .trim_start_matches("Benitoite.")
            .into(),
        ValKind::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(|v| collision_value_shape(v, env, resolved, load))
                .collect::<Vec<_>>()
                .join(",")
        ),
        ValKind::Lambda(lambda) => {
            let mut inner = env.to_vec();
            let mut params = vec![];
            for var in &lambda.params {
                let symbol = collision_next_symbol(&inner);
                params.push(symbol.clone());
                inner.push((var.id, symbol));
            }
            format!(
                "lambda({};{})",
                params.join(","),
                collision_body_shape(&lambda.body, &inner, resolved, load)
            )
        }
        // 定数は Debug の表示で書く（添字の 0・1 など）。
        ValKind::Const(constant) => format!("{constant:?}"),
        other @ (ValKind::External { .. }
        | ValKind::RefineCheck { .. }
        | ValKind::Op { .. }
        | ValKind::Ctor { .. }
        | ValKind::ConstRef(_)) => panic!("unexpected value: {other:?}"),
    }
}
fn collision_next_symbol(env: &[(crate::ir::core_ir::VarId, String)]) -> String {
    let next = env
        .iter()
        .map(|(_, value)| {
            value
                .strip_prefix('v')
                .and_then(|s| s.parse::<usize>().ok())
                .map_or(0, |n| n + 1)
        })
        .max()
        .unwrap_or(0);
    format!("v{next}")
}
#[test]
fn bytes_string_length_signatures_match_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let base = |id| Ty::Con(TyCon::Builtin(id), vec![], RangeIndex::TOP);
    let measure = |kind, index| Term::Measure(kind, Box::new(var(index)));
    for (name, argument, input, result, predicate) in [
        // Lean: StandardBytesPreciseResponse.signature / predicate .stringBytes (p295)。
        (
            "String.byteLength",
            "s",
            base(B::STRING),
            integer_ty(),
            Pred::Eq(var(0), measure(Measure::StringBytes, 1)),
        ),
        // Lean: StandardBytesPreciseResponse.signature / predicate .stringCharacters (p298)。
        (
            "String.characterCount",
            "s",
            base(B::STRING),
            integer_ty(),
            Pred::Eq(var(0), measure(Measure::StringCharacters, 1)),
        ),
        // Lean: StandardBytesPreciseResponse.signature / predicate .bytesLength (p129)。
        (
            "Bytes.length",
            "b",
            base(B::BYTES),
            integer_ty(),
            Pred::Eq(var(0), measure(Measure::BytesLength, 1)),
        ),
        // Lean: StandardBytesPreciseResponse.signature / predicate .bytesFromList (p125)。
        (
            "Bytes.fromList",
            "bs",
            list_ty(base(B::UNSIGNED_INTEGER8)),
            base(B::BYTES),
            Pred::Eq(
                measure(Measure::BytesLength, 0),
                measure(Measure::ListLength, 1),
            ),
        ),
        // Lean: StandardBytesPreciseResponse.signature / predicate .bytesToList (p135)。
        (
            "Bytes.toList",
            "b",
            base(B::BYTES),
            list_ty(base(B::UNSIGNED_INTEGER8)),
            Pred::Eq(
                measure(Measure::ListLength, 0),
                measure(Measure::BytesLength, 1),
            ),
        ),
    ] {
        let binding = resolved.stdlib(&format!("Benitoite.{name}")).unwrap();
        let expected = Scheme {
            param_names: vec![argument.into()],
            type_params: vec![],
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            params: vec![input],
            ret: refined_ty(result, "r", predicate),
            effects: crate::types::EffectSet::empty(),
            wrote_io_all: false,
        };
        assert_eq!(out.decl_types.get(binding), Some(&expected), "{name}");
    }
}

// 実宣言を型検査した Scheme を比べ、引数の参照番号や余分な契約の混入も検出する。
#[test]
fn from_characters_signature_matches_lean() {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let binding = resolved.stdlib("Benitoite.String.fromCharacters").unwrap();
    // Lean: StandardStringOrdinaryResponse.FromCharacters.signature / predicate。
    // 結果が Bound(0)、入力 cs が Bound(1)。文字数だけを入力の長さと結ぶ。
    let expected = Scheme {
        param_names: vec!["cs".into()],
        type_params: vec![],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        params: vec![list_ty(Ty::Con(
            TyCon::Builtin(B::CHARACTER),
            vec![],
            RangeIndex::TOP,
        ))],
        ret: refined_ty(
            Ty::Con(TyCon::Builtin(B::STRING), vec![], RangeIndex::TOP),
            "r",
            Pred::Eq(
                Term::Measure(Measure::StringCharacters, Box::new(var(0))),
                Term::Measure(Measure::ListLength, Box::new(var(1))),
            ),
        ),
        effects: crate::types::EffectSet::empty(),
        wrote_io_all: false,
    };
    assert_eq!(out.decl_types.get(binding), Some(&expected));
}

// 実宣言の依存列を Lean の五行と照合し、二枝の順序と減算の写しを守る。
#[test]
fn map_size_relation_signatures_match_lean() {
    use crate::types::{BuiltinConstraint, EffectSet, ParamKind, TypeParamInfo};

    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let map = Ty::Con(
        TyCon::Builtin(B::MAP),
        vec![Ty::Param(0), Ty::Param(1)],
        RangeIndex::TOP,
    );
    let size = |index| Term::Measure(Measure::MapSize, Box::new(var(index)));
    let length = |index| Term::Measure(Measure::ListLength, Box::new(var(index)));
    let changed = |index, delta| {
        Pred::Or(
            Box::new(Pred::Eq(size(0), size(index))),
            Box::new(Pred::Eq(
                size(0),
                Term::Add(Box::new(size(index)), Box::new(Term::Integer(delta))),
            )),
        )
    };
    let rows = [
        // Lean: StandardMapSizeRelations.sizeSignature / API.tel .size（p276）。
        (
            "size",
            vec!["m"],
            vec![map.clone()],
            integer_ty(),
            Pred::Eq(var(0), size(1)),
        ),
        // Lean: StandardMapSizeRelations.setSignature / API.tel .set（p275）。
        (
            "set",
            vec!["m", "k", "value"],
            vec![map.clone(), Ty::Param(0), Ty::Param(1)],
            map.clone(),
            changed(3, 1),
        ),
        // Lean: StandardMapSizeRelations.removeSignature / API.tel .remove（p274）。
        (
            "remove",
            vec!["m", "k"],
            vec![map.clone(), Ty::Param(0)],
            map.clone(),
            changed(2, -1),
        ),
        // Lean: StandardMapSizeRelations.keysSignature / API.tel .keys（p273）。
        (
            "keys",
            vec!["m"],
            vec![map.clone()],
            list_ty(Ty::Param(0)),
            Pred::Eq(length(0), size(1)),
        ),
        // Lean: StandardMapSizeRelations.valuesSignature / API.tel .values（p278）。
        (
            "values",
            vec!["m"],
            vec![map],
            list_ty(Ty::Param(1)),
            Pred::Eq(length(0), size(1)),
        ),
    ];
    for (name, names, params, ret, predicate) in rows {
        let expected = Scheme {
            type_params: vec![
                TypeParamInfo {
                    name: "K".into(),
                    kind: ParamKind::Value,
                    builtin: Some(BuiltinConstraint::Key),
                },
                TypeParamInfo {
                    name: "V".into(),
                    kind: ParamKind::Value,
                    builtin: None,
                },
            ],
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            param_names: names.into_iter().map(Into::into).collect(),
            params,
            ret: refined_ty(ret, "r", predicate),
            effects: EffectSet::default(),
            wrote_io_all: false,
        };
        let binding = resolved.stdlib(&format!("Benitoite.Map.{name}")).unwrap();
        assert_eq!(out.decl_types.get(binding), Some(&expected), "Map.{name}");
    }
}

// 実宣言の依存列を Lean の六行と照合し、集合演算の上下限と連言の結合を守る。
#[test]
fn set_size_relation_signatures_match_lean() {
    use crate::types::{BuiltinConstraint, EffectSet, ParamKind, TypeParamInfo};

    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", "")], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let set = Ty::Con(TyCon::Builtin(B::SET), vec![Ty::Param(0)], RangeIndex::TOP);
    let size = |index| Term::Measure(Measure::SetSize, Box::new(var(index)));
    let changed = |delta| {
        Pred::Or(
            Box::new(Pred::Eq(size(0), size(2))),
            Box::new(Pred::Eq(
                size(0),
                Term::Add(Box::new(size(2)), Box::new(Term::Integer(delta))),
            )),
        )
    };
    let rows = [
        // Lean: StandardSetSizeRelations.sizeSignature / API.tel .size（p291）。
        (
            "size",
            vec!["s"],
            vec![set.clone()],
            integer_ty(),
            Pred::Eq(var(0), size(1)),
        ),
        // Lean: StandardSetSizeRelations.addSignature / API.tel .add（p284）。
        (
            "add",
            vec!["s", "x"],
            vec![set.clone(), Ty::Param(0)],
            set.clone(),
            changed(1),
        ),
        // Lean: StandardSetSizeRelations.removeSignature / API.tel .remove（p290）。
        (
            "remove",
            vec!["s", "x"],
            vec![set.clone(), Ty::Param(0)],
            set.clone(),
            changed(-1),
        ),
        // Lean: StandardSetSizeRelations.unionSignature / API.tel .union（p293）。連言は右結合。
        (
            "union",
            vec!["a", "b"],
            vec![set.clone(), set.clone()],
            set.clone(),
            Pred::And(
                Box::new(Pred::Le(size(2), size(0))),
                Box::new(Pred::And(
                    Box::new(Pred::Le(size(1), size(0))),
                    Box::new(Pred::Le(
                        size(0),
                        Term::Add(Box::new(size(2)), Box::new(size(1))),
                    )),
                )),
            ),
        ),
        // Lean: StandardSetSizeRelations.intersectionSignature / API.tel .intersection（p289）。
        (
            "intersection",
            vec!["a", "b"],
            vec![set.clone(), set.clone()],
            set.clone(),
            Pred::And(
                Box::new(Pred::Le(size(0), size(2))),
                Box::new(Pred::Le(size(0), size(1))),
            ),
        ),
        // Lean: StandardSetSizeRelations.differenceSignature / API.tel .difference（p286）。
        (
            "difference",
            vec!["a", "b"],
            vec![set.clone(), set.clone()],
            set,
            Pred::Le(size(0), size(2)),
        ),
    ];
    for (name, names, params, ret, predicate) in rows {
        let expected = Scheme {
            type_params: vec![TypeParamInfo {
                name: "T".into(),
                kind: ParamKind::Value,
                builtin: Some(BuiltinConstraint::Key),
            }],
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            param_names: names.into_iter().map(Into::into).collect(),
            params,
            ret: refined_ty(ret, "r", predicate),
            effects: EffectSet::default(),
            wrote_io_all: false,
        };
        let binding = resolved.stdlib(&format!("Benitoite.Set.{name}")).unwrap();
        assert_eq!(out.decl_types.get(binding), Some(&expected), "Set.{name}");
    }
}

// 関門: 篩の中の measure・射影・判定の呼び出しの名前付き引数を宣言の名前と照合し、
// 違えば E0451 に宣言の名前への置き換えの修正案を付け、正しい名前と位置指定は受理する。
#[test]
fn refinement_named_argument_labels_match_declarations() {
    let prefix = "import Benitoite.Unofficial.Range\nimport Benitoite.Unofficial.Scope\nrecord Box\n  item: Integer\nend record\ndata Shape\n  Circle(Float)\n  Square(Float)\nend data\n";
    let valid = format!(
        "{prefix}function okList(xs: refinement(v: List[Integer]) where List.length(xs: v) = 1) -> Unit\n  ()\nend function\nfunction okPositional(xs: refinement(v: List[Integer]) where List.length(v) = 1) -> Unit\n  ()\nend function\nfunction okString(s: refinement(v: String) where String.byteLength(s: v) = 1 and String.characterCount(s: v) = 1) -> Unit\n  ()\nend function\nfunction okBytes(b: refinement(v: Bytes) where Bytes.length(b: v) = 0) -> Unit\n  ()\nend function\nfunction okMap(m: refinement(v: Map[String, Integer]) where Map.size(m: v) = 0) -> Unit\n  ()\nend function\nfunction okSet(s: refinement(v: Set[Integer]) where Set.size(s: v) = 0) -> Unit\n  ()\nend function\nfunction okChar(c: refinement(v: Character) where Character.toInteger(c: v) = 0) -> Unit\n  ()\nend function\nfunction okRange(c: refinement(v: Range.CheckedInteger) where Range.minimum(checked: v) <= Range.maximum(checked: v) and Range.value(checked: v) = Range.minimum(checked: v)) -> Unit\n  ()\nend function\nfunction okField(b: refinement(v: Box) where Box.item(value: v) = 0) -> Unit\n  ()\nend function\nfunction okNested(idx: Range.CheckedIndex[Integer], xs: refinement(v: List[Integer]) where List.length(Range.indexValues(checked: idx)) = 0) -> Unit\n  ()\nend function\nfunction okShape(s: refinement(v: Shape) where Shape.isCircle(value: v)) -> Unit\n  ()\nend function\nfunction okFloat(x: refinement(v: Float) where Float.isNaN(x: v)) -> Unit\n  ()\nend function\nfunction okFloat32(n: refinement(v: Float32) where Float32.isNaN(n: v)) -> Unit\n  ()\nend function\nfunction okChars(s: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit\n  ()\nend function\nfunction okPath(s: refinement(v: String) where Scope.pathMatches(pattern: \"/data/**\", path: v)) -> Unit\n  ()\nend function\nfunction okHost(s: refinement(v: String) where Scope.hostMatches(pattern: \"*.example.com\", host: v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", valid.as_str())], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");

    let invalid: &[(&str, &str, &str)] = &[
        (
            "function f(xs: refinement(v: List[Integer]) where List.length(bogus: v) = 1) -> Unit\n  ()\nend function",
            "bogus",
            "xs",
        ),
        (
            "function f(s: refinement(v: String) where String.byteLength(bogus: v) = 1) -> Unit\n  ()\nend function",
            "bogus",
            "s",
        ),
        (
            "function f(s: refinement(v: String) where String.characterCount(bogus: v) = 1) -> Unit\n  ()\nend function",
            "bogus",
            "s",
        ),
        (
            "function f(b: refinement(v: Bytes) where Bytes.length(bogus: v) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "b",
        ),
        (
            "function f(m: refinement(v: Map[String, Integer]) where Map.size(bogus: v) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "m",
        ),
        (
            "function f(s: refinement(v: Set[Integer]) where Set.size(bogus: v) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "s",
        ),
        (
            "function f(c: refinement(v: Character) where Character.toInteger(bogus: v) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "c",
        ),
        (
            "function f(c: refinement(v: Range.CheckedInteger) where Range.minimum(value: v) <= Range.value(value: v)) -> Unit\n  ()\nend function",
            "value",
            "checked",
        ),
        (
            "function f(b: refinement(v: Box) where Box.item(bogus: v) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "value",
        ),
        (
            "function f(idx: Range.CheckedIndex[Integer], xs: refinement(v: List[Integer]) where List.length(Range.indexValues(bogus: idx)) = 0) -> Unit\n  ()\nend function",
            "bogus",
            "checked",
        ),
        (
            "function f(s: refinement(v: Shape) where Shape.isCircle(bogus: v)) -> Unit\n  ()\nend function",
            "bogus",
            "value",
        ),
        (
            "function f(x: refinement(v: Float) where Float.isNaN(bogus: v)) -> Unit\n  ()\nend function",
            "bogus",
            "x",
        ),
        (
            "function f(n: refinement(v: Float32) where Float32.isNaN(bogus: v)) -> Unit\n  ()\nend function",
            "bogus",
            "n",
        ),
        (
            "function f(s: refinement(v: String) where String.charactersIn(bogus: v, minimum: 'a', maximum: 'z')) -> Unit\n  ()\nend function",
            "bogus",
            "text",
        ),
        (
            "function f(s: refinement(v: String) where Scope.pathMatches(bogus: \"/data/**\", path: v)) -> Unit\n  ()\nend function",
            "bogus",
            "pattern",
        ),
        (
            "function f(s: refinement(v: String) where Scope.hostMatches(bogus: \"*.example.com\", host: v)) -> Unit\n  ()\nend function",
            "bogus",
            "pattern",
        ),
    ];
    for (body, wrong, replacement) in invalid {
        let source = format!("{prefix}{body}\nfunction main() -> Unit\n  ()\nend function");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert_eq!(diagnostics.len(), 1, "{body}: {diagnostics:#?}");
        let diagnostic = &diagnostics[0];
        assert_eq!(diagnostic.code, Some(C::E0451), "{body}: {diagnostic:#?}");
        assert_eq!(diagnostic.helps.len(), 1, "{body}: {diagnostic:#?}");
        assert_eq!(
            diagnostic.helps[0].message,
            format!("rename this label to `{replacement}`"),
            "{body}"
        );
        assert_eq!(diagnostic.helps[0].edits.len(), 1);
        let edit = &diagnostic.helps[0].edits[0];
        assert_eq!(edit.replacement, *replacement);
        assert_eq!(edit.span, diagnostic.primary.as_ref().unwrap().span);
        assert_eq!(
            &source[edit.span.start.0 as usize..edit.span.end.0 as usize],
            *wrong,
            "{body}"
        );
    }

    let design = "import Benitoite.Unofficial.Range\nimport Benitoite.Unofficial.Scope\ntype C = refinement(r: Range.CheckedInteger) where Range.minimum(value: r) <= Range.value(value: r)\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", design)], false);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, Some(C::E0451));
    assert_eq!(diagnostics[0].helps[0].edits[0].replacement, "checked");
}

// 関門: 型の決まらない局所が義務から参照されないなら、その局所と、それを参照する
// 型の決まった束縛・事実を記録する文脈から除いて受理する。
#[test]
fn unresolved_context_is_removed_when_obligations_do_not_reference_it() {
    let outer_refined = r#"record P
 a: Integer
end record
function main() -> Unit
 ()
end function
function f(n: refinement(v: Integer) where 0 < v) -> Unit
 bind g <- lambda(x)
 bind z <- P(a: n)
 ()
 end lambda
 ()
end function"#;
    let outer_annotated = outer_refined.replace("lambda(x)", "lambda(x: Integer)");
    let block_refined = r#"data Opt[T]
 Some(T)
 None
end data
function main() -> Unit
 ()
end function
function f() -> Boolean
 bind p <- Opt.None
 bind b <- Opt.isSome(p)
 return block
 b
 end block
end function"#;
    let block_annotated =
        block_refined.replace("bind p <- Opt.None", "bind p: Opt[Integer] <- Opt.None");
    let phantom = r#"record Phantom[A]
  tag: refinement(v: Integer) where 0 < v
end record
function f() -> Unit
  bind x <- Phantom(tag: 1)
  ()
end function
function main() -> Unit
  ()
end function"#;
    let phantom_annotated = phantom.replace(
        "bind x <- Phantom(tag: 1)",
        "bind x: Phantom[Integer] <- Phantom(tag: 1)",
    );
    let dangling_typed_binding = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f() -> Unit
  bind xs <- []
  bind g <- lambda(k: refinement(v: Integer) where v = List.length(xs))
    needPositive(n: 1)
  end lambda
  ()
end function
function main() -> Unit
  ()
end function"#;
    let dangling_fact = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f() -> Unit
  bind xs <- []
  if List.length(xs) > 0 then
    needPositive(n: 1)
  end if
  ()
end function
function main() -> Unit
  ()
end function"#;
    let accepted = [
        outer_refined,
        outer_annotated.as_str(),
        block_refined,
        block_annotated.as_str(),
        phantom,
        phantom_annotated.as_str(),
        dangling_typed_binding,
        dangling_fact,
    ];
    for source in accepted {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{source}\n{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{source}\n{diagnostics:#?}"
        );
    }
    let need = "function need[U](xs: List[Integer], acc: refinement(a: List[U]) where List.length(a) = 1) -> Unit\n ()\nend function\n";
    let empty = [
        format!("{need}function main() -> Unit\n need(xs: [1], acc: [])\nend function"),
        format!("{need}function main() -> Unit\n bind ys: List[Integer] <- []\n need(xs: [1], acc: ys)\nend function"),
        "import Benitoite.Unofficial.NonEmptyList\nfunction main() -> Unit\n bind _ <- NonEmptyList.head([])\n ()\nend function".to_string(),
        "import Benitoite.Unofficial.NonEmptyList\nfunction main() -> Unit\n bind _: Integer <- NonEmptyList.head([])\n ()\nend function".to_string(),
        r#"import Benitoite.Unofficial.Range
function index(xs: List[Integer], i: Integer) -> Unit
 match Range.checkIndex(index: i, values: xs) with
 case Result.Ok(c) ->
  bind _ <- Range.getFrom(checked: c, ys: [])
  ()
 case Result.Error(_) -> ()
 end match
end function
function main() -> Unit
 ()
end function"#.to_string(),
        r#"import Benitoite.Unofficial.Range
function index(xs: List[Integer], i: Integer) -> Unit
 match Range.checkIndex(index: i, values: xs) with
 case Result.Ok(c) ->
  bind ys: List[Integer] <- []
  bind _ <- Range.getFrom(checked: c, ys: ys)
  ()
 case Result.Error(_) -> ()
 end match
end function
function main() -> Unit
 ()
end function"#.to_string(),
    ];
    for source in empty {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| matches!(diagnostic.code, Some(C::E0407 | C::E0474))),
            "{source}\n{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{source}\n{diagnostics:#?}"
        );
    }
    // R の局所と U の局所の両方に触れる事実は R に入れる（E0407 を保つ）。
    let overlap = r#"function needZero(n: refinement(v: Integer) where v = 0) -> Unit
  ()
end function
function f(n: Integer) -> Unit
  bind g <- lambda(x, y)
    if n = 0 and x = y then
      needZero(n: n)
    end if
    ()
  end lambda
  ()
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", overlap)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0407)),
        "{diagnostics:#?}"
    );
    // 束縛だけを参照する型の決まった局所は、束縛とともに除く。
    let phantom_zero = phantom.replace("tag: 1", "tag: 0");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &phantom_zero)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

// 関門: 明示のラムダの潜在の効果の型を引数の下で下ろして受理し、その本体の
// Failure.raise のエラー型を宣言した失敗の型で照合する。
#[test]
fn explicit_lambda_dependent_effect_and_raise() {
    let make = r#"import Benitoite.Unofficial.Failure
function make() -> function(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where v = n]
  return lambda(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where v = n]
    return n
  end lambda
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", make)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let lambda = out
        .expr_types
        .iter()
        .find_map(|(_, ty)| match ty {
            Ty::Fn(function) if function.param_names == ["n"] && function.is_dependent() => {
                Some(function)
            }
            Ty::Con(..)
            | Ty::Fn(_)
            | Ty::Param(_)
            | Ty::App(..)
            | Ty::Rigid { .. }
            | Ty::Refined(_) => None,
        })
        .unwrap_or_else(|| panic!("dependent lambda type missing: {out:#?}"));
    assert!(
        lambda
            .effects
            .failures
            .iter()
            .any(|ty| matches!(ty, Ty::Refined(_))),
        "{lambda:#?}"
    );
    let raise_ok = make.replace("return n", "return Failure.raise(error: n)");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &raise_ok)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let raise_bad = make.replace("return n", "return Failure.raise(error: n + 1)");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &raise_bad)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    // 引数に依存しない uses のラムダは依存する関数型に倒れない。
    let independent = r#"import Benitoite.Unofficial.Failure
function make() -> function(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where 0 < v]
  return lambda(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where 0 < v]
    return n
  end lambda
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", independent)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let independent_fn = out
        .expr_types
        .iter()
        .find_map(|(_, ty)| match ty {
            Ty::Fn(function) if function.param_names == ["n"] => Some(function.clone()),
            Ty::Con(..)
            | Ty::Fn(_)
            | Ty::Param(_)
            | Ty::App(..)
            | Ty::Rigid { .. }
            | Ty::Refined(_) => None,
        })
        .unwrap_or_else(|| panic!("independent lambda type missing: {out:#?}"));
    assert!(!independent_fn.is_dependent(), "{independent_fn:#?}");
    // 依存する効果を持つ関数値を呼ぶ側（直接呼び出しとパイプ）。
    let caller = r#"import Benitoite.Unofficial.Failure
function make() -> function(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where v = n]
  return lambda(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where v = n]
    return n
  end lambda
end function
function caller() -> Integer uses Failure.Fail[refinement(v: Integer) where v = 5]
  bind f <- make()
  return f(n: 5)
end function
function main() -> Unit
  ()
end function"#;
    // 関数値の呼び出しとパイプは、Lean の実入口が引数の下の潜在の効果を
    // 束縛した変数のまま比べて断る。処理系も受理せず E0514 で断る（P1）。
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", caller)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == Some(C::E0514)
            && diagnostic.helps.iter().any(|help| help.message == "use an explicit lambda instead of partial application, call a named function directly, or make the failure type independent of its arguments")),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let pipe = caller.replace(
        "bind f <- make()
  return f(n: 5)",
        "bind f <- make()
  return 5 |> f",
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &pipe)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == Some(C::E0514)
            && diagnostic.helps.iter().any(|help| help.message == "use an explicit lambda instead of partial application, call a named function directly, or make the failure type independent of its arguments")),
        "{diagnostics:#?}"
    );
    // 直接の名前付き呼び出しは Lean も受理し、処理系も受理する。
    let direct = r#"import Benitoite.Unofficial.Failure
function choose(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[refinement(v: Integer) where v = value]
  return value
end function
function caller() -> Integer uses Failure.Fail[refinement(v: Integer) where v = 5]
  return choose(value: 5)
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", direct)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

// 関門: 部分適用の結果の関数型の潜在の効果を穴の列へ写し、Lean の実入口が受理する
// 形は受理し、別の Fail が合流する形は E0514 で断る。
#[test]
fn partial_application_carries_dependent_failure_types() {
    let choose = r#"import Benitoite.Unofficial.Failure
function choose(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[refinement(v: Integer) where v = value]
  return value
end function
"#;
    let partial = format!(
        "{choose}function partial() -> function(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[refinement(v: Integer) where v = value]\n  return choose(value: _)\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let fixed_nonvalue = r#"import Benitoite.Unofficial.Failure
function choose2(a: Integer, b: Integer) -> refinement(v: Integer) where v = b uses Failure.Fail[refinement(v: Integer) where v = b]
  return b
end function
function wrap(x: Integer) -> function(b: Integer) -> refinement(v: Integer) where v = b uses Failure.Fail[refinement(v: Integer) where v = b]
  return choose2(a: x + 1, b: _)
end function
function main() -> Unit
  ()
end function"#;
    let reordered = r#"import Benitoite.Unofficial.Failure
function choose3(x: Integer, y: Integer) -> refinement(v: Integer) where v = y uses Failure.Fail[refinement(v: Integer) where v = y]
  return y
end function
function wrap() -> function(y: Integer, x: Integer) -> refinement(v: Integer) where v = y uses Failure.Fail[refinement(v: Integer) where v = y]
  return choose3(y: _, x: _)
end function
function main() -> Unit
  ()
end function"#;
    let bound_partial = r#"import Benitoite.Unofficial.Failure
function choose(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[refinement(v: Integer) where v = value]
  return value
end function
function wrap() -> function(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[refinement(v: Integer) where v = value]
  bind g <- choose
  return g(value: _)
end function
function main() -> Unit
  ()
end function"#;
    for source in [partial.as_str(), fixed_nonvalue, reordered, bound_partial] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{source}\n{diagnostics:#?}"
        );
    }
    // 固定の引数が別の Fail を起こす合流は断る（Lean の実入口でも拒否）。
    let join = r#"import Benitoite.Unofficial.Failure
function neg(x: refinement(v: Integer) where v < 0) -> Integer uses Failure.Fail[refinement(v: Integer) where v < 0]
  return Failure.raise(error: x)
end function
function choose2(a: Integer, b: Integer) -> refinement(v: Integer) where v = b uses Failure.Fail[refinement(v: Integer) where v = b]
  return b
end function
function wrap() -> function(b: Integer) -> refinement(v: Integer) where v = b uses Failure.Fail[refinement(v: Integer) where v = b]
  return choose2(a: neg(x: -1), b: _)
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", join)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0514)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    // 基の型が同じで篩だけが違う合流は、失敗の型を Failure.Fail[...] で示す。
    let refined_join = r#"import Benitoite.Unofficial.Failure
function pos(x: refinement(v: Integer) where 0 < v) -> Integer uses Failure.Fail[refinement(v: Integer) where 0 < v]
  return Failure.raise(error: x)
end function
function neg(x: refinement(v: Integer) where v < 0) -> Integer uses Failure.Fail[refinement(v: Integer) where v < 0]
  return Failure.raise(error: x)
end function
function both(flag: Boolean) -> Integer
  if flag then
    return pos(x: 1)
  else
    return neg(x: -1)
  end if
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", refined_join)], false);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0514))
        .unwrap_or_else(|| panic!("{diagnostics:#?}"));
    assert!(
        diagnostic.message.contains("Failure.Fail[")
            && diagnostic
                .message
                .contains("refinement(v: Integer) where 0 < v")
            && diagnostic
                .message
                .contains("refinement(v: Integer) where v < 0"),
        "{diagnostic:#?}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic
            .notes
            .iter()
            .any(|note| note
                == "the failure types have the same base type; their refinements differ")),
        "{diagnostics:#?}"
    );
}

// 関門: 部分適用の失敗の型は不変なので頂上の篩を落とさず、固定の引数を読む型は
// Lean の部分適用の規則で受理されないため、写せない形として E0514 で断る。
#[test]
fn partial_application_failure_type_keeps_fixed_filter() {
    let fail_at = r#"import Benitoite.Unofficial.Failure
function failAt(a: Integer, b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = a]
  ()
end function
"#;
    let top = format!(
        "{fail_at}function make() -> function(b: Integer) -> Unit uses Failure.Fail[Integer]\n  return failAt(a: 1, b: _)\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &top)], false);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0514))
        .unwrap_or_else(|| panic!("{diagnostics:#?}"));
    assert!(
        diagnostic
            .message
            .contains("Failure.Fail[refinement(v: Integer) where v = a]"),
        "{diagnostic:#?}"
    );
    assert!(
        diagnostic
            .notes
            .iter()
            .any(|note| note == "the failure type mentions `a`, which partial application fixes"),
        "{diagnostic:#?}"
    );
    assert!(
        diagnostic.helps.iter().any(|help| help.message
            == "use an explicit lambda instead of partial application, call a named function directly, or make the failure type independent of its arguments"),
        "{diagnostic:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let refined = top.replace(
        "function make() -> function(b: Integer) -> Unit uses Failure.Fail[Integer]",
        "function make() -> function(b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = 1]",
    );
    // 固定の引数を読む失敗の型は、値を項へ置き換えても Lean の部分適用の規則で
    // 受理されない（ValsTel が固定の引数を変数へ束縛し、Eff.Covers の失敗の型が合わない）。
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &refined)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0514)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let list = r#"import Benitoite.Unofficial.Failure
function failList(a: Integer, b: Integer) -> Unit uses Failure.Fail[List[refinement(v: Integer) where v = a]]
  ()
end function
function make() -> function(b: Integer) -> Unit uses Failure.Fail[List[refinement(v: Integer) where v = 1]]
  return failList(a: 1, b: _)
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", list)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0514)),
        "{diagnostics:#?}"
    );
    // 引数に依存しない失敗の型は Lean も受理する。
    let independent = r#"import Benitoite.Unofficial.Failure
function failAt(a: Integer, b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where 0 < v]
  ()
end function
function make() -> function(b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where 0 < v]
  return failAt(a: 1, b: _)
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", independent)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let nonvalue = r#"import Benitoite.Unofficial.Failure
function failAt(a: Integer, b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = a]
  ()
end function
function make(x: Integer) -> function(b: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = 1]
  return failAt(a: x + 1, b: _)
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", nonvalue)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0514)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 関門: 依存する失敗の型を持つ関数へのパイプは Lean と同じく E0514 で断り、
// 名前付きの直接呼び出しは受理する。
#[test]
fn direct_pipe_with_dependent_failure_is_rejected_like_lean() {
    let pipe = r#"import Benitoite.Unofficial.Failure
function failAt(n: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = n]
  ()
end function
function caller() -> Unit uses Failure.Fail[refinement(v: Integer) where v = 1]
  1 |> failAt
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", pipe)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == Some(C::E0514)
            && diagnostic.helps.iter().any(|help| help.message == "use an explicit lambda instead of partial application, call a named function directly, or make the failure type independent of its arguments")),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let direct = pipe.replace("1 |> failAt", "failAt(n: 1)");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &direct)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

// 関門: 名前付きの直接の呼出しの合流の E0514 は、部分適用・パイプ・関数値の呼出しの案内ではなく、
// 失敗の節で変換して合流する基準の案内のままである。
#[test]
fn direct_named_join_keeps_convert_help() {
    let source = r#"import Benitoite.Unofficial.Failure
function failAt(a: Integer) -> Unit uses Failure.Fail[refinement(v: Integer) where v = a]
  ()
end function
function failS() -> Unit uses Failure.Fail[String]
  ()
end function
function join(c: Boolean) -> Unit
  if c then
    failAt(a: 1)
  else
    failS()
  end if
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == Some(C::E0514)
            && diagnostic.helps.iter().any(|help| help.message
                == "convert errors explicitly in a failure clause before joining effects")
            && diagnostic.helps.iter().all(|help| help.message
                != "use an explicit lambda instead of partial application, call a named function directly, or make the failure type independent of its arguments")),
        "{diagnostics:#?}"
    );
}

// 関門: 未確定の局所を文脈から除く判定は、型変数を作った節ではなく、その型変数に
// 型の制約が付いているかで決める。制約の無い節内の局所は除いて受理し、
// 制約の付いた未確定の局所は残して E0407 で断る。
#[test]
fn unresolved_context_removal_uses_constraints_not_clause() {
    let handle_unused = r#"effect Ping
  function ping() -> Unit
end effect
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f() -> Unit
  handle
    ping()
  with
    case ping() ->
      bind unused <- []
      needPositive(n: 1)
      resume(())
  end handle
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", handle_unused)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let handle_constrained =
        handle_unused.replace("bind unused <- []", "bind unused <- Set.empty()");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &handle_constrained)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0407)),
        "{diagnostics:#?}"
    );
    let outside_constrained = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f() -> Unit
  bind unused <- Set.empty()
  needPositive(n: 1)
  ()
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", outside_constrained)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0407)),
        "{diagnostics:#?}"
    );
}

// 関門: 制約の付いた型変数が複合型へ結ばれたときも、その中の型変数に印が伝わり、
// 未確定の局所を文脈から除く候補にしない。
#[test]
fn unresolved_context_removal_propagates_constraints_through_bindings() {
    let source = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f() -> Unit
  bind unused <- []
  if unused = unused then
    ()
  end if
  needPositive(n: 1)
  ()
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0407)),
        "{diagnostics:#?}"
    );
    let handle = r#"effect Ping
  function ping() -> Unit
end effect
function f() -> Unit
  handle
    ping()
  with
    case ping() ->
      bind unused <- []
      if unused = unused then
        ()
      end if
      resume(())
  end handle
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", handle)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0407)),
        "{diagnostics:#?}"
    );
}

// 関門: 本体の定数の除数はリテラル・括弧・負号・加減・定数の div/mod を畳み、積は畳まない。
#[test]
fn body_constant_divisors_fold_without_products() {
    let rows = [
        ("-(3)", "x mod -3", true),
        ("(1 + 5)", "x mod 6", true),
        ("(2 * 3)", "x mod 6", false),
    ];
    for (divisor, relation, accepted) in rows {
        let source = format!(
            "function f(x: Integer) -> refinement(v: Integer) where v = {relation}\n  return x mod {divisor}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        if accepted {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{source}\n{diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{source}\n{diagnostics:#?}"
            );
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{source}\n{diagnostics:#?}"
        );
    }
}

fn collect_result_data_in_term(term: &Term, out: &mut Vec<Vec<crate::types::refine::ErasedTy>>) {
    use crate::types::refine::{LogicBuiltin, SymbolRef};
    match term {
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => {}
        Term::Field(_, a) | Term::Measure(_, a) | Term::Neg(a) | Term::Scale(_, a) => {
            collect_result_data_in_term(a, out)
        }
        Term::Add(a, b) => {
            collect_result_data_in_term(a, out);
            collect_result_data_in_term(b, out);
        }
        Term::ListValue(items) | Term::SetValue(items) => {
            for item in items.iter().flatten() {
                collect_result_data_in_term(item, out);
            }
        }
        Term::MapValue { keys, values } => {
            for item in keys.iter().chain(values).flatten() {
                collect_result_data_in_term(item, out);
            }
        }
        Term::DataValue { fields, .. } => {
            for item in fields.iter().flatten() {
                collect_result_data_in_term(item, out);
            }
        }
        Term::App { head, arguments } => {
            if matches!(head.symbol, SymbolRef::Builtin(LogicBuiltin::ListAt))
                && let Some((_, args)) = &head.sig.result_data
            {
                out.push(args.clone());
            }
            for item in arguments.iter().flatten() {
                collect_result_data_in_term(item, out);
            }
        }
    }
}

fn collect_result_data_in_pred(pred: &Pred, out: &mut Vec<Vec<crate::types::refine::ErasedTy>>) {
    let mut terms = Vec::new();
    let mut preds = vec![pred];
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(a, b) | Pred::Le(a, b) | Pred::Lt(a, b) | Pred::ObsEq(_, a, b) => {
                terms.push(a);
                terms.push(b);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(a, b) | Pred::Or(a, b) => {
                preds.push(a);
                preds.push(b);
            }
            Pred::Not(a) => preds.push(a),
        }
    }
    for term in terms {
        collect_result_data_in_term(term, out);
    }
}

fn collect_result_data_in_ty(ty: &Ty, out: &mut Vec<Vec<crate::types::refine::ErasedTy>>) {
    match ty {
        Ty::Con(_, args, _) | Ty::App(_, args) => {
            for arg in args {
                collect_result_data_in_ty(arg, out);
            }
        }
        Ty::Fn(function) => {
            for param in &function.params {
                collect_result_data_in_ty(param, out);
            }
            collect_result_data_in_ty(&function.ret, out);
            for failure in &function.effects.failures {
                collect_result_data_in_ty(failure, out);
            }
        }
        Ty::Refined(refined) => {
            collect_result_data_in_ty(refined.base(), out);
            collect_result_data_in_pred(refined.pred(), out);
        }
        Ty::Param(_) | Ty::Rigid { .. } => {}
    }
}

fn checked_list_at_result_data(out: &TypeckOutput) -> Vec<Vec<crate::types::refine::ErasedTy>> {
    let mut result = Vec::new();
    for obligation in &out.refine_obligations {
        collect_result_data_in_ty(&obligation.from, &mut result);
        collect_result_data_in_ty(&obligation.to, &mut result);
        if let Some(value) = &obligation.value {
            collect_result_data_in_term(value, &mut result);
        }
        for entry in &obligation.ctx {
            match entry {
                crate::typeck::OutCtxEntry::Binding { ty, .. }
                | crate::typeck::OutCtxEntry::Arg { ty, .. } => {
                    collect_result_data_in_ty(ty, &mut result)
                }
                crate::typeck::OutCtxEntry::Fact { pred, .. } => {
                    collect_result_data_in_pred(pred, &mut result)
                }
            }
        }
    }
    result
}

// 関門: 実際のプログラムを検査して処理系の作った listAt の resultData の tvar の番号を読む。
// 外の型パラメータ T の関数の中の型パラメータ U の handle の節では、T は節の分だけ内側へずれ、
// U は節の番号のままになる。guard の中の match・部分適用の固定の引数・try … die のメッセージの
// 中の match でも同じである。
#[test]
fn checked_handle_list_pattern_result_data_uses_clause_offsets() {
    let source = r#"data Crate[T]
  Crate(T)
end data
record Bag
  items: List[Integer]
end record
effect Emit
  function emit[U](value: List[Crate[U]]) -> Unit
end effect
function needCrateT[T](c: refinement(v: Crate[T]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function needCrateU[U](c: refinement(v: Crate[U]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function needTwo(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit
  ()
end function
function handleCrates[T](outer: List[Crate[T]], counted: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit
  handle
    emit(value: [])
  with
    case emit(items) ->
      match outer with
      case [] -> resume(())
      case [x, ..rest] ->
        match x with
        case Crate(v) ->
          needCrateT(c: x)
          match items with
          case [] -> resume(())
          case [y, ..rest2] ->
            match y with
            case Crate(w) ->
              needCrateU(c: y)
              bind b <- Bag(items: counted)
              needTwo(xs: Bag.items(b))
              resume(())
            end match
          end match
        end match
      end match
  end handle
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let data = checked_list_at_result_data(&out);
    let inner = vec![crate::types::refine::ErasedTy::TVar(0)];
    let outer = vec![crate::types::refine::ErasedTy::TVar(1)];
    assert!(
        data.contains(&inner) && data.contains(&outer),
        "listAt resultData args: {data:#?}"
    );
    let check = |source: &str, label: &str| {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{label}: {diagnostics:#?}"
        );
        let data = checked_list_at_result_data(&out);
        assert!(
            data.contains(&inner) && data.contains(&outer),
            "{label}: listAt resultData args: {data:#?}"
        );
    };
    let guard = r#"data Crate[T]
  Crate(T)
end data
effect Emit
  function emit[U](value: List[Crate[U]]) -> Boolean
end effect
function needCrateT[T](c: refinement(v: Crate[T]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function needCrateU[U](c: refinement(v: Crate[U]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function guardCrates[T](outer: List[Crate[T]]) -> Boolean
  return handle
    emit(value: [])
  with
    case emit(items) ->
      resume(
        match outer with
        case [x, ..rest] if (match items with
          case [] -> false
          case [y, ..rest2] ->
            match y with
            case Crate(w) ->
              block
                needCrateU(c: y)
                true
              end block
            end match
          end match) ->
          match x with
          case Crate(v) ->
            block
              needCrateT(c: x)
              true
            end block
          end match
        case _ -> false
        end match
      )
  end handle
end function
function main() -> Unit
  bind _ <- guardCrates(outer: [])
  ()
end function"#;
    check(guard, "guard");
    let partial_arg = r#"data Crate[T]
  Crate(T)
end data
effect Emit
  function emit[U](value: List[Crate[U]]) -> Unit
end effect
function needCrateT[T](c: refinement(v: Crate[T]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function needCrateU[U](c: refinement(v: Crate[U]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function consume(flag: Boolean, other: function() -> Unit) -> Unit
  other()
end function
function partialCrates[T](outer: List[Crate[T]]) -> Unit
  handle
    emit(value: [])
  with
    case emit(items) ->
      bind g <- consume(flag: match outer with
        case [] -> false
        case [x, ..rest] ->
          match x with
          case Crate(v) ->
            match items with
            case [] -> false
            case [y, ..rest2] ->
              match y with
              case Crate(w) ->
                block
                  needCrateT(c: x)
                  needCrateU(c: y)
                  true
                end block
              end match
            end match
          end match
        end match, other: _)
      bind _ <- g(other: lambda() return () end lambda)
      resume(())
  end handle
end function
function main() -> Unit
  ()
end function"#;
    check(partial_arg, "partial argument");
    let die_message = r#"import Benitoite.Unofficial.IO.Process
data Crate[T]
  Crate(T)
end data
effect Emit
  function emit[U](value: List[Crate[U]]) -> Unit
end effect
function needCrateT[T](c: refinement(v: Crate[T]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function needCrateU[U](c: refinement(v: Crate[U]) where Crate.isCrate(value: v)) -> Unit
  ()
end function
function dieCrates[T](outer: List[Crate[T]], r: Result[Unit, String]) -> Unit uses Process.Exit
  handle
    emit(value: [])
  with
    case emit(items) ->
      bind _ <- try r or die(match outer with
        case [] -> "empty"
        case [x, ..rest] ->
          match x with
          case Crate(v) ->
            match items with
            case [] -> "empty items"
            case [y, ..rest2] ->
              match y with
              case Crate(w) ->
                block
                  needCrateT(c: x)
                  needCrateU(c: y)
                  "done"
                end block
              end match
            end match
          end match
        end match)
      resume(())
  end handle
end function
function main() -> Unit
  ()
end function"#;
    check(die_message, "die message");
}

// 関門: 消した型の型変数の番号は交換の書き出しと同じ写し（実装の並べ替えと節の型パラメータの
// 内側へのずれ）で作る。
#[test]
fn erased_type_indices_follow_exchange_order_and_clause_binders() {
    use crate::types::refine::ErasedTy;
    let data = TyCon::Adt(BindingId(9));
    let outer = NodeId(5);
    let inner = NodeId(7);
    let ty = ITy::Con(
        data,
        vec![
            ITy::Param(0),
            ITy::Param(1),
            ITy::Rigid {
                clause: outer,
                index: 1,
            },
            ITy::Rigid {
                clause: inner,
                index: 2,
            },
        ],
        RangeIndex::TOP,
    );
    let erased =
        crate::typeck::refine_ctx::erased_ty_for_test(&[2, 0, 1], &[(outer, 2), (inner, 3)], &ty);
    assert_eq!(
        erased,
        ErasedTy::Data {
            name: "data:9".into(),
            arguments: vec![
                ErasedTy::TVar(7),
                ErasedTy::TVar(5),
                ErasedTy::TVar(4),
                ErasedTy::TVar(2),
            ],
        }
    );
}

// 関門: 多相の関数へ空のリストを渡し、義務の型の型変数を確定させて判定を続ける形。制約の無い型変数は既定化して
// takeEmpty を受理し、長さ 1 を求める takeNonEmpty は E0474 で断る。
#[test]
fn polymorphic_empty_list_argument_defaults_and_rejects() {
    let take_empty = r#"function takeEmpty[U](xs: List[Integer], acc: refinement(a: List[U]) where List.length(a) = 0) -> Unit
  ()
end function
function main() -> Unit
  takeEmpty(xs: [1], acc: [])
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", take_empty)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let take_nonempty = take_empty
        .replace("List.length(a) = 0", "List.length(a) = 1")
        .replace("takeEmpty", "takeNonEmpty");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &take_nonempty)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let unrefined = r#"function takeEmpty[U](xs: List[Integer], acc: List[U]) -> Unit
  ()
end function
function main() -> Unit
  takeEmpty(xs: [1], acc: [])
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", unrefined)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let identity = r#"function takeEmpty[U](xs: List[Integer], acc: List[U]) -> Unit
  ()
end function
function identity[T](x: T) -> T
  return x
end function
function main() -> Unit
  takeEmpty(xs: [1], acc: identity(x: []))
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", identity)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let refined_identity = identity.replace(
        "acc: List[U]",
        "acc: refinement(a: List[U]) where List.length(a) = 0",
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &refined_identity)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

// 関門: 注釈付きの束縛ならリストのリテラルを束縛できる。
#[test]
fn annotated_list_literal_binding_is_accepted() {
    let source = r#"function needLen(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit
  ()
end function
function f() -> Unit
  bind ys: refinement(v: List[Integer]) where List.length(v) = 2 <- [1, 2]
  needLen(xs: ys)
  ()
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

// 今の規則の結合の型が頂上に篩を持てば、候補で置き換えない。
#[test]
fn candidate_join_does_not_replace_a_refined_current_join() {
    let source = r#"function need(k: refinement(v: Integer) where 0 <= v) -> Integer
  return k
end function
function f(n: Integer, x: refinement(v: Integer) where v <= n, y: refinement(v: Integer) where v <= n, z: Integer, c: Boolean) -> refinement(v: Integer) where v <= n
  if 0 <= x and 0 <= y then
    bind m <- if c then x else y end if
    bind _ <- need(k: if z >= 0 then z else 0 end if)
    return m
  end if
  return n
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(
        out.join_guides.iter().count(),
        1,
        "only the need argument join"
    );
}

// 偽の枝の束縛を、枝を型付けた後の文脈に含める（真の枝と揃える）。
#[test]
fn candidate_join_uses_bindings_from_both_branch_contexts() {
    let source = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f(x: Integer) -> Integer
  bind y <- if x < 1 then
    1
  else
    bind w: refinement(v: Integer) where v = x <- x
    w
  end if
  needPositive(n: y)
  return y
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(out.join_guides.iter().count(), 1);
}

// 候補の照会が上限をちょうど使い切ったら、残りの枝を確かめずに候補を採らない。
#[test]
fn candidate_join_rejects_when_a_query_exhausts_the_limit_before_later_branches() {
    let source = r#"function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
@proofSteps(48)
function pickOne(c: Boolean) -> Integer
  bind y <- if c then 1 else 2 end if
  needPositive(n: y)
  return y
end function
function main() -> Unit
  ()
end function"#;
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0475)),
        "{diagnostics:#?}"
    );
    assert!(out.join_guides.iter().next().is_none());
    assert_eq!(out.refine_results.len(), 1, "{:#?}", out.refine_results);
}
