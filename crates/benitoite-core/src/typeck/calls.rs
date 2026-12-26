//! 呼び出しの対応表と既知の契約への制約（設計書 02-05「Output」「Constraint generation」）。
use super::CallPlan;
use super::context::{Body, reason};
use super::generate::{declaration_params, integer_literal};
use super::infer::*;
use super::solve::Solver;
use crate::base::{BindingId, NodeId, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::resolve::BindingKind;
use crate::syntax::ast::{CallExpr, Expr, UnOp, UnaryExpr};
use crate::types::refine::{Pred, Term, TermVar, ValueEnv};
use std::collections::BTreeSet;

struct CallArgument {
    ty: ITy,
    name: Option<(String, Span)>,
    reason: Reason,
    hole: bool,
    /// 値の式なら、その値の項の候補。引数のスロットの関係の型を作る。
    candidate: Option<super::refine_value::ValueCandidate>,
    /// 直接の頭の呼び出しで `candidate` が無い構成子の呼出し・record の構成の、
    /// 束縛した値の項の候補（Lean の `Exprs.argPlan` の evaluate の束縛の関係の項）。
    /// スロットの関係と結果型を閉じる方だけが読み、直接の値と義務の自己には使わない。
    bound: Option<super::refine_value::ValueCandidate>,
    /// 直接の頭の呼び出しで値の引数でない式（Lean の `argPlan` の evaluate）。
    /// Lean は評価する引数を新しい値へ束縛して型付けし、その束縛を
    /// 前提と結果の照会へ入れるため、束縛の関係を作れた呼び出しでは
    /// 読まなくても残す対象として記録する（設計書 02-05「Value terms and
    /// binding relations」）。
    evaluated: bool,
}
/// 範囲パラメータを持つ利用者の関数の呼び出しで、宣言の範囲を先に具体化するための情報。
#[derive(Clone)]
struct RangeCallInfo {
    scheme: crate::types::Scheme,
    signature: crate::types::signature::RangeSignature,
    caller_kinds: Vec<crate::types::scope::Kind>,
    /// 結果の位置の期待。範囲の候補だけを読み、出どころの篩の層には使わない。
    expected_result: Option<Box<ITy>>,
}

/// 式を一度だけ辿った結果を保存し、宣言・注釈の制約を解いてから対応を決める。
pub(super) struct PendingCall {
    node: NodeId,
    span: Span,
    callee_span: Span,
    declaration_span: Option<Span>,
    callee: ITy,
    value_signature: Option<Box<IFnTy>>,
    ret: ITy,
    effect: IEffect,
    args: Vec<CallArgument>,
    parameter_spans: Vec<Option<Span>>,
    direct_ctor: bool,
    direct_callee: Option<BindingId>,
    inserted: Option<CallArgument>,
    partial_signature: Option<IFnTy>,
    /// 生成時に穴の写像を作れなかった部分適用の、関数型全体の型変数。まれにしか
    /// 使わないので箱に入れ、呼び出しの記録を大きくしない。
    partial_output: Option<Box<ITy>>,
    /// 部分適用の関数型の引数と結果を、穴の列（Lean の `holeTel`）へ写したか。
    /// 写したときは、穴の引数を通常の引数の流れで検査しない。
    partial_mapped: bool,
    /// 部分適用・パイプ・関数値の呼び出しの E0514 にだけ `call_value` の案内を付ける。
    call_value_help: bool,
    positional_params: Option<Vec<ITy>>,
    /// 呼び出しの頭の名前の束縛。部分適用・パイプでも範囲付きの関数かを調べる。
    range_callee: Option<BindingId>,
    /// 呼び出しの頭の名前のノード。宣言の範囲を型引数の代入より先に具体化するために、
    /// その名前の位置に記録した型引数を引く。
    callee_node: Option<NodeId>,
    /// 範囲パラメータを持つ利用者の関数の宣言。呼び出しの引数が揃うまで解かない。
    range_info: Option<RangeCallInfo>,
    /// 利用者の範囲パラメータの個数。範囲が決まるまで解かない。
    pub(super) user_ranges: Option<usize>,
    /// 呼び出しを生成した位置の値の文脈。解決を後へ回した呼び出しでも、
    /// その位置で見えていた束縛だけを使う。
    value_ctx: Option<ValueCtxId>,
    /// 引数の値を新しい変数へ束縛する位置として関係の型を作るか。builder の
    /// 操作と部分適用の固定式では作らない（設計書 02-05「Generating refinement obligations」）。
    value_slots: bool,
    /// 呼ばれる側の署名（引数・結果・失敗型）に篩も依存も無く、引数の型が生成の
    /// 時点で確定して篩を持たない呼び出しか。真なら、篩の検査だけのための値の
    /// 行き先の型だけで決めず、文脈の節・スロットの関係・義務・待ちを作らない。
    refinement_free: bool,
}

impl PendingCall {
    pub(super) fn has_layer_seed(&self) -> bool {
        self.callee.has_refinement()
            || self.value_signature.as_ref().is_some_and(|f| {
                f.params.iter().any(ITy::has_refinement)
                    || f.ret.has_refinement()
                    || f.effect.failures.iter().any(ITy::has_refinement)
            })
            || self
                .args
                .iter()
                .any(|argument| argument.ty.has_refinement())
    }
    pub(super) fn result_var(&self) -> Option<TyVar> {
        if self.partial_signature.is_none()
            && let ITy::Var(v) = &self.ret
        {
            Some(*v)
        } else {
            None
        }
    }

    /// 本体の注釈が局所の sort を読むための、解決前でも既知の結果の外形。
    /// 署名の結果と、実引数から読んだ結果を対で返す。生成の途中で結果の
    /// 変数が署名へ結ばれても、同じ外形を引けるようにする。
    /// 引数の対応・義務・結果の具体化は通常の解決に残す。部分適用は、その結果が
    /// 呼ばれる関数の結果型とは異なるので使わない（設計書 02-05「Constraint generation」）。
    #[inline(never)]
    pub(super) fn annotation_result(
        &self,
        solver: &Solver,
        resolve: &mut dyn FnMut(&ITy) -> ITy,
    ) -> Option<(ITy, ITy)> {
        self.result_var()?;
        let signature = solver.source_signature(&self.callee);
        let mut base = &signature;
        while let ITy::Refined(refined) = base {
            base = &refined.base;
        }
        let function = if let ITy::Fn(function) = base {
            function.as_ref()
        } else {
            self.value_signature.as_deref()?
        };
        let ret = solver.source_signature(&function.ret);
        if !solver.unresolved_type(&ret) {
            return Some((ret.clone(), ret));
        }
        // 通常の呼び出しと同じラベルで型引数の候補を読む。ここで得た型は
        // 注釈の形成だけに使い、引数の流れ・篩の義務は解決器に残す。
        // Lean の CheckInfer の .call は具体化した結果型を局所へ渡す。
        let IContract::Known(names) = solver.resolve_contract(&function.contract) else {
            return Some((ret.clone(), ret));
        };
        let mut bindings = std::collections::HashMap::new();
        for (source, arg) in self.args.iter().enumerate() {
            if arg.hole {
                return None;
            }
            let position = if let Some((name, _)) = &arg.name {
                names.iter().position(|candidate| candidate == name)?
            } else {
                source.checked_add(usize::from(self.inserted.is_some()))?
            };
            annotation_bindings(
                solver,
                function.params.get(position)?,
                resolve(&arg.ty),
                &mut bindings,
            );
        }
        if let Some(arg) = &self.inserted {
            annotation_bindings(
                solver,
                function.params.first()?,
                resolve(&arg.ty),
                &mut bindings,
            );
        }
        Some((ret, annotation_substitute(solver, &function.ret, &bindings)))
    }

    /// 解決前の呼び出しの結果型が篩を持ちうるか。期待型の位置の流れを
    /// 呼び出しの解決より先に解くと、注釈の基の型が結果の変数を先に結ぶ。
    /// 結果型に篩が無い呼び出し（範囲の拡大など）は、解決の前に注釈の型を
    /// 結ぶ必要があるので、この判定で待たせない（S/CheckInfer.lean の
    /// `.call` の腕の `exprAs` は閉じる前の結果型を期待型へ比べる）。
    pub(super) fn result_may_be_refined(&self) -> bool {
        if self.refinement_free || self.partial_signature.is_some() {
            return false;
        }
        let function = match &self.callee {
            ITy::Fn(function) => Some(function.as_ref()),
            // 関数の署名は基の型で決まる。
            ITy::Refined(rf) => match &rf.base {
                ITy::Fn(function) => Some(function.as_ref()),
                ITy::Var(_)
                | ITy::Con(..)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => self.value_signature.as_deref(),
            },
            ITy::Var(_) => self.value_signature.as_deref(),
            ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => None,
        };
        function.is_some_and(|function| {
            function.ret.has_refinement()
                || ret_needs_arg_slots(&function.ret)
                // 構成子の結果型が型引数を含み、引数が篩型か未確定なら、結果型に
                // 引数の篩が入りうる（`Result.Ok(n)` の結果の成功型など）。関数呼び出し
                // の型引数は引数から決まるとは限らないので、構成子に限る。過大近似で
                // あり、待たせすぎても解いた後の流れは同じで受理は広げない。
                || (self.direct_ctor
                    && ret_may_contain_refinement(&function.ret)
                    && self
                        .args
                        .iter()
                        .any(|argument| argument.ty.has_refinement() || contains_unresolved_var(&argument.ty)))
        })
    }

    fn inference_help(&self) -> &'static str {
        if self.inserted.is_some() || self.partial_signature.is_some() {
            "bind"
        } else {
            "annotation"
        }
    }
}

// 型の外形の対応だけを読む。異なる頭や未解決の引数を単一化したことには
// せず、通常の呼び出しの制約で必ず検査する（02-05「Constraint generation」）。
#[inline(never)]
fn annotation_bindings(
    solver: &Solver,
    parameter: &ITy,
    argument: ITy,
    bindings: &mut std::collections::HashMap<TyVar, ITy>,
) {
    let mut work = vec![(parameter.clone(), argument)];
    while let Some((parameter, argument)) = work.pop() {
        let parameter = solver.source_signature(&parameter);
        let argument = solver.source_signature(&argument);
        match (parameter, argument) {
            (ITy::Var(var), argument) => {
                bindings.entry(var).or_insert(argument);
            }
            (ITy::Refined(refined), argument) => work.push((refined.base, argument)),
            (parameter, ITy::Refined(refined)) => work.push((parameter, refined.base)),
            (ITy::Con(p, ps, pi), ITy::Con(a, args, ai))
                if p == a && pi == ai && ps.len() == args.len() =>
            {
                work.extend(ps.into_iter().zip(args));
            }
            _ => {}
        }
    }
}

#[inline(never)]
fn annotation_substitute(
    solver: &Solver,
    ty: &ITy,
    bindings: &std::collections::HashMap<TyVar, ITy>,
) -> ITy {
    match solver.source_signature(ty) {
        ITy::Var(var) => bindings.get(&var).cloned().unwrap_or(ITy::Var(var)),
        ITy::Con(con, args, index) => ITy::Con(
            con,
            args.iter()
                .map(|arg| annotation_substitute(solver, arg, bindings))
                .collect(),
            index,
        ),
        ITy::Refined(mut refined) => {
            refined.base = annotation_substitute(solver, &refined.base, bindings);
            ITy::Refined(refined)
        }
        ty @ (ITy::Fn(_) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error) => ty,
    }
}

/// 引数の並びをまだ対応させず、戻り値・個数・エフェクトだけを接続する。
/// 呼び出しのラベルから契約順を作らない（設計書 02-05「Constraint generation」）。
pub(super) fn prepare(
    ctx: &mut Body<'_, '_>,
    solver: &mut Solver,
    call: &PendingCall,
) -> Option<Vec<Constraint>> {
    if call.direct_ctor || matches!(solver.zonk(&call.callee), ITy::Error) {
        return None;
    }
    let (contract, params) = match solver.zonk(&call.callee) {
        ITy::Var(v) => (
            solver.fresh_contract(),
            call.positional_params.clone().unwrap_or_else(|| {
                (0..call
                    .args
                    .len()
                    .saturating_add(usize::from(call.inserted.is_some())))
                    .map(|_| solver.fresh_ty_like(v))
                    .collect()
            }),
        ),
        ITy::Fn(f) if matches!(solver.resolve_contract(&f.contract), IContract::Var(_)) => {
            (f.contract, f.params)
        }
        // 関数の契約名と引数は基の型で決まる。
        ITy::Refined(rf) => match rf.base {
            ITy::Fn(f) if matches!(solver.resolve_contract(&f.contract), IContract::Var(_)) => {
                (f.contract, f.params)
            }
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => return None,
        },
        ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => {
            return None;
        }
    };
    // 篩の結果型は、呼び出しの引数の位置で ArgSlot に置き換えてから結果へ結ぶ。
    // ここで元の結果型を結果の変数へ結ぶと、置換前の Bound と ArgSlot が
    // 食い違う。結果の変数は呼び出しの解決で結ぶ。
    let original = solver.zonk(&call.callee);
    let result_refined = match &original {
        ITy::Fn(function) => ret_needs_arg_slots(&function.ret),
        ITy::Refined(refined) => match &refined.base {
            ITy::Fn(function) => ret_needs_arg_slots(&function.ret),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => false,
        },
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => false,
    };
    let shape_ret = if result_refined {
        solver.fresh_ty()
    } else {
        call.ret.clone()
    };
    let positional_argument = call
        .args
        .first()
        .filter(|a| {
            call.args.len() == 1
                && a.name.is_none()
                && call.inserted.is_none()
                && call.partial_signature.is_none()
        })
        .and_then(|a| {
            let to = params.first().cloned()?;
            Some((a.ty.clone(), to, a.reason.clone(), a.candidate.clone()))
        });
    let expected_fn = if result_refined {
        ITy::Fn(Box::new(IFnTy {
            contract,
            params: params.iter().map(strip_refined).collect(),
            ret: strip_refined(&shape_ret),
            effect: call.effect.clone(),
        }))
    } else {
        ITy::Fn(Box::new(IFnTy {
            contract,
            params,
            ret: shape_ret,
            effect: call.effect.clone(),
        }))
    };
    // 呼ぶ値が変数のときも、解いた後の関数の形で比べる。解く前の変数のままでは、
    // 篩を落とした形と変数の値が食い違う。
    let found_fn = if result_refined {
        strip_function(&original)
    } else {
        original.clone()
    };
    let mut constraints = vec![Constraint::Equal {
        expected: expected_fn,
        found: found_fn,
        reason: reason(call.span, ReasonKind::Call),
    }];
    // 位置が一意な一引数の型だけを結び、契約名の変数は未確定のまま保つ。
    // 自己適用の無限型を未確定契約の診断で隠さない（設計書 02-05「Constraint solving」）。
    if let Some((from, to, reason, candidate)) = positional_argument {
        let saved = ctx.value_context;
        ctx.value_context = call.value_ctx;
        let (flow, obligation) = argument_flow(ctx, from, to, reason);
        if let Some(candidate) = candidate
            && let Some(obligation) = obligation
        {
            ctx.push_slot_value(call.node, 0, candidate, Some(obligation), false);
        }
        ctx.value_context = saved;
        constraints.push(flow);
    }
    Some(constraints)
}

pub(super) fn ready(solver: &Solver, call: &PendingCall) -> bool {
    if call.user_ranges.is_some() {
        let callee = solver.zonk(&call.callee);
        let function = match &callee {
            ITy::Fn(function) => function.as_ref(),
            ITy::Refined(refined) => match &refined.base {
                ITy::Fn(function) => function.as_ref(),
                ITy::Var(_)
                | ITy::Con(..)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => return true,
            },
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => return true,
        };
        let IContract::Known(names) = solver.resolve_contract(&function.contract) else {
            return true;
        };
        let names = &names;
        let mut positions = Vec::with_capacity(call.args.len());
        for (source, argument) in call.args.iter().enumerate() {
            match &argument.name {
                None => positions.push(
                    u32::try_from(source)
                        .unwrap_or(u32::MAX)
                        .saturating_add(u32::from(call.inserted.is_some())),
                ),
                Some((name, _)) => {
                    let Some(position) = names.iter().position(|candidate| candidate == name)
                    else {
                        return true;
                    };
                    positions.push(u32::try_from(position).unwrap_or(u32::MAX));
                }
            }
        }
        let ready = call.range_info.as_ref().is_some_and(|info| {
            matches!(
                collect_user_ranges(call, info, &positions, solver),
                Ok(Some(ranges)) if info.signature.admits_indices(&ranges, &info.caller_kinds)
            )
        });
        if !ready {
            return false;
        }
    }
    if call.direct_ctor || matches!(solver.zonk(&call.callee), ITy::Error) {
        return true;
    }
    match solver.zonk(&call.callee) {
        ITy::Fn(f) => !matches!(solver.resolve_contract(&f.contract), IContract::Var(_)),
        ITy::Var(_) => false,
        // 呼び出しの準備ができたかは基の型で決まる。
        ITy::Refined(rf) => match &rf.base {
            ITy::Fn(f) => !matches!(solver.resolve_contract(&f.contract), IContract::Var(_)),
            ITy::Var(_) => false,
            ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => true,
        },
        ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => true,
    }
}

/// 子の独立した誤りに推論失敗を重ねず、未確定の関数型は誤りとして回復する。
pub(super) fn unresolved(ctx: &mut Body<'_, '_>, solver: &mut Solver, call: PendingCall) {
    if !matches!(solver.zonk(&call.callee), ITy::Error)
        && !call.args.iter().any(|a| solver.contains_error(&a.ty))
        && !has_child_error(ctx, call.span)
    {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0455)
                .primary(call.callee_span)
                .help(call.inference_help())
                .build(),
        );
    }
    // 契約を決められない関数全体を無効にする。部分の Error との単一化は
    // 正常な部分を保つため、この報告済みの関数を無効にする代わりにはならない。
    solver.poison(&[call.callee, call.ret.clone()]);
    solver.resolved_result(&call.ret);
}

/// 型が既知でも辞書の失敗などで子が不正な場合は、派生する推論診断を抑える。
/// 名前の対応の独立した誤りには使わない（設計書 02-05「Error reporting and continuing checking」）。
pub(super) fn has_child_error(ctx: &Body<'_, '_>, span: Span) -> bool {
    ctx.diagnostics.iter().any(|d| {
        d.is_error()
            && d.primary.as_ref().is_some_and(|p| {
                p.span.file == span.file && p.span.start >= span.start && p.span.end <= span.end
            })
    })
}

fn builtin_range_call(ctx: &Body<'_, '_>, e: &CallExpr) -> bool {
    let Expr::Name(name) = e.callee.as_ref() else {
        return false;
    };
    let Some(binding) = ctx.decls.reference(name.id) else {
        return false;
    };
    ctx.decls
        .out
        .range_signatures
        .get(binding)
        .is_some_and(|signature| signature.range_count() > 0)
}

/// パイプの左辺を位置 0 の引数として値の文脈へ積む。
///
/// `generate` の枠を大きくしないよう、`#[inline(never)]` の補助に出す（設計書 02-01
/// 「Function calls and the language implementation stack」）。呼び出しの深さの上限で測る試験がある。
#[inline(never)]
fn push_inserted_argument(
    ctx: &mut Body<'_, '_>,
    call: crate::base::NodeId,
    inserted: &Option<CallArgument>,
) {
    let Some(argument) = inserted else {
        return;
    };
    if !super::generate::decides_refinements_in(ctx) || ctx.value_context.is_none() {
        return;
    }
    ctx.push_value_context(ValueCtxEntry::Arg {
        call,
        index: 0,
        ty: argument.ty.clone(),
    });
}

