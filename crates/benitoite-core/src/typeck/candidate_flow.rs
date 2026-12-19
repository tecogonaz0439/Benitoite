//! 候補の述語の由来と、推論する値の構文上の流れ（設計書 02-05「Joining types with refinements」）。
//!
//! 値の流れは構文木だけから作る粗い近似である。条件とガードの値は合流へ流さず、
//! `Reference` のセルやエフェクトの操作をまたぐ流れは辿らない。

use super::decls::Decls;
use super::infer::ITy;
use crate::base::{BindingId, NodeId};
use crate::syntax::ast::*;
use std::collections::{BTreeMap, BTreeSet};

/// 流れのグラフの節点。式の値と局所の束縛、呼出しの引数からラムダの引数への中継点。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) enum FlowNode {
    Expr(NodeId),
    Binding(BindingId),
    /// 呼出しごとの中継点。キーは呼出しの結果の式の節点。
    Relay(NodeId),
}

/// 候補の述語の型と、その述語を書いた場所の由来。
#[derive(Clone, Debug)]
pub(super) struct Candidate {
    pub ty: ITy,
    pub origins: Vec<FlowNode>,
}

/// 同じ候補の型に由来を足す。型が同じなら候補は一つにまとめる。
pub(super) fn add_candidate(out: &mut Vec<Candidate>, ty: ITy, origin: FlowNode) {
    if let Some(existing) = out.iter_mut().find(|candidate| candidate.ty == ty) {
        if !existing.origins.contains(&origin) {
            existing.origins.push(origin);
        }
        return;
    }
    out.push(Candidate {
        ty,
        origins: vec![origin],
    });
}

#[derive(Clone, Debug)]
struct CallInfo {
    result: NodeId,
    args: Vec<(Option<String>, NodeId)>,
    /// 呼出しの引数に書いたラムダ（名前を付けたラムダの別名を含む）の引数。
    callables: Vec<FlowNode>,
}

#[derive(Default, Debug)]
pub(super) struct CandidateFlow {
    fwd: BTreeMap<FlowNode, Vec<FlowNode>>,
    bwd: BTreeMap<FlowNode, Vec<FlowNode>>,
    /// 呼出しの頭の名前の節点 → 呼出しの結果・引数・引数のラムダの引数。
    calls: BTreeMap<NodeId, CallInfo>,
    callables: BTreeMap<NodeId, Vec<FlowNode>>,
    /// ラムダを束縛した局所と、その別名から引数の節点へ。
    bound_callables: BTreeMap<BindingId, Vec<FlowNode>>,
}

fn strip(mut expression: &Expr) -> &Expr {
    while let Expr::Paren(paren) = expression {
        expression = &paren.inner;
    }
    expression
}

impl CandidateFlow {
    /// ラムダ・部分適用の結果・その別名の束縛が持つ、引数へ流す節点。
    fn callable_params(&self, decls: &Decls<'_>, expression: &Expr) -> Option<Vec<FlowNode>> {
        let stripped = strip(expression);
        if let Expr::Lambda(lambda) = stripped {
            return self.callables.get(&lambda.id).cloned();
        }
        if let Expr::Call(call) = stripped {
            return self.callables.get(&call.id).cloned();
        }
        if let Expr::Name(name) = stripped {
            return decls
                .reference(name.id)
                .and_then(|binding| self.bound_callables.get(&binding).cloned());
        }
        None
    }

    pub(super) fn build(decls: &Decls<'_>, block: &Block) -> Self {
        let mut flow = Self::default();
        let root = FlowNode::Expr(block.id);
        flow.block(decls, block, root, root);
        flow
    }

    fn edge(&mut self, from: FlowNode, to: FlowNode) {
        self.fwd.entry(from).or_default().push(to);
        self.bwd.entry(to).or_default().push(from);
    }

    fn block(&mut self, decls: &Decls<'_>, block: &Block, to: FlowNode, owner: FlowNode) {
        let count = block.stmts.len();
        for (index, stmt) in block.stmts.iter().enumerate() {
            match stmt {
                Stmt::Expr(expression) => {
                    self.expr(decls, expression, owner);
                    if index.saturating_add(1) == count {
                        self.edge(FlowNode::Expr(expression.id()), to);
                    }
                }
                Stmt::Bind(bind) => {
                    self.expr(decls, &bind.value, owner);
                    let from = FlowNode::Expr(bind.value.id());
                    self.pattern(decls, &bind.pattern, from);
                    if let Pattern::Var(variable) = &bind.pattern
                        && let Some(binding) = decls.binding(variable.id)
                        && let Some(params) = self.callable_params(decls, &bind.value)
                    {
                        self.bound_callables.insert(binding, params);
                    }
                }
                Stmt::Error(_) => {}
            }
        }
    }

