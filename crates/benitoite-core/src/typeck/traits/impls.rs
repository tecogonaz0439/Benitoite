//! 実装の形・一貫性・上位の辞書・メソッドの型を検査する（設計書 02-05「Implementation checks」）。
use super::{
    class_name,
    collect::{show, show_with_ranges},
    solve,
};
use crate::base::{BindingId, Span};
use crate::diag::{DiagBuilder, DiagCode};
use crate::syntax::ast::{ImplDecl, Item, TypeParamDecl, TypeParamKind};
use crate::typeck::{
    context::{lift, reason},
    decls::{Decls, scheme, unit},
    infer::{IClassArg, ReasonKind},
    solve::Solver,
};
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet};

/// 実装が範囲パラメータを持つか（`implement[range R: k] C[O[R]]`）。
pub(super) fn is_ranged(d: &Decls<'_>, id: crate::base::NodeId) -> bool {
    d.out.impls.get(id).is_some_and(|i| !i.ranges.is_empty())
}
pub(super) fn invalid(d: &Decls<'_>, i: &ImplDef) -> bool {
    d.invalid.contains(&i.class) || i.methods.iter().any(|m| d.invalid.contains(m))
}
fn mark(d: &mut Decls<'_>, i: &ImplDef) {
    for m in &i.methods {
        d.invalid.insert(*m);
    }
}
fn head_scheme(i: &ImplDef) -> Scheme {
    let mut s = scheme(vec![], unit());
    s.type_params = i.type_params.clone();
    s.class_constraints = i.class_constraints.clone();
    s
}
fn target_ty(i: &ImplDef) -> Ty {
    match &i.target {
        TypeArg::Ty(t) => t.clone(),
        TypeArg::Head(TyHead::Con(c)) => {
            Ty::Con(*c, vec![], crate::types::builtin::RangeIndex::TOP)
        }
        TypeArg::Head(TyHead::Param(i)) => Ty::App(*i, vec![]),
    }
}
pub(super) fn check(d: &mut Decls<'_>) {
    let mut seen = BTreeMap::new();
    // 頭部が全て揃ってから上位の実装を解くので、宣言の前後は実装の選択に影響しない。
    for ast in d.asts {
        for top in &ast.decls {
            if let Item::Impl(source) = &top.item
                && let Some(i) = d.out.impls.get(source.id).cloned()
            {
                let before = d.diagnostics.len();
                if !invalid(d, &i) {
                    check_shape(d, source, &i);
                }
                let s = head_scheme(&i);
                let ty = show(d, &s, &target_ty(&i));
                let class = class_name(d, i.class);
                let mut orphan = false;
                if !invalid(d, &i) && d.diagnostics.len() == before {
                    let class_module = d.resolved.bindings.get(i.class).map(|b| b.module);
                    let type_module = match i.target_con {
                        TyCon::Adt(id) | TyCon::External(id) => {
                            d.resolved.bindings.get(id).map(|b| b.module)
                        }
                        TyCon::Builtin(id) => id.def().and_then(|b| {
                            d.modules
                                .modules
                                .iter()
                                .find(|m| {
                                    m.name
                                        .0
                                        .iter()
                                        .map(String::as_str)
                                        .eq(std::iter::once("Benitoite")
                                            .chain(b.module.iter().copied()))
                                })
                                .map(|m| m.id)
                        }),
                    };
                    if Some(i.module) != class_module && Some(i.module) != type_module {
                        orphan = true;
                        let mut diag = DiagBuilder::new(DiagCode::E0701)
                            .arg("trait_name", &class)
                            .arg("ty", &ty)
                            .primary(source.span);
                        if let Some(span) = d.resolved.bindings.get(i.class).and_then(|b| b.span) {
                            diag = diag.secondary(span, "trait_decl");
                        }
                        if let TyCon::Adt(id) | TyCon::External(id) = i.target_con
                            && let Some(span) = d.resolved.bindings.get(id).and_then(|b| b.span)
                        {
                            diag = diag.secondary(span, "type_decl");
                        }
                        d.diagnostics.push(diag.build());
                    }
                }
                // 型構成子を決められない対象には表の鍵を作らない。出力の仮の target_con を
                // 本物の Unit の実装と比較すると、対象の誤りから重なりの診断が派生する（02-05「Error reporting and continuing checking」）。
                // 孤立した実装を標準ライブラリの実装と比べると、標準ライブラリの
                // 位置に E0702 が派生するので、照合も登録もしない（設計書 02-05「Error reporting and continuing checking」）。
                if !orphan && let Some(con) = solve::target_con(&i) {
                    if let Some(span) = seen.get(&(i.class, con)) {
                        d.diagnostics.push(
                            DiagBuilder::new(DiagCode::E0702)
                                .arg("trait_name", &class)
                                .arg("ty", &ty)
                                .primary(source.span)
                                .secondary(*span, "other")
                                .build(),
                        );
                    } else {
                        seen.insert((i.class, con), source.span);
                    }
                }
                if before != d.diagnostics.len() {
                    mark(d, &i);
                }
            }
        }
    }
    let table = solve::table(d);
    for ast in d.asts {
        for top in &ast.decls {
            if let Item::Impl(source) = &top.item
                && let Some(mut i) = d.out.impls.get(source.id).cloned()
                && !invalid(d, &i)
            {
                let before = d.diagnostics.len();
                let s = head_scheme(&i);
                if let Some(t) = d.out.traits.get(i.class).cloned() {
                    let arg = match &i.target {
                        TypeArg::Ty(t) => IClassArg::Ty(lift(t)),
                        TypeArg::Head(TyHead::Con(c)) => IClassArg::Con(*c),
                        TypeArg::Head(TyHead::Param(p)) => {
                            IClassArg::Head(crate::typeck::infer::IHead::Param(*p))
                        }
                    };
                    for sup in t.supers {
                        let mut parts = 0;
                        let resolution = solve::resolve(
                            d,
                            &Solver::default(),
                            &s,
                            &table,
                            sup,
                            &arg,
                            &mut parts,
                        );
                        if matches!(resolution, Err(solve::Failure::Limit)) {
                            d.diagnostics.push(
                                DiagBuilder::new(DiagCode::E0715)
                                    .arg("trait_name", class_name(d, sup))
                                    .arg("ty", show(d, &s, &target_ty(&i)))
                                    .arg("limit", crate::typeck::limits::MAX_DICT_WORK.to_string())
                                    .primary(source.span)
                                    .help("reduce")
                                    .build(),
                            );
                            continue;
                        }
                        let r = reason(source.span, ReasonKind::ImplSuper { class: sup });
                        let scope = d.scopes.get(&source.id).cloned().unwrap_or_default();
                        let dict = resolution.ok().and_then(|resolution| {
                            solve::check_bounds(d, i.module, &scope, &s, &resolution, &r, None)
                                .is_empty()
                                .then_some(resolution.dict)
                        });
                        if let Some(dict) = dict {
                            i.supers.push(dict);
                        } else {
                            d.diagnostics.push(
                                DiagBuilder::new(DiagCode::E0704)
                                    .arg("trait_name", &t.name)
                                    .arg("supertrait", class_name(d, sup))
                                    .arg("ty", show(d, &s, &target_ty(&i)))
                                    .primary(source.span)
                                    .build(),
                            );
                        }
                    }
                    check_methods(d, source, &i);
                }
                d.out.impls.insert(i.decl, i.clone());
                if before != d.diagnostics.len() {
                    mark(d, &i);
                }
            }
        }
    }
}
/// 範囲パラメータを持つ実装の頭の形を検査する。形は `implement[range R: k] C[O[R]]` に限る。
/// 範囲パラメータは一つで型パラメータを持たず、対象は範囲の添字がその変数そのものの標準の型である。
/// メソッドは自身の範囲パラメータを持たず、型クラスは上位の型クラスを持たない（設計書 01-06「Type classes (first release)」、
/// 02-05「Implementation checks」）。範囲パラメータを持たない実装では何もしないで `false` を返す。
fn check_ranged_shape(d: &mut Decls<'_>, source: &ImplDecl, i: &ImplDef) -> bool {
    let ranges: Vec<&TypeParamDecl> = source
        .type_params
        .iter()
        .filter(|p| matches!(p.kind, TypeParamKind::Range(_)))
        .collect();
    let Some(first) = ranges.first() else {
        return false;
    };
    let shaped = ranges.len() == 1
        && source.type_params.len() == 1
        && matches!(&i.target, TypeArg::Ty(Ty::Con(_, args, ix))
            if args.is_empty() && *ix == crate::types::builtin::RangeIndex::var(0));
    if !shaped {
        let at = ranges.get(1).unwrap_or(first);
        d.diagnostics.push(
            DiagBuilder::new(DiagCode::E0345)
                .primary(at.name.span)
                .note("impl_shape")
                .build_variant("impl_form_message"),
        );
        return true;
    }
    if d.out
        .traits
        .get(i.class)
        .is_some_and(|t| !t.supers.is_empty())
    {
        d.diagnostics.push(
            DiagBuilder::new(DiagCode::E0345)
                .primary(first.name.span)
                .note("impl_supers")
                .build_variant("impl_form_message"),
        );
    }
    for f in &source.fns {
        for p in &f.decl.type_params {
            if matches!(p.kind, TypeParamKind::Range(_)) {
                d.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0345)
                        .primary(p.name.span)
                        .note("impl_method")
                        .build_variant("impl_method_message"),
                );
            }
        }
    }
    true
}
fn check_shape(d: &mut Decls<'_>, source: &ImplDecl, i: &ImplDef) {
    if check_ranged_shape(d, source, i) {
        return;
    }
    let mut used = BTreeSet::new();
    let valid = match &i.target {
        TypeArg::Ty(Ty::Con(_, args, _)) => args.iter().all(|t| {
            if let Ty::Param(p) = t {
                used.insert(*p)
            } else {
                false
            }
        }),
        TypeArg::Head(TyHead::Con(_)) => true,
        TypeArg::Ty(_) | TypeArg::Head(TyHead::Param(_)) => false,
    };
    if !valid {
        if solve::target_con(i).is_none() {
            d.invalid_impl_targets.insert(i.class);
        }
        d.diagnostics.push(
            DiagBuilder::new(DiagCode::E0712)
                .arg("ty", show(d, &head_scheme(i), &target_ty(i)))
                .primary(source.target.span())
                .help("form")
                .build(),
        );
        return;
    }
    for (index, (_, decl)) in i.type_params.iter().zip(&source.type_params).enumerate() {
        if !used.contains(&u32::try_from(index).unwrap_or(u32::MAX)) {
            d.diagnostics.push(
                DiagBuilder::new(DiagCode::E0713)
                    .arg("param", &decl.name.text)
                    .primary(decl.name.span)
                    .build(),
            );
        }
    }
}
fn check_methods(d: &mut Decls<'_>, source: &ImplDecl, i: &ImplDef) {
    let Some(t) = d.out.traits.get(i.class).cloned() else {
        return;
    };
    for (method, implementation) in t.methods.iter().zip(&i.methods) {
        if d.invalid.contains(method) || d.invalid.contains(implementation) {
            continue;
        }
        let Some(expected) = d.out.decl_types.get(*method).cloned() else {
            continue;
        };
        let Some(found) = d.out.decl_types.get(*implementation).cloned() else {
            continue;
        };
        let offset = u32::try_from(i.type_params.len()).unwrap_or(u32::MAX);
        let mut args = vec![i.target.clone()];
        for (j, p) in expected.type_params.iter().skip(1).enumerate() {
            let index = offset.saturating_add(u32::try_from(j).unwrap_or(u32::MAX));
            args.push(match p.kind {
                ParamKind::Value => TypeArg::Ty(Ty::Param(index)),
                ParamKind::Ctor { .. } => TypeArg::Head(TyHead::Param(index)),
            });
        }
        let params: Vec<_> = expected
            .params
            .iter()
            .map(|t| t.subst(&args, &[]))
            .collect();
        let ret = expected.ret.subst(&args, &[]);
        let constraints: Vec<_> = expected
            .class_constraints
            .iter()
            .skip(1)
            .map(|c| ClassConstraint {
                param: offset.saturating_add(c.param.saturating_sub(1)),
                class: c.class,
            })
            .collect();
        let own = found.type_params.iter().skip(i.type_params.len());
        let expected_own = expected.type_params.iter().skip(1);
        let same_params = own.clone().count() == expected_own.clone().count()
            && own
                .zip(expected_own)
                .all(|(a, b)| a.kind == b.kind && a.builtin == b.builtin);
        // メソッド自身の範囲パラメータは、宣言の順を番号とする。実装が同じ個数・
        // 同じ種類を同じ順で宣言しているかを、型の照合とは独立に確かめる
        // （設計書 02-05「Implementation checks」）。名前は位置で対応させるので比べない。
        // 範囲で量化した実装のメソッドの範囲の列は、実装の範囲パラメータを先に含む。メソッド自身の
        // 範囲パラメータはその後ろに並ぶので、実装の分を除いて比べる（設計書 01-06「Type classes (first release)」）。
        let own_ranges = |found: &crate::types::signature::RangeSignature| {
            found.kinds.get(i.ranges.len()..).unwrap_or(&[]).to_vec()
        };
        let same_ranges = match (
            d.out.range_signatures.get(*method),
            d.out.range_signatures.get(*implementation),
        ) {
            (Some(declared), Some(found)) => declared.kinds == own_ranges(found),
            (None, None) => true,
            (None, Some(found)) => own_ranges(found).is_empty(),
            (Some(_), None) => false,
        };
        let same_constraints = found
            .class_constraints
            .iter()
            .skip(i.class_constraints.len())
            .copied()
            .collect::<Vec<_>>()
            == constraints;
        let valid = same_ranges
            && same_params
            && same_constraints
            && found.effect_params.len() == expected.effect_params.len()
            && params.len() == found.params.len()
            && params.iter().zip(&found.params).all(|(a, b)| a == b)
            && ret == found.ret
            && found.no_fail == expected.no_fail
            && found
                .effects
                .is_subset(&expected.effects.subst_types(&args, &[]));
        let same_names = found.param_names == expected.param_names;
        if !valid || !same_names {
            let span = source
                .fns
                .iter()
                .find(|f| d.binding(f.decl.id) == Some(*implementation))
                .map_or(source.span, |f| f.decl.name.span);
            let expected_ty = Ty::Fn(Box::new(FnTy {
                param_names: expected.param_names.clone(),
                params,
                ret,
                effects: expected.effects,
            }));
            // 置換後の番号は実装の頭部の分に宣言のメソッドの分を続けたもの。
            // 実装のメソッドの名前を使うと、型パラメータ数の違いで対応が崩れる（設計書 02-05「Implementation checks」）。
            let mut expected_names = found.clone();
            expected_names.type_params = i
                .type_params
                .iter()
                .chain(expected.type_params.iter().skip(1))
                .cloned()
                .collect();
            // 範囲パラメータは関数型の表示に現れないので、宣言と実装の範囲の並びを
            // 型の前に添える。個数・種類の食い違いを expected と found で示すためである。
            let expected_ranges = trait_method_ranges(d, i.class, *method)
                .map_or_else(String::new, |params| range_declarations(&params));
            let found_ranges = implementation_ranges(d, source, *implementation);
            // 範囲で量化した実装では、範囲変数の番号の先頭が実装の範囲パラメータなので、その名前で表示する。
            let impl_ranges = d.resolved.range_param_names(source.id);
            let expected_shown = with_ranges(
                &expected_ranges,
                show_with_ranges(d, &expected_names, &expected_ty, &impl_ranges),
            );
            let found_shown = with_ranges(
                &found_ranges,
                show_with_ranges(d, &found, &found.fn_ty(), &impl_ranges),
            );
            let mut diag = DiagBuilder::new(if valid {
                DiagCode::E0454
            } else {
                DiagCode::E0711
            })
            .arg("name", class_name(d, *method))
            .arg("trait_name", &t.name)
            .arg("expected", expected_shown)
            .arg("found", found_shown)
            .primary(span);
            if valid {
                // 実装も呼ぶ側と同じ契約を満たす。局所名への読み替えは行わない
                // （設計書 02-05「Implementation checks」）。
                diag = diag.note("contracts");
                if let Some((index, (expected, found))) = expected
                    .param_names
                    .iter()
                    .zip(&found.param_names)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    diag = diag
                        .arg("index", index.saturating_add(1).to_string())
                        .arg("expected_name", expected)
                        .arg("found_name", found)
                        .note("first_name");
                }
            }
            if let Some(declared) = binding_span(d, *method) {
                diag = diag.secondary(declared, "declared");
            }
            d.diagnostics.push(diag.build());
        }
    }
}

