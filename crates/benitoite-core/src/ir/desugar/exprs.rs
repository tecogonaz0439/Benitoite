//! 表層の式とブロックをコア計算に移す（設計書 01-12「Desugaring from the surface language」「First-release extensions」）。
use super::*;

enum Callee<'a> {
    /// 束縛せずに頭とする名前（関数・組込み・欄・操作・生成判定関数）と、その辞書。
    Value(CoreVal, Vec<DictVal>),
    /// 先に評価して束縛した頭（Lean の `directCallee` が `none` を返す頭）。
    Bound(CoreVal),
    Refine(Box<(CoreVal, Vec<CoreVal>)>),
    Ctor {
        adt: BindingId,
        tag: u32,
        tys: Vec<Ty>,
        ret: Ty,
    },
    Method(&'a ast::NameExpr, NodeId),
}

impl Callee<'_> {
    /// 値の引数を束縛せずに渡す頭か。Lean の `S/Desugar.lean` の `directCallee` が `some` を返す
    /// 頭（束縛しない名前・辞書付きの関数・メソッド・操作）に当たる。構成子の呼び出しは Lean では
    /// 別の式（`conCall`）であり、欄の値でない引数を含むときは全ての引数を束縛するので含めない
    /// （設計書 01-12「Calls」）。全ての引数が欄の値のときの束縛しない形は `call` で別に扱う。
    fn keeps_values(&self) -> bool {
        match self {
            Callee::Value(..) | Callee::Refine(_) | Callee::Method(..) => true,
            Callee::Bound(_) | Callee::Ctor { .. } => false,
        }
    }
}

// 穴の値参照だけは計算の束縛を作らない（設計書 02-06「Desugaring」）。
enum ArgPlan<C> {
    Direct(Val<C>),
    Evaluate(C),
}

struct ListParts {
    ty: Ty,
    elem: Ty,
    before: Vec<CoreVal>,
    after: Vec<CoreVal>,
    spread: Option<CoreVal>,
}

enum StatementWrap {
    Builder(BuilderId, BuilderKind, Span),
    Eval(Vec<(Var, Comp)>, Span),
    Let(Var, Comp, Span),
    Match {
        pending: Vec<(Var, Comp)>,
        scrutinee: CoreVal,
        vars: Vec<Var>,
        pattern: CorePat,
        span: Span,
    },
}

