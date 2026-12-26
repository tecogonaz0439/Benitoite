//! 本体をやり直すときに、その本体が検査の途中で書いた出力を元へ戻す。
//!
//! 推論の反復とハンドラの再推論は同じ本体を作り直す。本体ごとの表を
//! 前の回のまま残すと、一度だけ書く表の照合と、最後の回だけを残す記録が
//! 食い違う（設計書 02-05「Checking unit and procedure」「Output」）。

use super::decls::Decls;
use crate::base::{BindingId, NodeId, Span};
use crate::syntax::ast::{
    Arg, ArgValue, Block, ClauseParam, ElseBranch, Expr, FieldArg, HandleClause, HandleExpr,
    IfExpr, ListElem, MatchArm, MatchExpr, Param, Pattern, Stmt, TryAction, WithBind,
};
use crate::types::Ty;

/// 本体を最初に検査し始めたときの、その本体に属する出力の状態。
pub(super) struct BodyOutputCheckpoint {
    /// 本体の定義の束縛（本体ごとのエフェクトの出どころの表の鍵）
    definition: BindingId,
    nodes: Vec<NodeId>,
    spans: Vec<Span>,
    fixed_join_guides: Vec<(NodeId, Ty)>,
    refine_obligations_len: usize,
    refine_results_len: usize,
    refine_leaves_len: usize,
    /// コードの探索の検査だけが作る、義務ごとの表示の表の長さ
    ide_obligations_len: usize,
}

impl BodyOutputCheckpoint {
    pub(super) fn capture(
        d: &Decls<'_>,
        definition: BindingId,
        block: &Block,
        params: &[Param],
    ) -> Self {
        let mut nodes = Vec::new();
        let mut spans = Vec::new();
        for param in params {
            nodes.push(param.id);
            spans.push(param.span);
        }
        visit_block(block, &mut nodes, &mut spans);
        let fixed_join_guides = nodes
            .iter()
            .filter_map(|node| d.out.join_guides.get(*node).cloned().map(|ty| (*node, ty)))
            .collect();
        Self {
            definition,
            nodes,
            spans,
            fixed_join_guides,
            refine_obligations_len: d.out.refine_obligations.len(),
            refine_results_len: d.out.refine_results.len(),
            refine_leaves_len: d.out.refine_leaves.len(),
            ide_obligations_len: d.out.ide_obligations.len(),
        }
    }

    /// 前の回に書いた本体ごとの記録を消し、最初の状態へ戻す。
    /// 候補の照会の会計 `condition_work` は回をまたいで残す。
    pub(super) fn restore(&self, d: &mut Decls) {
        let out = &mut d.out;
        out.refine_obligations.truncate(self.refine_obligations_len);
        out.refine_results.truncate(self.refine_results_len);
        out.refine_leaves.truncate(self.refine_leaves_len);
        out.ide_obligations.truncate(self.ide_obligations_len);
        out.ide_effect_origins.remove(&self.definition);
        for node in &self.nodes {
            out.call_ranges.remove(*node);
            out.builders.remove(*node);
            out.builder_ops.remove(*node);
            out.call_plans.remove(*node);
            out.expr_types.remove(*node);
            out.join_guides.remove(*node);
            out.exit_return_types.remove(*node);
            out.related_binding_types.remove(*node);
            out.type_args.remove(*node);
            out.operand_types.remove(*node);
            out.interp_types.remove(*node);
            out.lambda_effects.remove(*node);
            out.dicts.remove(*node);
            out.try_kinds.remove(*node);
            out.handlers.remove(*node);
            out.lit_values.remove(*node);
            out.pattern_constants.remove(*node);
            out.predicate_pattern_constants.remove(*node);
            out.range_bounds.remove(*node);
            out.ide_unknown_types.remove(*node);
            out.ide_unknown_type_args.remove(*node);
            out.ide_lambda_effect_origins.remove(*node);
            out.ide_clause_constraint_spans.remove(*node);
        }
        for span in &self.spans {
            out.narrowed.remove(span);
        }
        for (node, ty) in &self.fixed_join_guides {
            out.join_guides.insert(*node, ty.clone());
        }
        let mut record = d.predicate_pattern_constants.borrow_mut();
        for node in &self.nodes {
            record.remove(*node);
        }
    }
}

