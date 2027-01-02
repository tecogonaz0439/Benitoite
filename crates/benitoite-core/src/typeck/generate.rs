//! 式と基本パターンから制約を作る（設計書 02-05「Constraint generation」）。
use super::{
    context::{Body, BodyReturn, IArg, JoinRecord, JoinSource, ReturnOwner, fixed, lift, reason},
    decls::Decls,
    infer::*,
    refine_ctx::{bind_param_locals, bind_result_locals},
};
use crate::base::decimal::Decimal;
use crate::base::{BindingId, NodeId, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::ir::InternalError;
use crate::resolve::BindingKind;
use crate::syntax::ast::*;
use crate::syntax::token::{FloatSuffix, IntegerSuffix};
use crate::types::builtin::BuiltinTypeId as B;
use crate::types::refine::{BinderName, ConName, Pred, Term, TermVar, ValueEnv};
use crate::types::{ConstValue, Ty, TyCon, TyNames, TySet};

pub(super) fn basic(b: B) -> ITy {
    ITy::Con(
        TyCon::Builtin(b),
        vec![],
        crate::types::builtin::RangeIndex::TOP,
    )
}
pub(super) fn equal(
    ctx: &mut Body<'_, '_>,
    expected: ITy,
    found: ITy,
    span: Span,
    kind: ReasonKind,
) {
    ctx.add(Constraint::Equal {
        expected,
        found,
        reason: reason(span, kind),
    });
}
pub(super) fn flow(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    e: &Expr,
    kind: ReasonKind,
    related: Option<Span>,
    declared: bool,
) -> Option<usize> {
    let r = flow_reason(ctx, e, kind, related, declared);
    flow_with_reason(ctx, from, to, r)
}

/// 束縛の注釈・return のように、値の式の項を義務へ渡す流れ。
fn flow_value(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    e: &Expr,
    kind: ReasonKind,
    related: Option<Span>,
    declared: bool,
) -> Option<usize> {
    let r = flow_reason(ctx, e, kind, related, declared);
    let reads_pattern = to.reads_pattern();
    flow_value_with_pattern(ctx, from, to, e, r, reads_pattern)
}

/// 目標がパターンを読むかを、注釈の型の変数を置く前の型からも渡せる形。
fn flow_value_with_pattern(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    e: &Expr,
    r: Reason,
    reads_pattern: bool,
) -> Option<usize> {
    let mut value = match list_refined_value(e) {
        Some(term) => Some(super::refine_value::ValueCandidate::Term(term)),
        None => super::refine_value::value_candidate(ctx, e),
    };
    // パターンを読む目標にだけ、定数の文字列式の値を渡す（他の篩の義務の受理を変えない）。
    if value.is_none() && reads_pattern {
        value = super::refine_value::use_pattern_constant(ctx, e);
    }
    flow_with_reason_value(ctx, from, to, r, value)
}

/// E_ListRefined の長さの義務は、要素を束縛したリストの値で開く。要素の値との
/// 関係は導入せず、観測のないスロットでも成立する listValueLength だけを使う。
/// 一般の `value_candidate`・式の型・芯の流れを変えないので、注釈のない束縛の
/// 関係や誤りからの回復を変えない（設計書 01-12「Lists, lambdas, conditionals, and match」）。
#[inline(never)]
fn list_refined_value(mut expression: &Expr) -> Option<Term> {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    let Expr::List(list) = expression else {
        return None;
    };
    if list
        .elems
        .iter()
        .any(|element| matches!(element, ListElem::Spread(_)))
    {
        return None;
    }
    Some(Term::ListValue(vec![None; list.elems.len()]))
}

pub(super) fn flow_reason(
    ctx: &Body<'_, '_>,
    e: &Expr,
    kind: ReasonKind,
    related: Option<Span>,
    declared: bool,
) -> Reason {
    let mut r = reason(e.span(), kind);
    r.related = related;
    if declared {
        r.priority = Priority::Declared;
    }
    r.int_literal = integer_literal(ctx, e);
    r
}

/// 値の流れを置き、利用者のモジュールなら義務も積む。
/// 義務を積むかを、生成の時点の行き先の型では決めない。行き先が後で
/// 篩型に決まる流れも、確定した後に義務として残す。
pub(super) fn flow_with_reason(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    r: Reason,
) -> Option<usize> {
    flow_with_reason_value(ctx, from, to, r, None)
}

/// 出どころと行き先のどちらにも篩が無いと確定している流れ。解いた後の選別
/// （`finish_refine_obligations` の両側の篩の検査）は、両側に篩が無い義務を
/// 判定せずに捨てる。その流れには義務と値の項を作らず、値の流れだけを置く。
/// 篩の有無は解いた後に決まるので、型変数が残る流れはこの省略を使わない。
/// 依存するレコード欄では、別に保持する篩の義務に加えて芯の制約も残すために使う。
/// その場合、欄の形が違えば芯の制約が診断し、派生する篩の問い合わせだけを抑える。
pub(super) fn flow_without_obligation(ctx: &mut Body<'_, '_>, from: ITy, to: ITy, r: Reason) {
    ctx.add(Constraint::Flow {
        from,
        to,
        reason: r,
    });
}

/// 値の式の候補を義務へ渡す流れ。候補は Lean の推論が値の項で篩を導入する位置
/// （`coerceExpr` の `E_Refine`）だけが渡し、値を新しい変数へ束縛する位置は None を渡す。
pub(super) fn flow_with_reason_value(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    r: Reason,
    value: Option<super::refine_value::ValueCandidate>,
) -> Option<usize> {
    // 行き先の型は解く前のまま渡す。解く段で篩を消して形だけを比べ、
    // 篩は下で作る義務が扱う。生成の時点の zonk で行き先を決めない。
    ctx.add(Constraint::Flow {
        from: from.clone(),
        to: to.clone(),
        reason: r.clone(),
    });
    add_refine_obligation_value(ctx, from, to, r, value)
}

/// 型から篩を全て取り除いた形を返す。篩が無ければ `None`。
/// 値の流れの型の検査は、篩の述語をまだ比べられないので、形だけで行う。
pub(super) fn erase_refinements(ty: &ITy) -> Option<ITy> {
    match ty {
        ITy::Refined(refined) => {
            Some(erase_refinements(&refined.base).unwrap_or_else(|| refined.base.clone()))
        }
        ITy::Con(con, args, index) => {
            let erased = erase_args(args);
            erased.map(|args| ITy::Con(*con, args, index.clone()))
        }
        ITy::App(head, args) => erase_args(args).map(|args| ITy::App(*head, args)),
        ITy::Fn(function) => {
            let params = erase_args(&function.params);
            let ret = erase_refinements(&function.ret);
            let failures = erase_args(&function.effect.failures);
            match (params, ret, failures) {
                (None, None, None) => None,
                (params, ret, failures) => {
                    let mut effect = function.effect.clone();
                    effect.failures = failures.unwrap_or_else(|| function.effect.failures.clone());
                    Some(ITy::Fn(Box::new(IFnTy {
                        contract: function.contract.clone(),
                        params: params.unwrap_or_else(|| function.params.clone()),
                        ret: ret.unwrap_or_else(|| function.ret.clone()),
                        effect,
                    })))
                }
            }
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => None,
    }
}

fn erase_args(args: &[ITy]) -> Option<Vec<ITy>> {
    let mut erased = Vec::with_capacity(args.len());
    let mut changed = false;
    for arg in args {
        match erase_refinements(arg) {
            Some(arg) => {
                changed = true;
                erased.push(arg);
            }
            None => erased.push(arg.clone()),
        }
    }
    changed.then_some(erased)
}

/// 値の式の候補を、義務の自己の値の項にする。リテラルの幅は、生成の時点で
/// 決まっているリテラルの型から決める（`S/CheckInfer.lean` の `coerceExpr`）。
pub(super) fn obligation_value(
    from: &ITy,
    candidate: super::refine_value::ValueCandidate,
) -> Option<crate::types::refine::Term> {
    match candidate {
        super::refine_value::ValueCandidate::Term(term) => Some(term),
        super::refine_value::ValueCandidate::Integer(_)
        | super::refine_value::ValueCandidate::NegInteger(_)
        | super::refine_value::ValueCandidate::Float(_)
        | super::refine_value::ValueCandidate::Decimal { .. } => {
            let ty = literal_type(from)?;
            super::refine_value::value_term(&candidate, &ty)
        }
        // リストの候補は引数の計画だけが作る。通常の束縛や篩の導入へは渡さない。
        super::refine_value::ValueCandidate::ArgumentList(_) => None,
    }
}

/// 値の式の候補を項にして義務へ積む。リテラルの幅は、生成の時点で決まっている
/// リテラルの型から決める（`S/CheckInfer.lean` の `coerceExpr`）。
fn add_refine_obligation_value(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    reason: Reason,
    candidate: Option<super::refine_value::ValueCandidate>,
) -> Option<usize> {
    if !decides_refinements_in(ctx) {
        return None;
    }
    let context = ctx.require_value_context()?;
    let value = candidate.and_then(|candidate| obligation_value(&from, candidate));
    let obligation = RefineObligation {
        ctx: context,
        from,
        to,
        reason,
        value,
    };
    // 義務は `refine_obligations` が持つ。解く段は篩の義務を解かず、制約の列に
    // 写しを積んでも判定には使わない。写しを積むと、解く段が制約の列を取り出して
    // 戻す巡ごとに、その写しを含む列を確保し直す（義務の多い本体で二乗に近づく）。
    Some(ctx.push_refine_flow(obligation))
}

/// リテラルの項の幅を決めるための型。リテラルの型は生成の時点で決まっており、
/// 確定した型と同じ形（引数の無い組み込みの型）になる。
fn literal_type(from: &ITy) -> Option<Ty> {
    match from {
        ITy::Con(con, args, index) if args.is_empty() => {
            Some(Ty::Con(*con, Vec::new(), index.clone()))
        }
        ITy::Refined(refined) => literal_type(&refined.base),
        ITy::Con(..)
        | ITy::Var(_)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

/// 篩の義務を作り判定する種類のモジュールか。標準ライブラリの本体も、利用者の本体と
/// 同じく義務を作り判定する（設計書 02-05「Generating refinement obligations」、
/// 03-06「Writing standard library source」）。本体を持たない設定ファイルの種類だけを除く。
/// 変種を全て書き、種類を足したときに、ここで判定するかを決めるまで建たないようにする。
pub(super) fn decides_refinements(kind: crate::modules::ModuleKind) -> bool {
    use crate::modules::ModuleKind;
    match kind {
        ModuleKind::Entry
        | ModuleKind::User
        | ModuleKind::Package
        | ModuleKind::Prelude
        | ModuleKind::Stdlib => true,
        ModuleKind::Config | ModuleKind::PackageConfig => false,
    }
}

/// 今の本体のモジュールが、篩の義務を作り判定する種類か（`decides_refinements`）。
/// 標準ライブラリと prelude の本体でも真になる。
pub(super) fn decides_refinements_in(ctx: &Body<'_, '_>) -> bool {
    ctx.decls
        .modules
        .get(ctx.module)
        .is_some_and(|module| decides_refinements(module.kind))
}

/// 照合で束縛した局所の型変数から、照合する値の型の構成子と型引数を引く対応を残す。
pub(super) fn remember_pattern_type(ctx: &mut Body<'_, '_>, pattern_ty: &ITy, expected: &ITy) {
    if !decides_refinements_in(ctx) {
        return;
    }
    let ITy::Con(con, args, _) = pattern_ty else {
        return;
    };
    for (index, arg) in args.iter().enumerate() {
        let ITy::Var(variable) = arg else {
            continue;
        };
        let key = ctx.solver.representative(*variable);
        let sources = ctx.pattern_sources.get_or_insert_with(Box::default);
        sources.insert(
            key,
            super::context::PatternSource {
                expected: expected.clone(),
                con: *con,
                index,
            },
        );
    }
}

pub(super) fn integer_literal(ctx: &Body<'_, '_>, e: &Expr) -> Option<String> {
    match e {
        Expr::Lit(LitExpr {
            lit:
                Literal::Int { .. }
                | Literal::WidthInt {
                    suffix: IntegerSuffix::S64,
                    ..
                },
            ..
        })
        | Expr::Unary(UnaryExpr { op: UnOp::Neg, .. }) => {
            match ctx.decls.out.lit_values.get(e.id()) {
                Some(ConstValue::Integer(n)) => Some(n.to_string()),
                _ => None,
            }
        }
        Expr::Lit(_)
        | Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::Paren(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::If(_)
        | Expr::Match(_)
        | Expr::Lambda(_)
        | Expr::Return(_)
        | Expr::Try(_)
        | Expr::Block(_)
        | Expr::Lazy(_)
        | Expr::With(_)
        | Expr::Handle(_)
        | Expr::Resume(_)
        | Expr::Error(_) => None,
    }
}
fn discard_trial_diagnostics(d: &mut Decls<'_>, before: usize) {
    let internal: Vec<_> = d
        .diagnostics
        .iter()
        .skip(before)
        .filter(|diagnostic| diagnostic.kind == crate::diag::ReportKind::Internal)
        .cloned()
        .collect();
    d.diagnostics.truncate(before);
    d.diagnostics.extend(internal);
}

/// 関数の本体を検査する（手順 5）。時計を渡した検査では、検査した本体の時間を記録する。検査しない本体（本体の
/// 無い宣言、誤った宣言、候補の探査の回で試さない本体）は時間の行を作らない（設計書 02-05「Check profiling」）。
pub(super) fn check_function_timed(d: &mut Decls<'_>, f: &FnDecl) {
    let Some(timer) = d.timer else {
        check_function(d, f);
        return;
    };
    // `check_function` が本体を検査するのと同じ条件のときだけ時計を読む（検査しない本体は時間の行を作らない）。
    let binding = f
        .body
        .as_ref()
        .and(d.binding(f.id))
        .filter(|id| !d.invalid.contains(id))
        .filter(|id| !d.candidate_probe || d.candidate_bindings.contains(id))
        .filter(|id| d.out.decl_types.get(*id).is_some());
    let Some(binding) = binding else {
        check_function(d, f);
        return;
    };
    let started = timer.now();
    check_function(d, f);
    timer.body(binding, started);
}

pub(super) fn check_function(d: &mut Decls<'_>, f: &FnDecl) {
    let Some(block) = &f.body else {
        return;
    };
    let Some(id) = d.binding(f.id) else {
        return;
    };
    if d.invalid.contains(&id) {
        return;
    }
    // 候補の探査の回は、候補を試す本体だけを検査する。他の本体の結果は捨てる。
    if d.candidate_probe && !d.candidate_bindings.contains(&id) {
        return;
    }
    let Some(mut s) = d.out.decl_types.get(id).cloned() else {
        return;
    };
    let mut scope = d.scopes.get(&f.id).cloned().unwrap_or_default();
    let before = d.diagnostics.len();
    let before_aliases = d.invalid_alias_uses;
    let mut selections = std::collections::BTreeMap::new();
    let mut retries = None;
    let mut declaration_diagnostics = vec![];
    let mut deferred_rejections = vec![];
    let mut inference_loop: Option<Box<super::inference::InferenceLoop>> = None;
    let mut inference_ready = false;
    let body_output_checkpoint = if d.candidate_probe {
        Some(super::body_output::BodyOutputCheckpoint::capture(
            d, id, block, &f.params,
        ))
    } else {
        None
    };
    let mut inference_join_guides: Option<
        std::sync::Arc<std::collections::HashMap<NodeId, super::infer::ITy>>,
    > = None;
    if d.candidate_probe {
        d.fixed_inference = std::sync::Arc::new(super::inference::FixedInference::default());
    }
    loop {
        let mut ctx = match Body::for_definition(d, id, scope, s) {
            Ok(ctx) => ctx,
            Err(error) => {
                d.report_body_error(error);
                return;
            }
        };
        if inference_loop.is_some()
            && !inference_ready
            && let Some(guides) = &inference_join_guides
        {
            ctx.fixed_joins = std::sync::Arc::clone(guides);
        }
        // 問い合わせのない本体にも、判定と同じ上限を残す。ハンドラの再推論は
        // 本体の出どころも上限も変えない（設計書 02-05「Decision limits and steps accounting」）。
        let Some(limit) = ctx.proof_limit() else {
            ctx.decls.report_body_error(InternalError {
                stage: "check",
                message: format!("proof limit for definition {id:?}: None"),
            });
            return;
        };
        let selected = &mut ctx.decls.out.selected_body_proof_steps;
        match selected.get(id).copied() {
            None => {
                selected.insert(id, limit);
            }
            Some(previous) if previous == limit => {}
            Some(previous) => {
                ctx.decls.report_body_error(InternalError {
                    stage: "check",
                    message: format!(
                        "proof limit for definition {id:?}: {previous:?} != {limit:?}"
                    ),
                });
                return;
            }
        }
        ctx.push_value_context(ValueCtxEntry::Fact {
            pred: crate::types::refine::Pred::True,
            append: true,
        });
        ctx.handler_overrides = selections;
        ctx.owner = Some(f.id);
        ctx.return_annotation = Some(f.ret.span());
        ctx.prepare_scope(id);
        ctx.scoped_calls
            .restore_deferred_rejections(std::mem::take(&mut deferred_rejections));
        // 署名の引数の型は前の引数を de Bruijn の番号で参照する。本体の局所は
        // 名前解決の束縛で参照するので、本体へ入れる前に番号を局所へ移す。
        let scheme_params = ctx.scheme.params.clone();
        let mut param_bindings = Vec::with_capacity(f.params.len());
        for (index, (p, t)) in f.params.iter().zip(&scheme_params).enumerate() {
            let t = lift(t);
            let t = bind_param_locals(index, &t, &param_bindings);
            if let Some(id) = ctx.decls.binding(p.id) {
                ctx.locals.insert(id, t.clone());
                ctx.push_value_context(ValueCtxEntry::Binding {
                    binding: id,
                    ty: t.clone(),
                });
                ctx.record_user_annotation_type(&t, super::candidate_flow::FlowNode::Binding(id));
                param_bindings.push(id);
            }
            ctx.record_type(p.id, t);
        }
        // 結果型も引数を同じ局所の番号で参照する。`return` と本体の末尾の値の
        // 行き先を、署名の番号のまま比べない（Lean の `FunDecl.tel` の束縛の順）。
        let ret = if param_bindings.len() == scheme_params.len() {
            bind_result_locals(&lift(&ctx.scheme.ret), &param_bindings)
        } else {
            lift(&ctx.scheme.ret)
        };
        ctx.ret = Some(ret.clone());
        ctx.record_user_annotation_type(&ret, super::candidate_flow::FlowNode::Expr(block.id));
        let ty = ctx.block(block);
        let end = body_end(block);
        ctx.body_returns.insert(
            end,
            BodyReturn {
                annotated: true,
                ty: ret.clone(),
                owner: ReturnOwner::Function,
            },
        );
        equal(&mut ctx, basic(B::UNIT), ty, end, ReasonKind::FnBody);
        let mut r = reason(f.name.span, ReasonKind::FnUses);
        r.related = Some(f.name.span);
        ctx.add(Constraint::EffSub {
            relation: crate::typeck::infer::EffectRelation::Cover,
            sub: ctx.body_effect.clone(),
            sup: fixed(ctx.scheme.effects.clone()),
            reason: r,
        });
        let flow = if ctx.candidate_probe {
            Some(Box::new(super::candidate_flow::CandidateFlow::build(
                ctx.decls, block,
            )))
        } else {
            None
        };
        ctx.candidate_flow = flow;
        ctx.collect_join_candidates();
        ctx.solve();
        if !ctx.handler_revisions.is_empty() {
            // 初回に検査したハンドラの数を再推論の上限とする。選択が Top へ
            // 一方向に変わるとは限らない。上限時にも recheck の診断を残すため、
            // 一致しない推論結果が受理されることはない。
            let remaining = retries.get_or_insert(ctx.checked_handlers.len());
            if *remaining != 0 {
                *remaining = remaining.saturating_sub(1);
                #[cfg(test)]
                {
                    ctx.decls.out.handler_reinferences =
                        ctx.decls.out.handler_reinferences.saturating_add(1);
                }
                selections = std::mem::take(&mut ctx.handler_overrides);
                selections.append(&mut ctx.handler_revisions);
                scope = ctx.scope.clone();
                s = ctx.scheme.clone();
                // 別名や深さの上限は Decls にキャッシュされるので、診断を
                // 捨てると次の巡で再生成されず、不正な注釈を受理しうる。
                for diagnostic in ctx.decls.diagnostics.split_off(before) {
                    if !declaration_diagnostics.contains(&diagnostic) {
                        declaration_diagnostics.push(diagnostic);
                    }
                }
                ctx.decls.invalid_alias_uses = before_aliases;
                // 保留した Scope の拒否も、前の巡の診断と同じく次の巡へ持ち越す。
                deferred_rejections = ctx.scoped_calls.take_deferred_rejections();
                if let Some(checkpoint) = &body_output_checkpoint {
                    checkpoint.restore(ctx.decls);
                }
                continue;
            }
        }
        if ctx.candidate_probe {
            ctx.add_shared_argument_origins();
            if inference_ready {
                let fixed = ctx.select_candidate_joins();
                ctx.decls
                    .out
                    .join_guides_by_definition
                    .insert(id, fixed.clone());
                for (node, ty) in fixed {
                    ctx.decls.out.join_guides.insert(node, ty);
                }
                if let Some(state) = &inference_loop {
                    let fixed = (*ctx.decls.fixed_inference).clone();
                    ctx.decls
                        .out
                        .fixed_inference
                        .types
                        .extend(fixed.types.iter().map(|(key, ty)| (*key, ty.clone())));
                    ctx.decls
                        .out
                        .fixed_inference_by_definition
                        .insert(id, fixed);
                    ctx.decls
                        .out
                        .inference_guidance
                        .by_definition
                        .insert(id, state.guidance());
                }
                return;
            }
            if inference_loop.is_none() {
                let positions = ctx.collect_inference_positions();
                if positions.is_empty() {
                    let fixed = ctx.select_candidate_joins();
                    ctx.decls
                        .out
                        .join_guides_by_definition
                        .insert(id, fixed.clone());
                    for (node, ty) in fixed {
                        ctx.decls.out.join_guides.insert(node, ty);
                    }
                    return;
                }
                // 推論の型を当てないこの回の結合の案内を、推論を捨てる本体のために残す。
                let base_guides = ctx.select_candidate_joins();
                let binders: std::collections::HashSet<String> = positions
                    .iter()
                    .map(|position| position.probe_binder.0.clone())
                    .collect();
                let independent = base_guides
                    .iter()
                    .filter(|(node, ty)| {
                        ctx.join_guide_independent_of_inference(**node, ty, &binders)
                    })
                    .map(|(node, ty)| (*node, super::context::lift(ty)))
                    .collect();
                inference_join_guides = Some(std::sync::Arc::new(independent));
                ctx.decls
                    .out
                    .base_join_guides_by_definition
                    .insert(id, base_guides);
                let Some(limit) = ctx.proof_limit() else {
                    return;
                };
                let presolved = ctx.collect_presolved_type_args();
                let state = Box::new(super::inference::InferenceLoop::new(
                    positions, presolved, limit,
                ));
                ctx.decls.inference_relation_definitions.insert(id);
                let fixed = state.fixed(true);
                discard_trial_diagnostics(ctx.decls, before);
                ctx.decls.invalid_alias_uses = before_aliases;
                ctx.decls.fixed_inference = std::sync::Arc::new(fixed);
                inference_loop = Some(state);
                retries = None;
                scope = ctx.scope.clone();
                s = ctx.scheme.clone();
                selections = std::mem::take(&mut ctx.handler_overrides);
                if let Some(checkpoint) = &body_output_checkpoint {
                    checkpoint.restore(ctx.decls);
                }
                continue;
            }
            let Some(state) = inference_loop.as_mut() else {
                return;
            };
            let step = ctx.evaluate_inference(state);
            match step {
                super::inference::InferenceStepResult::Continue => {
                    let fixed = state.fixed(true);
                    discard_trial_diagnostics(ctx.decls, before);
                    ctx.decls.invalid_alias_uses = before_aliases;
                    ctx.decls.fixed_inference = std::sync::Arc::new(fixed);
                    retries = None;
                    scope = ctx.scope.clone();
                    s = ctx.scheme.clone();
                    selections = std::mem::take(&mut ctx.handler_overrides);
                    if let Some(checkpoint) = &body_output_checkpoint {
                        checkpoint.restore(ctx.decls);
                    }
                    continue;
                }
                super::inference::InferenceStepResult::Converged
                | super::inference::InferenceStepResult::Stopped
                | super::inference::InferenceStepResult::Exhausted => {
                    let fixed = if matches!(
                        step,
                        super::inference::InferenceStepResult::Exhausted
                            | super::inference::InferenceStepResult::Stopped
                    ) {
                        state.fixed_cores()
                    } else {
                        state.fixed(false)
                    };
                    discard_trial_diagnostics(ctx.decls, before);
                    ctx.decls.invalid_alias_uses = before_aliases;
                    ctx.decls.fixed_inference = std::sync::Arc::new(fixed);
                    inference_ready = true;
                    retries = None;
                    scope = ctx.scope.clone();
                    s = ctx.scheme.clone();
                    selections = std::mem::take(&mut ctx.handler_overrides);
                    if let Some(checkpoint) = &body_output_checkpoint {
                        checkpoint.restore(ctx.decls);
                    }
                    continue;
                }
            }
        }
        for diagnostic in declaration_diagnostics {
            if !ctx
                .decls
                .diagnostics
                .iter()
                .skip(before)
                .any(|d| d == &diagnostic)
            {
                ctx.decls.diagnostics.push(diagnostic);
            }
        }
        ctx.check_type_limits(f.name.span);
        reachability(&mut ctx, block, Some(ret));
        for (block, ret) in std::mem::take(&mut ctx.lambda_returns) {
            reachability(&mut ctx, &block, Some(ret));
        }
        let valid = !ctx
            .diagnostics
            .iter()
            .any(super::consts::prevents_evaluation)
            && ctx.decls.diagnostics.len() == before;
        if valid {
            // 定数による警告は篩の証明とは独立に基の数値型を表示する。
            ctx.solver.interval_input = true;
            super::consts::warnings(&mut ctx, block);
            ctx.solver.interval_input = false;
        }
        ctx.finish_scope();
        ctx.collect_interval(f.id, valid);
        ctx.finish();
        break;
    }
    if !d
        .diagnostics
        .iter()
        .skip(before)
        .any(super::consts::prevents_evaluation)
    {
        super::checked_args::check(d, block);
    }
    if d.diagnostics
        .iter()
        .skip(before)
        .any(crate::diag::Diagnostic::is_error)
    {
        d.interval.invalidate(f.id);
        if d.inference_guidance.by_definition.contains_key(&id) {
            d.out.inference_failed_definitions.insert(id);
        }
    }
}

#[inline(never)]
pub(super) fn expr(ctx: &mut Body<'_, '_>, e: &Expr) -> ITy {
    // 解決後の契約の診断でも、囲む関数の名前ではなく元の式を示す（設計書 02-10「Internal representation of diagnostics」）。
    ctx.expr_spans.insert(e.id(), e.span());
    mark_expected_argument_branch(ctx, e);
    let ty = match e {
        Expr::Lit(e) => literal(ctx, e.id, e.span, &e.lit, false),
        Expr::Unit(_) => basic(B::UNIT),
        Expr::Paren(e) => ctx.expr(&e.inner),
        Expr::Name(e) => name(ctx, e, false),
        Expr::Interp(e) => interp(ctx, e),
        Expr::List(e) => list(ctx, e),
        Expr::Call(e) => call(ctx, e, None),
        Expr::Record(e) => super::records::expr(ctx, e),
        Expr::Binary(e) => binary(ctx, e),
        Expr::Unary(e) => unary(ctx, e),
        Expr::Pipe(p) => pipe(ctx, p),
        Expr::If(e) => if_expr(ctx, e),
        Expr::Match(e) => match_expr(ctx, e),
        Expr::Block(e) => {
            // 出口の型が入る前の文脈に無い局所を負・両方の位置で読むかは、型を
            // 確定した後に確かめる（設計書 02-05「Closing call result types」）。
            let saved = ctx.value_context;
            let ty = ctx.block(&e.body);
            ctx.record_block_exit(e.span, ty.clone(), saved);
            ty
        }
        Expr::Lambda(e) => lambda(ctx, e),
        Expr::Return(e) => return_expr(ctx, e),
        Expr::Try(_) | Expr::Lazy(_) | Expr::With(_) | Expr::Handle(_) | Expr::Resume(_) => {
            super::effects::expr(ctx, e)
        }
        Expr::Error(e) => {
            // 構文解析・位置の事前展開が診断済みの原因を、束縛を越えて残す
            // （設計書 02-05「Error reporting and continuing checking」）。
            let ty = ctx.fresh_ty();
            ctx.solver.diagnose_result(&ty, e.span);
            ty
        }
    };
    finish_expr(ctx, e, ty)
}

/// 通常の式と条件専用の連言で、型・位置・効果の記録を揃える。
fn finish_expr(ctx: &mut Body<'_, '_>, e: &Expr, ty: ITy) -> ITy {
    ctx.expr_spans.insert(e.id(), e.span());
    if !ctx.binding_values.is_empty() {
        // ブロックや with は値の項を作らないが、結果を末尾の式から取る。
        let source = match e {
            Expr::Name(name) => ctx
                .decls
                .reference(name.id)
                .filter(|binding| ctx.locals.get(*binding).is_some()),
            Expr::Paren(paren) => ctx.refine_value_sources.get(&paren.inner.span()).copied(),
            Expr::Block(block) => ctx.refine_value_sources.get(&block.body.span).copied(),
            Expr::With(with) => ctx.refine_value_sources.get(&with.body.span).copied(),
            Expr::Lit(_)
            | Expr::Interp(_)
            | Expr::Unit(_)
            | Expr::List(_)
            | Expr::Call(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::If(_)
            | Expr::Match(_)
            | Expr::Lambda(_)
            | Expr::Return(_)
            | Expr::Try(_)
            | Expr::Lazy(_)
            | Expr::Handle(_)
            | Expr::Resume(_)
            | Expr::Error(_) => None,
        };
        if let Some(binding) = source {
            ctx.refine_value_sources.insert(e.span(), binding);
        }
    }
    if ctx.decls.index.failure_raise().is_some()
        // 失敗の行も未確定の行も持たない効果は、本体の後の検査（`check_single_failures`）
        // が読まない。式ごとに効果を写して表に積むと、写しだけが残る。
        && (!ctx.effect.failures.is_empty()
            || !ctx.effect.fixed.failures.is_empty()
            || ctx.effect.var.is_some())
    {
        ctx.source_effects.insert(e.id(), ctx.effect.clone());
    }
    ctx.record_type(e.id(), ty.clone());
    ty
}

pub(super) fn name(ctx: &mut Body<'_, '_>, e: &NameExpr, direct_with: bool) -> ITy {
    super::effects::name(ctx, e, direct_with);
    let Some(id) = ctx.decls.reference(e.id) else {
        return ITy::Error;
    };
    let Some(kind) = ctx.decls.resolved.bindings.get(id).map(|b| b.kind) else {
        return ITy::Error;
    };
    match kind {
        BindingKind::Local(_) => ctx.locals.get(id).cloned().unwrap_or(ITy::Error),
        BindingKind::Method { .. } => super::traits::method(ctx, e),
        BindingKind::Const => {
            let (_, _, ret) = ctx.instantiate(e.id, e.span, id);
            ret
        }
        BindingKind::Ctor { .. } => {
            let (f, params, ret) = ctx.instantiate(e.id, e.span, id);
            if params.is_empty() {
                ret
            } else {
                // 欄の型（篩を含む）を、値として使う形の関数型の引数にも使う。
                // 呼び出しと関数型の部分型の両方で欄の篩が義務になる（Lean の
                // `.conValue` と `E_ConCall` の `ValsTel`）。
                constructor_value_type(ctx, &f, e.id, id).unwrap_or(f)
            }
        }
        BindingKind::Tester { .. } => {
            // 判定の関数は、結果の篩を持つ通常の関数の型として呼び出す。
            // 本体（構築子の判定）は脱糖の段で作る。
            let (f, params, ret) = ctx.instantiate(e.id, e.span, id);
            if params.is_empty() { ret } else { f }
        }
        BindingKind::Record => {
            let (function, _, _) = ctx.instantiate(e.id, e.span, id);
            // 全体の篩を持つ record の構成子を値として使う形は、宣言した欄の型を
            // 引数に持つ依存する結果の関数型にする。結果の篩は、全体の篩の自己を
            // 欄の引数の `Term::DataValue` に開いたものである。引数に欄の篩を残すので、
            // 呼び出しと関数型への部分型の両方で欄の篩が義務になる（Lean の `conValue`
            // が欄を宣言の型で型付ける形）。
            match ctx.decls.out.record_refinements.get(id) {
                Some(pred) if pred != &Pred::True => {
                    match super::context::instantiated_field_types(
                        &ctx.decls.out,
                        &ctx.type_args,
                        e.id,
                        id,
                    ) {
                        Some(params) => dependent_record_constructor(&function, id, pred, &params)
                            .unwrap_or(ITy::Error),
                        None => ITy::Error,
                    }
                }
                _ => function,
            }
        }
        BindingKind::Field { .. } => {
            let (function, _, _) = ctx.instantiate(e.id, e.span, id);
            // 取り出しの関数の結果型は、基の型に欄の観測の関係を付けた型である（Lean の
            // `accessorRet`、設計書 01-12「Calls」）。宣言の型の表（`decl_types`）は基の型の
            // ままにし、関係は欄の束縛を鍵にした `record_refinements` から結果へ足す。
            // 関係は自己（番号 0）と引数（番号 1）だけを読み、呼び出しは関係を持つ署名の
            // 結果として引数を値の項かスロットへ置き換える。
            match (ctx.decls.out.record_refinements.get(id).cloned(), function) {
                (Some(pred), ITy::Fn(inner)) => ITy::Fn(Box::new(IFnTy {
                    contract: inner.contract.clone(),
                    params: inner.params.clone(),
                    ret: ITy::Refined(Box::new(IRefinedTy {
                        base: inner.ret.clone(),
                        binder: BinderName("value".to_string()),
                        pred: crate::types::refine::SharedPred::new(pred),
                    })),
                    effect: inner.effect.clone(),
                })),
                (_, function) => function,
            }
        }
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_)
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RefinementBinder => {
            let function = ctx.instantiate(e.id, e.span, id).0;
            if ctx.decls.index.failure_raise() == Some(id)
                && let Some(expected) = ctx.expected_raise_failures.clone()
                && let Some((args, _)) = ctx.type_args.get(e.id).cloned()
                && let Some(IArg::Ty(error)) = args.get(1)
            {
                ctx.add(Constraint::Equal {
                    expected,
                    found: error.clone(),
                    reason: reason(e.span, ReasonKind::Call),
                });
            }
            function
        }
    }
}
/// 構成子を値として使う形の関数型。宣言した欄の型（篩を含む）を引数にする。
///
/// data の構成子の宣言の型（`decl_types`）と照合の束縛は、従来の基の型のままに
/// してある。宣言した欄の型は `TypeckOutput::record_field_types` にだけ残し、
/// 値として使う形と直接の呼び出しの引数の両方がこの型を読む。record の構成子も
/// 同じ表を使う。欄の型が基の型と同じなら `None` を返し、呼び出し
/// 側は宣言の型を使う。
fn constructor_value_type(
    ctx: &Body<'_, '_>,
    function: &ITy,
    node: NodeId,
    binding: BindingId,
) -> Option<ITy> {
    let ITy::Fn(inner) = function else {
        return None;
    };
    let declared =
        super::context::instantiated_field_types(&ctx.decls.out, &ctx.type_args, node, binding)?;
    if declared == inner.params {
        return None;
    }
    Some(ITy::Fn(Box::new(IFnTy {
        contract: inner.contract.clone(),
        params: declared,
        ret: inner.ret.clone(),
        effect: inner.effect.clone(),
    })))
}
/// 全体の篩を持つ record の構成子を値として使う形の関数型（`S/Rules.lean` の
/// `E_RecordRefined` の結果を、値として使う形へ写す）。引数は宣言した欄の型（篩を
/// 含む。前の欄は値の番号で参照する依存する引数）である。結果型は欄の引数の値に
/// 依存する。
///
/// 呼び出しの引数は `calls::bind_parameter` が前の引数の `ArgSlot` へ写すので、
/// 前の欄を参照する欄の篩も呼び出しの時点で義務になる。結果型の中の `Bound` は
/// `calls::bind_result` が呼び出しの引数の `ArgSlot` に置き換える。
fn dependent_record_constructor(
    function: &ITy,
    id: BindingId,
    pred: &Pred,
    params: &[ITy],
) -> Option<ITy> {
    let ITy::Fn(inner) = function else {
        return None;
    };
    let arity = inner.params.len();
    if params.len() != arity {
        return None;
    }
    let mut fields = Vec::with_capacity(arity);
    for position in 0..arity {
        // 結果型の篩は自己（番号 0）の外側の値の番号で引数を読む。`Tel` の数え方で
        // 最後の引数は `Bound(1)`、宣言の位置 j の欄は `Bound(arity - j)` である。
        let remaining = arity.checked_sub(position)?;
        fields.push(Some(Term::Var(TermVar::Bound(
            u32::try_from(remaining).ok()?,
        ))));
    }
    let opened = pred.bind(&ValueEnv {
        images: vec![Some(Term::DataValue {
            constructor: ConName::declared(id),
            fields,
        })],
        shift_rest: 1,
    });
    Some(ITy::Fn(Box::new(IFnTy {
        contract: inner.contract.clone(),
        params: params.to_vec(),
        ret: ITy::Refined(Box::new(IRefinedTy {
            base: inner.ret.clone(),
            binder: BinderName("value".to_string()),
            pred: crate::types::refine::SharedPred::new(opened),
        })),
        effect: inner.effect.clone(),
    })))
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
pub(super) fn call(ctx: &mut Body<'_, '_>, e: &CallExpr, insert: Option<&Expr>) -> ITy {
    if let Some(call) = ctx.decls.resolved.builder_calls.get(e.id).copied() {
        return super::builders::operation(ctx, e, call);
    }
    if let Expr::Name(n) = e.callee.as_ref()
        && let Some(id) = ctx.decls.reference(n.id)
    {
        let kind = ctx.decls.resolved.bindings.get(id).map(|b| b.kind);
        if matches!(kind, Some(BindingKind::Const))
            || matches!(kind, Some(BindingKind::Ctor { .. }))
                && !ctx.decls.invalid.contains(&id)
                && e.args.is_empty()
                && insert.is_none()
                && ctx
                    .decls
                    .out
                    .decl_types
                    .get(id)
                    .is_some_and(|s| s.params.is_empty())
        {
            let t = ctx.expr(&e.callee);
            report_value_call(ctx, e, n, kind, t);
            for a in &e.args {
                if let Some(a) = a.expr() {
                    ctx.expr(a);
                }
            }
            return ITy::Error;
        }
    }
    if let Expr::Name(n) = e.callee.as_ref()
        && ctx.candidate_probe
    {
        ctx.inference_probe_mut().call_head_nodes.insert(n.id);
    }
    let partial = e.args.iter().any(|a| a.placeholder().is_some());
    if !partial {
        return call_body(ctx, e, insert, None);
    }
    let ret = ctx.fresh_ty();
    let effect = ctx.fresh_effect();
    let old_effect = std::mem::replace(&mut ctx.effect, effect);
    let old_ret = ctx.ret.replace(ret.clone());
    let old_clauses = std::mem::take(&mut ctx.clauses);
    let old_annotation = ctx.return_annotation.take();
    let old_boundary = std::mem::replace(&mut ctx.placeholder_boundary, true);
    let old_owner = std::mem::replace(&mut ctx.return_owner, ReturnOwner::Placeholder(e.span));
    // 子の検査で誤りが起きても、call_body から戻ってから文脈を復元する。
    let ty = call_body(ctx, e, insert, Some(ret));
    ctx.effect = old_effect;
    ctx.ret = old_ret;
    ctx.clauses = old_clauses;
    ctx.return_annotation = old_annotation;
    ctx.placeholder_boundary = old_boundary;
    ctx.return_owner = old_owner;
    ty
}
// 値を関数として呼んだ診断は誤りの場合だけ作る（設計書 02-01「Function calls and the language implementation stack」）。
#[cold]
#[inline(never)]
fn report_value_call(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    n: &NameExpr,
    kind: Option<BindingKind>,
    t: ITy,
) {
    let code = if kind == Some(BindingKind::Const) {
        DiagCode::E0403
    } else {
        DiagCode::E0413
    };
    let name = n
        .path
        .iter()
        .map(|n| n.text.as_str())
        .collect::<Vec<_>>()
        .join(".");
    let mut d = DiagBuilder::new(code).primary(e.span).arg("name", name);
    if code == DiagCode::E0403 {
        let t = ctx.solver.finalize(&t, ctx.decls.resolved);
        d = d.arg(
            "found",
            t.show(&TyNames {
                bindings: &ctx.decls.resolved.bindings,
                adts: &ctx.decls.out.adts,
                effects: &ctx.decls.out.effects,
                type_params: &[],
                effect_params: &[],
                range_params: &[],
                clause_ranges: &[],
            }),
        );
    }
    let mut span = e.span;
    span.start = n.span.end;
    ctx.diagnostic(
        d.help_edits(
            if code == DiagCode::E0403 {
                "constant"
            } else {
                "remove"
            },
            vec![Edit {
                span,
                replacement: String::new(),
            }],
        )
        .build(),
    );
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn call_body(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    insert: Option<&Expr>,
    partial_ret: Option<ITy>,
) -> ITy {
    super::calls::generate(ctx, e, insert, partial_ret, None)
}
pub(super) fn declaration_params(ctx: &Body<'_, '_>, callee: &Expr) -> Vec<Option<Span>> {
    let Expr::Name(n) = callee else {
        return vec![];
    };
    let Some(id) = ctx.decls.reference(n.id) else {
        return vec![];
    };
    for m in ctx.decls.asts {
        for top in &m.decls {
            match &top.item {
                Item::Fn(f) if ctx.decls.binding(f.id) == Some(id) => {
                    return f
                        .params
                        .iter()
                        .map(|p| p.ty.as_ref().map(TypeExpr::span))
                        .collect();
                }
                Item::Effect(e) => {
                    for op in &e.ops {
                        if ctx.decls.binding(op.id) == Some(id) {
                            return op
                                .params
                                .iter()
                                .map(|p| p.ty.as_ref().map(TypeExpr::span))
                                .collect();
                        }
                    }
                }
                Item::Data(d) => {
                    if let Some(c) = d
                        .variants
                        .iter()
                        .find(|c| ctx.decls.binding(c.id) == Some(id))
                    {
                        return c.fields.iter().map(|t| Some(t.span())).collect();
                    }
                }
                Item::Impl(i) => {
                    if let Some(f) = i
                        .fns
                        .iter()
                        .find(|f| ctx.decls.binding(f.decl.id) == Some(id))
                    {
                        return f
                            .decl
                            .params
                            .iter()
                            .map(|p| p.ty.as_ref().map(TypeExpr::span))
                            .collect();
                    }
                }
                Item::Fn(_)
                | Item::Const(_)
                | Item::Alias(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::ExternalType(_)
                | Item::Error(_) => {}
            }
        }
    }
    vec![]
}
/// パイプの適用（`x |> f`）を、関数の値を呼ぶ形として型付ける。
///
/// `node` は適用の式のノードである。結果型が引数のスロットを参照するときは、
/// 呼び出しの結果型の閉じ方（Lean の `closeCallResult`、設計書 02-05「Closing call result types」）を
/// 使うために、`calls::resolve_arguments` と同じ引数の文脈とスロットを作る。
fn apply(
    ctx: &mut Body<'_, '_>,
    node: NodeId,
    callee: ITy,
    args: Vec<(ITy, &Expr)>,
    span: Span,
    _: Option<Span>,
) -> ITy {
    // 呼ぶ値が変数のときも、値の署名から関数の形を引く。結果型が引数の
    // スロットを参照するなら、直接の呼び出しと同じ閉じ方へ渡す
    // （Lean の `E_PipeApplyDirect`・`E_PipeApply` の `ValsTel`）。
    let function = function_shape(ctx, &callee);
    if let Some(ITy::Fn(function)) = &function
        && function.params.len() == args.len()
        && decides_refinements_in(ctx)
        && (super::calls::ret_needs_arg_slots(&function.ret)
            || function
                .effect
                .failures
                .iter()
                .any(super::calls::ret_needs_arg_slots))
    {
        return apply_dependent(ctx, node, function, args, span);
    }
    let params = (0..args.len()).map(|_| ctx.fresh_ty()).collect::<Vec<_>>();
    let ret = ctx.fresh_ty();
    let effect = ctx.fresh_effect();
    let contract = if params.is_empty() {
        IContract::Known(vec![])
    } else {
        ctx.solver.fresh_contract()
    };
    ctx.call_contracts.push((callee.clone(), span, span));
    equal(
        ctx,
        ITy::Fn(Box::new(IFnTy {
            contract,
            params: params.clone(),
            ret: ret.clone(),
            effect: effect.clone(),
        })),
        callee,
        span,
        ReasonKind::Call,
    );
    // パイプの適用の左辺は、値を新しい変数へ束縛する位置である。全ての引数を
    // 書いた順に積んだ文脈の下で引数の義務を作り、値の式なら同じ文脈の `Arg` の
    // 型と義務の `from` を関係の型 `R` にそろえる（設計書 02-05「Value terms and binding relations」）。
    let saved = ctx.value_context;
    let decides = decides_refinements_in(ctx);
    let mut candidates = Vec::with_capacity(args.len());
    for (index, (ty, expression)) in args.iter().enumerate() {
        if decides
            && ctx.value_context.is_some()
            && let Ok(position) = u32::try_from(index)
        {
            ctx.push_value_context(ValueCtxEntry::Arg {
                call: node,
                index: position,
                ty: ty.clone(),
            });
        }
        let parameter = function.as_ref().and_then(|function| match function {
            ITy::Fn(function) => function.params.get(index),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        });
        candidates.push(if decides {
            super::refine_value::value_candidate_for(ctx, expression, parameter)
        } else {
            None
        });
    }
    let call_context = if decides { ctx.value_context } else { None };
    for (index, ((ty, expression), param)) in args.iter().zip(params).enumerate() {
        // 呼ばれる側の型がまだ決まっていなくても、引数ごとに義務を積む。
        // 行き先の変数は、呼び出しの関数型との等しさで後から決まる。
        if let Some(context) = call_context {
            ctx.value_context = Some(context);
        }
        let mut r = reason(
            expression.span(),
            ReasonKind::CallArg {
                index: u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1),
            },
        );
        r.node = Some(expression.id());
        r.int_literal = integer_literal(ctx, expression);
        let flow = super::calls::argument_flow(ctx, ty.clone(), param, r);
        ctx.add(flow.0);
        if let (Some(Some(candidate)), Some(obligation)) = (candidates.get(index), flow.1)
            && let Ok(position) = u32::try_from(index)
        {
            ctx.push_slot_value(node, position, candidate.clone(), Some(obligation), false);
        }
    }
    ctx.value_context = saved;
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Cover,
        sub: effect,
        sup: ctx.effect.clone(),
        reason: reason(span, ReasonKind::CallEffect),
    });
    ret
}

/// 呼ぶ値の関数の型。値の署名は基の型で決まるので、変数は値の形を辿る
/// （`calls::PendingCall` の `value_signature` と同じ扱い）。
fn function_shape(ctx: &Body<'_, '_>, callee: &ITy) -> Option<ITy> {
    let zonked = ctx.solver.source_signature(callee);
    match &zonked {
        ITy::Fn(_) => Some(zonked),
        ITy::Refined(refined) => match &refined.base {
            ITy::Fn(_) => Some(zonked),
            ITy::Var(_) => value_function_shape(ctx, &refined.base),
            ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        },
        ITy::Var(_) => value_function_shape(ctx, &zonked),
        ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => None,
    }
}

fn value_function_shape(ctx: &Body<'_, '_>, value: &ITy) -> Option<ITy> {
    match ctx.solver.zonk(&ctx.solver.value_shape(value)) {
        function @ ITy::Fn(_) => Some(function),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Refined(_)
        | ITy::Error => None,
    }
}

/// 結果型が引数のスロットを参照する関数の値の適用。
///
/// `calls::resolve_arguments` と同じく、全ての引数を積んだ文脈を作り、その下で
/// 引数の義務を作る。結果型のスロットを指す `ArgSlot` は、この適用のノードと
/// 署名の位置で指す。結果型の閉じは `Body::finish` の `close_call_results` が行う。
fn apply_dependent(
    ctx: &mut Body<'_, '_>,
    node: NodeId,
    function: &IFnTy,
    args: Vec<(ITy, &Expr)>,
    span: Span,
) -> ITy {
    let ret = ctx.fresh_ty();
    let effect = ctx.fresh_effect();
    let expected_params: Vec<ITy> = function
        .params
        .iter()
        .enumerate()
        .map(|(index, param)| super::calls::bind_parameter(node, index, param))
        .collect();
    let expected_ret = super::calls::bind_result(node, function.params.len(), &function.ret);
    let saved = ctx.value_context;
    let decides = decides_refinements_in(ctx);
    let mut candidates = Vec::with_capacity(args.len());
    for (index, (ty, expression)) in args.iter().enumerate() {
        if decides
            && ctx.value_context.is_some()
            && let Ok(position) = u32::try_from(index)
        {
            ctx.push_value_context(ValueCtxEntry::Arg {
                call: node,
                index: position,
                ty: ty.clone(),
            });
        }
        let parameter = expected_params.get(index);
        candidates.push(if decides {
            super::refine_value::value_candidate_for(ctx, expression, parameter)
        } else {
            None
        });
    }
    let call_context = if decides { ctx.value_context } else { None };
    // 関数型の失敗の型も引数の下にあり、パイプの適用では引数をスロットへ写す。
    // 値の項へ畳むと Lean の `E_PipeCall*` が束縛した変数として具体化する形と
    // 食い違うので、スロットのまま残す。
    let bound_effect = IEffect {
        failures: function
            .effect
            .failures
            .iter()
            .map(|failure| {
                if super::calls::ret_needs_arg_slots(failure) {
                    super::calls::bind_result(node, function.params.len(), failure)
                } else {
                    failure.clone()
                }
            })
            .collect(),
        fixed: function.effect.fixed.clone(),
        var: function.effect.var,
    };
    // 呼び出しの関数型は形だけで比べる。引数の篩は引数ごとの義務が扱う
    // （`calls::resolve_arguments` の `result_needs_arg_slots` の分岐と同じ）。
    let call_value_help = super::calls::ret_needs_arg_slots(&function.ret)
        || function
            .effect
            .failures
            .iter()
            .any(super::calls::ret_needs_arg_slots);
    let mut bound_function = function.clone();
    bound_function.effect = bound_effect;
    let mut call_reason = reason(span, ReasonKind::Call);
    call_reason.call_value_help = call_value_help;
    ctx.add(Constraint::Equal {
        expected: super::calls::erase_parameter_refinements(&ITy::Fn(Box::new(IFnTy {
            contract: function.contract.clone(),
            params: function
                .params
                .iter()
                .map(super::calls::strip_refined)
                .collect(),
            ret: super::calls::strip_refined(&function.ret),
            effect: effect.clone(),
        }))),
        // 呼ぶ値が変数のときも、値の署名から引いた関数の形で引数と結果を消す。
        // 解く前の変数のままでは、篩を落とした形と変数の値が食い違う。
        found: super::calls::erase_parameter_refinements(&super::calls::strip_function(&ITy::Fn(
            Box::new(bound_function),
        ))),
        reason: call_reason,
    });
    ctx.add(Constraint::Equal {
        expected: expected_ret.clone(),
        found: ret.clone(),
        reason: {
            let mut r = reason(span, ReasonKind::CallArg { index: 0 });
            r.priority = Priority::Declared;
            r
        },
    });
    if let Some(id) = call_context {
        ctx.call_contexts.insert(node, id);
        ctx.call_results.insert(
            node,
            super::context::CallResult {
                open: expected_ret,
                candidates: candidates.clone(),
            },
        );
    }
    for (index, ((ty, expression), param)) in args.iter().zip(expected_params).enumerate() {
        if let Some(context) = call_context {
            ctx.value_context = Some(context);
        }
        let mut r = reason(
            expression.span(),
            ReasonKind::CallArg {
                index: u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1),
            },
        );
        r.node = Some(expression.id());
        r.int_literal = integer_literal(ctx, expression);
        let flow = super::calls::argument_flow(ctx, ty.clone(), param, r);
        ctx.add(flow.0);
        if let (Some(Some(candidate)), Some(obligation)) = (candidates.get(index), flow.1)
            && let Ok(position) = u32::try_from(index)
        {
            ctx.push_slot_value(node, position, candidate.clone(), Some(obligation), false);
        }
    }
    ctx.value_context = saved;
    let mut effect_reason = reason(span, ReasonKind::CallEffect);
    effect_reason.call_value_help = call_value_help;
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Cover,
        sub: effect,
        sup: ctx.effect.clone(),
        reason: effect_reason,
    });
    ret
}
#[inline(never)]
fn binary(ctx: &mut Body<'_, '_>, e: &BinaryExpr) -> ITy {
    let a = ctx.expr(&e.lhs);
    // `and` の右辺は左辺が真である事実の下で、`or` の右辺は左辺が偽である事実の
    // 下で型付ける（Lean の `E_And`・`E_Or` の `branchFacts`）。
    let outer = ctx.value_context;
    if matches!(e.op, BinOp::And | BinOp::Or) {
        super::refine_ctx::push_branch_fact(ctx, &a, e.op == BinOp::And);
    }
    let b = ctx.expr(&e.rhs);
    ctx.value_context = outer;
    binary_constraints(ctx, e, a, b)
}
/// 定数の整数の式を畳む。幅付きの整数のリテラルと、加減算・単項の負号を読む。
fn constant_integer_expression(ctx: &Body<'_, '_>, expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Paren(paren) => constant_integer_expression(ctx, &paren.inner),
        Expr::Lit(lit) => match ctx.decls.out.lit_values.get(lit.id)? {
            crate::types::ConstValue::Integer(value) => Some(i128::from(*value)),
            crate::types::ConstValue::Integer8(value) => Some(i128::from(*value)),
            crate::types::ConstValue::Integer16(value) => Some(i128::from(*value)),
            crate::types::ConstValue::Integer32(value) => Some(i128::from(*value)),
            crate::types::ConstValue::UnsignedInteger16(value) => Some(i128::from(*value)),
            crate::types::ConstValue::UnsignedInteger32(value) => Some(i128::from(*value)),
            crate::types::ConstValue::UnsignedInteger64(value) => Some(i128::from(*value)),
            crate::types::ConstValue::Byte(value) => Some(i128::from(*value)),
            crate::types::ConstValue::Float(_)
            | crate::types::ConstValue::String(_)
            | crate::types::ConstValue::Character(_)
            | crate::types::ConstValue::Boolean(_)
            | crate::types::ConstValue::Unit
            | crate::types::ConstValue::Decimal(_)
            | crate::types::ConstValue::Ctor { .. }
            | crate::types::ConstValue::List(_)
            | crate::types::ConstValue::Map(_)
            | crate::types::ConstValue::Set(_)
            | crate::types::ConstValue::Float32(_) => None,
        },
        Expr::Unary(unary) if unary.op == UnOp::Neg => {
            constant_integer_expression(ctx, &unary.operand)?.checked_neg()
        }
        Expr::Binary(binary) => {
            let left = constant_integer_expression(ctx, &binary.lhs)?;
            let right = constant_integer_expression(ctx, &binary.rhs)?;
            match binary.op {
                BinOp::Add => left.checked_add(right),
                BinOp::Sub => left.checked_sub(right),
                // 積は表層の証明書が結果の値を作れないため畳まない。
                BinOp::Mul => None,
                BinOp::IntDiv => {
                    if right == 0 || right == i128::MIN {
                        None
                    } else {
                        left.checked_div(right)
                    }
                }
                BinOp::Mod => {
                    if right == 0 || right == i128::MIN {
                        None
                    } else {
                        left.checked_rem(right)
                    }
                }
                BinOp::Div
                | BinOp::Eq
                | BinOp::Ne
                | BinOp::Lt
                | BinOp::Le
                | BinOp::Gt
                | BinOp::Ge
                | BinOp::And
                | BinOp::Or => None,
            }
        }
        Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::If(_)
        | Expr::Match(_)
        | Expr::Lambda(_)
        | Expr::Return(_)
        | Expr::Try(_)
        | Expr::Block(_)
        | Expr::Lazy(_)
        | Expr::With(_)
        | Expr::Handle(_)
        | Expr::Resume(_)
        | Expr::Error(_) => None,
    }
}

/// 第二相へ渡すのは出どころの型と値の候補だけであり、ここでは関係を選ばない。
/// 値の式でない被演算子は closeCallResult が層を除くので保持しない（設計書 02-05「Determining refinement layers」）。
#[inline(never)]
fn defer_binary_relation(
    ctx: &mut Body<'_, '_>,
    e: &BinaryExpr,
    result: ITy,
    left: ITy,
    right: ITy,
) {
    if !ctx.solver.records_layers()
        || !matches!(
            e.op,
            BinOp::Add
                | BinOp::Sub
                | BinOp::IntDiv
                | BinOp::Mod
                | BinOp::Lt
                | BinOp::Le
                | BinOp::Gt
                | BinOp::Ge
                | BinOp::Eq
                | BinOp::Ne
        )
    {
        return;
    }
    let constant_operand = |expr: &Expr| -> Option<super::refine_value::ValueCandidate> {
        if !matches!(e.op, BinOp::IntDiv | BinOp::Mod) {
            return None;
        }
        constant_integer_expression(ctx, expr)
            .map(|value| super::refine_value::ValueCandidate::Term(Term::Integer(value)))
    };
    let Some(left_value) =
        super::refine_value::value_candidate(ctx, &e.lhs).or_else(|| constant_operand(&e.lhs))
    else {
        return;
    };
    let Some(right_value) =
        super::refine_value::value_candidate(ctx, &e.rhs).or_else(|| constant_operand(&e.rhs))
    else {
        return;
    };
    ctx.solver.layer_operator(
        result,
        super::solve::layers::PendingOperator {
            node: e.id,
            op: OpName::Bin(e.op),
            operands: vec![left, right],
            candidates: vec![left_value, right_value],
        },
    );
}

#[inline(never)]
fn defer_negate_relation(ctx: &mut Body<'_, '_>, e: &UnaryExpr, result: ITy, operand: ITy) {
    if !ctx.solver.records_layers() {
        return;
    }
    let Some(value) = super::refine_value::value_candidate(ctx, &e.operand) else {
        return;
    };
    ctx.solver.layer_operator(
        result,
        super::solve::layers::PendingOperator {
            node: e.id,
            op: OpName::Un(e.op),
            operands: vec![operand],
            candidates: vec![value],
        },
    );
}

#[inline(never)]
fn binary_constraints(ctx: &mut Body<'_, '_>, e: &BinaryExpr, a: ITy, b: ITy) -> ITy {
    let t = ctx.fresh_ty();
    let op = OpName::Bin(e.op);
    let left = a.clone();
    let right = b.clone();
    for (found, expr) in [(a, &e.lhs), (b, &e.rhs)] {
        let mut r = reason(expr.span(), ReasonKind::Operands { op });
        r.int_literal = integer_literal(ctx, expr);
        // 両入力から共通の引数型への適合を変性に従って検査する。
        // Base で内側の層を同値化すると、不変位置の衝突と共変位置の
        // 合流を区別できない（設計書 02-05「Determining refinement layers」、Lean の coerceExpr）。
        let (flow, _) = super::calls::argument_flow(ctx, found, t.clone(), r);
        ctx.add(flow);
    }
    let mut r = reason(e.span, ReasonKind::Operator { op });
    if e.op == BinOp::Div {
        // 主な位置は式全体だが、div への修正案は演算子だけを置き換える。
        r.related = Some(e.op_span);
    }
    let result = match e.op {
        BinOp::Add => {
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::ADD,
                reason: r,
            });
            base_result(ctx, &t, e)
        }
        BinOp::Sub | BinOp::Mul => {
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::ARITH,
                reason: r,
            });
            base_result(ctx, &t, e)
        }
        BinOp::Div => {
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::DIV,
                reason: r,
            });
            base_result(ctx, &t, e)
        }
        BinOp::IntDiv | BinOp::Mod => {
            r.span = e.op_span;
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::INT_DIV,
                reason: r,
            });
            base_result(ctx, &t, e)
        }
        BinOp::Eq | BinOp::Ne => {
            ctx.add(Constraint::Equality {
                ty: t.clone(),
                reason: r,
            });
            basic(B::BOOLEAN)
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::ORD,
                reason: r,
            });
            basic(B::BOOLEAN)
        }
        BinOp::And | BinOp::Or => {
            equal(
                ctx,
                basic(B::BOOLEAN),
                t.clone(),
                e.op_span,
                ReasonKind::Logic { op },
            );
            basic(B::BOOLEAN)
        }
    };
    let result_var = ctx.fresh_ty();
    ctx.add(Constraint::Base {
        from: result.clone(),
        to: result_var.clone(),
        reason: reason(e.span, ReasonKind::Operator { op }),
    });
    defer_binary_relation(ctx, e, result_var.clone(), left, right);
    ctx.operand_types.insert(e.id, t);
    result_var
}