impl State<'_> {
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn expr(
        &mut self,
        e: &ast::Expr,
        position: Position,
    ) -> Result<Comp, InternalError> {
        if let Some(text) = self.types.pattern_constants.get(e.id()) {
            return self.pattern_constant(text, e.span());
        }
        match e {
            ast::Expr::Lit(l) => self.literal(l.id, l.span),
            ast::Expr::Interp(e) => self.interpolation(e),
            ast::Expr::Name(n) => self.name_expr(n),
            ast::Expr::Unit(e) => Ok(unit(e.span)),
            ast::Expr::Paren(e) => self.parenthesized(e, position),
            ast::Expr::List(e) => self.list(e),
            ast::Expr::Call(e) => self.call(e, None, e.span),
            ast::Expr::Record(e) => self.record(e),
            ast::Expr::Binary(e) => self.binary(e, position),
            ast::Expr::Unary(e) => self.unary(e),
            ast::Expr::Pipe(e) => self.pipe(e),
            ast::Expr::If(e) => self.if_expr(e, position),
            ast::Expr::Match(e) => self.match_expr(e, position),
            ast::Expr::Lambda(e) => self.lambda(e),
            ast::Expr::Return(e) => self.return_expr(e, position),
            ast::Expr::Try(e) => self.try_expr(e),
            ast::Expr::Block(e) => self.block(&e.body, position),
            ast::Expr::Lazy(e) => self.lazy(e),
            ast::Expr::With(e) => self.with(e, position),
            ast::Expr::Handle(e) => self.handle(e),
            ast::Expr::Resume(e) => self.resume(e),
            ast::Expr::Error(e) => Err(error(format!("error expression {:?}", e.id))),
        }
    }

    /// 01-12「Names and literals」のリテラルと直接の負のリテラルの行。字面は読み直さない。
    fn literal(&self, node: NodeId, span: Span) -> Result<Comp, InternalError> {
        let c = self
            .types
            .lit_values
            .get(node)
            .ok_or_else(|| error(format!("missing lit_values for {node:?}")))?;
        Ok(returned(value(
            ValKind::Const(constant(c)?),
            self.ty(node)?,
            span,
        )))
    }
    /// パターンを読む目標で値の項にした定数の文字列式を、値のリテラルと同じ形で返す。
    /// 型は篩の無い String にする（定数の名前の位置の型は篩付きになりうる）。
    #[inline(never)]
    fn pattern_constant(
        &self,
        text: &std::sync::Arc<str>,
        span: Span,
    ) -> Result<Comp, InternalError> {
        Ok(returned(self.pattern_constant_value(text, span)))
    }
    /// 共有した文字列の値を、値のリテラルと同じ形にする。型は篩の無い String である。
    fn pattern_constant_value(&self, text: &std::sync::Arc<str>, span: Span) -> CoreVal {
        value(
            ValKind::Const(Const::Str(std::sync::Arc::<str>::clone(text))),
            basic(BuiltinTypeId::STRING),
            span,
        )
    }
    /// 印の付いた式なら、その文字列を返す。括弧は中の式まで見る。
    fn pattern_constant_text(&self, mut e: &ast::Expr) -> Option<&std::sync::Arc<str>> {
        loop {
            if let Some(text) = self.types.pattern_constants.get(e.id()) {
                return Some(text);
            }
            match e {
                ast::Expr::Paren(paren) => e = &paren.inner,
                ast::Expr::Lit(_)
                | ast::Expr::Interp(_)
                | ast::Expr::Name(_)
                | ast::Expr::Unit(_)
                | ast::Expr::List(_)
                | ast::Expr::Call(_)
                | ast::Expr::Record(_)
                | ast::Expr::Binary(_)
                | ast::Expr::Unary(_)
                | ast::Expr::Pipe(_)
                | ast::Expr::If(_)
                | ast::Expr::Match(_)
                | ast::Expr::Lambda(_)
                | ast::Expr::Return(_)
                | ast::Expr::Try(_)
                | ast::Expr::Block(_)
                | ast::Expr::Lazy(_)
                | ast::Expr::With(_)
                | ast::Expr::Handle(_)
                | ast::Expr::Resume(_)
                | ast::Expr::Error(_) => return None,
            }
        }
    }
    /// 01-12「Names and literals」の `(e)` の行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn parenthesized(
        &mut self,
        e: &ast::ParenExpr,
        position: Position,
    ) -> Result<Comp, InternalError> {
        self.expr(&e.inner, position)
    }

    /// 01-12「Names and literals」の局所・関数・組み込み・構成子の名前の各行。
    /// 初回リリース版の定数・操作・辞書を必要とする名前も、束縛の種類で分ける。
    fn name_expr(&mut self, n: &ast::NameExpr) -> Result<Comp, InternalError> {
        if self.is_refinement_check(n.id) {
            return self.refinement_check_lambda(n);
        }
        let id = self.reference(n.id)?;
        let kind = self.binding(id)?.kind;
        match kind {
            BindingKind::Local(_) => {
                let var = self
                    .locals
                    .get(&id)
                    .ok_or_else(|| error(format!("missing local for {:?}", n.id)))?;
                Ok(returned(variable(var, n.span)))
            }
            BindingKind::Const => Ok(returned(value(
                ValKind::ConstRef(id),
                super::decls::erase_scheme(self.declared(id)?.clone()).ret,
                n.span,
            ))),
            BindingKind::Method { .. } => self.dictionary_lambda(n),
            BindingKind::Fn | BindingKind::Op { .. }
                if !self.declared(id)?.class_constraints.is_empty() =>
            {
                self.dictionary_lambda(n)
            }
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::Field { .. }
            | BindingKind::Op { .. } => Ok(returned(self.direct_name(n)?)),
            BindingKind::Ctor { data, tag } => self.constructor_name(n, id, data, tag),
            BindingKind::Record => self.constructor_name(n, id, id, 0),
            BindingKind::Tester { .. } => {
                let mut value = self.direct_name(n)?;
                value.ty = value.ty.erase_refinements();
                Ok(returned(value))
            }
            BindingKind::ImplFn { .. }
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Trait
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RefinementBinder => Err(error(format!(
                "invalid value binding for {:?}: {kind:?}",
                n.id
            ))),
        }
    }

    pub(super) fn direct_name(&self, n: &ast::NameExpr) -> Result<CoreVal, InternalError> {
        self.direct_name_at(n, None)
    }

    /// 名前の式（直接の呼び出しの頭なら、その呼び出しの式）が記録した範囲の列。
    /// 値の参照は名前の式の鍵、直接の呼び出しは呼び出しの式の鍵である
    /// （設計書 02-05「Representation of types and effects」）。範囲パラメータを宣言した束縛で
    /// 列が無ければ、型検査の出力と脱糖の前提が食い違っている。
    pub(super) fn range_arguments(
        &self,
        n: &ast::NameExpr,
        call: Option<NodeId>,
        binding: BindingId,
    ) -> Result<Vec<crate::types::builtin::RangeIndex>, InternalError> {
        let accepted = call
            .and_then(|call| self.types.call_ranges.get(call))
            .or_else(|| self.types.call_ranges.get(n.id))
            .cloned();
        let declared = self
            .types
            .range_signatures
            .get(binding)
            .is_some_and(|signature| signature.range_count() > 0);
        match accepted {
            Some(ranges) => Ok(ranges),
            None if declared => Err(error(format!(
                "missing accepted call ranges for {:?}",
                n.id
            ))),
            None => Ok(Vec::new()),
        }
    }

    fn direct_name_at(
        &self,
        n: &ast::NameExpr,
        call: Option<NodeId>,
    ) -> Result<CoreVal, InternalError> {
        let id = self.reference(n.id)?;
        let args = self.targs(n.id, id)?;
        // 頭は篩を残した型の引数を持ち、値の型は芯の引数で代入する（設計書 02-06「Core IR」）。
        let erased = args.erase_refinements();
        let mut result = match self.binding(id)?.kind {
            BindingKind::Fn | BindingKind::Field { .. } => {
                let ranges = match call {
                    Some(call) => {
                        let ranges = self
                            .types
                            .call_ranges
                            .get(call)
                            .or_else(|| self.types.call_ranges.get(n.id))
                            .cloned();
                        match ranges {
                            Some(ranges) => ranges,
                            None if self
                                .types
                                .range_signatures
                                .get(id)
                                .is_some_and(|signature| signature.range_count() > 0) =>
                            {
                                return Err(error(format!(
                                    "missing accepted call ranges for {call:?}"
                                )));
                            }
                            None => Vec::new(),
                        }
                    }
                    None => {
                        let ranges = self.types.call_ranges.get(n.id).cloned();
                        match ranges {
                            Some(ranges) => ranges,
                            None if self
                                .types
                                .range_signatures
                                .get(id)
                                .is_some_and(|signature| signature.range_count() > 0) =>
                            {
                                return Err(error(format!(
                                    "range function referenced without call ranges at {:?}",
                                    n.id
                                )));
                            }
                            None => Vec::new(),
                        }
                    }
                };
                // 範囲は呼び出し先のスキームに先に当て、その後に型引数を代入する。
                // 型引数の側に残る呼出し元の範囲変数を、呼び出し先の列で読み替えない。
                let scheme = super::decls::erase_scheme(self.declared(id)?.clone());
                let scheme = match self.types.range_signatures.get(id) {
                    Some(signature) => signature
                        .instantiate_indices_user(&scheme, &ranges, &self.range_kinds)
                        .ok_or_else(|| error("function reference range instantiation failed"))?,
                    None => scheme,
                };
                let ty = scheme.fn_ty().subst(&erased.tys, &erased.effects);
                Ok(value(
                    ValKind::TopFn {
                        def: id,
                        targs: args.clone(),
                        ranges,
                    },
                    ty,
                    n.span,
                ))
            }
            BindingKind::BuiltinFn(b) => self.builtin(b, Some(id), None, args.clone(), n.span),
            BindingKind::Op { .. } => {
                if let Some(b) = self.resolved.builtin_ops.get(id) {
                    self.builtin(*b, Some(id), Some(id), args.clone(), n.span)
                } else {
                    // 操作自身の範囲パラメータは、メソッドと同じく呼び出しの式か
                    // 名前の式の列で具体化する（設計書 01-06「Typing effect declarations and handlers (first release)」）。
                    let ranges = self.range_arguments(n, call, id)?;
                    let scheme = super::decls::erase_scheme(self.declared(id)?.clone());
                    let scheme = match self.types.range_signatures.get(id) {
                        Some(signature) => signature
                            .instantiate_indices_user(&scheme, &ranges, &self.range_kinds)
                            .ok_or_else(|| {
                                error("operation reference range instantiation failed")
                            })?,
                        None => scheme,
                    };
                    let ty = scheme.fn_ty().subst(&erased.tys, &erased.effects);
                    Ok(value(
                        ValKind::Op {
                            op: id,
                            targs: args.clone(),
                            ranges,
                        },
                        ty,
                        n.span,
                    ))
                }
            }
            BindingKind::Tester { .. } => {
                let ty = self
                    .declared(id)?
                    .fn_ty()
                    .subst(&erased.tys, &erased.effects)
                    .erase_refinements();
                Ok(value(
                    ValKind::TopFn {
                        def: id,
                        targs: args.clone(),
                        ranges: Vec::new(),
                    },
                    ty,
                    n.span,
                ))
            }
            BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Ctor { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => Err(error(format!(
                "invalid bindings kind for direct callee at {:?}",
                n.id
            ))),
        }?;
        if let ValKind::Builtin { id: b, ranges, .. } = &mut result.kind {
            let accepted = self
                .types
                .call_ranges
                .get(n.id)
                .or_else(|| call.and_then(|call| self.types.call_ranges.get(call)))
                .cloned();
            let has_ranges = crate::builtin_catalog::table::builtin_range_signature(*b)
                .is_some_and(|signature| signature.range_count() > 0);
            let accepted = match accepted {
                Some(accepted) => accepted,
                None if has_ranges => {
                    return Err(error(format!(
                        "missing accepted call ranges for {:?}",
                        n.id
                    )));
                }
                None => Vec::new(),
            };
            // 組み込みの参照の型は、列があればその列で名の式の型を具体化し、
            // 列が無ければ型検査が記録した型を使う。名前の式の型は署名の
            // 範囲変数を含むことがあるので、列があるときは具体化する。
            let scheme = super::decls::erase_scheme(self.declared(id)?.clone());
            let scheme = match self.types.range_signatures.get(id) {
                Some(signature) => signature
                    .instantiate_indices(
                        &scheme,
                        &accepted,
                        matches!(self.binding(id)?.kind, BindingKind::Op { .. }),
                        &self.range_kinds,
                    )
                    .ok_or_else(|| error("builtin reference range instantiation failed"))?,
                None => scheme,
            };
            let ty = scheme.fn_ty().subst(&erased.tys, &erased.effects);
            *ranges = accepted;
            result.ty = ty;
        }
        // 名前・型・エフェクトは、範囲の列で具体化した参照の型から保つ。
        // 型検査の名前の式の型は呼び出し先の範囲変数を含むため、上書きしない。
        Ok(result)
    }

    /// 01-12「Names and literals」の、構成子を呼ばずに値として使う二つの行。
    fn constructor_name(
        &mut self,
        n: &ast::NameExpr,
        binding: BindingId,
        adt: BindingId,
        tag: u32,
    ) -> Result<Comp, InternalError> {
        let args = self.targs(n.id, binding)?;
        let tys = value_types(&args)?;
        let ty = self.ty(n.id)?;
        let ty = if matches!(ty, Ty::Fn(_)) {
            ty
        } else {
            let erased = args.erase_refinements();
            super::decls::erase_scheme(self.declared(binding)?.clone())
                .fn_ty()
                .subst(&erased.tys, &erased.effects)
        };
        let Ty::Fn(f) = ty else {
            return Err(error("constructor scheme is not a function"));
        };
        if f.params.is_empty() {
            return Ok(returned(value(
                ValKind::Ctor {
                    adt,
                    tag,
                    tys,
                    args: vec![],
                },
                f.ret,
                n.span,
            )));
        }
        let id = self.body_id()?;
        let params = f
            .params
            .iter()
            .map(|t| self.var(None, t.clone()))
            .collect::<Result<Vec<_>, _>>()?;
        let body = returned(value(
            ValKind::Ctor {
                adt,
                tag,
                tys,
                args: params.iter().map(|p| variable(p, n.span)).collect(),
            },
            f.ret.clone(),
            n.span,
        ));
        Ok(returned(value(
            ValKind::Lambda(Box::new(Lambda {
                param_names: f.param_names.clone(),
                id,
                params,
                body,
                span: n.span,
            })),
            Ty::Fn(f),
            n.span,
        )))
    }

    fn prepare<'e>(
        &mut self,
        callee: &'e ast::Expr,
        pending: &mut Vec<(Var, Comp)>,
        span: Span,
        call: NodeId,
    ) -> Result<Callee<'e>, InternalError> {
        // 標準 raise は表層の専用値であり、普通の操作名の直接呼び出しと
        // 区別して先に値へ束縛する（設計書 01-12「Surface checking of typed failure」）。
        if let ast::Expr::Name(n) = callee
            && self.resolved.refs.get(n.id).copied() != self.failure_raise_binding
        {
            if self.is_refinement_check(n.id) {
                return Ok(Callee::Refine(Box::new(self.refinement_check(n)?)));
            }
            let id = self.reference(n.id)?;
            match self.binding(id)?.kind {
                BindingKind::Ctor { data, tag } => {
                    let args = self.targs(n.id, id)?;
                    let erased = args.erase_refinements();
                    let Ty::Fn(f) = super::decls::erase_scheme(self.declared(id)?.clone())
                        .fn_ty()
                        .subst(&erased.tys, &erased.effects)
                    else {
                        return Err(error("constructor scheme is not a function"));
                    };
                    return Ok(Callee::Ctor {
                        adt: data,
                        tag,
                        tys: value_types(&args)?,
                        ret: f.ret,
                    });
                }
                BindingKind::Method { .. } => return Ok(Callee::Method(n, call)),
                BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::Field { .. }
                | BindingKind::Op { .. } => {
                    return Ok(Callee::Value(
                        self.direct_name_at(n, Some(call))?,
                        self.name_dicts(n, id, span)?,
                    ));
                }
                BindingKind::Tester { .. } => {
                    let mut value = self.direct_name(n)?;
                    value.ty = value.ty.erase_refinements();
                    return Ok(Callee::Value(value, self.name_dicts(n, id, span)?));
                }
                BindingKind::Local(_)
                | BindingKind::Const
                | BindingKind::ImplFn { .. }
                | BindingKind::Data
                | BindingKind::BuiltinType(_)
                | BindingKind::Alias
                | BindingKind::ExternalType
                | BindingKind::Record
                | BindingKind::Trait
                | BindingKind::Effect
                | BindingKind::BuiltinEffect(_)
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::RangeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RefinementBinder => {}
            }
        }
        Ok(Callee::Bound(self.eval(callee, pending)?))
    }
    fn invoke(
        &self,
        callee: Callee<'_>,
        args: Vec<CoreVal>,
        span: Span,
    ) -> Result<Comp, InternalError> {
        match callee {
            Callee::Value(func, dicts) => app(func, dicts, args, span),
            Callee::Bound(func) => app(func, vec![], args, span),
            Callee::Refine(call) => {
                let (func, hidden) = *call;
                let mut args = args;
                args.extend(hidden);
                app(func, vec![], args, span)
            }
            Callee::Ctor { adt, tag, tys, ret } => Ok(returned(value(
                ValKind::Ctor {
                    adt,
                    tag,
                    tys,
                    args,
                },
                ret,
                span,
            ))),
            Callee::Method(n, call) => self.method(n, Some(call), args, span),
        }
    }

    /// 01-12「Calls」の構成子とそのほかの呼び出しの行。展開後の呼び出しもここを通す。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn call(
        &mut self,
        e: &ast::CallExpr,
        inserted: Option<CoreVal>,
        span: Span,
    ) -> Result<Comp, InternalError> {
        if let Some(op) = self.types.builder_ops.get(e.id).cloned() {
            return self.builder_operation(e, &op);
        }
        let plan = self.call_plan(e, inserted.is_some())?;
        if e.args.iter().any(|a| a.placeholder().is_some()) {
            return self.placeholder(e, span);
        }
        let mut pending = vec![];
        let callee = self.prepare(&e.callee, &mut pending, span, e.id)?;
        // 直接の頭の呼び出しは、値の引数を束縛せずに元の値のまま渡し、値でない引数だけを
        // 書いた順に一度ずつ束縛する。パイプの挿入値を持つ呼び出しと、束縛した頭の
        // 呼び出しは、全ての引数を書いた順に束縛する（設計書 01-12「Calls」、Lean の
        // `desugarCall` と、パイプの `callComp`・構成子の `conCall`）。値の評価は効果を持たない
        // ので、評価の順と回数は変わらない。構成子の呼び出しで全ての引数が欄の値なら、
        // 束縛せずに直接の値を並べる（同「Calls」の構成子の行）。
        let keeps_values = inserted.is_none() && callee.keeps_values();
        // 計画の目標型は既に閉じているため、入れ子の検査も元の位置で評価する
        // （設計書 02-06「Desugaring」）。値の保存と宣言順の配置は通常の呼び出しと共通である。
        let mut source = Vec::with_capacity(e.args.len());
        let mut field_values = inserted.is_none() && matches!(callee, Callee::Ctor { .. });
        if field_values {
            for arg in &e.args {
                let arg = arg.expr().ok_or_else(|| error("unexpanded placeholder"))?;
                match self.field_value(arg)? {
                    Some(value) => source.push(value),
                    None => {
                        field_values = false;
                        source.clear();
                        break;
                    }
                }
            }
        }
        if !field_values {
            for arg in &e.args {
                let arg = arg.expr().ok_or_else(|| error("unexpanded placeholder"))?;
                source.push(if keeps_values {
                    self.direct_argument(arg, &mut pending)?
                } else {
                    self.eval(arg, &mut pending)?
                });
            }
        }
        let args = planned_arguments(&plan, inserted, source)?;
        Ok(finish(pending, self.invoke(callee, args, span)?, span))
    }

    /// 直接の頭の呼び出しの一つの引数。値の式（Lean の `S/Desugar.lean` の `Expr.valueOf?`）は
    /// 束縛せずにその値を返し、ほかの式は束縛する（設計書 01-12「Calls」）。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn direct_argument(
        &mut self,
        e: &ast::Expr,
        pending: &mut Vec<(Var, Comp)>,
    ) -> Result<CoreVal, InternalError> {
        if let Some(value) = self.argument_list_value(e)? {
            return Ok(value);
        }
        let is_value = self.value_expression(e)?;
        let comp = self.expr(e, Position::Other)?;
        if !is_value {
            return bind(self, comp, pending);
        }
        // 値の式は値を返す計算に移る。違う形なら脱糖の不具合として止める。
        let CompKind::Return(value) = comp.kind else {
            return Err(error("value argument does not desugar to a value"));
        };
        Ok(value)
    }

    /// 引数の位置だけで、値だけを並べたリストを束縛せず渡す。通常のリスト式は
    /// 要素を一度ずつ束縛する既存の脱糖を保つ（設計書 01-12「Calls」）。
    #[inline(never)]
    fn argument_list_value(
        &mut self,
        mut expression: &ast::Expr,
    ) -> Result<Option<CoreVal>, InternalError> {
        while let ast::Expr::Paren(paren) = expression {
            expression = &paren.inner;
        }
        let ast::Expr::List(list) = expression else {
            return Ok(None);
        };
        // 要素は Lean の `valueOf?` の値（構成子の呼出しと record の構成を含む）でなければ
        // リストを束縛せずに渡さない（設計書 01-12「Calls」）。
        let mut values = Vec::with_capacity(list.elems.len());
        for element in &list.elems {
            let ast::ListElem::Expr(element) = element else {
                return Ok(None);
            };
            let Some(value) = self.term_value(element)? else {
                return Ok(None);
            };
            values.push(value);
        }
        let ty = self.ty(list.id)?;
        if !matches!(ty.base(), Ty::Con(TyCon::Builtin(builtin), arguments, _) if *builtin == BuiltinTypeId::LIST && arguments.len() == 1)
        {
            return Err(error("list argument type expected"));
        }
        Ok(Some(value(ValKind::List(values), ty, list.span)))
    }

    /// 式が引数の位置で束縛せずに渡す値（Lean の `Expr.argValueOf?` のうち構成子の呼出しと
    /// record の構成を除いた形）か。局所の名前・リテラル・直接の負のリテラル・`()`・
    /// 引数の無い構成子に限る。括弧は中の値として読む。
    /// 構成子の名前は、脱糖が引数の無い構成子の値を返したときだけ値の式とする（引数を持つ
    /// 構成子はラムダであり、Lean の `conValue` に当たる）。
    fn value_expression(&self, mut e: &ast::Expr) -> Result<bool, InternalError> {
        if self.pattern_constant_text(e).is_some() {
            return Ok(true);
        }
        while let ast::Expr::Paren(paren) = e {
            e = &paren.inner;
        }
        Ok(match e {
            ast::Expr::Lit(_) | ast::Expr::Unit(_) => true,
            ast::Expr::Unary(u) => {
                u.op == ast::UnOp::Neg
                    && matches!(
                        self.types.lit_values.get(u.id),
                        Some(
                            ConstValue::Integer(_)
                                | ConstValue::Integer8(_)
                                | ConstValue::Integer16(_)
                                | ConstValue::Integer32(_)
                                | ConstValue::Float(_)
                                | ConstValue::Float32(_)
                                | ConstValue::Decimal(_)
                        )
                    )
            }
            ast::Expr::Name(n) => match self.binding(self.reference(n.id)?)?.kind {
                BindingKind::Local(_) => true,
                BindingKind::Ctor { .. } | BindingKind::Record => {
                    self.declared(self.reference(n.id)?)?.params.is_empty()
                }
                BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Const
                | BindingKind::Data
                | BindingKind::BuiltinType(_)
                | BindingKind::Alias
                | BindingKind::ExternalType
                | BindingKind::Field { .. }
                | BindingKind::Tester { .. }
                | BindingKind::Trait
                | BindingKind::Method { .. }
                | BindingKind::Effect
                | BindingKind::BuiltinEffect(_)
                | BindingKind::Op { .. }
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RangeParam { .. }
                | BindingKind::RefinementBinder => false,
            },
            ast::Expr::Interp(_)
            | ast::Expr::Paren(_)
            | ast::Expr::List(_)
            | ast::Expr::Call(_)
            | ast::Expr::Record(_)
            | ast::Expr::Binary(_)
            | ast::Expr::Pipe(_)
            | ast::Expr::If(_)
            | ast::Expr::Match(_)
            | ast::Expr::Lambda(_)
            | ast::Expr::Return(_)
            | ast::Expr::Try(_)
            | ast::Expr::Block(_)
            | ast::Expr::Lazy(_)
            | ast::Expr::With(_)
            | ast::Expr::Handle(_)
            | ast::Expr::Resume(_)
            | ast::Expr::Error(_) => false,
        })
    }

    /// 欄の位置の値（Lean の `Expr.fieldValueOf?`）なら、その値を束縛せずに返す。
    /// 全ての要素が値の式であるリストも欄の値とする（設計書 01-12「Calls」「Records」）。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn field_value(&mut self, mut e: &ast::Expr) -> Result<Option<CoreVal>, InternalError> {
        if let Some(text) = self.pattern_constant_text(e) {
            return Ok(Some(self.pattern_constant_value(text, e.span())));
        }
        while let ast::Expr::Paren(paren) = e {
            e = &paren.inner;
        }
        let ast::Expr::List(list) = e else {
            return self.term_value(e);
        };
        let mut values = Vec::with_capacity(list.elems.len());
        for element in &list.elems {
            let ast::ListElem::Expr(element) = element else {
                return Ok(None);
            };
            let Some(value) = self.term_value(element)? else {
                return Ok(None);
            };
            values.push(value);
        }
        Ok(Some(value(
            ValKind::List(values),
            self.ty(list.id)?,
            list.span,
        )))
    }

    /// 値の式（Lean の `Expr.valueOf?`）なら、その値を束縛せずに返す。
    /// 全ての引数が欄の値である構成子の呼出しと、更新でない record の構成を含む
    /// （設計書 01-12「Calls」「Records」）。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn term_value(&mut self, mut e: &ast::Expr) -> Result<Option<CoreVal>, InternalError> {
        if let Some(text) = self.pattern_constant_text(e) {
            return Ok(Some(self.pattern_constant_value(text, e.span())));
        }
        while let ast::Expr::Paren(paren) = e {
            e = &paren.inner;
        }
        match e {
            ast::Expr::Call(call) => {
                let ast::Expr::Name(name) = call.callee.as_ref() else {
                    return Ok(None);
                };
                let id = self.reference(name.id)?;
                let BindingKind::Ctor { data, tag } = self.binding(id)?.kind else {
                    return Ok(None);
                };
                if call.args.iter().any(|a| a.placeholder().is_some()) {
                    return Ok(None);
                }
                let mut source = Vec::with_capacity(call.args.len());
                for arg in &call.args {
                    let arg = arg.expr().ok_or_else(|| error("unexpanded placeholder"))?;
                    let Some(value) = self.field_value(arg)? else {
                        return Ok(None);
                    };
                    source.push(value);
                }
                let targs = self.targs(name.id, id)?;
                let erased = targs.erase_refinements();
                let Ty::Fn(f) = super::decls::erase_scheme(self.declared(id)?.clone())
                    .fn_ty()
                    .subst(&erased.tys, &erased.effects)
                else {
                    return Err(error("constructor scheme is not a function"));
                };
                let tys = value_types(&targs)?;
                let plan = self.call_plan(call, false)?;
                let args = planned_arguments(&plan, None, source)?;
                Ok(Some(value(
                    ValKind::Ctor {
                        adt: data,
                        tag,
                        tys,
                        args,
                    },
                    f.ret,
                    call.span,
                )))
            }
            ast::Expr::Record(record) => {
                if record.base.is_some() {
                    return Ok(None);
                }
                let adt = self.reference(record.id)?;
                let fields = self
                    .types
                    .adts
                    .get(adt)
                    .and_then(|a| a.record.as_ref())
                    .cloned()
                    .ok_or_else(|| error("missing record fields"))?;
                let mut written: BTreeMap<BindingId, &ast::Expr> = BTreeMap::new();
                for field in &record.fields {
                    written.insert(self.reference(field.id)?, &field.value);
                }
                let mut args = Vec::with_capacity(fields.len());
                for field in &fields {
                    let Some(expr) = written.get(&field.binding) else {
                        return Ok(None);
                    };
                    let Some(value) = self.field_value(expr)? else {
                        return Ok(None);
                    };
                    args.push(value);
                }
                let tys = value_types(&self.targs(record.id, adt)?)?;
                let ty = self.ty(record.id)?;
                Ok(Some(value(
                    ValKind::Ctor {
                        adt,
                        tag: 0,
                        tys,
                        args,
                    },
                    ty,
                    record.span,
                )))
            }
            ast::Expr::Lit(_)
            | ast::Expr::Interp(_)
            | ast::Expr::Name(_)
            | ast::Expr::Unit(_)
            | ast::Expr::Paren(_)
            | ast::Expr::List(_)
            | ast::Expr::Binary(_)
            | ast::Expr::Unary(_)
            | ast::Expr::Pipe(_)
            | ast::Expr::If(_)
            | ast::Expr::Match(_)
            | ast::Expr::Lambda(_)
            | ast::Expr::Return(_)
            | ast::Expr::Try(_)
            | ast::Expr::Block(_)
            | ast::Expr::Lazy(_)
            | ast::Expr::With(_)
            | ast::Expr::Handle(_)
            | ast::Expr::Resume(_)
            | ast::Expr::Error(_) => {
                if !self.value_expression(e)? {
                    return Ok(None);
                }
                let comp = self.expr(e, Position::Other)?;
                let CompKind::Return(value) = comp.kind else {
                    return Err(error("value expression does not desugar to a value"));
                };
                Ok(Some(value))
            }
        }
    }

    /// 対応表は検査済みの出力であり、欠落や不正を位置指定で補わない（設計書 02-06「Desugaring」）。
    pub(super) fn call_plan(
        &self,
        e: &ast::CallExpr,
        inserted: bool,
    ) -> Result<crate::typeck::CallPlan, InternalError> {
        let named = e.args.iter().any(|a| matches!(a, ast::Arg::Named(_)));
        let plan = self.types.call_plans.get(e.id).ok_or_else(|| {
            error(if named {
                "named call has no argument plan"
            } else {
                "call has no argument plan"
            })
        })?;
        let Ty::Fn(f) = self.ty(e.callee.id())? else {
            return Err(error("call callee has no function type"));
        };
        if usize::try_from(plan.arity).ok() != Some(f.params.len())
            || plan.inserted_first != inserted
            || plan.source_to_param.len() != e.args.len()
            || plan.hole_names.len() != e.args.iter().filter(|a| a.placeholder().is_some()).count()
        {
            return Err(error("invalid call argument plan"));
        }
        let mut occupied = vec![false; f.params.len()];
        if inserted {
            let slot = occupied
                .first_mut()
                .ok_or_else(|| error("inserted argument has no parameter"))?;
            *slot = true;
        }
        for (arg, position) in e.args.iter().zip(&plan.source_to_param) {
            let i =
                usize::try_from(*position).map_err(|_| error("argument position exceeds usize"))?;
            let slot = occupied
                .get_mut(i)
                .ok_or_else(|| error("argument position out of range"))?;
            if *slot {
                return Err(error("duplicate argument position"));
            }
            *slot = true;
            if let ast::Arg::Named(a) = arg
                && f.param_names.get(i) != Some(&a.name.text)
            {
                return Err(error("named call has no argument plan"));
            }
        }
        if occupied.iter().any(|present| !present) {
            return Err(error("missing argument position"));
        }
        Ok(plan.clone())
    }

    /// 01-12「Calls」の前段にあるプレースホルダの展開（設計書 01-02「Placeholders for partial application」）。
    fn placeholder(&mut self, e: &ast::CallExpr, span: Span) -> Result<Comp, InternalError> {
        let plan = self.call_plan(e, false)?;
        let id = self.body_id()?;
        let mut params = vec![];
        for arg in &e.args {
            if let Some(p) = arg.placeholder() {
                params.push(self.var(None, self.ty(p.id)?)?);
            }
        }
        let Ty::Fn(ty) = self.ty(e.id)? else {
            return Err(error("placeholder call does not have a function type"));
        };
        if ty.param_names != plan.hole_names {
            return Err(error("placeholder names do not match argument plan"));
        }
        let conts = std::mem::take(&mut self.conts);
        let return_ty = self.return_ty.replace(ty.ret);
        let body = (|| {
            let mut parameters = params.iter();
            let mut pending = vec![];
            let callee = self.prepare(&e.callee, &mut pending, span, e.id)?;
            let mut args = vec![];
            for arg in &e.args {
                args.push(if let Some(e) = arg.expr() {
                    ArgPlan::Evaluate(self.expr(e, Position::Other)?)
                } else if let Some(p) = arg.placeholder() {
                    let v = parameters
                        .next()
                        .ok_or_else(|| error("missing placeholder parameter"))?;
                    ArgPlan::Direct(variable(v, p.span))
                } else {
                    return Err(error("invalid placeholder argument"));
                });
            }
            let args = self.sequence_args(args, &mut pending)?;
            let args = planned_arguments(&plan, None, args)?;
            let body = finish(pending, self.invoke(callee, args, span)?, span);
            Ok::<_, InternalError>(body)
        })();
        self.return_ty = return_ty;
        self.conts = conts;
        let body = body?;
        let effects = self
            .types
            .lambda_effects
            .get(e.id)
            .cloned()
            .ok_or_else(|| error(format!("missing lambda_effects for {:?}", e.id)))?;
        let ty = self.ty(e.id)?;
        let raw = self
            .types
            .expr_types
            .get(e.id)
            .cloned()
            .ok_or_else(|| error(format!("missing expr_types for {:?}", e.id)))?;
        let Ty::Fn(raw_fn) = raw.base() else {
            return Err(error("placeholder call does not have a function type"));
        };
        if raw_fn.effects != effects
            || !matches!(&ty, Ty::Fn(f) if f.params == params.iter().map(|p| p.ty.clone()).collect::<Vec<_>>())
        {
            return Err(error("placeholder signature does not match inferred type"));
        }
        Ok(returned(value(
            ValKind::Lambda(Box::new(Lambda {
                param_names: match &ty {
                    Ty::Fn(f) => f.param_names.clone(),
                    // ラムダの型の基が関数なら、同じ引数名を使う。
                    Ty::Refined(r) => match r.base() {
                        Ty::Fn(f) => f.param_names.clone(),
                        Ty::Con(..)
                        | Ty::Param(_)
                        | Ty::App(..)
                        | Ty::Rigid { .. }
                        | Ty::Refined(_) => Vec::new(),
                    },
                    Ty::Con(..) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => Vec::new(),
                },
                id,
                params,
                body,
                span,
            })),
            ty,
            span,
        )))
    }

    fn sequence_args(
        &mut self,
        plans: Vec<ArgPlan<Comp>>,
        pending: &mut Vec<(Var, Comp)>,
    ) -> Result<Vec<CoreVal>, InternalError> {
        plans
            .into_iter()
            .map(|plan| match plan {
                ArgPlan::Direct(value) => Ok(value),
                ArgPlan::Evaluate(comp) => bind(self, comp, pending),
            })
            .collect()
    }

    /// 01-12「Calls」のパイプの行。左辺を先に一度だけ評価する。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn pipe(&mut self, p: &ast::PipeExpr) -> Result<Comp, InternalError> {
        let mut pending = vec![];
        let left = self.eval(&p.lhs, &mut pending)?;
        let body = if let ast::Expr::Call(c) = p.rhs.as_ref()
            && !c.args.iter().any(|a| a.placeholder().is_some())
        {
            self.call(c, Some(left), p.span)?
        } else {
            let callee = self.prepare(&p.rhs, &mut pending, p.span, p.id)?;
            self.invoke(callee, vec![left], p.span)?
        };
        Ok(finish(pending, body, p.span))
    }

    /// 01-12「Operators」の二項演算の行、および `and`・`or` の二つの行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn binary(&mut self, e: &ast::BinaryExpr, position: Position) -> Result<Comp, InternalError> {
        let mut pending = vec![];
        let lhs = self.eval(&e.lhs, &mut pending)?;
        if matches!(e.op, ast::BinOp::And | ast::BinOp::Or) {
            let rhs_position = if position == Position::Tail {
                Position::Tail
            } else {
                Position::Other
            };
            let rhs = self.expr(&e.rhs, rhs_position)?;
            self.finish_logic_binary(e, pending, lhs, rhs)
        } else {
            let rhs = self.eval(&e.rhs, &mut pending)?;
            self.finish_strict_binary(e, pending, lhs, rhs)
        }
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_logic_binary(
        &self,
        e: &ast::BinaryExpr,
        pending: Vec<(Var, Comp)>,
        lhs: CoreVal,
        rhs: Comp,
    ) -> Result<Comp, InternalError> {
        let fixed = boolean(e.op == ast::BinOp::Or, e.span);
        let (then_branch, else_branch) = if e.op == ast::BinOp::And {
            (rhs, fixed)
        } else {
            (fixed, rhs)
        };
        let body = branching(lhs, then_branch, else_branch, self.ty(e.id)?, e.span);
        Ok(finish(pending, body, e.span))
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_strict_binary(
        &self,
        e: &ast::BinaryExpr,
        pending: Vec<(Var, Comp)>,
        lhs: CoreVal,
        rhs: CoreVal,
    ) -> Result<Comp, InternalError> {
        let operand = self
            .types
            .operand_types
            .get(e.id)
            .ok_or_else(|| error(format!("missing operand_types for {:?}", e.id)))?;
        let (id, tys) = match e.op {
            ast::BinOp::Eq | ast::BinOp::Ne => (
                table::equality_builtin(e.op == ast::BinOp::Ne)
                    .ok_or_else(|| error("missing equality_builtin"))?,
                // 型の引数 T は、明示の型の引数と同じく篩とともに写す。芯にすると、Set の要素・
                // Map のキーなど不変の位置に篩を持つオペランドが `eq[T]` の引数に適合しない
                // （設計書 02-06「Core IR」）。下位 IR へ移すときに芯へ戻る（同「Passing lower IR to code generation」）。
                vec![TypeArg::Ty(operand.clone())],
            ),
            ast::BinOp::Add
            | ast::BinOp::Sub
            | ast::BinOp::Mul
            | ast::BinOp::Div
            | ast::BinOp::IntDiv
            | ast::BinOp::Mod
            | ast::BinOp::Lt
            | ast::BinOp::Le
            | ast::BinOp::Gt
            | ast::BinOp::Ge => {
                let op = match e.op {
                    ast::BinOp::Add => OperatorKind::Add,
                    ast::BinOp::Sub => OperatorKind::Sub,
                    ast::BinOp::Mul => OperatorKind::Mul,
                    ast::BinOp::Div => OperatorKind::Div,
                    ast::BinOp::IntDiv => OperatorKind::IntDiv,
                    ast::BinOp::Mod => OperatorKind::Mod,
                    ast::BinOp::Lt => OperatorKind::Lt,
                    ast::BinOp::Le => OperatorKind::Le,
                    ast::BinOp::Gt => OperatorKind::Gt,
                    ast::BinOp::Ge => OperatorKind::Ge,
                    ast::BinOp::Eq | ast::BinOp::Ne | ast::BinOp::And | ast::BinOp::Or => {
                        return Err(error("invalid arithmetic operator"));
                    }
                };
                (
                    table::operator_builtin(op, basic_id(operand)?)
                        .ok_or_else(|| error(format!("missing operator_builtin for {:?}", e.id)))?,
                    vec![],
                )
            }
            ast::BinOp::And | ast::BinOp::Or => {
                return Err(error("invalid strict logical operator"));
            }
        };
        let body = app(
            self.table_builtin(id, tys, e.span)?,
            vec![],
            vec![lhs, rhs],
            e.span,
        )?;
        Ok(finish(pending, body, e.span))
    }

    /// 01-12「Operators」の `-e` と `not e` の二つの行。直接の負のリテラルは定数にする。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn unary(&mut self, e: &ast::UnaryExpr) -> Result<Comp, InternalError> {
        if self.types.lit_values.get(e.id).is_some() {
            return self.literal(e.id, e.span);
        }
        let mut pending = vec![];
        let operand = self.eval(&e.operand, &mut pending)?;
        self.finish_unary(e, pending, operand)
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_unary(
        &self,
        e: &ast::UnaryExpr,
        pending: Vec<(Var, Comp)>,
        operand: CoreVal,
    ) -> Result<Comp, InternalError> {
        let body = match e.op {
            ast::UnOp::Not => branching(
                operand,
                boolean(false, e.span),
                boolean(true, e.span),
                self.ty(e.id)?,
                e.span,
            ),
            ast::UnOp::Neg => {
                let ty = self
                    .types
                    .operand_types
                    .get(e.id)
                    .ok_or_else(|| error(format!("missing operand_types for {:?}", e.id)))?;
                let id = table::operator_builtin(OperatorKind::Neg, basic_id(ty)?)
                    .ok_or_else(|| error(format!("missing operator_builtin for {:?}", e.id)))?;
                app(
                    self.table_builtin(id, vec![], e.span)?,
                    vec![],
                    vec![operand],
                    e.span,
                )?
            }
        };
        Ok(finish(pending, body, e.span))
    }

    /// 01-12「Lists, lambdas, conditionals, and match」のラムダの行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn lambda(&mut self, e: &ast::LambdaExpr) -> Result<Comp, InternalError> {
        let id = self.body_id()?;
        let params = e
            .params
            .iter()
            .map(|p| self.local(p.id, Some(p.name.text.clone()), self.ty(p.id)?))
            .collect::<Result<Vec<_>, _>>()?;
        let Ty::Fn(ty) = self.ty(e.id)? else {
            return Err(error("lambda does not have a function type"));
        };
        let conts = std::mem::take(&mut self.conts);
        let return_ty = self.return_ty.replace(ty.ret);
        let body = self.block(&e.body, Position::Tail);
        self.return_ty = return_ty;
        self.conts = conts;
        let body = body?;
        let eff = self
            .types
            .lambda_effects
            .get(e.id)
            .cloned()
            .ok_or_else(|| error(format!("missing lambda_effects for {:?}", e.id)))?;
        // IR の型は篩を落とした形を持つ。潜在エフェクトの失敗の型の篩は
        // 交換の型注釈（`lambda_effects`）に残し、核の値の型では落とす。
        let ty = Ty::Fn(Box::new(crate::types::FnTy {
            param_names: ty.param_names,
            params: params.iter().map(|p| p.ty.clone()).collect(),
            ret: body.ty.clone(),
            effects: eff,
        }))
        .erase_refinements();
        Ok(returned(value(
            ValKind::Lambda(Box::new(Lambda {
                param_names: match &ty {
                    Ty::Fn(f) => f.param_names.clone(),
                    // ラムダの型の基が関数なら、同じ引数名を使う。
                    Ty::Refined(r) => match r.base() {
                        Ty::Fn(f) => f.param_names.clone(),
                        Ty::Con(..)
                        | Ty::Param(_)
                        | Ty::App(..)
                        | Ty::Rigid { .. }
                        | Ty::Refined(_) => Vec::new(),
                    },
                    Ty::Con(..) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => Vec::new(),
                },
                id,
                params,
                body,
                span: e.span,
            })),
            ty,
            e.span,
        )))
    }

    /// 01-12「Lists, lambdas, conditionals, and match」の `if`・`else if`・`else` なしの三つの行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn if_expr(&mut self, e: &ast::IfExpr, position: Position) -> Result<Comp, InternalError> {
        // else if は同じ順に条件と then を下ろし、型を取って包む順も逆順のまま保つ
        // （設計書 01-12「Lists, lambdas, conditionals, and match」、02-01「Function calls and the language implementation stack」）。
        let mut current = e;
        let mut branches = Vec::new();
        let mut body = loop {
            let mut pending = vec![];
            let cond = self.eval(&current.cond, &mut pending)?;
            let then_branch = self.block(&current.then_block, position)?;
            branches.push((current, pending, cond, then_branch));
            match &current.else_branch {
                Some(ast::ElseBranch::If(next)) => current = next,
                Some(ast::ElseBranch::Block(block)) => break self.block(block, position)?,
                None => break unit(current.span),
            }
        };
        for (original, pending, cond, then_branch) in branches.into_iter().rev() {
            let ty = self.result_ty(original.id, position)?;
            body = Self::finish_if(original.span, pending, cond, then_branch, body, ty);
        }
        Ok(body)
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_if(
        span: Span,
        pending: Vec<(Var, Comp)>,
        cond: CoreVal,
        then_branch: Comp,
        else_branch: Comp,
        ty: Ty,
    ) -> Comp {
        finish(
            pending,
            branching(cond, then_branch, else_branch, ty, span),
            span,
        )
    }

    /// 01-12「Blocks」の空・最後の式・式文・束縛の文の各行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn block(
        &mut self,
        block: &ast::Block,
        position: Position,
    ) -> Result<Comp, InternalError> {
        self.statements(&block.stmts, block.span, position)
    }
    // 一つの式だけのブロックでは文の組み立ての枠を積まない
    // （設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn statements(
        &mut self,
        stmts: &[ast::Stmt],
        span: Span,
        position: Position,
    ) -> Result<Comp, InternalError> {
        if let [ast::Stmt::Expr(e)] = stmts {
            return self.expr(e, position);
        }
        self.statement_sequence(stmts, span, position)
    }

    // 文を順に下ろして番号と誤りの順を保ち、続きを逆順に包むことで文の数に比例する再帰を避ける
    // （設計書 01-12「Blocks」、02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn statement_sequence(
        &mut self,
        mut stmts: &[ast::Stmt],
        span: Span,
        position: Position,
    ) -> Result<Comp, InternalError> {
        let mut wrappers = Vec::new();
        let mut body = loop {
            let Some((first, rest)) = stmts.split_first() else {
                break unit(span);
            };
            match first {
                ast::Stmt::Expr(e) if rest.is_empty() => break self.expr(e, position)?,
                ast::Stmt::Expr(e) => {
                    let mut pending = vec![];
                    self.eval(e, &mut pending)?;
                    wrappers.push(StatementWrap::Eval(pending, e.span()));
                }
                ast::Stmt::Bind(b) => wrappers.push(self.binding_stmt(b)?),
                ast::Stmt::Error(e) => return Err(error(format!("error statement {:?}", e.id))),
            }
            stmts = rest;
        };
        for wrapper in wrappers.into_iter().rev() {
            body = Self::finish_statement(wrapper, body);
        }
        Ok(body)
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn binding_stmt(&mut self, b: &ast::BindStmt) -> Result<StatementWrap, InternalError> {
        if let Some(decl) = self.types.builders.get(b.id).cloned() {
            let id = BuilderId(fresh(&mut self.builder_count)?);
            self.builders.insert(decl.id.0, id);
            let kind = builders::core_kind(&decl.kind);
            return Ok(StatementWrap::Builder(id, kind, b.span));
        }
        let bound = self.expr(&b.value, Position::Other)?;
        self.binding_wrap(b, bound)
    }

    // パターンと変数の作成を値の式の再帰から分ける（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn binding_wrap(
        &mut self,
        b: &ast::BindStmt,
        bound: Comp,
    ) -> Result<StatementWrap, InternalError> {
        match &b.pattern {
            ast::Pattern::Var(v) => {
                let var = self.local(v.id, Some(v.name.text.clone()), self.ty(b.id)?)?;
                Ok(StatementWrap::Let(var, bound, b.span))
            }
            ast::Pattern::Wildcard(_) => {
                let var = self.var(None, self.ty(b.id)?)?;
                Ok(StatementWrap::Let(var, bound, b.span))
            }
            ast::Pattern::Lit(_)
            | ast::Pattern::Unit(_)
            | ast::Pattern::Ctor(_)
            | ast::Pattern::Record(_)
            | ast::Pattern::Range(_)
            | ast::Pattern::List(_) => {
                let mut pending = vec![];
                let scrutinee = bind(self, bound, &mut pending)?;
                let mut vars = vec![];
                let pattern = self.pattern(&b.pattern, &mut vars)?;
                Ok(StatementWrap::Match {
                    pending,
                    scrutinee,
                    vars,
                    pattern,
                    span: b.span,
                })
            }
            ast::Pattern::Error(e) => Err(error(format!("error binding pattern {:?}", e.id))),
        }
    }

    // 本体の型とエフェクトは包む時点で取り、再帰していたときと同じ IR を作る
    // （設計書 01-12「Blocks」、02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_statement(wrapper: StatementWrap, body: Comp) -> Comp {
        match wrapper {
            StatementWrap::Builder(id, kind, span) => Comp {
                ty: body.ty.clone(),
                eff: body.eff.clone(),
                origin: span,
                kind: CompKind::BuilderLet {
                    id,
                    kind,
                    body: Box::new(body),
                },
            },
            StatementWrap::Eval(pending, span) => finish(pending, body, span),
            StatementWrap::Let(var, bound, span) => let_comp(var, bound, body, span),
            StatementWrap::Match {
                pending,
                scrutinee,
                vars,
                pattern,
                span,
            } => {
                let comp = Comp {
                    ty: body.ty.clone(),
                    eff: body.eff.clone(),
                    origin: span,
                    kind: CompKind::Match {
                        scrutinee,
                        rows: vec![MatchRow { pattern, arm: 0 }],
                        arms: vec![MatchArm {
                            vars,
                            guard: None,
                            body,
                        }],
                    },
                };
                finish(pending, comp, span)
            }
        }
    }

    /// 01-12「`return`」の末尾位置と途中の二つの行。
    fn return_expr(
        &mut self,
        e: &ast::ReturnExpr,
        position: Position,
    ) -> Result<Comp, InternalError> {
        if position == Position::Tail {
            return self.expr(&e.value, Position::Tail);
        }
        let mut pending = vec![];
        let v = self.eval(&e.value, &mut pending)?;
        Ok(finish(
            pending,
            Comp {
                kind: CompKind::Escape(v),
                ty: self.result_ty(e.id, position)?,
                eff: EffectSet::empty(),
                origin: e.span,
            },
            e.span,
        ))
    }

    /// 01-12「Lists, lambdas, conditionals, and match」のリスト、および 01-12「List spread」の行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn list(&mut self, e: &ast::ListExpr) -> Result<Comp, InternalError> {
        let ty = self.ty(e.id)?;
        let Ty::Con(TyCon::Builtin(b), types, _) = &ty else {
            return Err(error("list type expected"));
        };
        if *b != BuiltinTypeId::LIST {
            return Err(error("list type expected"));
        }
        let elem = types
            .first()
            .cloned()
            .ok_or_else(|| error("list element type missing"))?;
        let mut pending = vec![];
        let mut before = vec![];
        let mut after = vec![];
        let mut spread = None;
        for item in &e.elems {
            match item {
                ast::ListElem::Expr(x) => {
                    let v = self.eval(x, &mut pending)?;
                    if spread.is_some() {
                        after.push(v);
                    } else {
                        before.push(v);
                    }
                }
                ast::ListElem::Spread(x) => {
                    if spread.is_some() {
                        return Err(error("multiple list spreads"));
                    }
                    spread = Some(self.eval(&x.expr, &mut pending)?);
                }
            }
        }
        self.finish_list(
            e,
            pending,
            ListParts {
                ty,
                elem,
                before,
                after,
                spread,
            },
        )
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_list(
        &mut self,
        e: &ast::ListExpr,
        mut pending: Vec<(Var, Comp)>,
        parts: ListParts,
    ) -> Result<Comp, InternalError> {
        let ListParts {
            ty,
            elem,
            before,
            after,
            spread,
        } = parts;
        let body = if let Some(spread) = spread {
            let binding = self
                .resolved
                .stdlib("Benitoite.List.concatenate")
                .ok_or_else(|| error("missing stdlib List.concatenate"))?;
            let scheme = super::decls::erase_scheme(self.declared(binding)?.clone());
            let args = TypeArgs {
                tys: vec![TypeArg::Ty(elem)],
                effects: vec![EffectSet::empty(); scheme.effect_params.len()],
            };
            let func = match self.binding(binding)?.kind {
                BindingKind::Fn => value(
                    ValKind::TopFn {
                        def: binding,
                        targs: args.clone(),
                        ranges: Vec::new(),
                    },
                    scheme.fn_ty().subst(&args.tys, &args.effects),
                    e.span,
                ),
                BindingKind::BuiltinFn(b) => self.builtin(b, Some(binding), None, args, e.span)?,
                BindingKind::ImplFn { .. }
                | BindingKind::Const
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
                | BindingKind::Local(_)
                | BindingKind::RefinementBinder => {
                    return Err(error(format!(
                        "invalid stdlib List.concatenate binding at {:?}",
                        e.id
                    )));
                }
            };
            let left = if before.is_empty() {
                spread
            } else {
                let c = app(
                    func.clone(),
                    vec![],
                    vec![value(ValKind::List(before), ty.clone(), e.span), spread],
                    e.span,
                )?;
                if after.is_empty() {
                    return Ok(finish(pending, c, e.span));
                }
                bind(self, c, &mut pending)?
            };
            if after.is_empty() {
                returned(left)
            } else {
                app(
                    func,
                    vec![],
                    vec![left, value(ValKind::List(after), ty.clone(), e.span)],
                    e.span,
                )?
            }
        } else {
            returned(value(ValKind::List(before), ty, e.span))
        };
        Ok(finish(pending, body, e.span))
    }

    /// 01-12「Records」の構築と更新の二つの行。式を評価した後、宣言の順に値を並べる。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn record(&mut self, e: &ast::RecordExpr) -> Result<Comp, InternalError> {
        let adt = self.reference(e.id)?;
        let ty = self.ty(e.id)?;
        // 構成子の型の引数は、呼び出しの型の引数と同じく型検査の篩を残す。更新では
        // 元の値の型の引数を使う（設計書 02-06「Core IR」）。
        let tys = if let Some(base) = &e.base {
            let base_ty = self
                .types
                .expr_types
                .get(base.id())
                .ok_or_else(|| error(format!("missing expr_types for {:?}", base.id())))?;
            let Ty::Con(TyCon::Adt(a), tys, _) = base_ty.base().clone() else {
                return Err(error("record base type expected"));
            };
            if a != adt {
                return Err(error("record base ADT mismatch"));
            }
            tys
        } else {
            value_types(&self.targs(e.id, adt)?)?
        };
        let fields = self
            .types
            .adts
            .get(adt)
            .and_then(|a| a.record.as_ref())
            .cloned()
            .ok_or_else(|| error("missing record fields"))?;
        let field_types = self
            .types
            .adts
            .field_types(adt, 0, &tys)
            .ok_or_else(|| error("missing record field types"))?;
        // 更新でなく、全ての欄の値が欄の位置の値なら束縛せずに直接並べる
        // （設計書 01-12「Records」の構築の行）。
        if e.base.is_none() {
            let mut written_expr: BTreeMap<BindingId, &ast::Expr> = BTreeMap::new();
            for f in &e.fields {
                written_expr.insert(self.reference(f.id)?, &f.value);
            }
            let mut args = Vec::with_capacity(fields.len());
            let mut all_field_values = true;
            for field in &fields {
                match written_expr.get(&field.binding) {
                    Some(expr) => match self.field_value(expr)? {
                        Some(value) => args.push(value),
                        None => {
                            all_field_values = false;
                            break;
                        }
                    },
                    None => {
                        all_field_values = false;
                        break;
                    }
                }
            }
            if all_field_values {
                return Ok(returned(value(
                    ValKind::Ctor {
                        adt,
                        tag: 0,
                        tys,
                        args,
                    },
                    ty,
                    e.span,
                )));
            }
        }
        let mut pending = vec![];
        let base = e
            .base
            .as_ref()
            .map(|b| self.eval(b, &mut pending))
            .transpose()?;
        let mut written = BTreeMap::new();
        for f in &e.fields {
            written.insert(self.reference(f.id)?, self.eval(&f.value, &mut pending)?);
        }
        let mut args = vec![];
        let mut patterns = vec![];
        let mut vars = vec![];
        for (field, ty) in fields.iter().zip(field_types) {
            if let Some(v) = written.remove(&field.binding) {
                args.push(v);
                patterns.push(CorePat::Wild);
            } else if base.is_some() {
                let var = self.var(None, ty)?;
                patterns.push(CorePat::Var(var.id));
                args.push(variable(&var, e.span));
                vars.push(var);
            } else {
                return Err(error("missing record field argument"));
            }
        }
        let body = returned(value(
            ValKind::Ctor {
                adt,
                tag: 0,
                tys,
                args,
            },
            ty.clone(),
            e.span,
        ));
        let body = if let Some(base) = base {
            Comp {
                kind: CompKind::Match {
                    scrutinee: base,
                    rows: vec![MatchRow {
                        pattern: CorePat::Ctor {
                            adt,
                            tag: 0,
                            args: patterns,
                        },
                        arm: 0,
                    }],
                    arms: vec![MatchArm {
                        vars,
                        guard: None,
                        body,
                    }],
                },
                ty,
                eff: EffectSet::empty(),
                origin: e.span,
            }
        } else {
            body
        };
        Ok(finish(pending, body, e.span))
    }

    /// 01-12「String interpolation」の行。式の評価を先に終え、変換と連結を左から行う。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn interpolation(&mut self, e: &ast::InterpExpr) -> Result<Comp, InternalError> {
        let mut pending = vec![];
        let mut evaluated = vec![];
        for segment in &e.segments {
            evaluated.push(self.eval(&segment.expr, &mut pending)?);
        }
        let mut parts = vec![];
        if !e.head.is_empty() {
            parts.push(string(&e.head, e.span));
        }
        for (segment, v) in e.segments.iter().zip(evaluated) {
            let ty = self
                .types
                .interp_types
                .get(segment.expr.id())
                .ok_or_else(|| {
                    error(format!("missing interp_types for {:?}", segment.expr.id()))
                })?;
            let v = if let Some(format) = &segment.format {
                let operand = basic_id(ty)?;
                let name = table::FORMAT
                    .iter()
                    .find_map(|(ty, name)| (*ty == operand).then_some(*name))
                    .ok_or_else(|| error("missing format builtin type"))?;
                let id = builtin_catalog::lookup_builtin(name)
                    .ok_or_else(|| error("missing format builtin"))?;
                let (kind, align, sign, alternate, zero, width, precision) = format.constants();
                let integer = |n| {
                    value(
                        ValKind::Const(Const::Int(n)),
                        basic(BuiltinTypeId::INTEGER),
                        format.span,
                    )
                };
                let flag = |b| {
                    value(
                        ValKind::Const(Const::Bool(b)),
                        basic(BuiltinTypeId::BOOLEAN),
                        format.span,
                    )
                };
                let c = app(
                    self.table_builtin(id, vec![], segment.span)?,
                    vec![],
                    vec![
                        v,
                        integer(kind),
                        integer(align),
                        integer(sign),
                        flag(alternate),
                        flag(zero),
                        integer(width),
                        integer(precision),
                    ],
                    segment.span,
                )?;
                bind(self, c, &mut pending)?
            } else if basic_id(ty).is_ok_and(|b| b == BuiltinTypeId::STRING) {
                // 篩の付いた String も変換しない。交換の書き出しと Lean の `InterpPart.toSurface` は
                // 基の型だけで変換器を選ぶ（設計書 01-12「String interpolation」）。
                v
            } else {
                let id = table::interpolation_builtin(basic_id(ty)?).ok_or_else(|| {
                    error(format!(
                        "missing interpolation_builtin for {:?}",
                        segment.expr.id()
                    ))
                })?;
                let c = app(
                    self.table_builtin(id, vec![], segment.span)?,
                    vec![],
                    vec![v],
                    segment.span,
                )?;
                bind(self, c, &mut pending)?
            };
            parts.push(v);
            if !segment.tail.is_empty() {
                parts.push(string(&segment.tail, e.span));
            }
        }
        let mut parts = parts.into_iter();
        let mut left = parts.next().unwrap_or_else(|| string("", e.span));
        let mut rest = parts.peekable();
        while let Some(right) = rest.next() {
            let id = table::operator_builtin(OperatorKind::Add, BuiltinTypeId::STRING)
                .ok_or_else(|| error("missing String addition"))?;
            let c = app(
                self.table_builtin(id, vec![], e.span)?,
                vec![],
                vec![left, right],
                e.span,
            )?;
            if rest.peek().is_none() {
                return Ok(finish(pending, c, e.span));
            }
            left = bind(self, c, &mut pending)?;
        }
        Ok(finish(pending, returned(left), e.span))
    }
}