#[inline(never)]
fn evaluate_arguments(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    partial_ret: &Option<ITy>,
    args: &mut Vec<CallArgument>,
    slots: &mut Vec<ITy>,
    expected: Option<&IFnTy>,
    inserted: Option<&CallArgument>,
) -> bool {
    let offset = usize::from(inserted.is_some());
    // 署名に篩も依存も無い呼び出しでは、期待型の篩が前の引数の値を読まない。
    // 引数の値の文脈の節を積む必要が無い（呼び出しの後の義務も作らない）。
    let context_needed = !expected.is_some_and(signature_is_refinement_free);
    // 評価済みの引数を値の文脈へ積み、後ろの引数の式（ラムダの本体など）から
    // 前の引数の値を読めるようにする。Lean の `E_CallDirect` は引数の値の流れを
    // `bindParams Γ as` の下で検査するので、注釈の無いラムダの本体も期待型の
    // 引数（前の引数を読む篩）の事実を使える。積むのは引数の式を型付ける間だけで、
    // 呼び出しの後の文脈へは残さない（設計書 02-05「Closing call result types」）。
    // 値の式だけを先に型付け、記述順で後にある値も宣言の位置へ代入する。
    // 実行時の評価順は脱糖の記述順のままである（Lean の inferValsTel / bindValueTel）。
    let value_types = argument_value_types(
        ctx,
        e,
        expected.is_some_and(|function| function.params.iter().any(ret_needs_arg_slots)),
    );
    let value_terms = argument_value_terms(ctx, e, expected, inserted, &value_types);
    let outer_context = ctx.value_context;
    let user_module = super::generate::decides_refinements_in(ctx);
    // ラムダの引数では、まだ型を付けていない引数の `Arg` の節も先に置く。期待型の
    // 篩が後に書いた引数の値を読むとき（`hof(f: lambda(x) …, k: 5)` の `k`）、
    // 本体の問い合わせがスロットの型を引けるようにするためである。節の型は、
    // その引数を型付けた時点で書き換える（義務は文脈の id を持つ）。
    let mut pending_args: Vec<Option<ValueCtxId>> = if context_needed {
        vec![None; e.args.len()]
    } else {
        Vec::new()
    };
    for (source, arg) in e.args.iter().enumerate() {
        let parameter = argument_parameter(ctx, expected, arg, source, offset);
        let parameter_reads_pattern = parameter.is_some_and(ITy::reads_pattern);
        let (ty, mut r, hole, candidate, bound, evaluated) = if let Some(value) = arg.expr() {
            if context_needed && user_module && ctx.value_context.is_some() && is_lambda_expr(value)
            {
                for later in source.saturating_add(1)..e.args.len() {
                    if pending_args.get(later).is_some_and(Option::is_some) {
                        continue;
                    }
                    let Some(later_arg) = e.args.get(later) else {
                        continue;
                    };
                    if later_arg.expr().is_none() {
                        continue;
                    }
                    let Some(position) = argument_position(ctx, expected, later_arg, later, offset)
                    else {
                        continue;
                    };
                    let Ok(index) = u32::try_from(position) else {
                        continue;
                    };
                    let placeholder = ctx.fresh_ty();
                    let id = ctx.push_value_context(ValueCtxEntry::Arg {
                        call: e.id,
                        index,
                        ty: placeholder,
                    });
                    if let Some(slot) = pending_args.get_mut(later) {
                        *slot = Some(id);
                    }
                }
            }
            // 値の位置の期待型を、その式の型付けの間だけ置く。利用者の関数を値と
            // して渡す位置では、この期待型から範囲を一つに決める
            // （設計書 02-05「Inputs for mandatory Scope checking」。決まらなければ受理しない）。
            let outer_expected = expected;
            let expected = outer_expected
                .and_then(|function| {
                    let position = argument_position(ctx, Some(function), arg, source, offset)?;
                    // 宣言の引数の型の前の引数への参照を、この呼び出しの引数のスロットへ
                    // 写す。注釈の無いラムダが採る依存する引数の型が、本体の文脈に無い
                    // 値の番号（宣言の `Tel` の `Bound`）を残さないようにする。
                    let param = function.params.get(position)?;
                    Some(bind_parameter_terms(e.id, position, param, &value_terms))
                })
                .map(|expected| (value_root(value), expected));
            let saved = std::mem::replace(&mut ctx.scoped_calls.expected_value_type, expected);
            let ty = value_types
                .get(source)
                .and_then(Option::as_ref)
                .cloned()
                .unwrap_or_else(|| ctx.expr(value));
            ctx.scoped_calls.expected_value_type = saved;
            let mut r = reason(value.span(), ReasonKind::CallArg { index: 0 });
            r.node = Some(value.id());
            r.int_literal = integer_literal(ctx, value);
            // 固定の式は、部分適用でも自分の値の項で行き先の篩を確かめる
            // （Lean の `HasFixedQ` が固定の式を宣言の型へ型付ける形）。穴は式を
            // 持たないので候補を作らない。部分適用の固定式には関係の型 `R` を
            // 足さない（設計書 02-05「Generating refinement obligations」）。
            let direct = partial_ret.is_none() && inserted.is_none() && direct_value_head(ctx, e);
            let gate = super::generate::decides_refinements_in(ctx)
                && ctx.value_context.is_some()
                // 署名に篩も依存も無い呼び出しのリテラルは、スロットの関係を作らない
                // （`candidate_keeps_relation` が偽）。項を作っても使われない。
                && !(!context_needed && is_literal_expr(value));
            let mut candidate = gate
                .then(|| {
                    if direct {
                        super::refine_value::argument_candidate(ctx, value)
                    } else {
                        super::refine_value::value_candidate_for(ctx, value, parameter)
                    }
                })
                .flatten();
            if direct && candidate.is_none() && parameter_reads_pattern {
                candidate = super::refine_value::use_pattern_constant(ctx, value);
            }
            // 直接の頭で値の引数でない式は、Lean の `argPlan` の evaluate と同じく
            // 束縛して渡す。その関係の項は `value_candidate` から作る。この位置で
            // 値が返るのは、全ての引数が欄の値である構成子の呼出しと record の構成に限る。
            let bound = (direct && gate && candidate.is_none())
                .then(|| super::refine_value::value_candidate(ctx, value))
                .flatten();
            let evaluated = direct && gate && candidate.is_none();
            (ty, r, false, candidate, bound, evaluated)
        } else if let Some(p) = arg.placeholder() {
            let ty = ctx.fresh_ty();
            ctx.record_type(p.id, ty.clone());
            slots.push(ty.clone());
            let mut r = reason(p.span, ReasonKind::CallArg { index: 0 });
            r.node = inserted
                .and_then(|argument| argument.reason.node)
                .or(Some(p.id));
            (ty, r, true, None, None, false)
        } else {
            ctx.value_context = outer_context;
            return false;
        };
        r.priority = if partial_ret.is_some() {
            Priority::Declared
        } else {
            r.priority
        };
        // 書き終えた引数を、後ろの引数の式の文脈へ積む。穴は値を待たないので積まない。
        if context_needed
            && user_module
            && !hole
            && let Some(position) = argument_position(ctx, expected, arg, source, offset)
            && let Ok(index) = u32::try_from(position)
        {
            if let Some(Some(id)) = pending_args.get(source) {
                // ラムダの本体のために先に置いた節の型を、型が決まった時点で書き換える。
                ctx.set_arg_type(*id, ty.clone());
            } else if ctx.value_context.is_some() {
                ctx.push_value_context(ValueCtxEntry::Arg {
                    call: e.id,
                    index,
                    ty: ty.clone(),
                });
            }
        }
        args.push(CallArgument {
            ty,
            name: match arg {
                crate::syntax::ast::Arg::Named(a) => Some((a.name.text.clone(), a.name.span)),
                crate::syntax::ast::Arg::Expr(_) | crate::syntax::ast::Arg::Placeholder(_) => None,
            },
            reason: r,
            hole,
            candidate,
            bound,
            evaluated,
        });
    }
    ctx.value_context = outer_context;
    true
}

// 値以外の式や汎用の関数名は先に型付けない。期待型を読む名前を先に
// 具体化すると、呼び出しの外の Γ で形成すべき型引数が未確定になる。
#[inline(never)]
fn argument_value_types(ctx: &mut Body<'_, '_>, e: &CallExpr, needed: bool) -> Vec<Option<ITy>> {
    if !needed {
        return Vec::new();
    }
    e.args
        .iter()
        .map(|arg| {
            let value = arg.expr()?;
            let mut inner = value;
            while let Expr::Paren(paren) = inner {
                inner = &paren.inner;
            }
            let literal = matches!(inner, Expr::Lit(_) | Expr::Unit(_))
                || matches!(inner, Expr::Unary(unary) if unary.op == UnOp::Neg
                    && matches!(unary.operand.as_ref(), Expr::Lit(_)));
            (literal
                || (direct_value_head(ctx, e) && argument_list_syntax(ctx, value))
                || super::refine_value::value_candidate(ctx, value).is_some())
            .then(|| ctx.expr(value))
        })
        .collect()
}

#[inline(never)]
fn candidate_term(
    ctx: &Body<'_, '_>,
    candidate: &super::refine_value::ValueCandidate,
    ty: &ITy,
) -> Option<Term> {
    super::refine_value::value_term(candidate, &ctx.solver.finalize(ty, ctx.decls.resolved))
}

#[inline(never)]
fn argument_value_terms(
    ctx: &Body<'_, '_>,
    e: &CallExpr,
    expected: Option<&IFnTy>,
    inserted: Option<&CallArgument>,
    types: &[Option<ITy>],
) -> Vec<Option<Term>> {
    let Some(function) = expected else {
        return Vec::new();
    };
    let mut terms = vec![None; function.params.len()];
    if let Some(inserted) = inserted
        && let Some(candidate) = &inserted.candidate
        && let Some(slot) = terms.first_mut()
    {
        *slot = candidate_term(ctx, candidate, &inserted.ty);
    }
    for (source, arg) in e.args.iter().enumerate() {
        let Some(ty) = types.get(source).and_then(Option::as_ref) else {
            continue;
        };
        let Some(value) = arg.expr() else {
            continue;
        };
        let candidate = if inserted.is_none() && direct_value_head(ctx, e) {
            super::refine_value::argument_candidate(ctx, value)
        } else {
            super::refine_value::value_candidate(ctx, value)
        };
        let Some(candidate) = candidate else {
            continue;
        };
        if let Some(position) =
            argument_position(ctx, expected, arg, source, usize::from(inserted.is_some()))
            && let Some(slot) = terms.get_mut(position)
        {
            *slot = candidate_term(ctx, &candidate, ty);
        }
    }
    terms
}

/// 呼び出しの頭が裸の名前なら、その名前の束縛を返す。括弧で囲んだ頭は名前でなく
/// 値の式なので返さない（Lean の `S/Desugar.lean` の `directCallee` は `.paren` の頭に
/// `none` を返す）。
/// 呼び出しの引数の行き先の位置。呼ばれる値が名前の頭で、名前解決の表に引けるときだけ
/// 作る（式の頭の呼び出しは理由の種類の文で示す）。構成子の引数は位置の番号で示す。
fn argument_refine_position(
    ctx: &Body<'_, '_>,
    callee: Option<BindingId>,
    names: &[String],
    index: usize,
) -> Option<super::text::RefinePosition> {
    let binding = ctx.decls.resolved.bindings.get(callee?)?;
    if matches!(binding.kind, BindingKind::Ctor { .. }) {
        return Some(super::text::RefinePosition::ConstructorArgument {
            constructor: binding.name.clone(),
            index: index.saturating_add(1),
        });
    }
    Some(super::text::RefinePosition::Argument {
        function: binding.name.clone(),
        name: names.get(index)?.clone(),
    })
}

fn bare_callee_binding(ctx: &Body<'_, '_>, callee: &Expr) -> Option<BindingId> {
    if let Expr::Name(name) = callee {
        ctx.decls.reference(name.id)
    } else {
        None
    }
}

/// 値の引数を保持する直接の頭か。型検査のこの判定は、引数の候補の選択
/// （`direct_value_head`）と全値・混在の経路（`direct_value_terms`）の両方が使う一つの判定である。
///
/// Lean の `S/Desugar.lean` の `directCallee` に揃え、裸の名前の頭だけを直接の頭にする。
/// 括弧で囲んだ頭（`(f)(…)`）・局所・式の頭は間接の呼び出しであり、引数を全てスロットへ
/// 束縛する従来の経路で検査する（設計書 01-12「Calls」、02-05 の間接の呼び出し）。
/// 間接の呼び出しでは、リストのリテラルは値にならず（Lean の `Expr.valueOf?`）、その長さを
/// 後続の引数の義務に使わない。
///
/// 種類は関数（外部の関数と制約の辞書を受け取る関数を含む）・組込み・操作・型クラスの
/// メソッド・欄の取り出しの関数（`BindingKind::Field`）に限る。取り出しの関数は Lean では
/// 宣言の関数（`accessorDecl`）なので、値の引数を保つ直接の呼び出しになる（設計書 01-12
/// 「Calls」）。中間表現の `ir/desugar/exprs.rs` の `Callee::keeps_values` は、これに加えて
/// 生成判定関数（`BindingKind::Tester`）の呼び出しでも値の引数を束縛しない。型検査は
/// それを全てスロットで検査するので、型検査が狭い側の差であり、受理と実行の意味は変わらない。
fn is_direct_value_callee(ctx: &Body<'_, '_>, binding: Option<BindingId>) -> bool {
    binding
        .and_then(|id| ctx.decls.resolved.bindings.get(id))
        .is_some_and(|binding| {
            matches!(
                binding.kind,
                BindingKind::Fn
                    | BindingKind::BuiltinFn(_)
                    | BindingKind::Op { .. }
                    | BindingKind::Method { .. }
                    | BindingKind::Field { .. }
            )
        })
}

/// 呼び出しの頭が値の引数を保持する直接の頭か（`is_direct_value_callee`）。
fn direct_value_head(ctx: &Body<'_, '_>, call: &CallExpr) -> bool {
    is_direct_value_callee(ctx, bare_callee_binding(ctx, &call.callee))
}

/// リストは先に要素を型付けてから、`argument_candidate` で値かどうかを決める。
/// リスト以外の式をこの準備で先に型付けない（設計書 01-12「Calls」）。
fn argument_list_syntax(ctx: &Body<'_, '_>, mut expression: &Expr) -> bool {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    let Expr::List(list) = expression else {
        return false;
    };
    list.elems.iter().all(|element| {
        let crate::syntax::ast::ListElem::Expr(element) = element else {
            return false;
        };
        let mut element = element;
        while let Expr::Paren(paren) = element {
            element = &paren.inner;
        }
        matches!(element, Expr::Lit(_) | Expr::Unit(_))
            || matches!(element, Expr::Unary(unary) if unary.op == UnOp::Neg && matches!(unary.operand.as_ref(), Expr::Lit(_)))
            || super::refine_value::value_candidate(ctx, element).is_some()
    })
}

/// 括弧を除いてリテラルの式か。
fn is_literal_expr(mut expression: &Expr) -> bool {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    matches!(
        expression,
        Expr::Lit(_) | Expr::Unit(_) | Expr::Unary(UnaryExpr { op: UnOp::Neg, .. })
    )
}

/// 括弧を除いてラムダの式か。
fn is_lambda_expr(mut expression: &Expr) -> bool {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    matches!(expression, Expr::Lambda(_))
}

/// 期待型を置いた式の根。括弧は値の位置を変えないので内側の式を根にする。
/// 入れ子の式（ラムダの本体・呼び出しの頭など）は根と一致しないので、
/// 外側の期待型を自分の範囲の決定に使わない。
fn value_root(mut expression: &Expr) -> NodeId {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    expression.id()
}