/// 条件の位置の連言だけを辿る。通常の連言の型は Boolean のままに保ち、
/// 左辺の真の事実の下で右辺を検査する。括弧と左右の入れ子も同じ順で扱う
/// （設計書 01-12「Operators」）。構文の深さに応じた Rust の再帰は増やさない。
#[inline(never)]
fn if_condition(ctx: &mut Body<'_, '_>, expression: &Expr) -> ITy {
    enum Task<'a> {
        Visit(&'a Expr),
        Left(&'a Expr, &'a BinaryExpr),
        Right(&'a Expr, &'a BinaryExpr, ITy, Option<ValueCtxId>),
        Paren(&'a Expr),
    }
    let mut tasks = vec![Task::Visit(expression)];
    let mut result = ITy::Error;
    while let Some(task) = tasks.pop() {
        match task {
            Task::Visit(e) => {
                if let Expr::Paren(p) = e {
                    tasks.push(Task::Paren(e));
                    tasks.push(Task::Visit(&p.inner));
                } else if let Expr::Binary(b) = e
                    && b.op == BinOp::And
                {
                    tasks.push(Task::Left(e, b));
                    tasks.push(Task::Visit(&b.lhs));
                } else {
                    result = ctx.expr(e);
                }
            }
            Task::Left(e, b) => {
                tasks.push(Task::Right(e, b, result.clone(), ctx.value_context));
                push_if_true_facts(ctx, &b.lhs, &result);
                tasks.push(Task::Visit(&b.rhs));
            }
            Task::Right(e, b, left, outer) => {
                ctx.value_context = outer;
                result = binary_constraints(ctx, b, left, result);
                result = finish_expr(ctx, e, result);
            }
            Task::Paren(e) => result = finish_expr(ctx, e, result),
        }
    }
    result
}

/// 連言の真の枝には左右の型の事実を順に足す。葉は既存の branchFacts を
/// 通すため、値でない被演算子の境界や、証明できない事実の選別を保てる。
/// or・not・guard・通常の束縛へはこの入口を使わない（設計書 01-12「Operators」）。
#[inline(never)]
fn push_if_true_facts(ctx: &mut Body<'_, '_>, expression: &Expr, ty: &ITy) {
    let mut pending = vec![expression];
    while let Some(e) = pending.pop() {
        if let Expr::Paren(p) = e {
            pending.push(&p.inner);
        } else if let Expr::Binary(b) = e
            && b.op == BinOp::And
        {
            pending.push(&b.rhs);
            pending.push(&b.lhs);
        } else {
            let cond = if e.id() == expression.id() {
                ty.clone()
            } else if let Some(cond) = ctx.expr_types.get(e.id()) {
                cond.clone()
            } else {
                ctx.diagnostic(internal_diagnostic(
                    "check",
                    super::text::CONDITION_TYPE_MISSING,
                    None,
                    FaultThread::Stage,
                ));
                return;
            };
            super::refine_ctx::push_branch_fact(ctx, &cond, true);
        }
    }
}

/// `if` の条件を型付け、`Boolean` への流れを積む。
/// 入れ子の `if` で再帰する `if_expr` の枠を増やさないよう、別の関数に置く。
#[inline(never)]
fn if_head(ctx: &mut Body<'_, '_>, e: &IfExpr) -> ITy {
    let c = if_condition(ctx, &e.cond);
    flow(
        ctx,
        c.clone(),
        basic(B::BOOLEAN),
        &e.cond,
        ReasonKind::IfCondition,
        None,
        false,
    );
    c
}

#[inline(never)]
fn if_expr(ctx: &mut Body<'_, '_>, e: &IfExpr) -> ITy {
    let c = if_head(ctx, e);
    // 真の枝は条件の型の全ての篩を真で開いた事実の下で型付ける
    // （Lean の `E_If`・`E_ElseIf`・`E_IfOnly` の `branchFacts`）。
    let outer = ctx.value_context;
    push_if_true_facts(ctx, &e.cond, &c);
    let a = expected_branch_block(ctx, e.id, &e.then_block);
    let then_ctx = ctx
        .last_block_context
        .or(ctx.value_context)
        .unwrap_or_else(|| value_context_id(ctx));
    // 分岐の事実は枝の外の文へ残さない（Lean の `B_Seq`）。`if … return` の
    // 後の文へ渡す偽の枝の事実は、`block` が文の並びで足す（Lean の `B_SeqFacts`）。
    ctx.value_context = outer;
    let Some(branch) = &e.else_branch else {
        remember_if_only_condition(ctx, e.id, &c);
        equal(
            ctx,
            basic(B::UNIT),
            a,
            e.then_block.span,
            ReasonKind::IfNoElse,
        );
        return basic(B::UNIT);
    };
    super::refine_ctx::push_branch_fact(ctx, &c, false);
    let else_fact_ctx = ctx.value_context.unwrap_or_else(|| value_context_id(ctx));
    let b = match branch {
        ElseBranch::Block(b) => expected_branch_block(ctx, e.id, b),
        ElseBranch::If(i) => {
            // else if の式は偽の枝の事実の下で型付ける（Lean の `E_ElseIf`）。
            let t = if_expr(ctx, i);
            ctx.record_type(i.id, t.clone());
            t
        }
    };
    finish_if(ctx, e, branch, (&a, then_ctx), (&b, else_fact_ctx), outer)
}

/// 両方の枝を型付けた後に、枝の理由と値の候補を集めて合流の出どころを記録する。
/// 偽の枝の理由と候補は、文脈を `outer` へ戻す前に集める。
#[inline(never)]
fn finish_if(
    ctx: &mut Body<'_, '_>,
    e: &IfExpr,
    branch: &ElseBranch,
    (a, then_ctx): (&ITy, ValueCtxId),
    (b, else_fact_ctx): (&ITy, ValueCtxId),
    outer: Option<ValueCtxId>,
) -> ITy {
    let (else_reason, else_value, else_final_context) = match branch {
        ElseBranch::Block(b) => (
            branch_reason(ctx, b),
            block_value_candidate(ctx, b),
            ctx.last_block_context,
        ),
        // 入れ子の if は値の式ではないので、候補は無い。
        ElseBranch::If(i) => (reason(i.span, ReasonKind::IfBranches), None, None),
    };
    let else_ctx = else_final_context
        .or(ctx.value_context)
        .unwrap_or(else_fact_ctx);
    ctx.value_context = outer;
    let result = expected_branch_result(ctx, e.id);
    let then_reason = branch_reason(ctx, &e.then_block);
    let then_value = block_value_candidate(ctx, &e.then_block);
    // 合流の出どころを記録する。結果の変数は、解く段の後戻りの箇所で
    // 合流の型へ結ぶ（Lean の `E_If` の `joinType`、第7.2.6節）。
    // 深い入れ子でも `if_expr` の枠を増やさないよう、出どころの組み立ては
    // 再帰の外の補助へ出す（設計書 02-01「Function calls and the language implementation stack」）。
    finish_if_join(
        ctx,
        e,
        branch,
        &result,
        (
            (a, &then_reason, &then_value),
            (b, &else_reason, &else_value),
        ),
        then_ctx,
        else_ctx,
    );
    result
}
type JoinBranch<'a> = (
    &'a ITy,
    &'a Reason,
    &'a Option<super::refine_value::ValueCandidate>,
);