fn value_types(args: &TypeArgs) -> Result<Vec<Ty>, InternalError> {
    args.tys
        .iter()
        .map(|t| match t {
            TypeArg::Ty(t) => Ok(t.clone()),
            TypeArg::Head(_) => Err(error("constructor has a head type argument")),
        })
        .collect()
}
fn basic_id(ty: &Ty) -> Result<BuiltinTypeId, InternalError> {
    match ty {
        Ty::Con(TyCon::Builtin(b), args, _) if args.is_empty() => Ok(*b),
        // 篩は基の型の番号を変えない。
        Ty::Refined(r) => basic_id(r.base()),
        Ty::Con(_, _, _) | Ty::Fn(_) | Ty::Param(_) | Ty::App(_, _) | Ty::Rigid { .. } => {
            Err(error(format!("basic type expected: {ty:?}")))
        }
    }
}
fn boolean(v: bool, span: Span) -> Comp {
    returned(value(
        ValKind::Const(Const::Bool(v)),
        basic(BuiltinTypeId::BOOLEAN),
        span,
    ))
}
fn string(v: &str, span: Span) -> CoreVal {
    value(
        ValKind::Const(Const::Str(v.into())),
        basic(BuiltinTypeId::STRING),
        span,
    )
}
fn branching(cond: CoreVal, then_branch: Comp, else_branch: Comp, ty: Ty, origin: Span) -> Comp {
    Comp {
        ty,
        eff: then_branch.eff.union(&else_branch.eff),
        origin,
        kind: CompKind::If {
            cond,
            then_branch: Box::new(then_branch),
            else_branch: Box::new(else_branch),
        },
    }
}

/// 式はすでにソース順に束縛してあり、ここで並べるのは保存した値の参照だけである。
pub(super) fn planned_arguments(
    plan: &crate::typeck::CallPlan,
    inserted: Option<CoreVal>,
    source: Vec<CoreVal>,
) -> Result<Vec<CoreVal>, InternalError> {
    let arity = usize::try_from(plan.arity).map_err(|_| error("call arity exceeds usize"))?;
    if source.len() != plan.source_to_param.len() || inserted.is_some() != plan.inserted_first {
        return Err(error("argument plan does not match source arguments"));
    }
    let mut args = vec![None; arity];
    if let Some(value) = inserted {
        *args
            .first_mut()
            .ok_or_else(|| error("inserted argument has no parameter"))? = Some(value);
    }
    for (value, position) in source.into_iter().zip(&plan.source_to_param) {
        let i = usize::try_from(*position).map_err(|_| error("argument position exceeds usize"))?;
        let slot = args
            .get_mut(i)
            .ok_or_else(|| error("argument position out of range"))?;
        if slot.is_some() {
            return Err(error("duplicate argument position"));
        }
        *slot = Some(value);
    }
    args.into_iter()
        .map(|v| v.ok_or_else(|| error("missing argument position")))
        .collect()
}
