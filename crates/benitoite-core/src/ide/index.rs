//! 展開の前の索引。
//!
//! 名前解決と型検査の間の二つの展開（`SourceLocation.here()` の展開と、値でない引数を隠れた局所の
//! 束縛へ出す展開）は、AST と名前解決の表を書き換える。展開の後の AST から索引を作ると、消えた
//! `here` の名前が抜け、隠れた束縛 `$1` が混じるので、展開の前に索引を作る
//! （設計書 02-04「Pre-expansion of source location expressions」）。
//! 名前解決の表は写さない。二つの展開は表に足すだけで、消しも書き換えもしないからである。
//!
//! 名前の位置の索引は、AST の全ての名前（`Name`）について、名前を持つノードと、そのノードの中での
//! 名前の役割（修飾名の何段目か、宣言した名前か、引数のラベルか）を持つ。展開が足す参照（`here` の
//! 呼び出しのノードからレコードの型への参照）は、呼び出しのノードが名前を持たないので索引に載らず、
//! 参照を逆に引く対象から外れる。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, BytePos, FileId, IdGen, NodeId, Span};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::{
    Arg, ArgValue, Block, ClassRef, ConstraintRef, ElseBranch, Expr, FnDecl, Item, ListElem,
    Module, Param, Pattern, ScopeArgs, Stmt, TryAction, TypeExpr, TypeParamDecl, UsesList,
};

/// ノードの中での名前の役割。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NamePart {
    /// 修飾名の段（`index` は 0 から数える。`last` は最後の段か）。名前の式・型・エフェクト・型クラス・
    /// 構成子のパターン・`import` のパス。参照の表は最後の段の束縛だけを持つ（設計書 02-04「Bindings and tables」）
    Segment { index: u32, last: bool },
    /// ノードが宣言した名前（関数・定数・型・構成子・欄・型クラスとそのメソッド・エフェクトとその操作・
    /// 実装の中の関数・`bind` と `with` とパターンの変数）
    Declared,
    /// ノードが宣言した仮引数・型引数・節の引数の名前（関数・メソッド・操作・ラムダ・別名の引数、
    /// 型引数・エフェクトの変数・範囲の引数、`handle` の節の引数）
    Parameter,
    /// `match` の腕の二つ目から後の選択肢の変数。名前解決は一つ目の選択肢の変数への参照として扱う
    AlternativeVariable,
    /// `import` の `as` の名前
    ImportAlias,
    /// 呼び出しの引数のラベル。`arg` はソースの引数の順の番号（ノードは呼び出し）
    Label { arg: u32 },
    /// レコードの構築とレコードのパターンの欄の名前
    Field,
    /// 篩型の束縛の名前（`Integer{v | ...}` の `v`）
    RefinementBinder,
    /// 関数型の引数の名前（`function(x: Integer) -> ...` の `x`）。AST のノードを持たない
    FnTypeParam,
}

/// 名前一つの位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NameSite {
    pub span: Span,
    /// 名前を持つノード。関数型の引数の名前はノードを持たないので `None`
    pub node: Option<NodeId>,
    pub part: NamePart,
    /// 関数型の引数の名前の束縛。名前解決の束縛の `span` から補う（ほかの名前は `None`）
    pub binding: Option<BindingId>,
}

/// 展開の前に控えた索引。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreExpansionIndex {
    /// 展開の前の束縛の番号の次の番号。展開が作った束縛は、これ以上の番号を持つ
    /// （番号は増やすだけで振る）
    first_expanded_binding: u32,
    /// ファイルごとの名前の位置。名前の始まりの順に並ぶ（名前は重ならない。構文解析が一つの名前から
    /// 作った複数のノードは、最初のノードの名前の位置一つにまとめる）
    names: BTreeMap<FileId, Vec<NameSite>>,
    /// 名前を持つノード（まとめた名前の位置の、ほかのノードを含む）
    name_nodes: BTreeSet<NodeId>,
    /// 実装の中の関数の宣言のノード → その関数から型クラスのメソッドへの参照のノード。参照のノードは
    /// 宣言と同じ名前の位置を持つので、名前の位置の一覧に入れず、宣言と組にして持つ
    impl_refs: BTreeMap<NodeId, NodeId>,
}

