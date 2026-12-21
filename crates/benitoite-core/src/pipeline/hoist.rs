//! 値でない引数を文の位置へ出す（設計書 02-05「Hoisting non-value arguments」、
//! 01-12「Elaborated surface syntax and surface typing」）。
//!
//! `bind`・`shadow` の右辺と `return` の値の頂上の呼び出しが、署名の結果型で値でない
//! 引数に対応する引数を読むとき、その引数を隠れた局所の束縛へ出し、呼び出しには
//! その局所を渡す。`bind x <- f(g(y))` は `bind $1 <- g(y)`、`bind x <- f($1)` になる。
//! 呼び出しの結果型の篩は値の局所を読むので、呼び出しの外へ出しても層を除かずに残る。
//!
//! 型検査・核の脱糖・交換の書き出しは、この段の後の同じ AST を読む。隠れた束縛は
//! 普通の `bind` の文であり、Lean の規則は変えない。条件は署名だけで決め、極性を
//! 問わない。条件付きで評価する位置や後で評価する位置（ラムダの本体、`if`・`match` の
//! 枝、`and`・`or` の右辺、部分適用）から、その位置の外へは出さない。
//!
//! `if`・`else if`・`match` の枝の末尾の式には、`return` の値と同じ規則を当て、出した束縛を
//! その枝のブロックの中の、末尾の式の直前に置く。呼び出しは枝の中で、元の順に一度だけ
//! 評価する。枝の末尾が式の `if`・`match` なら、内側の枝の末尾にも同じく当てる。
//! 枝の末尾の型は、型検査が枝のブロックの最後の文脈で期待の型と比べるので、末尾の篩は
//! 出した束縛を読んだまま残る（Lean の `coerceBlock` と同じ）。

use crate::base::{BindingId, BindingMap, IdGen, ModuleId, NodeId, Span};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{Binding, BindingKind, DeclSite, LocalKind, ResolveOutput};
use crate::syntax::ast::*;

/// 隠れた束縛の名前の頭。`$` は識別子に書けないので、利用者の名前と衝突しない。
/// 診断の表示は、この頭を持つ局所を名前の無い値として扱う。
pub const HIDDEN_PREFIX: char = '$';

/// 呼び出し先の署名のうち、この段が使うもの。
struct Signature {
    /// 宣言順の引数の名前
    names: Vec<String>,
    /// 結果型が引数を読むか（宣言順）
    reads: Vec<bool>,
}

