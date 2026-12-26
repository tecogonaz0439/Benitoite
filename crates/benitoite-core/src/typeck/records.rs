//! レコードの構築・更新・パターン（設計書 02-05「Constraint generation」）。
use super::{
    context::{Body, reason},
    generate::{decides_refinements_in, equal, flow},
    infer::{IRefinedTy, ITy, Reason, ReasonKind, RefineObligation, ValueCtxEntry, ValueCtxId},
};
use crate::base::{BindingId, Span};
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::syntax::ast::{RecordExpr, RecordPat};
use crate::types::FieldInfo;
use crate::types::refine::{
    self, BinderName, ConName, FieldRef, Pred, Sort, Term, TermVar, ValueEnv,
};
use std::collections::{BTreeMap, BTreeSet};

/// 先頭の篩の層を剥がした型。record の更新の型引数を元の値の型から取るときに使う。
/// 型引数の篩は剥がさない（Lean の `E_RecordUpdate` の `ts` は元の値の型引数である）。
fn strip_top_refinement(ty: &ITy) -> &ITy {
    match ty {
        ITy::Refined(refined) => strip_top_refinement(&refined.base),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => ty,
    }
}

fn fields(ctx: &Body<'_, '_>, id: BindingId) -> Option<(String, Vec<FieldInfo>)> {
    let adt = ctx.decls.out.adts.get(id)?;
    Some((adt.name.clone(), adt.record.clone()?))
}
fn check_field(
    ctx: &mut Body<'_, '_>,
    name: &str,
    record: &str,
    span: Span,
    declared: &[FieldInfo],
    seen: &mut BTreeMap<String, Span>,
) -> Option<usize> {
    if let Some(first) = seen.insert(name.into(), span) {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0430)
                .arg("field", name)
                .primary(span)
                .secondary(first, "first")
                .build(),
        );
    }
    if let Some(i) = declared.iter().position(|f| f.name == name) {
        Some(i)
    } else {
        let mut d = DiagBuilder::new(DiagCode::E0429)
            .arg("name", record)
            .arg("field", name)
            .primary(span);
        let candidates =
            crate::resolve::suggest::candidates(name, declared.iter().map(|f| f.name.as_str()));
        if !candidates.is_empty() {
            d = d.arg(
                "candidates",
                candidates
                    .iter()
                    .map(|n| format!("`{n}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            d = if let [candidate] = candidates.as_slice() {
                d.help_edits(
                    "similar",
                    vec![Edit {
                        span,
                        replacement: candidate.clone(),
                    }],
                )
            } else {
                d.help("similar")
            };
        }
        ctx.diagnostic(d.build());
        None
    }
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
pub(super) fn expr(ctx: &mut Body<'_, '_>, e: &RecordExpr) -> ITy {
    let Some(id) = ctx.decls.reference(e.id) else {
        return ITy::Error;
    };
    let Some((name, fields)) = fields(ctx, id) else {
        return ITy::Error;
    };
    let (_, params, ret) = ctx.instantiate(e.id, e.span, id);
    // 前の欄を参照する欄の位置。この欄の型は、その参照を前の欄の値のスロットへ
    // 写した依存する引数の型で義務を作る（Lean の `ValsTys` が `bindParams Γ as`
    // の下で欄の型を検査する形）。参照しない record では欄の型を具体化しない。
    let dependent_positions: Vec<u32> = match ctx.decls.out.record_field_types.get(id) {
        Some(fields) if !fields.dependent.is_empty() => fields.dependent.clone(),
        _ => Vec::new(),
    };
    let declared_fields =
        super::context::instantiated_field_types(&ctx.decls.out, &ctx.type_args, e.id, id);
    // 前の欄を参照する欄の義務は、全ての欄の `Arg` を積んだ後に作る。
    let mut pending_fields: Vec<PendingRecordField> = Vec::new();
    // 全体の篩を持つ record の構築と更新は、欄の値のスロットを欄の項にした
    // `Term::DataValue` について全体の篩を確かめる（Lean の `E_RecordRefined`・
    // `E_RecordUpdateRefined`。設計書 02-05「Generating refinement obligations」）。
    let overall = whole_refinement(ctx, id);
    let mut seen = BTreeMap::new();
    // 全体の篩の義務へ渡す欄のスロット（宣言の位置 → 欄の値の型）。値の文脈へ
    // 実際に積んだものだけを残す。
    let mut slots: BTreeMap<u32, ITy> = BTreeMap::new();
    // 全体の篩の葉が落ちたときの診断の位置（宣言の位置 → 欄の値の式の位置）。
    // 全ての葉の義務は同じ record の式の位置を持つので、葉が読む欄の位置を
    // 主の位置にして、同じ文の診断を欄の数だけ並べない
    // （設計書 02-05「Connecting refinement obligations to decision」）。
    let mut field_spans: BTreeMap<u32, Span> = BTreeMap::new();
    // 宣言に無い欄を書いた record は、欄の項を宣言の順に並べられない。名前の誤りは
    // `check_field` が報告するので、義務は作らない。
    let mut unknown_field = false;
    // 欄の値の型が欄の宣言の型と形の上で合わない record は、全体の篩の問い合わせの
    // sort が崩れる（処理系の不具合になる）。型の誤りは欄ごとの義務が報告するので、
    // 全体の篩の義務は作らない（誤りの回復の途中の型を義務に使わない）。
    let mut unshaped_field = false;
    // 欄の義務の文脈は、record の式より前の文脈とその欄自身の `Arg` の節だけにする。
    // 前の欄の `Arg` を積んだままにすると、record を書くたびに後の全ての義務の
    // 前提が欄の数だけ育ち、義務の数に対して二乗で問い合わせの前提が増える。
    // 前提を減らすことは受理を狭める側にだけ働く（リストの要素と同じ形。
    // 設計書 02-05「Generating refinement obligations」）。
    let outer_context = ctx.value_context;
    if let Some(base) = &e.base {
        let t = ctx.expr(base);
        // レコードの更新は元の値の型引数（篩を含む）を保つ。解いた元の値の型が
        // 同じ record の形のときは、結果の型引数をその場で元の値の型引数へ結ぶ。
        // 後から積まれる注釈の `Declared` の流れに型引数を決めさせないためである。
        // 値そのものは下の `flow` が運び、先頭の篩の層は義務が判定する（
        // 設計書 02-05「Generating refinement obligations」、Lean の `E_RecordUpdate` の `ts` と `ValsTys`、
        // 設計書 02-05「Constraint generation」）。型引数がまだ決まらない（元の値の型が
        // 型変数などの）ときは結ばず、`flow` が解いた後に変数を共有する。
        let core = strip_top_refinement(&t);
        if matches!(
            (&ret, core),
            (ITy::Con(a, left, _), ITy::Con(b, right, _)) if a == b && left.len() == right.len()
        ) {
            // 同じ構成子と引数の数でも、範囲の添字などが合わないときは結ばれない。
            // その誤りは下の `flow` が一つだけ報告する。
            let r = reason(base.span(), ReasonKind::RecordBase);
            let _tied = ctx.solver.equal(&ret, core, &r).is_ok();
        }
        flow(
            ctx,
            t,
            ret.clone(),
            base,
            ReasonKind::RecordBase,
            None,
            false,
        );
        ctx.value_context = outer_context;
    }
    for f in &e.fields {
        ctx.value_context = outer_context;
        let t = ctx.expr(&f.value);
        let duplicate = seen.contains_key(&f.name.text);
        let declared = check_field(ctx, &f.name.text, &name, f.name.span, &fields, &mut seen);
        if declared.is_none() {
            unknown_field = true;
        }
        if let Some(i) = declared
            && let Some(p) = params.get(i)
            && let Some(field) = fields.get(i)
        {
            if let Some(declared_ty) = declared_fields.as_ref().and_then(|types| types.get(i)) {
                ctx.record_constructor_argument_type(
                    declared_ty,
                    super::candidate_flow::FlowNode::Expr(f.value.id()),
                );
            }
            let related = ctx.decls.asts.iter().flat_map(|m| &m.decls).find_map(|d| {
                let crate::syntax::ast::Item::Record(r) = &d.item else {
                    return None;
                };
                r.fields
                    .iter()
                    .find(|f| ctx.decls.binding(f.id) == Some(field.binding))
                    .map(|f| f.ty.span())
            });
            ctx.solver.record_value(p, &t);
            // 欄の値は、構築子の呼び出しの引数と同じく、値を新しい変数へ束縛する位置で
            // ある。書いた順に文脈へ積み、値の式の欄だけを関係の型のスロットにする
            // （設計書 02-05「Generating refinement obligations」）。
            let user_module = decides_refinements_in(ctx);
            let slot_index = u32::try_from(i).ok();
            let declared_ty = declared_fields.as_ref().and_then(|types| types.get(i));
            let candidate = (user_module
                && !duplicate
                && ctx.value_context.is_some()
                && slot_index.is_some())
            .then(|| {
                super::refine_value::value_candidate_for(ctx, &f.value, declared_ty.or(Some(p)))
            })
            .flatten();
            if user_module
                && !duplicate
                && ctx.value_context.is_some()
                && let Some(index) = slot_index
            {
                ctx.push_value_context(ValueCtxEntry::Arg {
                    call: e.id,
                    index,
                    ty: t.clone(),
                });
                slots.insert(index, t.clone());
                field_spans.insert(index, f.value.span());
            }
            if ctx.solver.contains_error(&t) || !same_core_shape(&t, p) {
                unshaped_field = true;
            }
            // 宣言した欄の型が前の欄を参照するなら、依存する引数の型（参照を前の欄の
            // `ArgSlot` へ写した型）で義務を作る。
            if let (Some(position), Some(declared)) = (
                slot_index.filter(|position| dependent_positions.contains(position)),
                declared_fields.as_ref().and_then(|types| types.get(i)),
            ) {
                let reason = super::generate::flow_reason(
                    ctx,
                    &f.value,
                    ReasonKind::RecordField {
                        field: field.binding,
                    },
                    related,
                    false,
                );
                // 依存する篩を後に回しても、芯の適合は必ず検査する。
                // 形の不一致の印だけでは診断は出ないため、ここを省くと
                // 欄の唯一の検査が失われる（設計書 02-05「Generating refinement obligations」）。
                super::generate::flow_without_obligation(
                    ctx,
                    t.clone(),
                    super::generate::erase_refinements(p).unwrap_or_else(|| p.clone()),
                    reason.clone(),
                );
                pending_fields.push(PendingRecordField {
                    position,
                    ty: t.clone(),
                    declared: declared.clone(),
                    reason,
                    candidate,
                });
                ctx.value_context = outer_context;
                continue;
            }
            let obligation = flow(
                ctx,
                t.clone(),
                p.clone(),
                &f.value,
                ReasonKind::RecordField {
                    field: field.binding,
                },
                related,
                false,
            );
            if !duplicate
                && let (Some(index), Some(candidate), Some(obligation)) =
                    (slot_index, candidate, obligation)
            {
                ctx.push_slot_value(e.id, index, candidate, Some(obligation), false);
            }
        }
        ctx.value_context = outer_context;
    }
    ctx.value_context = outer_context;
    check_missing_fields(ctx, e, id, &name, &fields, &seen);
    // 更新の元の値のスロットは、書いた欄の位置と衝突しないよう欄の数より後ろに置く。
    let base_slot = if e.base.is_some() {
        u32::try_from(fields.len()).ok()
    } else {
        None
    };
    if !pending_fields.is_empty() && !unknown_field && !unshaped_field {
        let terms = field_terms(ctx, e, id, &fields, &slots, base_slot);
        create_pending_fields(
            ctx,
            e,
            &pending_fields,
            &PendingFieldContext {
                terms: &terms,
                slots: &slots,
                base_slot,
                ret: &ret,
                outer_context,
            },
        );
    }
    ctx.value_context = outer_context;
    // 全体の篩の義務と、その結果の型。欄の項を並べられない（名前の誤り・欄の
    // 書き忘れ）record は義務を作らずに元の型を返す。名前の誤りは上の検査が報告する。
    let result = match overall {
        Some(pred) if decides_refinements_in(ctx) && !unknown_field && !unshaped_field => {
            match field_terms(ctx, e, id, &fields, &slots, base_slot) {
                Some(terms) => {
                    // 全体の篩の義務の文脈へ積む節。更新の元の値のスロットを先に置く。
                    let mut entries = Vec::with_capacity(slots.len().saturating_add(1));
                    if let Some(index) = base_slot {
                        entries.push((index, ret.clone()));
                    }
                    entries.extend(slots.iter().map(|(index, ty)| (*index, ty.clone())));
                    add_whole_obligation(
                        ctx,
                        e,
                        id,
                        &ret,
                        WholeRefinement {
                            pred,
                            terms,
                            entries: &entries,
                            field_spans: &field_spans,
                        },
                        outer_context,
                    )
                    .unwrap_or(ret)
                }
                None => ret,
            }
        }
        _ => ret,
    };
    ctx.value_context = outer_context;
    result
}

/// 宣言した欄の型が前の欄を参照する欄の義務。すべての欄の `Arg` を積んだ後に作る。
struct PendingRecordField {
    /// 欄の宣言の位置。
    position: u32,
    /// 欄の値の式の型。
    ty: ITy,
    /// 宣言した欄の型（具体化したもの。前の欄を値の番号で参照する）。
    declared: ITy,
    /// 流れの理由（欄の値の式の位置を持つ）。
    reason: Reason,
    /// 欄の値の式の候補（値の式でなければ `None`）。
    candidate: Option<super::refine_value::ValueCandidate>,
}

/// 前の欄を参照する欄の義務を作るための、record の式の状態。
struct PendingFieldContext<'a> {
    /// 宣言の順の欄の値の項。
    terms: &'a Option<Vec<Option<Term>>>,
    /// 書いた欄の値のスロット（宣言の位置 → 欄の値の型）。
    slots: &'a BTreeMap<u32, ITy>,
    /// 更新の元の値のスロット。
    base_slot: Option<u32>,
    /// 全体の型引数を持つ基の data 型。
    ret: &'a ITy,
    /// record の式より前の値の文脈。
    outer_context: Option<ValueCtxId>,
}

/// 前の欄を参照する欄の義務を、全ての欄の `Arg` を積んだ文脈の下で作る。
///
/// 宣言した欄の型の前の欄の参照は、その欄の値の項（書いた欄は `ArgSlot`、更新で
/// 残す欄は元の値の欄の観測）へ写す。文脈は、その欄自身の `Arg` と、宣言の順で前に
/// ある欄の `Arg` と、更新の元の値の `Arg` の節からなる。record の式の外の文脈には
/// 欄の `Arg` を残さない（設計書 02-05「Closing call result types」）。
fn create_pending_fields(
    ctx: &mut Body<'_, '_>,
    e: &RecordExpr,
    pending: &[PendingRecordField],
    fields: &PendingFieldContext<'_>,
) {
    let Some(terms) = fields.terms.as_ref() else {
        return;
    };
    for item in pending {
        let position = item.position;
        let index = match usize::try_from(position) {
            Ok(index) => index,
            Err(_) => continue,
        };
        let Some(images) = record_field_images(terms, index) else {
            continue;
        };
        let to = super::calls::bind_ity_values(
            &item.declared,
            &refine::ValueEnv {
                images,
                shift_rest: 1,
            },
        );
        let saved = ctx.value_context;
        ctx.value_context = fields.outer_context;
        ctx.push_value_context(ValueCtxEntry::Arg {
            call: e.id,
            index: position,
            ty: item.ty.clone(),
        });
        for earlier in 0..position {
            if let Some(ty) = fields.slots.get(&earlier) {
                ctx.push_value_context(ValueCtxEntry::Arg {
                    call: e.id,
                    index: earlier,
                    ty: ty.clone(),
                });
            }
        }
        if let Some(base) = fields.base_slot {
            ctx.push_value_context(ValueCtxEntry::Arg {
                call: e.id,
                index: base,
                ty: fields.ret.clone(),
            });
        }
        if let Some(obligation) =
            super::generate::flow_with_reason(ctx, item.ty.clone(), to, item.reason.clone())
            && let Some(candidate) = &item.candidate
        {
            ctx.push_slot_value(e.id, position, candidate.clone(), Some(obligation), false);
        }
        ctx.value_context = saved;
    }
}

/// 欄 `index` より前の欄の値の項を、`bind_ity_values` の環境の像にする。
/// 前の欄 `index - 1 - offset` の項が `Bound(offset)` の像になる。
fn record_field_images(terms: &[Option<Term>], index: usize) -> Option<Vec<Option<Term>>> {
    let mut images = Vec::with_capacity(index);
    for offset in 0..index {
        let position = index.checked_sub(offset.checked_add(1)?)?;
        let image = terms.get(position)?.clone();
        images.push(image);
    }
    Some(images)
}

/// 二つの型の芯の形が同じか。篩の層は形に含めない。/// 二つの型の芯の形が同じか。篩の層は形に含めない。型が未確定のときは同じと扱い、
/// 解いた後の形で判定させる（ここで義務を落とすと受理を広げる側になる）。
fn same_core_shape(a: &ITy, b: &ITy) -> bool {
    match (strip_top_refinement(a), strip_top_refinement(b)) {
        (ITy::Con(left, _, _), ITy::Con(right, _, _)) => left == right,
        (ITy::App(left, _), ITy::App(right, _)) => left == right,
        (ITy::Fn(_), ITy::Fn(_)) => true,
        (ITy::Param(_), ITy::Param(_)) | (ITy::Rigid { .. }, ITy::Rigid { .. }) => true,
        (ITy::Var(_), _) | (_, ITy::Var(_)) => true,
        (ITy::Error, _) | (_, ITy::Error) => false,
        _ => false,
    }
}

/// record の全体の篩（Lean の `RecordDecl.refinement`）。自明な篩は `None` にする。
fn whole_refinement(ctx: &Body<'_, '_>, id: BindingId) -> Option<refine::Pred> {
    ctx.decls
        .out
        .record_refinements
        .get(id)
        .filter(|pred| **pred != refine::Pred::True)
        .cloned()
}

/// 全体の篩の `Term::DataValue` の欄の項を宣言の順に並べる。書き換えない欄は、
/// 元の値の欄の観測にする（Lean の `recordUpdateValues` の残す欄）。
///
/// 欄の項を並べられないときは `None` を返し、義務を作らない。名前の誤り・欄の
/// 書き忘れは既に報告されている。
fn field_terms(
    ctx: &Body<'_, '_>,
    e: &RecordExpr,
    id: BindingId,
    fields: &[FieldInfo],
    slots: &BTreeMap<u32, ITy>,
    base_slot: Option<u32>,
) -> Option<Vec<Option<Term>>> {
    // 全体の篩の自己は record の値であり、更新では残す欄を元の値から観測する。
    let mut terms = Vec::with_capacity(fields.len());
    for (position, field) in fields.iter().enumerate() {
        let index = u32::try_from(position).ok()?;
        if slots.contains_key(&index) {
            terms.push(Some(Term::Var(TermVar::ArgSlot { call: e.id, index })));
            continue;
        }
        // 残す欄は元の値の観測で束縛する。元の値の型は基の data 型であり、全体の篩は
        // 事実にしない（Lean の `E_RecordUpdateRefined` の base と `recordUpdateValues`）。
        let base_slot = base_slot?;
        // sort を持たない欄（関数型・Reference など）は観測できず、全体の篩もその欄を
        // 読まない（Lean の `RecordDecl.fieldEnv` の `none`）。位置を保つため `None` を残す。
        let Some(result) = ctx
            .decls
            .out
            .decl_types
            .get(field.binding)
            .and_then(|scheme| super::decls::sort_of_ty(&scheme.ret))
        else {
            terms.push(None);
            continue;
        };
        terms.push(Some(Term::Field(
            FieldRef {
                owner: id,
                constructor: id,
                position: index,
                result,
            },
            Box::new(Term::Var(TermVar::ArgSlot {
                call: e.id,
                index: base_slot,
            })),
        )));
    }
    Some(terms)
}

/// record の欄の行き先の位置。宣言の欄の名前を引けなければ `None`。
fn field_refine_position(
    ctx: &Body<'_, '_>,
    record: BindingId,
    index: u32,
) -> Option<super::text::RefinePosition> {
    let adt = ctx.decls.out.adts.get(record)?;
    let field = adt.record.as_ref()?.get(usize::try_from(index).ok()?)?;
    Some(super::text::RefinePosition::Field {
        record: adt.name.clone(),
        field: field.name.clone(),
    })
}

/// 全体の篩の義務へ渡す、簡約前の述語と欄の値の項。
struct WholeRefinement<'a> {
    /// record の全体の篩（自己は番号 0）。
    pred: Pred,
    /// 宣言の順の欄の値の項（無い欄は `None`）。
    terms: Vec<Option<Term>>,
    /// 義務の文脈へ積むスロット（位置と型）。
    entries: &'a [(u32, ITy)],
    /// 葉が読む欄の値の式の位置（宣言の位置）。
    field_spans: &'a BTreeMap<u32, Span>,
}

