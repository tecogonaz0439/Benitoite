//! 名前の種類と閉じた範囲の式の照合（設計書 02-04「Resolving scope arguments」）。
use super::{BindingKind, DeclSite, collect::Resolver, lookup::Ctx, lookup::dotted};
use crate::base::{BindingId, NodeId, Span};
use crate::diag::scope_warnings;
use crate::diag::{DiagBuilder, DiagCode};
use crate::modules::ModuleKind;
use crate::syntax::ast::{
    AliasDecl, EffectRef, Item, NamedType, ScopeArg, ScopeArgKind, ScopeArgs, TypeExpr,
    TypeParamKind,
};
use crate::types::builtin::{BuiltinEffectId, find_builtin_effect};
use crate::types::scope::warnings::mapped_host_elements;
use crate::types::scope::{
    EndpointPattern, InvalidScope, Kind, Port, PortRange, Range, expr::RangeExpr,
    text::parse_pattern_text,
};

impl Resolver<'_> {
    fn builtin_effect(&self, id: BindingId) -> Option<BuiltinEffectId> {
        let b = self.out.bindings.get(id)?;
        if let BindingKind::BuiltinEffect(e) = b.kind {
            return Some(e);
        }
        let module = self.modules.get(b.module)?;
        if !matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
            return None;
        }
        let path: Vec<_> = module.name.0.iter().skip(1).map(String::as_str).collect();
        find_builtin_effect(&path, &b.name)
    }
    pub(super) fn effect_arguments(&mut self, ctx: &mut Ctx, e: &EffectRef, id: BindingId) {
        let failure = self.out.stdlib("Benitoite.Failure.Fail") == Some(id);
        let kind = self
            .builtin_effect(id)
            .and_then(BuiltinEffectId::scope_kind);
        if let Some(kind) = kind {
            if e.args.is_none() && e.scope.is_none() {
                return;
            }
            let name = dotted(&e.path);
            // 範囲付きのエフェクトの引数を型引数として読んだ形（`File.Read[R]`）は、
            // 大文字の名前を範囲パラメータとして解く（設計書 02-04「Resolving scope arguments」）。
            if let Some(args) = &e.args {
                for arg in args {
                    if !self.range_type_argument(ctx, arg) {
                        self.range_argument_error(ctx, &name, kind, false, arg);
                    }
                }
                return;
            }
            let Some(scope) = e.scope.as_deref() else {
                return;
            };
            if !self.scope_names(ctx, scope, &name, kind, false) {
                return;
            }
            match normalize(scope, kind) {
                Ok(Some(range)) => {
                    self.out.scopes.insert(e.id, range);
                    self.mapped_host_warnings(scope, kind);
                }
                // 範囲パラメータを含む群は開いた範囲であり、閉じた範囲の表には置かない。
                // 閉じた原子は AST に残る。
                Ok(None) => self.mapped_host_warnings(scope, kind),
                Err(error) => self.scope_error(&name, kind, false, scope.element_span(), error),
            }
            return;
        }
        if failure && e.scope.is_none() && e.args.as_ref().is_some_and(|args| args.len() == 1) {
            if let Some(args) = &e.args {
                for ty in args {
                    self.ty(ctx, ty);
                }
            }
        } else if failure || e.args.is_some() || e.scope.is_some() {
            // 同じ不正な略記の群は一度だけ報告する。
            if e.scope.as_deref().is_none_or(|s| s.element.start == 0) {
                let range = self.range_parameter_argument(ctx, e);
                self.out
                    .diagnostics
                    .push(effect_arguments_diagnostic(e, failure, range));
            }
        }
    }
    // 引数を取らないエフェクトの型引数のうち、範囲パラメータの名前を書いたものを探し、
    // 名前と宣言の位置を返す。参照は記録しない（誤りの報告にだけ使う）。
    fn range_parameter_argument(&self, ctx: &Ctx, e: &EffectRef) -> Option<(String, Option<Span>)> {
        e.args.iter().flatten().find_map(|arg| {
            let TypeExpr::Named(named) = arg else {
                return None;
            };
            let [name] = named.path.as_slice() else {
                return None;
            };
            let binding = self.out.bindings.get(*ctx.types.get(&name.text)?)?;
            matches!(binding.kind, BindingKind::RangeParam { .. })
                .then(|| (name.text.clone(), binding.span))
        })
    }
    // 範囲の位置の型引数が、どの名前にも解けない一つの名前か。範囲パラメータの宣言を
    // 書き忘れた形とみなし、名前を返す。型などの名前に解けるなら範囲の誤りの一般の文に
    // する。
    fn undeclared_name<'a>(&self, ctx: &Ctx, arg: &'a TypeExpr) -> Option<&'a str> {
        let TypeExpr::Named(named) = arg else {
            return None;
        };
        if named.value_args.is_some() || named.scope.is_some() || !named.args.is_empty() {
            return None;
        }
        let [name] = named.path.as_slice() else {
            return None;
        };
        self.upper(ctx, &name.text, true)
            .is_none()
            .then_some(name.text.as_str())
    }
    pub(super) fn scoped_type_kind(&self, id: BindingId) -> Option<Kind> {
        let binding = self.out.bindings.get(id)?;
        if let BindingKind::BuiltinType(ty) = binding.kind {
            ty.value_kind()
        } else {
            None
        }
    }

    // 別名の範囲パラメータの種類を宣言の順に返す。別名でなければ空。
    pub(super) fn alias_range_kinds(&self, id: BindingId) -> Option<Vec<Kind>> {
        let alias = self.alias_declaration(id)?;
        Some(
            alias
                .type_params
                .iter()
                .filter_map(|param| match param.kind {
                    TypeParamKind::Range(kind) => Some(kind),
                    TypeParamKind::Value | TypeParamKind::Ctor { .. } | TypeParamKind::Effect => {
                        None
                    }
                })
                .collect(),
        )
    }

    pub(super) fn alias_declaration(&self, id: BindingId) -> Option<&AliasDecl> {
        let binding = self.out.bindings.get(id)?;
        if binding.kind != BindingKind::Alias {
            return None;
        }
        let DeclSite::Node(node) = binding.decl else {
            return None;
        };
        let declaration = self
            .ast(binding.module)?
            .decls
            .iter()
            .find(|declaration| declaration.item.id() == node)?;
        let Item::Alias(alias) = &declaration.item else {
            return None;
        };
        Some(alias)
    }

    pub(super) fn type_scope(&mut self, ctx: &mut Ctx, t: &NamedType, id: BindingId) {
        let kind = self.scoped_type_kind(id);
        let Some(scope) = &t.scope else {
            return;
        };
        if let Some(kind) = kind {
            let name = dotted(&t.path);
            if !self.scope_names(ctx, scope, &name, kind, true) {
                return;
            }
            match normalize(scope, kind) {
                Ok(Some(range)) => {
                    self.out.scopes.insert(t.id, range);
                    self.mapped_host_warnings(scope, kind);
                }
                // 範囲パラメータを含む群は開いた範囲であり、閉じた範囲の表には置かない。
                // 閉じた原子は AST に残る。
                Ok(None) => self.mapped_host_warnings(scope, kind),
                // 型の範囲の誤りは、角括弧を含む群の全体を指す（E0520 の主な位置）。
                Err(error) => self.scope_error(&name, kind, true, scope.span, error),
            }
        } else if let Some(alias) = self.alias_declaration(id) {
            let name = dotted(&t.path);
            if alias.accepts_scope_group() {
                // 型検査でも要素数ではなく区切った範囲の数を使えるよう、AST の群を保つ
                // （設計書 02-04「Resolving scope arguments」）。
                let params: Vec<_> = alias
                    .type_params
                    .iter()
                    .map(|param| (param.name.text.clone(), param.kind))
                    .collect();
                self.alias_scope_group(ctx, t.id, scope, &name, &params);
                return;
            }
            let kinds = self.alias_range_kinds(id);
            let Some([kind]) = kinds.as_deref() else {
                self.out.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0520)
                        .primary(scope.span)
                        .arg("name", name)
                        .arg("expectedScopeKind", super::text::TYPE_ARGUMENTS)
                        .arg("found", self.scope_source(scope.span))
                        .note("found")
                        .build(),
                );
                return;
            };
            let kind = *kind;
            if !self.scope_names(ctx, scope, &name, kind, true) {
                return;
            }
            match normalize(scope, kind) {
                Ok(Some(range)) => {
                    self.out.scopes.insert(t.id, range);
                    self.mapped_host_warnings(scope, kind);
                }
                Ok(None) => self.mapped_host_warnings(scope, kind),
                Err(error) => self.scope_error(&name, kind, true, scope.span, error),
            }
        } else {
            self.out.diagnostics.push(
                DiagBuilder::new(DiagCode::E0520)
                    .primary(scope.span)
                    .arg("name", dotted(&t.path))
                    .arg(
                        "expectedScopeKind",
                        if self.has_type_parameters(id) {
                            super::text::TYPE_ARGUMENTS
                        } else {
                            super::text::NO_SCOPE_ARGUMENTS
                        },
                    )
                    .arg("found", self.scope_source(scope.span))
                    .note("found")
                    .build(),
            );
        }
    }

    fn alias_scope_group(
        &mut self,
        ctx: &mut Ctx,
        node: NodeId,
        scope: &ScopeArgs,
        name: &str,
        params: &[(String, TypeParamKind)],
    ) {
        let mut remaining = scope.clone();
        let mut checked = Vec::new();
        let mut closed_single = None;
        for (param, kind) in params {
            let TypeParamKind::Range(kind) = *kind else {
                self.internal("non-range parameter in an alias scope group".into());
                return;
            };
            let Some(argument) = remaining.take_alias_argument(kind) else {
                self.alias_scope_group_error(scope, name, kind, param);
                return;
            };
            match argument.normalize_alias_argument(kind) {
                Ok(range) => {
                    if !self.scope_names(ctx, &argument, name, kind, true) {
                        return;
                    }
                    if params.len() == 1 {
                        closed_single = range;
                    }
                    checked.push((argument, kind, param));
                }
                Err(InvalidScope::Internal) => {
                    self.internal("scope normalization invariant failed".into());
                    return;
                }
                Err(_) => {
                    self.alias_scope_group_error(scope, name, kind, param);
                    return;
                }
            }
        }
        if !remaining.element.is_empty() {
            let Some((last, kind, param)) = checked.last() else {
                self.internal("alias scope group has no parameters".into());
                return;
            };
            let diagnostic = self
                .scope_error_expected(name, super::text::SCOPE_PER_RANGE_PARAMETER, scope.span)
                .arg("param", param.as_str())
                .arg("rangeKind", kind_word(*kind))
                .note("alias_extra");
            // 変数はホストだけでなく端点全体を表すため、ポートを後置したときは
            // 余りの理由を示す（設計書 02-04「Resolving scope arguments」）。
            let diagnostic = if *kind == Kind::Endpoint
                && matches!(
                    last.selected().first().map(|arg| &arg.kind),
                    Some(ScopeArgKind::Name { .. })
                )
                && matches!(
                    remaining.selected().first().map(|arg| &arg.kind),
                    Some(ScopeArgKind::Port(..))
                ) {
                diagnostic.note("alias_endpoint_variable")
            } else {
                diagnostic
            };
            self.out.diagnostics.push(diagnostic.build());
            return;
        }
        // 一つの閉じた範囲は注釈のノード番号で引けるため、従来どおり表にも残す
        // （設計書 02-04「Resolving scope arguments」）。
        if let Some(range) = closed_single {
            self.out.scopes.insert(node, range);
        }
        for (argument, kind, _) in checked {
            self.mapped_host_warnings(&argument, kind);
        }
    }

    fn alias_scope_group_error(&mut self, scope: &ScopeArgs, name: &str, kind: Kind, param: &str) {
        let diagnostic = self
            .scope_error_builder(name, kind, true, scope.span)
            .arg("param", param)
            .arg("rangeKind", kind_word(kind))
            .note("alias_argument");
        self.out.diagnostics.push(diagnostic.build());
    }

    // 範囲の角括弧の中の名前を範囲パラメータへ解く。解けない名前があれば、その位置を
    // 範囲引数の誤りとして報告する。
    fn scope_names(
        &mut self,
        ctx: &mut Ctx,
        scope: &ScopeArgs,
        name: &str,
        kind: Kind,
        single: bool,
    ) -> bool {
        let mut resolved = true;
        for arg in scope.selected() {
            if let ScopeArgKind::Name { name: text, id } = &arg.kind
                && self.range_name(ctx, *id, text, arg.span).is_none()
            {
                if self.upper(ctx, text, true).is_some() {
                    self.scope_error(name, kind, single, arg.span, InvalidScope::PathPattern);
                } else {
                    self.undeclared_range_error(name, kind, single, arg.span, text);
                }
                resolved = false;
            }
        }
        resolved
    }

    pub(super) fn range_argument_error(
        &mut self,
        ctx: &Ctx,
        name: &str,
        kind: Kind,
        single: bool,
        arg: &TypeExpr,
    ) {
        match self.undeclared_name(ctx, arg) {
            Some(param) => self.undeclared_range_error(name, kind, single, arg.span(), param),
            None => self.scope_error(name, kind, single, arg.span(), InvalidScope::PathPattern),
        }
    }

    // 別名の型パラメータの並びのうち、どれが範囲パラメータかを返す。範囲パラメータを
    // 宣言しない型（組み込みの型・data・record）は空の列になる。
    pub(super) fn type_parameter_range_positions(&self, id: BindingId) -> Option<Vec<bool>> {
        let binding = self.out.bindings.get(id)?;
        let DeclSite::Node(node) = binding.decl else {
            return None;
        };
        let decl = self
            .ast(binding.module)?
            .decls
            .iter()
            .find(|d| d.item.id() == node)?;
        let params = match &decl.item {
            Item::Fn(d) => &d.type_params,
            Item::Data(d) => &d.type_params,
            Item::Record(d) => &d.type_params,
            Item::Alias(d) => &d.type_params,
            Item::ExternalType(d) => &d.type_params,
            Item::Const(_) | Item::Trait(_) | Item::Effect(_) | Item::Impl(_) | Item::Error(_) => {
                return None;
            }
        };
        Some(
            params
                .iter()
                .map(|p| matches!(&p.kind, TypeParamKind::Range(_)))
                .collect(),
        )
    }
    // 型の綴りでなく、解決済みの組み込み表または宣言を参照する。
    fn has_type_parameters(&self, id: BindingId) -> bool {
        let Some(binding) = self.out.bindings.get(id) else {
            return false;
        };
        if let BindingKind::BuiltinType(ty) = binding.kind {
            return ty.def().is_some_and(|def| def.arity > 0);
        }
        let DeclSite::Node(node) = binding.decl else {
            return false;
        };
        let Some(decl) = self
            .ast(binding.module)
            .and_then(|m| m.decls.iter().find(|d| d.item.id() == node))
        else {
            return false;
        };
        let params = if let Item::Data(d) = &decl.item {
            &d.type_params
        } else if let Item::Record(d) = &decl.item {
            &d.type_params
        } else if let Item::Alias(d) = &decl.item {
            &d.type_params
        } else if let Item::ExternalType(d) = &decl.item {
            &d.type_params
        } else {
            return false;
        };
        params
            .iter()
            .any(|p| !matches!(p.kind, TypeParamKind::Effect))
    }
    // 正規化に成功した原子の元指定のうち、IPv4 射影の IPv6 だけを表す host の条件に
    // W0405 を出す。受理は変えない。同じ要素を何度訪ねても一件にする
    // （設計書 02-10「Handling warnings」、01-07「Closed scope arguments」）。
    fn mapped_host_warnings(&mut self, scope: &ScopeArgs, kind: Kind) {
        for span in mapped_host_elements(scope, kind) {
            scope_warnings::push_mapped_host_warning(
                &mut self.out.diagnostics,
                scope_warnings::mapped_host_warning(span).build(),
            );
        }
    }
    fn scope_source(&self, span: Span) -> String {
        self.sources
            .get(span.file)
            .and_then(|source| {
                let start = usize::try_from(span.start.0).ok()?;
                let end = usize::try_from(span.end.0).ok()?;
                let bytes = source.text().get(start..end)?;
                std::str::from_utf8(bytes).ok().map(str::to_owned)
            })
            .unwrap_or_else(|| super::text::SCOPE_ARGUMENTS.into())
    }
    fn scope_error(
        &mut self,
        name: &str,
        kind: Kind,
        single_range: bool,
        span: Span,
        error: InvalidScope,
    ) {
        if error == InvalidScope::Internal {
            self.internal("scope normalization invariant failed".into());
            return;
        }
        let d = self.scope_error_builder(name, kind, single_range, span);
        self.out.diagnostics.push(d.build());
    }
    // 範囲の位置に書いた名前が、どの宣言の範囲パラメータでも型でもないとき。範囲の
    // 種類に合わせて、囲む宣言に範囲パラメータを宣言する書き方を示す（設計書 02-04
    // 「Resolving scope arguments」）。
    fn undeclared_range_error(
        &mut self,
        name: &str,
        kind: Kind,
        single_range: bool,
        span: Span,
        param: &str,
    ) {
        let d = self
            .scope_error_builder(name, kind, single_range, span)
            .arg("param", param)
            .arg("rangeKind", kind_word(kind))
            .note("undeclared")
            .help("declare");
        self.out.diagnostics.push(d.build());
    }
    fn scope_error_builder(
        &self,
        name: &str,
        kind: Kind,
        single_range: bool,
        span: Span,
    ) -> DiagBuilder {
        let expected = match (kind, single_range) {
            (Kind::Path, true) => super::text::SINGLE_PATH_SCOPE,
            (Kind::Endpoint, true) => super::text::SINGLE_ENDPOINT_SCOPE,
            (Kind::Host, true) => super::text::SINGLE_HOST_SCOPE,
            (Kind::Path, false) => super::text::PATH_SCOPE,
            (Kind::Endpoint, false) => super::text::ENDPOINT_SCOPE,
            (Kind::Host, false) => super::text::HOST_SCOPE,
        };
        self.scope_error_expected(name, expected, span)
    }

    fn scope_error_expected(&self, name: &str, expected: &str, span: Span) -> DiagBuilder {
        DiagBuilder::new(DiagCode::E0520)
            .primary(span)
            .arg("name", name)
            .arg("expectedScopeKind", expected)
            .arg("found", self.scope_source(span))
            .note("found")
    }
}