enum Pending<'a> {
    Expr(&'a mut Expr),
    Block(&'a mut Block),
    /// `if`・`else if`・`match` の枝のブロック。末尾の式にも頂上の規則を当てる。
    Branch(&'a mut Block),
}

struct Hoister<'r> {
    resolved: &'r mut ResolveOutput,
    ids: &'r mut IdGen,
    signatures: BindingMap<Signature>,
    module: ModuleId,
    next: u32,
}

/// 利用者のモジュール（入口・利用者・依存のパッケージ）の本体に当てる。名前解決と位置の式の
/// 展開の後、型検査の前に呼ぶ。標準ライブラリと prelude の本体は書き換えない（標準の本体の
/// 交換と証明書の束を変えないため）。
#[doc(hidden)]
pub fn expand(
    modules: &ModuleTable,
    asts: &mut [Module],
    resolved: &mut ResolveOutput,
    ids: &mut IdGen,
) {
    let signatures = signatures(asts, resolved);
    let mut hoister = Hoister {
        resolved,
        ids,
        signatures,
        module: ModuleId(0),
        next: 0,
    };
    for (index, ast) in asts.iter_mut().enumerate() {
        hoister.module = ModuleId(u32::try_from(index).unwrap_or(u32::MAX));
        if modules
            .get(hoister.module)
            .is_none_or(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
        {
            continue;
        }
        let mut pending = Vec::new();
        for decl in &mut ast.decls {
            match &mut decl.item {
                Item::Fn(f) => {
                    if let Some(body) = &mut f.body {
                        pending.push(Pending::Block(body));
                    }
                }
                Item::Const(c) => pending.push(Pending::Expr(&mut c.value)),
                Item::Impl(i) => {
                    for f in &mut i.fns {
                        if let Some(body) = &mut f.decl.body {
                            pending.push(Pending::Block(body));
                        }
                    }
                }
                Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => {}
            }
        }
        while let Some(next) = pending.pop() {
            match next {
                Pending::Block(block) => hoister.block(block, false, &mut pending),
                Pending::Branch(block) => hoister.block(block, true, &mut pending),
                Pending::Expr(expr) => children(expr, &mut pending),
            }
        }
    }
}

/// 関数・型クラスのメソッド・エフェクトの操作の署名から、結果型が読む引数を集める。
/// 結果型の篩の述語と型の値引数の中で、引数の束縛を指す名前を探す。
fn signatures(asts: &[Module], resolved: &ResolveOutput) -> BindingMap<Signature> {
    let mut out = BindingMap::new();
    let mut add = |node: NodeId, params: &[Param], ret: &TypeExpr| {
        let Some(&binding) = resolved.decls.get(node) else {
            return;
        };
        let bindings: Vec<Option<BindingId>> = params
            .iter()
            .map(|p| resolved.decls.get(p.id).copied())
            .collect();
        let mut names = Vec::new();
        type_names(ret, &mut names);
        let reads = bindings
            .iter()
            .map(|param| {
                param.is_some_and(|param| {
                    names
                        .iter()
                        .any(|node| resolved.refs.get(*node) == Some(&param))
                })
            })
            .collect();
        out.insert(
            binding,
            Signature {
                names: params.iter().map(|p| p.name.text.clone()).collect(),
                reads,
            },
        );
    };
    for ast in asts {
        for decl in &ast.decls {
            match &decl.item {
                Item::Fn(f) => add(f.id, &f.params, &f.ret),
                Item::Trait(t) => {
                    for m in &t.methods {
                        add(m.id, &m.params, &m.ret);
                    }
                }
                Item::Effect(e) => {
                    for op in &e.ops {
                        add(op.id, &op.params, &op.ret);
                    }
                }
                Item::Const(_)
                | Item::Impl(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Error(_) => {}
            }
        }
    }
    out
}

/// 型式の中の値の名前（篩の述語と値引数）のノードを集める。
fn type_names(ty: &TypeExpr, out: &mut Vec<NodeId>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            TypeExpr::Named(n) => {
                pending.extend(n.args.iter());
                for arg in n.value_args.iter().flatten() {
                    match arg {
                        Arg::Expr(e) => expr_names(e, out),
                        Arg::Named(a) => {
                            if let ArgValue::Expr(e) = &a.value {
                                expr_names(e, out);
                            }
                        }
                        Arg::Placeholder(_) => {}
                    }
                }
            }
            TypeExpr::Fn(f) => {
                pending.extend(f.params.iter());
                pending.push(&f.ret);
            }
            TypeExpr::Paren(p) => pending.push(&p.inner),
            TypeExpr::Refined(r) => {
                pending.push(&r.base);
                expr_names(&r.pred, out);
            }
            TypeExpr::Error(_) => {}
        }
    }
}

/// 述語の式の中の名前のノードを集める。述語に書ける式は名前・リテラル・演算子・
/// 呼び出しに限られるが、取りこぼすと条件が狭くなるだけなので、ほかの式も辿る。
fn expr_names(e: &Expr, out: &mut Vec<NodeId>) {
    let mut pending = vec![e];
    while let Some(e) = pending.pop() {
        match e {
            Expr::Name(n) => out.push(n.id),
            Expr::Paren(p) => pending.push(&p.inner),
            Expr::Call(c) => {
                pending.push(&c.callee);
                for arg in &c.args {
                    match arg {
                        Arg::Expr(e) => pending.push(e),
                        Arg::Named(a) => {
                            if let ArgValue::Expr(e) = &a.value {
                                pending.push(e);
                            }
                        }
                        Arg::Placeholder(_) => {}
                    }
                }
            }
            Expr::Binary(b) => {
                pending.push(&b.lhs);
                pending.push(&b.rhs);
            }
            Expr::Unary(u) => pending.push(&u.operand),
            Expr::Pipe(p) => {
                pending.push(&p.lhs);
                pending.push(&p.rhs);
            }
            Expr::List(l) => {
                for element in &l.elems {
                    match element {
                        ListElem::Expr(e) => pending.push(e),
                        ListElem::Spread(s) => pending.push(&s.expr),
                    }
                }
            }
            Expr::Record(r) => {
                if let Some(base) = &r.base {
                    pending.push(base);
                }
                pending.extend(r.fields.iter().map(|f| &f.value));
            }
            Expr::Interp(i) => pending.extend(i.segments.iter().map(|s| &s.expr)),
            Expr::If(i) => pending.push(&i.cond),
            Expr::Lit(_)
            | Expr::Unit(_)
            | Expr::Match(_)
            | Expr::Lambda(_)
            | Expr::Return(_)
            | Expr::Try(_)
            | Expr::Block(_)
            | Expr::Lazy(_)
            | Expr::With(_)
            | Expr::Handle(_)
            | Expr::Resume(_)
            | Expr::Error(_) => {}
        }
    }
}

/// 引数の分類。
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgClass {
    /// 値の式か、評価が作用を持たない式（名前・リテラル・ラムダ・`lazy`・値のリスト）。出さない
    Pure,
    /// 文の位置へ出せる式
    Hoist,
    /// 出すと文脈の制限が変わる式（`return`・`resume`）。この呼び出しからは何も出さない
    Stop,
}

/// 引数の式を分類する。構成子の適用とレコードの構築は、引数が全て `Pure` なら作用を
/// 持たないので `Pure` とする（引数の位置の字面を読む警告（重複した鍵の W0403 など）の
/// 対象の形を変えない）。
fn classify(resolved: &ResolveOutput, e: &Expr) -> ArgClass {
    let pure = |e: &Expr| classify(resolved, e) == ArgClass::Pure;
    match e {
        Expr::Paren(p) => classify(resolved, &p.inner),
        Expr::Name(_) | Expr::Lit(_) | Expr::Unit(_) | Expr::Lambda(_) | Expr::Lazy(_) => {
            ArgClass::Pure
        }
        Expr::Unary(u) if u.op == UnOp::Neg && matches!(strip(&u.operand), Expr::Lit(_)) => {
            ArgClass::Pure
        }
        Expr::List(l)
            if l.elems
                .iter()
                .all(|element| matches!(element, ListElem::Expr(e) if pure(e))) =>
        {
            ArgClass::Pure
        }
        Expr::Call(c)
            if matches!(c.callee.as_ref(), Expr::Name(n)
                if resolved.refs.get(n.id).and_then(|b| resolved.bindings.get(*b))
                    .is_some_and(|b| matches!(b.kind, BindingKind::Ctor { .. })))
                && c.args.iter().all(|arg| match arg {
                    Arg::Expr(e) => pure(e),
                    Arg::Named(a) => matches!(&a.value, ArgValue::Expr(e) if pure(e)),
                    Arg::Placeholder(_) => false,
                }) =>
        {
            ArgClass::Pure
        }
        Expr::Record(r) if r.base.is_none() && r.fields.iter().all(|f| pure(&f.value)) => {
            ArgClass::Pure
        }
        Expr::Return(_) | Expr::Resume(_) | Expr::Error(_) => ArgClass::Stop,
        Expr::Interp(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::If(_)
        | Expr::Match(_)
        | Expr::Try(_)
        | Expr::Block(_)
        | Expr::With(_)
        | Expr::Handle(_) => ArgClass::Hoist,
    }
}

/// 式が呼出し（パイプの適用を含む）を含むか。演算子の被演算子を出す条件に使う。
fn contains_call(e: &Expr) -> bool {
    let mut pending = vec![e];
    while let Some(e) = pending.pop() {
        match e {
            Expr::Call(_) | Expr::Pipe(_) => return true,
            Expr::Paren(p) => pending.push(&p.inner),
            Expr::Binary(b) => {
                pending.push(&b.lhs);
                pending.push(&b.rhs);
            }
            Expr::Unary(u) => pending.push(&u.operand),
            Expr::List(l) => {
                for element in &l.elems {
                    match element {
                        ListElem::Expr(e) => pending.push(e),
                        ListElem::Spread(s) => pending.push(&s.expr),
                    }
                }
            }
            Expr::Record(r) => {
                if let Some(base) = &r.base {
                    pending.push(base);
                }
                pending.extend(r.fields.iter().map(|f| &f.value));
            }
            Expr::Interp(i) => pending.extend(i.segments.iter().map(|s| &s.expr)),
            Expr::If(i) => {
                let mut current = Some(i);
                while let Some(i) = current.take() {
                    pending.push(&i.cond);
                    pending.extend(i.then_block.stmts.iter().filter_map(|stmt| match stmt {
                        Stmt::Bind(b) => Some(&b.value),
                        Stmt::Expr(e) => Some(e),
                        Stmt::Error(_) => None,
                    }));
                    match &i.else_branch {
                        Some(ElseBranch::Block(b)) => {
                            pending.extend(b.stmts.iter().filter_map(|stmt| match stmt {
                                Stmt::Bind(b) => Some(&b.value),
                                Stmt::Expr(e) => Some(e),
                                Stmt::Error(_) => None,
                            }));
                        }
                        Some(ElseBranch::If(e)) => current = Some(e),
                        None => {}
                    }
                }
            }
            Expr::Match(m) => {
                pending.push(&m.scrutinee);
                for arm in &m.arms {
                    if let Some(guard) = &arm.guard {
                        pending.push(guard);
                    }
                    pending.extend(arm.body.stmts.iter().filter_map(|stmt| match stmt {
                        Stmt::Bind(b) => Some(&b.value),
                        Stmt::Expr(e) => Some(e),
                        Stmt::Error(_) => None,
                    }));
                }
            }
            Expr::Lambda(l) => {
                pending.extend(l.body.stmts.iter().filter_map(|stmt| match stmt {
                    Stmt::Bind(b) => Some(&b.value),
                    Stmt::Expr(e) => Some(e),
                    Stmt::Error(_) => None,
                }));
            }
            Expr::Return(r) => pending.push(&r.value),
            Expr::Resume(r) => pending.push(&r.value),
            Expr::Try(t) => {
                pending.push(&t.value);
                if let TryAction::Die {
                    message: Some(message),
                    ..
                } = &t.action
                {
                    pending.push(message);
                }
            }
            Expr::Block(b) => {
                pending.extend(b.body.stmts.iter().filter_map(|stmt| match stmt {
                    Stmt::Bind(b) => Some(&b.value),
                    Stmt::Expr(e) => Some(e),
                    Stmt::Error(_) => None,
                }));
            }
            Expr::Lazy(l) => {
                pending.extend(l.body.stmts.iter().filter_map(|stmt| match stmt {
                    Stmt::Bind(b) => Some(&b.value),
                    Stmt::Expr(e) => Some(e),
                    Stmt::Error(_) => None,
                }));
            }
            Expr::With(w) => {
                pending.extend(w.binds.iter().map(|b| &b.value));
                pending.extend(w.body.stmts.iter().filter_map(|stmt| match stmt {
                    Stmt::Bind(b) => Some(&b.value),
                    Stmt::Expr(e) => Some(e),
                    Stmt::Error(_) => None,
                }));
            }
            Expr::Handle(h) => {
                pending.extend(h.body.stmts.iter().filter_map(|stmt| match stmt {
                    Stmt::Bind(b) => Some(&b.value),
                    Stmt::Expr(e) => Some(e),
                    Stmt::Error(_) => None,
                }));
                for clause in &h.clauses {
                    pending.extend(clause.body.stmts.iter().filter_map(|stmt| match stmt {
                        Stmt::Bind(b) => Some(&b.value),
                        Stmt::Expr(e) => Some(e),
                        Stmt::Error(_) => None,
                    }));
                }
            }
            Expr::Name(_) | Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
        }
    }
    false
}

fn strip(mut e: &Expr) -> &Expr {
    while let Expr::Paren(p) = e {
        e = &p.inner;
    }
    e
}

fn strip_mut(mut e: &mut Expr) -> &mut Expr {
    while let Expr::Paren(p) = e {
        e = &mut p.inner;
    }
    e
}

impl Hoister<'_> {
    /// ブロックの文を書き換えてから、文の中の式と入れ子のブロックを積む。`branch` なら
    /// `if`・`match` の枝のブロックであり、末尾の式にも頂上の規則を当てる。
    fn block<'a>(&mut self, block: &'a mut Block, branch: bool, pending: &mut Vec<Pending<'a>>) {
        let old = std::mem::take(&mut block.stmts);
        let tail = old.len().checked_sub(1);
        let mut stmts = Vec::with_capacity(old.len());
        for (index, mut stmt) in old.into_iter().enumerate() {
            let mut hoisted = Vec::new();
            match &mut stmt {
                Stmt::Bind(b)
                    if matches!(b.pattern, Pattern::Var(_))
                        && self.resolved.builder_binds.get(b.id).is_none() =>
                {
                    self.top(&mut b.value, &mut hoisted);
                }
                Stmt::Expr(Expr::Return(r)) => self.top(&mut r.value, &mut hoisted),
                Stmt::Expr(e) if branch && Some(index) == tail => self.top(e, &mut hoisted),
                Stmt::Bind(_) | Stmt::Expr(_) | Stmt::Error(_) => {}
            }
            stmts.extend(hoisted);
            stmts.push(stmt);
        }
        block.stmts = stmts;
        for stmt in &mut block.stmts {
            match stmt {
                Stmt::Bind(b) => pending.push(Pending::Expr(&mut b.value)),
                Stmt::Expr(e) => pending.push(Pending::Expr(e)),
                Stmt::Error(_) => {}
            }
        }
    }

    /// 頂上の式が条件を満たす呼び出しなら、その値でない引数を `out` へ出す。
    fn top(&mut self, expr: &mut Expr, out: &mut Vec<Stmt>) {
        let expr = strip_mut(expr);
        // 引数の並び（ソースの順）と、それぞれを結果型が読むか。
        let mut args: Vec<(&mut Expr, bool)> = Vec::new();
        match expr {
            Expr::Call(c) => {
                let Some(reads) = self.call_reads(c, false) else {
                    return;
                };
                for (arg, read) in c.args.iter_mut().zip(reads) {
                    match arg {
                        Arg::Expr(e) => args.push((e, read)),
                        Arg::Named(a) => match &mut a.value {
                            ArgValue::Expr(e) => args.push((e, read)),
                            ArgValue::Placeholder(_) => return,
                        },
                        Arg::Placeholder(_) => return,
                    }
                }
            }
            Expr::Pipe(p) => {
                let Expr::Call(c) = p.rhs.as_mut() else {
                    return;
                };
                let Some(reads) = self.call_reads(c, true) else {
                    return;
                };
                let mut reads = reads.into_iter();
                args.push((p.lhs.as_mut(), reads.next().unwrap_or(false)));
                for (arg, read) in c.args.iter_mut().zip(reads) {
                    match arg {
                        Arg::Expr(e) => args.push((e, read)),
                        Arg::Named(a) => match &mut a.value {
                            ArgValue::Expr(e) => args.push((e, read)),
                            ArgValue::Placeholder(_) => return,
                        },
                        Arg::Placeholder(_) => return,
                    }
                }
            }
            // 結果型が両辺を読む演算子（Lean の演算子の関係、処理系の `defer_binary_relation`）。
            // 被演算子は呼出しを含むときだけ出す。呼出しを含まない算術の連鎖を出すと、
            // 隠れた束縛ごとに照会が膨らみ、基準で通る長い式が段の上限で断られるためである
            // （設計書 02-05「Hoisting non-value arguments」）。
            Expr::Binary(b)
                if matches!(
                    b.op,
                    BinOp::Add | BinOp::Sub | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                ) =>
            {
                let lhs_read = contains_call(&b.lhs);
                let rhs_read = contains_call(&b.rhs);
                args.push((b.lhs.as_mut(), lhs_read));
                args.push((b.rhs.as_mut(), rhs_read));
            }
            Expr::Unary(u) if u.op == UnOp::Neg => {
                let read = contains_call(&u.operand);
                args.push((u.operand.as_mut(), read));
            }
            Expr::Lit(_)
            | Expr::Interp(_)
            | Expr::Name(_)
            | Expr::Unit(_)
            | Expr::Paren(_)
            | Expr::List(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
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
        // 読まれる値でない引数のうち最後のもの。そこまでの値でない引数をソースの順に出す。
        // 後ろの引数は呼び出しの位置で評価するので、評価の順と回数は変わらない。
        let Some(last) = args
            .iter()
            .rposition(|(e, read)| *read && classify(self.resolved, e) == ArgClass::Hoist)
        else {
            return;
        };
        if args
            .iter()
            .take(last.saturating_add(1))
            .any(|(e, _)| classify(self.resolved, e) == ArgClass::Stop)
        {
            return;
        }
        for (arg, _) in args.into_iter().take(last.saturating_add(1)) {
            if classify(self.resolved, arg) == ArgClass::Hoist {
                self.hoist(arg, out);
            }
        }
    }

    /// 呼び出し先の署名で、引数ごとに結果型が読むかを返す（引数の並びの順。`piped` なら
    /// 先頭はパイプの左辺）。条件の外の呼び出し先・部分適用・対応の付かない引数は `None`。
    fn call_reads(&self, c: &CallExpr, piped: bool) -> Option<Vec<bool>> {
        if self.resolved.builder_calls.get(c.id).is_some()
            || c.args.iter().any(|a| a.placeholder().is_some())
        {
            return None;
        }
        let Expr::Name(name) = c.callee.as_ref() else {
            return None;
        };
        let binding = *self.resolved.refs.get(name.id)?;
        let kind = self.resolved.bindings.get(binding)?.kind;
        match kind {
            // 取り出しの関数の結果型は、欄の観測の関係で引数を読む（設計書 01-12「Calls」）。
            BindingKind::Field { .. } => {
                let count = c.args.len().saturating_add(usize::from(piped));
                (count == 1).then(|| vec![true])
            }
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::Method { .. }
            | BindingKind::Op { .. } => {
                let signature = self.signatures.get(binding)?;
                let mut reads = Vec::with_capacity(c.args.len().saturating_add(1));
                let mut position = 0usize;
                if piped {
                    reads.push(*signature.reads.first()?);
                    position = 1;
                }
                for arg in &c.args {
                    let index = match arg {
                        Arg::Named(a) => signature.names.iter().position(|n| *n == a.name.text)?,
                        Arg::Expr(_) | Arg::Placeholder(_) => {
                            let index = position;
                            position = position.saturating_add(1);
                            index
                        }
                    };
                    reads.push(*signature.reads.get(index)?);
                }
                reads.iter().any(|r| *r).then_some(reads)
            }
            BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Ctor { .. }
            | BindingKind::Tester { .. }
            | BindingKind::Trait
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => None,
        }
    }

    /// 引数の式を隠れた束縛の右辺へ移し、引数の位置にはその局所の名前を置く。
    fn hoist(&mut self, arg: &mut Expr, out: &mut Vec<Stmt>) {
        let span = arg.span();
        self.next = self.next.saturating_add(1);
        let text = format!("{HIDDEN_PREFIX}{}", self.next);
        let pattern_node = self.ids.node();
        let binding = self.ids.binding();
        self.resolved.bindings.insert(
            binding,
            Binding {
                kind: BindingKind::Local(LocalKind::BindVar),
                name: text.clone(),
                module: self.module,
                decl: DeclSite::Node(pattern_node),
                span: Some(span),
                public: false,
                package: false,
                opaque: false,
                deprecated: None,
            },
        );
        self.resolved.decls.insert(pattern_node, binding);
        let reference = self.ids.node();
        self.resolved.refs.insert(reference, binding);
        let name = |text: &str, span: Span| Name {
            text: text.to_owned(),
            span,
        };
        let value = std::mem::replace(
            arg,
            Expr::Name(NameExpr {
                id: reference,
                span,
                path: vec![name(&text, span)],
            }),
        );
        let mut stmt = BindStmt {
            id: self.ids.node(),
            span,
            mode: BindMode::Bind,
            keyword_span: span,
            pattern: Pattern::Var(VarPat {
                id: pattern_node,
                span,
                name: name(&text, span),
            }),
            ty: None,
            value,
        };
        // 出した束縛の右辺にも同じ規則を当てる（r10 の `valueOf(b: makeBox(…)) + 1`）。
        self.top(&mut stmt.value, out);
        out.push(Stmt::Bind(Box::new(stmt)));
    }
}

/// 式の子の式と入れ子のブロックを積む。
fn children<'a>(expr: &'a mut Expr, pending: &mut Vec<Pending<'a>>) {
    match expr {
        Expr::Call(c) => {
            pending.push(Pending::Expr(&mut c.callee));
            for arg in &mut c.args {
                match arg {
                    Arg::Expr(e) => pending.push(Pending::Expr(e)),
                    Arg::Named(a) => {
                        if let ArgValue::Expr(e) = &mut a.value {
                            pending.push(Pending::Expr(e));
                        }
                    }
                    Arg::Placeholder(_) => {}
                }
            }
        }
        Expr::Pipe(e) => {
            pending.push(Pending::Expr(&mut e.lhs));
            pending.push(Pending::Expr(&mut e.rhs));
        }
        Expr::Paren(e) => pending.push(Pending::Expr(&mut e.inner)),
        Expr::Interp(e) => {
            for segment in &mut e.segments {
                pending.push(Pending::Expr(&mut segment.expr));
            }
        }
        Expr::List(e) => {
            for element in &mut e.elems {
                pending.push(Pending::Expr(match element {
                    ListElem::Expr(e) => e,
                    ListElem::Spread(e) => &mut e.expr,
                }));
            }
        }
        Expr::Record(e) => {
            if let Some(base) = &mut e.base {
                pending.push(Pending::Expr(base));
            }
            for field in &mut e.fields {
                pending.push(Pending::Expr(&mut field.value));
            }
        }
        Expr::Binary(e) => {
            pending.push(Pending::Expr(&mut e.lhs));
            pending.push(Pending::Expr(&mut e.rhs));
        }
        Expr::Unary(e) => pending.push(Pending::Expr(&mut e.operand)),
        Expr::If(e) => {
            let mut next = Some(e);
            while let Some(e) = next.take() {
                pending.push(Pending::Expr(&mut e.cond));
                pending.push(Pending::Branch(&mut e.then_block));
                match &mut e.else_branch {
                    Some(ElseBranch::Block(b)) => pending.push(Pending::Branch(b)),
                    Some(ElseBranch::If(e)) => next = Some(e),
                    None => {}
                }
            }
        }
        Expr::Match(e) => {
            pending.push(Pending::Expr(&mut e.scrutinee));
            for arm in &mut e.arms {
                if let Some(guard) = &mut arm.guard {
                    pending.push(Pending::Expr(guard));
                }
                pending.push(Pending::Branch(&mut arm.body));
            }
        }
        Expr::Lambda(e) => pending.push(Pending::Block(&mut e.body)),
        Expr::Return(e) => pending.push(Pending::Expr(&mut e.value)),
        Expr::Try(e) => {
            pending.push(Pending::Expr(&mut e.value));
            if let TryAction::Die {
                message: Some(message),
                ..
            } = &mut e.action
            {
                pending.push(Pending::Expr(message));
            }
        }
        Expr::Block(e) => pending.push(Pending::Block(&mut e.body)),
        Expr::Lazy(e) => pending.push(Pending::Block(&mut e.body)),
        Expr::With(e) => {
            for bind in &mut e.binds {
                pending.push(Pending::Expr(&mut bind.value));
            }
            pending.push(Pending::Block(&mut e.body));
        }
        Expr::Handle(e) => {
            pending.push(Pending::Block(&mut e.body));
            for clause in &mut e.clauses {
                pending.push(Pending::Block(&mut clause.body));
            }
        }
        Expr::Resume(e) => pending.push(Pending::Expr(&mut e.value)),
        Expr::Lit(_) | Expr::Unit(_) | Expr::Name(_) | Expr::Error(_) => {}
    }
}
