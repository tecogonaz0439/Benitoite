//! シグネチャと本体の AST の走査（設計書 02-04「Resolution procedure」の手順 3・5）。
use super::Level;

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, BytePos, ModuleId, NodeId, Source, Span};
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::syntax::ast::*;
use crate::syntax::{lexer::lex, token::TokenKind};

use super::collect::Resolver;
use super::lookup::{Ctx, Position, TypeNames, ValueBinding, ValueScope, dotted};
use super::{BindingKind, LocalKind};

struct SignatureResult<'a> {
    ty: &'a TypeExpr,
    uses: Option<&'a UsesList>,
    body: Option<&'a Block>,
}

#[derive(Clone, Copy)]
pub(super) struct DeclarationResult {
    span: Span,
    has_body: bool,
}

impl DeclarationResult {
    fn body_edit(self, source: &Source, parens: Span, args: &[Arg]) -> Option<Edit> {
        if !self.has_body || self.span.end != parens.end {
            return None;
        }
        match args {
            [] => {}
            [Arg::Expr(expr)] => {
                // 末尾にコンマのある引数は、括弧で囲んだ式にはならない。
                if gap_has_token(
                    source,
                    parens.file,
                    expr.span().end,
                    parens.end,
                    TokenKind::Comma,
                )?
                .is_some()
                {
                    return None;
                }
            }
            _ => return None,
        }
        let line = source.line_col(parens.start).line;
        let indent: String = source
            .line_text(line)?
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .map(|&b| char::from(b))
            .collect();
        let (before, after) = source
            .text()
            .split_at_checked(usize::try_from(parens.start.0).ok()?)?;
        // 挿入先の行末（なければ直前の行末）と同じ改行を使う。
        let crlf = if let Some(lf) = after.iter().position(|&byte| byte == b'\n') {
            after.get(..lf)?.ends_with(b"\r")
        } else {
            before
                .iter()
                .rposition(|&byte| byte == b'\n')
                .and_then(|lf| before.get(..lf))
                .is_some_and(|line| line.ends_with(b"\r"))
        };
        let newline = if crlf { "\r\n" } else { "\n" };
        let step = if indent.ends_with('\t') { "\t" } else { "  " };
        // 後続の字句は移さない。たとえば `(a) - b` は本体の一つの式になる。
        Some(Edit {
            span: Span {
                file: parens.file,
                start: parens.start,
                end: parens.start,
            },
            replacement: format!("{newline}{indent}{step}"),
        })
    }
}

fn value_argument_span(source: &Source, ty: &NamedType, args: &[Arg]) -> Option<Span> {
    let prefix_end = ty
        .args
        .last()
        .map(TypeExpr::span)
        .or_else(|| ty.path.last().map(|n| n.span))?
        .end;
    let argument_start = match args.first() {
        Some(Arg::Expr(expr)) => expr.span().start,
        Some(Arg::Named(arg)) => arg.name.span.start,
        Some(Arg::Placeholder(arg)) => arg.span.start,
        None => ty.span.end,
    };
    // 型引数の最後（なければ型名）と最初の値引数の間にある開き括弧を探す。
    // 字句解析を使い、型引数の後のコメントに書いた括弧は数えない。
    let start = gap_has_token(
        source,
        ty.span.file,
        prefix_end,
        argument_start,
        TokenKind::LParen,
    )??;
    Some(Span {
        file: ty.span.file,
        start,
        end: ty.span.end,
    })
}

fn gap_has_token(
    source: &Source,
    file: crate::base::FileId,
    from: BytePos,
    to: BytePos,
    kind: TokenKind,
) -> Option<Option<BytePos>> {
    let start = usize::try_from(from.0).ok()?;
    let end = usize::try_from(to.0).ok()?;
    let tokens = lex(file, source.text().get(start..end)?).tokens;
    Some(
        tokens
            .iter()
            .find(|token| token.kind == kind)
            .map(|token| BytePos(from.0.saturating_add(token.span.start.0))),
    )
}