impl ScopeArgs {
    /// 実引数を個別に検査できるよう、宣言した種類の幅で群の先頭を切り出す。範囲変数は
    /// 種類によらず一要素とし、元の角括弧と要素の位置を保つ（設計書 02-04「Resolving scope arguments」）。
    pub(crate) fn take_alias_argument(&mut self, kind: Kind) -> Option<Self> {
        let start = self.element.start;
        let first = self.selected().first()?;
        let width = match (kind, &first.kind) {
            (Kind::Path | Kind::Host, _) | (Kind::Endpoint, ScopeArgKind::Name { .. }) => 1,
            (Kind::Endpoint, _) => 2,
        };
        let end = start.checked_add(width)?;
        if end > self.element.end {
            return None;
        }
        self.element.start = end;
        Some(Self {
            span: self.span,
            items: std::sync::Arc::clone(&self.items),
            element: start..end,
        })
    }

    /// 別名の一つの実引数を正規化する。名前だけなら閉じた範囲はなく、型検査がその束縛を
    /// 範囲変数へ写す（設計書 02-04「Resolving scope arguments」）。
    pub(crate) fn normalize_alias_argument(
        &self,
        kind: Kind,
    ) -> Result<Option<RangeExpr>, InvalidScope> {
        match self.selected() {
            [
                ScopeArg {
                    kind: ScopeArgKind::Name { .. },
                    ..
                },
            ] => Ok(None),
            [
                ScopeArg {
                    kind: ScopeArgKind::String(text),
                    ..
                },
            ] if kind == Kind::Host => parse_pattern_text(kind, text)
                .map(Some)
                .ok_or(InvalidScope::PathPattern),
            [arg] => closed_range(kind, &[arg]).map(Some),
            [first, second] => closed_range(kind, &[first, second]).map(Some),
            _ => Err(InvalidScope::Internal),
        }
    }
}