impl PreExpansionIndex {
    /// 展開を始める前の AST と番号の状態から、索引を作る。
    pub(crate) fn before_expansion(ids: &IdGen, asts: &[Module], resolved: &ResolveOutput) -> Self {
        let mut collector = Collector::default();
        for module in asts {
            collector.module(module);
        }
        // 関数型の引数の名前の束縛は、AST に無いノードの番号で作られ、名前の位置は束縛の `span` にだけ残る
        let by_span: BTreeMap<(FileId, BytePos, BytePos), BindingId> = resolved
            .bindings
            .iter()
            .filter_map(|(id, binding)| {
                let span = binding.span?;
                Some(((span.file, span.start, span.end), id))
            })
            .collect();
        let mut name_nodes: BTreeSet<NodeId> = collector
            .sites
            .iter()
            .filter_map(|site| site.node)
            .collect();
        name_nodes.extend(collector.impl_refs.values().copied());
        let mut names: BTreeMap<FileId, Vec<NameSite>> = BTreeMap::new();
        for mut site in collector.sites {
            if site.part == NamePart::FnTypeParam {
                site.binding = by_span
                    .get(&(site.span.file, site.span.start, site.span.end))
                    .copied();
            }
            names.entry(site.span.file).or_default().push(site);
        }
        for sites in names.values_mut() {
            // 構文解析は `File.Read["/a", "/b"]` を同じ名前の位置の二つのエフェクトに分けるので、
            // 同じ位置と役割の名前は最初のノードの一つにまとめる（並べ替えは安定なので、最初のノードが残る）
            sites.sort_by_key(|site| (site.span.start, site.span.end));
            sites.dedup_by(|later, earlier| {
                later.span == earlier.span && later.part == earlier.part
            });
        }
        Self {
            first_expanded_binding: ids.binding_count(),
            names,
            name_nodes,
            impl_refs: collector.impl_refs,
        }
    }

    /// 展開が作った束縛（隠れた局所の束縛と、展開が足した欄の束縛）か。
    /// `outline` と `hover` の局所の一覧から除くために使う。
    pub fn is_expanded_binding(&self, binding: BindingId) -> bool {
        binding.0 >= self.first_expanded_binding
    }

    /// ファイルの名前の位置の一覧（名前の始まりの順）。
    pub fn names(&self, file: FileId) -> &[NameSite] {
        self.names.get(&file).map_or(&[], Vec::as_slice)
    }

    /// 位置 `pos` を覆う名前。名前の範囲は半開区間（`start <= pos < end`）で、`a.b` の `.` や
    /// `f(x)` の `(` は直前の名前に当たらない。
    pub fn name_at(&self, file: FileId, pos: BytePos) -> Option<&NameSite> {
        let sites = self.names(file);
        let after = sites.partition_point(|site| site.span.start <= pos);
        let site = sites.get(after.checked_sub(1)?)?;
        (pos < site.span.end).then_some(site)
    }

    /// ノードが名前（修飾名なら全ての段）か引数のラベルを持つか。参照の表を逆に引くとき、展開の前から
    /// ある名前のノードに限るために使う。実装の中の関数から型クラスのメソッドへの参照のノードも含む。
    pub fn has_name_node(&self, node: NodeId) -> bool {
        self.name_nodes.contains(&node)
    }

    /// 実装の中の関数の宣言のノード `decl` の、型クラスのメソッドへの参照のノード。
    pub fn impl_reference(&self, decl: NodeId) -> Option<NodeId> {
        self.impl_refs.get(&decl).copied()
    }
}