/// 範囲パラメータの宣言を、診断に示す `range R: path` の並びにする。
fn range_declarations(params: &[TypeParamDecl]) -> String {
    params
        .iter()
        .filter_map(|param| match param.kind {
            TypeParamKind::Range(kind) => Some(super::super::text::range_declaration(
                &param.name.text,
                kind,
            )),
            TypeParamKind::Value | TypeParamKind::Ctor { .. } | TypeParamKind::Effect => None,
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// 関数型の表示の前に、範囲パラメータの並びを添える。範囲を持たない署名は変えない。
fn with_ranges(ranges: &str, shown: String) -> String {
    super::super::text::with_range_declarations(ranges, shown)
}

/// 型クラスのメソッドの宣言した範囲パラメータを返す。
fn trait_method_ranges(
    d: &Decls<'_>,
    class: BindingId,
    method: BindingId,
) -> Option<Vec<TypeParamDecl>> {
    d.asts.iter().flat_map(|ast| &ast.decls).find_map(|top| {
        if let Item::Trait(t) = &top.item
            && d.binding(t.id) == Some(class)
        {
            t.methods
                .iter()
                .find(|declared| d.binding(declared.id) == Some(method))
                .map(|declared| declared.type_params.clone())
        } else {
            None
        }
    })
}

/// 実装のメソッドの宣言した範囲パラメータを返す。
fn implementation_ranges(d: &Decls<'_>, source: &ImplDecl, implementation: BindingId) -> String {
    source
        .fns
        .iter()
        .find(|f| d.binding(f.decl.id) == Some(implementation))
        .map_or_else(String::new, |f| range_declarations(&f.decl.type_params))
}

fn binding_span(d: &Decls<'_>, id: BindingId) -> Option<Span> {
    d.resolved.bindings.get(id).and_then(|b| b.span)
}