// 閉じた原子だけなら閉じた範囲を返す。範囲パラメータの名前を含む群は開いた範囲で
// あり、閉じた範囲の表には置けないので `None` を返す。閉じた原子は捨てずに検査する。
fn normalize(scope: &ScopeArgs, kind: Kind) -> Result<Option<RangeExpr>, InvalidScope> {
    let mut names = false;
    let mut closed = Vec::new();
    for arg in scope.selected() {
        if matches!(arg.kind, ScopeArgKind::Name { .. }) {
            names = true;
        } else {
            closed.push(arg);
        }
    }
    if closed.is_empty() {
        return if names {
            Ok(None)
        } else {
            Err(InvalidScope::PathPattern)
        };
    }
    // 名前を含む群は、閉じた原子の形だけを検査し、閉じた範囲は返さない。閉じた原子
    // だけの範囲を返すと、閉じた原子が実際より狭い範囲として表に載る。
    if names {
        closed_range(kind, closed.as_slice())?;
        return Ok(None);
    }
    closed_range(kind, closed.as_slice()).map(Some)
}

fn closed_range(kind: Kind, closed: &[&ScopeArg]) -> Result<RangeExpr, InvalidScope> {
    match (kind, closed) {
        (Kind::Path, [arg]) => match &arg.kind {
            ScopeArgKind::String(s) => parse_pattern_text(kind, s)
                .filter(|range| range.fits_kind(kind))
                .ok_or(InvalidScope::PathPattern),
            ScopeArgKind::Port(..) | ScopeArgKind::Name { .. } | ScopeArgKind::Invalid => {
                Err(InvalidScope::PathPattern)
            }
        },
        (Kind::Endpoint, [host, ports]) => match (&host.kind, &ports.kind) {
            (ScopeArgKind::String(host), ScopeArgKind::Port(lo, hi)) => {
                let Some(RangeExpr::Absolute(Range::Host(host))) =
                    parse_pattern_text(Kind::Host, host)
                        .filter(|range| range.fits_kind(Kind::Host))
                else {
                    return Err(InvalidScope::PathPattern);
                };
                let lo = lo.parse::<i64>().map_err(|_| InvalidScope::PortBounds)?;
                let hi = hi
                    .as_deref()
                    .map_or(Ok(lo), str::parse::<i64>)
                    .map_err(|_| InvalidScope::PortBounds)?;
                let ports = PortRange::new(
                    Port::from_int(lo).ok_or(InvalidScope::PortBounds)?,
                    Port::from_int(hi).ok_or(InvalidScope::PortBounds)?,
                )?;
                Ok(RangeExpr::Absolute(Range::Endpoint(EndpointPattern {
                    host,
                    ports,
                })))
            }
            _ => Err(InvalidScope::PathPattern),
        },
        _ => Err(InvalidScope::PathPattern),
    }
}