/// AST を辿って名前を集める。AST は再帰で辿ってよい（AGENTS.md「再帰の深さ」）。文の並びはループで辿る。
#[derive(Default)]
struct Collector {
    sites: Vec<NameSite>,
    impl_refs: BTreeMap<NodeId, NodeId>,
}

impl Collector {
    fn push(&mut self, span: Span, node: Option<NodeId>, part: NamePart) {
        self.sites.push(NameSite {
            span,
            node,
            part,
            binding: None,
        });
    }

    fn path(&mut self, node: NodeId, path: &[crate::syntax::ast::Name]) {
        let count = path.len();
        for (index, name) in path.iter().enumerate() {
            let part = NamePart::Segment {
                index: u32::try_from(index).unwrap_or(u32::MAX),
                last: index.saturating_add(1) == count,
            };
            self.push(name.span, Some(node), part);
        }
    }

    fn module(&mut self, module: &Module) {
        for import in &module.imports {
            self.path(import.id, &import.path);
            if let Some(alias) = &import.alias {
                self.push(alias.span, Some(import.id), NamePart::ImportAlias);
            }
        }
        if let Some(uses) = &module.file_uses {
            self.uses(uses);
        }
        for decl in &module.decls {
            self.item(&decl.item);
        }
    }

    #[inline(never)]
    fn item(&mut self, item: &Item) {
        match item {
            Item::Fn(decl) => self.function(decl),
            Item::Const(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.ty(&decl.ty);
                self.expr(&decl.value);
            }
            Item::Data(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                for variant in &decl.variants {
                    self.push(variant.name.span, Some(variant.id), NamePart::Declared);
                    for field in &variant.fields {
                        self.ty(field);
                    }
                }
            }
            Item::Alias(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                self.params(&decl.value_params);
                self.ty(&decl.ty);
            }
            Item::ExternalType(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
            }
            Item::Record(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                for field in &decl.fields {
                    self.push(field.name.span, Some(field.id), NamePart::Declared);
                    self.ty(&field.ty);
                }
            }
            Item::Trait(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(std::slice::from_ref(&decl.param));
                for method in &decl.methods {
                    self.push(method.name.span, Some(method.id), NamePart::Declared);
                    self.type_params(&method.type_params);
                    self.params(&method.params);
                    self.ty(&method.ret);
                    if let Some(uses) = &method.uses {
                        self.uses(uses);
                    }
                }
            }
            Item::Effect(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                for op in &decl.ops {
                    self.push(op.name.span, Some(op.id), NamePart::Declared);
                    self.type_params(&op.type_params);
                    self.params(&op.params);
                    self.ty(&op.ret);
                }
            }
            Item::Impl(decl) => {
                self.type_params(&decl.type_params);
                self.class(&decl.class);
                self.ty(&decl.target);
                for function in &decl.fns {
                    self.impl_refs.insert(function.decl.id, function.id);
                    self.function(&function.decl);
                }
            }
            Item::Error(_) => {}
        }
    }

    fn function(&mut self, decl: &FnDecl) {
        self.push(decl.name.span, Some(decl.id), NamePart::Declared);
        self.type_params(&decl.type_params);
        self.params(&decl.params);
        self.ty(&decl.ret);
        if let Some(uses) = &decl.uses {
            self.uses(uses);
        }
        if let Some(body) = &decl.body {
            self.block(body);
        }
    }

    fn type_params(&mut self, params: &[TypeParamDecl]) {
        for param in params {
            self.push(param.name.span, Some(param.id), NamePart::Parameter);
            for constraint in &param.constraints {
                match constraint {
                    ConstraintRef::Class(class) => self.class(class),
                    ConstraintRef::Builtin { .. } => {}
                }
            }
        }
    }

    fn class(&mut self, class: &ClassRef) {
        self.path(class.id, &class.path);
    }

    fn params(&mut self, params: &[Param]) {
        for param in params {
            self.push(param.name.span, Some(param.id), NamePart::Parameter);
            if let Some(ty) = &param.ty {
                self.ty(ty);
            }
        }
    }

