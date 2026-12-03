//! ScopeLower の局所解析が辿る部分だけを、番号を持たない命令列へ写す。
//! （設計書 02-05「Inputs for mandatory Scope checking」）。
//! 番号は input の一つの走査が与え、ここでは数え直さない。

use super::*;
use crate::base::BindingMap;
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::*;
use crate::types::Scheme;

#[derive(Clone, Debug)]
pub(super) enum Argument {
    String(std::sync::Arc<str>),
    Integer(i64),
    Constant(BindingId),
    Local(BindingId),
    Projection(BindingId),
    Other,
}

fn direct_head(expr: &Expr, resolved: &ResolveOutput, schemes: &BindingMap<Scheme>) -> bool {
    if let Expr::Name(n) = expr
        && let Some(binding) = resolved.refs.get(n.id)
    {
        resolved.bindings.get(*binding).is_some_and(|b| {
            // 登録済みの操作は表層の primName、利用者の操作は opName である。
            matches!(
                b.kind,
                BindingKind::Fn
                    | BindingKind::ImplFn { .. }
                    | BindingKind::BuiltinFn(_)
                    | BindingKind::Field { .. }
            ) || resolved.builtin_ops.get(*binding).is_some()
        }) && schemes
            .get(*binding)
            .is_some_and(|s| s.class_constraints.is_empty())
    } else {
        false
    }
}

pub(super) fn argument(
    expr: &Expr,
    resolved: &ResolveOutput,
    schemes: &BindingMap<Scheme>,
) -> Argument {
    match expr {
        Expr::Lit(LitExpr {
            lit: Literal::Str(s),
            ..
        }) => Argument::String(s.as_str().into()),
        Expr::Lit(LitExpr {
            lit: Literal::Int { radix, digits },
            ..
        }) => i64::from_str_radix(digits, *radix).map_or(Argument::Other, Argument::Integer),
        Expr::Unary(u) if u.op == UnOp::Neg => {
            if let Expr::Lit(LitExpr {
                lit: Literal::Int { radix, digits },
                ..
            }) = u.operand.as_ref()
            {
                i128::from_str_radix(digits, *radix)
                    .ok()
                    .and_then(|n| n.checked_neg())
                    .and_then(|n| i64::try_from(n).ok())
                    .map_or(Argument::Other, Argument::Integer)
            } else {
                Argument::Other
            }
        }
        Expr::Name(n) => resolved
            .refs
            .get(n.id)
            .and_then(|b| resolved.bindings.get(*b).map(|d| (*b, d.kind)))
            .map_or(Argument::Other, |(b, k)| match k {
                BindingKind::Const => Argument::Constant(b),
                BindingKind::Local(_) => Argument::Local(b),
                BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Data
                | BindingKind::BuiltinType(_)
                | BindingKind::Alias
                | BindingKind::ExternalType
                | BindingKind::Record
                | BindingKind::Field { .. }
                | BindingKind::Ctor { .. }
                | BindingKind::Tester { .. }
                | BindingKind::Trait
                | BindingKind::Method { .. }
                | BindingKind::Effect
                | BindingKind::BuiltinEffect(_)
                | BindingKind::Op { .. }
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::RangeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RefinementBinder => Argument::Other,
            }),
        Expr::Call(c) if c.args.len() == 1 => {
            // projectRule.transfer は none である。同定の有無によらず、射影の値は未知だが、
            // 引数の読み取りと適用の計上点は lowerArg の proj として残す。
            let direct = direct_head(&c.callee, resolved, schemes);
            if direct
                && let Some(Expr::Name(n)) = c.args.first().and_then(Arg::expr)
                && let Some(b) = resolved.refs.get(n.id)
                && resolved
                    .bindings
                    .get(*b)
                    .is_some_and(|b| matches!(b.kind, BindingKind::Local(_)))
            {
                Argument::Projection(*b)
            } else {
                Argument::Other
            }
        }
        Expr::Lit(_)
        | Expr::Unary(_)
        | Expr::Call(_)
        | Expr::Interp(_)
        | Expr::Unit(_)
        | Expr::Paren(_)
        | Expr::List(_)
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
        | Expr::Error(_) => Argument::Other,
    }
}