    fn bind(&mut self, decls: &Decls<'_>, id: NodeId, from: FlowNode) {
        if let Some(binding) = decls.binding(id) {
            self.edge(from, FlowNode::Binding(binding));
        }
    }

    fn pattern(&mut self, decls: &Decls<'_>, pattern: &Pattern, from: FlowNode) {
        match pattern {
            Pattern::Var(variable) => self.bind(decls, variable.id, from),
            Pattern::Ctor(ctor) => {
                for argument in &ctor.args {
                    self.pattern(decls, argument, from);
                }
            }
            Pattern::Record(record) => {
                for field in &record.fields {
                    self.pattern(decls, &field.pattern, from);
                }
            }
            Pattern::List(list) => {
                for element in list.before.iter().chain(&list.after) {
                    self.pattern(decls, element, from);
                }
                if let Some(rest) = &list.rest {
                    self.bind(decls, rest.id, from);
                }
            }
            Pattern::Wildcard(_)
            | Pattern::Unit(_)
            | Pattern::Lit(_)
            | Pattern::Range(_)
            | Pattern::Error(_) => {}
        }
    }

    fn if_expr(&mut self, decls: &Decls<'_>, if_expr: &IfExpr, owner: FlowNode) {
        // 条件の値は合流へ流さない。呼出しの由来の対応付けのためだけに辿る。
        self.expr(decls, &if_expr.cond, owner);
        let result = FlowNode::Expr(if_expr.id);
        self.block(decls, &if_expr.then_block, result, owner);
        match &if_expr.else_branch {
            Some(ElseBranch::Block(block)) => self.block(decls, block, result, owner),
            Some(ElseBranch::If(other)) => {
                self.if_expr(decls, other, owner);
                self.edge(FlowNode::Expr(other.id), result);
            }
            None => {}
        }
    }

    fn call(&mut self, decls: &Decls<'_>, call: &CallExpr, result: NodeId, piped: Option<NodeId>) {
        let mut args: Vec<(Option<String>, NodeId)> = Vec::new();
        let mut callables: Vec<FlowNode> = Vec::new();
        let mut argument_nodes: Vec<NodeId> = Vec::new();
        let mut holes: Vec<FlowNode> = Vec::new();
        if let Some(piped) = piped {
            if !call
                .args
                .iter()
                .any(|argument| argument.placeholder().is_some())
            {
                args.push((None, piped));
            }
            argument_nodes.push(piped);
        }
        for argument in &call.args {
            let name = match argument {
                Arg::Named(named) => Some(named.name.text.clone()),
                Arg::Expr(_) | Arg::Placeholder(_) => None,
            };
            if let Some(expression) = argument.expr() {
                args.push((name, expression.id()));
                argument_nodes.push(expression.id());
                if let Some(params) = self.callable_params(decls, expression) {
                    callables.extend(params);
                }
            } else {
                // 穴にはパイプの左辺の値が入る。左辺の無い部分適用の穴には穴自身の
                // 節点を置き、穴から呼出しの結果へ流す。
                let hole = argument
                    .placeholder()
                    .map_or(call.id, |placeholder| placeholder.id);
                args.push((name, piped.unwrap_or(hole)));
                if piped.is_none() {
                    let hole = FlowNode::Expr(hole);
                    self.edge(hole, FlowNode::Expr(result));
                    holes.push(hole);
                }
            }
        }
        if !holes.is_empty() {
            self.callables.insert(call.id, holes);
        }
        let mut targets = callables.clone();
        if let Expr::Name(name) = strip(&call.callee) {
            if let Some(binding) = decls.reference(name.id)
                && let Some(params) = self.bound_callables.get(&binding)
            {
                targets.extend(params.iter().copied());
            }
            self.calls.insert(
                name.id,
                CallInfo {
                    result,
                    args,
                    callables,
                },
            );
        }
        if !targets.is_empty() {
            // 引数の数とラムダの引数の数の積にせず、呼出しごとの中継点を一つ置く。
            let relay = FlowNode::Relay(result);
            for node in &argument_nodes {
                self.edge(FlowNode::Expr(*node), relay);
            }
            for target in &targets {
                self.edge(relay, *target);
            }
        }
    }