// 分岐の不一致は結果の式を指し、整数から Float への修正案もその式に付ける
// （設計書 02-05「Constraint generation」「Error reporting and continuing checking」）。
#[inline(never)]
fn finish_if_join(
    ctx: &mut Body<'_, '_>,
    expression: &IfExpr,
    branch: &ElseBranch,
    result: &ITy,
    branches: (JoinBranch<'_>, JoinBranch<'_>),
    left_ctx: ValueCtxId,
    right_ctx: ValueCtxId,
) {
    let (left, right) = branches;
    push_join_pair(ctx, result, left, right, left_ctx, right_ctx, expression.id);
    let record_matches = (ctx.candidate_joins || !ctx.fixed_joins.is_empty())
        && ctx
            .joins
            .last()
            .is_some_and(|record| record.guide_node == Some(expression.id));
    let has_fixed = ctx.fixed_joins.contains_key(&expression.id);
    let (left_never, right_never) = if record_matches || has_fixed {
        let left = block_never_returns(ctx, &expression.then_block);
        let right = match branch {
            ElseBranch::Block(block) => block_never_returns(ctx, block),
            ElseBranch::If(inner) => if_never_returns(ctx, inner),
        };
        (left, right)
    } else {
        (false, false)
    };
    if record_matches && let Some(record) = ctx.joins.last_mut() {
        if let Some(source) = record.sources.first_mut() {
            source.never_returns = left_never;
        }
        if let Some(source) = record.sources.get_mut(1) {
            source.never_returns = right_never;
        }
    }
    if let Some(fixed) = ctx.fixed_joins.get(&expression.id).cloned() {
        let saved = ctx.value_context;
        if left_never {
            equal(
                ctx,
                fixed.clone(),
                left.0.clone(),
                expression.then_block.span,
                ReasonKind::IfBranches,
            );
        } else {
            ctx.value_context = Some(left_ctx);
            flow_with_reason_value(
                ctx,
                left.0.clone(),
                result.clone(),
                left.1.clone(),
                left.2.clone(),
            );
        }
        if right_never {
            equal(
                ctx,
                fixed,
                right.0.clone(),
                right.1.span,
                ReasonKind::IfBranches,
            );
        } else {
            ctx.value_context = Some(right_ctx);
            flow_with_reason_value(
                ctx,
                right.0.clone(),
                result.clone(),
                right.1.clone(),
                right.2.clone(),
            );
        }
        ctx.value_context = saved;
    } else {
        flow_with_reason_value(
            ctx,
            left.0.clone(),
            result.clone(),
            left.1.clone(),
            left.2.clone(),
        );
        flow_with_reason_value(
            ctx,
            right.0.clone(),
            result.clone(),
            right.1.clone(),
            right.2.clone(),
        );
    }
}