/// 局所解析の命令。`at_only` の命令は At の成功値の解析だけが辿り、旧の由来の解析は飛ばす。
/// 旧の解析（Lean の `ScopeLower`）は式の内側の At の段を辿らないためである
/// （設計書 02-05「Inputs for mandatory Scope checking」）。
pub(super) enum Instruction {
    Record(NodeId),
    ReadAt {
        node: NodeId,
        pipe: Option<Argument>,
    },
    Stop(ScopeInputStop),
    Save {
        at_only: bool,
    },
    Restore {
        at_only: bool,
    },
    Enter {
        bindings: Vec<Option<BindingId>>,
        at_only: bool,
    },
    Leave {
        at_only: bool,
    },
    Bind {
        binding: Option<BindingId>,
        rhs: Option<NodeId>,
        alias: bool,
        call: Option<Vec<Argument>>,
        at_only: bool,
    },
    Ok {
        binding: Option<BindingId>,
        scrutinee: BindingId,
        at_only: bool,
    },
}

impl Instruction {
    /// At の成功値の解析だけが辿る命令か。
    pub(super) fn at_only(&self) -> bool {
        match self {
            Self::Save { at_only }
            | Self::Restore { at_only }
            | Self::Enter { at_only, .. }
            | Self::Leave { at_only }
            | Self::Bind { at_only, .. }
            | Self::Ok { at_only, .. } => *at_only,
            Self::Record(_) | Self::ReadAt { .. } | Self::Stop(_) => false,
        }
    }
}

#[derive(Default)]
pub(super) struct Program {
    pub code: Vec<Instruction>,
    pub arguments: std::collections::BTreeMap<NodeId, Vec<Argument>>,
}

/// At の成功値の解析が式の内側のブロックを辿る様式（Lean の `AtScopeLower.Mode`）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum AtMode {
    /// 通常の様式。bind の At と明示拡大を追跡し、子の式も通常の様式で辿る。
    Normal,
    /// 式の内側のブロック。bind の転送を作らない。
    At,
    /// 式の内側の本体（ラムダ・Lazy・handle の保護本体）。bind を追跡し、子の式は At で辿る。
    AtBind,
}