/// 解いた後の呼ぶ値が関数型なら、その署名を期待型の材料として返す。
/// 値の署名は基の型で決まるので、変数は zonk してから見る。
fn function_signature(ctx: &Body<'_, '_>, ty: &ITy) -> Option<IFnTy> {
    match ctx.solver.source_signature(ty) {
        ITy::Fn(function) => Some(*function),
        // 篩の基が関数型なら、その署名を値の型の材料にする。
        ITy::Refined(refined) => match refined.base {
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

/// 引数の宣言の位置。名前付きの引数は契約の名前で決め、位置の引数は挿入した
/// 左辺の分だけ後ろへずらす。契約の名前が未確定の名前付きの引数は決まらない。
fn argument_position(
    ctx: &Body<'_, '_>,
    expected: Option<&IFnTy>,
    arg: &crate::syntax::ast::Arg,
    source: usize,
    offset: usize,
) -> Option<usize> {
    match arg {
        crate::syntax::ast::Arg::Named(named) => {
            let function = expected?;
            match ctx.solver.resolve_contract(&function.contract) {
                IContract::Known(names) => names.iter().position(|name| name == &named.name.text),
                IContract::Var(_) => None,
            }
        }
        crate::syntax::ast::Arg::Expr(_) | crate::syntax::ast::Arg::Placeholder(_) => {
            source.checked_add(offset)
        }
    }
}

fn argument_parameter<'a>(
    ctx: &Body<'_, '_>,
    expected: Option<&'a IFnTy>,
    arg: &crate::syntax::ast::Arg,
    source: usize,
    offset: usize,
) -> Option<&'a ITy> {
    let expected = expected?;
    let position = argument_position(ctx, Some(expected), arg, source, offset)?;
    expected.params.get(position)
}

// 公開名の直接の呼び出しだけに、一致の篩を持つ内部行を与える。
// 署名自体と関数値は Boolean のままにし、対象が値の項へ写るときだけ
// 通常の呼び出しの結果の具体化を使う（設計書 02-05「Closing call result types」）。
#[inline(never)]
fn predicate_callee(ctx: &Body<'_, '_>, call: &CallExpr, ty: ITy, direct: bool) -> ITy {
    let Some(predicate) = direct.then(|| float_call_predicate(ctx, call)).flatten() else {
        return ty;
    };
    let ITy::Fn(mut function) = ty else {
        return ty;
    };
    let is_true = Pred::Compare {
        sort: crate::types::refine::Sort::Boolean,
        op: crate::types::refine::Comparison::Eq,
        left: Term::Var(TermVar::Bound(0)),
        right: Term::Boolean(true),
    };
    function.ret = ITy::Refined(Box::new(IRefinedTy {
        base: function.ret,
        binder: crate::types::refine::BinderName("r".into()),
        pred: crate::types::refine::SharedPred::new(Pred::Or(
            Box::new(Pred::And(
                Box::new(is_true.clone()),
                Box::new(predicate.clone()),
            )),
            Box::new(Pred::And(
                Box::new(Pred::Not(Box::new(is_true))),
                Box::new(Pred::Not(Box::new(predicate))),
            )),
        )),
    }));
    ITy::Fn(function)
}

#[inline(never)]
fn float_call_predicate(ctx: &Body<'_, '_>, call: &CallExpr) -> Option<Pred> {
    let Expr::Name(name) = call.callee.as_ref() else {
        return None;
    };
    let binding = ctx.decls.reference(name.id)?;
    let full_name = ctx.decls.index.standard_name(binding)?;
    let (module, name) = full_name.strip_prefix("Benitoite.")?.split_once('.')?;
    if (module, name) == ("String", "charactersIn") {
        return characters_call_predicate(ctx, call);
    }
    if module == "Scope" {
        return member_call_predicate(ctx, call, name);
    }
    // NaN は公開の判定の内部行に無いので、既存の通常の結果型を保つ。
    if name == "isNaN" {
        return None;
    }
    let (width, classes) = super::refine_lower::float_classes_of(module, name)?;
    let [argument] = call.args.as_slice() else {
        return None;
    };
    let mut value = argument.expr()?;
    while let Expr::Paren(paren) = value {
        value = &paren.inner;
    }
    // 引数のリテラルはまだ型付け前なので、形だけを読む。幅と値の正しさは
    // 通常の引数の型検査で確かめる。-x のような計算を値とはみなさない。
    let observable = match value {
        Expr::Lit(_) => true,
        Expr::Unary(unary) => {
            unary.op == UnOp::Neg && matches!(unary.operand.as_ref(), Expr::Lit(_))
        }
        Expr::Name(_) | Expr::Unit(_) => super::refine_value::value_candidate(ctx, value).is_some(),
        Expr::Interp(_)
        | Expr::Paren(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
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
        | Expr::Error(_) => false,
    };
    if !observable {
        return None;
    }
    let (first, rest) = classes.split_first()?;
    let mut predicate = Pred::FloatClass {
        width: width.clone(),
        class: first.clone(),
        value: Term::Var(TermVar::Bound(1)),
    };
    for class in rest {
        predicate = Pred::Or(
            Box::new(predicate),
            Box::new(Pred::FloatClass {
                width: width.clone(),
                class: class.clone(),
                value: Term::Var(TermVar::Bound(1)),
            }),
        );
    }
    Some(predicate)
}

#[inline(never)]
fn member_call_predicate(ctx: &Body<'_, '_>, call: &CallExpr, name: &str) -> Option<Pred> {
    use crate::syntax::ast::{Arg, Literal};
    use crate::types::scope::Kind;
    use crate::types::scope::expr::RangeExpr;
    let (kind, target_name) = match name {
        "pathMatches" => (Kind::Path, "path"),
        "hostMatches" => (Kind::Host, "host"),
        _ => return None,
    };
    if call.args.len() != 2 {
        return None;
    }
    let mut arguments = [None; 2];
    for (position, argument) in call.args.iter().enumerate() {
        let index = match argument {
            Arg::Named(named) => ["pattern", target_name]
                .iter()
                .position(|name| *name == named.name.text)?,
            Arg::Expr(_) => position,
            Arg::Placeholder(_) => return None,
        };
        let slot = arguments.get_mut(index)?;
        if slot.is_some() {
            return None;
        }
        let mut expression = argument.expr()?;
        while let Expr::Paren(paren) = expression {
            expression = &paren.inner;
        }
        *slot = Some(expression);
    }
    let [Some(Expr::Lit(pattern)), Some(target)] = arguments else {
        return None;
    };
    let Literal::Str(pattern) = &pattern.lit else {
        return None;
    };
    let RangeExpr::Absolute(range) = crate::types::scope::text::parse_pattern_text(kind, pattern)?
    else {
        return None;
    };
    // 絶対形のリテラルと、値へ写せる対象だけに事実を足す。引数の型と義務は
    // 通常の検査へ残す（設計書 02-05「Closing call result types」）。
    if !range.fits_kind(kind)
        || (!matches!(target, Expr::Lit(_))
            && super::refine_value::value_candidate(ctx, target).is_none())
    {
        return None;
    }
    Some(Pred::Member {
        kind,
        // 結果の自己束縛の直下にある、二番目の引数を指す。
        value: Term::Var(TermVar::Bound(1)),
        range,
    })
}

#[inline(never)]
fn characters_call_predicate(ctx: &Body<'_, '_>, call: &CallExpr) -> Option<Pred> {
    use crate::syntax::ast::{Arg, Literal};
    if call.args.len() != 3 {
        return None;
    }
    let mut arguments = [None; 3];
    for (position, argument) in call.args.iter().enumerate() {
        let index = match argument {
            Arg::Named(named) => ["text", "minimum", "maximum"]
                .iter()
                .position(|name| *name == named.name.text)?,
            Arg::Expr(_) => position,
            Arg::Placeholder(_) => return None,
        };
        let slot = arguments.get_mut(index)?;
        if slot.is_some() {
            return None;
        }
        let mut expression = argument.expr()?;
        while let Expr::Paren(paren) = expression {
            expression = &paren.inner;
        }
        *slot = Some(expression);
    }
    let [
        Some(target),
        Some(Expr::Lit(minimum)),
        Some(Expr::Lit(maximum)),
    ] = arguments
    else {
        return None;
    };
    let (Literal::Char(lo), Literal::Char(hi)) = (&minimum.lit, &maximum.lit) else {
        return None;
    };
    // 対象の値へ写せる場合だけ事実を足す。型と引数の義務は通常の検査へ残す
    // （設計書 02-05「Closing call result types」）。
    if !matches!(target, Expr::Lit(_))
        && super::refine_value::value_candidate(ctx, target).is_none()
    {
        return None;
    }
    Some(Pred::CharactersIn {
        // 結果の自己束縛と後続の二引数の下で、先頭の text を指す。
        text: Term::Var(TermVar::Bound(3)),
        lo: *lo,
        hi: *hi,
    })
}

pub(super) fn generate(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    insert: Option<&Expr>,
    partial_ret: Option<ITy>,
    callee: Option<ITy>,
) -> ITy {
    // 左辺は呼ぶ式より先に一度だけ検査する。部分適用では呼ぶ式・固定引数も
    // 生成ラムダの文脈で検査する（設計書 01-02「Placeholders for partial application」）。
    let inserted_gate = partial_ret.is_none()
        && super::generate::decides_refinements_in(ctx)
        && ctx.value_context.is_some();
    let mut inserted = insert.map(|value| {
        let ty = ctx.expr(value);
        // パイプの左辺は、値を新しい変数へ束縛する位置として関係の型を作る。
        // 部分適用の固定式と動的な呼ぶ式の位置には作らない（設計書 02-05「Generating refinement obligations」）。
        let mut reason = reason(value.span(), ReasonKind::CallArg { index: 1 });
        reason.node = Some(value.id());
        CallArgument {
            ty,
            name: None,
            reason,
            hole: false,
            candidate: None,
            bound: None,
            evaluated: false,
        }
    });
    // 利用者の範囲パラメータ付き関数も先に引数を検査する。宣言の範囲変数を含む
    // 一般の型を引数位置の期待にすると、呼出し元の同じ番号の変数と取り違える。
    // 未決定の期待から範囲を選ばない（設計書 02-05「Constraint solving」）。
    let pre_arguments = callee.is_none() && builtin_range_call(ctx, e);
    // 引数の数は呼び出しの式で決まる。最初の確保を四つ分にせず、実際の数にする。
    let mut args = Vec::with_capacity(e.args.len());
    let mut slots = Vec::with_capacity(e.args.len());
    // パイプの左辺は位置 0 の引数として挿入される。その型を後の引数の型付けの
    // 文脈へ積む。左辺を依存の元にする期待型のラムダ（`5 |> hof(f: lambda(x)
    // need(n: x) …)`）の本体が、位置 0 の `Arg` のスロットを引けるようにするためで
    // ある（Lean の `E_CallDirect` の `bindParams Γ as`）。
    // 積むのは引数を型付ける間だけで、呼び出しの後は外す（設計書 02-05「Closing call result types」）。
    let inserted_context = ctx.value_context;
    push_inserted_argument(ctx, e.id, &inserted);
    let previous_call_args = if pre_arguments {
        if !evaluate_arguments(
            ctx,
            e,
            &partial_ret,
            &mut args,
            &mut slots,
            None,
            inserted.as_ref(),
        ) {
            ctx.value_context = inserted_context;
            return ITy::Error;
        }
        let entries = args
            .iter()
            .map(|argument| {
                (
                    argument.name.as_ref().map(|(name, _)| name.clone()),
                    argument.ty.clone(),
                )
            })
            .collect();
        std::mem::replace(&mut ctx.scoped_calls.active_call_args, entries)
    } else {
        std::mem::take(&mut ctx.scoped_calls.active_call_args)
    };
    let callee = callee.unwrap_or_else(|| {
        let previous = ctx.active_scope_call.replace(e.id);
        // 呼び出しごとの範囲の具体化は、頭が名前の式のときだけ掛かる。頭の式の
        // 中にある入れ子の呼び出しの引数は、外側の呼び出しの頭ではないので値の
        // 位置として扱う（設計書 01-06「Scoped opaque standard types」）。
        let previous_head = if let Expr::Name(name) = e.callee.as_ref() {
            ctx.active_scope_head.replace(name.id)
        } else {
            ctx.active_scope_head.take()
        };
        let ty = ctx.expr(&e.callee);
        ctx.active_scope_call = previous;
        ctx.active_scope_head = previous_head;
        predicate_callee(ctx, e, ty, insert.is_none() && partial_ret.is_none())
    });
    // 範囲の具体化が要る直接の呼び出しでは、宣言の範囲変数のままの `f.ret` と
    // 部分適用の戻り値を結ばない。範囲は固定引数から決まるので、具体化の後の
    // 期待の結果型と結ぶ（下の `resolve_arguments` の `expected_ret`。
    // 設計書 01-02「Placeholders for partial application」）。
    let range_substituted_call = matches!(
        e.callee.as_ref(),
        Expr::Name(n) if ctx.decls.reference(n.id).is_some_and(|binding| user_range_signature(ctx, binding))
    );
    let partial = partial_ret.is_some();
    // 部分適用の写しと、生成ラムダの戻り値の結びは、深い呼び出しの再帰の枠を
    // 増やさないよう、`#[inline(never)]` の補助へ出す。
    let preparation = prepare_partial(
        ctx,
        e,
        &callee,
        inserted.is_some(),
        partial_ret.as_ref(),
        range_substituted_call,
    );
    let mapped = preparation.mapped;
    let unmappable = preparation.unmappable;
    let expected_function = function_signature(ctx, &callee);
    let signature_refinement_free = expected_function
        .as_ref()
        .is_some_and(signature_is_refinement_free);
    if let Some(argument) = inserted.as_mut()
        && let Some(value) = insert
        && inserted_gate
    {
        let parameter = expected_function
            .as_ref()
            .and_then(|function| function.params.first());
        argument.candidate = super::refine_value::value_candidate_for(ctx, value, parameter);
    }
    if !pre_arguments
        && !evaluate_arguments(
            ctx,
            e,
            &partial_ret,
            &mut args,
            &mut slots,
            expected_function.as_ref(),
            inserted.as_ref(),
        )
    {
        ctx.value_context = inserted_context;
        return ITy::Error;
    }
    ctx.value_context = inserted_context;
    ctx.scoped_calls.active_call_args = previous_call_args;
    if unmappable {
        return ITy::Error;
    }
    let ret = match &mapped {
        Some((_, ret)) => ret.clone(),
        None => partial_ret.unwrap_or_else(|| ctx.fresh_ty()),
    };
    let effect = ctx.fresh_effect();
    let call_value_help = partial
        || inserted.is_some()
        || !matches!(e.callee.as_ref(), Expr::Name(n)
        if ctx.decls.reference(n.id).is_some_and(|id| {
            !matches!(
                ctx.decls.resolved.bindings.get(id).map(|b| &b.kind),
                Some(BindingKind::Local(_))
            )
        }));
    let mut effect_reason = reason(e.span, ReasonKind::CallEffect);
    effect_reason.call_value_help = call_value_help
        && expected_function
            .as_ref()
            .is_some_and(|f| f.effect.failures.iter().any(ret_needs_arg_slots));
    ctx.add(Constraint::EffSub {
        relation: if partial {
            crate::typeck::infer::EffectRelation::Structural
        } else {
            crate::typeck::infer::EffectRelation::Cover
        },
        sub: effect.clone(),
        sup: ctx.effect.clone(),
        reason: effect_reason,
    });
    let partial_signature = partial.then(|| {
        let latent = ctx.effect.clone();
        ctx.lambda_effects.insert(e.id, latent.clone());
        IFnTy {
            contract: ctx.solver.fresh_contract(),
            params: mapped
                .as_ref()
                .map_or_else(|| slots.clone(), |(params, _)| params.clone()),
            ret: ret.clone(),
            effect: latent,
        }
    });
    let (partial_output, output) = call_output(
        ctx,
        partial && mapped.is_none() && !range_substituted_call,
        partial_signature.as_ref(),
        &ret,
        e.span,
    );
    let direct_ctor = matches!(e.callee.as_ref(), Expr::Name(n) if ctx.decls.resolved.binding_of_ref(n.id).is_some_and(|b| matches!(b.kind, BindingKind::Ctor { .. })));
    // 署名が篩も依存も持たず、引数の型が確定して篩を持たないなら、この呼び出しの
    // 篩の検査だけのための仕組み（義務・スロットの関係・値の文脈・結果の待ち）を
    // 作らない。型変数が残る引数や、署名に篩・依存がある呼び出しは従来どおり作る。
    let refinement_free = signature_refinement_free
        && !partial
        && inserted.is_none()
        && !direct_ctor
        && !range_substituted_call
        && matches!(&callee, ITy::Fn(_))
        && args.iter().all(|argument| {
            !ctx.solver.unresolved_type(&argument.ty)
                && !ctx.solver.contains_error(&argument.ty)
                && !ctx.solver.may_gain_refinement(&argument.ty)
                // 局所や構成子の値は、スロットの関係 `R(a, t)` を義務の出どころに
                // 置く（値を読む義務がその関係を使う）。関係を作る呼び出しは、
                // 署名に篩が無くても従来どおり義務を作る。
                && !candidate_keeps_relation(argument.candidate.as_ref())
        });
    let positional_params = (args.iter().all(|a| a.name.is_none())
        && inserted.is_none()
        && partial_signature.is_none())
    .then(|| (0..args.len()).map(|_| ctx.fresh_ty()).collect());
    let declaration_span = if let Expr::Name(n) = e.callee.as_ref() {
        ctx.decls.resolved.binding_of_ref(n.id).and_then(|b| b.span)
    } else {
        None
    };
    let value_slots = partial_signature.is_none() && !refinement_free;
    let call = PendingCall {
        node: e.id,
        span: e.span,
        callee_span: e.callee.span(),
        declaration_span,
        value_signature: match &callee {
            ITy::Fn(_) => None,
            ITy::Var(_) => match ctx.solver.source_signature(&callee) {
                ITy::Fn(f) => Some(f),
                // 値の署名は基の型で決まる。
                ITy::Refined(rf) => match &rf.base {
                    ITy::Fn(f) => Some(f.clone()),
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
            },
            // 篩型の基が関数型なら既知の署名として扱い、基が変数なら値の形を引く。
            ITy::Refined(rf) => match &rf.base {
                ITy::Fn(_) => None,
                ITy::Var(_) => match ctx.solver.value_shape(&rf.base) {
                    ITy::Fn(f) => Some(f),
                    ITy::Var(_)
                    | ITy::Con(..)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error
                    | ITy::Refined(_) => None,
                },
                ITy::Con(..)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => None,
            },
            ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => None,
        },
        callee,
        ret,
        effect,
        args,
        direct_ctor,
        direct_callee: if let Expr::Name(n) = e.callee.as_ref()
            && inserted.is_none()
            && !partial
        {
            ctx.decls.reference(n.id).filter(|id| {
                ctx.decls.resolved.bindings.get(*id).is_some_and(|b| {
                    matches!(
                        b.kind,
                        BindingKind::Fn | BindingKind::BuiltinFn(_) | BindingKind::ImplFn { .. }
                    )
                })
            })
        } else {
            None
        },
        inserted,
        partial_signature,
        partial_output,
        partial_mapped: mapped.is_some(),
        call_value_help,
        positional_params,
        parameter_spans: declaration_params(ctx, &e.callee),
        range_callee: bare_callee_binding(ctx, &e.callee),
        callee_node: if let Expr::Name(name) = e.callee.as_ref() {
            Some(name.id)
        } else {
            None
        },
        range_info: range_call_info(ctx, e),
        user_ranges: if let Expr::Name(name) = e.callee.as_ref() {
            ctx.decls.reference(name.id).and_then(|binding| {
                user_range_signature(ctx, binding).then(|| {
                    ctx.decls
                        .out
                        .range_signatures
                        .get(binding)
                        .map(|signature| signature.range_count())
                        .unwrap_or(0)
                })
            })
        } else {
            None
        },
        value_ctx: ctx.value_context,
        value_slots,
        refinement_free,
    };
    // 対応が確定した位置指定はその場で同じ検査へ渡し、戻り値や剛な型の
    // 制約の生成順を保つ（設計書 02-05「Constraint generation」「Constraint solving」）。
    if call.args.iter().all(|a| a.name.is_none())
        && ready(&ctx.solver, &call)
        && !call
            .range_callee
            .is_some_and(|binding| user_range_signature(ctx, binding))
    {
        // 篩を持ちうる結果は、期待型の位置の流れをこの解決の後へ回す。結果型に
        // 篩の無い呼び出しは待たせない（範囲の拡大など、解決の前に注釈の型を
        // 結果の変数へ結ぶ必要がある形）。
        let refined_result = if call.result_may_be_refined() {
            call.result_var()
        } else {
            None
        };
        resolve_eager(ctx, call);
        if let Some(variable) = refined_result {
            ctx.eager_refined_results.insert(variable.0);
        }
    } else {
        ctx.solver.pending_result(&call.ret);
        ctx.named_calls.push(call);
    }
    output
}

// 位置指定の呼び出しは注釈の前に PendingCall を消費する。型引数を通じた
// 結果の外形を別に残し、生成順と本来の制約を保つ（02-05「Constraint generation」）。
#[inline(never)]
fn resolve_eager(ctx: &mut Body<'_, '_>, call: PendingCall) {
    let annotation = super::generate::decides_refinements_in(ctx)
        .then(|| call.result_var().zip(ctx.call_annotation_result(&call)))
        .flatten();
    let mut solver = std::mem::take(&mut ctx.solver);
    let constraints = resolve(ctx, &mut solver, call);
    ctx.solver = solver;
    for constraint in constraints {
        ctx.add(constraint);
    }
    if let Some((var, (signature, result))) = annotation {
        let source = ctx.solver.source_signature(&ITy::Var(var));
        let results = ctx.annotation_results.get_or_insert_with(Default::default);
        if source != result {
            results.push((source, result.clone()));
        }
        if signature != result {
            results.push((signature, result));
        }
    }
}

/// 対応の誤りから不足と型不一致を派生させない（設計書 02-05「Error reporting and continuing checking」）。
pub(super) fn resolve(
    ctx: &mut Body<'_, '_>,
    solver: &mut Solver,
    call: PendingCall,
) -> Vec<Constraint> {
    let ret = call.ret.clone();
    let slots = call
        .partial_signature
        .as_ref()
        .map(|f| f.params.clone())
        .unwrap_or_default();
    let span = call.span;
    let inherited_cause = solver.diagnosed_cause(&call.callee);
    let constraints = resolve_arguments(ctx, solver, call);
    if constraints.is_empty() {
        // 呼び出しの範囲に一次位置が収まる最後の誤りを原因にする。
        // 引数内の誤りも含むが、回復させるのは未確定な結果と穴の型だけである。
        let cause = inherited_cause.or_else(|| {
            ctx.diagnostics
                .iter()
                .rev()
                .filter(|d| d.is_error())
                .find_map(|d| {
                    let primary = d.primary.as_ref()?.span;
                    (primary.file == span.file
                        && primary.start >= span.start
                        && primary.end <= span.end)
                        .then_some(primary)
                })
        });
        // 対応の誤りから型の曖昧さを派生させない（設計書 02-05「Error reporting and continuing checking」）。
        for ty in std::iter::once(&ret).chain(&slots) {
            if let Some(cause) = cause {
                solver.diagnose_result(ty, cause);
            }
            let _recovered = solver.equal(ty, &ITy::Error, &reason(span, ReasonKind::Call));
        }
    }
    solver.resolved_result(&ret);
    solver.refresh_diagnosed();
    constraints
}

// 直接の頭の呼び出しの引数を、値の引数と値でない引数に分ける（Lean の
// Exprs.argPlan。値は Expr.valueOf? の成功の範囲）。値の引数は元の Γ の項を宣言の
// 位置へ置き、値でない引数の位置は None のまま返す。None の位置は呼び出し側が
// その引数のスロットへ写すので、値でない引数だけを書いた順に一度ずつ評価して
// 束縛し、元の値と束縛を宣言順に並べて依存列を具体化する形になる（設計書 01-12
// 「Calls」、Lean の E_CallDirect・E_CallDirectValues・E_CallExternal・
// E_CallExternalValues の argValues）。実行時の評価順は脱糖の記述順のままであり、
// 値でない引数を宣言順へ並べ替えない。値の引数が一つも無い呼び出しは、全ての
// 引数をスロットへ束縛する既存の経路と同じなので None を返す。
// 直接の頭の判定は `is_direct_value_callee` に一か所で書く（Lean の directCallee）。
// 辞書は公開の引数の位置に現れないので、位置の表は公開の引数だけを並べる
// （Lean が DictEv.toValList を前に置き、位置の表を公開の引数へ当てる形と同じ）。
// 範囲の具体化・許容・被覆と、値でない引数の義務・結果の閉じ方は、この関数の外の
// 既存の検査がそのまま行う。
#[inline(never)]
fn direct_value_terms(
    ctx: &Body<'_, '_>,
    solver: &Solver,
    call: &PendingCall,
    positions: &[u32],
    parameters: &[ITy],
) -> Option<Vec<Option<Term>>> {
    let arity = parameters.len();
    if call.inserted.is_some() || call.partial_signature.is_some() || call.direct_ctor {
        return None;
    }
    if !is_direct_value_callee(ctx, call.range_callee) {
        return None;
    }
    if call.args.len() != arity || positions.len() != arity {
        return None;
    }
    let mut terms = vec![None; arity];
    // 位置の重複・欠けは対応の検査が先に断る。ここで見つけたら既存の経路へ戻し、
    // 全ての引数をスロットで検査する。
    let mut filled = vec![false; arity];
    for (argument, position) in call.args.iter().zip(positions) {
        if argument.hole {
            return None;
        }
        let index = usize::try_from(*position).ok()?;
        let seen = filled.get_mut(index)?;
        if *seen {
            return None;
        }
        *seen = true;
        // 値の項を作れない引数（値の式でない、または確定した型の幅に収まらない）は
        // 値でない引数としてスロットへ残す。スロットの経路は通常の義務と結果の
        // 閉じ方を保つので、篩の検査を落とさない。
        if let Some(term) = argument.candidate.as_ref().and_then(|candidate| {
            super::refine_value::value_term(
                candidate,
                &solver.finalize(
                    if matches!(
                        candidate,
                        super::refine_value::ValueCandidate::ArgumentList(_)
                    ) {
                        parameters.get(index)?
                    } else {
                        &argument.ty
                    },
                    ctx.decls.resolved,
                ),
            )
        }) && let Some(slot) = terms.get_mut(index)
        {
            *slot = Some(term);
        }
    }
    (filled.iter().all(|seen| *seen) && terms.iter().any(Option::is_some)).then_some(terms)
}

// 期待型を具体化する大きな局所を、再帰する生成の経路から分ける
// （AGENTS.md「再帰の深さ」）。
#[inline(never)]
fn instantiated_argument_parameters(
    ctx: &Body<'_, '_>,
    solver: &Solver,
    call: &PendingCall,
    positions: &[u32],
    function: &IFnTy,
    direct_values: Option<&[Option<Term>]>,
) -> Vec<ITy> {
    if let Some(terms) = direct_values {
        return function
            .params
            .iter()
            .enumerate()
            .map(|(index, param)| bind_parameter_terms(call.node, index, param, terms))
            .collect();
    }
    if !function.params.iter().any(ret_needs_arg_slots) {
        return function
            .params
            .iter()
            .enumerate()
            .map(|(index, param)| bind_parameter(call.node, index, param))
            .collect();
    }
    let mut value_terms = vec![None; function.params.len()];
    for (argument, position) in call
        .args
        .iter()
        .zip(positions)
        .map(|(a, p)| (a, *p))
        .chain(call.inserted.iter().map(|a| (a, 0)))
    {
        if let Some(candidate) = &argument.candidate
            && let Ok(position) = usize::try_from(position)
            && let Some(slot) = value_terms.get_mut(position)
        {
            *slot = super::refine_value::value_term(
                candidate,
                &solver.finalize(&argument.ty, ctx.decls.resolved),
            );
        }
    }
    // 型引数を具体化する式は、外の Γ で形成した期待型を受け取る。
    // 通常の値の義務はスロットの文脈に残し、値の関係 R と合わせて検査する。
    let instantiations = ctx
        .type_args
        .iter()
        .filter(|(_, (args, _))| !args.is_empty())
        .filter_map(|(node, _)| ctx.expr_spans.get(&node))
        .collect::<Vec<_>>();
    let closed_positions = call
        .args
        .iter()
        .zip(positions)
        .map(|(argument, position)| (argument, *position))
        .chain(call.inserted.iter().map(|argument| (argument, 0)))
        .filter(|(argument, _)| {
            instantiations.iter().any(|span| {
                let outer = argument.reason.span;
                outer.file == span.file && outer.start <= span.start && span.end <= outer.end
            })
        })
        .map(|(_, position)| position)
        .collect::<BTreeSet<_>>();
    function
        .params
        .iter()
        .enumerate()
        .map(|(index, param)| {
            if u32::try_from(index)
                .ok()
                .is_some_and(|i| closed_positions.contains(&i))
            {
                bind_parameter_terms(call.node, index, param, &value_terms)
            } else {
                bind_parameter(call.node, index, param)
            }
        })
        .collect()
}

/// 結果が関数値なら、その契約へ外側の値の引数を代入する。
#[inline(never)]
fn instantiated_function_result(
    ctx: &Body<'_, '_>,
    solver: &Solver,
    call: &PendingCall,
    positions: &[u32],
    function: &IFnTy,
    direct_values: Option<&[Option<Term>]>,
) -> ITy {
    if let Some(terms) = direct_values {
        // 直接呼び出しの値の引数は、逆変の位置も元の Γ の値で具体化できる。
        // 値でない引数はスロットのまま残り、第三相の閉じ方が束縛した値だけを
        // 閉じる（Lean の closeCallResult が評価した k 個だけを閉じる形）。
        // 関数型の内側の束縛は bind_ity_values が持ち上げる。
        return bind_parameter_terms(call.node, function.params.len(), &function.ret, terms);
    }
    // 通常の結果の閉じ方は第三相に残す。関数値の契約は、その結果を呼ぶと
    // 別の呼び出しの型引数にもなるので、先に外のΓで形成できる型へ写す
    // （設計書 02-05「Closing call result types」、Lean の bindValueTel）。
    let result = solver.zonk(&function.ret);
    let admissible = ctx.expected_calls.contains(&call.node)
        && matches!(&result, ITy::Fn(inner)
            if !inner.params.iter().any(ret_needs_arg_slots)
                && !inner.effect.failures.iter().any(ret_needs_arg_slots));
    // 推論の位置と逆変・不変の契約のスロットは、既存の第三相で検査する。
    // 先に置換して、その位置の受理の条件を回避しない。
    if !admissible {
        return bind_result(call.node, function.params.len(), &function.ret);
    }
    let mut terms = vec![None; function.params.len()];
    for (argument, position) in call
        .args
        .iter()
        .zip(positions)
        .map(|(argument, position)| (argument, *position))
        .chain(call.inserted.iter().map(|argument| (argument, 0)))
    {
        if let Some(candidate) = &argument.candidate
            && let Ok(position) = usize::try_from(position)
            && let Some(slot) = terms.get_mut(position)
        {
            *slot = super::refine_value::value_term(
                candidate,
                &solver.finalize(&argument.ty, ctx.decls.resolved),
            );
        }
    }
    bind_parameter_terms(call.node, function.params.len(), &function.ret, &terms)
}

fn resolve_arguments(
    ctx: &mut Body<'_, '_>,
    solver: &mut Solver,
    call: PendingCall,
) -> Vec<Constraint> {
    let refinement_free = call.refinement_free;
    if matches!(solver.zonk(&call.callee), ITy::Error) {
        return vec![];
    }
    if call.direct_ctor
        && let Some((_, span)) = call.args.iter().find_map(|a| a.name.as_ref())
    {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0456)
                .primary(*span)
                .help("bind")
                .build(),
        );
        return vec![];
    }
    let callee = solver.zonk(&call.callee);
    let ITy::Fn(f) = callee else {
        let code = if matches!(callee, ITy::Var(_)) {
            DiagCode::E0455
        } else {
            DiagCode::E0403
        };
        let mut d = DiagBuilder::new(code).primary(
            if code == DiagCode::E0403 && call.args.iter().all(|a| a.name.is_none()) {
                call.span
            } else {
                call.callee_span
            },
        );
        if code == DiagCode::E0403 {
            d = d.arg("found", ctx.show_type_with(solver, &callee));
        } else {
            d = d.help(call.inference_help());
        }
        ctx.diagnostic(d.build());
        return vec![];
    };
    let IContract::Known(names) = solver.resolve_contract(&f.contract) else {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0455)
                .primary(call.callee_span)
                .help(call.inference_help())
                .build(),
        );
        return vec![];
    };
    if names.len() != f.params.len() || !has_unique_names(&names) {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0455)
                .primary(call.callee_span)
                .help(call.inference_help())
                .build(),
        );
        return vec![];
    }
    if let Some(first) = call.args.first()
        && let Some(changed) = call
            .args
            .iter()
            .find(|a| a.name.is_some() != first.name.is_some())
    {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0450)
                .primary(
                    changed
                        .name
                        .as_ref()
                        .map_or(changed.reason.span, |(_, s)| *s),
                )
                .secondary(
                    first.name.as_ref().map_or(first.reason.span, |(_, s)| *s),
                    "first",
                )
                .build(),
        );
        return vec![];
    }
    let positional = call.args.first().is_some_and(|a| a.name.is_none());
    let supplied = call
        .args
        .len()
        .saturating_add(usize::from(call.inserted.is_some()));
    if positional && !call.direct_ctor && names.len() > 1 {
        let mut diagnostic = DiagBuilder::new(DiagCode::E0449)
            .arg("names", super::text::parameter_names(&names))
            .primary(call.args.first().map_or(call.span, |a| a.reason.span))
            .note("available");
        if supplied == names.len() && call.args.iter().all(|a| !a.hole) {
            let offset = usize::from(call.inserted.is_some());
            let edits = call
                .args
                .iter()
                .zip(names.iter().skip(offset))
                .map(|(arg, name)| {
                    let mut span = arg.reason.span;
                    span.end = span.start;
                    Edit {
                        span,
                        replacement: format!("{name}: "),
                    }
                })
                .collect();
            diagnostic = diagnostic.help_edits("named", edits);
        }
        ctx.diagnostic(diagnostic.build());
        return vec![];
    }
    if (positional || call.args.is_empty()) && supplied != names.len() {
        let mut diagnostic = DiagBuilder::new(DiagCode::E0402)
            .arg("expected", names.len().to_string())
            .arg("found", supplied.to_string())
            .primary(call.span);
        if let Some(span) = call.declaration_span {
            diagnostic = diagnostic.secondary(span, "declared");
        }
        ctx.diagnostic(diagnostic.build());
        return vec![];
    }
    // 引数の数は小さいことが多い。数が少ないときは集合を作らず、呼び出しごとの
    // Vec の確保をしない。
    let mut occupied_buf = [None; 4];
    let mut occupied_vec;
    let occupied: &mut [Option<Span>] = if let Some(slice) = occupied_buf.get_mut(..names.len()) {
        slice
    } else {
        occupied_vec = vec![None; names.len()];
        &mut occupied_vec
    };
    if let Some(inserted) = &call.inserted
        && let Some(slot) = occupied.first_mut()
    {
        *slot = Some(inserted.reason.span);
    }
    let unknown_count = call
        .args
        .iter()
        .filter(|argument| {
            argument
                .name
                .as_ref()
                .is_some_and(|(name, _)| !names.iter().any(|known| known == name))
        })
        .count();
    let mut supplied_names = vec![false; names.len()];
    if call.inserted.is_some()
        && let Some(first) = supplied_names.first_mut()
    {
        *first = true;
    }
    for argument in &call.args {
        if let Some((name, _)) = &argument.name
            && let Some(index) = names.iter().position(|known| known == name)
            && let Some(slot) = supplied_names.get_mut(index)
        {
            *slot = true;
        }
    }
    let missing_count = supplied_names.iter().filter(|supplied| !**supplied).count();
    let rename_target = (unknown_count == 1 && missing_count == 1)
        .then(|| {
            supplied_names
                .iter()
                .position(|supplied| !*supplied)
                .and_then(|index| names.get(index).map(|name| name.as_str()))
        })
        .flatten();
    let mut positions = Vec::with_capacity(call.args.len());
    let mut invalid = false;
    for (source, a) in call.args.iter().enumerate() {
        let Some((name, span)) = &a.name else {
            positions.push(
                u32::try_from(source)
                    .unwrap_or(u32::MAX)
                    .saturating_add(u32::from(call.inserted.is_some())),
            );
            if let Some(slot) =
                occupied.get_mut(source.saturating_add(usize::from(call.inserted.is_some())))
            {
                *slot = Some(a.reason.span);
            }
            continue;
        };
        let Some(i) = names.iter().position(|n| n == name) else {
            let mut diagnostic = DiagBuilder::new(DiagCode::E0451)
                .arg("name", name)
                .arg("names", super::text::parameter_names(&names))
                .primary(*span)
                .note("available");
            if let Some(target) = rename_target {
                diagnostic = diagnostic.arg("suggested", target).help_edits(
                    "rename",
                    vec![Edit {
                        span: *span,
                        replacement: target.to_string(),
                    }],
                );
            }
            ctx.diagnostic(diagnostic.build());
            invalid = true;
            continue;
        };
        if let Some(first) = occupied.get(i).copied().flatten() {
            ctx.diagnostic(
                DiagBuilder::new(DiagCode::E0452)
                    .arg("name", name)
                    .primary(*span)
                    .secondary(first, "first")
                    .build(),
            );
            invalid = true;
        } else if let Some(slot) = occupied.get_mut(i) {
            *slot = Some(*span);
        }
        positions.push(u32::try_from(i).unwrap_or(u32::MAX));
    }
    if invalid {
        return vec![];
    }
    let missing: Vec<_> = names
        .iter()
        .zip(occupied.iter())
        .filter(|(_, slot)| slot.is_none())
        .map(|(n, _)| n.clone())
        .collect();
    if !missing.is_empty() {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0453)
                .arg("names", super::text::parameter_names(&missing))
                .primary(call.span)
                .build(),
        );
        return vec![];
    }
    if let Some(binding) = call.direct_callee
        && let Some(signature) = ctx.decls.out.range_signatures.get(binding).cloned()
        && let crate::types::signature::IoShape::Single { kind, position } = signature.shape
        && let Some(index) = argument_range_index(solver, &call, &positions, position, kind)
    {
        ctx.decls
            .out
            .call_ranges
            .insert(call.node, vec![index.clone()]);
    }
    let Ok(arity) = u32::try_from(names.len()) else {
        return vec![];
    };
    let hole_names: Vec<_> = call
        .args
        .iter()
        .zip(&positions)
        .filter(|(a, _)| a.hole)
        .filter_map(|(_, i)| names.get(usize::try_from(*i).ok()?).cloned())
        .collect();
    // 型変数は呼び出し位置の節の範囲で作ったものを使い、遅延中に範囲を失わない
    // （設計書 02-05「Representation of types and effects」）。
    // 正常な宣言の結果は引数の誤りに依存しない。汎用の型変数だけは
    // 構成子の型引数として値から結果へ伝わる（02-05「Error reporting and continuing checking」）。
    let inferred_signature = if matches!(call.callee, ITy::Var(_)) && call.value_signature.is_none()
    {
        match solver.source_signature(&call.callee) {
            ITy::Fn(function) => Some(function),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        }
    } else {
        None
    };
    let value_signature = match &call.callee {
        ITy::Fn(original) => original.as_ref(),
        // 値の署名は基の型で決まる。
        ITy::Refined(rf) => match &rf.base {
            ITy::Fn(original) => original.as_ref(),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => call
                .value_signature
                .as_deref()
                .or(inferred_signature.as_deref())
                .unwrap_or(&f),
        },
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => call
            .value_signature
            .as_deref()
            .or(inferred_signature.as_deref())
            .unwrap_or(&f),
    };
    let params = call
        .positional_params
        .clone()
        .unwrap_or_else(|| f.params.clone());
    let user_ranges = match user_call_ranges(ctx, &call, &positions, solver) {
        Ok(ranges) => ranges,
        Err(failure) => {
            report_range_failure(ctx, &call, failure);
            return vec![];
        }
    };
    let range_substituted = user_ranges.is_some();
    let concrete = user_ranges
        .as_deref()
        .and_then(|ranges| user_instantiated_function(ctx, &call, ranges));
    if range_substituted && concrete.is_none() {
        ctx.diagnostic(internal_diagnostic(
            "check",
            "user range instantiation failed after the call ranges were accepted",
            None,
            FaultThread::Stage,
        ));
        return vec![];
    }
    let layered_call = solver.has_layer_seed() || call.has_layer_seed();
    let source_function = concrete.as_ref().unwrap_or(if layered_call {
        value_signature
    } else {
        f.as_ref()
    });
    let partial = call.partial_signature.is_some();
    let resolved_partial = if partial && !call.partial_mapped && !range_substituted {
        resolve_partial_telescope(ctx, solver, &call, &positions, &hole_names, source_function)
    } else {
        None
    };
    let partial_mapped = call.partial_mapped || resolved_partial.is_some();
    let partial_params = resolved_partial
        .as_ref()
        .map(|mapped| mapped.params.clone())
        .unwrap_or_else(|| {
            call.partial_signature
                .as_ref()
                .map(|signature| signature.params.clone())
                .unwrap_or_default()
        });
    // 穴の列へ写した部分適用は、結果型を引数のスロットで閉じない。結果は
    // 生成ラムダの引数（穴）を `Bound` で指す依存する型のままにする。
    let result_needs_arg_slots = !partial_mapped && ret_needs_arg_slots(&source_function.ret);
    let projected_signature =
        if layered_call && solver.records_layers() && matches!(call.callee, ITy::Var(_)) {
            let arity = source_function.params.len();
            let mut projected = source_function.clone();
            projected.params = source_function
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| {
                    solver.call_signature_projection(
                        &call.callee,
                        ty,
                        (call.node, call.span),
                        Some(index),
                        arity,
                        &call.ret,
                    )
                })
                .collect();
            projected.ret = solver.call_signature_projection(
                &call.callee,
                &source_function.ret,
                (call.node, call.span),
                None,
                arity,
                &call.ret,
            );
            Some(projected)
        } else {
            None
        };
    let source_function = projected_signature.as_ref().unwrap_or(source_function);
    let direct_values = direct_value_terms(ctx, solver, &call, &positions, &source_function.params);
    let expected_params = instantiated_argument_parameters(
        ctx,
        solver,
        &call,
        &positions,
        source_function,
        direct_values.as_deref(),
    );
    let expected_ret = instantiated_function_result(
        ctx,
        solver,
        &call,
        &positions,
        source_function,
        direct_values.as_deref(),
    );
    // 依存する失敗の型も引数の値の項かスロットへ写す。値の引数から決まる
    // 失敗の型（`uses Failure.Fail[Integer{v | v = n}]` の n など）を、呼び出しの
    // 効果で宣言した型と直接に比べられるようにする。
    let effect_terms = if let Some(terms) = direct_values.as_deref() {
        terms.to_vec()
    } else {
        let mut value_terms = vec![None; source_function.params.len()];
        for (argument, position) in call
            .args
            .iter()
            .zip(&positions)
            .map(|(a, p)| (a, *p))
            .chain(call.inserted.iter().map(|a| (a, 0)))
        {
            if let Some(candidate) = &argument.candidate
                && let Ok(position) = usize::try_from(position)
                && let Some(slot) = value_terms.get_mut(position)
            {
                *slot = super::refine_value::value_term(
                    candidate,
                    &solver.finalize(&argument.ty, ctx.decls.resolved),
                );
            }
        }
        value_terms
    };
    let bound_source_function = {
        let mut function = source_function.clone();
        let mapped_partial_effect = if partial_mapped {
            let mut hole = vec![None; function.params.len()];
            let mut arity = 0usize;
            for (argument, position) in call.args.iter().zip(&positions) {
                if argument.hole
                    && let Some(slot) = usize::try_from(*position)
                        .ok()
                        .and_then(|position| hole.get_mut(position))
                {
                    *slot = Some(arity);
                    arity = arity.saturating_add(1);
                }
            }
            let hole_for_names = hole.clone();
            match (HoleTelescope { hole, arity }).effect(&function.effect, function.params.len()) {
                Ok(effect) => effect,
                Err(unmappable) => {
                    // 固定の引数を読む失敗の型は Lean の部分適用の規則（ValsTel が固定の引数を
                    // 変数へ束縛し、Eff.Covers の失敗の型が一致しない）で受理されない。
                    // 元の Bound の効果へ戻さず E0514 で断る。写せなかった型を示し、引数の
                    // 名前で Bound を表示する。
                    let contract_names: Vec<String> = match solver
                        .resolve_contract(&function.contract)
                    {
                        IContract::Known(names) if names.len() == function.params.len() => names,
                        IContract::Known(_) | IContract::Var(_) => {
                            vec!["_".to_owned(); function.params.len()]
                        }
                    };
                    let bounds: Vec<&str> =
                        contract_names.iter().rev().map(String::as_str).collect();
                    let shown = ctx.show_type_with_bounds(solver, &unmappable, &bounds);
                    let mut bound_params = std::collections::BTreeSet::new();
                    collect_failure_bound_params(
                        &unmappable,
                        function.params.len(),
                        &mut bound_params,
                    );
                    let mut fixed_names: Vec<&str> = bound_params
                        .iter()
                        .filter(|index| hole_for_names.get(**index).copied().flatten().is_none())
                        .filter_map(|index| contract_names.get(*index).map(String::as_str))
                        .collect();
                    if fixed_names.is_empty() {
                        fixed_names = (0..function.params.len())
                            .filter(|index| hole_for_names.get(*index).copied().flatten().is_none())
                            .filter_map(|index| contract_names.get(index).map(String::as_str))
                            .collect();
                    }
                    let fixed = fixed_names.join("`, `");
                    ctx.diagnostic(
                        crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0514)
                            .arg("found", &shown)
                            .arg("fixed", &fixed)
                            .primary(call.span)
                            .note("fixed_argument")
                            .help("call_value")
                            .build_variant("partial_message"),
                    );
                    IEffect {
                        failures: Vec::new(),
                        fixed: function.effect.fixed.clone(),
                        var: function.effect.var,
                    }
                }
            }
        } else if call.direct_callee.is_none() {
            // 関数値の呼び出しは、Lean の `E_Call` が実引数を束縛した変数として
            // 潜在の効果を具体化する。値の項へ畳んだり値のスロットへ写したりせず、
            // 引数をスロットのまま残し、宣言した失敗の型と一致しない形にする
            // （`Eff.Covers` は変数を含む失敗の型を受け入れない）。
            IEffect {
                failures: function
                    .effect
                    .failures
                    .iter()
                    .map(|failure| {
                        if ret_needs_arg_slots(failure) {
                            bind_result(call.node, function.params.len(), failure)
                        } else {
                            failure.clone()
                        }
                    })
                    .collect(),
                fixed: function.effect.fixed.clone(),
                var: function.effect.var,
            }
        } else {
            IEffect {
                failures: function
                    .effect
                    .failures
                    .iter()
                    .map(|failure| {
                        if ret_needs_arg_slots(failure) {
                            bind_parameter_terms(
                                call.node,
                                function.params.len(),
                                failure,
                                &effect_terms,
                            )
                        } else {
                            failure.clone()
                        }
                    })
                    .collect(),
                fixed: function.effect.fixed.clone(),
                var: function.effect.var,
            }
        };
        function.effect = mapped_partial_effect;
        function
    };
    // 篩を持ちうる結果を待つ期待型の位置の流れがあれば、引数の流れより先に結果型の
    // 芯を行き先へ合わせる（Solver::hint_awaiting_destination）。
    solver.hint_awaiting_destination(&call.ret, &expected_ret);
    // 構成子は、期待する結果の型から型引数を先に決める（Lean の `E_ConCall` と
    // `exprAs`）。引数を先に型付けて型引数へ入れると、要素の篩が結果の型引数に
    // 残り、期待型の要素型と食い違う。
    let has_list_argument = call.args.iter().any(|argument| {
        matches!(
            solver.zonk(&argument.ty),
            ITy::Con(
                crate::types::TyCon::Builtin(crate::types::builtin::BuiltinTypeId::LIST),
                _,
                _
            )
        )
    });
    if let Some(destination) = ctx.expected_destinations.get(call.node).cloned()
        && (call.direct_ctor && has_list_argument
            || matches!(call.callee, ITy::Fn(_))
                && !destination.has_refinement()
                && !solver.unresolved_type(&destination))
    {
        solver.layer_destination(expected_ret.clone(), destination);
    }
    if user_ranges.is_none()
        && call
            .direct_callee
            .is_some_and(|binding| user_range_signature(ctx, binding))
    {
        // 入力と結果の期待のどちらからも範囲が決まらない呼び出しは、許容効果から
        // 補わず、既存の範囲の誤りとして断る
        // （設計書 01-06「Scoped opaque standard types」）。
        report_range_failure(ctx, &call, RangeFailure::Undetermined);
        return vec![];
    }
    if user_ranges.is_none()
        && call.direct_callee.is_none()
        && call
            .range_callee
            .is_some_and(|binding| user_range_signature(ctx, binding))
    {
        let effect = call
            .range_callee
            .and_then(|binding| ctx.decls.resolved.bindings.get(binding))
            .map_or_else(
                || super::text::OPERATION.into(),
                |binding| binding.name.clone(),
            );
        // パイプ・部分適用の形でも、範囲を決める材料が無いことを覆われない形と分けて示す。
        ctx.diagnostic(super::text::scope_undetermined_diagnostic(
            &effect,
            call.span,
            super::text::ScopeUndetermined::Call,
        ));
        return vec![];
    }
    let recorded_ret = if let Some(mapped) = &resolved_partial {
        mapped.ret.clone()
    } else if partial_mapped {
        call.ret.clone()
    } else if result_needs_arg_slots || range_substituted {
        expected_ret.clone()
    } else {
        value_signature.ret.clone()
    };
    solver.record_value(&call.ret, &recorded_ret);
    for (arg, position) in call.args.iter().zip(&positions) {
        if let Some(param) = usize::try_from(*position)
            .ok()
            .and_then(|i| expected_params.get(i))
        {
            solver.record_value(param, &arg.ty);
        }
    }
    let mut call_reason = reason(call.span, ReasonKind::Call);
    call_reason.related = call.declaration_span;
    call_reason.call_value_help = call.call_value_help
        && source_function
            .effect
            .failures
            .iter()
            .any(ret_needs_arg_slots);
    // 引数の位置の篩は、引数ごとの流れと義務で扱う。呼び出しの関数型の比較は
    // 引数の形だけで行い、依存する篩の述語どうしをここで構造の等号に掛けない。
    // 結果の型は、呼び出しの結果に篩を残すため、そのまま結ぶ。
    let fn_constraint = if range_substituted {
        // 宣言の範囲は型引数より先に具体化してある。呼出し元の型引数の中に
        // 残る範囲変数を、呼出し先の番号で読み替えない。
        Constraint::Equal {
            expected: erase_parameter_refinements(&ITy::Fn(Box::new(IFnTy {
                contract: f.contract.clone(),
                params: source_function.params.clone(),
                ret: source_function.ret.clone(),
                effect: call.effect.clone(),
            }))),
            found: erase_parameter_refinements(&ITy::Fn(Box::new(bound_source_function.clone()))),
            reason: call_reason,
        }
    } else if partial_mapped {
        // 部分適用の結果型は穴の `Bound` を指す。宣言の引数の数と穴の数が違うので、
        // 宣言の結果型とそのまま等しくしない。関数の形（引数の芯・結果の芯・効果）だけを
        // 比べ、結果の篩は関数型にそのまま残す（Lean の `E_PartialCallDirectDep`）。
        Constraint::Equal {
            expected: erase_parameter_refinements(&ITy::Fn(Box::new(IFnTy {
                contract: f.contract.clone(),
                params: source_function.params.iter().map(strip_refined).collect(),
                ret: strip_refined(&call.ret),
                effect: call.effect,
            }))),
            found: erase_parameter_refinements(&strip_function(&ITy::Fn(Box::new(
                bound_source_function.clone(),
            )))),
            reason: call_reason,
        }
    } else if result_needs_arg_slots {
        Constraint::Equal {
            expected: erase_parameter_refinements(&ITy::Fn(Box::new(IFnTy {
                contract: f.contract.clone(),
                params: source_function.params.iter().map(strip_refined).collect(),
                ret: strip_refined(&source_function.ret),
                effect: call.effect,
            }))),
            // 呼ぶ値が変数のときは解いた後の関数の形で篩を落とす。解く前の変数の
            // ままでは、篩を落とした形と変数の値が食い違う。
            found: erase_parameter_refinements(&strip_function(&ITy::Fn(Box::new(
                bound_source_function.clone(),
            )))),
            reason: call_reason,
        }
    } else {
        Constraint::Equal {
            expected: erase_parameter_refinements(&ITy::Fn(Box::new(IFnTy {
                contract: f.contract.clone(),
                params,
                ret: call.ret.clone(),
                effect: call.effect,
            }))),
            found: erase_parameter_refinements(&ITy::Fn(Box::new(bound_source_function.clone()))),
            reason: call_reason,
        }
    };
    if layered_call && solver.records_layers() && !refinement_free {
        solver.layer_state().call_shapes.insert(call.span);
    }
    let mut constraints = vec![fn_constraint];
    if let Some(mapped) = &resolved_partial {
        if let Some(output) = &call.partial_output
            && let Some(whole) = &mapped.output
        {
            // 関数型全体の射影に結び、穴の束縛を持つ位置のまま層を保持する。
            constraints.push(Constraint::Equal {
                expected: whole.clone(),
                found: output.as_ref().clone(),
                reason: reason(call.span, ReasonKind::CallArg { index: 0 }),
            });
        }
        constraints.push(Constraint::Equal {
            expected: mapped.ret.clone(),
            found: call.ret.clone(),
            reason: reason(call.span, ReasonKind::CallArg { index: 0 }),
        });
    }
    // 現在の芯に依存が無くても、CallSignature の射影や型引数の解決で後から
    // 引数のスロットを読む層を得る。篩なしと確定した呼び出し以外は候補を残し、
    // 書き戻した後に実際の参照を判定する（設計書 02-05「Constraint solving」）。
    // 部分適用自身の結果は穴の Bound を保ち、通常の呼び出しだけを閉じる。
    let open_result = (!partial_mapped && !refinement_free).then(|| expected_ret.clone());
    if result_needs_arg_slots
        || range_substituted
        || (layered_call && !partial_mapped && !refinement_free)
    {
        constraints.push(Constraint::Equal {
            expected: expected_ret,
            found: call.ret.clone(),
            reason: {
                let mut result_reason = reason(call.span, ReasonKind::CallArg { index: 0 });
                result_reason.priority = Priority::Declared;
                result_reason
            },
        });
    }
    if let Some(signature) = call.partial_signature {
        let mut expected = signature.clone();
        expected.contract = IContract::Known(hole_names.clone());
        constraints.push(Constraint::Equal {
            expected: ITy::Fn(Box::new(expected)),
            found: ITy::Fn(Box::new(signature)),
            reason: reason(call.span, ReasonKind::Call),
        });
    }
    let node = call.node;
    let value_ctx = call.value_ctx;
    let value_slots = call.value_slots;
    let inserted_first = call.inserted.is_some();
    let mut arguments: Vec<_> = call
        .args
        .into_iter()
        .zip(positions.iter().copied())
        .collect();
    if let Some(a) = call.inserted {
        arguments.insert(0, (a, 0));
    }
    let hole_positions: Vec<_> = arguments
        .iter()
        .filter_map(|(arg, position)| arg.hole.then_some(*position))
        .collect();
    let hole_sources: Vec<_> = resolved_partial
        .map(|mapped| mapped.sources)
        .unwrap_or_else(|| {
            partial_params
                .iter()
                .enumerate()
                .map(|(hole, ty)| {
                    let images = hole_positions
                        .iter()
                        .take(hole)
                        .rev()
                        .map(|position| {
                            Some(Term::Var(TermVar::ArgSlot {
                                call: node,
                                index: *position,
                            }))
                        })
                        .collect();
                    bind_ity_values(
                        ty,
                        &ValueEnv {
                            images,
                            shift_rest: 0,
                        },
                    )
                })
                .collect()
        });
    // 引数の義務の文脈は、全ての引数を書いた順に積んだ一つの文脈である（Lean の
    // `ValsTel` が `bindParams Γ as` の下で各引数の値を型付ける形）。後の引数の
    // 義務を前の引数の文脈だけで作ると、前の引数の型が後の引数の `ArgSlot` を
    // 参照するときに文脈が欠ける（設計書 01-12「Calls」）。
    let saved_context = ctx.value_context;
    let user_module = super::generate::decides_refinements_in(ctx);
    if user_module {
        ctx.value_context = value_ctx;
    }
    // 署名の位置ごとの、値の式の引数の候補。結果型を閉じるときに、スロットの
    // 値の項を作る（Lean の `Sequence.terms`、設計書 02-05「Closing call result types」）。
    // 関係の型を作らない呼び出しでは、スロットの値の候補を持たない。
    let mut candidates: Vec<Option<super::refine_value::ValueCandidate>> = if refinement_free {
        Vec::new()
    } else {
        vec![None; names.len()]
    };
    for (a, position) in &arguments {
        let valid = usize::try_from(*position)
            .ok()
            .is_some_and(|i| expected_params.get(i).is_some());
        if valid && user_module && ctx.value_context.is_some() && !refinement_free {
            ctx.push_value_context(ValueCtxEntry::Arg {
                call: node,
                index: *position,
                ty: if partial_mapped && a.hole {
                    hole_positions
                        .iter()
                        .position(|p| p == position)
                        .and_then(|i| hole_sources.get(i))
                        .cloned()
                        .unwrap_or_else(|| a.ty.clone())
                } else {
                    a.ty.clone()
                },
            });
        }
        if valid
            && !refinement_free
            && let Ok(index) = usize::try_from(*position)
            && let Some(slot) = candidates.get_mut(index)
        {
            // 結果型を閉じる候補は、直接の値でない束縛の引数も読む
            // （Lean の `closeValues` の候補の `outerValues?`）。
            *slot = a.candidate.clone().or_else(|| a.bound.clone());
        }
    }
    // 全引数を積んだ後の文脈を呼び出しごとに記録する。結果型や期待型の下の
    // 検査が、同じスロットの文脈を引けるようにする（設計書 02-05「Closing call result types」）。
    let call_context = ctx.value_context;
    if user_module
        && let Some(id) = call_context
        && !refinement_free
    {
        ctx.call_contexts.insert(node, id);
    }
    // 引数のスロットを指す結果型は、呼び出しの解決の後に閉じる。閉じる前の型と
    // 引数の値の候補を、呼び出しのノードごとに残す（設計書 02-05「Closing call result types」）。
    if value_slots
        && user_module
        && !refinement_free
        && let Some(open) = open_result
    {
        ctx.call_results
            .insert(node, super::context::CallResult { open, candidates });
        if let Some(callee) = call.range_callee {
            ctx.refine_call_callees.insert(node, callee);
        }
    }
    let mut hole = 0usize;
    for (mut a, position) in arguments {
        // 穴は部分適用の関数型の引数であり、写した依存する型をその穴へ結ぶ。
        // 値の式の候補は付けず、元の署名への義務は下で別に残す
        // （Lean の `E_PartialCallDirect` の `NamesWF` と `holeTel`）。
        if partial_mapped && a.hole {
            if let Some(mapped) = partial_params.get(hole) {
                constraints.push(Constraint::Equal {
                    expected: mapped.clone(),
                    found: a.ty.clone(),
                    reason: a.reason.clone(),
                });
            }
            // 穴も元の引数の契約へ適合しなければならない。穴の列の型を
            // 元のスロットで表してから義務を残す（Lean の `valTelInfo`）。
            if let Some(source) = hole_sources.get(hole)
                && let Some(param) = usize::try_from(position)
                    .ok()
                    .and_then(|i| expected_params.get(i))
            {
                let (flow, _) = argument_flow(ctx, source.clone(), param.clone(), a.reason.clone());
                constraints.push(flow);
            }
            hole = hole.saturating_add(1);
            continue;
        }
        let Some(i) = usize::try_from(position).ok() else {
            continue;
        };
        let Some(param) = expected_params.get(i) else {
            continue;
        };
        a.reason.kind = ReasonKind::CallArg {
            index: position.saturating_add(1),
        };
        a.reason.related = call.parameter_spans.get(i).copied().flatten();
        // 篩の判定の拒否の注記に、呼ばれる関数と引数の名前を示すための位置を残す。
        // 篩に関わらない呼び出しでは義務を作らないので残さない（設計書 02-10「Diagnostic codes」）。
        if !refinement_free
            && let Some(site) = argument_refine_position(ctx, call.range_callee, &names, i)
        {
            ctx.refine_arg_positions
                .insert((a.reason.span, position.saturating_add(1)), site);
        }
        let from = a.ty.clone();
        // 各引数の義務は全引数の文脈の下で作る。文脈の id は記録から引く。
        if let Some(context) = ctx.call_contexts.get(node).copied() {
            ctx.value_context = Some(context);
        }
        let flow = if refinement_free {
            // 署名にも引数の型にも篩が無いので、流れの型の検査だけを行う。
            (
                Constraint::Flow {
                    from,
                    to: param.clone(),
                    reason: a.reason.clone(),
                },
                None,
            )
        } else if partial {
            // 写像済みの穴は上の腕で関数型の引数になる。範囲付きの呼び出しなど、
            // 写像しない穴には候補が無く、通常の型の義務を残す。固定式だけが
            // 自分の値の項で行き先の篩を確かめる（Lean の HasFixedQ）。
            argument_flow_value(
                ctx,
                from,
                param.clone(),
                a.reason.clone(),
                a.candidate.take(),
            )
        } else if let Some(term) = direct_values
            .as_ref()
            .and_then(|terms| terms.get(i))
            .and_then(Option::as_ref)
        {
            // 依存列の具体化と同じ元の値を義務の自己にする。候補は後の
            // スロットの関係にも残し、構造の流れと既存の義務を保つ。
            argument_flow_value(
                ctx,
                from,
                param.clone(),
                a.reason.clone(),
                Some(super::refine_value::ValueCandidate::Term(term.clone())),
            )
        } else {
            argument_flow(ctx, from, param.clone(), a.reason.clone())
        };
        constraints.push(flow.0);
        // 値の式の引数は、確定した型と値の項から作る関係の型を、スロットの `Arg` の型と
        // 義務の `from` の両方に置き換える（設計書 02-05「Value terms and binding relations」）。
        // 候補が直接の値でなく束縛した値の項のときだけ、その印を残す。照会が
        // スロットを読まないときも関係を前提に残す対象をここで決める。
        let bound = a.candidate.is_none() && a.bound.is_some();
        // 評価する引数は、束縛の関係を作れた呼び出しでのみ「読まなくても残す」
        // 対象になる。その場合に、その引数自身の前条件の照会では自身の節を
        // 残さないための主語の対応も記録する（`finish_slot_values`）。
        if a.evaluated && user_module && !refinement_free {
            ctx.evaluated_slots.push((node, position, flow.1));
        }
        if value_slots
            && let Some(candidate) = a.candidate.take().or_else(|| a.bound.take())
            && let Some(obligation) = flow.1
        {
            ctx.push_slot_value(node, position, candidate, Some(obligation), bound);
        }
    }
    if user_module {
        ctx.value_context = saved_context;
    }
    ctx.call_plans.insert(
        call.node,
        CallPlan {
            direct_callee: call.direct_callee,
            arity,
            source_to_param: positions,
            inserted_first,
            hole_names,
        },
    );
    constraints
}