    fn expr(&mut self, decls: &Decls<'_>, expression: &Expr, owner: FlowNode) {
        let me = FlowNode::Expr(expression.id());
        macro_rules! sub {
            ($child:expr) => {{
                self.expr(decls, $child, owner);
                self.edge(FlowNode::Expr($child.id()), me);
            }};
        }
        match expression {
            Expr::Name(name) => {
                if let Some(binding) = decls.reference(name.id) {
                    self.edge(FlowNode::Binding(binding), me);
                }
            }
            Expr::Paren(paren) => sub!(&paren.inner),
            Expr::Interp(interp) => {
                for segment in &interp.segments {
                    sub!(&segment.expr);
                }
            }
            Expr::List(list) => {
                for element in &list.elems {
                    match element {
                        ListElem::Expr(element) => sub!(element),
                        ListElem::Spread(spread) => sub!(&spread.expr),
                    }
                }
            }
            Expr::Call(call) => {
                sub!(&call.callee);
                for argument in &call.args {
                    if let Some(expression) = argument.expr() {
                        sub!(expression);
                    }
                }
                self.call(decls, call, call.id, None);
            }
            Expr::Record(record) => {
                if let Some(base) = &record.base {
                    sub!(&**base);
                }
                for field in &record.fields {
                    sub!(&field.value);
                }
            }
            Expr::Binary(binary) => {
                sub!(&binary.lhs);
                sub!(&binary.rhs);
            }
            Expr::Unary(unary) => sub!(&unary.operand),
            Expr::Pipe(pipe) => {
                self.expr(decls, &pipe.lhs, owner);
                self.edge(FlowNode::Expr(pipe.lhs.id()), me);
                let rhs = strip(&pipe.rhs);
                match rhs {
                    Expr::Call(call) => {
                        self.expr(decls, &call.callee, owner);
                        self.edge(FlowNode::Expr(call.callee.id()), me);
                        for argument in &call.args {
                            if let Some(expression) = argument.expr() {
                                self.expr(decls, expression, owner);
                                self.edge(FlowNode::Expr(expression.id()), me);
                            }
                        }
                        // パイプの右辺の呼出しはここで一度だけ登録する。
                        self.call(decls, call, pipe.id, Some(pipe.lhs.id()));
                    }
                    Expr::Name(name) => {
                        self.expr(decls, &pipe.rhs, owner);
                        self.edge(FlowNode::Expr(pipe.rhs.id()), me);
                        let args = vec![(None, pipe.lhs.id())];
                        self.calls.insert(
                            name.id,
                            CallInfo {
                                result: pipe.id,
                                args,
                                callables: Vec::new(),
                            },
                        );
                        if let Some(binding) = decls.reference(name.id)
                            && let Some(params) = self.bound_callables.get(&binding).cloned()
                        {
                            let relay = FlowNode::Relay(pipe.id);
                            self.edge(FlowNode::Expr(pipe.lhs.id()), relay);
                            for target in params {
                                self.edge(relay, target);
                            }
                        }
                    }
                    Expr::Lit(_)
                    | Expr::Interp(_)
                    | Expr::Unit(_)
                    | Expr::Paren(_)
                    | Expr::List(_)
                    | Expr::Record(_)
                    | Expr::Binary(_)
                    | Expr::Unary(_)
                    | Expr::Pipe(_)
                    | Expr::Lambda(_)
                    | Expr::If(_)
                    | Expr::Match(_)
                    | Expr::Return(_)
                    | Expr::Try(_)
                    | Expr::Block(_)
                    | Expr::Lazy(_)
                    | Expr::With(_)
                    | Expr::Handle(_)
                    | Expr::Resume(_)
                    | Expr::Error(_) => {
                        self.expr(decls, &pipe.rhs, owner);
                        self.edge(FlowNode::Expr(pipe.rhs.id()), me);
                    }
                }
            }
            Expr::If(if_expr) => self.if_expr(decls, if_expr, owner),
            Expr::Match(match_expr) => {
                self.expr(decls, &match_expr.scrutinee, owner);
                for arm in &match_expr.arms {
                    for pattern in &arm.patterns {
                        self.pattern(decls, pattern, FlowNode::Expr(match_expr.scrutinee.id()));
                    }
                    // ガードの値は合流へ流さない。
                    if let Some(guard) = &arm.guard {
                        self.expr(decls, guard, owner);
                    }
                    self.block(decls, &arm.body, me, owner);
                }
            }
            Expr::Lambda(lambda) => {
                let mut params = Vec::new();
                for parameter in &lambda.params {
                    if let Some(binding) = decls.binding(parameter.id) {
                        params.push(FlowNode::Binding(binding));
                    } else {
                        params.push(FlowNode::Expr(parameter.id));
                    }
                }
                self.callables.insert(lambda.id, params);
                self.block(decls, &lambda.body, me, me);
            }
            Expr::Return(ret) => {
                self.expr(decls, &ret.value, owner);
                self.edge(FlowNode::Expr(ret.value.id()), owner);
            }
            Expr::Try(try_expr) => {
                sub!(&try_expr.value);
                if let TryAction::Die {
                    message: Some(message),
                    ..
                } = &try_expr.action
                {
                    self.expr(decls, message, owner);
                }
            }
            Expr::Block(block) => self.block(decls, &block.body, me, owner),
            Expr::Lazy(lazy) => self.block(decls, &lazy.body, me, me),
            Expr::With(with) => {
                for bind in &with.binds {
                    self.expr(decls, &bind.value, owner);
                    self.bind(decls, bind.id, FlowNode::Expr(bind.value.id()));
                }
                self.block(decls, &with.body, me, owner);
            }
            Expr::Handle(handle) => {
                self.block(decls, &handle.body, me, owner);
                for clause in &handle.clauses {
                    self.block(decls, &clause.body, me, owner);
                }
            }
            Expr::Resume(resume) => sub!(&resume.value),
            Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
        }
    }