/// 全体の篩の義務を積む（Lean の `E_RecordRefined`・`E_RecordUpdateRefined` の
/// `Entails`）。欄の値のスロットを一つの文脈へ積み、全体の篩の自己の値の項を
/// 欄の値のスロットとする。
///
/// 更新の元の値は、書き換えない欄の観測の受け手として基の data 型で束縛する。
/// 元の値の全体の篩を事実として使わない（Lean と同じ）。
///
/// 連言は葉ごとに一つの義務にする。一つの義務にすると、全ての欄のスロットを
/// 前提にした一つの問い合わせになり、欄の数が 10 前後で証明の手数の上限
/// （E0475）へ当たる。葉ごとにすれば、判定はその葉が読むスロットの閉包だけを
/// 前提にする（`Body::finish_refine_obligations` の `obligation_context`）。
/// 各経路で全ての葉が `Proved` のときだけ受理する（設計書 02-05「Connecting refinement obligations to decision」）。
fn add_whole_obligation(
    ctx: &mut Body<'_, '_>,
    e: &RecordExpr,
    id: BindingId,
    ret: &ITy,
    whole: WholeRefinement<'_>,
    outer_context: Option<ValueCtxId>,
) -> Option<ITy> {
    let saved = ctx.value_context;
    ctx.value_context = outer_context;
    for (index, ty) in whole.entries {
        ctx.push_value_context(ValueCtxEntry::Arg {
            call: e.id,
            index: *index,
            ty: ty.clone(),
        });
    }
    let context = ctx.require_value_context();
    let created = context.map(|context| {
        // 式の型は全体の篩を自己（番号 0）で持つ。整数比較の射影は構成値で開き、
        // 探索と証明書の再検査で同じ宣言を使って簡約する。
        let result = ITy::Refined(Box::new(IRefinedTy {
            base: ret.clone(),
            binder: BinderName("value".to_string()),
            pred: crate::types::refine::SharedPred::new(whole.pred.clone()),
        }));
        let mut leaves = Vec::new();
        refine::extend_conjuncts(&mut leaves, &whole.pred);
        for leaf in leaves {
            // 自明な葉は問い合わせない（`True` は常に成り立つ）。
            if leaf == Pred::True {
                continue;
            }
            // 葉が読む欄の値の位置を主の位置にする。全ての葉に record の式の位置を
            // 与えると、同じ位置・同じ文の E0474 が葉の数だけ並ぶ
            // （設計書 02-05「Connecting refinement obligations to decision」）。欄を読まない葉は record の式を指す。
            let scalar = reduce_fields(&leaf, &whole.terms);
            let mut leaf_slots = Vec::new();
            super::context::collect_pred_slots(&scalar, &mut leaf_slots);
            let field_site = leaf_slots
                .iter()
                .filter(|(call, _)| *call == e.id)
                .filter_map(|(_, index)| whole.field_spans.get(index).map(|span| (*index, *span)))
                .min_by_key(|(index, _)| *index);
            let primary = field_site.map_or(e.span, |(_, span)| span);
            // 篩の判定の拒否の注記に、葉が読む欄の名前を示すための位置を残す
            // （設計書 02-10「Diagnostic codes」）。
            if let Some((index, span)) = field_site
                && let Some(position) = field_refine_position(ctx, id, index)
            {
                ctx.refine_field_positions.insert(span, position);
            }
            let goal = match integer_record_fields(&leaf, id) {
                Some(read) if !read.is_empty() => {
                    // 一葉が観測する欄だけを項にする。選ばない欄は位置を保ち、
                    // その値を文脈に加えず、従来と同じ単位で前提を絞る。
                    let fields = whole
                        .terms
                        .iter()
                        .enumerate()
                        .map(|(position, term)| {
                            if read.contains(&position) {
                                term.clone()
                            } else {
                                None
                            }
                        })
                        .collect();
                    leaf.bind(&ValueEnv {
                        images: vec![Some(Term::DataValue {
                            constructor: ConName::declared(id),
                            fields,
                        })],
                        shift_rest: 0,
                    })
                }
                _ => scalar,
            };
            let to = ITy::Refined(Box::new(IRefinedTy {
                base: ret.clone(),
                binder: BinderName("value".to_string()),
                pred: crate::types::refine::SharedPred::new(goal),
            }));
            let obligation = RefineObligation {
                ctx: context,
                from: ret.clone(),
                to,
                reason: reason(primary, ReasonKind::RecordField { field: id }),
                value: None,
            };
            // 義務は `refine_obligations` が持つ。解く段は篩の義務を解かず、
            // 制約の列への写しは判定に使わない。
            ctx.refine_obligations.push(obligation);
        }
        result
    });
    ctx.value_context = saved;
    created
}