/// 引数の値を引数の位置へ流す。利用者のモジュールなら、行き先が後に
/// 篩型と決まる場合に備えて義務も積む。義務の要否を解く時点の zonk で
/// 決めない。行き先が既に篩型なら、型の検査は基の型との間で行う。
pub(super) fn argument_flow(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    reason: Reason,
) -> (Constraint, Option<usize>) {
    argument_flow_value(ctx, from, to, reason, None)
}

/// 固定の式の値を義務の自己の項として渡す流れ。部分適用の固定式は、値を新しい
/// 変数へ束縛する位置ではないので関係の型 `R` を作らず、自分の値の項で行き先の
/// 篩を確かめる（Lean の `HasFixedQ` が固定の式を宣言の型へ型付ける形）。
fn argument_flow_value(
    ctx: &mut Body<'_, '_>,
    from: ITy,
    to: ITy,
    reason: Reason,
    candidate: Option<super::refine_value::ValueCandidate>,
) -> (Constraint, Option<usize>) {
    // 型の検査は解く段で篩を消した形にし、篩は義務に回す。ここでは
    // 生成の時点の zonk で行き先を決めず、引数の位置の型をそのまま渡す。
    let mut obligation = None;
    if super::generate::decides_refinements_in(ctx)
        && let Some(context) = ctx.require_value_context()
    {
        let value =
            candidate.and_then(|candidate| super::generate::obligation_value(&from, candidate));
        obligation = Some(ctx.push_refine_flow(RefineObligation {
            ctx: context,
            from: from.clone(),
            to: to.clone(),
            reason: reason.clone(),
            value,
        }));
    }
    (Constraint::Flow { from, to, reason }, obligation)
}