fn branch_reason(ctx: &Body<'_, '_>, block: &Block) -> Reason {
    match block.stmts.last() {
        Some(Stmt::Expr(expr)) => {
            let mut r = reason(expr.span(), ReasonKind::IfBranches);
            r.int_literal = integer_literal(ctx, expr);
            r
        }
        Some(Stmt::Bind(_) | Stmt::Error(_)) | None => reason(block.span, ReasonKind::IfBranches),
    }
}

/// ブロックの末尾の値の式の候補（Lean の `B_Last` の `blockAs`）。
/// 末尾が束縛の文なら、ブロックの値は Unit であり候補は無い。
pub(super) fn block_value_candidate(
    ctx: &Body<'_, '_>,
    block: &Block,
) -> Option<super::refine_value::ValueCandidate> {
    match block.stmts.last() {
        Some(Stmt::Expr(expr)) => super::refine_value::value_candidate(ctx, expr),
        Some(Stmt::Bind(_) | Stmt::Error(_)) | None => None,
    }
}

/// 行き先がパターンを読むときだけ、末尾が文字列の定数式ならその値の候補も作る。
pub(super) fn block_pattern_value_candidate(
    ctx: &mut Body<'_, '_>,
    block: &Block,
    to: &ITy,
) -> Option<super::refine_value::ValueCandidate> {
    match block.stmts.last() {
        Some(Stmt::Expr(expr)) => super::refine_value::value_candidate_for(ctx, expr, Some(to)),
        Some(Stmt::Bind(_) | Stmt::Error(_)) | None => None,
    }
}

/// 二つの出どころの合流を記録する。深い入れ子の if で `if_expr` の枠を増やさない
/// よう、値の複製と出どころの組み立てをこの補助の中で行う（設計書 02-01
/// 「Function calls and the language implementation stack」）。
#[inline(never)]
fn push_join_pair(
    ctx: &mut Body<'_, '_>,
    result: &ITy,
    left: (&ITy, &Reason, &Option<super::refine_value::ValueCandidate>),
    right: (&ITy, &Reason, &Option<super::refine_value::ValueCandidate>),
    left_ctx: ValueCtxId,
    right_ctx: ValueCtxId,
    node: NodeId,
) {
    let context = value_context_id(ctx);
    let sources = vec![
        JoinSource {
            ty: left.0.clone(),
            ctx: context,
            branch_ctx: left_ctx,
            never_returns: false,
            value: left.2.clone(),
            reason: left.1.clone(),
        },
        JoinSource {
            ty: right.0.clone(),
            ctx: context,
            branch_ctx: right_ctx,
            never_returns: false,
            value: right.2.clone(),
            reason: right.1.clone(),
        },
    ];
    push_join_record(ctx, result, sources, true, Some(node));
}

/// 合流の出どころを記録する（設計書 02-05「Joining types with refinements」）。結果の変数でなければ記録しない。
pub(super) fn push_join(ctx: &mut Body<'_, '_>, result: &ITy, sources: Vec<JoinSource>) {
    push_join_record(ctx, result, sources, false, None);
}

fn push_join_record(
    ctx: &mut Body<'_, '_>,
    result: &ITy,
    sources: Vec<JoinSource>,
    candidates: bool,
    guide_node: Option<NodeId>,
) {
    let ITy::Var(var) = result else {
        return;
    };
    let index = ctx.joins.len();
    ctx.join_index.insert(var.0, index);
    ctx.joins.push(JoinRecord {
        var: *var,
        sources,
        list: false,
        list_node: None,
        candidates,
        guide_node,
        match_guide: false,
    });
}

/// リストの要素型の合流を記録する。篩を持たない要素でも、要素型を未確定の
/// ままにしない（単独の要素のリストを `List[_]` にしない）。
pub(super) fn push_list_join(
    ctx: &mut Body<'_, '_>,
    node: NodeId,
    result: &ITy,
    sources: Vec<JoinSource>,
) {
    let ITy::Var(var) = result else {
        return;
    };
    let index = ctx.joins.len();
    ctx.join_index.insert(var.0, index);
    ctx.joins.push(JoinRecord {
        var: *var,
        sources,
        list: true,
        list_node: Some(node),
        candidates: false,
        guide_node: None,
        match_guide: false,
    });
}

/// 合流の位置の値の文脈。文脈の無い本体（標準ライブラリなど）では、写せない
/// 番号を渡し、含意の問い合わせを失敗として扱わせる。
pub(super) fn value_context_id(ctx: &Body<'_, '_>) -> ValueCtxId {
    ctx.value_context.unwrap_or(ValueCtxId(u32::MAX))
}

/// 期待型の位置で型付けられる式の、呼び出しのノードを記録する。
///
/// 束縛の右辺と `return` の値は、Lean の `B_Bind`・`E_ReturnTail` が `coerceExpr` の
/// `exprAs` で期待型へ合わせる位置である。括弧と if・match の枝の末尾にも
/// 期待型を伝える（`E_Paren`・`E_If`・`E_ElseIf`・`E_Match`）。
pub(super) fn mark_expected_call(ctx: &mut Body<'_, '_>, e: &Expr, destination: Option<&ITy>) {
    let mut pending = vec![e];
    while let Some(expression) = pending.pop() {
        match expression {
            Expr::Paren(paren) => pending.push(&paren.inner),
            Expr::Call(call) => {
                ctx.expected_calls.insert(call.id);
                if let Some(destination) = destination {
                    ctx.expected_destinations
                        .insert(call.id, destination.clone());
                }
            }
            Expr::If(branch)
                if expected_branch_destination(ctx, destination)
                    && branch.else_branch.is_some() =>
            {
                mark_expected_if(ctx, branch, destination, &mut pending);
            }
            Expr::Match(branch) if expected_branch_destination(ctx, destination) => {
                if let Some(destination) = destination {
                    ctx.expected_destinations
                        .insert(branch.id, destination.clone());
                }
                for arm in &branch.arms {
                    if let Some(Stmt::Expr(last)) = arm.body.stmts.last() {
                        // 腕の義務の位置（腕の本体）から末尾の呼び出しを引く
                        // （`close_call_results` の枝の付け替え用。記録はこの
                        // 側に置き、if・match の再帰の枠へ局所や呼び出しを足さない）。
                        record_branch_tail(ctx, arm.body.span, last);
                        pending.push(last);
                    }
                }
            }
            Expr::Handle(handle) => {
                if let Some(destination) = destination {
                    ctx.expected_destinations
                        .insert(handle.id, destination.clone());
                }
            }
            Expr::Lit(_)
            | Expr::Interp(_)
            | Expr::Name(_)
            | Expr::Unit(_)
            | Expr::List(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::If(_)
            | Expr::Match(_)
            | Expr::Lambda(_)
            | Expr::Return(_)
            | Expr::Try(_)
            | Expr::Block(_)
            | Expr::Lazy(_)
            | Expr::With(_)
            | Expr::Resume(_)
            | Expr::Error(_) => {}
        }
    }
}
/// 期待型の下の枝の末尾の式が（括弧を除いて）呼び出しなら、枝の義務の
/// 位置からその呼び出しを引けるように記録する。
#[inline(never)]
fn record_branch_tail(ctx: &mut Body<'_, '_>, span: Span, last: &Expr) {
    let mut expr = last;
    loop {
        match expr {
            Expr::Paren(paren) => expr = paren.inner.as_ref(),
            Expr::Call(call) => {
                ctx.branch_tail_calls.insert(span, call.id);
                return;
            }
            Expr::Lit(_)
            | Expr::Interp(_)
            | Expr::Name(_)
            | Expr::Unit(_)
            | Expr::List(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::If(_)
            | Expr::Match(_)
            | Expr::Lambda(_)
            | Expr::Return(_)
            | Expr::Try(_)
            | Expr::Block(_)
            | Expr::Lazy(_)
            | Expr::With(_)
            | Expr::Handle(_)
            | Expr::Resume(_)
            | Expr::Error(_) => return,
        }
    }
}

/// else if の鎖も明示の積み重ねで辿り、各枝の末尾だけに期待型を渡す。
/// 途中の文は Unit の検査を保つ（設計書 02-05「Constraint generation」）。
fn mark_expected_if<'a>(
    ctx: &mut Body<'_, '_>,
    mut branch: &'a IfExpr,
    destination: Option<&ITy>,
    pending: &mut Vec<&'a Expr>,
) {
    loop {
        if let Some(destination) = destination {
            ctx.expected_destinations
                .insert(branch.id, destination.clone());
        }
        if let Some(Stmt::Expr(last)) = branch.then_block.stmts.last() {
            // if の枝の義務の位置は末尾の式の位置（`branch_reason`）。
            record_branch_tail(ctx, last.span(), last);
            pending.push(last);
        }
        match &branch.else_branch {
            Some(ElseBranch::Block(block)) => {
                if let Some(Stmt::Expr(last)) = block.stmts.last() {
                    record_branch_tail(ctx, last.span(), last);
                    pending.push(last);
                }
                break;
            }
            Some(ElseBranch::If(next)) => branch = next,
            None => break,
        }
    }
}

/// 呼び出しの引数の位置の match は、引数の期待型を結果型として各腕の検査へ接続する。
///
/// Lean の直接の呼び出しは、値でない引数を期待型なしで推論して束縛する
/// （`.call` の `inferExprsFuel`）。引数の位置で期待型の下に検査できるのは、結果型を
/// 構文に持つ `.matchE` だけである。if・else if は構文に結果型を持たず、枝の合流
/// （`joinType`）の型で引数の型と比べるので、期待型を渡さない。match の結果型は
/// 呼び出しの外の文脈で書ける型に限るので、引数のスロット（`ArgSlot`）を読む
/// 期待型も渡さない。根の一致を確かめ、条件や照合の対象へ期待型を漏らさない
/// （設計書 01-12「Surface checking and acceptance with refinements」）。
#[inline(never)]
fn mark_expected_argument_branch(ctx: &mut Body<'_, '_>, expression: &Expr) {
    if matches!(expression, Expr::Match(_))
        && let Some((root, destination)) = ctx.scoped_calls.expected_value_type.clone()
        && root == expression.id()
        && super::context::arg_slot_calls_in_ty(&destination).is_empty()
    {
        mark_expected_call(ctx, expression, Some(&destination));
    }
}

/// 層の決定を行う本体で、篩を持つ確定した期待型だけを採る。
/// 標準本体の既存の検査経路と、未固定の型引数の既定化を変えない
/// （設計書 02-05「Determining refinement layers」）。
fn expected_branch_destination(ctx: &Body<'_, '_>, destination: Option<&ITy>) -> bool {
    !ctx.solver.skip_provenance
        && destination.is_some_and(|ty| {
            ty.has_refinement()
                && !ctx.solver.unresolved_type(ty)
                && expected_branch_keeps_ranges(ty)
        })
}

/// 明示の範囲を含む期待型では、先に範囲の合流を行う既存の経路を保つ。
/// 枝へ先渡しすると Scope の検査の選択まで変わり、篩だけの変更でなくなる
/// （設計書 02-05「Joining types with refinements」）。
fn expected_branch_keeps_ranges(ty: &ITy) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Con(_, args, index) => {
                if *index != crate::types::builtin::RangeIndex::TOP {
                    return false;
                }
                pending.extend(args);
            }
            ITy::App(_, args) => pending.extend(args),
            ITy::Refined(refined) => pending.push(&refined.base),
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
    true
}

/// 明示の期待型が持つ篩へ枝ごとに流し、推論の合流による忘却を挟まない。
/// 期待型の無い位置は従来の合流を保つ（設計書 02-05「Constraint generation」）。
#[inline(never)]
fn expected_branch_result(ctx: &mut Body<'_, '_>, node: NodeId) -> ITy {
    if expected_branch_destination(ctx, ctx.expected_destinations.get(node))
        && let Some(destination) = ctx.expected_destinations.get(node)
    {
        return destination.clone();
    }
    ctx.fresh_ty()
}

/// if の各枝の Flow と篩の義務は、条件の事実を積んだ文脈の下で検査する。
/// 外側の合流へ戻すと、枝の中だけで成立する証拠が失われる
/// （設計書 02-05「Generating refinement obligations」）。
#[inline(never)]
fn expected_branch_block(ctx: &mut Body<'_, '_>, node: NodeId, block: &Block) -> ITy {
    if expected_branch_destination(ctx, ctx.expected_destinations.get(node))
        && let Some(destination) = ctx.expected_destinations.get(node).cloned()
    {
        let reason = branch_reason(ctx, block);
        return branch_block_into(ctx, block, destination, reason);
    }
    ctx.block(block)
}

/// 枝のブロックの末尾の型を、そのブロックの末尾の文脈（末尾が束縛の文ならその直前）の下で
/// 期待の型へ流し、期待の型を返す。
/// 枝の中の束縛（利用者の書いた束縛と hoist の段の隠れた束縛）を読む末尾の篩は、その文脈では
/// 範囲の中にある。外の文脈へ戻ってから比べると、範囲の外の層が落ちて篩が失われる
/// （Lean の `coerceBlock`。設計書 02-05「Generating refinement obligations」）。
fn branch_block_into(
    ctx: &mut Body<'_, '_>,
    block: &Block,
    destination: ITy,
    reason: Reason,
) -> ITy {
    ctx.block_into(block, |ctx, source| {
        let value = block_pattern_value_candidate(ctx, block, &destination);
        flow_with_reason_value(ctx, source, destination.clone(), reason, value);
        destination
    })
}

/// 期待型の位置を、ラムダの注釈の代わりに採れるか。
///
/// 型が未確定の位置を採ると、本体を型付ける前に呼び出しの型変数が決まり、
/// 基準の版と違う順序で推論が進む。誤りのあるプログラムでは、同じ不一致を
/// もう一度報告しうる（設計書 02-05「Error reporting and continuing checking」）。型が確定した
/// 位置だけを採り、未確定の位置は従来の新しい型変数に任せる。
fn adoptable_lambda_position(ctx: &Body<'_, '_>, ty: &ITy) -> bool {
    !ctx.solver.unresolved_type(ty)
}