enum Work<'a> {
    Expr(&'a Expr),
    AtExpr(&'a Expr, bool),
    AtPipeRight(&'a Expr, &'a Expr),
    AtBlock(&'a Block, AtMode),
    AtWith(&'a WithExpr, usize),
    Block(&'a Block),
    Conditional(&'a IfExpr),
    With(&'a WithExpr, usize),
    Emit(Instruction),
}

struct Lower<'a> {
    resolved: &'a ResolveOutput,
    schemes: &'a BindingMap<Scheme>,
    code: Vec<Instruction>,
    work: Vec<(Work<'a>, u32)>,
}

impl<'a> Lower<'a> {
    fn read_at_call(&mut self, call: &CallExpr, pipe: Option<&Expr>) {
        if let Expr::Name(name) = call.callee.as_ref()
            && let Some(binding) = self.resolved.refs.get(name.id).copied()
            && (Some(binding) == self.resolved.stdlib("Benitoite.Scope.pathInValue")
                || Some(binding) == self.resolved.stdlib("Benitoite.Scope.widenPathIn"))
            // 部分適用と不正な引数は直接の ScopeCall ではないため、読み取り位置も作らない。
            && self.resolved.builder_calls.get(call.id).is_none()
            && match (pipe, call.args.as_slice()) {
                (Some(_), []) | (None, [Arg::Expr(_)]) => true,
                (None, [Arg::Named(argument)]) => {
                    self.schemes.get(binding).is_some_and(|scheme| {
                        scheme.param_names.first() == Some(&argument.name.text)
                    })
                }
                _ => false,
            }
        {
            self.code.push(Instruction::ReadAt {
                node: call.id,
                pipe: pipe.map(|expr| argument(expr, self.resolved, self.schemes)),
            });
        }
    }

    // 式の内側は At の成功値の解析だけが辿り、旧 API の factFree と記録を変えない。
    // 辿り方は Lean の `AtScopeLower.lowerExpr` に合わせる。`ordinary` はその引数と同じく、
    // 子のブロックを通常の様式（新しい At と明示拡大の bind を追跡する）で辿るかを表す
    // （設計書 02-05「Inputs for mandatory Scope checking」）。
    #[inline(never)]
    fn at_expression(&mut self, expr: &'a Expr, ordinary: bool, depth: u32) {
        let block_mode = if ordinary { AtMode::Normal } else { AtMode::At };
        let body_mode = if ordinary {
            AtMode::Normal
        } else {
            AtMode::AtBind
        };
        match expr {
            Expr::Call(call) => {
                self.read_at_call(call, None);
                if self.at_special_call(call, depth) {
                    return;
                }
                for arg in call.args.iter().rev().filter_map(Arg::expr) {
                    self.later(Work::AtExpr(arg, ordinary), depth);
                }
                self.later(Work::AtExpr(&call.callee, ordinary), depth);
            }
            Expr::Resume(resume) => self.later(Work::AtExpr(&resume.value, false), depth),
            Expr::Paren(p) => self.later(Work::AtExpr(&p.inner, ordinary), depth),
            Expr::Return(r) => self.later(Work::AtExpr(&r.value, ordinary), depth),
            Expr::Match(m) => {
                let scrutinee = self.local_scrutinee(&m.scrutinee);
                for arm in m.arms.iter().rev() {
                    self.later(Work::Emit(Instruction::Restore { at_only: true }), depth);
                    self.later(Work::AtBlock(&arm.body, block_mode), depth);
                    if let Some(guard) = &arm.guard {
                        self.later(Work::AtExpr(guard, ordinary), depth);
                    }
                    if let Some((scrutinee, binding)) = self.success_binding(scrutinee, arm) {
                        self.later(
                            Work::Emit(Instruction::Ok {
                                binding,
                                scrutinee,
                                at_only: true,
                            }),
                            depth,
                        );
                    }
                    self.later(Work::Emit(Instruction::Save { at_only: true }), depth);
                }
                self.later(Work::AtExpr(&m.scrutinee, ordinary), depth);
            }
            Expr::Block(b) => self.at_scoped_block(&b.body, block_mode, depth),
            Expr::If(i) => self.at_conditional(i, ordinary, depth),
            Expr::List(l) => {
                for element in l.elems.iter().rev() {
                    self.later(
                        Work::AtExpr(
                            match element {
                                ListElem::Expr(e) => e,
                                ListElem::Spread(s) => &s.expr,
                            },
                            false,
                        ),
                        depth,
                    );
                }
            }
            Expr::Record(r) => {
                for field in r.fields.iter().rev() {
                    self.later(Work::AtExpr(&field.value, false), depth);
                }
                if let Some(base) = &r.base {
                    self.later(Work::AtExpr(base, false), depth);
                }
            }
            Expr::Binary(b) => {
                self.later(Work::AtExpr(&b.rhs, false), depth);
                self.later(Work::AtExpr(&b.lhs, false), depth);
            }
            Expr::Unary(u) => self.later(Work::AtExpr(&u.operand, false), depth),
            Expr::Interp(i) => {
                for segment in i.segments.iter().rev() {
                    self.later(Work::AtExpr(&segment.expr, false), depth);
                }
            }
            Expr::Pipe(pipe) => {
                self.later(Work::AtPipeRight(&pipe.rhs, &pipe.lhs), depth);
                self.later(Work::AtExpr(&pipe.lhs, false), depth);
            }
            Expr::Try(attempt) => {
                if let TryAction::Die {
                    message: Some(message),
                    ..
                } = &attempt.action
                {
                    self.later(Work::AtExpr(message, false), depth);
                }
                self.later(Work::AtExpr(&attempt.value, false), depth);
            }
            // ラムダの局所の束縛からだけ由来を得る。外側の事実は通常の Enter で忘れる。
            Expr::Lambda(lambda) => self.at_body(
                &lambda.body,
                lambda
                    .params
                    .iter()
                    .map(|param| self.binding(param.id))
                    .collect(),
                body_mode,
                depth,
            ),
            Expr::Lazy(lazy) => self.at_body(&lazy.body, Vec::new(), body_mode, depth),
            // 保護本体は入口の様式、操作節は通常の様式で辿る（Lean の lowerClauses）。
            Expr::Handle(handle) => {
                for clause in handle.clauses.iter().rev() {
                    let bindings = self.clause_bindings(clause);
                    self.at_body(&clause.body, bindings, AtMode::Normal, depth);
                }
                self.at_body(&handle.body, Vec::new(), body_mode, depth);
            }
            // 束縛の値は外の様式、本体は通常の様式で辿る。復帰なので外の事実は残る。
            Expr::With(with) => self.at_with(with, 0, ordinary, depth),
            Expr::Error(error) => self
                .code
                .push(Instruction::Stop(ScopeInputStop::MissingInput(error.id))),
            // その他の形へ転送の規則を増やさない。
            Expr::Lit(_) | Expr::Name(_) | Expr::Unit(_) => (),
        }
    }

    /// ビルダーの演算、構築子・レコードの呼び出し、穴のある部分適用の引数を、外の様式によらず
    /// At の様式で辿る（Lean の builderOp・conCall・record・partialCall・partialCon）。部分適用は
    /// 呼び先も辿る。これらに当たれば真を返す。普通の呼び出しだけが外の様式を引き継ぐ。
    fn at_special_call(&mut self, call: &'a CallExpr, depth: u32) -> bool {
        let builder = self.resolved.builder_calls.get(call.id).is_some();
        let constructor = matches!(call.callee.as_ref(), Expr::Name(n) if self.resolved.binding_of_ref(n.id)
            .is_some_and(|b| matches!(b.kind, BindingKind::Ctor { .. } | BindingKind::Record)));
        let partial = call.args.iter().any(|a| a.expr().is_none());
        if !(builder || constructor || partial) {
            return false;
        }
        for arg in call.args.iter().rev().filter_map(Arg::expr) {
            self.later(Work::AtExpr(arg, false), depth);
        }
        if partial && !builder && !constructor {
            self.later(Work::AtExpr(&call.callee, false), depth);
        }
        true
    }

    /// 外の状態へ戻るブロック（Lean の `Plan.restore`）。
    fn at_scoped_block(&mut self, block: &'a Block, mode: AtMode, depth: u32) {
        self.later(Work::Emit(Instruction::Restore { at_only: true }), depth);
        self.later(Work::AtBlock(block, mode), depth);
        self.later(Work::Emit(Instruction::Save { at_only: true }), depth);
    }

    /// 由来を忘れる本体の境界（Lean の `Plan.enter`）。
    fn at_body(
        &mut self,
        block: &'a Block,
        bindings: Vec<Option<BindingId>>,
        mode: AtMode,
        depth: u32,
    ) {
        self.later(Work::Emit(Instruction::Leave { at_only: true }), depth);
        self.later(Work::AtBlock(block, mode), depth);
        self.later(
            Work::Emit(Instruction::Enter {
                bindings,
                at_only: true,
            }),
            depth,
        );
    }

    /// `with` の i 番目の束縛。二つ目以降は、前の束縛の本体の中の入れ子の `with` に当たるので、
    /// 通常の様式で辿る。
    fn at_with(&mut self, with: &'a WithExpr, index: usize, ordinary: bool, depth: u32) {
        let Some(bind) = with.binds.get(index) else {
            return;
        };
        self.later(Work::Emit(Instruction::Restore { at_only: true }), depth);
        if index.saturating_add(1) < with.binds.len() {
            self.later(Work::AtWith(with, index.saturating_add(1)), depth);
        } else {
            self.later(Work::AtBlock(&with.body, AtMode::Normal), depth);
        }
        self.later(
            Work::Emit(Instruction::Bind {
                binding: self.binding(bind.id),
                rhs: None,
                alias: false,
                call: None,
                at_only: true,
            }),
            depth,
        );
        self.later(Work::Emit(Instruction::Save { at_only: true }), depth);
        self.later(Work::AtExpr(&bind.value, ordinary), depth);
    }

    fn at_conditional(&mut self, conditional: &'a IfExpr, ordinary: bool, depth: u32) {
        // else-if の連なりも明示の作業列へ置き、Rust の再帰を増やさない。
        // 条件、then、次の条件の順に辿る（Lean の ite・elseIf）。
        let mode = if ordinary { AtMode::Normal } else { AtMode::At };
        let mut chain = Vec::new();
        let mut otherwise = None;
        let mut current = conditional;
        loop {
            chain.push(current);
            match &current.else_branch {
                Some(ElseBranch::If(next)) => current = next,
                Some(ElseBranch::Block(block)) => {
                    otherwise = Some(block);
                    break;
                }
                None => break,
            }
        }
        if let Some(block) = otherwise {
            self.at_scoped_block(block, mode, depth);
        }
        for current in chain.into_iter().rev() {
            self.at_scoped_block(&current.then_block, mode, depth);
            self.later(Work::AtExpr(&current.cond, ordinary), depth);
        }
    }

    /// 操作節の本体の入口の位置。辞書、引数、継続の順。Fail も失敗値と再開しない継続の二位置を持つ。
    fn clause_bindings(&self, clause: &HandleClause) -> Vec<Option<BindingId>> {
        let op = self.resolved.refs.get(clause.op.id).copied();
        let dictionaries = op
            .and_then(|b| self.schemes.get(b))
            .map_or(0, |s| s.class_constraints.len());
        std::iter::repeat_n(None, dictionaries)
            .chain(clause.params.iter().map(|p| self.binding(p.id)))
            .chain(std::iter::once(None))
            .collect()
    }

    fn local_scrutinee(&self, expr: &Expr) -> Option<BindingId> {
        if let Expr::Name(name) = expr {
            self.resolved.refs.get(name.id).copied().filter(|binding| {
                self.resolved
                    .bindings
                    .get(*binding)
                    .is_some_and(|info| matches!(info.kind, BindingKind::Local(_)))
            })
        } else {
            None
        }
    }

    fn success_binding(
        &self,
        scrutinee: Option<BindingId>,
        arm: &MatchArm,
    ) -> Option<(BindingId, Option<BindingId>)> {
        match (scrutinee, arm.patterns.as_slice()) {
            (Some(scrutinee), [Pattern::Ctor(constructor)])
                if self.resolved.refs.get(constructor.id).copied()
                    == self.resolved.stdlib("Benitoite.Result.Ok") =>
            {
                match constructor.args.as_slice() {
                    [Pattern::Var(variable)] => Some((scrutinee, self.binding(variable.id))),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn later(&mut self, work: Work<'a>, depth: u32) {
        self.work.push((work, depth.saturating_add(1)));
    }

    fn binding(&self, node: NodeId) -> Option<BindingId> {
        self.resolved
            .decls
            .get(node)
            .or_else(|| self.resolved.refs.get(node))
            .copied()
    }

    fn binders(&self, pattern: &Pattern) -> Vec<Option<BindingId>> {
        let mut result = Vec::new();
        enum Part<'p> {
            Pattern(&'p Pattern),
            Rest(NodeId),
        }
        let mut stack = vec![Part::Pattern(pattern)];
        while let Some(part) = stack.pop() {
            let p = match part {
                Part::Pattern(p) => p,
                Part::Rest(id) => {
                    result.push(self.binding(id));
                    continue;
                }
            };
            match p {
                Pattern::Var(p) => result.push(self.binding(p.id)),
                Pattern::Ctor(p) => stack.extend(p.args.iter().rev().map(Part::Pattern)),
                Pattern::Record(p) => {
                    let mut fields: Vec<_> = p.fields.iter().collect();
                    fields.sort_by_key(|f| {
                        self.resolved.binding_of_ref(f.id).and_then(|b| {
                            if let BindingKind::Field { index, .. } = b.kind {
                                Some(index)
                            } else {
                                None
                            }
                        })
                    });
                    stack.extend(fields.into_iter().rev().map(|f| Part::Pattern(&f.pattern)));
                }
                Pattern::List(p) => {
                    stack.extend(p.after.iter().rev().map(Part::Pattern));
                    if let Some(r) = &p.rest
                        && r.name.is_some()
                    {
                        stack.push(Part::Rest(r.id));
                    }
                    stack.extend(p.before.iter().rev().map(Part::Pattern));
                }
                Pattern::Wildcard(_)
                | Pattern::Lit(_)
                | Pattern::Unit(_)
                | Pattern::Range(_)
                | Pattern::Error(_) => (),
            }
        }
        result
    }

    fn unknown(&mut self, binding: Option<BindingId>, depth: u32) {
        self.later(
            Work::Emit(Instruction::Bind {
                binding,
                rhs: None,
                alias: false,
                call: None,
                at_only: false,
            }),
            depth,
        );
    }

    fn scoped(&mut self, work: Work<'a>, depth: u32) {
        self.later(Work::Emit(Instruction::Restore { at_only: false }), depth);
        self.later(work, depth);
        self.later(Work::Emit(Instruction::Save { at_only: false }), depth);
    }

    fn separate(&mut self, body: &'a Block, bindings: Vec<Option<BindingId>>, depth: u32) {
        self.later(Work::Emit(Instruction::Leave { at_only: false }), depth);
        self.later(Work::Block(body), depth);
        self.later(
            Work::Emit(Instruction::Enter {
                bindings,
                at_only: false,
            }),
            depth,
        );
    }

    fn block(&mut self, block: &'a Block, depth: u32) {
        for (i, stmt) in block.stmts.iter().enumerate().rev() {
            let (node, rhs) = match stmt {
                Stmt::Bind(b) if self.resolved.builder_binds.get(b.id).is_some() => {
                    self.unknown(self.binding(b.pattern.id()), depth);
                    continue;
                }
                Stmt::Bind(b) => {
                    if i.saturating_add(1) < block.stmts.len() {
                        if let Pattern::Var(v) = &b.pattern {
                            self.later(Work::Emit(Instruction::Bind {
                                binding: self.binding(v.id), rhs: Some(b.value.id()),
                                call: if let Expr::Call(c) = &b.value {
                                    let direct = direct_head(&c.callee, self.resolved, self.schemes);
                                    (direct && c.args.iter().all(|a| a.expr().is_some())).then(||
                                        c.args.iter().filter_map(Arg::expr).map(|e| argument(e, self.resolved, self.schemes)).collect())
                                } else { None },
                                alias: matches!(&b.value, Expr::Name(n) if self.resolved.binding_of_ref(n.id)
                                    .is_some_and(|b| matches!(b.kind, BindingKind::Local(_)))),
                                at_only: false,
                            }), depth);
                        } else {
                            for binding in self.binders(&b.pattern).into_iter().rev() {
                                self.unknown(binding, depth);
                            }
                        }
                    }
                    (b.id, &b.value)
                }
                Stmt::Expr(e) => (e.id(), e),
                Stmt::Error(_) => continue,
            };
            self.later(Work::Expr(rhs), depth);
            self.later(Work::Emit(Instruction::Record(node)), depth);
        }
    }

    // 式内のブロックと本体には旧 API の Record を置かず、様式が At でなければ bind の直接の結果を
    // At の解析だけで束縛する（Lean の `AtScopeLower.lowerBlock`）。式の内側を辿っても、
    // 旧検査の factFree に事実を追加しないためである。
    fn at_block(&mut self, block: &'a Block, mode: AtMode, depth: u32) {
        for (position, statement) in block.stmts.iter().enumerate().rev() {
            let expression = match statement {
                // ビルダーの bind は Lean の builderBind に当たり、値の式を持たない。通常の文の並びと
                // 同じく値を辿らない。
                Stmt::Bind(bind) if self.resolved.builder_binds.get(bind.id).is_some() => continue,
                Stmt::Bind(bind) => {
                    if mode != AtMode::At
                        && position.saturating_add(1) < block.stmts.len()
                        && let Pattern::Var(variable) = &bind.pattern
                    {
                        self.later(
                            Work::Emit(Instruction::Bind {
                                binding: self.binding(variable.id),
                                rhs: Some(bind.value.id()),
                                alias: false,
                                call: if let Expr::Call(call) = &bind.value {
                                    (direct_head(&call.callee, self.resolved, self.schemes)
                                        && call.args.iter().all(|arg| arg.expr().is_some()))
                                    .then(|| {
                                        call.args
                                            .iter()
                                            .filter_map(Arg::expr)
                                            .map(|expr| argument(expr, self.resolved, self.schemes))
                                            .collect()
                                    })
                                } else {
                                    None
                                },
                                at_only: true,
                            }),
                            depth,
                        );
                    }
                    &bind.value
                }
                Stmt::Expr(expr) => expr,
                Stmt::Error(error) => {
                    self.code
                        .push(Instruction::Stop(ScopeInputStop::MissingInput(error.id)));
                    break;
                }
            };
            self.later(Work::AtExpr(expression, mode == AtMode::Normal), depth);
        }
    }

    fn conditional(&mut self, e: &'a IfExpr, depth: u32) {
        match &e.else_branch {
            Some(ElseBranch::Block(b)) => self.scoped(Work::Block(b), depth),
            Some(ElseBranch::If(i)) => self.scoped(Work::Conditional(i), depth),
            None => (),
        }
        self.scoped(Work::Block(&e.then_block), depth);
        self.scoped(Work::Expr(&e.cond), depth);
    }

    fn with(&mut self, e: &'a WithExpr, i: usize, depth: u32) {
        let Some(b) = e.binds.get(i) else {
            return;
        };
        if i != 0 {
            self.code.push(Instruction::Record(b.id));
        }
        if i.saturating_add(1) < e.binds.len() {
            self.later(Work::With(e, i.saturating_add(1)), depth);
        } else {
            self.later(Work::Block(&e.body), depth);
        }
        self.unknown(self.binding(b.id), depth);
        self.scoped(Work::Expr(&b.value), depth);
    }

    fn expression(&mut self, e: &'a Expr, depth: u32) {
        match e {
            Expr::Paren(p) => self.scoped(Work::Expr(&p.inner), depth),
            Expr::Return(r) => self.scoped(Work::Expr(&r.value), depth),
            Expr::Call(c) => {
                self.read_at_call(c, None);
                if self.at_special_call(c, depth) {
                    return;
                }
                for a in c.args.iter().rev().filter_map(Arg::expr) {
                    self.scoped(Work::Expr(a), depth);
                }
                self.scoped(Work::Expr(&c.callee), depth);
            }
            Expr::Block(b) => self.scoped(Work::Block(&b.body), depth),
            Expr::If(i) => self.conditional(i, depth),
            Expr::With(w) => {
                self.later(Work::Emit(Instruction::Restore { at_only: false }), depth);
                self.later(Work::With(w, 0), depth);
                self.later(Work::Emit(Instruction::Save { at_only: false }), depth);
            }
            Expr::Match(m) => {
                let scrutinee = self.local_scrutinee(&m.scrutinee);
                for arm in m.arms.iter().rev() {
                    self.later(Work::Emit(Instruction::Restore { at_only: false }), depth);
                    self.later(Work::Block(&arm.body), depth);
                    if let Some(g) = &arm.guard {
                        self.scoped(Work::Expr(g), depth);
                    }
                    let success = self.success_binding(scrutinee, arm);
                    if let Some((scrutinee, binding)) = success {
                        self.later(
                            Work::Emit(Instruction::Ok {
                                binding,
                                scrutinee,
                                at_only: false,
                            }),
                            depth,
                        );
                    } else if let Some(p) = arm.patterns.first() {
                        for b in self.binders(p).into_iter().rev() {
                            self.unknown(b, depth);
                        }
                    }
                    self.later(Work::Emit(Instruction::Save { at_only: false }), depth);
                }
                self.scoped(Work::Expr(&m.scrutinee), depth);
            }
            Expr::Lambda(l) => self.separate(
                &l.body,
                l.params.iter().map(|p| self.binding(p.id)).collect(),
                depth,
            ),
            Expr::Lazy(l) => self.separate(&l.body, Vec::new(), depth),
            Expr::Handle(h) => {
                for c in h.clauses.iter().rev() {
                    let bindings = self.clause_bindings(c);
                    self.separate(&c.body, bindings, depth);
                }
                self.separate(&h.body, Vec::new(), depth);
            }
            // 旧 API の転送は増やさず、At の直接使用だけは式内からも読む。
            Expr::Interp(_)
            | Expr::List(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::Try(_) => {
                self.at_expression(e, false, depth);
            }
            // 旧の解析（Lean の ScopeLower.analyzeExpr）は resume の値を辿らない。At の解析だけが
            // At の様式で辿る（Lean の AtScopeLower.lowerExpr の .resume）。
            Expr::Resume(_) => self.at_expression(e, false, depth),
            Expr::Lit(_) | Expr::Name(_) | Expr::Unit(_) | Expr::Error(_) => (),
        }
    }
}

pub(super) fn collect(
    source: crate::typeck::source_input::BodySource<'_>,
    resolved: &ResolveOutput,
    schemes: &BindingMap<Scheme>,
) -> Vec<Instruction> {
    use crate::typeck::source_input::BodySource;
    let mut lower = Lower {
        resolved,
        schemes,
        code: Vec::new(),
        work: Vec::new(),
    };
    match source {
        BodySource::Constant(c) => {
            lower.code.push(Instruction::Record(c.id));
            lower.work.push((Work::Expr(&c.value), 0));
        }
        BodySource::Function { body, .. } => lower.work.push((Work::Block(body), 0)),
    }
    while let Some((work, depth)) = lower.work.pop() {
        // 収集が同じ深さで停止した入力は、解析の入口でも停止する。
        if depth > 4096 {
            lower.code.push(Instruction::Stop(ScopeInputStop::Depth));
            break;
        }
        match work {
            Work::Expr(e) => lower.expression(e, depth),
            Work::AtExpr(e, ordinary) => lower.at_expression(e, ordinary, depth),
            Work::AtPipeRight(expr, input) => {
                if let Expr::Call(call) = expr {
                    lower.read_at_call(call, Some(input));
                    for arg in call.args.iter().rev().filter_map(Arg::expr) {
                        lower.later(Work::AtExpr(arg, false), depth);
                    }
                    lower.later(Work::AtExpr(&call.callee, false), depth);
                } else {
                    lower.at_expression(expr, false, depth);
                }
            }
            Work::AtBlock(b, mode) => lower.at_block(b, mode, depth),
            Work::AtWith(w, index) => lower.at_with(w, index, true, depth),
            Work::Block(b) => lower.block(b, depth),
            Work::Conditional(i) => lower.conditional(i, depth),
            Work::With(w, i) => lower.with(w, i, depth),
            Work::Emit(i) => lower.code.push(i),
        }
    }
    lower.code
}