/// 整数の位置で自己の欄を読む葉。測度の引数や別の観測を含む葉は、
/// 従来のレコード全体の義務の組み立てに任せる。
fn integer_record_fields(leaf: &Pred, id: BindingId) -> Option<BTreeSet<usize>> {
    let (Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right)) = leaf else {
        return None;
    };
    let mut pending = vec![left, right];
    let mut positions = BTreeSet::new();
    while let Some(term) = pending.pop() {
        match term {
            Term::Add(left, right) => pending.extend([left.as_ref(), right.as_ref()]),
            Term::Neg(argument) | Term::Scale(_, argument) => pending.push(argument),
            Term::Integer(_) => {}
            Term::Field(reference, receiver)
                if reference.owner == id
                    && reference.constructor == id
                    && reference.result == Sort::Integer
                    && matches!(receiver.as_ref(), Term::Var(TermVar::Bound(0))) =>
            {
                positions.insert(usize::try_from(reference.position).ok()?);
            }
            Term::Var(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::DataValue { .. }
            | Term::TargetValue(_)
            | Term::Measure(..)
            | Term::Field(..)
            | Term::App { .. } => return None,
        }
    }
    Some(positions)
}

/// 全体の篩の中の、record の値自身の欄の観測 `Field(ref, self)` を、欄の値の項へ
/// 置き換える（Lean の `Entails` の結論を `dataValue` で開いた後の簡約）。
///
/// 従来のレコード全体の義務と、葉の一次位置を決めるために使う。
/// 欄の値の項が無い欄はそのまま残す。
fn reduce_fields(pred: &Pred, fields: &[Option<Term>]) -> Pred {
    match pred {
        Pred::And(left, right) => Pred::And(
            Box::new(reduce_fields(left, fields)),
            Box::new(reduce_fields(right, fields)),
        ),
        Pred::Or(left, right) => Pred::Or(
            Box::new(reduce_fields(left, fields)),
            Box::new(reduce_fields(right, fields)),
        ),
        Pred::Not(argument) => Pred::Not(Box::new(reduce_fields(argument, fields))),
        Pred::True => Pred::True,
        Pred::False => Pred::False,
        Pred::Eq(left, right) => Pred::Eq(reduce_term(left, fields), reduce_term(right, fields)),
        Pred::ObsEq(sort, left, right) => Pred::ObsEq(
            sort.clone(),
            reduce_term(left, fields),
            reduce_term(right, fields),
        ),
        Pred::Le(left, right) => Pred::Le(reduce_term(left, fields), reduce_term(right, fields)),
        Pred::Lt(left, right) => Pred::Lt(reduce_term(left, fields), reduce_term(right, fields)),
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => Pred::Compare {
            sort: sort.clone(),
            op: op.clone(),
            left: reduce_term(left, fields),
            right: reduce_term(right, fields),
        },
        Pred::FloatClass {
            width,
            class,
            value,
        } => Pred::FloatClass {
            width: width.clone(),
            class: class.clone(),
            value: reduce_term(value, fields),
        },
        Pred::DecimalRepresented(value) => Pred::DecimalRepresented(reduce_term(value, fields)),
        Pred::CharactersIn { text, lo, hi } => Pred::CharactersIn {
            text: reduce_term(text, fields),
            lo: *lo,
            hi: *hi,
        },
        Pred::Member { kind, value, range } => Pred::Member {
            kind: *kind,
            value: reduce_term(value, fields),
            range: range.clone(),
        },
        Pred::ConstructorIs { value, constructor } => Pred::ConstructorIs {
            value: reduce_term(value, fields),
            constructor: constructor.clone(),
        },
    }
}