impl Resolver<'_> {
    // `allow_range` は、その型パラメータの持ち主が範囲パラメータを宣言できる宣言か
    // を表す。関数・型の別名・型クラスのメソッド・実装のメソッド・エフェクトの操作
    // だけが宣言でき、data・record・型クラスと実装の頭では宣言できない
    // （設計書 02-04「Declaration checks」）。
    fn type_parameters(
        &mut self,
        ctx: &mut Ctx,
        owner: NodeId,
        params: &[TypeParamDecl],
        allow_range: bool,
    ) {
        let mut seen = BTreeMap::new();
        let mut types = 0_u32;
        let mut effects = 0_u32;
        let mut ranges = 0_u32;
        for param in params {
            if let Some(first) = seen.get(&param.name.text).copied() {
                self.duplicate(DiagCode::E0312, &param.name, first, "");
            } else if let Some(top) = self.upper(ctx, &param.name.text, false) {
                let mut d = DiagBuilder::new(DiagCode::E0313)
                    .arg("name", param.name.text.clone())
                    .primary(param.name.span);
                if let Some(span) = self.out.bindings.get(top).and_then(|b| b.span) {
                    d = d.secondary(span, "declared");
                }
                self.out.diagnostics.push(d.build());
            }
            let kind = match param.kind {
                TypeParamKind::Value | TypeParamKind::Ctor { .. } => {
                    let index = types;
                    types = types.saturating_add(1);
                    BindingKind::TypeParam { owner, index }
                }
                TypeParamKind::Effect => {
                    let index = effects;
                    effects = effects.saturating_add(1);
                    BindingKind::EffectVar { owner, index }
                }
                TypeParamKind::Range(_) => {
                    // 範囲パラメータは型パラメータとは別の束縛にする。同じ名前の表に
                    // 置くが、範囲の位置でだけ引くので、型の名前として解かれることはない
                    // （設計書 02-04「Name lookup」）。
                    if !allow_range {
                        // 範囲パラメータを宣言できるのは、関数・型の別名・型クラスの
                        // メソッド・実装のメソッド・エフェクトの操作だけである。それ
                        // 以外の宣言では、範囲の変数を本体で使えても受理しない
                        // （設計書 02-04「Declaration checks」）。
                        self.out.diagnostics.push(
                            DiagBuilder::new(DiagCode::E0345)
                                .primary(param.name.span)
                                .build(),
                        );
                    }
                    let index = ranges;
                    ranges = ranges.saturating_add(1);
                    BindingKind::RangeParam { owner, index }
                }
            };
            let id = self.node_binding(
                ctx.module,
                param.id,
                &param.name,
                kind,
                Level::Private,
                None,
            );
            seen.entry(param.name.text.clone()).or_insert(id);
            ctx.types.insert(param.name.text.clone(), id);
        }
        for param in params {
            for constraint in &param.constraints {
                if let ConstraintRef::Class(c) = constraint {
                    self.name(ctx, c.id, &c.path, Position::Class);
                }
            }
        }
    }

    pub(super) fn ty(&mut self, ctx: &mut Ctx, ty: &TypeExpr) {
        self.ty_in_list(ctx, ty, false);
    }

    // 括弧で囲んだ型は独立した型であり、uses のコンマを外の並びへ戻せない。
    // 修正案は、型引数か関数の引数の型の並びにある場合だけに付ける（02-04「Errors and suggestions」）。
    fn ty_in_list(&mut self, ctx: &mut Ctx, ty: &TypeExpr, in_list: bool) {
        match ty {
            TypeExpr::Named(t) => {
                let id = self.name(ctx, t.id, &t.path, Position::Type);
                if let Some(id) = id {
                    self.type_scope(ctx, t, id);
                }
                self.type_arguments(ctx, t, id);
                if let (Some(id), Some(args)) = (id, t.value_args.as_deref())
                    && self.reject_value_arguments(t, args, id)
                {
                    return;
                }
                self.value_arguments(ctx, t.value_args.as_deref());
            }
            TypeExpr::Fn(t) => {
                // 型の中の関数型の引数も、トップレベルの関数の署名と同じ順で
                // 値の名前として引けるようにする。内側の段を一つ積み、外側の値は
                // その下に残す。結果型と `uses` では全ての引数を引ける。
                if t.param_names.is_empty() {
                    // 自分の引数を持たない関数型は、外側の値の一覧と段をそのまま
                    // 使う。外側の引数・束縛名の検査を置き換えない。
                    self.ty(ctx, &t.ret);
                    if let Some(uses) = &t.uses {
                        self.uses(ctx, uses, in_list.then_some(t.span));
                    }
                    return;
                }
                let mut seen: BTreeMap<String, BindingId> = BTreeMap::new();
                let outer_names = ctx.type_names.take();
                let used_before = ctx.used.len();
                ctx.scopes.push(BTreeMap::new());
                let mut bindings = Vec::new();
                for name in &t.param_names {
                    if let Some(first) = seen.get(&name.text).copied() {
                        let mut diagnostic = DiagBuilder::new(DiagCode::E0310)
                            .arg("name", &name.text)
                            .primary(name.span);
                        if let Some(span) = self
                            .out
                            .bindings
                            .get(first)
                            .and_then(|binding| binding.span)
                        {
                            diagnostic = diagnostic.secondary(span, "first");
                        }
                        self.out.diagnostics.push(diagnostic.build());
                    }
                    let node = self.ids.node();
                    let id = self.add_local(ctx, node, name, LocalKind::Param);
                    seen.entry(name.text.clone()).or_insert(id);
                    bindings.push((node, name));
                }
                let values = self.value_bindings(bindings);
                ctx.type_names = Some(TypeNames {
                    values,
                    current: None,
                    scope: ValueScope::Parameters,
                });
                for (index, param) in t.params.iter().enumerate() {
                    if let Some(names) = &mut ctx.type_names {
                        names.current = Some(index);
                    }
                    self.ty_in_list(ctx, param, true);
                }
                if let Some(names) = &mut ctx.type_names {
                    names.current = None;
                }
                self.ty(ctx, &t.ret);
                if let Some(uses) = &t.uses {
                    self.uses(ctx, uses, in_list.then_some(t.span));
                }
                // 内側の名前の一覧を外側の一覧に戻す前に、外側の値のうち
                // まだ参照できない後の引数を指した参照を、外側の位置で調べる。
                if let Some(outer) = &outer_names
                    && let Some(current) = outer.current
                {
                    for (binding, span) in ctx.used.iter().skip(used_before) {
                        let Some(index) =
                            outer.values.iter().position(|value| value.id == *binding)
                        else {
                            continue;
                        };
                        if index < current {
                            continue;
                        }
                        let Some(value) = outer.values.get(index) else {
                            continue;
                        };
                        self.out.diagnostics.push(
                            DiagBuilder::new(DiagCode::E0342)
                                .arg("name", value.name.clone())
                                .primary(*span)
                                .secondary(value.span, "declared")
                                .build(),
                        );
                    }
                }
                ctx.type_names = outer_names;
                ctx.scopes.pop();
            }
            TypeExpr::Paren(t) => self.ty(ctx, &t.inner),
            TypeExpr::Refined(t) => {
                if !ctx.refinements {
                    // 値の名前を引く文脈を持たない型の位置が将来加わったとき、
                    // 述語を落として基だけを受理しないよう、基も解かずに断る。
                    // 現在の宣言と本体の型の位置はすべて値を引く文脈を持つので、
                    // 通常のソースからはここへ届かない。
                    self.internal("refined type reached name resolution".into());
                    return;
                }
                self.ty_in_list(ctx, &t.base, in_list);
                self.refinement_binder(ctx, &t.binder);
                // 束縛名は、その篩の述語の中だけで見える。
                ctx.scopes.push(BTreeMap::new());
                let id = self.node_binding(
                    ctx.module,
                    t.id,
                    &t.binder,
                    BindingKind::RefinementBinder,
                    Level::Private,
                    None,
                );
                if let Some(scope) = ctx.scopes.last_mut() {
                    scope.insert(t.binder.text.clone(), id);
                }
                self.expr(ctx, &t.pred);
                ctx.scopes.pop();
            }
            TypeExpr::Error(_) => {}
        }
    }

    // 値引数を受けるかは、解決先が別名か、その宣言に値の仮引数があるかで決まる。
    // 名前の解決に失敗した型や、値の仮引数を持つ別名の適用はここでは診断しない。
    #[cold]
    #[inline(never)]
    fn reject_value_arguments(&mut self, ty: &NamedType, args: &[Arg], id: BindingId) -> bool {
        let alias = self.alias_declaration(id);
        if alias.is_some_and(|decl| !decl.value_params.is_empty()) {
            return false;
        }
        let source = self.sources.get(ty.span.file);
        let parens = source.and_then(|source| value_argument_span(source, ty, args));
        let mut diagnostic = DiagBuilder::new(DiagCode::E0402)
            .arg("name", dotted(&ty.path))
            .primary(parens.unwrap_or(ty.span));
        let variant = if alias.is_some() && !args.is_empty() {
            // 別名の個数違いは従来の文言を保つ。空の括弧は個数が一致しても断る。
            diagnostic = diagnostic
                .arg("expected", "0")
                .arg("found", args.len().to_string());
            "alias_count"
        } else {
            "type_no_value_args"
        };
        if let (Some(site), Some(parens), Some(source)) = (self.declaration_result, parens, source)
            && site.span.file == ty.span.file
            && site.span.start <= ty.span.start
            && ty.span.end <= site.span.end
        {
            diagnostic = match site.body_edit(source, parens, args) {
                Some(edit) => diagnostic.help_edits("declaration_result", vec![edit]),
                None => diagnostic.help_edits(
                    "remove_type_value_args",
                    vec![Edit {
                        span: parens,
                        replacement: String::new(),
                    }],
                ),
            };
        }
        self.out.diagnostics.push(diagnostic.build_variant(variant));
        true
    }

    // 型の中の値引数の適用は、その型を書いた位置の値の文脈で解く。引数の型なら
    // 前の引数、結果型と `uses` なら全ての引数、本体の中の注釈なら局所の束縛、
    // 定数なら定数と関数を引く（設計書 02-04「Name lookup」）。
    fn value_arguments(&mut self, ctx: &mut Ctx, args: Option<&[Arg]>) {
        let Some(args) = args else {
            return;
        };
        for arg in args {
            // 部分適用の穴は値引数の位置では構文の誤りであり、式として解かない。
            if let Some(e) = arg.expr() {
                self.expr(ctx, e);
            }
        }
    }

    // 本体の中の注釈は、その位置で見える局所の束縛と関数の引数を値の文脈にする。
    // 束縛名が関数の引数と同じなら、述語の中の名前が引数でなく束縛名に隠れるので
    // 関数の引数を隠す束縛として誤りにする。局所の `bind` の変数は、`bind` が外側の局所を隠す
    // 既存の扱いに揃えて診断しない（設計書 01-03「Shadowing」）。
    pub(super) fn local_type(&mut self, ctx: &mut Ctx, ty: &TypeExpr) {
        let refinements = ctx.refinements;
        let names = ctx.type_names.take();
        ctx.refinements = true;
        ctx.type_names = Some(TypeNames {
            values: Vec::new(),
            current: None,
            scope: ValueScope::LocalBindings,
        });
        self.ty(ctx, ty);
        ctx.type_names = names;
        ctx.refinements = refinements;
    }

    // 範囲の位置に書いた名前を、その宣言が並べた範囲パラメータへ解く。型パラメータと
    // 同じ名前の表にあるが、束縛の種類が範囲パラメータのものだけを受ける
    // （設計書 02-04「Name lookup」）。
    pub(super) fn range_name(
        &mut self,
        ctx: &mut Ctx,
        node: NodeId,
        text: &str,
        span: Span,
    ) -> Option<BindingId> {
        let id = ctx.types.get(text).copied()?;
        if !matches!(
            self.out.bindings.get(id).map(|binding| binding.kind),
            Some(BindingKind::RangeParam { .. })
        ) {
            return None;
        }
        self.record_ref(ctx, node, id, span);
        Some(id)
    }

    fn range_parameter(&mut self, ctx: &mut Ctx, node: NodeId, name: &Name) -> Option<BindingId> {
        self.range_name(ctx, node, &name.text, name.span)
    }

    // 範囲の位置の型引数として書けるのは名前だけである。閉じた原子は範囲の角括弧に
    // 書くので、ここに来た式は範囲の名前として解けない（設計書 02-04「Resolving scope arguments」）。
    pub(super) fn range_type_argument(&mut self, ctx: &mut Ctx, arg: &TypeExpr) -> bool {
        let TypeExpr::Named(n) = arg else {
            return false;
        };
        if n.value_args.is_some() || n.scope.is_some() || !n.args.is_empty() {
            return false;
        }
        let [name] = n.path.as_slice() else {
            return false;
        };
        self.range_parameter(ctx, n.id, name).is_some()
    }

    // 名前の型の型引数を、宣言の型パラメータの並びに従って型または範囲として解く。
    // 範囲付きの値型（`Scope.PathIn[R]`）と範囲パラメータを宣言した別名（`MyPath[R]`）
    // だけが、範囲パラメータの位置を持つ（設計書 02-04「Name lookup」）。
    fn type_arguments(&mut self, ctx: &mut Ctx, t: &NamedType, id: Option<BindingId>) {
        let Some(id) = id else {
            for arg in &t.args {
                self.ty_in_list(ctx, arg, true);
            }
            return;
        };
        let kind = self.scoped_type_kind(id);
        let range_positions = self.type_parameter_range_positions(id);
        // 別名の範囲パラメータの位置は、その範囲パラメータの種類で誤りを報告する。
        let alias_kinds = if kind.is_none() {
            self.alias_range_kinds(id)
        } else {
            None
        };
        let mut range_index = 0_usize;
        for (index, arg) in t.args.iter().enumerate() {
            let range = match &range_positions {
                Some(positions) => positions.get(index).copied().unwrap_or(false),
                None => kind.is_some(),
            };
            if !range {
                self.ty_in_list(ctx, arg, true);
                continue;
            }
            let position_kind = kind
                .or_else(|| {
                    alias_kinds
                        .as_ref()
                        .and_then(|kinds| kinds.get(range_index).copied())
                })
                .unwrap_or(crate::types::scope::Kind::Path);
            range_index = range_index.saturating_add(1);
            if !self.range_type_argument(ctx, arg) {
                self.range_argument_error(ctx, &dotted(&t.path), position_kind, true, arg);
            }
        }
    }

    fn signature(
        &mut self,
        ctx: &mut Ctx,
        owner: NodeId,
        type_params: &[TypeParamDecl],
        params: &[Param],
        result: SignatureResult<'_>,
    ) {
        self.type_parameters(ctx, owner, type_params, true);
        ctx.refinements = true;
        // 引数の型の中の値の名前を引けるよう、宣言順の引数の束縛を先に作る。
        // 引数の型からは前の引数だけを、結果型と `uses` からは全ての引数を引く
        // （設計書 02-04「Name lookup」）。
        ctx.scopes.push(BTreeMap::new());
        self.parameters(ctx, params, LocalKind::Param);
        ctx.type_names = Some(TypeNames {
            values: self.value_bindings(params.iter().map(|param| (param.id, &param.name))),
            current: None,
            scope: ValueScope::Parameters,
        });
        for (index, param) in params.iter().enumerate() {
            let Some(ty) = &param.ty else {
                continue;
            };
            if let Some(names) = &mut ctx.type_names {
                names.current = Some(index);
            }
            self.ty(ctx, ty);
        }
        if let Some(names) = &mut ctx.type_names {
            names.current = None;
        }
        let previous = self.declaration_result.replace(DeclarationResult {
            span: result.ty.span(),
            has_body: result.body.is_some() && result.uses.is_none(),
        });
        self.ty(ctx, result.ty);
        self.declaration_result = previous;
        if let Some(uses) = result.uses {
            self.uses(ctx, uses, None);
        }
        ctx.type_names = None;
        // 本体の中の注釈は、関数の署名ではないので篩を辿らない。
        ctx.refinements = false;
    }

    // 引数・値引数・欄のノードには、宣言の収集か `parameters` が作った束縛がある。
    fn value_bindings<'a, I>(&self, values: I) -> Vec<ValueBinding>
    where
        I: IntoIterator<Item = (NodeId, &'a Name)>,
    {
        values
            .into_iter()
            .filter_map(|(node, name)| {
                let id = self.out.decls.get(node).copied()?;
                Some(ValueBinding {
                    name: name.text.clone(),
                    id,
                    span: name.span,
                })
            })
            .collect()
    }

    // 篩の束縛名を、同じ宣言の値の名前と重ねない（設計書 02-04「Name lookup」）。
    // 述語の中の小文字の名前は内側の篩の束縛名から引くので、引数や欄と同じ名前にすると
    // その値を指すつもりの名前が束縛名に隠れる。
    fn refinement_binder(&mut self, ctx: &Ctx, binder: &Name) {
        let Some(names) = &ctx.type_names else {
            return;
        };
        if names.scope == ValueScope::LocalBindings {
            // 本体の中の注釈では、束縛名がその位置で見える関数の引数と同じなら
            // 関数の引数を隠す束縛として誤りにする。局所の `bind` の変数は、`bind` が外側の
            // 局所を隠す既存の扱いに揃えて診断しない（設計書 01-03「Shadowing」）。
            let Some(id) = ctx.local(&binder.text) else {
                return;
            };
            let Some(binding) = self.out.bindings.get(id) else {
                return;
            };
            if !matches!(
                binding.kind,
                BindingKind::Local(LocalKind::Param) | BindingKind::Local(LocalKind::LambdaParam)
            ) {
                return;
            }
            let Some(span) = binding.span else {
                return;
            };
            self.out.diagnostics.push(
                DiagBuilder::new(DiagCode::E0341)
                    .arg("name", binder.text.clone())
                    .primary(binder.span)
                    .secondary(span, "declared")
                    .build(),
            );
            return;
        }
        let Some(value) = names.values.iter().find(|value| value.name == binder.text) else {
            return;
        };
        let code = match names.scope {
            ValueScope::Parameters => DiagCode::E0341,
            ValueScope::RecordFields => DiagCode::E0344,
            ValueScope::LocalBindings => return,
        };
        self.out.diagnostics.push(
            DiagBuilder::new(code)
                .arg("name", binder.text.clone())
                .primary(binder.span)
                .secondary(value.span, "declared")
                .build(),
        );
    }

    // 別名の値引数の型は値引数について閉じており、本体では全ての値引数を値として
    // 引ける。値引数の型を書く位置で値引数を引いたら誤りにする。本体の篩をここで
    // 辿らないと、値引数の名前を落としたまま別名を受理してしまう。
    fn alias_body(&mut self, ctx: &mut Ctx, d: &AliasDecl) {
        ctx.refinements = true;
        ctx.scopes.push(BTreeMap::new());
        self.parameters(ctx, &d.value_params, LocalKind::Param);
        let values =
            self.value_bindings(d.value_params.iter().map(|param| (param.id, &param.name)));
        ctx.type_names = Some(TypeNames {
            values: values.clone(),
            current: None,
            scope: ValueScope::Parameters,
        });
        // 値引数の型を解く間は、その別名の値引数を参照できない。値引数の一覧は
        // ラムダの署名で入れ替わる文脈とは別に持ち、型を解き終えるまで残す。
        ctx.closed_value_params = Some(values);
        for param in &d.value_params {
            let Some(ty) = &param.ty else {
                continue;
            };
            self.ty(ctx, ty);
        }
        ctx.closed_value_params = None;
        self.ty(ctx, &d.ty);
        ctx.type_names = None;
        ctx.refinements = false;
        ctx.scopes.pop();
    }

    // record の欄は、欄の型の中で前の欄の名前を値として引ける（設計書 02-04「Name lookup」）。
    // 欄の束縛は宣言の収集が作っているので、名前を同じ段に置き、今どの欄を解いているかを
    // 持たせて、後ろの欄と自分自身を参照したときに誤りにする。
    fn record_fields(&mut self, ctx: &mut Ctx, d: &RecordDecl) {
        ctx.refinements = true;
        ctx.scopes.push(BTreeMap::new());
        if let Some(scope) = ctx.scopes.last_mut() {
            for field in &d.fields {
                if let Some(id) = self.out.decls.get(field.id).copied() {
                    scope.insert(field.name.text.clone(), id);
                }
            }
        }
        ctx.type_names = Some(TypeNames {
            values: self.value_bindings(d.fields.iter().map(|field| (field.id, &field.name))),
            current: None,
            scope: ValueScope::RecordFields,
        });
        for (index, field) in d.fields.iter().enumerate() {
            if let Some(names) = &mut ctx.type_names {
                names.current = Some(index);
            }
            self.ty(ctx, &field.ty);
        }
        ctx.type_names = None;
        ctx.refinements = false;
        ctx.scopes.pop();
    }

    pub(super) fn signatures(&mut self) {
        for module in self.modules.iter() {
            let Some(ast) = self.ast(module.id) else {
                continue;
            };
            // ファイル位置の参照は関数の型パラメータを含まない文脈で一度だけ解決する
            // （設計書 02-04「Resolution procedure」）。公開契約には同じ解決済み参照を加える。
            let file_used = if let Some(uses) = &ast.file_uses
                && let Some(first) = uses.effects.first()
            {
                let mut ctx = Ctx::new(module.id, first.id);
                ctx.refinements = true;
                self.uses(&mut ctx, uses, None);
                ctx.used
            } else {
                vec![]
            };
            for top in &ast.decls {
                self.decl_signature(module.id, top);
            }
            // 共通宣言は最も広い公開範囲で一度検査し、同じ修正の重複を防ぐ
            // （設計書 02-04「Resolution procedure」）。個別の契約は各関数で検査する。
            let owner = ast
                .decls
                .iter()
                .filter(|top| top.public.is_some() && matches!(top.item, Item::Fn(_)))
                .filter_map(|top| self.out.decls.get(top.item.id()).copied())
                .filter_map(|id| {
                    self.out
                        .bindings
                        .get(id)
                        .map(|b| (id, Level::of(b.public, b.package)))
                })
                .max_by_key(|(_, level)| *level)
                .map(|(id, _)| id);
            if let Some(owner) = owner {
                self.contracts.extend(
                    file_used
                        .iter()
                        .map(|(used, span)| (owner, *used, *span, true)),
                );
            }
        }
    }

    fn save_contract(&mut self, top: &TopDecl, ctx: &Ctx) {
        if top.public.is_some()
            && let Some(owner) = self.out.decls.get(top.item.id()).copied()
        {
            self.contracts.extend(
                ctx.used
                    .iter()
                    .map(|(used, span)| (owner, *used, *span, false)),
            );
        }
    }

    fn decl_signature(&mut self, module: ModuleId, top: &TopDecl) {
        if top
            .attrs
            .iter()
            .any(|attr| attr.integer.is_some() && attr.name.text != "proofSteps")
        {
            // 整数を取る属性は名前解決がまだ扱わない。属性の値を落として
            // 宣言を続けないよう、この宣言を処理系の不具合として断る。
            // 証明の手数は型検査が読むので、名前解決は宣言を止めない。
            self.internal("integer attribute reached name resolution".into());
            return;
        }
        let mut ctx = Ctx::new(module, top.item.id());
        let opaque = self
            .out
            .decls
            .get(top.item.id())
            .and_then(|id| self.out.bindings.get(*id))
            .is_some_and(|b| b.opaque);
        let body_id = match &top.item {
            Item::Fn(d) => {
                self.signature(
                    &mut ctx,
                    d.id,
                    &d.type_params,
                    &d.params,
                    SignatureResult {
                        ty: &d.ret,
                        uses: d.uses.as_ref(),
                        body: d.body.as_ref(),
                    },
                );
                d.body.as_ref().map(|_| d.id)
            }
            Item::Const(d) => {
                // 定数の型の篩は、その位置で見える定数と関数を値として引ける。
                // 局所の値は無い（宣言はトップレベルだけである）。
                ctx.refinements = true;
                self.ty(&mut ctx, &d.ty);
                ctx.refinements = false;
                Some(d.id)
            }
            Item::Data(d) => {
                self.type_parameters(&mut ctx, d.id, &d.type_params, false);
                // 宣言の頭の公開契約を先に保存し、隠すのは内部表現だけにする
                // （設計書 02-04「Declaration checks」）。
                let head = opaque.then(|| ctx.used.clone());
                // 構成子の欄の型の篩は、定数と関数を値として引く。data の欄は
                // record と違って前の欄の名前を値にしない（record だけが欄の順の
                // 依存を持つ。設計書 02-04「Name lookup」）。
                ctx.refinements = true;
                for v in &d.variants {
                    for ty in &v.fields {
                        self.ty(&mut ctx, ty);
                    }
                }
                ctx.refinements = false;
                if let Some(head) = head {
                    ctx.used = head;
                }
                None
            }
            Item::Alias(d) => {
                self.type_parameters(&mut ctx, d.id, &d.type_params, true);
                self.alias_body(&mut ctx, d);
                if let Some(id) = self.out.decls.get(d.id).copied() {
                    self.alias_edges
                        .insert(id, self.used_of_kind(&ctx, BindingKind::Alias));
                }
                None
            }
            Item::Record(d) => {
                self.type_parameters(&mut ctx, d.id, &d.type_params, false);
                // 宣言の頭の公開契約を先に保存し、隠すのは内部表現だけにする
                // （設計書 02-04「Declaration checks」）。
                let head = opaque.then(|| ctx.used.clone());
                self.record_fields(&mut ctx, d);
                if let Some(head) = head {
                    ctx.used = head;
                }
                None
            }
            Item::Trait(d) => {
                self.type_parameters(&mut ctx, d.id, std::slice::from_ref(&d.param), false);
                if let Some(id) = self.out.decls.get(d.id).copied() {
                    self.trait_edges
                        .insert(id, self.used_of_kind(&ctx, BindingKind::Trait));
                }
                for method in &d.methods {
                    let mut method_ctx = ctx.clone();
                    method_ctx.used.clear();
                    self.signature(
                        &mut method_ctx,
                        method.id,
                        &method.type_params,
                        &method.params,
                        SignatureResult {
                            ty: &method.ret,
                            uses: method.uses.as_ref(),
                            body: None,
                        },
                    );
                    ctx.used.extend(method_ctx.used);
                }
                None
            }
            Item::Effect(d) => {
                for op in &d.ops {
                    let mut op_ctx = Ctx::new(module, d.id);
                    self.signature(
                        &mut op_ctx,
                        op.id,
                        &op.type_params,
                        &op.params,
                        SignatureResult {
                            ty: &op.ret,
                            uses: None,
                            body: None,
                        },
                    );
                    ctx.used.extend(op_ctx.used);
                }
                None
            }
            Item::Impl(d) => {
                // 実装の頭は範囲パラメータを持てる。形の制限（範囲パラメータは一つ、型パラメータは
                // なし、対象の範囲がその変数そのもの）は型検査が確かめる（設計書 02-05「Implementation checks」）。
                self.type_parameters(&mut ctx, d.id, &d.type_params, true);
                self.name(&mut ctx, d.class.id, &d.class.path, Position::Class);
                // 対象の型の篩は、その位置で見える定数と関数を値として引ける。
                ctx.refinements = true;
                self.ty(&mut ctx, &d.target);
                ctx.refinements = false;
                for f in &d.fns {
                    let mut fn_ctx = ctx.clone();
                    // 非推奨の自己参照の除外は、実装全体を囲む宣言の ID を使う（設計書 02-04「Bindings and tables」）。
                    fn_ctx.used.clear();
                    self.signature(
                        &mut fn_ctx,
                        f.decl.id,
                        &f.decl.type_params,
                        &f.decl.params,
                        SignatureResult {
                            ty: &f.decl.ret,
                            uses: f.decl.uses.as_ref(),
                            body: f.decl.body.as_ref(),
                        },
                    );
                    if f.decl.body.is_some() {
                        self.contexts.insert(f.decl.id, fn_ctx);
                    }
                }
                None
            }
            Item::ExternalType(_) | Item::Error(_) => None,
        };
        self.save_contract(top, &ctx);
        if let Some(id) = body_id {
            self.contexts.insert(id, ctx);
        }
    }

    pub(super) fn used_of_kind(&self, ctx: &Ctx, kind: BindingKind) -> Vec<BindingId> {
        ctx.used
            .iter()
            .filter(|(id, _)| self.out.bindings.get(*id).is_some_and(|b| b.kind == kind))
            .map(|(id, _)| *id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub(super) fn bodies(&mut self) {
        // 本体のないモジュールだけでも、二度目の走査を検出する。
        debug_assert!(!self.bodies_walked);
        self.bodies_walked = true;
        let mut contexts = std::mem::take(&mut self.contexts);
        for module in self.modules.iter() {
            let Some(ast) = self.ast(module.id) else {
                continue;
            };
            for top in &ast.decls {
                match &top.item {
                    Item::Fn(d) => self.function_body(d, contexts.remove(&d.id)),
                    Item::Impl(d) => {
                        for f in &d.fns {
                            self.function_body(&f.decl, contexts.remove(&f.decl.id));
                        }
                    }
                    Item::Const(d) => {
                        let Some(mut ctx) = contexts.remove(&d.id) else {
                            continue;
                        };
                        ctx.used.clear();
                        self.expr(&mut ctx, &d.value);
                        if let Some(id) = self.out.decls.get(d.id).copied() {
                            self.const_edges
                                .insert(id, self.used_of_kind(&ctx, BindingKind::Const));
                        }
                    }
                    Item::Data(_)
                    | Item::Alias(_)
                    | Item::Record(_)
                    | Item::Trait(_)
                    | Item::Effect(_)
                    | Item::ExternalType(_)
                    | Item::Error(_) => {}
                }
            }
            self.finish_aliases(module.id);
        }
    }

    fn function_body(&mut self, decl: &FnDecl, ctx: Option<Ctx>) {
        if let (Some(body), Some(mut ctx)) = (&decl.body, ctx) {
            ctx.used.clear();
            self.block(&mut ctx, body);
        }
    }

    pub(super) fn block(&mut self, ctx: &mut Ctx, block: &Block) {
        ctx.scopes.push(BTreeMap::new());
        for stmt in &block.stmts {
            match stmt {
                Stmt::Bind(stmt) => self.bind_statement(ctx, stmt),
                Stmt::Expr(expr) => self.expr(ctx, expr),
                Stmt::Error(_) => {}
            }
        }
        ctx.scopes.pop();
    }

    fn if_expr(&mut self, ctx: &mut Ctx, expr: &IfExpr) {
        self.expr(ctx, &expr.cond);
        self.block(ctx, &expr.then_block);
        if let Some(branch) = &expr.else_branch {
            match branch {
                ElseBranch::Block(b) => self.block(ctx, b),
                ElseBranch::If(e) => self.if_expr(ctx, e),
            }
        }
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn expr(&mut self, ctx: &mut Ctx, expr: &Expr) {
        if self.builder_expr(ctx, expr) {
            return;
        }
        match expr {
            Expr::Name(e) => {
                self.name(ctx, e.id, &e.path, Position::Value);
            }
            Expr::Interp(e) => {
                for segment in &e.segments {
                    self.expr(ctx, &segment.expr);
                }
            }
            Expr::Paren(e) => self.expr(ctx, &e.inner),
            Expr::List(e) => {
                for elem in &e.elems {
                    match elem {
                        ListElem::Expr(e) => self.expr(ctx, e),
                        ListElem::Spread(e) => self.expr(ctx, &e.expr),
                    }
                }
            }
            Expr::Call(e) => self.resolve_call(ctx, e),
            Expr::Record(e) => self.resolve_named_record(ctx, e),
            Expr::Binary(e) => {
                self.expr(ctx, &e.lhs);
                self.expr(ctx, &e.rhs);
            }
            Expr::Unary(e) => self.expr(ctx, &e.operand),
            Expr::Pipe(e) => {
                self.expr(ctx, &e.lhs);
                self.expr(ctx, &e.rhs);
            }
            Expr::If(e) => self.if_expr(ctx, e),
            Expr::Match(e) => {
                self.expr(ctx, &e.scrutinee);
                for arm in &e.arms {
                    self.arm(ctx, arm);
                }
            }
            Expr::Lambda(e) => self.resolve_lambda(ctx, e),
            Expr::Return(e) => self.expr(ctx, &e.value),
            Expr::Try(e) => {
                self.expr(ctx, &e.value);
                if let crate::syntax::ast::TryAction::Die {
                    message: Some(message),
                    ..
                } = &e.action
                {
                    self.expr(ctx, message);
                }
            }
            Expr::Block(e) => self.block(ctx, &e.body),
            Expr::Lazy(e) => self.resolve_lazy(ctx, e),
            Expr::With(e) => self.resolve_with(ctx, e),
            Expr::Handle(e) => self.resolve_handle(ctx, e),
            Expr::Resume(e) => self.expr(ctx, &e.value),
            Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
        }
    }
    #[inline(never)]
    fn resolve_call(&mut self, ctx: &mut Ctx, e: &CallExpr) {
        let saved = ctx.builder_boundary;
        if e.args.iter().any(|a| a.placeholder().is_some()) {
            ctx.builder_boundary = Some((e.id, super::text::BUILDER_PARTIAL, e.span));
        }
        // レコード名の直接呼び出しには、従来のフィールド指定の規則を保つ。
        // 関数値への束縛は別に許す（設計書 02-04「Name lookup」）。
        let record_values = ctx.record_values;
        if matches!(e.callee.as_ref(), Expr::Name(_)) {
            ctx.record_values = false;
        }
        self.expr(ctx, &e.callee);
        ctx.record_values = record_values;
        for arg in &e.args {
            match arg {
                Arg::Expr(e) => self.expr(ctx, e),
                Arg::Placeholder(_) => {}
                Arg::Named(a) => {
                    if let ArgValue::Expr(e) = &a.value {
                        self.expr(ctx, e);
                    }
                }
            }
        }
        ctx.builder_boundary = saved;
    }

    #[inline(never)]
    fn resolve_lazy(&mut self, ctx: &mut Ctx, e: &LazyExpr) {
        let saved = ctx.builder_boundary;
        ctx.builder_boundary = Some((e.id, super::text::BUILDER_LAZY, e.span));
        self.block(ctx, &e.body);
        ctx.builder_boundary = saved;
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn resolve_named_record(&mut self, ctx: &mut Ctx, e: &RecordExpr) {
        let record =
            self.record_call_name(ctx, e.id, &e.path, e.fields.first().map(|f| f.name.span));
        self.record_values(ctx, e, record);
    }

    fn record_values(
        &mut self,
        ctx: &mut Ctx,
        e: &RecordExpr,
        record: Option<crate::base::BindingId>,
    ) {
        if let Some(base) = &e.base {
            self.expr(ctx, base);
        }
        for field in &e.fields {
            if let Some(record) = record
                && let Some(id) = self
                    .members
                    .get(&record)
                    .and_then(|m| m.get(&field.name.text))
                    .copied()
            {
                self.record_ref(ctx, field.id, id, field.name.span);
            }
            self.expr(ctx, &field.value);
        }
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn resolve_lambda(&mut self, ctx: &mut Ctx, e: &LambdaExpr) {
        let saved = ctx.builder_boundary;
        let refinements = ctx.refinements;
        // ラムダの署名を解く間だけ値を入れ替え、外側の型の中の値の文脈へ戻す。
        // 戻さないと、篩の述語の中のラムダより後の参照で、後の引数の検査が消える。
        let saved_names = ctx.type_names.take();
        ctx.builder_boundary = Some((e.id, super::text::BUILDER_LAMBDA, e.span));
        ctx.refinements = true;
        // 関数と同じく、引数の型からは前の引数だけを、結果型と `uses` からは全ての
        // 引数を引く（設計書 02-04「Name lookup」）。
        ctx.scopes.push(BTreeMap::new());
        self.parameters(ctx, &e.params, LocalKind::LambdaParam);
        ctx.type_names = Some(TypeNames {
            values: self.value_bindings(e.params.iter().map(|param| (param.id, &param.name))),
            current: None,
            scope: ValueScope::Parameters,
        });
        for (index, param) in e.params.iter().enumerate() {
            let Some(ty) = &param.ty else {
                continue;
            };
            if let Some(names) = &mut ctx.type_names {
                names.current = Some(index);
            }
            self.ty(ctx, ty);
        }
        if let Some(names) = &mut ctx.type_names {
            names.current = None;
        }
        if let Some(ty) = &e.ret {
            self.ty(ctx, ty);
        }
        if let Some(uses) = &e.uses {
            self.uses(ctx, uses, None);
        }
        // 署名の後は、ラムダを囲む型の中の値の文脈へ戻す。本体は関数の本体と同じく
        // 署名ではないので、篩を辿らない。
        ctx.type_names = saved_names.clone();
        ctx.refinements = false;
        self.block(ctx, &e.body);
        ctx.type_names = saved_names;
        ctx.refinements = refinements;
        ctx.scopes.pop();
        ctx.builder_boundary = saved;
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn resolve_with(&mut self, ctx: &mut Ctx, e: &WithExpr) {
        ctx.scopes.push(BTreeMap::new());
        for bind in &e.binds {
            self.expr(ctx, &bind.value);
            self.implicit_shadow(ctx, &bind.name, LocalKind::WithVar);
            self.add_local(ctx, bind.id, &bind.name, LocalKind::WithVar);
        }
        self.block(ctx, &e.body);
        ctx.scopes.pop();
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn resolve_handle(&mut self, ctx: &mut Ctx, e: &HandleExpr) {
        self.block(ctx, &e.body);
        for clause in &e.clauses {
            self.name(ctx, clause.op.id, &clause.op.path, Position::Value);
            ctx.scopes.push(BTreeMap::new());
            let mut seen = BTreeMap::new();
            for param in &clause.params {
                if let Some(name) = &param.name {
                    if let Some(first) = seen.get(&name.text).copied() {
                        self.duplicate(DiagCode::E0310, name, first, "");
                    } else {
                        self.implicit_shadow(ctx, name, LocalKind::ClauseParam);
                    }
                    let id = self.add_local(ctx, param.id, name, LocalKind::ClauseParam);
                    seen.entry(name.text.clone()).or_insert(id);
                }
            }
            let saved = ctx.builder_boundary;
            ctx.builder_boundary = Some((clause.id, super::text::BUILDER_CLAUSE, clause.span));
            self.block(ctx, &clause.body);
            ctx.builder_boundary = saved;
            ctx.scopes.pop();
        }
    }
}