/// 値の位置の期待型から、ラムダが写す関数型を引く。
///
/// 呼び出しの引数の位置では、`calls::evaluate_arguments` がその式の根の期待型を
/// `scoped_calls.expected_value_type` に置く。ラムダはその期待型の引数と結果を
/// 自分の注釈として使う（Lean の `E_Lam` を期待型の下で読む形。S/CheckInfer.lean
/// のラムダの腕は `.lam names ps r ...` の `ps`・`r` をそのまま使う）。
/// 根が違う入れ子の式へ期待を漏らさない。
fn expected_lambda_shape(ctx: &Body<'_, '_>, node: NodeId) -> Option<IFnTy> {
    let (root, expected) = ctx.scoped_calls.expected_value_type.as_ref()?;
    if *root != node {
        return None;
    }
    match ctx.solver.zonk(expected) {
        ITy::Fn(function) => Some(*function),
        ITy::Refined(refined) => match ctx.solver.zonk(&refined.base) {
            ITy::Fn(function) => Some(*function),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        },
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

/// ラムダの本体の型（引数を局所 `Local` で指す形）を、関数値の型（`Tel` の
/// 数え方で自分の引数を `Bound` で指す形）へ戻す。
///
/// `depth` はその位置が読むラムダの引数の数である。引数 `j`（古い順）の局所は
/// `Bound(depth − j)` になる。`TypeckOutput` の関数型は本体の局所を参照できず、
/// 局所のまま外へ流すと、呼び出し側の値の文脈に無い局所を義務が読んでしまう
/// （`bind_result_locals` の逆）。
fn abstract_lambda_ty(ty: &ITy, locals: &[BindingId], depth: usize) -> ITy {
    match ty {
        ITy::Refined(refined) => ITy::Refined(Box::new(IRefinedTy {
            base: abstract_lambda_ty(&refined.base, locals, depth),
            binder: refined.binder.clone(),
            pred: crate::types::refine::SharedPred::new(abstract_lambda_pred(
                &refined.pred,
                locals,
                depth,
            )),
        })),
        ITy::Con(con, args, range) => ITy::Con(
            *con,
            args.iter()
                .map(|arg| abstract_lambda_ty(arg, locals, depth))
                .collect(),
            range.clone(),
        ),
        ITy::App(head, args) => ITy::App(
            *head,
            args.iter()
                .map(|arg| abstract_lambda_ty(arg, locals, depth))
                .collect(),
        ),
        ITy::Fn(function) => {
            // 入れ子の関数型の引数は、その関数型自身の番号を先に占める。
            let mut params = Vec::with_capacity(function.params.len());
            for (index, param) in function.params.iter().enumerate() {
                params.push(abstract_lambda_ty(
                    param,
                    locals,
                    depth.saturating_add(index),
                ));
            }
            let count = function.params.len();
            ITy::Fn(Box::new(IFnTy {
                contract: function.contract.clone(),
                params,
                ret: abstract_lambda_ty(&function.ret, locals, depth.saturating_add(count)),
                effect: IEffect {
                    failures: function
                        .effect
                        .failures
                        .iter()
                        .map(|failure| {
                            abstract_lambda_ty(failure, locals, depth.saturating_add(count))
                        })
                        .collect(),
                    fixed: function.effect.fixed.clone(),
                    var: function.effect.var,
                },
            }))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

/// 述語の中のラムダの引数の局所を `Bound` へ戻す（`abstract_lambda_ty` の述語）。
fn abstract_lambda_pred(pred: &Pred, locals: &[BindingId], depth: usize) -> Pred {
    match pred {
        Pred::True => Pred::True,
        Pred::False => Pred::False,
        Pred::Eq(left, right) => Pred::Eq(
            abstract_lambda_term(left, locals, depth),
            abstract_lambda_term(right, locals, depth),
        ),
        Pred::ObsEq(sort, left, right) => Pred::ObsEq(
            sort.clone(),
            abstract_lambda_term(left, locals, depth),
            abstract_lambda_term(right, locals, depth),
        ),
        Pred::Le(left, right) => Pred::Le(
            abstract_lambda_term(left, locals, depth),
            abstract_lambda_term(right, locals, depth),
        ),
        Pred::Lt(left, right) => Pred::Lt(
            abstract_lambda_term(left, locals, depth),
            abstract_lambda_term(right, locals, depth),
        ),
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => Pred::Compare {
            sort: sort.clone(),
            op: op.clone(),
            left: abstract_lambda_term(left, locals, depth),
            right: abstract_lambda_term(right, locals, depth),
        },
        Pred::FloatClass {
            width,
            class,
            value,
        } => Pred::FloatClass {
            width: width.clone(),
            class: class.clone(),
            value: abstract_lambda_term(value, locals, depth),
        },
        Pred::DecimalRepresented(value) => {
            Pred::DecimalRepresented(abstract_lambda_term(value, locals, depth))
        }
        Pred::CharactersIn { text, lo, hi } => Pred::CharactersIn {
            text: abstract_lambda_term(text, locals, depth),
            lo: *lo,
            hi: *hi,
        },
        Pred::Member { kind, value, range } => Pred::Member {
            kind: *kind,
            value: abstract_lambda_term(value, locals, depth),
            range: range.clone(),
        },
        Pred::ConstructorIs { value, constructor } => Pred::ConstructorIs {
            value: abstract_lambda_term(value, locals, depth),
            constructor: constructor.clone(),
        },
        Pred::And(left, right) => Pred::And(
            Box::new(abstract_lambda_pred(left, locals, depth)),
            Box::new(abstract_lambda_pred(right, locals, depth)),
        ),
        Pred::Or(left, right) => Pred::Or(
            Box::new(abstract_lambda_pred(left, locals, depth)),
            Box::new(abstract_lambda_pred(right, locals, depth)),
        ),
        Pred::Not(argument) => Pred::Not(Box::new(abstract_lambda_pred(argument, locals, depth))),
    }
}

/// 項の中のラムダの引数の局所を `Bound` へ戻す（`abstract_lambda_ty` の項）。
fn abstract_lambda_term(term: &Term, locals: &[BindingId], depth: usize) -> Term {
    match term {
        Term::Var(TermVar::Local(binding)) => {
            match locals
                .iter()
                .take(depth)
                .position(|candidate| candidate == binding)
            {
                // 古い引数ほど外側の番号になる（一番新しい引数が `Bound(1)`）。
                Some(position) => match u32::try_from(depth.saturating_sub(position)) {
                    Ok(index) => Term::Var(TermVar::Bound(index)),
                    Err(_) => term.clone(),
                },
                None => term.clone(),
            }
        }
        Term::ListValue(items) => Term::ListValue(
            items
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| abstract_lambda_term(item, locals, depth))
                })
                .collect(),
        ),
        Term::MapValue { keys, values } => Term::MapValue {
            keys: keys
                .iter()
                .map(|key| {
                    key.as_ref()
                        .map(|key| abstract_lambda_term(key, locals, depth))
                })
                .collect(),
            values: values
                .iter()
                .map(|value| {
                    value
                        .as_ref()
                        .map(|value| abstract_lambda_term(value, locals, depth))
                })
                .collect(),
        },
        Term::SetValue(items) => Term::SetValue(
            items
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| abstract_lambda_term(item, locals, depth))
                })
                .collect(),
        ),
        Term::App { head, arguments } => Term::App {
            head: head.clone(),
            arguments: arguments
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| abstract_lambda_term(item, locals, depth))
                })
                .collect(),
        },
        Term::DataValue {
            constructor,
            fields,
        } => Term::DataValue {
            constructor: constructor.clone(),
            fields: fields
                .iter()
                .map(|field| {
                    field
                        .as_ref()
                        .map(|field| abstract_lambda_term(field, locals, depth))
                })
                .collect(),
        },
        Term::Field(field, inner) => Term::Field(
            field.clone(),
            Box::new(abstract_lambda_term(inner, locals, depth)),
        ),
        Term::Measure(measure, inner) => Term::Measure(
            measure.clone(),
            Box::new(abstract_lambda_term(inner, locals, depth)),
        ),
        Term::Add(left, right) => Term::Add(
            Box::new(abstract_lambda_term(left, locals, depth)),
            Box::new(abstract_lambda_term(right, locals, depth)),
        ),
        Term::Neg(inner) => Term::Neg(Box::new(abstract_lambda_term(inner, locals, depth))),
        Term::Scale(coefficient, inner) => Term::Scale(
            *coefficient,
            Box::new(abstract_lambda_term(inner, locals, depth)),
        ),
        Term::Var(TermVar::Bound(_) | TermVar::ArgSlot { .. })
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

/// ラムダの引数一つの型を、推論で固定した型・注釈・期待型の順に決める。
/// 入れ子のラムダの再帰の枠を大きくしないよう、この関数の外へ置く。
#[inline(never)]
fn lambda_param_type(
    ctx: &mut Body<'_, '_>,
    lambda: NodeId,
    expected: Option<&IFnTy>,
    index: usize,
    param: &crate::syntax::ast::Param,
    param_bindings: &[BindingId],
) -> ITy {
    let fixed = u32::try_from(index).ok().and_then(|index| {
        ctx.decls
            .fixed_inference
            .get(&super::inference::InferenceKey::LambdaParam { lambda, index })
            .cloned()
    });
    if let Some(ty) = fixed {
        return bind_param_locals(index, &super::context::lift(&ty), param_bindings);
    }
    let t = match &param.ty {
        Some(t) => ctx.annotation(t),
        // 注釈の無い引数は、期待型の同じ位置の型から採る。期待型の中の
        // 前の引数を指す番号は、このラムダの局所へ移す。
        None => expected
            .and_then(|function| function.params.get(index))
            .filter(|param| adoptable_lambda_position(ctx, param))
            .cloned()
            .unwrap_or_else(|| ctx.fresh_ty()),
    };
    // 注釈は本体の局所を `Local` で参照する。署名の型と同じ規約で、前の引数を
    // 指す番号があれば局所へ移す（入れ子の関数型の引数はそのまま残す）。
    let bound = bind_param_locals(index, &t, param_bindings);
    if param.ty.is_some() {
        let origin = ctx.decls.binding(param.id).map_or(
            super::candidate_flow::FlowNode::Expr(param.id),
            super::candidate_flow::FlowNode::Binding,
        );
        ctx.record_user_annotation_type(&bound, origin);
    }
    bound
}

#[inline(never)]
fn lambda(ctx: &mut Body<'_, '_>, e: &LambdaExpr) -> ITy {
    let saved_context = ctx.value_context;
    // 期待型の下では、注釈の無い引数と結果はその型を採る。本体の呼び出しが
    // 引数の篩を事実として使えるように、本体を型付ける前に決めておく。
    let expected = expected_lambda_shape(ctx, e.id);
    let expected_is_none = expected.is_none();
    let effect = ctx.fresh_effect();
    let mut params = vec![];
    let mut param_bindings = Vec::with_capacity(e.params.len());
    for (index, p) in e.params.iter().enumerate() {
        let t = lambda_param_type(ctx, e.id, expected.as_ref(), index, p, &param_bindings);
        if let Some(id) = ctx.decls.binding(p.id) {
            ctx.note_inference_lambda_param(e.id, index, id, &t, expected_is_none, p.ty.is_some());
            ctx.locals.insert(id, t.clone());
            ctx.push_value_context(ValueCtxEntry::Binding {
                binding: id,
                ty: t.clone(),
            });
            param_bindings.push(id);
        }
        ctx.record_type(p.id, t.clone());
        params.push(t);
    }
    // 結果型は引数と同じ位置から見える。名前付きの関数の署名と同じく、引数を
    // 登録した後に変換する。引数より先に変換すると、結果型が引数を観測できない。
    let all_params = param_bindings.len() == e.params.len();
    let ret = match &e.ret {
        Some(t) => lambda_annotated_result(ctx, e.id, t, all_params, &param_bindings),
        // 注釈の無い結果型は、期待型の結果を採る（期待型の引数を指す番号は
        // このラムダの局所へ移す）。本体の `return` はこの型への流れとして
        // 義務が残るので、結果型を本体の型と等号で結ばない。
        None => {
            ctx.lambda_return_expected.push(None);
            match expected
                .as_ref()
                .filter(|function| all_params && adoptable_lambda_position(ctx, &function.ret))
            {
                Some(function) => bind_result_locals(&function.ret, &param_bindings),
                None => ctx.fresh_ty(),
            }
        }
    };
    let old_annotation = std::mem::replace(
        &mut ctx.return_annotation,
        e.ret.as_ref().map(TypeExpr::span),
    );
    let old_owner = std::mem::replace(&mut ctx.return_owner, ReturnOwner::Lambda);
    let prologue = lambda_prologue(ctx, e);
    ctx.lambda_stack.push(e.id);
    let body = ctx.block_in(&e.body, effect.clone(), Some(ret.clone()));
    ctx.lambda_stack.pop();
    ctx.lambda_return_expected.pop();
    ctx.return_owner = old_owner;
    ctx.return_annotation = old_annotation;
    let result = lambda_result(
        ctx,
        LambdaResultInput {
            e,
            ret,
            effect,
            params,
            body,
            param_bindings: &param_bindings,
            prologue: &prologue,
        },
    );
    ctx.value_context = saved_context;
    result
}
/// ラムダの本体へ入る前に、`uses` の失敗の型を引数の局所の下で下ろし、
/// 本体の `Failure.raise` が宣言した失敗の型で引数を照合できるようにする。
/// 再帰するラムダの枠を増やさないよう、局所の写しと退避はこの関数の箱へ置く。
struct LambdaPrologue {
    declared_effect: Option<IEffect>,
    old_raise: Option<ITy>,
}

#[inline(never)]
fn lambda_prologue(ctx: &mut Body<'_, '_>, e: &LambdaExpr) -> Box<LambdaPrologue> {
    let declared_effect = e.uses.as_ref().map(|u| {
        let annotation_values = ctx.annotation_values();
        let (uses, _) = ctx
            .decls
            .uses_with_values(Some(u), &ctx.scope, Some(&annotation_values));
        ctx.take_pending_patterns();
        fixed(uses)
    });
    let old_raise = ctx.expected_raise_failures.take();
    ctx.expected_raise_failures = declared_effect.as_ref().and_then(|effect| {
        (effect.failures.len() == 1)
            .then(|| effect.failures.first().cloned())
            .flatten()
    });
    Box::new(LambdaPrologue {
        declared_effect,
        old_raise,
    })
}

// 本体から戻った後の制約・AST の複製を、ラムダの各段の枠から分ける
// （設計書 02-03「Nesting depth」）。
struct LambdaResultInput<'a> {
    e: &'a LambdaExpr,
    ret: ITy,
    effect: IEffect,
    params: Vec<ITy>,
    body: ITy,
    param_bindings: &'a [BindingId],
    prologue: &'a LambdaPrologue,
}