/// 全体の篩の中の項の、record の値自身の欄の観測を欄の値の項へ置き換える。
fn reduce_term(term: &Term, fields: &[Option<Term>]) -> Term {
    match term {
        Term::Field(reference, receiver) => {
            if matches!(receiver.as_ref(), Term::Var(TermVar::Bound(0)))
                && let Ok(position) = usize::try_from(reference.position)
                && let Some(Some(field)) = fields.get(position)
            {
                return field.clone();
            }
            Term::Field(reference.clone(), Box::new(reduce_term(receiver, fields)))
        }
        Term::Measure(measure, argument) => {
            Term::Measure(measure.clone(), Box::new(reduce_term(argument, fields)))
        }
        Term::Neg(argument) => Term::Neg(Box::new(reduce_term(argument, fields))),
        Term::Scale(coefficient, argument) => {
            Term::Scale(*coefficient, Box::new(reduce_term(argument, fields)))
        }
        Term::Add(left, right) => Term::Add(
            Box::new(reduce_term(left, fields)),
            Box::new(reduce_term(right, fields)),
        ),
        Term::ListValue(items) => Term::ListValue(
            items
                .iter()
                .map(|item| item.as_ref().map(|item| reduce_term(item, fields)))
                .collect(),
        ),
        Term::SetValue(items) => Term::SetValue(
            items
                .iter()
                .map(|item| item.as_ref().map(|item| reduce_term(item, fields)))
                .collect(),
        ),
        Term::App { head, arguments } => Term::App {
            head: head.clone(),
            arguments: arguments
                .iter()
                .map(|item| item.as_ref().map(|item| reduce_term(item, fields)))
                .collect(),
        },
        Term::MapValue { keys, values } => Term::MapValue {
            keys: keys
                .iter()
                .map(|key| key.as_ref().map(|key| reduce_term(key, fields)))
                .collect(),
            values: values
                .iter()
                .map(|value| value.as_ref().map(|value| reduce_term(value, fields)))
                .collect(),
        },
        Term::DataValue {
            constructor,
            fields: slots,
        } => Term::DataValue {
            constructor: constructor.clone(),
            fields: slots
                .iter()
                .map(|slot| slot.as_ref().map(|slot| reduce_term(slot, fields)))
                .collect(),
        },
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
        | Term::TargetValue(_) => term.clone(),
    }
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn check_missing_fields(
    ctx: &mut Body<'_, '_>,
    e: &RecordExpr,
    id: BindingId,
    name: &str,
    fields: &[FieldInfo],
    seen: &BTreeMap<String, Span>,
) {
    if e.base.is_none() {
        let missing = fields
            .iter()
            .filter(|f| !seen.contains_key(&f.name))
            .map(|f| f.name.clone())
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            let mut d = DiagBuilder::new(DiagCode::E0428)
                .arg("name", name)
                .arg("fields", missing.join(", "))
                .primary(e.span);
            if let Some(span) = ctx.decls.resolved.bindings.get(id).and_then(|b| b.span) {
                d = d.secondary(span, "declared");
            }
            ctx.diagnostic(d.build());
        }
    }
}

pub(super) fn pattern(ctx: &mut Body<'_, '_>, p: &RecordPat) -> ITy {
    let Some(id) = ctx.decls.reference(p.id) else {
        return ITy::Error;
    };
    let Some((name, fields)) = fields(ctx, id) else {
        return ITy::Error;
    };
    let (_, params, ret) = ctx.instantiate(p.id, p.span, id);
    let mut seen = BTreeMap::new();
    for f in &p.fields {
        let t = ctx.pattern(&f.pattern);
        if let Some(i) = check_field(ctx, &f.name.text, &name, f.name.span, &fields, &mut seen)
            && let Some(expected) = params.get(i)
        {
            ctx.solver.record_value(&t, expected);
            equal(
                ctx,
                expected.clone(),
                t,
                f.pattern.span(),
                ReasonKind::Pattern,
            );
        }
    }
    ret
}