// 専用操作の対象は普通の式として検査しない。Unit の内部スロットはラベル・個数を
// 既存の検査へ渡す印であり、対象の式や局所束縛の型の表には書かない
// （設計書 02-05「Output」「Constraint generation」）。
pub(super) fn builder(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    class: crate::resolve::builders::BuilderClass,
    kind: Option<&super::BuilderKind>,
    op: Option<crate::resolve::builders::BuilderOp>,
    ret: ITy,
) {
    use crate::resolve::builders::{BuilderClass, BuilderOp};
    use crate::syntax::ast::Arg;
    use crate::types::{TyCon, builtin::BuiltinTypeId as B};
    let names = class
        .operations()
        .iter()
        .find(|contract| contract.op == op)
        .map(|contract| {
            contract
                .labels
                .iter()
                .map(|n| (*n).to_owned())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let unit = super::generate::basic(B::UNIT);
    let mut params = if op.is_some() {
        vec![unit.clone()]
    } else {
        vec![]
    };
    let element = match kind {
        Some(super::BuilderKind::List(t)) => super::context::lift(t),
        None if class == BuilderClass::List => ctx.fresh_ty(),
        Some(super::BuilderKind::String | super::BuilderKind::Bytes) | None => unit.clone(),
    };
    match op {
        Some(BuilderOp::Append) => params.push(match class {
            BuilderClass::String => super::generate::basic(B::STRING),
            BuilderClass::List => element,
            BuilderClass::Bytes => super::generate::basic(B::BYTE),
        }),
        Some(BuilderOp::AppendAll) => params.push(match class {
            BuilderClass::String => ITy::Con(
                TyCon::Builtin(B::LIST),
                vec![super::generate::basic(B::STRING)],
                crate::types::builtin::RangeIndex::TOP,
            ),
            BuilderClass::List => ITy::Con(
                TyCon::Builtin(B::LIST),
                vec![element],
                crate::types::builtin::RangeIndex::TOP,
            ),
            BuilderClass::Bytes => super::generate::basic(B::BYTES),
        }),
        None | Some(BuilderOp::Copy | BuilderOp::Length) => {}
    }
    let mut args = Vec::new();
    for (index, arg) in e.args.iter().enumerate() {
        let Some(value) = arg.expr() else { continue };
        let target = op.is_some()
            && match arg {
                Arg::Named(a) => a.name.text == "builder",
                Arg::Expr(_) => index == 0,
                Arg::Placeholder(_) => false,
            };
        let ty = if target {
            unit.clone()
        } else {
            ctx.expr(value)
        };
        args.push(CallArgument {
            ty,
            name: match arg {
                Arg::Named(a) => Some((a.name.text.clone(), a.name.span)),
                Arg::Expr(_) | Arg::Placeholder(_) => None,
            },
            reason: reason(value.span(), ReasonKind::CallArg { index: 0 }),
            hole: false,
            // builder の操作の値は関係の型を作らない（設計書 02-05「Generating refinement obligations」）。
            candidate: None,
            bound: None,
            evaluated: false,
        });
    }
    let effect = super::context::fixed(crate::types::EffectSet::empty());
    let callee = ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(names),
        params,
        ret: ret.clone(),
        effect: effect.clone(),
    }));
    let pending = PendingCall {
        node: e.id,
        span: e.span,
        callee_span: e.callee.span(),
        declaration_span: None,
        value_signature: match &callee {
            ITy::Fn(_) => None,
            ITy::Var(_) => match ctx.solver.source_signature(&callee) {
                ITy::Fn(f) => Some(f),
                // 値の署名は基の型で決まる。
                ITy::Refined(rf) => match &rf.base {
                    ITy::Fn(f) => Some(f.clone()),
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
            },
            // 篩型の基が関数型なら既知の署名として扱い、基が変数なら値の形を引く。
            ITy::Refined(rf) => match &rf.base {
                ITy::Fn(_) => None,
                ITy::Var(_) => match ctx.solver.value_shape(&rf.base) {
                    ITy::Fn(f) => Some(f),
                    ITy::Var(_)
                    | ITy::Con(..)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error
                    | ITy::Refined(_) => None,
                },
                ITy::Con(..)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => None,
            },
            ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => None,
        },
        callee,
        ret,
        effect: effect.clone(),
        args,
        parameter_spans: vec![],
        direct_ctor: false,
        direct_callee: None,
        inserted: None,
        partial_signature: None,
        partial_output: None,
        partial_mapped: false,
        call_value_help: false,
        positional_params: None,
        range_callee: None,
        callee_node: None,
        range_info: None,
        user_ranges: None,
        value_ctx: ctx.value_context,
        // builder の操作は、値を新しい変数へ束縛する位置として関係の型を作らない
        // （設計書 02-05「Generating refinement obligations」）。
        value_slots: false,
        refinement_free: false,
        // builder の操作は結果を待たせない。
    };
    let mut solver = std::mem::take(&mut ctx.solver);
    let constraints = resolve(ctx, &mut solver, pending);
    ctx.solver = solver;
    for constraint in constraints {
        ctx.add(constraint);
    }
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Cover,
        sub: effect,
        sup: ctx.effect.clone(),
        reason: reason(e.span, ReasonKind::CallEffect),
    });
}