#[inline(never)]
fn lambda_result(ctx: &mut Body<'_, '_>, input: LambdaResultInput<'_>) -> ITy {
    let LambdaResultInput {
        e,
        ret,
        effect,
        params,
        body,
        param_bindings,
        prologue,
    } = input;
    let declared_effect = prologue.declared_effect.clone();
    ctx.expected_raise_failures = prologue.old_raise.clone();
    let end = body_end(&e.body);
    ctx.body_returns.insert(
        end,
        BodyReturn {
            annotated: e.ret.is_some(),
            ty: ret.clone(),
            owner: ReturnOwner::Lambda,
        },
    );
    ctx.lambda_body_ends.insert(e.body.span, end);
    equal(ctx, basic(B::UNIT), body, end, ReasonKind::FnBody);
    let exposed = if let Some(fixed) = declared_effect {
        // コードの探索の検査だけ: 宣言した集合は行の変数を持たないので、出どころの表のために本体の行を控える
        if ctx.decls.ide && e.uses.is_some() {
            ctx.ide_lambda_rows.insert(e.id, effect.clone());
        }
        if let Some(u) = &e.uses {
            let mut r = reason(e.span, ReasonKind::LambdaUses);
            r.related = Some(u.span);
            ctx.add(Constraint::EffSub {
                relation: crate::typeck::infer::EffectRelation::Cover,
                sub: effect.clone(),
                sup: fixed.clone(),
                reason: r,
            });
        }
        fixed
    } else {
        effect.clone()
    };
    // 本体の呼び出しを検査した時点ではラムダの宣言した潜在エフェクトが
    // まだ無い。`uses` を書いたラムダは決まったここで、開いた範囲が宣言に
    // 覆われるかを比べる。`uses` を書かないラムダの潜在エフェクトは本体から
    // 推論して解いた後に決まるので、比べる検査を解く段の後まで残す
    // （設計書 01-12「Lists, lambdas, conditionals, and match」のラムダの潜在エフェクト。
    // Lean の `E_Lam` は本体を潜在エフェクトで型付け、注釈の無い潜在エフェクトは
    // 推論で埋まる）。
    let declared = e.uses.is_some();
    let mut remaining = Vec::new();
    for pending in std::mem::take(&mut ctx.pending_lambda_opens) {
        if pending.lambda != e.id || !declared {
            remaining.push(pending);
            continue;
        }
        let covered = exposed.var.is_none()
            && super::scoped_calls::open_effects_covered(&exposed.fixed, &pending.callee);
        if !covered {
            ctx.diagnostic(super::text::scope_admission_diagnostic(
                &pending.effect_name,
                pending.span,
            ));
        }
    }
    ctx.pending_lambda_opens = remaining;
    // 戻り値の変数は解決後に判定する。本体の走査はここですでに終わっている。
    if !always_block(&e.body) {
        let mut r = reason(e.body.span, ReasonKind::LambdaReturn);
        r.related = e.ret.as_ref().map(TypeExpr::span);
        ctx.add(Constraint::Equal {
            expected: ret.clone(),
            found: basic(B::UNIT),
            reason: r,
        });
    }
    // Body は AST の寿命を持たず、後検査は本体全体を辿るため複製を残す。
    // 本体の走査中に後検査を移すと、制約の解決後に出す診断の順序が変わる。
    ctx.lambda_returns.push((e.body.clone(), ret.clone()));
    // 関数値の型は、自分の引数を本体の局所ではなく `Bound` で指す。局所のまま
    // 外へ流すと、呼び出し側の文脈に無い局所を義務や検査器が読む
    // （設計書 02-05「Closing call result types」。Lean の `E_Lam` は `.fn names ps r ε` を返す）。
    let count = params.len();
    let (value_params, value_ret, value_effect) = if param_bindings.len() == count {
        // 注釈の結果型は `solver.known` の変数を経て決まる。局所を数える前に
        // 解いて、注釈の型そのものを写す。
        let mut value_params = Vec::with_capacity(count);
        for (index, param) in params.iter().enumerate() {
            let resolved = ctx.solver.source_signature(param);
            value_params.push(abstract_lambda_ty(&resolved, param_bindings, index));
        }
        let resolved_ret = ctx.solver.source_signature(&ret);
        let value_ret = abstract_lambda_ty(&resolved_ret, param_bindings, count);
        let mut failures = Vec::with_capacity(exposed.failures.len());
        for failure in &exposed.failures {
            let resolved = ctx.solver.zonk(failure);
            failures.push(abstract_lambda_ty(&resolved, param_bindings, count));
        }
        (
            value_params,
            value_ret,
            IEffect {
                failures,
                fixed: exposed.fixed.clone(),
                var: exposed.var,
            },
        )
    } else {
        (params, ret, exposed)
    };
    ctx.lambda_effects.insert(e.id, value_effect.clone());
    ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(e.params.iter().map(|p| p.name.text.clone()).collect()),
        params: value_params,
        ret: value_ret,
        effect: value_effect,
    }))
}
/// else の無い if の真の枝が必ず抜けるとき、偽の枝の事実 q を後ろの文の文脈の最後に置く
/// （Lean の `E_IfOnlyFacts`・`B_SeqFacts`。Φ' は Φ ++ [q]）。q を交換の型 `refinement(u: Unit) where q` に
/// 書くので、真の枝は、最後の文を辿って `return` に着く形に限る（`exit_tails`）。`else if` の
/// 連なりで、最後の else が無く、全ての枝がその形のときは、各条件の偽の事実の連言を q にする
/// （Lean の `E_ElseIf` は二つの枝の型 `refinement(u: Unit) where q` を結ぶ）。
/// 直前の else の無い if の条件の型を、文の並びの `push_exit_fact` のために残す。
#[inline(never)]
fn remember_if_only_condition(ctx: &mut Body<'_, '_>, node: NodeId, cond: &ITy) {
    // 文脈は if の文脈（Lean の `.ifOnly` の Γ・Φ）。`or` の版の照会をこの文脈で作る。
    ctx.last_if_only_condition = Some((node, cond.clone(), ctx.value_context));
}
/// 必ず抜ける枝の、型を決める経路の終わりの `return` と `match` を集める。Lean のブロックの
/// 型は最後の文の型であり、`if`・`else` は二つの枝の型を、`match` は注釈の型を持つ。
/// 最後の文を辿って全ての経路が `return` に着くときだけ真を返す（`Block.Exits` より狭い）。
fn exit_tails(b: &Block, out: &mut Vec<NodeId>) -> bool {
    match b.stmts.last() {
        Some(Stmt::Expr(e)) => exit_tail_expr(e, out),
        Some(Stmt::Bind(_) | Stmt::Error(_)) | None => false,
    }
}
fn exit_tail_expr(e: &Expr, out: &mut Vec<NodeId>) -> bool {
    match e {
        Expr::Return(r) => {
            out.push(r.id);
            true
        }
        Expr::Paren(p) => exit_tail_expr(&p.inner, out),
        Expr::Block(b) => exit_tails(&b.body, out),
        Expr::If(i) => exit_tail_if(i, out),
        Expr::Match(m) => {
            if m.arms.is_empty() || m.arms.iter().any(|a| a.guard.is_some()) {
                return false;
            }
            for arm in &m.arms {
                if !exit_tails(&arm.body, out) {
                    return false;
                }
            }
            out.push(m.id);
            true
        }
        Expr::Lit(_)
        | Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::Lambda(_)
        | Expr::Try(_)
        | Expr::Lazy(_)
        | Expr::With(_)
        | Expr::Handle(_)
        | Expr::Resume(_)
        | Expr::Error(_) => false,
    }
}
fn exit_tail_if(i: &IfExpr, out: &mut Vec<NodeId>) -> bool {
    exit_tails(&i.then_block, out)
        && match &i.else_branch {
            Some(ElseBranch::Block(b)) => exit_tails(b, out),
            Some(ElseBranch::If(n)) => exit_tail_if(n, out),
            None => false,
        }
}
/// `or` の木（括弧を含む）の葉。後ろの文へ渡す事実は各葉の偽の事実の連言である
/// （Lean の条件の位置の篩付きの `or` の版）。
fn or_leaves<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    if let Expr::Paren(p) = e {
        return or_leaves(&p.inner, out);
    }
    if let Expr::Binary(b) = e
        && b.op == BinOp::Or
    {
        or_leaves(&b.lhs, out);
        or_leaves(&b.rhs, out);
        return;
    }
    out.push(e);
}
/// `or` の木（括弧を剥がす）を `nodes` へ積み、根の番号を返す。葉は `or` でない式である。
fn or_tree(e: &Expr, nodes: &mut Vec<super::context::OrNode>) -> usize {
    if let Expr::Paren(p) = e {
        return or_tree(&p.inner, nodes);
    }
    let node = if let Expr::Binary(b) = e
        && b.op == BinOp::Or
    {
        let left = or_tree(&b.lhs, nodes);
        let right = or_tree(&b.rhs, nodes);
        super::context::OrNode::Or(left, right)
    } else {
        super::context::OrNode::Leaf(e.id())
    };
    let index = nodes.len();
    nodes.push(node);
    index
}
/// 腕の事実を後ろの文へ渡す match の形。最後の腕だけが終わらず、そのパターンは変数か
/// `_` で、前の腕は全て `[]` のパターンで、最後の文を辿って `return` に着く。ガードは無い。
/// 後ろの文へ渡す事実は、前の腕の除外（Lean の `excludedTests`）`0 < List.length(xs)` を、
/// 照合する値のスロットから元の変数 `xs` へ写したものである（リストの関係は長さの等式）。
fn exit_match_shape(e: &MatchExpr) -> bool {
    let Some((last, earlier)) = e.arms.split_last() else {
        return false;
    };
    !earlier.is_empty()
        && e.arms.iter().all(|arm| arm.guard.is_none())
        && matches!(
            last.patterns.as_slice(),
            [Pattern::Wildcard(_) | Pattern::Var(_)]
        )
        && !always_block(&last.body)
        && earlier.iter().all(|arm| {
            arm.patterns.iter().all(|p| {
                matches!(p, Pattern::List(l)
                    if l.before.is_empty() && l.rest.is_none() && l.after.is_empty())
            }) && exit_tails(&arm.body, &mut Vec::new())
        })
}
/// 文の並び（最後の文を除く）の match が `exit_match_shape` で、照合する値が局所の変数なら、q の候補を置く。
#[inline(never)]
fn set_exit_matches(ctx: &mut Body<'_, '_>, b: &Block) {
    let Some((_, earlier)) = b.stmts.split_last() else {
        return;
    };
    for s in earlier {
        if let Stmt::Expr(e) = s {
            set_exit_match(ctx, e);
        }
    }
}
fn set_exit_match(ctx: &mut Body<'_, '_>, e: &Expr) {
    let Expr::Match(m) = e else { return };
    if !exit_match_shape(m) {
        return;
    }
    let Some(super::refine_value::ValueCandidate::Term(term @ Term::Var(TermVar::Local(_)))) =
        super::refine_value::value_candidate(ctx, &m.scrutinee)
    else {
        return;
    };
    let q = Pred::Lt(
        Term::Integer(0),
        Term::Measure(crate::types::refine::Measure::ListLength, Box::new(term)),
    );
    ctx.exit_matches.insert(m.id, q);
}
/// `match_expr` が結果の型を `refinement(u: Unit) where q` にした match の後ろの文へ q を置き、前の腕の
/// 終わりの `return` と match の交換の型に `refinement(u: Unit) where q` を記録する。記録は match の
/// ノードを鍵にして引くので、腕の中の別の match の文が取り違えない。結果の型を
/// `refinement(u: Unit) where q` にした match は、ここで必ず記録する（記録しないと、抜ける腕を合流から
/// 除いた処理系の受理に対して、交換の `return` の型が `Unit` のまま残る）。
#[inline(never)]
fn push_exit_match_fact(ctx: &mut Body<'_, '_>, e: &Expr) {
    let Expr::Match(m) = e else { return };
    if ctx.exit_match_fact.is_empty() {
        return;
    }
    let Some((q, destination)) = ctx.exit_match_fact.remove(&m.id) else {
        return;
    };
    let context = ctx.push_value_context(ValueCtxEntry::Fact {
        pred: q,
        append: true,
    });
    ctx.exit_match_forms.push((m.id, context, destination));
    let mut tails = vec![m.id];
    if let Some((_, earlier)) = m.arms.split_last() {
        for arm in earlier {
            exit_tails(&arm.body, &mut tails);
        }
    }
    for node in tails {
        ctx.exit_facts.push((node, context));
    }
}
#[inline(never)]
fn push_exit_fact(ctx: &mut Body<'_, '_>, e: &Expr) {
    push_exit_match_fact(ctx, e);
    let Some((node, last_cond, if_context)) = ctx.last_if_only_condition.take() else {
        return;
    };
    let Expr::If(first) = e else { return };
    // `if c1 then … else if c2 then … else if cn then … end if` の各枝が終わりで抜ける形。
    let mut tails = Vec::new();
    let mut chain = Vec::new();
    let mut i = first;
    loop {
        if !always_block(&i.then_block) || !exit_tails(&i.then_block, &mut tails) {
            return;
        }
        chain.push(i);
        match &i.else_branch {
            None => break,
            Some(ElseBranch::If(next)) => i = next,
            Some(ElseBranch::Block(_)) => return,
        }
    }
    if i.id != node {
        return;
    }
    // 前の条件は今の偽の枝の事実（条件の型の事実）を、最後の条件は `or` の両辺の偽の事実を使う。
    let mut conds = Vec::new();
    let earlier_conds = chain.split_last().map_or(&[][..], |(_, earlier)| earlier);
    for earlier in earlier_conds {
        match ctx.expr_types.get(earlier.cond.id()) {
            Some(ty) => conds.push(ty.clone()),
            None => return,
        }
    }
    let mut leaves = Vec::new();
    or_leaves(&i.cond, &mut leaves);
    let or_condition = leaves.len() > 1;
    if or_condition {
        for leaf in leaves {
            match ctx.expr_types.get(leaf.id()) {
                Some(ty) => conds.push(ty.clone()),
                None => return,
            }
        }
    } else {
        conds.push(last_cond);
    }
    let context = if let [only] = conds.as_slice() {
        super::refine_ctx::push_branch_fact(ctx, only, false)
    } else {
        super::refine_ctx::push_exit_conjunction(ctx, &conds)
    };
    if let Some(context) = context {
        for node in tails {
            ctx.exit_facts.push((node, context));
        }
        // `or` の条件では、Lean は偽の枝の事実から q を示す照会を作り、示せなければ事実を
        // 渡さない（`E_IfOnly`）。同じ照会を後で作って数える。
        if or_condition && let Some(if_context) = if_context {
            let mut nodes = Vec::new();
            let root = or_tree(&i.cond, &mut nodes);
            ctx.exit_or_plans.push(super::context::ExitOrPlan {
                fact: context,
                context: if_context,
                nodes,
                root,
                span: i.cond.span(),
            });
        }
    }
}
#[inline(never)]
pub(super) fn block(ctx: &mut Body<'_, '_>, b: &Block) -> ITy {
    set_exit_matches(ctx, b);
    let mut result = basic(B::UNIT);
    let mut tail_context = None;
    for (i, s) in b.stmts.iter().enumerate() {
        if i.saturating_add(1) == b.stmts.len() && matches!(s, Stmt::Bind(_)) {
            tail_context = Some(ctx.value_context);
        }
        match s {
            Stmt::Bind(bind) => {
                bind_stmt(ctx, bind);
                result = basic(B::UNIT);
            }
            Stmt::Expr(e) => {
                result = ctx.expr(e);
                if let Expr::Binary(b) = e
                    && b.op == BinOp::Eq
                    && let Expr::Name(n) = b.lhs.as_ref()
                {
                    ctx.expr_stmts.insert(e.span(), (n.span, b.rhs.span()));
                }
                if i.saturating_add(1) != b.stmts.len() {
                    equal(
                        ctx,
                        basic(B::UNIT),
                        result.clone(),
                        e.span(),
                        ReasonKind::ExprStmt,
                    );
                    push_exit_fact(ctx, e);
                }
            }
            Stmt::Error(_) => result = ITy::Error,
        }
    }
    if let Some(Stmt::Expr(expr)) = b.stmts.last()
        && let Some(&binding) = ctx.refine_value_sources.get(&expr.span())
    {
        ctx.refine_value_sources.insert(b.span, binding);
    }
    // 入れ子のブロックが書いた値を、このブロックの値で置き換える。
    ctx.last_tail_context = tail_context.unwrap_or(ctx.value_context);
    ctx.record_type(b.id, result.clone());
    result
}
#[inline(never)]
pub(super) fn pattern(ctx: &mut Body<'_, '_>, p: &Pattern) -> ITy {
    pattern_with_annotation(ctx, p, None)
}
/// 注釈を持つ束縛のパターン。注釈の型を渡すと、一番外側の変数の型をその型へ
/// 生成の時点で結ぶ。注釈の変数を未束縛のまま残すと、優先度の高い戻り値の流れが
/// 先に変数を返り値の型へ結び、注釈を契約として読む流れが行き先の篩へ抜ける。
/// 受理を広げないため、注釈の型は生成の時点で確定させる（設計書 01-12「Refinement
/// normal forms and constraint interpretation」）。
fn pattern_with_annotation(ctx: &mut Body<'_, '_>, p: &Pattern, annotation: Option<&ITy>) -> ITy {
    let t = match p {
        Pattern::Var(p) => {
            let t = match annotation {
                // 注釈を指す既知の型変数を作り、流れを解く前に型を確定させる。
                // 注釈の流れの行き先と同じ変数を指すので、注釈の流れが型の誤りに
                // なったときの印も変数の使い先へ伝わる。
                Some(t) => ctx.solver.known(t.clone()),
                None => ctx.fresh_ty(),
            };
            if let Some(id) = ctx.decls.binding(p.id) {
                ctx.locals.insert(id, t.clone());
                ctx.push_value_context(ValueCtxEntry::Binding {
                    binding: id,
                    ty: t.clone(),
                });
            }
            t
        }
        Pattern::Wildcard(_) => ctx.fresh_ty(),
        Pattern::Unit(_) => basic(B::UNIT),
        Pattern::Lit(p) => literal(ctx, p.id, p.span, &p.lit, p.negative),
        Pattern::Ctor(p) => ctor_pattern(ctx, p),
        Pattern::Record(p) => super::records::pattern(ctx, p),
        Pattern::Range(_) | Pattern::List(_) => super::pattern_ext::pattern(ctx, p),
        Pattern::Error(_) => ITy::Error,
    };
    ctx.record_type(p.id(), t.clone());
    t
}
fn poison_pattern(ctx: &mut Body<'_, '_>, pattern: &Pattern) {
    let mut pending = vec![pattern];
    while let Some(p) = pending.pop() {
        ctx.record_type(p.id(), ITy::Error);
        match p {
            Pattern::Var(v) => {
                if let Some(id) = ctx.decls.binding(v.id) {
                    ctx.locals.insert(id, ITy::Error);
                }
            }
            Pattern::Ctor(c) => pending.extend(&c.args),
            Pattern::Record(r) => pending.extend(r.fields.iter().map(|f| &f.pattern)),
            Pattern::List(list) => {
                pending.extend(list.before.iter().chain(&list.after));
                if let Some(rest) = &list.rest {
                    ctx.record_type(rest.id, ITy::Error);
                    if let Some(id) = ctx.decls.binding(rest.id) {
                        ctx.locals.insert(id, ITy::Error);
                    }
                }
            }
            Pattern::Wildcard(_)
            | Pattern::Unit(_)
            | Pattern::Lit(_)
            | Pattern::Range(_)
            | Pattern::Error(_) => {}
        }
    }
}
pub(super) fn literal(
    ctx: &mut Body<'_, '_>,
    id: NodeId,
    span: Span,
    l: &Literal,
    negative: bool,
) -> ITy {
    let (ty, value, error) = match l {
        Literal::Int { radix, digits }
        | Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S64,
        } => {
            let v = u64::from_str_radix(digits, *radix).ok().and_then(|n| {
                if negative {
                    if n == 1_u64.checked_shl(63).unwrap_or(0) {
                        Some(i64::MIN)
                    } else {
                        i64::try_from(n).ok().and_then(i64::checked_neg)
                    }
                } else {
                    i64::try_from(n).ok()
                }
            });
            (
                B::INTEGER,
                v.map(ConstValue::Integer),
                Some(DiagCode::E0408),
            )
        }
        Literal::Float(s)
        | Literal::WidthFloat {
            text: s,
            suffix: FloatSuffix::F64,
        } => {
            let v = s
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| if negative { -v } else { v });
            (B::FLOAT, v.map(ConstValue::Float), Some(DiagCode::E0409))
        }
        Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::U8,
        } => {
            if negative {
                invalid_negation(ctx, span, B::BYTE);
                return basic(B::BYTE);
            }
            let value = u64::from_str_radix(digits, *radix)
                .ok()
                .and_then(|n| u8::try_from(n).ok());
            (B::BYTE, value.map(ConstValue::Byte), Some(DiagCode::E0446))
        }
        Literal::WidthInt {
            radix,
            digits,
            suffix,
        } => {
            let ty = match suffix {
                IntegerSuffix::S8 => B::INTEGER8,
                IntegerSuffix::S16 => B::INTEGER16,
                IntegerSuffix::S32 => B::INTEGER32,
                IntegerSuffix::U16 => B::UNSIGNED_INTEGER16,
                IntegerSuffix::U32 => B::UNSIGNED_INTEGER32,
                IntegerSuffix::U64 => B::UNSIGNED_INTEGER64,
                IntegerSuffix::S64 => B::INTEGER,
                IntegerSuffix::U8 => B::BYTE,
            };
            if negative
                && matches!(
                    suffix,
                    IntegerSuffix::U16 | IntegerSuffix::U32 | IntegerSuffix::U64
                )
            {
                invalid_negation(ctx, span, ty);
                return basic(ty);
            }
            // 大きさを u64 で読み、負号はより広い整数で適用してから目的の幅へ検査する。
            // 符号付きの最小値と u64 の上半分を、正の i64 に収める必要がない。
            let magnitude = u64::from_str_radix(digits, *radix).ok();
            let signed = magnitude.and_then(|n| {
                let n = i128::from(n);
                if negative { n.checked_neg() } else { Some(n) }
            });
            let value = match suffix {
                IntegerSuffix::S8 => signed
                    .and_then(|n| i8::try_from(n).ok())
                    .map(ConstValue::Integer8),
                IntegerSuffix::S16 => signed
                    .and_then(|n| i16::try_from(n).ok())
                    .map(ConstValue::Integer16),
                IntegerSuffix::S32 => signed
                    .and_then(|n| i32::try_from(n).ok())
                    .map(ConstValue::Integer32),
                IntegerSuffix::U16 => magnitude
                    .and_then(|n| u16::try_from(n).ok())
                    .map(ConstValue::UnsignedInteger16),
                IntegerSuffix::U32 => magnitude
                    .and_then(|n| u32::try_from(n).ok())
                    .map(ConstValue::UnsignedInteger32),
                IntegerSuffix::U64 => magnitude.map(ConstValue::UnsignedInteger64),
                IntegerSuffix::S64 | IntegerSuffix::U8 => None,
            };
            (ty, value, Some(DiagCode::E0447))
        }
        Literal::WidthFloat {
            suffix: FloatSuffix::F32,
            text,
        } => {
            let value = text
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| ConstValue::Float32(if negative { -v } else { v }));
            (B::FLOAT32, value, Some(DiagCode::E0448))
        }
        Literal::Decimal(s) => {
            let v = Decimal::parse_literal(s).map(|v| if negative { v.negate() } else { v });
            let code = if s.split_once('.').is_some_and(|(_, f)| f.len() > 28) {
                DiagCode::E0420
            } else {
                DiagCode::E0421
            };
            (B::DECIMAL, v.map(ConstValue::Decimal), Some(code))
        }
        Literal::Str(s) => (B::STRING, Some(ConstValue::String(s.clone())), None),
        Literal::Char(c) => (B::CHARACTER, Some(ConstValue::Character(*c)), None),
        Literal::Bool(b) => (B::BOOLEAN, Some(ConstValue::Boolean(*b)), None),
    };
    if let Some(v) = value {
        ctx.decls.out.lit_values.insert(id, v);
    } else if let Some(code) = error {
        let mut d = DiagBuilder::new(code).primary(span);
        if matches!(code, DiagCode::E0408 | DiagCode::E0446) {
            d = d.note("range");
        }
        if code == DiagCode::E0447 {
            let (minimum, maximum) = integer_range(ty);
            d = d
                .arg("ty", ty.display_name().unwrap_or_default())
                .arg("minimum", minimum)
                .arg("maximum", maximum)
                .note("range");
        }
        ctx.diagnostic(d.build());
    }
    basic(ty)
}

fn integer_range(ty: B) -> (String, String) {
    match ty {
        B::INTEGER8 => (i8::MIN.to_string(), i8::MAX.to_string()),
        B::INTEGER16 => (i16::MIN.to_string(), i16::MAX.to_string()),
        B::INTEGER32 => (i32::MIN.to_string(), i32::MAX.to_string()),
        B::UNSIGNED_INTEGER16 => (u16::MIN.to_string(), u16::MAX.to_string()),
        B::UNSIGNED_INTEGER32 => (u32::MIN.to_string(), u32::MAX.to_string()),
        B::UNSIGNED_INTEGER64 => (u64::MIN.to_string(), u64::MAX.to_string()),
        _ => (String::new(), String::new()),
    }
}

fn invalid_negation(ctx: &mut Body<'_, '_>, span: Span, ty: B) {
    ctx.diagnostic(
        DiagBuilder::new(DiagCode::E0405)
            .arg("ty", ty.display_name().unwrap_or_default())
            .arg("op", super::text::operator_spelling(OpName::Un(UnOp::Neg)))
            .primary(span)
            .build(),
    );
}

fn always_expr(e: &Expr) -> bool {
    match e {
        Expr::Return(_) => true,
        Expr::Paren(p) => always_expr(&p.inner),
        Expr::If(i) => always_if(i),
        Expr::Match(m) => !m.arms.is_empty() && m.arms.iter().all(|a| always_block(&a.body)),
        Expr::Block(e) => always_block(&e.body),
        Expr::With(w) => always_block(&w.body),
        Expr::Lit(_)
        | Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::Lambda(_)
        | Expr::Try(_)
        | Expr::Lazy(_)
        | Expr::Handle(_)
        | Expr::Resume(_)
        | Expr::Error(_) => false,
    }
}
fn always_if(i: &IfExpr) -> bool {
    always_block(&i.then_block)
        && i.else_branch.as_ref().is_some_and(|b| match b {
            ElseBranch::Block(b) => always_block(b),
            ElseBranch::If(i) => always_if(i),
        })
}
fn always_block(b: &Block) -> bool {
    b.stmts
        .iter()
        .any(|s| matches!(s,Stmt::Expr(e) if always_expr(e)))
}

#[inline(never)]
fn block_never_returns(ctx: &Body<'_, '_>, block: &Block) -> bool {
    if let Some(cached) = ctx.never_returns_cache.borrow().get(&block.id).copied() {
        return cached;
    }
    let result = if always_block(block) {
        true
    } else if let Some(Stmt::Expr(expr)) = block.stmts.last() {
        expr_never_returns(ctx, expr)
    } else {
        false
    };
    ctx.never_returns_cache
        .borrow_mut()
        .insert(block.id, result);
    result
}