    fn reach(
        &self,
        edges: &BTreeMap<FlowNode, Vec<FlowNode>>,
        at: &[FlowNode],
    ) -> BTreeSet<FlowNode> {
        let mut seen = BTreeSet::new();
        let mut pending = Vec::new();
        for node in at {
            if seen.insert(*node) {
                pending.push(*node);
            }
        }
        while let Some(node) = pending.pop() {
            if let Some(next) = edges.get(&node) {
                for next in next {
                    if seen.insert(*next) {
                        pending.push(*next);
                    }
                }
            }
        }
        seen
    }

    /// 位置から流れる先と、位置へ流れ込む元の和。再帰せずに辿る。
    pub(super) fn related(&self, at: &[FlowNode]) -> BTreeSet<FlowNode> {
        let mut related = self.reach(&self.fwd, at);
        related.extend(self.reach(&self.bwd, at));
        related
    }

    /// 型引数の位置の節点。呼出しの結果と、引数に書いたラムダの引数。
    pub(super) fn type_arg_position(&self, head: NodeId) -> Option<Vec<FlowNode>> {
        let info = self.calls.get(&head)?;
        let mut at = Vec::with_capacity(info.callables.len().saturating_add(1));
        at.push(FlowNode::Expr(info.result));
        at.extend(info.callables.iter().copied());
        Some(at)
    }

    pub(super) fn lambda_param_position(&self, lambda: NodeId, index: u32) -> Option<FlowNode> {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.callables.get(&lambda)?.get(index).copied())
    }

    /// 直接の呼出しの頭の関数型の引数に対応する、呼出しの引数の式の節点。
    pub(super) fn call_argument_origin(
        &self,
        head: NodeId,
        index: usize,
        name: Option<&str>,
    ) -> Option<NodeId> {
        let info = self.calls.get(&head)?;
        let named = info.args.iter().any(|(name, _)| name.is_some());
        let hit = if named && name.is_some() {
            info.args
                .iter()
                .find(|(arg_name, _)| arg_name.as_deref() == name)
                .or_else(|| {
                    info.args
                        .get(index)
                        .filter(|(arg_name, _)| arg_name.is_none())
                })
        } else {
            info.args.get(index)
        };
        Some(hit.map_or(info.result, |(_, node)| *node))
    }
}