/// 引数の位置の篩を消した関数型を返す。結果の型と効果はそのまま残す。
pub(super) fn erase_parameter_refinements(ty: &ITy) -> ITy {
    match ty {
        ITy::Fn(function) => ITy::Fn(Box::new(IFnTy {
            contract: function.contract.clone(),
            params: function
                .params
                .iter()
                .map(|param| {
                    super::generate::erase_refinements(param).unwrap_or_else(|| param.clone())
                })
                .collect(),
            ret: function.ret.clone(),
            effect: function.effect.clone(),
        })),
        ITy::Refined(refined) => match &refined.base {
            ITy::Fn(_) => erase_parameter_refinements(&refined.base),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => ty.clone(),
        },
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => ty.clone(),
    }
}

pub(super) fn strip_function(ty: &ITy) -> ITy {
    match ty {
        ITy::Fn(function) => ITy::Fn(Box::new(IFnTy {
            contract: function.contract.clone(),
            params: function.params.iter().map(strip_refined).collect(),
            ret: strip_refined(&function.ret),
            effect: function.effect.clone(),
        })),
        ITy::Refined(refined) => match &refined.base {
            ITy::Fn(_) => strip_function(&refined.base),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => ty.clone(),
        },
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => ty.clone(),
    }
}

pub(super) fn strip_refined(ty: &ITy) -> ITy {
    match ty {
        ITy::Refined(refined) => refined.base.clone(),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => ty.clone(),
    }
}

/// 未確定の型変数を内側に含むか。引数が `List[?]` のように型変数を内側に持つと、
/// 構成子の型引数がその引数の実際の型（篩を含む）で決まりうる。剛な型パラメータ
/// （`Param`）はこれ以上決まらないので含めない。
fn contains_unresolved_var(ty: &ITy) -> bool {
    match ty {
        ITy::Var(_) => true,
        ITy::Refined(refined) => contains_unresolved_var(&refined.base),
        ITy::Fn(function) => {
            function.params.iter().any(contains_unresolved_var)
                || contains_unresolved_var(&function.ret)
                || function.effect.failures.iter().any(contains_unresolved_var)
        }
        ITy::Con(_, args, _) | ITy::App(_, args) => args.iter().any(contains_unresolved_var),
        ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
    }
}

/// 結果型が型引数（宣言の型パラメータ・未確定の型変数）を含むか。呼び出しの解決で
/// 引数の実際の型（篩を含む）が結果型へ入りうることを、過大近似で見る。
fn ret_may_contain_refinement(ty: &ITy) -> bool {
    match ty {
        ITy::Param(_) | ITy::Var(_) => true,
        ITy::Refined(refined) => ret_may_contain_refinement(&refined.base),
        ITy::Fn(function) => {
            function.params.iter().any(ret_may_contain_refinement)
                || ret_may_contain_refinement(&function.ret)
                || function
                    .effect
                    .failures
                    .iter()
                    .any(ret_may_contain_refinement)
        }
        ITy::Con(_, args, _) | ITy::App(_, args) => args.iter().any(ret_may_contain_refinement),
        ITy::Rigid { .. } | ITy::Error => false,
    }
}

pub(super) fn ret_needs_arg_slots(ty: &ITy) -> bool {
    match ty {
        ITy::Refined(refined) => {
            refined.pred.has_free_value() || ret_needs_arg_slots(&refined.base)
        }
        // 結果型の中の関数型の引数の篩も、呼び出しの引数を読むなら外へ出せない。
        // 引数の位置は逆変であり、閉じるときに層を除くと受理が広がる。結果型の
        // 関数型を、引数の値を指すスロットを持つ型として扱い、閉じる段で判定する。
        ITy::Fn(function) => {
            function.params.iter().any(ret_needs_arg_slots)
                || ret_needs_arg_slots(&function.ret)
                || function.effect.failures.iter().any(ret_needs_arg_slots)
        }
        ITy::Con(_, args, _) | ITy::App(_, args) => args.iter().any(ret_needs_arg_slots),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
    }
}

/// 引数の値の候補が、スロットの関係を義務の出どころに置く形か。型変数の値と
/// 構成子の値は、関係 `R(a, t)` を他の義務が読むので残す。リテラルと値の無い
/// 引数は、行き先の型にも署名にも篩が無ければ関係を使わない。
fn candidate_keeps_relation(candidate: Option<&super::refine_value::ValueCandidate>) -> bool {
    matches!(
        candidate,
        Some(super::refine_value::ValueCandidate::Term(
            crate::types::refine::Term::Var(_)
                | crate::types::refine::Term::DataValue { .. }
                | crate::types::refine::Term::Field(..)
                | crate::types::refine::Term::BytesValue(_)
                | crate::types::refine::Term::TargetValue(_)
        ))
    )
}

/// 引数の名前が重複しないか。名前の数は小さいことが多いので、少ない個数では
/// 集合を作らずに比べる（呼び出しごとの確保を増やさない）。
fn has_unique_names(names: &[String]) -> bool {
    if names.len() > 8 {
        return names.iter().collect::<BTreeSet<_>>().len() == names.len();
    }
    (0..names.len()).all(|index| {
        let Some(name) = names.get(index) else {
            return true;
        };
        !names
            .get(..index)
            .is_some_and(|earlier| earlier.contains(name))
    })
}

/// 関数の署名（引数・結果・失敗型）に篩も依存も無いか。依存は、引数の値を読む
/// 篩（`ArgSlot`）の中にだけ現れるので、篩の有無で判定できる。
fn signature_is_refinement_free(function: &IFnTy) -> bool {
    !function
        .params
        .iter()
        .any(|ty| ty.has_refinement() || contains_unresolved_var(ty))
        && !function.ret.has_refinement()
        && !contains_unresolved_var(&function.ret)
        && !function
            .effect
            .failures
            .iter()
            .any(|ty| ty.has_refinement() || contains_unresolved_var(ty))
}