    fn uses(&mut self, uses: &UsesList) {
        for effect in &uses.effects {
            self.path(effect.id, &effect.path);
            for arg in effect.args.iter().flatten() {
                self.ty(arg);
            }
            if let Some(scope) = &effect.scope {
                self.scope(scope);
            }
        }
    }

    // 範囲の引数の名前（一段だけの名前）は、名前を持つ字句の範囲がノードの範囲と同じ。
    fn scope(&mut self, scope: &ScopeArgs) {
        for arg in scope.selected() {
            if let crate::syntax::ast::ScopeArgKind::Name { id, .. } = &arg.kind {
                let part = NamePart::Segment {
                    index: 0,
                    last: true,
                };
                self.push(arg.span, Some(*id), part);
            }
        }
    }

    #[inline(never)]
    fn ty(&mut self, ty: &TypeExpr) {
        match ty {
            TypeExpr::Named(named) => {
                self.path(named.id, &named.path);
                for arg in &named.args {
                    self.ty(arg);
                }
                for (index, arg) in named.value_args.iter().flatten().enumerate() {
                    self.arg(named.id, index, arg);
                }
                if let Some(scope) = &named.scope {
                    self.scope(scope);
                }
            }
            TypeExpr::Fn(function) => {
                for name in &function.param_names {
                    self.push(name.span, None, NamePart::FnTypeParam);
                }
                for param in &function.params {
                    self.ty(param);
                }
                self.ty(&function.ret);
                if let Some(uses) = &function.uses {
                    self.uses(uses);
                }
            }
            TypeExpr::Paren(paren) => self.ty(&paren.inner),
            TypeExpr::Refined(refined) => {
                self.ty(&refined.base);
                self.push(
                    refined.binder.span,
                    Some(refined.id),
                    NamePart::RefinementBinder,
                );
                self.expr(&refined.pred);
            }
            TypeExpr::Error(_) => {}
        }
    }