#[inline(never)]
fn expr_never_returns(ctx: &Body<'_, '_>, expr: &Expr) -> bool {
    let mut current = expr;
    loop {
        match current {
            Expr::Return(_) => return true,
            Expr::Paren(paren) => current = &paren.inner,
            Expr::Block(block) => {
                let Some(Stmt::Expr(inner)) = block.body.stmts.last() else {
                    return false;
                };
                current = inner;
            }
            Expr::With(with) => {
                let Some(Stmt::Expr(inner)) = with.body.stmts.last() else {
                    return false;
                };
                current = inner;
            }
            Expr::If(branch) => return if_never_returns(ctx, branch),
            Expr::Match(m) => {
                return !m.arms.is_empty()
                    && m.arms
                        .iter()
                        .rev()
                        .all(|arm| block_never_returns(ctx, &arm.body));
            }
            Expr::Call(call) => {
                return ctx.decls.resolved.stdlib("Benitoite.Failure.raise")
                    == ctx.decls.reference(call.callee.id())
                    && call.args.iter().all(|arg| arg.placeholder().is_none());
            }
            Expr::Lit(_)
            | Expr::Interp(_)
            | Expr::Name(_)
            | Expr::Unit(_)
            | Expr::List(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::Lambda(_)
            | Expr::Try(_)
            | Expr::Lazy(_)
            | Expr::Handle(_)
            | Expr::Resume(_)
            | Expr::Error(_) => return false,
        }
    }
}

#[inline(never)]
fn if_never_returns(ctx: &Body<'_, '_>, branch: &IfExpr) -> bool {
    if let Some(cached) = ctx.never_returns_cache.borrow().get(&branch.id).copied() {
        return cached;
    }
    let mut then_blocks = Vec::new();
    let mut current = branch;
    let result = loop {
        then_blocks.push(&current.then_block);
        match &current.else_branch {
            Some(ElseBranch::Block(block)) => {
                if !block_never_returns(ctx, block) {
                    break false;
                }
                break then_blocks
                    .into_iter()
                    .all(|block| block_never_returns(ctx, block));
            }
            Some(ElseBranch::If(inner)) => current = inner,
            None => break false,
        }
    };
    ctx.never_returns_cache
        .borrow_mut()
        .insert(branch.id, result);
    result
}

fn body_end(b: &Block) -> Span {
    match b.stmts.last() {
        Some(Stmt::Expr(e)) => e.span(),
        Some(Stmt::Bind(_) | Stmt::Error(_)) | None => b.span,
    }
}
pub(super) fn reachability(ctx: &mut Body<'_, '_>, b: &Block, ret: Option<ITy>) {
    if let Some(ret) = ret
        && !ctx.solver.contains_error(&ret)
        && ctx.solver.finalize(&ret, ctx.decls.resolved) != super::decls::unit()
        && !always_block(b)
        && !ctx.reported_body_values.contains(&body_end(b))
    {
        let shown = ctx.show_type(&ret);
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0438)
                .arg("expected", shown)
                .primary(body_end(b))
                .help("add")
                .build(),
        );
    }
    let mut exit = None;
    let mut reported = false;
    for s in &b.stmts {
        if let Some(span) = exit
            && !reported
        {
            ctx.diagnostic(
                DiagBuilder::new(DiagCode::E0439)
                    .primary(s.span())
                    .secondary(span, "exit")
                    .build(),
            );
            // 同じ必ず抜ける文に由来する誤りは一度だけ報告する。後続文の子の
            // ブロックは独立に検査するため、走査は続ける（設計書 01-06「Terminating statements」）。
            reported = true;
        }
        if let Stmt::Expr(e) = s {
            if exit.is_none() && always_expr(e) {
                exit = Some(e.span());
            }
            reach_expr(ctx, e);
        }
        if let Stmt::Bind(b) = s {
            reach_expr(ctx, &b.value);
        }
    }
}
fn reach_if(ctx: &mut Body<'_, '_>, i: &IfExpr) {
    reach_expr(ctx, &i.cond);
    reachability(ctx, &i.then_block, None);
    if let Some(b) = &i.else_branch {
        match b {
            ElseBranch::Block(b) => reachability(ctx, b, None),
            ElseBranch::If(i) => reach_if(ctx, i),
        }
    }
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn reach_expr(ctx: &mut Body<'_, '_>, e: &Expr) {
    match e {
        Expr::If(i) => reach_if(ctx, i),
        Expr::Match(m) => {
            reach_expr(ctx, &m.scrutinee);
            for a in &m.arms {
                if let Some(guard) = &a.guard {
                    reach_expr(ctx, guard);
                }
                reachability(ctx, &a.body, None);
            }
        }
        Expr::Paren(e) => reach_expr(ctx, &e.inner),
        Expr::Interp(i) => {
            for s in &i.segments {
                reach_expr(ctx, &s.expr);
            }
        }
        Expr::List(l) => {
            for e in &l.elems {
                match e {
                    ListElem::Expr(e) => reach_expr(ctx, e),
                    ListElem::Spread(s) => reach_expr(ctx, &s.expr),
                }
            }
        }
        Expr::Call(c) => {
            reach_expr(ctx, &c.callee);
            for a in &c.args {
                if let Some(e) = a.expr() {
                    reach_expr(ctx, e);
                }
            }
        }
        Expr::Record(r) => {
            if let Some(b) = &r.base {
                reach_expr(ctx, b);
            }
            for f in &r.fields {
                reach_expr(ctx, &f.value);
            }
        }
        Expr::Binary(b) => {
            reach_expr(ctx, &b.lhs);
            reach_expr(ctx, &b.rhs);
        }
        Expr::Unary(u) => reach_expr(ctx, &u.operand),
        Expr::Pipe(p) => {
            reach_expr(ctx, &p.lhs);
            reach_expr(ctx, &p.rhs);
        }
        Expr::Return(r) => reach_expr(ctx, &r.value),
        Expr::With(w) => {
            for b in &w.binds {
                reach_expr(ctx, &b.value);
            }
            reachability(ctx, &w.body, None);
        }
        Expr::Try(t) => {
            reach_expr(ctx, &t.value);
            if let crate::syntax::ast::TryAction::Die {
                message: Some(message),
                ..
            } = &t.action
            {
                reach_expr(ctx, message);
            }
        }
        Expr::Block(e) => reachability(ctx, &e.body, None),
        Expr::Lazy(l) => reachability(ctx, &l.body, None),
        Expr::Handle(h) => {
            reachability(ctx, &h.body, None);
            for clause in &h.clauses {
                reachability(ctx, &clause.body, None);
            }
        }
        Expr::Resume(r) => reach_expr(ctx, &r.value),
        // ラムダは固有の戻り値の検査とともに別に辿るため、ここでは二重に検査しない。
        Expr::Lit(_) | Expr::Name(_) | Expr::Unit(_) | Expr::Lambda(_) | Expr::Error(_) => {}
    }
}

// 大きい分岐を再帰する入口から分け、構文の上限内で枠が積み重なる量を抑える。
// 展開すると再び枠が大きくなる。
#[inline(never)]
fn interp(ctx: &mut Body<'_, '_>, e: &InterpExpr) -> ITy {
    for s in &e.segments {
        let t = ctx.expr(&s.expr);
        let (set, r) = if let Some(format) = &s.format {
            let mut r = reason(s.expr.span(), ReasonKind::InterpFormat);
            r.related = Some(format.span);
            (format_set(format), r)
        } else {
            (TySet::INTERP, reason(s.expr.span(), ReasonKind::Interp))
        };
        ctx.interp_types.insert(s.expr.id(), t.clone());
        ctx.add(Constraint::OneOf {
            ty: t,
            set,
            reason: r,
        });
    }
    basic(B::STRING)
}

/// 構文の妥当性は解析器が検査済み。型に依存する条件だけを閉じた集合にする
/// （設計書 01-06「Operator typing」、01-12「String interpolation」）。
fn format_set(format: &FormatSpec) -> TySet {
    match format.kind {
        FormatKind::D | FormatKind::B | FormatKind::O | FormatKind::X | FormatKind::UpperX => {
            TySet::FORMAT_INT
        }
        FormatKind::F => TySet::FORMAT_FIXED,
        FormatKind::S | FormatKind::C if format.sign == FormatSign::Plus || format.zero => {
            TySet(&[])
        }
        FormatKind::S => TySet(&[B::STRING]),
        FormatKind::C => TySet(&[B::CHARACTER]),
        FormatKind::Default if format.sign == FormatSign::Plus || format.zero => {
            TySet::FORMAT_NUMBER
        }
        FormatKind::Default => TySet::INTERP,
    }
}

#[inline(never)]
fn list(ctx: &mut Body<'_, '_>, e: &ListExpr) -> ITy {
    let elem = ctx.fresh_ty();
    let list = ITy::Con(
        TyCon::Builtin(B::LIST),
        vec![elem.clone()],
        crate::types::builtin::RangeIndex::TOP,
    );
    let decides = decides_refinements_in(ctx);
    let list_node = e.id;
    // 要素の義務の文脈は、リストの外の文脈とその要素自身の `Arg` の節だけにする。
    // 前の要素の `Arg` を積むと、要素の数に比例して問い合わせの前提が増える
    // （Lean の `E_List` の `ValsTys` も各要素を一つの要素型の下で検査する）。
    let outer_context = ctx.value_context;
    // 要素型は、要素の型の合流として決める（Lean の `.list t es` の `t` と
    // `joinType`。設計書 02-05「Joining types with refinements」）。最初の要素の篩型へ決めると、
    // 後の要素がそれを満たさず、篩の無い普通のリストを断ってしまう。
    let join_context = value_context_id(ctx);
    let mut join_sources = Vec::with_capacity(e.elems.len());
    let mut element_types = Vec::with_capacity(e.elems.len());
    let mut refined_element = false;
    let mut valid_element = false;
    let mut error_types = Vec::new();
    let mut element_obligations = Vec::new();
    for (position, item) in e.elems.iter().enumerate() {
        ctx.value_context = outer_context;
        match item {
            ListElem::Expr(e) => {
                let ty = ctx.expr(e);
                // 診断済みの誤りの要素は、要素型を決める理由にしない。回復の途中で
                // 未確定の型として合流へ入れると、後の使い方が要素型を決めて、
                // 誤りの無い要素を誤りにする（tests/declarations.rs の回復の試験）。
                let error_element = diagnosed_element(ctx, e)
                    || ctx.solver.contains_error(&ty)
                    || ctx.solver.diagnosed_cause(&ty).is_some()
                    || has_error_at(ctx, e.span());
                if error_element {
                    error_types.push(ty.clone());
                }
                if !error_element {
                    valid_element = true;
                    refined_element |=
                        ctx.solver.has_refinement_reachable(&ty) || ctx.solver.unresolved_type(&ty);
                    element_types.push(ty.clone());
                }
                let slot_index = u32::try_from(position).ok();
                // 値の式の要素だけを関係の型のスロットにする（設計書 02-05「Value terms and binding relations」）。
                // 値の式でない要素も、リストの要素型への義務は同じ文脈で作る。
                let candidate = (decides && outer_context.is_some() && slot_index.is_some())
                    .then(|| super::refine_value::value_candidate(ctx, e))
                    .flatten();
                if decides
                    && outer_context.is_some()
                    && let Some(index) = slot_index
                {
                    ctx.push_value_context(ValueCtxEntry::Arg {
                        call: list_node,
                        index,
                        ty: ty.clone(),
                    });
                }
                if !error_element {
                    join_sources.push(JoinSource {
                        ty: ty.clone(),
                        ctx: join_context,
                        branch_ctx: join_context,
                        never_returns: false,
                        value: candidate.clone(),
                        reason: reason(e.span(), ReasonKind::ListElement),
                    });
                }
                if !error_element {
                    let obligation = flow(
                        ctx,
                        ty,
                        elem.clone(),
                        e,
                        ReasonKind::ListElement,
                        None,
                        false,
                    );
                    if decides {
                        element_obligations.push(obligation);
                    }
                    if decides
                        && let (Some(index), Some(candidate), Some(obligation)) =
                            (slot_index, candidate, obligation)
                    {
                        ctx.push_slot_value(list_node, index, candidate, Some(obligation), false);
                    }
                }
            }
            ListElem::Spread(s) => {
                if decides {
                    ctx.spread_lists.insert(list_node);
                }
                let ty = ctx.expr(&s.expr);
                // 展開するリストの要素型も合流の出どころにする。要素型がまだ
                // 分からないときは、下の `List` への流れが決める。
                let element = spread_element_type(ctx, &ty).unwrap_or_else(|| ctx.fresh_ty());
                let projected = ctx.fresh_ty();
                ctx.add(Constraint::Base {
                    from: ty.clone(),
                    to: ITy::Con(
                        TyCon::Builtin(B::LIST),
                        vec![projected.clone()],
                        crate::types::builtin::RangeIndex::TOP,
                    ),
                    reason: reason(s.expr.span(), ReasonKind::ListSpread),
                });
                {
                    let error_element = ctx.solver.contains_error(&element)
                        || ctx.solver.diagnosed_cause(&element).is_some()
                        || has_error_at(ctx, s.expr.span());
                    if !error_element {
                        valid_element = true;
                        refined_element |= ctx.solver.has_refinement_reachable(&element);
                        join_sources.push(JoinSource {
                            ty: projected,
                            ctx: join_context,
                            branch_ctx: join_context,
                            never_returns: false,
                            value: None,
                            reason: reason(s.expr.span(), ReasonKind::ListSpread),
                        });
                    }
                }
                flow(
                    ctx,
                    ty,
                    list.clone(),
                    &s.expr,
                    ReasonKind::ListSpread,
                    None,
                    false,
                );
                ctx.record_type(s.id, list.clone());
            }
        }
        ctx.value_context = outer_context;
    }
    // 要素が全て診断済みなら、要素型を誤りの型にして後の使い方から回復する。
    // 空のリストは行き先の型に任せる（要素型を誤りの型にしない）。
    if !valid_element && !e.elems.is_empty() {
        // 要素が全て診断済みなら、要素の診断済みの型を要素型へ写して、後の
        // 使い方の検査から回復する（基準の `record_value` と同じ扱い）。
        for ty in &error_types {
            ctx.solver.record_value(&elem, ty);
        }
    }
    // 展開元も含む合流の出どころで比較する。通常の要素だけで判定すると、
    // 一つの精密な要素と展開の基の型との合流を省いてしまう
    // （設計書 02-05「Constraint generation」）。
    let same_element = join_sources
        .windows(2)
        .all(|pair| matches!(pair, [left, right] if left.ty == right.ty));
    if refined_element && !same_element {
        push_list_join(ctx, list_node, &elem, join_sources);
    } else {
        // 第二相の合流は、関門の後で既存の要素の義務から集める。
        // 篩の無い本体では保持の列を新しく確保しない（設計書 02-05「Determining refinement layers」）。
        for ty in &element_types {
            ctx.solver.record_value(&elem, ty);
        }
    }
    // 空のリストにも明示要素型を選ぶ位置がある。入力の無い類も第二相へ渡し、
    // 合成した束縛と共有しない正の位置だけで行き先を採る（設計書 02-05「Determining refinement layers」）。
    if decides && (e.elems.is_empty() || !element_obligations.is_empty()) {
        ctx.list_elements.insert(list_node, element_obligations);
    }
    ctx.value_context = outer_context;
    list
}

/// 式の範囲の中に診断済みの誤りがあるか。誤りの要素を要素型の決定に使わず、
/// 後の使い方から回復させる。
fn has_error_at(ctx: &Body<'_, '_>, span: Span) -> bool {
    ctx.diagnostics.iter().any(|diagnostic| {
        diagnostic.is_error()
            && diagnostic.primary.as_ref().is_some_and(|label| {
                label.span.file == span.file
                    && label.span.start >= span.start
                    && label.span.end <= span.end
            })
    })
}

/// 要素が診断済みの誤りか。`SourceLocation.here` の `Expr::Error` と、
/// 関数でない値（リテラルなど）を呼ぶ形（E0403）を、合流の出どころにしない。
fn diagnosed_element(ctx: &Body<'_, '_>, e: &Expr) -> bool {
    match e {
        Expr::Error(_) => true,
        Expr::Paren(paren) => diagnosed_element(ctx, &paren.inner),
        Expr::Call(call) => matches!(ctx.expr_types.get(call.callee.id()), Some(ITy::Con(..))),
        Expr::Lit(_)
        | Expr::Unit(_)
        | Expr::Interp(_)
        | Expr::Name(_)
        | Expr::List(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::If(_)
        | Expr::Match(_)
        | Expr::Lambda(_)
        | Expr::Return(_)
        | Expr::Try(_)
        | Expr::Block(_)
        | Expr::Lazy(_)
        | Expr::With(_)
        | Expr::Handle(_)
        | Expr::Resume(_) => false,
    }
}

/// 展開するリストの型から要素型を取り出す。篩は基の `List` を見る。
fn spread_element_type(ctx: &Body<'_, '_>, ty: &ITy) -> Option<ITy> {
    let mut core = ctx.solver.zonk(ty);
    while let ITy::Refined(refined) = core {
        core = refined.base.clone();
    }
    match core {
        ITy::Con(TyCon::Builtin(B::LIST), args, _) if args.len() == 1 => args.into_iter().next(),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error
        | ITy::Refined(_) => None,
    }
}

#[inline(never)]
fn unary(ctx: &mut Body<'_, '_>, e: &UnaryExpr) -> ITy {
    if e.op == UnOp::Neg
        && let Expr::Lit(l) = e.operand.as_ref()
        && matches!(
            l.lit,
            Literal::Int { .. }
                | Literal::WidthInt { .. }
                | Literal::WidthFloat { .. }
                | Literal::Float(_)
                | Literal::Decimal(_)
        )
    {
        let ty = literal(ctx, e.id, e.span, &l.lit, true);
        // 符号を含めて読んだ MIN を、正のリテラルとして再び検査しない（設計書 02-05「Constraint generation」）。
        ctx.record_type(l.id, ty.clone());
        let positive = match ctx.decls.out.lit_values.get(e.id) {
            Some(ConstValue::Integer(n)) => n.checked_neg().map(ConstValue::Integer),
            Some(ConstValue::Float(n)) => Some(ConstValue::Float(-n)),
            Some(ConstValue::Decimal(n)) => Some(ConstValue::Decimal(n.negate())),
            Some(ConstValue::Integer8(n)) => n.checked_neg().map(ConstValue::Integer8),
            Some(ConstValue::Integer16(n)) => n.checked_neg().map(ConstValue::Integer16),
            Some(ConstValue::Integer32(n)) => n.checked_neg().map(ConstValue::Integer32),
            Some(ConstValue::Float32(n)) => Some(ConstValue::Float32(-n)),
            _ => None,
        };
        if let Some(value) = positive {
            ctx.decls.out.lit_values.insert(l.id, value);
        }
        ctx.operand_types.insert(e.id, ty.clone());
        ty
    } else {
        let t = ctx.expr(&e.operand);
        ctx.operand_types.insert(e.id, t.clone());
        if e.op == UnOp::Not {
            // 論理の被演算子も基の型で検査する。篩の付いた Boolean を
            // そのまま Boolean と比べると、述語を確かめずに型を狭めてしまう。
            let base = ctx.fresh_ty();
            let r = reason(
                e.operand.span(),
                ReasonKind::Logic {
                    op: OpName::Un(e.op),
                },
            );
            ctx.add(Constraint::Base {
                from: t,
                to: base.clone(),
                reason: r.clone(),
            });
            equal(ctx, basic(B::BOOLEAN), base, e.operand.span(), r.kind);
            basic(B::BOOLEAN)
        } else {
            ctx.add(Constraint::OneOf {
                ty: t.clone(),
                set: TySet::NEG,
                reason: reason(
                    e.span,
                    ReasonKind::Operator {
                        op: OpName::Un(e.op),
                    },
                ),
            });
            let base = ctx.fresh_ty();
            ctx.add(Constraint::Base {
                from: t.clone(),
                to: base.clone(),
                reason: reason(
                    e.span,
                    ReasonKind::Operator {
                        op: OpName::Un(e.op),
                    },
                ),
            });
            defer_negate_relation(ctx, e, base.clone(), t);
            base
        }
    }
}

fn base_result(ctx: &mut Body<'_, '_>, operand: &ITy, e: &BinaryExpr) -> ITy {
    let base = ctx.fresh_ty();
    ctx.add(Constraint::Base {
        from: operand.clone(),
        to: base.clone(),
        reason: reason(
            e.lhs.span(),
            ReasonKind::Operands {
                op: OpName::Bin(e.op),
            },
        ),
    });
    base
}

#[inline(never)]
fn pipe(ctx: &mut Body<'_, '_>, p: &PipeExpr) -> ITy {
    if let Expr::Call(c) = p.rhs.as_ref()
        && !c.args.iter().any(|a| a.placeholder().is_some())
    {
        // パイプの内側の呼び出しは `ctx.expr` を通らないので、位置をここで記録する。
        // 結果型を外へ出せない呼び出しの断りを、位置つきで出せるようにする。
        ctx.expr_spans.insert(c.id, c.span);
        let ty = call(ctx, c, Some(&p.lhs));
        ctx.record_type(c.id, ty.clone());
        ty
    } else {
        let callee = ctx.expr(&p.rhs);
        let mut rhs = p.rhs.as_ref();
        while let Expr::Paren(paren) = rhs {
            rhs = &paren.inner;
        }
        if let Expr::Name(name) = rhs
            && ctx.candidate_probe
        {
            ctx.inference_probe_mut().call_head_nodes.insert(name.id);
        }
        if let Expr::Call(call) = p.rhs.as_ref()
            && ctx.solver.records_layers()
        {
            ctx.solver.layer_state().mark_immediate_pipe(call);
        }
        let arg = ctx.expr(&p.lhs);
        apply(ctx, p.id, callee, vec![(arg, p.lhs.as_ref())], p.span, None)
    }
}

/// 生成の時点で欄の型が確定しているか。型引数を持たない型だけを確定とみなす
/// （型引数を持つ型は、解いてから欄の型を具体化する）。
#[inline(never)]
fn facts_ready(scrutinee: &ITy) -> bool {
    match scrutinee {
        ITy::Con(_, args, _) => args.is_empty(),
        ITy::Refined(refined) => match &refined.base {
            ITy::Con(_, args, _) => args.is_empty(),
            ITy::Var(_)
            | ITy::Refined(_)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => false,
        },
        ITy::Var(_)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => false,
    }
}

/// 照合する値のスロットを作るか。
///
/// Lean の `.matchE` と同じく、照合する値を型に篩が無くても常に文脈へ
/// 束縛する。ここで型を辿らない（深い型の複製を増やさない）。sort を持つと
/// 分かる形（`slot_sort`）と、解けば sort を持ちうる型変数だけを対象にする。
/// sort を持たない型（関数型など）は、スロットの sort を引けないので作らない。
#[inline(never)]
fn match_needs_slot(scrutinee: &ITy) -> bool {
    match scrutinee {
        ITy::Var(_) => true,
        ITy::Refined(_) | ITy::Con(..) => {
            super::refine_ctx::slot_sort(scrutinee).is_some()
                || matches!(scrutinee, ITy::Refined(r) if matches!(r.base, ITy::Var(_)))
        }
        ITy::Fn(_) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => false,
    }
}

/// 欄の関係を作りうる腕（単一の選択肢で根が構成子）を持つか。
#[inline(never)]
fn match_field_capable(e: &MatchExpr) -> bool {
    e.arms.iter().any(|arm| match arm.patterns.as_slice() {
        [Pattern::Ctor(_) | Pattern::Record(_)] => true,
        [Pattern::List(list)] => !list.before.is_empty() || !list.after.is_empty(),
        _ => false,
    })
}

/// 照合する値のスロットを値の文脈へ積む。深い match の入れ子で `match_expr` の
/// 枠を大きくしないよう、別の関数へ出す。
#[inline(never)]
fn open_scrutinee_slot(
    ctx: &mut Body<'_, '_>,
    e: &MatchExpr,
    scrutinee: &ITy,
) -> Option<ValueCtxId> {
    if !match_needs_slot(scrutinee) {
        return None;
    }
    ctx.match_slot_calls.insert(e.id);
    let field_capable = match_field_capable(e);
    Some(ctx.push_value_context(ValueCtxEntry::Arg {
        call: e.id,
        index: 0,
        ty: super::refine_ctx::observation_type(scrutinee, field_capable),
    }))
}

/// 腕の構成子・欄・前の腕の除外の事実を積む（Lean の `HasArmsQ`）。型が解けるまで
/// 述語を決めないときは仮の節を置き、`finish_refine_obligations` が置き換える。
#[inline(never)]
fn push_arm_facts(
    ctx: &mut Body<'_, '_>,
    match_id: NodeId,
    scrutinee_context: ValueCtxId,
    patterns: &[Pattern],
    ready: bool,
) {
    let scrutinee = Term::Var(TermVar::ArgSlot {
        call: match_id,
        index: 0,
    });
    if ready {
        let facts = super::refine_ctx::arm_facts_with_tests(
            ctx,
            &scrutinee,
            patterns,
            &[],
            &ctx.syntactic_clauses,
        );
        if !facts.is_empty() {
            let pred = crate::types::refine::and_of_conjuncts(facts);
            // 腕の事実は Lean の `事実 :: Φ` の形で前に置く。
            ctx.push_value_context(ValueCtxEntry::Fact {
                pred,
                append: false,
            });
        }
        return;
    }
    // 経路の事実も欄の事実も作れない腕（変数・ワイルドカード・要素の無い
    // リストの残りだけの形）は、仮の節も作らない（確保を増やさない）。
    let field_pattern = match patterns {
        [pattern @ (Pattern::Ctor(_) | Pattern::Record(_))] => Some(pattern.clone()),
        [pattern @ Pattern::List(list)] if !list.before.is_empty() || !list.after.is_empty() => {
            Some(pattern.clone())
        }
        _ => None,
    };
    let (matched_facts, _) = super::refine_ctx::arm_path_facts(ctx, &scrutinee, patterns, &[]);
    if field_pattern.is_none() && matched_facts.is_empty() {
        return;
    }
    let context = ctx.push_value_context(ValueCtxEntry::Fact {
        pred: Pred::True,
        append: false,
    });
    // 欄の事実はパターンの型の経路を読む。単一の選択肢で根が構成子のときだけ
    // 写しを持ち、リストや変数の深いパターンを写さない。
    let syntactic_clauses = ctx.syntactic_clauses.clone();
    ctx.pending_arm_facts
        .push(super::refine_ctx::PendingArmFact {
            context,
            scrutinee_context,
            scrutinee,
            field_pattern,
            matched_facts,
            syntactic_clauses,
        });
}

/// 照合する値が（括弧を剥がした後で）局所の変数なら、スロットに元の値との関係を付ける
/// （Lean の `.matchE` の `bindValue .related`）。関係は `finish_match_slot_values` が作る。
#[inline(never)]
fn record_match_slot_value(ctx: &mut Body<'_, '_>, e: &MatchExpr) {
    if let Some(
        candidate @ super::refine_value::ValueCandidate::Term(Term::Var(TermVar::Local(_))),
    ) = super::refine_value::value_candidate(ctx, &e.scrutinee)
    {
        ctx.match_slot_values.push((e.id, candidate));
    }
}
/// 文の並びが置いた `exit_matches` の候補が、この match のものなら取り出す。
#[inline(never)]
fn take_exit_match(ctx: &mut Body<'_, '_>, node: NodeId) -> Option<Pred> {
    if ctx.exit_matches.is_empty() {
        return None;
    }
    ctx.exit_matches.remove(&node)
}
/// 腕の事実を後ろの文へ渡す match は、結果の型を `refinement(u: Unit) where q` にする（Lean の `E_Match` の
/// 結果の型。交換の `matchE` の型）。終わらない腕は、その腕の文脈で `refinement(u: Unit) where q` へ型付ける。
/// 照合する値のスロットと元の変数の関係が無いと q を示せないので、スロットを作れたときに限る。
/// 返す真偽は、前の腕の除外の事実を積むか（Lean の `excludedTests`）である。
#[inline(never)]
fn exit_match_result(ctx: &mut Body<'_, '_>, e: &MatchExpr, slot: bool, result: &mut ITy) -> bool {
    // 照合する値は局所の変数なので、候補は照合する値の型付けの後に取り出してよい。
    let Some(q) = take_exit_match(ctx, e.id) else {
        return false;
    };
    if !slot
        || !ctx
            .match_slot_values
            .last()
            .is_some_and(|(id, _)| *id == e.id)
    {
        return false;
    }
    let destination = ITy::Refined(Box::new(super::infer::IRefinedTy {
        base: basic(B::UNIT),
        binder: BinderName("value".to_string()),
        pred: crate::types::refine::SharedPred::new(q.clone()),
    }));
    ctx.expected_destinations.insert(e.id, destination.clone());
    for arm in &e.arms {
        if let Some(Stmt::Expr(last)) = arm.body.stmts.last() {
            mark_expected_call(ctx, last, Some(&destination));
        }
    }
    ctx.exit_match_fact.insert(e.id, (q, destination.clone()));
    *result = destination;
    true
}
#[inline(never)]
fn match_expr(ctx: &mut Body<'_, '_>, e: &MatchExpr) -> ITy {
    let scrutinee = ctx.expr(&e.scrutinee);
    let mut result = expected_branch_result(ctx, e.id);
    let mut sources = Vec::with_capacity(e.arms.len());
    // 合流の含意は、腕のパターンの事実を積む前の文脈で判定する。
    let join_context = value_context_id(ctx);
    let saved_context = ctx.value_context;
    // 照合する値のスロット。Lean の `.matchE` が対象を新しい値へ束縛することに
    // 当たり、外側の局所とは同一視しない。型に篩が無くても常に束縛する
    // （`match_needs_slot`。sort を持たない型では作らない）。
    let slot = open_scrutinee_slot(ctx, e, &scrutinee);
    if slot.is_some() {
        record_match_slot_value(ctx, e);
    }
    let exit_exclusions = exit_match_result(ctx, e, slot.is_some(), &mut result);
    // 型引数を持たない型（data・record・基の型）は、生成の時点で欄の型が
    // 確定している。型引数を持つ型と型変数は、解いた後まで述語を待つ。
    // どちらも型を辿る判定にしない（深い型の複製を増やさない）。
    let facts_ready = facts_ready(&scrutinee);
    // 除外の事実は欄の関係と組み合わせてだけ使われる。欄の関係を作らない match で
    // 腕の数に比例して積まない（Lean の `excludedTests` は受理を変えない）。
    let field_capable = match_field_capable(e);
    // 前のガードの無い腕の除外の事実（Lean の `excludedTests`）。腕ごとに事実の
    // 列を写さず、前の腕の除外の節を親とする鎖に一つずつ積む。腕の数に対して
    // 二乗で積まないための形である。
    let slot_value = Term::Var(TermVar::ArgSlot {
        call: e.id,
        index: 0,
    });
    let mut exclusion_context: Option<ValueCtxId> = None;
    for (arm_index, arm) in e.arms.iter().enumerate() {
        // 前の腕の除外の鎖の下で読む。腕の束縛と事実は外へ残さない。
        ctx.value_context = exclusion_context.or(slot).or(saved_context);
        for p in &arm.patterns {
            let t = pattern_against(ctx, p, &scrutinee);
            ctx.solver.record_value(&t, &scrutinee);
        }
        if arm.patterns.len() > 1 {
            super::pattern_ext::alternatives(ctx, arm);
        }
        // 腕の構成子・欄・前の腕の除外の事実。型が解けるまで述語を決めないので、
        // 仮の節を置き、`finish_refine_obligations` が確定した型から作る。
        if let Some(scrutinee_context) = slot {
            push_arm_facts(ctx, e.id, scrutinee_context, &arm.patterns, facts_ready);
        }
        if let Some(g) = &arm.guard {
            super::pattern_ext::guard(ctx, g);
        }
        // 腕の事実を後ろの文へ渡す match の抜ける腕は、終わりの `return` の交換の型を
        // `refinement(u: Unit) where q` にするので、Lean も照会を作らない（`return` の型をそのまま結ぶ）。
        let flows = !(exit_exclusions && always_block(&arm.body));
        // 期待の型のある腕は、if の枝と同じく、腕のブロックの末尾の文脈で末尾を期待の型へ流す。
        let inside = flows && expected_branch_destination(ctx, ctx.expected_destinations.get(e.id));
        let t = if inside {
            let arm_reason = reason(arm.body.span, ReasonKind::MatchArms);
            branch_block_into(ctx, &arm.body, result.clone(), arm_reason)
        } else {
            ctx.block(&arm.body)
        };
        let arm_ctx = ctx
            .last_block_context
            .or(ctx.value_context)
            .unwrap_or_else(|| value_context_id(ctx));
        let value = block_pattern_value_candidate(ctx, &arm.body, &result);
        let arm_reason = reason(arm.body.span, ReasonKind::MatchArms);
        if flows {
            // 腕の合流の出どころを記録する（Lean の `E_Match` と `inferArmsFuel` の
            // `joinType`、第7.2.6節）。
            sources.push(JoinSource {
                ty: t.clone(),
                ctx: join_context,
                branch_ctx: arm_ctx,
                never_returns: (ctx.candidate_joins || !ctx.fixed_joins.is_empty())
                    && block_never_returns(ctx, &arm.body),
                value: value.clone(),
                reason: arm_reason.clone(),
            });
            if !inside {
                flow_with_reason_value(ctx, t, result.clone(), arm_reason, value);
            }
        }
        // 次の腕は、前の腕の除外の鎖の下で読む。腕の束縛と事実は外へ残さない。
        ctx.value_context = exclusion_context.or(slot).or(saved_context);
        // 最後の腕の除外は、後の腕が無いので作らない。
        if arm.guard.is_none()
            && slot.is_some()
            && (field_capable || exit_exclusions)
            && arm_index.saturating_add(1) < e.arms.len()
            && let Some(pred) =
                super::refine_ctx::excluded_arm_pred(ctx, &slot_value, &arm.patterns)
        {
            // 除外の事実も前に置く（Lean の `excluded ++ Φ`）。
            exclusion_context = Some(ctx.push_value_context(ValueCtxEntry::Fact {
                pred,
                append: false,
            }));
        }
    }
    ctx.value_context = saved_context;
    push_join_record(ctx, &result, sources, true, Some(e.id));
    // 結果が型変数でないと `push_join_record` は記録を足さないので、この match の記録の
    // ときだけ印を付ける（直前の別の合流の記録に付けない）。
    if let Some(record) = ctx.joins.last_mut()
        && record.guide_node == Some(e.id)
    {
        record.match_guide = true;
    }
    ctx.matches.push((
        super::context::MatchInfo {
            arms: e
                .arms
                .iter()
                .map(|arm| super::context::MatchArmInfo {
                    patterns: arm.patterns.clone(),
                    guarded: arm.guard.is_some(),
                })
                .collect(),
            scrutinee: e.scrutinee.span(),
            span: e.span,
            result: result.clone(),
        },
        scrutinee,
    ));
    result
}

/// ラムダの結果型の注釈を変換する。注釈の型そのもの（既知の型変数にする前の型）を、
/// 本体の `return` の期待型として `lambda_return_expected` に積む。
#[inline(never)]
fn lambda_annotated_result(
    ctx: &mut Body<'_, '_>,
    lambda: NodeId,
    t: &TypeExpr,
    all_params: bool,
    param_bindings: &[BindingId],
) -> ITy {
    let outer = ctx.decls.lambda_result.replace(t.span());
    let ty = ctx.annotation(t);
    ctx.decls.lambda_result = outer;
    let annotated = if all_params {
        bind_result_locals(&ty, param_bindings)
    } else {
        ty.clone()
    };
    ctx.lambda_return_expected.push(Some(annotated.clone()));
    ctx.record_user_annotation_type(&annotated, super::candidate_flow::FlowNode::Expr(lambda));
    let ty = ctx.solver.known(ty);
    if all_params {
        bind_result_locals(&ty, param_bindings)
    } else {
        ty
    }
}

/// `return` の期待型。結果型を注釈したラムダでは、注釈を指す既知の型変数の代わりに
/// 注釈の型そのものを、if・match の枝へ期待型として渡す（Lean の `E_Lam` は注釈の結果型の下で本体を型付ける）。
#[inline(never)]
fn return_destination(ctx: &Body<'_, '_>) -> Option<ITy> {
    let ret = ctx.ret.clone()?;
    if matches!(ctx.return_owner, ReturnOwner::Lambda) {
        Some(
            ctx.lambda_return_expected
                .last()
                .cloned()
                .flatten()
                .unwrap_or(ret),
        )
    } else {
        Some(ret)
    }
}
#[inline(never)]
fn return_expr(ctx: &mut Body<'_, '_>, e: &ReturnExpr) -> ITy {
    let destination = return_destination(ctx);
    mark_expected_call(ctx, &e.value, destination.as_ref());
    let t = ctx.expr(&e.value);
    if let Some(ret) = ctx.ret.clone() {
        // 注釈の無い戻りは、値の関係を外へ出さず基の型で流す。関係を流すと、
        // ラムダの期待型（`E_Lam` の注釈の無い結果）が基の型のときに関数型の
        // 等号の検査へ当たり、受理が狭くなる。推論の型を持つ本体（探査の回は
        // 推論の位置が見つかった後の作り直しの回だけ）では、推論した篩型へ
        // 本体の値の関係（演算子の結果など）を届けるため、ラムダの期待する
        // 結果型が既に篩型に決まっているときだけ関係を残す。結果型がまだ
        // 型変数のときに関係を残すと、その型変数が本体の局所を読む関係の型に
        // 解け、ラムダの注釈として書き出せない型になる。
        let keep_relation = ctx.return_annotation.is_some()
            || (ctx.has_inference_relation_owner()
                && matches!(ctx.return_owner, ReturnOwner::Lambda)
                && ctx
                    .ret
                    .as_ref()
                    .is_some_and(|ret| matches!(ctx.solver.zonk(ret), ITy::Refined(_))));
        let from = if !keep_relation {
            let result = ctx.fresh_ty();
            ctx.add(Constraint::Base {
                from: t.clone(),
                to: result.clone(),
                reason: {
                    let mut r = reason(e.value.span(), ReasonKind::Return);
                    // 芯の射影も元の return の流れと同じ優先度・値の位置に置く。
                    r.priority = Priority::Declared;
                    r
                },
            });
            result
        } else {
            t.clone()
        };
        if !keep_relation {
            // 診断済みの値の由来は、層の消去の中間変数で隠さない。
            // 部分的に誤った関数値へ後の注釈が流れても、二次の不一致を作らない。
            let value = ctx.solver.return_value_source(&t, &from);
            ctx.solver.record_value(&ret, value);
        }
        flow_value(
            ctx,
            from,
            ret,
            &e.value,
            ReasonKind::Return,
            ctx.return_annotation,
            true,
        );
    }
    ctx.fresh_ty()
}

/// 照合する値の型 `expected` に合わせてパターンを型付ける（Lean の `PatTy` の
/// `P_Refined` と `P_Con`）。
///
/// 変数は対象と層を共有し、それ以外は Base により頂上の篩だけを除く。
/// 欄や要素の篩は、第二相で型引数とパターンの再帰へ残す（`P_Refined`）。
fn pattern_against(ctx: &mut Body<'_, '_>, p: &Pattern, expected: &ITy) -> ITy {
    match p {
        Pattern::Ctor(p) => {
            let t = ctor_pattern_with(ctx, p, Some(expected));
            ctx.record_type(p.id, t.clone());
            t
        }
        Pattern::Var(_) | Pattern::Wildcard(_) => {
            let t = ctx.pattern(p);
            equal(
                ctx,
                expected.clone(),
                t.clone(),
                p.span(),
                ReasonKind::Pattern,
            );
            t
        }
        Pattern::Unit(_) | Pattern::Lit(_) | Pattern::Range(_) => {
            let t = ctx.pattern(p);
            // 固定の型を持つパターンは、期待する型が後で篩型と決まっても、頂上の
            // 篩を落とした基の型と比べる（Lean の `P_Refined`）。
            ctx.add(Constraint::Base {
                from: expected.clone(),
                to: t.clone(),
                reason: reason(p.span(), ReasonKind::Pattern),
            });
            t
        }
        Pattern::Record(_) | Pattern::List(_) | Pattern::Error(_) => {
            let t = ctx.pattern(p);
            remember_pattern_type(ctx, &t, expected);
            ctx.add(Constraint::Base {
                from: expected.clone(),
                to: t.clone(),
                reason: reason(p.span(), ReasonKind::Pattern),
            });
            t
        }
    }
}

#[inline(never)]
fn ctor_pattern(ctx: &mut Body<'_, '_>, p: &CtorPat) -> ITy {
    ctor_pattern_with(ctx, p, None)
}

/// 構成子のパターン。期待する型があるときは、先に構成子の結果の型を期待する型へ
/// 合わせてから引数のパターンを型付ける（Lean の `P_Con` の `Ty.subst ts []`）。
#[inline(never)]
fn ctor_pattern_with(ctx: &mut Body<'_, '_>, p: &CtorPat, expected: Option<&ITy>) -> ITy {
    let Some(id) = ctx.decls.reference(p.id) else {
        return ITy::Error;
    };
    let (_, params, ret) = ctx.instantiate(p.id, p.span, id);
    if matches!(ret, ITy::Error)
        || params.len() != p.args.len()
        || params.is_empty() && p.has_parens
    {
        return invalid_ctor_pattern(ctx, p, params.len(), ret);
    }
    if let Some(expected) = expected {
        remember_pattern_type(ctx, &ret, expected);
        ctx.add(Constraint::Base {
            from: expected.clone(),
            to: ret.clone(),
            reason: reason(p.span, ReasonKind::Pattern),
        });
    }
    for (arg, t) in p.args.iter().zip(params) {
        let a = match &expected {
            // 入れ子の構成子のパターンは、`pattern_against` の枠を重ねずに直接
            // 再帰する（深いパターンで処理系のスタックを余分に使わない。
            // 設計書 02-01「Function calls and the language implementation stack」）。
            Some(_) => match arg {
                Pattern::Ctor(inner) => {
                    let a = ctor_pattern_with(ctx, inner, Some(&t));
                    ctx.record_type(inner.id, a.clone());
                    a
                }
                Pattern::Unit(_)
                | Pattern::Var(_)
                | Pattern::Wildcard(_)
                | Pattern::Lit(_)
                | Pattern::Record(_)
                | Pattern::Range(_)
                | Pattern::List(_)
                | Pattern::Error(_) => pattern_against(ctx, arg, &t),
            },
            None => ctx.pattern(arg),
        };
        ctx.solver.record_value(&a, &t);
        if expected.is_none() {
            equal(ctx, t, a, arg.span(), ReasonKind::Pattern);
        }
    }
    ret
}

#[inline(never)]
fn invalid_ctor_pattern(ctx: &mut Body<'_, '_>, p: &CtorPat, count: usize, ret: ITy) -> ITy {
    if matches!(ret, ITy::Error) {
        for arg in &p.args {
            ctx.pattern(arg);
            poison_pattern(ctx, arg);
        }
    } else if count == 0 && p.args.is_empty() && p.has_parens {
        let mut span = p.span;
        if let Some(last) = p.path.last() {
            span.start = last.span.end;
        }
        let name = pattern_path(p);
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0413)
                .arg("name", name)
                .primary(p.span)
                .help_edits(
                    "remove",
                    vec![Edit {
                        span,
                        replacement: String::new(),
                    }],
                )
                .build(),
        );
    } else {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0412)
                .arg("name", pattern_path(p))
                .arg("expected", count.to_string())
                .arg("found", p.args.len().to_string())
                .primary(p.span)
                .build(),
        );
        for arg in &p.args {
            let a = ctx.pattern(arg);
            equal(ctx, ITy::Error, a, arg.span(), ReasonKind::Pattern);
            poison_pattern(ctx, arg);
        }
    }
    ITy::Error
}