/// 部分適用の穴の列（Lean の `holeTel`）。
///
/// 宣言の引数の位置を、穴を書いた順の番号へ写す。結果型と穴の型の中の宣言の引数への
/// 参照を、穴の列の `Bound` へ移す。固定した引数への参照は穴の列に無いので、その参照を
/// 含む篩の層を除く（受理を広げない側にだけ働く。設計書 02-05「Closing call result types」）。
/// 失敗の型の中の `Bound(k)`（k ≧ 1、関数の引数を指す）を、引数の位置（0 から）に集める。
fn collect_failure_bound_params(
    ty: &ITy,
    depth: usize,
    out: &mut std::collections::BTreeSet<usize>,
) {
    match ty {
        ITy::Refined(refined) => {
            collect_failure_bound_params(&refined.base, depth, out);
            let mut preds = vec![refined.pred.as_ref()];
            let mut terms = Vec::new();
            while let Some(pred) = preds.pop() {
                match pred {
                    crate::types::refine::Pred::True | crate::types::refine::Pred::False => {}
                    crate::types::refine::Pred::Eq(a, b)
                    | crate::types::refine::Pred::Le(a, b)
                    | crate::types::refine::Pred::Lt(a, b)
                    | crate::types::refine::Pred::ObsEq(_, a, b) => {
                        terms.push(a);
                        terms.push(b);
                    }
                    crate::types::refine::Pred::Compare { left, right, .. } => {
                        terms.push(left);
                        terms.push(right);
                    }
                    crate::types::refine::Pred::FloatClass { value, .. }
                    | crate::types::refine::Pred::DecimalRepresented(value)
                    | crate::types::refine::Pred::CharactersIn { text: value, .. }
                    | crate::types::refine::Pred::Member { value, .. }
                    | crate::types::refine::Pred::ConstructorIs { value, .. } => terms.push(value),
                    crate::types::refine::Pred::And(a, b)
                    | crate::types::refine::Pred::Or(a, b) => {
                        preds.push(a);
                        preds.push(b);
                    }
                    crate::types::refine::Pred::Not(a) => preds.push(a),
                }
            }
            while let Some(term) = terms.pop() {
                collect_failure_bound_params_term(term, depth, out);
            }
        }
        ITy::Con(_, args, _) | ITy::App(_, args) => {
            for arg in args {
                collect_failure_bound_params(arg, depth, out);
            }
        }
        ITy::Fn(function) => {
            for (index, param) in function.params.iter().enumerate() {
                collect_failure_bound_params(param, depth.saturating_add(index), out);
            }
            let inner = depth.saturating_add(function.params.len());
            collect_failure_bound_params(&function.ret, inner, out);
            for failure in &function.effect.failures {
                collect_failure_bound_params(failure, inner, out);
            }
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
    }
}

fn collect_failure_bound_params_term(
    term: &crate::types::refine::Term,
    depth: usize,
    out: &mut std::collections::BTreeSet<usize>,
) {
    use crate::types::refine::Term;
    match term {
        Term::Var(crate::types::refine::TermVar::Bound(index)) => {
            if let Ok(index) = usize::try_from(*index)
                && index >= 1
                && index <= depth
            {
                out.insert(depth.saturating_sub(index));
            }
        }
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
        Term::Field(_, argument)
        | Term::Measure(_, argument)
        | Term::Neg(argument)
        | Term::Scale(_, argument) => collect_failure_bound_params_term(argument, depth, out),
        Term::Add(left, right) => {
            collect_failure_bound_params_term(left, depth, out);
            collect_failure_bound_params_term(right, depth, out);
        }
        Term::ListValue(items) | Term::SetValue(items) => {
            for item in items.iter().flatten() {
                collect_failure_bound_params_term(item, depth, out);
            }
        }
        Term::MapValue { keys, values } => {
            for item in keys.iter().chain(values).flatten() {
                collect_failure_bound_params_term(item, depth, out);
            }
        }
        Term::DataValue { fields, .. } => {
            for item in fields.iter().flatten() {
                collect_failure_bound_params_term(item, depth, out);
            }
        }
        Term::App { arguments, .. } => {
            for item in arguments.iter().flatten() {
                collect_failure_bound_params_term(item, depth, out);
            }
        }
    }
}

#[derive(Clone)]
pub(super) struct HoleTelescope {
    /// 宣言の位置 → 穴を書いた順の番号。
    hole: Vec<Option<usize>>,
    /// 穴の数（部分適用の関数型の引数の数）。
    arity: usize,
}

impl HoleTelescope {
    /// 宣言の `param` 番目の引数の型（`param` 個の束縛の下）を、その穴の深さへ写す。
    fn param(&self, ty: &ITy, param: usize, target: usize) -> ITy {
        self.ty(ty, param, target)
    }

    /// 宣言の結果型（`depth` 個の引数の束縛の下）を、穴の列の下へ写す。
    ///
    /// 頂上の層が固定した引数を読むなら、その層を除く（Lean の `outerType` と
    /// 同じ扱い。頂上は共変なので受理を狭める側）。頂上より内側の層を写せない
    /// ときは `None` を返し、写しを諦める。
    fn result(&self, ty: &ITy, depth: usize) -> Option<ITy> {
        match ty {
            ITy::Refined(refined) => {
                let base = self.result(&refined.base, depth)?;
                match self.predicate(&refined.pred, depth, self.arity) {
                    Some(pred) => Some(ITy::Refined(Box::new(IRefinedTy {
                        base,
                        binder: refined.binder.clone(),
                        pred: crate::types::refine::SharedPred::new(pred),
                    }))),
                    None => Some(base),
                }
            }
            ITy::Con(..)
            | ITy::App(..)
            | ITy::Fn(_)
            | ITy::Var(_)
            | ITy::Param(_)
            | ITy::Rigid { .. }
            | ITy::Error => {
                if self.ty_mappable(ty, depth, self.arity) {
                    Some(self.ty(ty, depth, self.arity))
                } else {
                    None
                }
            }
        }
    }

    /// 潜在エフェクトの失敗の型（`depth` 個の引数の束縛の下）を、穴の列の下へ写す。
    /// `Failure.Fail[T]` の `T` は不変である。頂上の層を落とさず、穴だけを読む型は
    /// 穴の番号へ厳密に写す。固定の引数を読む型は Lean の部分適用が受理しないので
    /// `None` を返し、呼び出し側が E0514 で断る。
    fn effect(&self, effect: &IEffect, depth: usize) -> Result<IEffect, ITy> {
        let mut failures = Vec::with_capacity(effect.failures.len());
        for failure in &effect.failures {
            if !self.ty_mappable(failure, depth, self.arity) {
                return Err(failure.clone());
            }
            failures.push(self.ty(failure, depth, self.arity));
        }
        Ok(IEffect {
            failures,
            fixed: effect.fixed.clone(),
            var: effect.var,
        })
    }

    /// 外側の穴の置換だけを作り、入れ子の束縛では環境を持ち上げる。
    /// `bind_ity_values` と同じ規約に揃え、内側の引数の番号を保存する
    /// （設計書 02-05「Determining refinement layers」、Lean の `Tel.rawBind`）。
    fn ty(&self, ty: &ITy, depth: usize, target: usize) -> ITy {
        let images = (0..depth)
            .rev()
            .map(|param| {
                self.hole
                    .get(param)
                    .copied()
                    .flatten()
                    .filter(|hole| *hole < target)
                    .map(|hole| {
                        Term::Var(TermVar::Bound(
                            u32::try_from(target.saturating_sub(hole).saturating_sub(1))
                                .unwrap_or(u32::MAX),
                        ))
                    })
            })
            .collect();
        bind_ity_values(
            ty,
            &ValueEnv {
                images,
                shift_rest: u32::try_from(target).unwrap_or(u32::MAX),
            },
        )
    }

    /// 述語を穴の列へ写す。写せない参照（固定した引数・まだ現れない穴）を含むなら `None`。
    fn predicate(&self, pred: &Pred, depth: usize, target: usize) -> Option<Pred> {
        if !self.predicate_mappable(pred, depth, target) {
            return None;
        }
        let mut images = Vec::with_capacity(depth.saturating_add(1));
        images.push(Some(Term::Var(TermVar::Bound(0))));
        for index in 1..=depth {
            let param = depth.saturating_sub(index);
            match self.hole.get(param).copied().flatten() {
                Some(hole) if hole < target => images.push(Some(Term::Var(TermVar::Bound(
                    u32::try_from(target.saturating_sub(hole)).unwrap_or(u32::MAX),
                )))),
                _ => images.push(None),
            }
        }
        Some(pred.bind(&ValueEnv {
            images,
            shift_rest: u32::try_from(target.saturating_add(1)).unwrap_or(u32::MAX),
        }))
    }

    /// 述語の全ての `Bound` が穴の列へ写せるか。
    fn predicate_mappable(&self, pred: &Pred, depth: usize, target: usize) -> bool {
        self.predicate_mappable_at(pred, depth, target, 0)
    }

    fn predicate_mappable_at(
        &self,
        pred: &Pred,
        depth: usize,
        target: usize,
        inner: usize,
    ) -> bool {
        let mut preds: Vec<&Pred> = vec![pred];
        let mut terms: Vec<&Term> = Vec::new();
        while let Some(pred) = preds.pop() {
            match pred {
                Pred::True | Pred::False => {}
                Pred::Eq(left, right)
                | Pred::Le(left, right)
                | Pred::Lt(left, right)
                | Pred::ObsEq(_, left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Pred::Compare { left, right, .. } => {
                    terms.push(right);
                    terms.push(left);
                }
                Pred::FloatClass { value, .. }
                | Pred::DecimalRepresented(value)
                | Pred::CharactersIn { text: value, .. }
                | Pred::Member { value, .. }
                | Pred::ConstructorIs { value, .. } => terms.push(value),
                Pred::And(left, right) | Pred::Or(left, right) => {
                    preds.push(right);
                    preds.push(left);
                }
                Pred::Not(argument) => preds.push(argument),
            }
        }
        while let Some(term) = terms.pop() {
            match term {
                Term::Var(TermVar::Bound(index)) => {
                    if *index == 0 {
                        continue;
                    }
                    let Ok(index) = usize::try_from(*index) else {
                        return false;
                    };
                    if index > inner && index.saturating_sub(inner) <= depth {
                        let param = depth.saturating_sub(index.saturating_sub(inner));
                        match self.hole.get(param).copied().flatten() {
                            Some(hole) if hole < target => {}
                            _ => return false,
                        }
                    }
                }
                Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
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
                Term::Field(_, receiver)
                | Term::Measure(_, receiver)
                | Term::Neg(receiver)
                | Term::Scale(_, receiver) => terms.push(receiver),
                Term::Add(left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Term::ListValue(items)
                | Term::SetValue(items)
                | Term::App {
                    arguments: items, ..
                } => push_slot_terms(&mut terms, items),
                Term::MapValue { keys, values } => {
                    push_slot_terms(&mut terms, values);
                    push_slot_terms(&mut terms, keys);
                }
                Term::DataValue { fields, .. } => push_slot_terms(&mut terms, fields),
            }
        }
        true
    }

    /// 型の全ての篩の層を、深さ `depth` から深さ `target` の穴の列へ写せるか。
    /// 一つでも写せない層があれば `false`（層を除いて受理を広げない）。
    fn ty_mappable(&self, ty: &ITy, depth: usize, target: usize) -> bool {
        self.ty_mappable_at(ty, depth, target, 0)
    }

    #[inline(never)]
    fn ty_mappable_at(&self, ty: &ITy, depth: usize, target: usize, inner: usize) -> bool {
        match ty {
            ITy::Refined(refined) => {
                self.predicate_mappable_at(&refined.pred, depth, target, inner)
                    && self.ty_mappable_at(&refined.base, depth, target, inner)
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => args
                .iter()
                .all(|arg| self.ty_mappable_at(arg, depth, target, inner)),
            ITy::Fn(function) => {
                let count = function.params.len();
                function.params.iter().enumerate().all(|(index, param)| {
                    self.ty_mappable_at(param, depth, target, inner.saturating_add(index))
                }) && self.ty_mappable_at(&function.ret, depth, target, inner.saturating_add(count))
                    && function.effect.failures.iter().all(|failure| {
                        self.ty_mappable_at(failure, depth, target, inner.saturating_add(count))
                    })
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => true,
        }
    }

    /// 型の篩が、深さ `depth` の下で宣言の穴の引数を読むか。
    fn ty_reads_hole(&self, ty: &ITy, depth: usize) -> bool {
        self.ty_reads_hole_at(ty, depth, 0)
    }

    #[inline(never)]
    fn ty_reads_hole_at(&self, ty: &ITy, depth: usize, inner: usize) -> bool {
        match ty {
            ITy::Refined(refined) => {
                self.predicate_reads_hole(&refined.pred, depth, inner)
                    || self.ty_reads_hole_at(&refined.base, depth, inner)
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => args
                .iter()
                .any(|arg| self.ty_reads_hole_at(arg, depth, inner)),
            ITy::Fn(function) => {
                let count = function.params.len();
                function.params.iter().enumerate().any(|(index, param)| {
                    self.ty_reads_hole_at(param, depth, inner.saturating_add(index))
                }) || self.ty_reads_hole_at(&function.ret, depth, inner.saturating_add(count))
                    || function.effect.failures.iter().any(|failure| {
                        self.ty_reads_hole_at(failure, depth, inner.saturating_add(count))
                    })
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
        }
    }

    /// 述語の `Bound(k)`（k ≧ 1、k ≦ depth）が指す宣言の引数が穴か。
    fn predicate_reads_hole(&self, pred: &Pred, depth: usize, inner: usize) -> bool {
        let mut preds: Vec<&Pred> = vec![pred];
        let mut terms: Vec<&Term> = Vec::new();
        while let Some(pred) = preds.pop() {
            match pred {
                Pred::True | Pred::False => {}
                Pred::Eq(left, right)
                | Pred::Le(left, right)
                | Pred::Lt(left, right)
                | Pred::ObsEq(_, left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Pred::Compare { left, right, .. } => {
                    terms.push(right);
                    terms.push(left);
                }
                Pred::FloatClass { value, .. }
                | Pred::DecimalRepresented(value)
                | Pred::CharactersIn { text: value, .. }
                | Pred::Member { value, .. }
                | Pred::ConstructorIs { value, .. } => terms.push(value),
                Pred::And(left, right) | Pred::Or(left, right) => {
                    preds.push(right);
                    preds.push(left);
                }
                Pred::Not(argument) => preds.push(argument),
            }
        }
        while let Some(term) = terms.pop() {
            match term {
                Term::Var(TermVar::Bound(index)) => {
                    if *index == 0 {
                        continue;
                    }
                    let Ok(index) = usize::try_from(*index) else {
                        continue;
                    };
                    if index > inner && index.saturating_sub(inner) <= depth {
                        let param = depth.saturating_sub(index.saturating_sub(inner));
                        if self.hole.get(param).copied().flatten().is_some() {
                            return true;
                        }
                    }
                }
                Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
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
                Term::Field(_, receiver)
                | Term::Measure(_, receiver)
                | Term::Neg(receiver)
                | Term::Scale(_, receiver) => terms.push(receiver),
                Term::Add(left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Term::ListValue(items)
                | Term::SetValue(items)
                | Term::App {
                    arguments: items, ..
                } => push_slot_terms(&mut terms, items),
                Term::MapValue { keys, values } => {
                    push_slot_terms(&mut terms, values);
                    push_slot_terms(&mut terms, keys);
                }
                Term::DataValue { fields, .. } => push_slot_terms(&mut terms, fields),
            }
        }
        false
    }
}

/// 位置の並びの項のうち、`Some` のものだけを積み重ねへ移す。
fn push_slot_terms<'a>(terms: &mut Vec<&'a Term>, slots: &'a [Option<Term>]) {
    for term in slots.iter().flatten() {
        terms.push(term);
    }
}

/// 部分適用の関数型（呼ぶ値の署名）。解いた後の関数の形から引く。
fn partial_function_shape(ctx: &Body<'_, '_>, callee: &ITy) -> Option<IFnTy> {
    match ctx.solver.zonk(callee) {
        ITy::Fn(function) => Some(*function),
        ITy::Refined(refined) => match &refined.base {
            ITy::Fn(function) => Some(function.as_ref().clone()),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        },
        ITy::Var(_) => match ctx.solver.value_shape(callee) {
            ITy::Fn(function) => Some(*function),
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error
            | ITy::Refined(_) => None,
        },
        ITy::Con(..) | ITy::Param(_) | ITy::App(..) | ITy::Rigid { .. } | ITy::Error => None,
    }
}

/// 部分適用を関数型に写せない理由。専用の文言を選ぶために使う。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PartialFailure {
    /// 穴の型が、固定した引数か後の穴を読む。
    HoleReadsArgument,
    /// 固定した式の型が、穴を読む。
    FixedReadsHole,
    /// 結果型の内側が、固定した引数を読む。
    InnerResultReadsArgument,
}

/// 部分適用の穴の列を作り、関数型の引数（穴を書いた順）と結果を穴の順へ写す。
///
/// 引数の位置が宣言と対応しない形（名前の誤りなど）では `None` を返し、従来の
/// 型付けに任せる。穴の型は、その穴より前に書いた穴だけを参照できる。
///
/// 穴の型・固定した式の型・結果型の内側を穴の列へ写せないときは、`unmappable` を
/// 立てて `None` を返す（利用者向けの専用の誤りにする。従来の型付けに任せない）。
fn partial_telescope(
    e: &CallExpr,
    inserted: bool,
    function: &IFnTy,
    failure: &mut Option<PartialFailure>,
) -> Option<(Vec<ITy>, ITy)> {
    let arity = function.params.len();
    let IContract::Known(names) = &function.contract else {
        return None;
    };
    if names.len() != arity {
        return None;
    }
    let offset = usize::from(inserted);
    let mut occupied = vec![false; arity];
    if inserted {
        *occupied.first_mut()? = true;
    }
    let mut positions = Vec::with_capacity(e.args.len());
    for (source, arg) in e.args.iter().enumerate() {
        let position = match arg {
            crate::syntax::ast::Arg::Named(named) => {
                names.iter().position(|name| *name == named.name.text)?
            }
            crate::syntax::ast::Arg::Expr(_) | crate::syntax::ast::Arg::Placeholder(_) => {
                source.checked_add(offset)?
            }
        };
        if position >= arity || *occupied.get(position)? {
            return None;
        }
        *occupied.get_mut(position)? = true;
        positions.push(position);
    }
    if occupied.iter().any(|used| !used) {
        return None;
    }
    let mut hole = vec![None; arity];
    let mut count = 0usize;
    for (source, arg) in e.args.iter().enumerate() {
        if arg.placeholder().is_none() {
            continue;
        }
        let position = positions.get(source).copied()?;
        *hole.get_mut(position)? = Some(count);
        count = count.checked_add(1)?;
    }
    if count == 0 {
        return None;
    }
    let telescope = HoleTelescope { hole, arity: count };
    match telescope.signature(function) {
        Ok(mapped) => Some(mapped),
        Err(reason) => {
            *failure = Some(reason);
            None
        }
    }
}

impl HoleTelescope {
    /// 生成時と層の復元後で同じ検査を行い、写せない依存を受理へ変えない
    /// （設計書 02-05「Determining refinement layers」、Lean の valTelInfo / holeTel）。
    pub(super) fn signature(&self, function: &IFnTy) -> Result<(Vec<ITy>, ITy), PartialFailure> {
        let mut params = vec![ITy::Error; self.arity];
        for (param, slot) in self.hole.iter().enumerate() {
            let Some(ty) = function.params.get(param) else {
                return Err(PartialFailure::HoleReadsArgument);
            };
            if let Some(index) = *slot {
                if !self.ty_mappable(ty, param, index) {
                    return Err(PartialFailure::HoleReadsArgument);
                }
                if let Some(target) = params.get_mut(index) {
                    *target = self.param(ty, param, index);
                }
            } else if self.ty_reads_hole(ty, param) {
                return Err(PartialFailure::FixedReadsHole);
            }
        }
        let ret = self
            .result(&function.ret, function.params.len())
            .ok_or(PartialFailure::InnerResultReadsArgument)?;
        Ok((params, ret))
    }

    pub(super) fn arity(&self) -> usize {
        self.arity
    }

    pub(super) fn position(&self, hole: usize) -> Option<usize> {
        self.hole.iter().position(|slot| *slot == Some(hole))
    }

    /// 穴より前の穴を元の呼び出しの位置へ戻し、元の署名への義務に使う。
    pub(super) fn source(&self, call: NodeId, hole: usize, ty: &ITy) -> ITy {
        let images = (0..hole)
            .rev()
            .map(|index| {
                self.position(index)
                    .and_then(|position| u32::try_from(position).ok())
                    .map(|index| Term::Var(TermVar::ArgSlot { call, index }))
            })
            .collect();
        bind_ity_values(
            ty,
            &ValueEnv {
                images,
                shift_rest: 0,
            },
        )
    }
}

struct ResolvedPartial {
    params: Vec<ITy>,
    ret: ITy,
    sources: Vec<ITy>,
    output: Option<ITy>,
}

/// 名前の対応が決まった後にも穴の写像を作る。第一相では芯だけを結び、
/// 第二相の射影が出どころの署名の層を同じ HoleTelescope で写す。
#[inline(never)]
fn resolve_partial_telescope(
    ctx: &mut Body<'_, '_>,
    solver: &mut Solver,
    call: &PendingCall,
    positions: &[u32],
    hole_names: &[String],
    function: &IFnTy,
) -> Option<ResolvedPartial> {
    use super::solve::layers::PartialProjection;
    let mut hole = vec![None; function.params.len()];
    let mut arity = 0usize;
    for (arg, position) in call.args.iter().zip(positions) {
        if arg.hole {
            *hole.get_mut(usize::try_from(*position).ok()?)? = Some(arity);
            arity = arity.checked_add(1)?;
        }
    }
    let telescope = HoleTelescope { hole, arity };
    let (params, ret) = match telescope.signature(function) {
        Ok(mapped) => mapped,
        Err(failure) => {
            report_unmappable_partial(ctx, call.span, failure);
            // 誤りを報告した後も、誤りの型で元の署名への義務を残す。
            (vec![ITy::Error; arity], ITy::Error)
        }
    };
    let project = |solver: &mut Solver, ty: ITy, projection| {
        if solver.records_layers() && matches!(call.callee, ITy::Var(_)) {
            let target = solver.call_signature_projection(
                &call.callee,
                &ty,
                (call.node, call.span),
                None,
                function.params.len(),
                &call.ret,
            );
            solver.layer_state().map_partial_signature(
                &target,
                telescope.clone(),
                projection,
                call.span,
            );
            target
        } else {
            ty
        }
    };
    let output = if let Some(signature) = &call.partial_signature {
        let mut template = signature.clone();
        template.contract = IContract::Known(hole_names.to_vec());
        template.params = params.clone();
        template.ret = ret.clone();
        let output = (template.contract.clone(), template.effect.clone());
        let whole = project(
            solver,
            ITy::Fn(Box::new(template)),
            PartialProjection::Function(Box::new(output)),
        );
        Some(whole)
    } else {
        None
    };
    let sources = params
        .iter()
        .enumerate()
        .map(|(hole, ty)| {
            project(
                solver,
                telescope.source(call.node, hole, ty),
                PartialProjection::Source(hole),
            )
        })
        .collect();
    let params = params
        .into_iter()
        .enumerate()
        .map(|(hole, ty)| project(solver, ty, PartialProjection::Parameter(hole)))
        .collect();
    let ret = project(solver, ret, PartialProjection::Result);
    Some(ResolvedPartial {
        params,
        ret,
        sources,
        output,
    })
}

/// 呼び出しの式の型を作る。生成時に穴の写像を作れなかった部分適用は、関数型
/// 全体の型変数を置き、穴の `Bound` をその関数型の下で保持する。戻り値だけの型変数
/// では、外側の束縛が無い型として書き戻されて依存する層を失う。式の入れ子の一段
/// ごとの `generate` の枠に、この組み立ての局所を含めない（設計書 02-01「Function
/// calls and the language implementation stack」）。
#[inline(never)]
fn call_output(
    ctx: &mut Body<'_, '_>,
    late_partial: bool,
    partial_signature: Option<&IFnTy>,
    ret: &ITy,
    span: Span,
) -> (Option<Box<ITy>>, ITy) {
    let Some(signature) = partial_signature else {
        return (None, ret.clone());
    };
    let whole = ITy::Fn(Box::new(signature.clone()));
    if !late_partial {
        return (None, whole);
    }
    let output = ctx.fresh_ty();
    ctx.add(Constraint::Equal {
        expected: output.clone(),
        found: whole,
        reason: reason(span, ReasonKind::Call),
    });
    (Some(Box::new(output.clone())), output)
}

/// 部分適用の写しと、生成ラムダの戻り値の結び。
struct PartialPreparation {
    mapped: Option<(Vec<ITy>, ITy)>,
    unmappable: bool,
}

/// 部分適用の結果型と穴の型を、穴を引数とする依存する関数型（Lean の `holeTel`）へ
/// 写す。固定した引数への参照は穴の列に無いので、その層を除く。
///
/// 呼び出しの再帰の枠を大きくしないよう、`generate` の外に置く。
#[inline(never)]
fn prepare_partial(
    ctx: &mut Body<'_, '_>,
    e: &CallExpr,
    callee: &ITy,
    inserted: bool,
    partial_ret: Option<&ITy>,
    range_substituted_call: bool,
) -> PartialPreparation {
    let mut failure = None;
    let mapped = if partial_ret.is_some() && !range_substituted_call {
        partial_function_shape(ctx, callee)
            .and_then(|function| partial_telescope(e, inserted, &function, &mut failure))
    } else {
        None
    };
    let unmappable = failure.is_some();
    if let Some(failure) = failure {
        // 穴を引数とする関数型を作れない。専用の文言で断り、結果を誤りの型にして
        // 後続の流れを回復させる（汎用の型の一致の診断を重ねない）。
        report_unmappable_partial(ctx, e.span, failure);
    }
    if let Some(ret) = partial_ret
        && !range_substituted_call
        && !unmappable
        && let ITy::Fn(f) = ctx.solver.zonk(callee)
    {
        // return の Flow より先に生成ラムダの戻り値を結び、誤りを返す値で報告する。
        // 名前の対応・個数は、この等しさから推測しない（設計書 02-05「Constraint generation」）。
        // 結果型が穴を参照するときは、固定式の中の `return` を結果の芯の型と比べる。
        // 依存する篩は固定式の `return` の期待型に使わない（Lean の `HasFixedQ` の
        // 依存する腕は期待の結果型を `none` にする）。
        let expected = match &mapped {
            Some((_, ret)) => strip_refined(ret),
            None => f.ret,
        };
        let mut r = reason(e.span, ReasonKind::Call);
        r.priority = Priority::Declared;
        ctx.add(Constraint::Equal {
            expected,
            found: ret.clone(),
            reason: r,
        });
    }
    PartialPreparation { mapped, unmappable }
}

/// 部分適用を関数型に写せないことを、理由ごとの専用の誤りで報告する。
#[cold]
#[inline(never)]
pub(super) fn report_unmappable_partial(
    ctx: &mut Body<'_, '_>,
    span: Span,
    failure: PartialFailure,
) {
    let code = match failure {
        PartialFailure::HoleReadsArgument => crate::diag::DiagCode::E0476,
        PartialFailure::FixedReadsHole => crate::diag::DiagCode::E0477,
        PartialFailure::InnerResultReadsArgument => crate::diag::DiagCode::E0478,
    };
    if !ctx.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == Some(code)
            && diagnostic
                .primary
                .as_ref()
                .is_some_and(|label| label.span == span)
    }) {
        // どの理由でも、プレースホルダの値を引数に取るラムダに書き直せば、引数を
        // 順に型付けできる（設計書 01-02「Placeholders for partial application」）。
        ctx.diagnostic(
            crate::diag::DiagBuilder::new(code)
                .primary(span)
                .help("lambda")
                .build(),
        );
    }
}

pub(super) fn bind_parameter(call: NodeId, index: usize, param: &ITy) -> ITy {
    bind_parameter_terms(call, index, param, &[])
}

#[inline(never)]
pub(super) fn bind_parameter_terms(
    call: NodeId,
    index: usize,
    param: &ITy,
    terms: &[Option<Term>],
) -> ITy {
    // 引数 `index` の型は `index` 個の値の束縛の下にあり、`Bound(0)` が直前の引数
    // `index − 1` を指す（Lean の `Tel` と `Ty.bind_values` の数え方）。像は
    // `Bound(0)` から順に、対応する位置の評価済みの引数へ写す。
    let mut images = Vec::with_capacity(index);
    for offset in 0..index {
        let slot =
            u32::try_from(index.saturating_sub(offset).saturating_sub(1)).unwrap_or(u32::MAX);
        images.push(Some(
            terms
                .get(usize::try_from(slot).unwrap_or(usize::MAX))
                .and_then(Option::as_ref)
                .cloned()
                .unwrap_or(Term::Var(TermVar::ArgSlot { call, index: slot })),
        ));
    }
    bind_ity_values(
        param,
        &ValueEnv {
            images,
            shift_rest: 1,
        },
    )
}

pub(super) fn bind_result(call: NodeId, arity: usize, ret: &ITy) -> ITy {
    // 結果型は `arity` 個の値の束縛の下にあり、`Bound(0)` が最後の引数を指す。
    // 像は `Bound(0)` から順に、最後の引数から先頭の引数へ写す。
    let mut images = Vec::with_capacity(arity);
    for offset in 0..arity {
        let slot =
            u32::try_from(arity.saturating_sub(offset).saturating_sub(1)).unwrap_or(u32::MAX);
        images.push(Some(Term::Var(TermVar::ArgSlot { call, index: slot })));
    }
    bind_ity_values(
        ret,
        &ValueEnv {
            images,
            shift_rest: 1,
        },
    )
}

/// 型の中の値の番号を `env` の像へ置き換える（Lean の `Ty.bind`）。
///
/// 入れ子の関数型は `Tel` の数え方である。引数 i の型は i 個の束縛の下にあるので、
/// 環境を i 回持ち上げてから置き換える。結果型と効果は n 個（n は引数の数）の下なので
/// n 回持ち上げる（Lean の `Tel.rawBind` の `.param` が `θ.up` を使う形）。
/// 篩の述語は束縛を一つ越えるので、環境を一つ持ち上げる（Lean の `Ty.rawBind` の
/// `.refined` が `upValues` を使う形）。持ち上げないと、入れ子の関数型の引数どうしの
/// 参照（`Bound(1..)`）が外の呼び出しの引数のスロットへ写る。
pub(super) fn bind_ity_values(ty: &ITy, env: &ValueEnv) -> ITy {
    match ty {
        ITy::Refined(refined) => ITy::Refined(Box::new(IRefinedTy {
            base: bind_ity_values(&refined.base, env),
            binder: refined.binder.clone(),
            pred: crate::types::refine::SharedPred::new(refined.pred.bind(&env.lifted())),
        })),
        ITy::Con(con, args, range) => ITy::Con(
            *con,
            args.iter().map(|arg| bind_ity_values(arg, env)).collect(),
            range.clone(),
        ),
        ITy::App(head, args) => ITy::App(
            *head,
            args.iter().map(|arg| bind_ity_values(arg, env)).collect(),
        ),
        ITy::Fn(function) => {
            // 前の引数を参照する引数の型と、結果型・効果で環境の深さが違う。
            let mut current = env.clone();
            let mut params = Vec::with_capacity(function.params.len());
            for param in &function.params {
                params.push(bind_ity_values(param, &current));
                current = current.lifted();
            }
            ITy::Fn(Box::new(IFnTy {
                contract: function.contract.clone(),
                params,
                ret: bind_ity_values(&function.ret, &current),
                effect: IEffect {
                    failures: function
                        .effect
                        .failures
                        .iter()
                        .map(|failure| bind_ity_values(failure, &current))
                        .collect(),
                    fixed: function.effect.fixed.clone(),
                    var: function.effect.var,
                },
            }))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

fn argument_range_index(
    solver: &Solver,
    call: &PendingCall,
    positions: &[u32],
    position: u32,
    kind: crate::types::scope::Kind,
) -> Option<crate::types::builtin::RangeIndex> {
    let mut arguments: Vec<(&CallArgument, u32)> = call
        .args
        .iter()
        .zip(positions)
        .map(|(argument, position)| (argument, *position))
        .collect();
    if let Some(inserted) = &call.inserted {
        arguments.push((inserted, 0));
    }
    let argument = arguments
        .into_iter()
        .find_map(|(argument, current)| (current == position).then_some(argument))?;
    range_index(solver, &argument.ty, kind)
}

fn range_index(
    solver: &Solver,
    ty: &ITy,
    kind: crate::types::scope::Kind,
) -> Option<crate::types::builtin::RangeIndex> {
    match solver.zonk(ty) {
        ITy::Con(crate::types::TyCon::Builtin(id), args, index)
            if args.is_empty() && id.value_kind() == Some(kind) =>
        {
            Some(index)
        }
        ITy::Refined(refined) => range_index(solver, &refined.base, kind),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

// 再帰する呼び出し生成の枠へ、期待型の複製と宣言の取得の局所を増やさない
// （AGENTS.md「再帰の深さ」）。
#[inline(never)]
fn range_call_info(ctx: &Body<'_, '_>, call: &CallExpr) -> Option<RangeCallInfo> {
    let Expr::Name(name) = call.callee.as_ref() else {
        return None;
    };
    let binding = ctx.decls.reference(name.id)?;
    if !user_range_signature(ctx, binding) {
        return None;
    }
    let expected = ctx.expected_destinations.get(call.id).or_else(|| {
        ctx.scoped_calls
            .expected_value_type
            .as_ref()
            .filter(|(root, _)| *root == call.id)
            .map(|(_, expected)| expected)
    });
    Some(RangeCallInfo {
        scheme: ctx.decls.out.decl_types.get(binding)?.clone(),
        signature: ctx.decls.out.range_signatures.get(binding)?.clone(),
        caller_kinds: caller_range_kinds(ctx),
        expected_result: expected.cloned().map(Box::new),
    })
}

/// 引数の未解決の位置に宣言の範囲が含まれるなら、結果から選ぶ前にその型を待つ。
#[inline(never)]
fn range_input_pending(declared: &crate::types::Ty, actual: &ITy) -> bool {
    use crate::types::Ty;
    let mut pending = vec![(declared, actual)];
    while let Some((declared, actual)) = pending.pop() {
        match (declared, actual) {
            (Ty::Refined(refined), actual) => pending.push((refined.base(), actual)),
            (declared, ITy::Refined(refined)) => pending.push((declared, &refined.base)),
            (declared, ITy::Var(_)) => {
                if declares_range(declared) {
                    return true;
                }
            }
            (Ty::Con(con, args, _), ITy::Con(other, actuals, _)) if con == other => {
                pending.extend(args.iter().zip(actuals));
            }
            (Ty::App(_, args), ITy::App(_, actuals)) => {
                pending.extend(args.iter().zip(actuals));
            }
            (Ty::Fn(function), ITy::Fn(actual)) => {
                pending.extend(function.params.iter().zip(&actual.params));
                pending.push((&function.ret, &actual.ret));
                pending.extend(
                    function
                        .effects
                        .failures
                        .iter()
                        .zip(&actual.effect.failures),
                );
            }
            _ => {}
        }
    }
    false
}

fn declares_range(ty: &crate::types::Ty) -> bool {
    use crate::types::Ty;
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Con(_, args, index) => {
                if index.variable().is_some() {
                    return true;
                }
                pending.extend(args);
            }
            Ty::App(_, args) => pending.extend(args),
            Ty::Refined(refined) => pending.push(refined.base()),
            Ty::Fn(function) => {
                if function
                    .effects
                    .names
                    .iter()
                    .any(|name| name.index().variable().is_some())
                {
                    return true;
                }
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    false
}

fn user_range_signature(ctx: &Body<'_, '_>, binding: BindingId) -> bool {
    let Some(signature) = ctx.decls.out.range_signatures.get(binding) else {
        return false;
    };
    if signature.range_count() == 0 {
        return false;
    }
    ctx.decls
        .resolved
        .bindings
        .get(binding)
        .is_some_and(|info| {
            ctx.decls.modules.get(info.module).is_some_and(|module| {
                matches!(
                    module.kind,
                    crate::modules::ModuleKind::Entry
                        | crate::modules::ModuleKind::User
                        | crate::modules::ModuleKind::Package
                )
            })
        })
}

/// 範囲の具体化が一つの候補に決まらない理由。利用者向けの誤りとして断る。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RangeFailure {
    /// 同じ範囲パラメータに二つの異なる候補が届いた。
    CandidateConflict,
    /// 候補の種類が宣言した範囲の種類と合わない。
    KindMismatch,
    /// 引数の型と結果の期待から範囲を一つに決められない（効果だけに現れる場合など）。
    Undetermined,
}

fn caller_range_kinds(ctx: &Body<'_, '_>) -> Vec<crate::types::scope::Kind> {
    ctx.owner
        .and_then(|node| ctx.decls.resolved.decls.get(node).copied())
        .and_then(|binding| ctx.decls.out.range_signatures.get(binding))
        .map(|signature| signature.kinds.clone())
        .unwrap_or_default()
}

fn report_range_failure(ctx: &mut Body<'_, '_>, call: &PendingCall, failure: RangeFailure) {
    let effect = call
        .range_callee
        .or(call.direct_callee)
        .and_then(|binding| ctx.decls.resolved.bindings.get(binding))
        .map_or_else(
            || super::text::OPERATION.into(),
            |binding| binding.name.clone(),
        );
    // 決まらない範囲は Top で補わずに断る。候補の衝突と種類の違いは、範囲の許容の誤りとして
    // 示す（設計書 01-06「Scoped opaque standard types」）。
    ctx.diagnostic(match failure {
        RangeFailure::Undetermined => super::text::scope_undetermined_diagnostic(
            &effect,
            call.span,
            super::text::ScopeUndetermined::Call,
        ),
        RangeFailure::CandidateConflict | RangeFailure::KindMismatch => {
            super::text::scope_admission_diagnostic(&effect, call.span)
        }
    });
}

/// 宣言のスキームの範囲を先に具体化し、その後に型引数と行引数を代入する。
/// 呼出し元の型引数の中に残る範囲変数を、呼出し先の番号で読み替えない。
fn user_instantiated_function(
    ctx: &Body<'_, '_>,
    call: &PendingCall,
    ranges: &[crate::types::builtin::RangeIndex],
) -> Option<IFnTy> {
    let info = call.range_info.as_ref()?;
    let node = call.callee_node?;
    let (args, effects) = ctx.type_args.get(node)?;
    let opened =
        info.signature
            .instantiate_indices_user(&info.scheme, ranges, &info.caller_kinds)?;
    Some(IFnTy {
        contract: IContract::Known(opened.param_names.clone()),
        params: opened
            .params
            .iter()
            .map(|ty| super::context::substitute(ty, args, effects))
            .collect(),
        ret: super::context::substitute(&opened.ret, args, effects),
        effect: super::context::substitute_effect(&opened.effects, args, effects),
    })
}

fn collect_user_ranges(
    call: &PendingCall,
    info: &RangeCallInfo,
    positions: &[u32],
    solver: &Solver,
) -> Result<Option<Vec<crate::types::builtin::RangeIndex>>, RangeFailure> {
    // 名前付きの引数は宣言の順の位置で対応させる。型引数の代入後の型ではなく
    // 宣言の引数の型を使い、呼出し元の型引数に含まれる範囲変数を候補にしない。
    let mut actuals: Vec<(usize, &ITy)> = call
        .args
        .iter()
        .zip(positions)
        .filter_map(|(argument, position)| {
            usize::try_from(*position)
                .ok()
                .map(|position| (position, &argument.ty))
        })
        .collect();
    if let Some(inserted) = &call.inserted {
        actuals.insert(0, (0, &inserted.ty));
    }
    let mut ranges = vec![None; info.signature.range_count()];
    for (index, actual) in &actuals {
        let Some(expected) = info.scheme.params.get(*index) else {
            continue;
        };
        let actual = solver.zonk(actual);
        let expected = super::context::lift(expected);
        collect_range_indices(&expected, &actual, &mut ranges)?;
    }
    // 引数から決まる範囲を優先する。未解決の入力が候補を持ちうる間は、結果の期待で
    // 先に固定しない（設計書 02-05「Constraint solving」「Determining refinement layers」）。
    if ranges.iter().any(Option::is_none)
        && let Some(expected) = &info.expected_result
    {
        if actuals.iter().any(|(index, actual)| {
            info.scheme
                .params
                .get(*index)
                .is_some_and(|declared| range_input_pending(declared, &solver.zonk(actual)))
        }) {
            return Ok(None);
        }
        super::scoped_calls::expected_result_ranges(
            &info.scheme.ret,
            &solver.zonk(expected),
            &mut ranges,
        )?;
    }
    Ok(ranges.into_iter().collect())
}

fn user_call_ranges(
    ctx: &mut Body<'_, '_>,
    call: &PendingCall,
    positions: &[u32],
    solver: &Solver,
) -> Result<Option<Vec<crate::types::builtin::RangeIndex>>, RangeFailure> {
    let Some(info) = call.range_info.as_ref() else {
        return Ok(None);
    };
    let Some(ranges) = collect_user_ranges(call, info, positions, solver)? else {
        return Ok(None);
    };
    if !info.signature.admits_indices(&ranges, &info.caller_kinds) {
        return Err(RangeFailure::KindMismatch);
    }
    ctx.decls.out.call_ranges.insert(call.node, ranges.clone());
    Ok(Some(ranges))
}

fn set_range_candidate(
    slot: &mut Option<crate::types::builtin::RangeIndex>,
    candidate: &crate::types::builtin::RangeIndex,
) -> Result<(), RangeFailure> {
    match slot {
        Some(existing) if existing != candidate => Err(RangeFailure::CandidateConflict),
        Some(_) => Ok(()),
        None => {
            *slot = Some(candidate.clone());
            Ok(())
        }
    }
}

pub(super) fn collect_range_indices(
    expected: &ITy,
    actual: &ITy,
    ranges: &mut [Option<crate::types::builtin::RangeIndex>],
) -> Result<(), RangeFailure> {
    match (expected, actual) {
        (ITy::Con(_, expected_args, expected_index), ITy::Con(_, actual_args, actual_index)) => {
            if let Some(variable) = expected_index.variable()
                && let Some(slot) = usize::try_from(variable)
                    .ok()
                    .and_then(|i| ranges.get_mut(i))
            {
                set_range_candidate(slot, actual_index)?;
            }
            for (expected, actual) in expected_args.iter().zip(actual_args) {
                collect_range_indices(expected, actual, ranges)?;
            }
        }
        (ITy::Refined(expected), actual) => {
            collect_range_indices(&expected.base, actual, ranges)?;
        }
        (expected, ITy::Refined(actual)) => {
            collect_range_indices(expected, &actual.base, ranges)?;
        }
        (ITy::Fn(expected), ITy::Fn(actual)) => {
            for (expected, actual) in expected.params.iter().zip(&actual.params) {
                collect_range_indices(expected, actual, ranges)?;
            }
            collect_range_indices(&expected.ret, &actual.ret, ranges)?;
            collect_effect_ranges(&expected.effect, &actual.effect, ranges)?;
        }
        (ITy::App(_, expected_args), ITy::App(_, actual_args)) => {
            for (expected, actual) in expected_args.iter().zip(actual_args) {
                collect_range_indices(expected, actual, ranges)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn same_effect_name(
    expected: &crate::types::EffectName,
    actual: &crate::types::EffectName,
) -> bool {
    match (expected, actual) {
        (
            crate::types::EffectName::Builtin(left, _),
            crate::types::EffectName::Builtin(right, _),
        ) => left == right,
        (crate::types::EffectName::User(left, _), crate::types::EffectName::User(right, _)) => {
            left == right
        }
        _ => false,
    }
}

/// 関数型の潜在エフェクトも、エフェクトの名前と範囲の位置で対応させる。
/// 同じ名前が複数あり候補が一つに決まらない形は、利用者向けの誤りにする。
fn collect_effect_ranges(
    expected: &IEffect,
    actual: &IEffect,
    ranges: &mut [Option<crate::types::builtin::RangeIndex>],
) -> Result<(), RangeFailure> {
    for expected_name in &expected.fixed.names {
        let Some(variable) = expected_name.index().variable() else {
            continue;
        };
        let mut candidate: Option<&crate::types::builtin::RangeIndex> = None;
        for actual_name in &actual.fixed.names {
            if !same_effect_name(expected_name, actual_name) {
                continue;
            }
            let index = actual_name.index();
            if let Some(previous) = candidate {
                if previous != index {
                    return Err(RangeFailure::CandidateConflict);
                }
            } else {
                candidate = Some(index);
            }
        }
        if let Some(candidate) = candidate {
            let Some(slot) = usize::try_from(variable)
                .ok()
                .and_then(|i| ranges.get_mut(i))
            else {
                return Err(RangeFailure::KindMismatch);
            };
            set_range_candidate(slot, candidate)?;
        }
    }
    for (expected, actual) in expected.failures.iter().zip(&actual.failures) {
        collect_range_indices(expected, actual, ranges)?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn bind_parameter_for_test(call: NodeId, index: usize, param: &ITy) -> ITy {
    bind_parameter(call, index, param)
}

#[cfg(test)]
pub(super) fn bind_result_for_test(call: NodeId, arity: usize, ret: &ITy) -> ITy {
    bind_result(call, arity, ret)
}