/// 型引数・範囲引数を取れないエフェクトに書いた引数の誤り（E0513）を作る。名前解決と
/// 型検査が同じ文を出すように共有する。`Failure.Fail` は失敗の型の数、ほかのエフェクトは
/// 引数を取らないことを主文にし、範囲パラメータを書いた形には宣言の位置と、操作に範囲
/// パラメータを宣言する書き方を示す（設計書 02-04「Resolving scope arguments」）。
pub(crate) fn effect_arguments_diagnostic(
    e: &EffectRef,
    failure: bool,
    range: Option<(String, Option<Span>)>,
) -> crate::diag::Diagnostic {
    let d = DiagBuilder::new(DiagCode::E0513)
        .primary(e.span)
        .arg("name", dotted(&e.path))
        .arg("count", if failure { "1" } else { "0" });
    if failure {
        return d.help("failure").build_variant("failure_message");
    }
    let d = match range {
        Some((param, declaration)) => {
            let d = d.arg("param", param).note("range_param");
            let d = match declaration {
                Some(span) => d.secondary(span, "range_declared"),
                None => d,
            };
            d.help("operation")
        }
        None if e.scope.is_some() => d.note("scoped"),
        None => d,
    };
    d.build_variant("other_message")
}

// 範囲パラメータの宣言に書く種類の語（`[range R: path]` の `path`）。
fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Path => super::text::PATH_KIND,
        Kind::Host => super::text::HOST_KIND,
        Kind::Endpoint => super::text::ENDPOINT_KIND,
    }
}