fn pattern_path(p: &CtorPat) -> String {
    p.path
        .iter()
        .map(|n| n.text.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

/// 束縛の注釈を型にし、候補の由来を付けて記録する。
/// 入れ子のラムダで再帰する `bind_stmt` の枠を増やさないよう、別の関数に置く。
#[inline(never)]
fn bind_annotation(ctx: &mut Body<'_, '_>, bind: &BindStmt) -> Option<ITy> {
    let ty = ctx.annotation(bind.ty.as_ref()?);
    let value = super::candidate_flow::FlowNode::Expr(bind.value.id());
    let origin = match &bind.pattern {
        Pattern::Var(variable) => ctx
            .decls
            .binding(variable.id)
            .map_or(value, super::candidate_flow::FlowNode::Binding),
        Pattern::Wildcard(_)
        | Pattern::Lit(_)
        | Pattern::Unit(_)
        | Pattern::Ctor(_)
        | Pattern::Record(_)
        | Pattern::Range(_)
        | Pattern::List(_)
        | Pattern::Error(_) => value,
    };
    ctx.record_user_annotation_type(&ty, origin);
    Some(ty)
}
#[inline(never)]
fn bind_stmt(ctx: &mut Body<'_, '_>, bind: &BindStmt) {
    if let Some(id) = ctx.decls.resolved.builder_binds.get(bind.id).copied() {
        super::builders::declaration(ctx, bind, id);
        return;
    }
    let annotation = bind_annotation(ctx, bind);
    mark_expected_call(ctx, &bind.value, annotation.as_ref());
    let t = ctx.expr(&bind.value);
    let bound = bind_pattern(ctx, bind, annotation, &t);
    if bind.ty.is_some() {
        equal(
            ctx,
            bound.target.clone(),
            bound.pattern.clone(),
            bind.pattern.span(),
            ReasonKind::Pattern,
        );
    }
    finish_bind(ctx, bind, *bound, t);
}
/// 右辺を型付けた後の束縛の行き先とパターンの型。
struct BoundPattern {
    candidate: Option<super::refine_value::ValueCandidate>,
    target: ITy,
    pattern: ITy,
}
/// 右辺から束縛の行き先への流れを積み、パターンを型付ける。右辺の再帰が終わった後
/// だけで使う局所を `bind_stmt` の枠に置かないよう、別の関数に置く。
#[inline(never)]
fn bind_pattern(
    ctx: &mut Body<'_, '_>,
    bind: &BindStmt,
    annotation: Option<ITy>,
    t: &ITy,
) -> Box<BoundPattern> {
    // 注釈の無い通常名の束縛で、右辺が値の式なら、確定した右辺の型と値の項から
    // 関係の型を補完する（Lean の `S.LetBindingSource.completeLetType`、
    // 設計書 02-05「Value terms and binding relations」）。由来は AST の注釈の有無とパターンの形で決め、
    // 推論した後の型から注釈の有無を推し量らない。候補は左辺の変数を文脈へ積む前に
    // 取る（shadow の右辺が外側の束縛を指す）。
    let candidate = if bind.ty.is_none()
        && matches!(bind.pattern, Pattern::Var(_))
        && decides_refinements_in(ctx)
    {
        super::refine_value::value_candidate(ctx, &bind.value)
    } else {
        None
    };
    let target = if let Some(ann) = &bind.ty {
        let reads_pattern = annotation.as_ref().is_some_and(|ty| ty.reads_pattern());
        let annotation = annotation.unwrap_or(ITy::Error);
        let a = ctx.solver.known(annotation);
        let r = flow_reason(
            ctx,
            &bind.value,
            ReasonKind::BindAnnotation,
            Some(ann.span()),
            true,
        );
        flow_value_with_pattern(ctx, t.clone(), a.clone(), &bind.value, r, reads_pattern);
        a
    } else {
        t.clone()
    };
    let pattern = if bind.ty.is_some() {
        // 注釈を持つ束縛の変数は、パターンの生成の時点で注釈の型へ結ぶ。
        // 未束縛の変数のまま流れを解くと、戻り値の流れが先に変数を返り値の型へ
        // 結び、注釈の型を契約として扱う流れが行き先の篩型へ抜ける（設計書 02-05「Destination-driven type arguments and element types」）。
        pattern_with_annotation(ctx, &bind.pattern, Some(&target))
    } else {
        // 注釈の無い束縛の分解のパターンも、照合する値の型の頂上の篩を落として
        // 型付ける（Lean の `PatTy.P_Refined`。設計書 02-05「Branch and matching facts」）。比較は
        // `pattern_against` が積むので、下の等号は注釈を持つ束縛だけに使う。
        pattern_against(ctx, &bind.pattern, &target)
    };
    if bind.ty.is_none()
        && ity_has_range_variable(&target)
        && let crate::syntax::ast::Pattern::Var(variable) = &bind.pattern
        && let Some(id) = ctx.decls.binding(variable.id)
    {
        ctx.locals.insert(id, target.clone());
        ctx.record_type(variable.id, target.clone());
    }
    // `_` の束縛は利用者に見える名前を持たない。値の由来を記録しても、
    // この束縛を読む診断が無いので、記録の写しだけが残る。
    if !matches!(bind.pattern, Pattern::Wildcard(_)) {
        ctx.solver
            .record_binding(&pattern, t, bind.ty.as_ref().map(|_| &target));
    }
    Box::new(BoundPattern {
        candidate,
        target,
        pattern,
    })
}
/// パターンの比較を積んだ後に、束縛の型と値の由来を記録する。
#[inline(never)]
fn finish_bind(ctx: &mut Body<'_, '_>, bind: &BindStmt, bound: BoundPattern, t: ITy) {
    let target = bound.target;
    ctx.record_type(bind.id, target.clone());
    if let Some(candidate) = bound.candidate
        && let Pattern::Var(variable) = &bind.pattern
        && let Some(binding) = ctx.decls.binding(variable.id)
    {
        let local = ctx
            .locals
            .get(binding)
            .cloned()
            .unwrap_or_else(|| t.clone());
        ctx.push_binding_value(super::context::BindingValue {
            node: bind.id,
            binding,
            span: bind.value.span(),
            candidate,
            seed: t,
            local,
            context: ctx.value_context,
        });
    }
    // 名前だけの束縛は必ず照合するので、網羅性の後検査と判定の木への変換の対象に
    // ならない。分解するパターンだけを積み、束縛ごとの表を大きくしない。
    if !matches!(bind.pattern, Pattern::Var(_) | Pattern::Wildcard(_)) {
        ctx.bindings.push((bind.pattern.clone(), target, bind.span));
    }
}

fn ity_has_range_variable(ty: &ITy) -> bool {
    match ty {
        ITy::Con(_, args, index) => {
            index.variable().is_some()
                || index.clause_variable().is_some()
                || args.iter().any(ity_has_range_variable)
        }
        ITy::Refined(refined) => ity_has_range_variable(&refined.base),
        ITy::Fn(function) => {
            function.params.iter().any(ity_has_range_variable)
                || ity_has_range_variable(&function.ret)
                || function.effect.failures.iter().any(ity_has_range_variable)
        }
        ITy::App(_, args) => args.iter().any(ity_has_range_variable),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
    }
}