enum Pending<'a> {
    Block(&'a Block),
    Expr(&'a Expr),
    Pattern(&'a Pattern),
    If(&'a IfExpr),
    Match(&'a MatchExpr),
    Handle(&'a HandleExpr),
}

fn visit_block(block: &Block, nodes: &mut Vec<NodeId>, spans: &mut Vec<Span>) {
    let mut pending = vec![Pending::Block(block)];
    while let Some(item) = pending.pop() {
        match item {
            Pending::Block(block) => {
                nodes.push(block.id);
                spans.push(block.span);
                for stmt in block.stmts.iter().rev() {
                    match stmt {
                        Stmt::Bind(bind) => {
                            nodes.push(bind.id);
                            spans.push(bind.span);
                            pending.push(Pending::Expr(&bind.value));
                            pending.push(Pending::Pattern(&bind.pattern));
                        }
                        Stmt::Expr(expr) => pending.push(Pending::Expr(expr)),
                        Stmt::Error(error) => {
                            nodes.push(error.id);
                            spans.push(error.span);
                        }
                    }
                }
            }
            Pending::Pattern(pattern) => {
                nodes.push(pattern.id());
                spans.push(pattern.span());
                match pattern {
                    Pattern::Ctor(ctor) => {
                        for arg in ctor.args.iter().rev() {
                            pending.push(Pending::Pattern(arg));
                        }
                    }
                    Pattern::Record(record) => {
                        for field in record.fields.iter().rev() {
                            nodes.push(field.id);
                            spans.push(field.span);
                            pending.push(Pending::Pattern(&field.pattern));
                        }
                    }
                    Pattern::Range(range) => {
                        spans.push(range.lo.span);
                        spans.push(range.hi.span);
                    }
                    Pattern::List(list) => {
                        for item in list.after.iter().rev() {
                            pending.push(Pending::Pattern(item));
                        }
                        if let Some(rest) = &list.rest {
                            nodes.push(rest.id);
                            spans.push(rest.span);
                        }
                        for item in list.before.iter().rev() {
                            pending.push(Pending::Pattern(item));
                        }
                    }
                    Pattern::Wildcard(_)
                    | Pattern::Var(_)
                    | Pattern::Lit(_)
                    | Pattern::Unit(_)
                    | Pattern::Error(_) => {}
                }
            }
            Pending::If(if_expr) => {
                nodes.push(if_expr.id);
                spans.push(if_expr.span);
                pending.push(Pending::Block(&if_expr.then_block));
                pending.push(Pending::Expr(&if_expr.cond));
                if let Some(branch) = &if_expr.else_branch {
                    match branch {
                        ElseBranch::Block(block) => pending.push(Pending::Block(block)),
                        ElseBranch::If(inner) => pending.push(Pending::If(inner)),
                    }
                }
            }
            Pending::Match(match_expr) => {
                nodes.push(match_expr.id);
                spans.push(match_expr.span);
                pending.push(Pending::Expr(&match_expr.scrutinee));
                for MatchArm {
                    id,
                    span,
                    patterns,
                    guard,
                    body,
                } in match_expr.arms.iter().rev()
                {
                    nodes.push(*id);
                    spans.push(*span);
                    pending.push(Pending::Block(body));
                    if let Some(guard) = guard {
                        pending.push(Pending::Expr(guard));
                    }
                    for pattern in patterns.iter().rev() {
                        pending.push(Pending::Pattern(pattern));
                    }
                }
            }
            Pending::Handle(handle) => {
                nodes.push(handle.id);
                spans.push(handle.span);
                for HandleClause {
                    id,
                    span,
                    op,
                    params,
                    body,
                } in handle.clauses.iter().rev()
                {
                    nodes.push(*id);
                    spans.push(*span);
                    nodes.push(op.id);
                    spans.push(op.span);
                    for ClauseParam { id, span, .. } in params {
                        nodes.push(*id);
                        spans.push(*span);
                    }
                    pending.push(Pending::Block(body));
                }
                pending.push(Pending::Block(&handle.body));
            }
            Pending::Expr(expr) => {
                nodes.push(expr.id());
                spans.push(expr.span());
                match expr {
                    Expr::Lit(_) | Expr::Name(_) | Expr::Unit(_) | Expr::Error(_) => {}
                    Expr::Interp(interp) => {
                        for segment in interp.segments.iter().rev() {
                            spans.push(segment.span);
                            pending.push(Pending::Expr(&segment.expr));
                        }
                    }
                    Expr::Paren(paren) => pending.push(Pending::Expr(&paren.inner)),
                    Expr::List(list) => {
                        for elem in list.elems.iter().rev() {
                            match elem {
                                ListElem::Expr(child) => pending.push(Pending::Expr(child)),
                                ListElem::Spread(spread) => {
                                    nodes.push(spread.id);
                                    spans.push(spread.span);
                                    pending.push(Pending::Expr(&spread.expr));
                                }
                            }
                        }
                    }
                    Expr::Call(call) => {
                        for arg in call.args.iter().rev() {
                            match arg {
                                Arg::Expr(child) => pending.push(Pending::Expr(child)),
                                Arg::Placeholder(placeholder) => {
                                    nodes.push(placeholder.id);
                                    spans.push(placeholder.span);
                                }
                                Arg::Named(named) => match &named.value {
                                    ArgValue::Expr(child) => pending.push(Pending::Expr(child)),
                                    ArgValue::Placeholder(placeholder) => {
                                        nodes.push(placeholder.id);
                                        spans.push(placeholder.span);
                                    }
                                },
                            }
                        }
                        pending.push(Pending::Expr(&call.callee));
                    }
                    Expr::Record(record) => {
                        for FieldArg {
                            id, span, value, ..
                        } in record.fields.iter().rev()
                        {
                            nodes.push(*id);
                            spans.push(*span);
                            pending.push(Pending::Expr(value));
                        }
                        if let Some(base) = &record.base {
                            pending.push(Pending::Expr(base));
                        }
                    }
                    Expr::Binary(binary) => {
                        pending.push(Pending::Expr(&binary.rhs));
                        pending.push(Pending::Expr(&binary.lhs));
                    }
                    Expr::Unary(unary) => pending.push(Pending::Expr(&unary.operand)),
                    Expr::Pipe(pipe) => {
                        pending.push(Pending::Expr(&pipe.rhs));
                        pending.push(Pending::Expr(&pipe.lhs));
                    }
                    Expr::If(if_expr) => pending.push(Pending::If(if_expr)),
                    Expr::Match(match_expr) => pending.push(Pending::Match(match_expr)),
                    Expr::Lambda(lambda) => {
                        for Param { id, span, .. } in lambda.params.iter().rev() {
                            nodes.push(*id);
                            spans.push(*span);
                        }
                        pending.push(Pending::Block(&lambda.body));
                    }
                    Expr::Return(ret) => pending.push(Pending::Expr(&ret.value)),
                    Expr::Try(try_expr) => {
                        match &try_expr.action {
                            TryAction::Die { span, message } => {
                                spans.push(*span);
                                if let Some(message) = message {
                                    pending.push(Pending::Expr(message));
                                }
                            }
                            TryAction::Return { span } => spans.push(*span),
                            TryAction::ImplicitReturn => {}
                        }
                        pending.push(Pending::Expr(&try_expr.value));
                    }
                    Expr::Block(block) => pending.push(Pending::Block(&block.body)),
                    Expr::Lazy(lazy) => pending.push(Pending::Block(&lazy.body)),
                    Expr::With(with) => {
                        for WithBind {
                            id, span, value, ..
                        } in with.binds.iter().rev()
                        {
                            nodes.push(*id);
                            spans.push(*span);
                            pending.push(Pending::Expr(value));
                        }
                        pending.push(Pending::Block(&with.body));
                    }
                    Expr::Handle(handle) => pending.push(Pending::Handle(handle)),
                    Expr::Resume(resume) => pending.push(Pending::Expr(&resume.value)),
                }
            }
        }
    }
}