    fn block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            match stmt {
                Stmt::Bind(bind) => {
                    self.pattern(&bind.pattern, false);
                    if let Some(ty) = &bind.ty {
                        self.ty(ty);
                    }
                    self.expr(&bind.value);
                }
                Stmt::Expr(expr) => self.expr(expr),
                Stmt::Error(_) => {}
            }
        }
    }

    // 引数一つ。ラベルは呼び出しのノードに付ける。
    fn arg(&mut self, call: NodeId, index: usize, arg: &Arg) {
        match arg {
            Arg::Expr(expr) => self.expr(expr),
            Arg::Placeholder(_) => {}
            Arg::Named(named) => {
                let arg = u32::try_from(index).unwrap_or(u32::MAX);
                self.push(named.name.span, Some(call), NamePart::Label { arg });
                match &named.value {
                    ArgValue::Expr(expr) => self.expr(expr),
                    ArgValue::Placeholder(_) => {}
                }
            }
        }
    }

    #[inline(never)]
    fn expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
            Expr::Interp(interp) => {
                for segment in &interp.segments {
                    self.expr(&segment.expr);
                }
            }
            Expr::Name(name) => self.path(name.id, &name.path),
            Expr::Paren(paren) => self.expr(&paren.inner),
            Expr::List(list) => {
                for elem in &list.elems {
                    match elem {
                        ListElem::Expr(expr) => self.expr(expr),
                        ListElem::Spread(spread) => self.expr(&spread.expr),
                    }
                }
            }
            Expr::Call(call) => {
                self.expr(&call.callee);
                for (index, arg) in call.args.iter().enumerate() {
                    self.arg(call.id, index, arg);
                }
            }
            Expr::Record(record) => {
                self.path(record.id, &record.path);
                if let Some(base) = &record.base {
                    self.expr(base);
                }
                for field in &record.fields {
                    self.push(field.name.span, Some(field.id), NamePart::Field);
                    self.expr(&field.value);
                }
            }
            Expr::Binary(binary) => {
                self.expr(&binary.lhs);
                self.expr(&binary.rhs);
            }
            Expr::Unary(unary) => self.expr(&unary.operand),
            Expr::Pipe(pipe) => {
                self.expr(&pipe.lhs);
                self.expr(&pipe.rhs);
            }
            Expr::If(branch) => self.if_expr(branch),
            Expr::Match(matched) => {
                self.expr(&matched.scrutinee);
                for arm in &matched.arms {
                    for (index, pattern) in arm.patterns.iter().enumerate() {
                        self.pattern(pattern, index > 0);
                    }
                    if let Some(guard) = &arm.guard {
                        self.expr(guard);
                    }
                    self.block(&arm.body);
                }
            }
            Expr::Lambda(lambda) => {
                self.params(&lambda.params);
                if let Some(ret) = &lambda.ret {
                    self.ty(ret);
                }
                if let Some(uses) = &lambda.uses {
                    self.uses(uses);
                }
                self.block(&lambda.body);
            }
            Expr::Return(ret) => self.expr(&ret.value),
            Expr::Try(attempt) => {
                self.expr(&attempt.value);
                match &attempt.action {
                    TryAction::Die {
                        message: Some(message),
                        ..
                    } => self.expr(message),
                    TryAction::ImplicitReturn
                    | TryAction::Return { .. }
                    | TryAction::Die { message: None, .. } => {}
                }
            }
            Expr::Block(block) => self.block(&block.body),
            Expr::Lazy(lazy) => self.block(&lazy.body),
            Expr::With(with) => {
                for bind in &with.binds {
                    self.push(bind.name.span, Some(bind.id), NamePart::Declared);
                    self.expr(&bind.value);
                }
                self.block(&with.body);
            }
            Expr::Handle(handle) => {
                self.block(&handle.body);
                for clause in &handle.clauses {
                    self.path(clause.op.id, &clause.op.path);
                    for param in &clause.params {
                        if let Some(name) = &param.name {
                            self.push(name.span, Some(param.id), NamePart::Parameter);
                        }
                    }
                    self.block(&clause.body);
                }
            }
            Expr::Resume(resume) => self.expr(&resume.value),
        }
    }

    // `else if` の連なりは長さで積み重なるので、ループで下りる（AGENTS.md「再帰の深さ」）。
    fn if_expr(&mut self, first: &crate::syntax::ast::IfExpr) {
        let mut current = first;
        loop {
            self.expr(&current.cond);
            self.block(&current.then_block);
            match &current.else_branch {
                Some(ElseBranch::If(next)) => current = next,
                Some(ElseBranch::Block(block)) => {
                    self.block(block);
                    break;
                }
                None => break,
            }
        }
    }

    // `alternative` は `match` の腕の二つ目から後の選択肢の中か。
    #[inline(never)]
    fn pattern(&mut self, pattern: &Pattern, alternative: bool) {
        let declared = if alternative {
            NamePart::AlternativeVariable
        } else {
            NamePart::Declared
        };
        match pattern {
            Pattern::Wildcard(_)
            | Pattern::Lit(_)
            | Pattern::Unit(_)
            | Pattern::Range(_)
            | Pattern::Error(_) => {}
            Pattern::Var(var) => self.push(var.name.span, Some(var.id), declared),
            Pattern::Ctor(ctor) => {
                self.path(ctor.id, &ctor.path);
                for arg in &ctor.args {
                    self.pattern(arg, alternative);
                }
            }
            Pattern::Record(record) => {
                self.path(record.id, &record.path);
                for field in &record.fields {
                    self.push(field.name.span, Some(field.id), NamePart::Field);
                    self.pattern(&field.pattern, alternative);
                }
            }
            Pattern::List(list) => {
                for pattern in list.before.iter().chain(&list.after) {
                    self.pattern(pattern, alternative);
                }
                if let Some(rest) = &list.rest
                    && let Some(name) = &rest.name
                {
                    self.push(name.span, Some(rest.id), declared);
                }
            }
        }
    }
}
