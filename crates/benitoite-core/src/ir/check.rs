//! コア IR の型とエフェクトを独立に検査する（設計書 01-12「Typing rules」、
//! 02-06「Core IR checker」）。辞書と継続は値の環境と分けて扱う。

use std::collections::BTreeMap;

use crate::base::{BindingId, NodeId, Span};
use crate::builtin_catalog::table::builtin_scheme;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeClass, BuiltinTypeId};
use crate::types::{
    BuiltinConstraint, ClassConstraint, EffectName, EffectSet, FnTy, ParamKind, Scheme, Ty, TyCon,
    TyHead, TySet, TypeArg, TypeArgs, TypeParamInfo,
};

use super::core_ir::*;

/// コア IR の検査器が見つけた、型の付かない箇所（処理系の不具合）。
#[derive(Clone, PartialEq, Debug)]
pub struct CoreTypeError {
    /// 定義の名前（`Def::name`、`ImplDef::name`、`ConstDef::name`）
    pub def: String,
    pub origin: Span,
    pub message: String,
}

/// コア IR に 01-12 の型付け規則で型が付くかを調べる（02-06「Core IR checker」）。テストだけで使う。
/// 型が付けば空の並びを返す。
pub fn check_program(program: &CoreProgram) -> Vec<CoreTypeError> {
    let mut checker = Checker {
        program,
        defs: program.defs.iter().map(|d| (d.binding, d)).collect(),
        impls: program.impls.iter().map(|d| (d.impl_decl, d)).collect(),
        consts: program.consts.iter().map(|d| (d.binding, d)).collect(),
        errors: Vec::new(),
        name: String::new(),
        ranges: Vec::new(),
    };
    if let Some(main) = program.main
        && let Some(def) = program.defs.iter().find(|def| def.binding == main)
        && program
            .range_signatures
            .get(main)
            .is_some_and(|signature| signature.range_count() > 0)
    {
        checker.error(def.span, "entry function has range parameters");
    }
    for def in &program.defs {
        checker.definition(def, None);
    }
    for def in &program.impls {
        checker.implementation(def);
    }
    for def in &program.consts {
        checker.constant_definition(def);
    }
    checker.errors
}

/// 節が束縛する範囲パラメータの個数と、操作の宣言が置いた種類の列。
#[derive(Clone)]
struct ClauseRanges {
    count: u32,
    kinds: Vec<crate::types::scope::Kind>,
}

#[derive(Default)]
struct Env<'a> {
    no_fail: &'a [crate::types::EffVar],
    failure_clauses: std::collections::BTreeSet<NodeId>,
    vars: BTreeMap<VarId, Ty>,
    builders: BTreeMap<BuilderId, BuilderKind>,
    dicts: BTreeMap<VarId, ClassConstraint>,
    clause_dicts: BTreeMap<VarId, (NodeId, ClassConstraint)>,
    impl_dicts: Option<&'a [ClassConstraint]>,
    params: &'a [TypeParamInfo],
    conts: Vec<(VarId, Ty, Ty, EffectSet)>,
    clauses: BTreeMap<NodeId, BindingId>,
    /// 検査中の節が束縛する範囲パラメータの個数と、宣言された種類の列。
    /// 節の剛な範囲の変数は、この表にある節の個数の内側でだけ使え、種類も
    /// 宣言と一致しなければならない（設計書 02-06「Core IR checker」）。
    clause_ranges: BTreeMap<NodeId, ClauseRanges>,
    ret: Option<Ty>,
    cont_start: usize,
    updates: Vec<Update>,
}

// 未登録も上書き前の値として残し、兄弟の範囲へ束縛を漏らさない
// （設計書 02-06「Core IR checker」）。
enum Update {
    Builder(BuilderId, Option<BuilderKind>),
    BuilderBoundary(BTreeMap<BuilderId, BuilderKind>),
    Var(VarId, Option<Ty>),
    ClauseDict(VarId, Option<(NodeId, ClassConstraint)>),
    Clause(NodeId, Option<BindingId>),
    ClauseRanges(NodeId, Option<ClauseRanges>),
    FailureClause(NodeId, bool),
    Cont,
    Boundary(usize, Option<Ty>),
}

impl Env<'_> {
    fn hide_builders(&mut self) {
        self.updates
            .push(Update::BuilderBoundary(std::mem::take(&mut self.builders)));
    }

    fn bind(&mut self, var: &Var) {
        let old = self.vars.insert(var.id, var.ty.clone());
        self.updates.push(Update::Var(var.id, old));
    }

    fn boundary(&mut self, ret: Option<Ty>) {
        self.updates.push(Update::Boundary(
            self.cont_start,
            std::mem::replace(&mut self.ret, ret),
        ));
        self.cont_start = self.conts.len();
    }

    fn restore(&mut self, mark: usize) {
        while self.updates.len() > mark {
            match self.updates.pop() {
                Some(Update::Builder(id, old)) => restore_entry(&mut self.builders, id, old),
                Some(Update::BuilderBoundary(old)) => self.builders = old,
                Some(Update::Var(id, old)) => restore_entry(&mut self.vars, id, old),
                Some(Update::ClauseDict(id, old)) => restore_entry(&mut self.clause_dicts, id, old),
                Some(Update::Clause(id, old)) => restore_entry(&mut self.clauses, id, old),
                Some(Update::ClauseRanges(id, old)) => {
                    restore_entry(&mut self.clause_ranges, id, old)
                }
                Some(Update::FailureClause(id, existed)) => {
                    if !existed {
                        self.failure_clauses.remove(&id);
                    }
                }
                Some(Update::Cont) => {
                    self.conts.pop();
                }
                Some(Update::Boundary(start, ret)) => {
                    self.cont_start = start;
                    self.ret = ret;
                }
                None => break,
            }
        }
    }
}

fn restore_entry<K: Ord, V>(table: &mut BTreeMap<K, V>, id: K, old: Option<V>) {
    if let Some(value) = old {
        table.insert(id, value);
    } else {
        table.remove(&id);
    }
}

enum Work<'a> {
    Check(&'a Comp),
    BuilderFinish(&'a Comp, &'a Comp, usize),
    LetBody(&'a Var, &'a Comp, &'a Comp, &'a Comp),
    LetFinish(&'a Comp, &'a Comp, &'a Comp, usize),
}

struct Checker<'a> {
    program: &'a CoreProgram,
    defs: BTreeMap<BindingId, &'a CoreDef>,
    impls: BTreeMap<NodeId, &'a ImplDef<Comp>>,
    consts: BTreeMap<BindingId, &'a ConstDef<Comp>>,
    errors: Vec<CoreTypeError>,
    name: String,
    /// 検査中の定義の範囲パラメータの種類。
    ranges: Vec<crate::types::scope::Kind>,
}

fn builtin(id: BuiltinTypeId, args: Vec<Ty>) -> Ty {
    Ty::Con(
        TyCon::Builtin(id),
        args,
        crate::types::builtin::RangeIndex::TOP,
    )
}

/// V-Const の type(c)。P-Const でも定数の種類を同じ型に対応させる。
fn constant_type(c: &Const) -> Ty {
    let id = match c {
        Const::Int(_) => BuiltinTypeId::INTEGER,
        Const::Float(_) => BuiltinTypeId::FLOAT,
        Const::Int8(_) => BuiltinTypeId::INTEGER8,
        Const::Int16(_) => BuiltinTypeId::INTEGER16,
        Const::Int32(_) => BuiltinTypeId::INTEGER32,
        Const::UInt16(_) => BuiltinTypeId::UNSIGNED_INTEGER16,
        Const::UInt32(_) => BuiltinTypeId::UNSIGNED_INTEGER32,
        Const::UInt64(_) => BuiltinTypeId::UNSIGNED_INTEGER64,
        Const::Float32(_) => BuiltinTypeId::FLOAT32,
        Const::Str(_) => BuiltinTypeId::STRING,
        Const::Char(_) => BuiltinTypeId::CHARACTER,
        Const::Bool(_) => BuiltinTypeId::BOOLEAN,
        Const::Unit => BuiltinTypeId::UNIT,
        Const::Byte(_) => BuiltinTypeId::BYTE,
        Const::Decimal(_) => BuiltinTypeId::DECIMAL,
    };
    builtin(id, vec![])
}

// 名前を含む構造上の一致だけでは、不正な名前表どうしの一致を排除できない。
// コアの型付けでも個数と一意性を要求する（設計書 02-06「Core IR checker」）。
fn valid_contracts(ty: &Ty, ranges: u32) -> bool {
    if !ty.indices_valid(ranges) {
        return false;
    }
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Fn(f) => {
                if !f.valid_contract() {
                    return false;
                }
                pending.extend(&f.params);
                pending.push(&f.ret);
                pending.extend(&f.effects.failures);
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            // 篩型と依存する関数型はコアの検査へ届かない。届いたら受理しない。
            Ty::Refined(_) => return false,
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    true
}

/// V-Sub・C-Sub。関数の内側やコレクションの型引数には包含を適用しない。
fn accepts(actual: &Ty, expected: &Ty, ranges: u32) -> bool {
    valid_contracts(actual, ranges)
        && valid_contracts(expected, ranges)
        && (actual == expected
            || matches!((actual, expected), (Ty::Fn(a), Ty::Fn(b))
        if a.valid_contract() && b.valid_contract() && a.param_names == b.param_names
        && a.params.len() == b.params.len() && a.params.iter().zip(&b.params).all(|(a,b)| a == b)
        && a.ret == b.ret && b.effects.covers(&a.effects)))
}

/// V-Dict・C-Meth の同時置換。型構成子の頭も置き換える。
fn subst_arg(arg: &TypeArg, tys: &[TypeArg], effects: &[EffectSet]) -> TypeArg {
    match arg {
        TypeArg::Ty(t) => TypeArg::Ty(t.subst(tys, effects)),
        TypeArg::Head(TyHead::Con(_)) => arg.clone(),
        TypeArg::Head(TyHead::Param(i)) => at(tys, *i).cloned().unwrap_or_else(|| arg.clone()),
    }
}

fn at<T>(items: &[T], index: u32) -> Option<&T> {
    usize::try_from(index).ok().and_then(|i| items.get(i))
}

fn parameter_arg(index: u32, kind: ParamKind) -> TypeArg {
    match kind {
        ParamKind::Value => TypeArg::Ty(Ty::Param(index)),
        ParamKind::Ctor { .. } => TypeArg::Head(TyHead::Param(index)),
    }
}

impl<'a> Checker<'a> {
    fn error(&mut self, origin: Span, message: impl Into<String>) {
        self.errors.push(CoreTypeError {
            def: self.name.clone(),
            origin,
            message: message.into(),
        });
    }

    fn range_count(&mut self, origin: Span) -> Option<u32> {
        match u32::try_from(self.ranges.len()) {
            Ok(count) => Some(count),
            Err(_) => {
                self.error(origin, "range parameter count exceeded u32");
                None
            }
        }
    }

    fn equal(&mut self, origin: Span, actual: &Ty, expected: &Ty) {
        let Some(ranges) = self.range_count(origin) else {
            return;
        };
        if actual != expected
            || !valid_contracts(actual, ranges)
            || !valid_contracts(expected, ranges)
        {
            self.error(origin, format!("expected {expected:?}, found {actual:?}"));
        }
    }

    /// V-Sub・C-Sub を許す値と計算の結果の位置。
    fn flow(&mut self, origin: Span, actual: &Ty, expected: &Ty) {
        let Some(ranges) = self.range_count(origin) else {
            return;
        };
        if !accepts(actual, expected, ranges) {
            self.error(
                origin,
                format!("expected a type accepted by {expected:?}, found {actual:?}"),
            );
        }
    }

    fn effects(&mut self, origin: Span, actual: &EffectSet, expected: &EffectSet) {
        let Some(count) = self.range_count(origin) else {
            return;
        };
        if !actual.indices_valid(count)
            || !expected.indices_valid(count)
            || !expected.covers(actual)
        {
            self.error(
                origin,
                format!("expected effects within {expected:?}, found {actual:?}"),
            );
        }
    }

    /// C-Handle の節の本体の効果。節の本体の効果は handle の式の効果へ流れるときに
    /// 節が束縛した範囲の変数の原子を Top に丸めてある（脱糖）ので、今閉じる節の
    /// 範囲変数だけを Top が覆う境界の比較で外の効果への包含を見る
    /// （Lean の `ClauseCoverage.AtomCovers`。設計書 02-06「Core IR checker」）。
    fn clause_effects(
        &mut self,
        origin: Span,
        actual: &EffectSet,
        expected: &EffectSet,
        clause: NodeId,
    ) {
        let Some(count) = self.range_count(origin) else {
            return;
        };
        if !actual.indices_valid(count)
            || !expected.indices_valid(count)
            || !expected.covers_at_clause_boundary(actual, &[clause])
        {
            self.error(
                origin,
                format!("expected effects within {expected:?}, found {actual:?}"),
            );
        }
    }

    // 保護本体と純粋要求は C-Sub の被覆と別の構造包含である
    // （設計書 02-06「Core IR checker」）。
    fn structural_effects(&mut self, origin: Span, actual: &EffectSet, expected: &EffectSet) {
        let Some(count) = self.range_count(origin) else {
            return;
        };
        if !actual.indices_valid(count)
            || !expected.indices_valid(count)
            || !actual.is_subset(expected)
        {
            self.error(
                origin,
                format!("expected structural effects within {expected:?}, found {actual:?}"),
            );
        }
    }

    fn count(&mut self, origin: Span, label: &str, actual: usize, expected: usize) {
        if actual != expected {
            self.error(
                origin,
                format!("expected {expected} {label}, found {actual}"),
            );
        }
    }

    /// 定義・D-Impl の本体。実装の制約はメソッド自身の辞書と区別する。
    fn definition(&mut self, def: &'a CoreDef, implementation: Option<&'a ImplDef<Comp>>) {
        self.name.clone_from(&def.name);
        self.ranges = self
            .program
            .range_signatures
            .get(def.binding)
            .map(|signature| signature.kinds.clone())
            .unwrap_or_default();
        let mut env = Env {
            ret: Some(def.ret.clone()),
            ..Env::default()
        };
        match self.program.schemes.get(def.binding) {
            Some(scheme) => {
                env.params = &scheme.type_params;
                env.no_fail = &scheme.no_fail;
                if scheme.no_fail != scheme.signature_no_fail() {
                    self.error(def.span, "scheme NoFail disagrees with signature");
                }
                self.equal(
                    def.span,
                    &Ty::Fn(Box::new(FnTy {
                        param_names: def.param_names.clone(),
                        params: def.params.iter().map(|v| v.ty.clone()).collect(),
                        ret: def.ret.clone(),
                        effects: def.eff.clone(),
                    })),
                    &scheme.fn_ty(),
                );
                self.count(
                    def.span,
                    "type parameters",
                    def.type_params.len(),
                    scheme.type_params.len(),
                );
                self.count(
                    def.span,
                    "effect parameters",
                    def.effect_params.len(),
                    scheme.effect_params.len(),
                );
                let skip = implementation.map_or(0, |i| i.dict_params.len());
                let expected = scheme.class_constraints.get(skip..).unwrap_or(&[]);
                if def
                    .dict_params
                    .iter()
                    .map(|d| d.constraint)
                    .collect::<Vec<_>>()
                    != expected
                {
                    self.error(
                        def.span,
                        "dictionary parameters differ from the declaration",
                    );
                }
            }
            None => self.error(def.span, "missing declaration scheme"),
        }
        if let Some(i) = implementation {
            env.impl_dicts = Some(&i.dict_params);
        }
        // 宣言の型と効果に節の範囲の変数は現れない。現れたら囲む節が無いので誤りにする。
        for p in &def.params {
            self.range_scope(&p.ty, &env, def.span);
        }
        self.range_scope(&def.ret, &env, def.span);
        self.effect_scope(&def.eff, &env, def.span);
        for p in &def.params {
            env.vars.insert(p.id, p.ty.clone());
        }
        for p in &def.dict_params {
            env.dicts.insert(p.var, p.constraint);
        }
        self.computation(&def.body, &mut env);
        self.flow(def.body.origin, &def.body.ty, &def.ret);
        self.effects(def.body.origin, &def.body.eff, &def.eff);
    }

    /// 定数の定義：空の環境、R なし、空のエフェクト。
    fn constant_definition(&mut self, def: &ConstDef<Comp>) {
        self.name.clone_from(&def.name);
        self.ranges.clear();
        let env = Env::default();
        self.range_scope(&def.ty, &env, def.span);
        self.computation(&def.body, &mut Env::default());
        self.flow(def.body.origin, &def.body.ty, &def.ty);
        self.structural_effects(def.body.origin, &def.body.eff, &EffectSet::empty());
    }

    /// 利用者が宣言した関数・メソッド・操作か。利用者の範囲パラメータは組み込みの
    /// 署名の形の制限（最上位の値型だけ、操作の結果型は閉じている）を当てずに、
    /// 開いた列で具体化する（設計書 02-06「Core IR checker」）。
    fn user_declaration(&self, binding: BindingId) -> bool {
        self.defs.contains_key(&binding)
            || self
                .program
                .traits
                .iter()
                .any(|(_, trait_)| trait_.methods.contains(&binding))
            || self
                .program
                .ops
                .iter()
                .any(|op| op.binding == binding && op.builtin.is_none())
    }

    /// V-Fun・V-Prim（操作を含む）。引数の数、カインド、組み込みの制約を検査する。
    fn instantiate(
        &mut self,
        scheme: &Scheme,
        declaration: Option<BindingId>,
        supplied_ranges: Option<&[crate::types::builtin::RangeIndex]>,
        targs: &TypeArgs,
        env: &Env<'_>,
        origin: Span,
    ) -> Ty {
        // 核の型の引数は篩を残す。篩は検査器の型の外であり、引数の数・カインド・
        // 制約・添字と代入は芯で検査する（設計書 02-06「Core IR」「Core IR checker」）。
        let erased = targs.erase_refinements();
        let targs = &erased;
        // 受理した列で、型／行代入の前に具体化する。節は保護本体から選んだ列を渡す
        // （設計書 02-06「Core IR checker」）。範囲の署名が無い宣言は 0 個を
        // 要求するものとして、余分な列も見逃さない。
        let signature = declaration.and_then(|binding| {
            self.program
                .range_signatures
                .get(binding)
                .map(|ranges| (binding, ranges))
        });
        let required = signature.map_or(0, |(_, ranges)| ranges.range_count());
        let provided = supplied_ranges.unwrap_or(&[]);
        if provided.len() != required {
            self.error(
                origin,
                format!(
                    "expected {required} range arguments, found {}",
                    provided.len()
                ),
            );
        }
        let caller_count = u32::try_from(self.ranges.len()).unwrap_or(u32::MAX);
        for (position, index) in provided.iter().enumerate() {
            self.range_index_scope(index, env, origin);
            if !index.vars_in(caller_count) {
                self.error(
                    origin,
                    "range argument refers to a range variable outside the caller's context",
                );
            }
            if let Some((_, ranges)) = signature
                && let (Some(range), Some(kind)) = (index.range(), ranges.kinds.get(position))
                && !range.fits_kind(*kind)
            {
                self.error(origin, "range argument has the wrong scope kind");
            }
        }
        let closed;
        let scheme = if let Some((binding, ranges)) = signature {
            let operation = self.program.ops.iter().any(|op| op.binding == binding);
            let user = self.user_declaration(binding);
            let instantiated = match supplied_ranges {
                Some(values) if user => {
                    ranges.instantiate_indices_user(scheme, values, &self.ranges)
                }
                Some(values) => ranges.instantiate_indices(scheme, values, operation, &self.ranges),
                None if user => ranges.instantiate_indices_user(
                    scheme,
                    &vec![crate::types::builtin::RangeIndex::TOP; ranges.kinds.len()],
                    &self.ranges,
                ),
                None => ranges.instantiate_top(scheme, operation),
            };
            if let Some(scheme) = instantiated {
                closed = scheme;
                &closed
            } else {
                self.error(origin, "standard signature scope instantiation failed");
                scheme
            }
        } else {
            scheme
        };
        self.count(
            origin,
            "type arguments",
            targs.tys.len(),
            scheme.type_params.len(),
        );
        self.count(
            origin,
            "effect arguments",
            targs.effects.len(),
            scheme.effect_params.len(),
        );
        self.type_arguments(&scheme.type_params, &targs.tys, env, origin);
        for row in &scheme.no_fail {
            if let Some(eff) = at(&targs.effects, row.0)
                && (!eff.failures.is_empty() || eff.vars.iter().any(|v| !env.no_fail.contains(v)))
            {
                self.error(
                    origin,
                    "NoFail effect argument contains or may contain Failure.Fail",
                );
            }
        }
        // 署名へ代入する前に、型実引数と効果実引数それぞれの添字の形成と節の
        // スコープを確かめる。代入の後の型だけを見ると、署名で使われない型引数の
        // 中の節の変数を見落とす（設計書 02-06「Core IR checker」）。
        for arg in &targs.tys {
            let TypeArg::Ty(ty) = arg else {
                continue;
            };
            self.range_scope(ty, env, origin);
            self.rigid_scope(ty, env, origin);
            if !ty.indices_valid(caller_count) {
                self.error(origin, "type argument has invalid scope indices");
            }
        }
        for effect in &targs.effects {
            self.effect_scope(effect, env, origin);
            for failure in &effect.failures {
                self.rigid_scope(failure, env, origin);
            }
            if !effect.indices_valid(caller_count) {
                self.error(origin, "effect argument has invalid scope indices");
            }
        }
        let ty = scheme.fn_ty().subst(&targs.tys, &targs.effects);
        self.range_scope(&ty, env, origin);
        let Some(count) = self.range_count(origin) else {
            return scheme.fn_ty();
        };
        if !ty.indices_valid(count) {
            self.error(origin, "instantiated source type has invalid scope indices");
        }
        if !ty.failure_rows_valid(env.no_fail) {
            self.error(origin, "instantiated source type lacks NoFail");
        }
        if !ty.single_failure() {
            self.error(
                origin,
                "instantiated source type has multiple failure types",
            );
        }
        ty
    }

    /// V-Fun・V-Prim・V-Dict・C-Meth の型引数のカインドと組み込みの制約。
    fn type_arguments(
        &mut self,
        params: &[TypeParamInfo],
        args: &[TypeArg],
        env: &Env<'_>,
        origin: Span,
    ) {
        for (param, arg) in params.iter().zip(args) {
            self.kind(arg, param.kind, env, origin);
            if let Some(constraint) = param.builtin {
                let valid = match arg {
                    TypeArg::Ty(t) => self.satisfies(t, constraint, env),
                    TypeArg::Head(_) => false,
                };
                if !valid {
                    self.error(
                        origin,
                        format!("type argument {arg:?} does not satisfy {constraint:?}"),
                    );
                }
            }
        }
    }

    fn kind(&mut self, arg: &TypeArg, expected: ParamKind, env: &Env<'_>, origin: Span) {
        let actual = match arg {
            TypeArg::Ty(_) => Some(ParamKind::Value),
            TypeArg::Head(TyHead::Con(TyCon::External(_))) => Some(ParamKind::Ctor { arity: 0 }),
            TypeArg::Head(TyHead::Param(i)) => at(env.params, *i).map(|p| p.kind),
            TypeArg::Head(TyHead::Con(TyCon::Builtin(b))) => b.def().map(|d| ParamKind::Ctor {
                arity: u32::from(d.arity),
            }),
            TypeArg::Head(TyHead::Con(TyCon::Adt(a))) => self
                .program
                .adts
                .get(*a)
                .and_then(|d| u32::try_from(d.type_params.len()).ok())
                .map(|arity| ParamKind::Ctor { arity }),
        };
        if actual != Some(expected) {
            self.error(
                origin,
                format!("expected kind {expected:?}, found {actual:?} for {arg:?}"),
            );
        }
    }

    /// V-Prim・V-Fun の equality・key・ordered。ADT は宣言の要約で判定する。
    fn satisfies(&self, ty: &Ty, constraint: BuiltinConstraint, env: &Env<'_>) -> bool {
        if constraint == BuiltinConstraint::Ordered {
            return matches!(ty, Ty::Con(TyCon::Builtin(b), args, _) if args.is_empty() && TySet::ORD.contains(*b));
        }
        match ty {
            // 篩型は独立のコア検査へ届かない。届いたら制約を満たさないものとして扱う。
            Ty::Refined(_) => false,
            Ty::Fn(_) | Ty::App(_, _) | Ty::Con(TyCon::External(_), _, _) => false,
            Ty::Param(i) => at(env.params, *i)
                .and_then(|p| p.builtin)
                .is_some_and(|c| c == BuiltinConstraint::Key || c == constraint),
            Ty::Rigid { clause, index } => env
                .clauses
                .get(clause)
                .and_then(|op| self.program.schemes.get(*op))
                .and_then(|s| at(&s.type_params, *index))
                .and_then(|p| p.builtin)
                .is_some_and(|c| c == BuiltinConstraint::Key || c == constraint),
            Ty::Con(TyCon::Builtin(b), args, _) => match b.def() {
                Some(d) if usize::from(d.arity) == args.len() => match d.class {
                    BuiltinTypeClass::Basic => {
                        constraint != BuiltinConstraint::Key
                            || !matches!(*b, BuiltinTypeId::FLOAT | BuiltinTypeId::FLOAT32)
                    }
                    BuiltinTypeClass::Collection => {
                        args.iter().all(|t| self.satisfies(t, constraint, env))
                    }
                    BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource => false,
                },
                Some(_) | None => false,
            },
            Ty::Con(TyCon::Adt(a), args, _) => self.program.adts.get(*a).is_some_and(|d| {
                let allowed = |summary: &crate::types::TypeSummary, c| {
                    !summary.always
                        && summary
                            .depends_on
                            .iter()
                            .all(|i| at(args, *i).is_some_and(|t| self.satisfies(t, c, env)))
                };
                args.len() == d.type_params.len()
                    && allowed(&d.eq_summary, BuiltinConstraint::Equality)
                    && (constraint != BuiltinConstraint::Key
                        || allowed(&d.key_summary, BuiltinConstraint::Key))
            }),
        }
    }

    /// V-Var・V-Const・V-Fun・V-Prim・V-Lam・V-Con・V-List・定数の参照。
    fn value(&mut self, val: &CoreVal, env: &mut Env<'_>) {
        self.range_scope(&val.ty, env, val.origin);
        self.rigid_scope(&val.ty, env, val.origin);
        let derived = match &val.kind {
            ValKind::Var(v) => match env.vars.get(v) {
                Some(t) => Some(t.clone()),
                None => {
                    self.error(val.origin, format!("unbound value variable {v:?}"));
                    None
                }
            },
            ValKind::Const(c) => Some(constant_type(c)),
            ValKind::TopFn { def, targs, ranges } => {
                if !self.defs.contains_key(def) {
                    self.error(val.origin, "unknown top-level function");
                    None
                } else if let Some(scheme) = self.program.schemes.get(*def) {
                    Some(self.instantiate(scheme, Some(*def), Some(ranges), targs, env, val.origin))
                } else {
                    self.error(val.origin, "missing function scheme");
                    None
                }
            }
            ValKind::RefineCheck { plan } => {
                if !plan.outer_only
                    || !usize::try_from(plan.root.0).ok().and_then(|root| plan.nodes.get(root))
                        .is_some_and(|node| matches!(node, crate::types::check_plan::CheckNode::Refined { .. }))
                    || !plan.env.iter().enumerate().all(|(index, slot)| {
                        matches!(slot.source, crate::types::check_plan::EnvSource::Hidden(hidden) if usize::from(hidden) == index)
                    })
                    || !matches!(&val.ty, Ty::Fn(f) if f.params.len() == plan.env.len().saturating_add(1) && f.effects.is_empty())
                {
                    self.error(val.origin, "invalid refinement check signature or plan");
                    None
                } else {
                    Some(val.ty.clone())
                }
            }
            ValKind::External { def, .. } => match self.program.schemes.get(*def) {
                Some(s) => Some(self.instantiate(
                    s,
                    Some(*def),
                    None,
                    &TypeArgs::default(),
                    env,
                    val.origin,
                )),
                None => {
                    self.error(val.origin, "missing external scheme");
                    None
                }
            },
            ValKind::Builtin {
                id,
                targs,
                info,
                ranges,
            } => {
                if !crate::builtin_catalog::table::builtin_range_signature(*id)
                    .is_some_and(|signature| signature.admits_indices(ranges, &self.ranges))
                {
                    self.error(val.origin, "builtin range arguments are invalid");
                }
                let scheme = match info.decl {
                    Some(decl) => self.program.schemes.get(decl).cloned(),
                    None => builtin_scheme(*id),
                };
                match scheme {
                    Some(s) => {
                        Some(self.instantiate(&s, info.decl, Some(ranges), targs, env, val.origin))
                    }
                    None => {
                        self.error(val.origin, "missing builtin scheme");
                        None
                    }
                }
            }
            ValKind::Op { op, targs, ranges } => match self.program.schemes.get(*op) {
                Some(s) => {
                    Some(self.instantiate(s, Some(*op), Some(ranges), targs, env, val.origin))
                }
                None => {
                    self.error(val.origin, "missing operation scheme");
                    None
                }
            },
            ValKind::Lambda(lam) => Some(self.lambda(lam, &val.ty, env)),
            ValKind::Ctor {
                adt,
                tag,
                tys,
                args,
            } => {
                // 構成子の型の引数も篩を残す。欄の型と値の型は芯で求める。
                let tys: Vec<Ty> = tys.iter().map(Ty::erase_refinements).collect();
                let fields = self.program.adts.field_types(*adt, *tag, &tys);
                self.arguments(args, fields.as_deref(), env, val.origin);
                if fields.is_none() {
                    self.error(
                        val.origin,
                        "unknown constructor or incorrect type argument count",
                    );
                }
                Some(Ty::Con(
                    TyCon::Adt(*adt),
                    tys,
                    crate::types::builtin::RangeIndex::TOP,
                ))
            }
            ValKind::List(items) => {
                self.list(items, &val.ty, env, val.origin);
                None
            }
            ValKind::ConstRef(k) => match self.consts.get(k) {
                Some(d) => Some(d.ty.clone()),
                None => {
                    self.error(val.origin, "unknown constant");
                    None
                }
            },
        };
        if let Some(ty) = derived {
            self.equal(val.origin, &val.ty, &ty);
        }
    }

    /// 範囲の添字が節の剛な範囲の変数なら、その変数を束縛する節が囲みにあり、
    /// 番号がその節の束縛の個数の内側にあり、種類が宣言された範囲パラメータの
    /// 種類と一致することを確かめる（設計書 02-06「Core IR checker」）。
    fn range_index_scope(
        &mut self,
        index: &crate::types::builtin::RangeIndex,
        env: &Env<'_>,
        origin: Span,
    ) {
        let Some((clause, position, kind)) = index.clause_variable() else {
            return;
        };
        let Some(binding) = env.clause_ranges.get(&clause) else {
            self.error(
                origin,
                format!("clause range variable {index:?} is outside its binding clause"),
            );
            return;
        };
        if position >= binding.count {
            self.error(
                origin,
                format!("clause range variable {index:?} is outside its binding clause"),
            );
            return;
        }
        let declared = usize::try_from(position)
            .ok()
            .and_then(|position| binding.kinds.get(position));
        if declared != Some(&kind) {
            self.error(
                origin,
                format!(
                    "clause range variable {index:?} has a kind different from the operation's declared range parameter"
                ),
            );
        }
    }

    /// 型の中の範囲の添字が、囲む節の束縛の内側だけで使われていることを確かめる。
    fn range_scope(&mut self, ty: &Ty, env: &Env<'_>, origin: Span) {
        let mut pending = vec![ty];
        while let Some(ty) = pending.pop() {
            match ty {
                Ty::Con(_, args, index) => {
                    self.range_index_scope(index, env, origin);
                    pending.extend(args);
                }
                Ty::App(_, args) => pending.extend(args),
                Ty::Fn(function) => {
                    for name in &function.effects.names {
                        match name {
                            EffectName::Builtin(_, index) | EffectName::User(_, index) => {
                                self.range_index_scope(index, env, origin);
                            }
                        }
                    }
                    pending.extend(&function.params);
                    pending.push(&function.ret);
                    pending.extend(&function.effects.failures);
                }
                // 篩型はコアの検査へ届かない。届いたら `rigid_scope` が報告する。
                Ty::Refined(_) | Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
    }

    /// エフェクトの集合の中の範囲の添字を、囲む節の束縛の内側だけに限る。
    fn effect_scope(&mut self, effects: &EffectSet, env: &Env<'_>, origin: Span) {
        for name in &effects.names {
            match name {
                EffectName::Builtin(_, index) | EffectName::User(_, index) => {
                    self.range_index_scope(index, env, origin);
                }
            }
        }
        for failure in &effects.failures {
            self.range_scope(failure, env, origin);
        }
    }

    /// C-Handle の剛体型は、見えている節の操作の型パラメータだけを指す。
    fn rigid_scope(&mut self, ty: &Ty, env: &Env<'_>, origin: Span) {
        match ty {
            Ty::Rigid { clause, index } => {
                if (env.failure_clauses.contains(clause) && *index != 0)
                    || env
                        .clauses
                        .get(clause)
                        .and_then(|op| self.program.schemes.get(*op))
                        .and_then(|s| at(&s.type_params, *index))
                        .is_none()
                {
                    self.error(
                        origin,
                        format!("rigid parameter {ty:?} does not belong to a visible clause"),
                    );
                }
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => {
                for t in args {
                    self.rigid_scope(t, env, origin);
                }
            }
            Ty::Fn(f) => {
                for t in &f.params {
                    self.rigid_scope(t, env, origin);
                }
                self.rigid_scope(&f.ret, env, origin);
                for t in &f.effects.failures {
                    self.rigid_scope(t, env, origin);
                }
            }
            // 篩型はコアの検査へ届かない。届いたら処理系の不具合として報告する。
            Ty::Refined(_) => self.error(origin, "refinement type reached the core checker"),
            Ty::Param(_) => {}
        }
    }

    /// V-Lam。継続を除き、本体の結果を新しい R にする。
    fn lambda(&mut self, lambda: &Lambda<Comp>, ty: &Ty, env: &mut Env<'_>) -> Ty {
        let mark = env.updates.len();
        env.boundary(Some(lambda.body.ty.clone()));
        env.hide_builders();
        for p in &lambda.params {
            self.range_scope(&p.ty, env, lambda.span);
            env.bind(p);
        }
        self.computation(&lambda.body, env);
        env.restore(mark);
        // uses の注釈は、本体が使わないエフェクトも含んでよい
        // （設計書 02-06「Core IR checker」）。
        let effects = match ty {
            Ty::Fn(f) => {
                self.effects(lambda.body.origin, &lambda.body.eff, &f.effects);
                f.effects.clone()
            }
            // 篩型はコアの検査へ届かない。届いたら報告し、本体の効果で続ける。
            Ty::Refined(_) => {
                self.error(
                    lambda.body.origin,
                    "refinement type reached the core checker",
                );
                lambda.body.eff.clone()
            }
            Ty::Con(_, _, _) | Ty::Param(_) | Ty::App(_, _) | Ty::Rigid { .. } => {
                lambda.body.eff.clone()
            }
        };
        Ty::Fn(Box::new(FnTy {
            param_names: lambda.param_names.clone(),
            params: lambda.params.iter().map(|p| p.ty.clone()).collect(),
            ret: lambda.body.ty.clone(),
            effects,
        }))
    }

    /// V-List。要素の型の最も外側が関数である場合にだけ V-Sub を使う。
    fn list(&mut self, items: &[CoreVal], ty: &Ty, env: &mut Env<'_>, origin: Span) {
        let element = match ty {
            Ty::Con(TyCon::Builtin(b), args, _) if *b == BuiltinTypeId::LIST && args.len() == 1 => {
                args.first()
            }
            // 篩型はコアの検査へ届かない。届いたら報告して要素の検査を打ち切る。
            Ty::Refined(_) => {
                self.error(origin, "refinement type reached the core checker");
                return;
            }
            Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
        };
        if element.is_none() {
            self.error(origin, "expected List with one type argument");
        }
        for v in items {
            self.value(v, env);
            if let Some(t) = element {
                self.flow(v.origin, &v.ty, t);
            }
        }
    }

    /// C-App・C-Meth・V-Con の値の引数。誤りの後もすべての引数を検査する。
    fn arguments(
        &mut self,
        args: &[CoreVal],
        expected: Option<&[Ty]>,
        env: &mut Env<'_>,
        origin: Span,
    ) {
        if let Some(types) = expected {
            self.count(origin, "value arguments", args.len(), types.len());
        }
        for (i, v) in args.iter().enumerate() {
            self.value(v, env);
            if let Some(t) = expected.and_then(|ts| ts.get(i)) {
                self.flow(v.origin, &v.ty, t);
            }
        }
    }

    /// 計算の規則の振り分け。再帰の段ごとに各規則の作業領域を保持しないよう、
    /// 型とエフェクトの検査は規則ごとの関数で行う。
    fn computation(&mut self, comp: &Comp, env: &mut Env<'_>) {
        let mut work = Vec::new();
        self.computation_step(comp, env, &mut work);
        while let Some(task) = work.pop() {
            match task {
                Work::LetBody(var, bound, body, comp) => {
                    self.flow(bound.origin, &bound.ty, &var.ty);
                    let mark = env.updates.len();
                    env.bind(var);
                    work.push(Work::LetFinish(bound, body, comp, mark));
                    work.push(Work::Check(body));
                }
                Work::LetFinish(bound, body, comp, mark) => {
                    self.equal(comp.origin, &comp.ty, &body.ty);
                    self.effects(comp.origin, &bound.eff.union(&body.eff), &comp.eff);
                    env.restore(mark);
                }
                Work::BuilderFinish(body, comp, mark) => {
                    self.equal(comp.origin, &comp.ty, &body.ty);
                    self.effects(comp.origin, &body.eff, &comp.eff);
                    env.restore(mark);
                }
                Work::Check(comp) => self.computation_step(comp, env, &mut work),
            }
        }
    }

    #[inline(never)]
    fn computation_step<'c>(
        &mut self,
        comp: &'c Comp,
        env: &mut Env<'_>,
        work: &mut Vec<Work<'c>>,
    ) {
        self.range_scope(&comp.ty, env, comp.origin);
        // 計算のエフェクトの列も、節の剛な範囲の変数を囲む節の内側でだけ持てる。
        // 節の本体の効果が handle の式の効果へ流れるときは、脱糖が節の変数の原子を
        // 同名の Top へ丸める（設計書 02-06「Core IR checker」）。
        self.effect_scope(&comp.eff, env, comp.origin);
        match &comp.kind {
            CompKind::BuilderLet { id, kind, body } => {
                let mark = env.updates.len();
                let old = env.builders.insert(*id, kind.clone());
                env.updates.push(Update::Builder(*id, old));
                work.push(Work::BuilderFinish(body, comp, mark));
                work.push(Work::Check(body));
            }
            CompKind::BuilderOp { id, kind, op, args } => {
                self.builder_operation(*id, kind, *op, args, comp, env)
            }
            CompKind::Return(v) => self.return_comp(v, comp, env),
            CompKind::Let { var, bound, body } => {
                work.push(Work::LetBody(var, bound, body, comp));
                work.push(Work::Check(bound));
            }
            CompKind::App {
                func,
                dicts,
                args,
                exit_report,
            } => {
                self.app_comp(func, dicts, args, comp, env);
                if let Some(report) = exit_report {
                    self.exit_report(comp, report, env);
                }
            }
            CompKind::Method(call) => self.method_comp(call, comp, env),
            CompKind::If {
                cond,
                then_branch,
                else_branch,
            } => self.if_comp(cond, then_branch, else_branch, comp, env),
            CompKind::Match {
                scrutinee,
                rows,
                arms,
            } => self.match_comp(scrutinee, rows, arms, comp, env),
            CompKind::Escape(v) => self.escape_comp(v, comp, env),
            CompKind::Use { resource, body } => self.use_comp(resource, body, comp, env),
            CompKind::Lazy { body, .. } => self.lazy(body, comp, env),
            CompKind::Handle(handle) => self.handle(handle, comp, env),
            CompKind::Resume { cont, value } => self.resume(*cont, value, comp, env),
        }
    }

    #[inline(never)]
    fn builder_operation(
        &mut self,
        id: BuilderId,
        kind: &BuilderKind,
        op: crate::resolve::builders::BuilderOp,
        args: &[CoreVal],
        comp: &Comp,
        env: &mut Env<'_>,
    ) {
        use crate::resolve::builders::BuilderOp;
        if env.builders.get(&id) != Some(kind) {
            self.error(comp.origin, "builder is unbound or has wrong kind");
        }
        let unit = builtin(BuiltinTypeId::UNIT, vec![]);
        let contents = kind.contents();
        let (params, result) = match op {
            BuilderOp::Copy => (vec![], contents),
            BuilderOp::Length => (vec![], builtin(BuiltinTypeId::INTEGER, vec![])),
            BuilderOp::Append => (
                vec![match kind {
                    BuilderKind::String => contents,
                    BuilderKind::List(t) => t.clone(),
                    BuilderKind::Bytes => builtin(BuiltinTypeId::BYTE, vec![]),
                }],
                unit,
            ),
            BuilderOp::AppendAll => (
                vec![match kind {
                    BuilderKind::String => builtin(BuiltinTypeId::LIST, vec![contents]),
                    BuilderKind::List(_) | BuilderKind::Bytes => contents,
                }],
                unit,
            ),
        };
        self.arguments(args, Some(&params), env, comp.origin);
        self.equal(comp.origin, &comp.ty, &result);
        self.effects(comp.origin, &EffectSet::empty(), &comp.eff);
    }

    /// C-Return。値の型は一致し、導くエフェクトは空集合である。
    fn return_comp(&mut self, value: &CoreVal, comp: &Comp, env: &mut Env<'_>) {
        self.value(value, env);
        self.equal(comp.origin, &comp.ty, &value.ty);
        self.effects(comp.origin, &EffectSet::empty(), &comp.eff);
    }

    /// C-If。条件は Boolean と一致し、分岐の結果には C-Sub を許す。
    fn if_comp(
        &mut self,
        cond: &CoreVal,
        then_branch: &Comp,
        else_branch: &Comp,
        comp: &Comp,
        env: &mut Env<'_>,
    ) {
        self.value(cond, env);
        self.equal(
            cond.origin,
            &cond.ty,
            &builtin(BuiltinTypeId::BOOLEAN, vec![]),
        );
        for branch in [then_branch, else_branch] {
            self.computation(branch, env);
            self.flow(branch.origin, &branch.ty, &comp.ty);
        }
        self.effects(
            comp.origin,
            &then_branch.eff.union(&else_branch.eff),
            &comp.eff,
        );
    }

    /// C-App の結果。ノード自身の結果の型には包含を使わない。
    fn app_comp(
        &mut self,
        func: &CoreVal,
        dicts: &[DictVal],
        args: &[CoreVal],
        comp: &Comp,
        env: &mut Env<'_>,
    ) {
        if let Some((ty, eff)) = self.application(func, dicts, args, env, comp.origin) {
            self.equal(comp.origin, &comp.ty, &ty);
            self.effects(comp.origin, &eff, &comp.eff);
        }
    }

    fn exit_report(&mut self, comp: &Comp, report: &ExitReportArgs<Comp>, env: &mut Env<'_>) {
        let CompKind::App {
            func, dicts, args, ..
        } = &comp.kind
        else {
            return;
        };
        let origin = comp.origin;
        if !matches!(&func.kind, ValKind::Builtin { id, info, .. }
            if Some(*id) == crate::builtin_catalog::lookup_builtin("Benitoite.IO.Process.exit")
                && info.class == crate::builtin_catalog::Capability::Io
                && info.intrinsic.is_none())
            || !dicts.is_empty()
            || !matches!(
                args.as_slice(),
                [Val {
                    kind: ValKind::Const(Const::Int(1)),
                    ..
                }]
            )
        {
            self.error(origin, "exit report requires canonical Process.exit(1)");
        }
        for value in std::iter::once(&report.cause).chain(report.message.iter()) {
            self.value(value, env);
            self.equal(
                value.origin,
                &value.ty,
                &builtin(BuiltinTypeId::STRING, vec![]),
            );
        }
    }

    /// C-Meth の結果の型とエフェクト。
    fn method_comp(&mut self, call: &MethodCall<Comp>, comp: &Comp, env: &mut Env<'_>) {
        if let Some((ty, eff)) = self.method(call, env, comp.origin) {
            self.equal(comp.origin, &comp.ty, &ty);
            self.effects(comp.origin, &eff, &comp.eff);
        }
    }

    /// escape の結果の型は任意であり、導くエフェクトは空集合である。
    fn escape_comp(&mut self, value: &CoreVal, comp: &Comp, env: &mut Env<'_>) {
        self.escape(value, env);
        self.effects(comp.origin, &EffectSet::empty(), &comp.eff);
    }

    /// C-App。辞書は関数または操作の宣言の制約に対応する。
    fn application(
        &mut self,
        func: &CoreVal,
        dicts: &[DictVal],
        args: &[CoreVal],
        env: &mut Env<'_>,
        origin: Span,
    ) -> Option<(Ty, EffectSet)> {
        self.value(func, env);
        let expected = if let ValKind::TopFn { def, targs, .. }
        | ValKind::Op { op: def, targs, .. } = &func.kind
        {
            // 辞書の対象は芯の型であり、型の引数の芯と照合する（設計書 02-06「Core IR」）。
            self.program.schemes.get(*def).map(|s| {
                (
                    s.class_constraints.as_slice(),
                    targs.erase_refinements().tys,
                )
            })
        } else {
            None
        };
        self.dictionary_arguments(
            dicts,
            expected
                .as_ref()
                .map(|(constraints, tys)| (*constraints, tys.as_slice())),
            env,
            origin,
        );
        match &func.ty {
            Ty::Fn(f) => {
                self.arguments(args, Some(&f.params), env, origin);
                Some((f.ret.clone(), f.effects.clone()))
            }
            // 篩型はコアの検査へ届かない。届いたら処理系の不具合として報告する。
            Ty::Refined(_) => {
                self.arguments(args, None, env, origin);
                self.error(func.origin, "refinement type reached the core checker");
                None
            }
            Ty::Con(..) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                self.arguments(args, None, env, origin);
                self.error(func.origin, "application requires a function");
                None
            }
        }
    }

    /// escape の判断 Γ; R。R なしの区間からは脱出できない。
    fn escape(&mut self, value: &CoreVal, env: &mut Env<'_>) {
        self.value(value, env);
        match &env.ret {
            Some(ret) => self.flow(value.origin, &value.ty, ret),
            None => self.error(value.origin, "escape outside a function boundary"),
        }
    }

    /// C-Use。リソースの表を引き、解放の State を導く。
    fn use_comp(&mut self, resource: &CoreVal, body: &Comp, comp: &Comp, env: &mut Env<'_>) {
        self.value(resource, env);
        if !matches!(&resource.ty, Ty::Con(TyCon::Builtin(b), args, _)
            if b.def().is_some_and(|d| d.class == BuiltinTypeClass::Resource && usize::from(d.arity) == args.len()))
        {
            self.error(resource.origin, "use requires a resource type");
        }
        self.computation(body, env);
        let mut eff = body.eff.clone();
        eff.insert_name(EffectName::Builtin(
            BuiltinEffectId::STATE,
            crate::types::builtin::RangeIndex::TOP,
        ));
        self.equal(comp.origin, &comp.ty, &body.ty);
        self.effects(comp.origin, &eff, &comp.eff);
    }

    /// lazy M の規則。継続と R を除き、本体の純粋性を検査する。
    fn lazy(&mut self, body: &Comp, comp: &Comp, env: &mut Env<'_>) {
        let mark = env.updates.len();
        env.boundary(None);
        env.hide_builders();
        self.computation(body, env);
        env.restore(mark);
        self.structural_effects(body.origin, &body.eff, &EffectSet::empty());
        self.equal(
            comp.origin,
            &comp.ty,
            &builtin(BuiltinTypeId::LAZY, vec![body.ty.clone()]),
        );
        self.effects(comp.origin, &EffectSet::empty(), &comp.eff);
    }

    /// V-Dict・V-Super・辞書の引数の V-Var。辞書の型には包含を使わない。
    fn dictionary(&mut self, dict: &DictVal, env: &Env<'_>) {
        let derived = match &dict.kind {
            DictKind::Impl {
                impl_decl,
                tys,
                args,
                ranges,
            } => {
                let def = self.impls.get(impl_decl).copied();
                match def {
                    Some(i) => {
                        self.count(
                            dict.origin,
                            "implementation type arguments",
                            tys.len(),
                            i.type_params.len(),
                        );
                        self.count(
                            dict.origin,
                            "implementation ranges",
                            ranges.len(),
                            i.ranges.len(),
                        );
                        // 実装の β の制約は、ImplFn の Scheme の先頭 k 個にも残る
                        // （`types` のモジュールの説明）。
                        if let Some(s) = i
                            .methods
                            .iter()
                            .find_map(|m| self.program.schemes.get(m.binding))
                        {
                            self.type_arguments(
                                s.type_params.get(..i.type_params.len()).unwrap_or(&[]),
                                tys,
                                env,
                                dict.origin,
                            );
                        }
                        self.dictionary_arguments(
                            args,
                            Some((&i.dict_params, tys)),
                            env,
                            dict.origin,
                        );
                        // 範囲で量化した実装の対象 `O[R]` は、辞書の範囲で添字を置き換える（01-12 の V-Dict）。
                        let target = match (&i.target, ranges.first()) {
                            (TypeArg::Ty(Ty::Con(c, a, _)), Some(r)) => {
                                TypeArg::Ty(Ty::Con(*c, a.clone(), r.clone()))
                            }
                            _ => i.target.clone(),
                        };
                        Some((i.class, subst_arg(&target, tys, &[])))
                    }
                    None => {
                        for d in args {
                            self.dictionary(d, env);
                        }
                        self.error(dict.origin, "unknown implementation");
                        None
                    }
                }
            }
            DictKind::Super { of, index } => {
                self.dictionary(of, env);
                match self
                    .program
                    .traits
                    .get(of.class)
                    .and_then(|t| at(&t.supers, *index))
                {
                    Some(class) => Some((*class, of.arg.clone())),
                    None => {
                        self.error(
                            dict.origin,
                            "unknown supertrait or supertrait index out of range",
                        );
                        None
                    }
                }
            }
            DictKind::Param(var) if env.clause_dicts.contains_key(var) => {
                env.clause_dicts.get(var).map(|(clause, c)| {
                    (
                        c.class,
                        TypeArg::Ty(Ty::Rigid {
                            clause: *clause,
                            index: c.param,
                        }),
                    )
                })
            }
            DictKind::Param(var) => match env.dicts.get(var) {
                Some(c) => self.constraint_type(*c, env, dict.origin),
                None => {
                    self.error(dict.origin, "unbound dictionary parameter");
                    None
                }
            },
            DictKind::ImplParam(index) => {
                match env.impl_dicts.as_ref().and_then(|cs| at(cs, *index)) {
                    Some(c) => self.constraint_type(*c, env, dict.origin),
                    None => {
                        self.error(
                            dict.origin,
                            "implementation dictionary parameter outside its scope or out of range",
                        );
                        None
                    }
                }
            }
        };
        if let Some((class, arg)) = derived {
            self.dictionary_type(dict, class, &arg);
        }
    }

    fn dictionary_type(&mut self, dict: &DictVal, class: BindingId, arg: &TypeArg) {
        if dict.class != class || dict.arg != *arg {
            self.error(
                dict.origin,
                format!(
                    "expected Dict[{class:?}, {arg:?}], found Dict[{:?}, {:?}]",
                    dict.class, dict.arg
                ),
            );
        }
    }

    /// 辞書の V-Var。宣言のカインドに従って α または型構成子 α を作る。
    fn constraint_type(
        &mut self,
        c: ClassConstraint,
        env: &Env<'_>,
        origin: Span,
    ) -> Option<(BindingId, TypeArg)> {
        match at(env.params, c.param) {
            Some(p) => Some((c.class, parameter_arg(c.param, p.kind))),
            None => {
                self.error(origin, "constraint parameter out of range");
                None
            }
        }
    }

    /// C-App・C-Meth・V-Dict の辞書の引数。
    fn dictionary_arguments(
        &mut self,
        dicts: &[DictVal],
        expected: Option<(&[ClassConstraint], &[TypeArg])>,
        env: &Env<'_>,
        origin: Span,
    ) {
        self.count(
            origin,
            "dictionary arguments",
            dicts.len(),
            expected.map_or(0, |(cs, _)| cs.len()),
        );
        for (i, d) in dicts.iter().enumerate() {
            self.dictionary(d, env);
            if let Some((c, arg)) = expected
                .and_then(|(cs, ts)| cs.get(i).and_then(|c| at(ts, c.param).map(|t| (c, t))))
            {
                self.dictionary_type(d, c.class, arg);
            }
        }
    }

    /// C-Meth。0 番の型引数と制約を呼び出しの辞書に対応させる。
    fn method(
        &mut self,
        call: &MethodCall<Comp>,
        env: &mut Env<'_>,
        origin: Span,
    ) -> Option<(Ty, EffectSet)> {
        self.dictionary(&call.dict, env);
        let method = self
            .program
            .traits
            .get(call.dict.class)
            .and_then(|t| at(&t.methods, call.method))
            .copied();
        let scheme = method.and_then(|m| self.program.schemes.get(m));
        let Some(s) = scheme else {
            self.error(origin, "unknown method or missing method scheme");
            self.dictionary_arguments(&call.dicts, None, env, origin);
            self.arguments(&call.args, None, env, origin);
            return None;
        };
        let mut targs = call.targs.erase_refinements();
        targs.tys.insert(0, call.dict.arg.clone());
        let ty = self.instantiate(s, method, Some(&call.ranges), &targs, env, origin);
        self.dictionary_arguments(
            &call.dicts,
            Some((s.class_constraints.get(1..).unwrap_or(&[]), &targs.tys)),
            env,
            origin,
        );
        match ty {
            Ty::Fn(f) => {
                self.arguments(&call.args, Some(&f.params), env, origin);
                Some((f.ret, f.effects))
            }
            // 篩型はコアの検査へ届かない。届いたら処理系の不具合として報告する。
            Ty::Refined(_) => {
                self.error(origin, "refinement type reached the core checker");
                None
            }
            Ty::Con(..) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
        }
    }

    /// D-Impl。上位の辞書、メソッドの順、宣言から置換した契約を検査する。
    fn implementation(&mut self, def: &'a ImplDef<Comp>) {
        self.name.clone_from(&def.name);
        let mut env = Env {
            impl_dicts: Some(&def.dict_params),
            ..Env::default()
        };
        // 頭部には Scheme がない。メソッドの Scheme の先頭 k 個が頭部の宣言の写しである
        // （`types` のモジュールの説明）。メソッドがない不正な IR でも上位の辞書は調べる。
        let fallback_params;
        if let Some(s) = def
            .methods
            .iter()
            .find_map(|m| self.program.schemes.get(m.binding))
        {
            env.params = s
                .type_params
                .get(..def.type_params.len())
                .unwrap_or(&s.type_params);
        } else {
            fallback_params = def
                .type_params
                .iter()
                .map(|name| TypeParamInfo {
                    name: name.clone(),
                    kind: ParamKind::Value,
                    builtin: None,
                })
                .collect::<Vec<_>>();
            env.params = &fallback_params;
        }
        let trait_def = self.program.traits.get(def.class);
        if let Some(t) = trait_def {
            self.kind(&def.target, t.param_kind, &env, def.span);
            self.count(
                def.span,
                "supertrait dictionaries",
                def.supers.len(),
                t.supers.len(),
            );
            self.count(
                def.span,
                "method definitions",
                def.methods.len(),
                t.methods.len(),
            );
        } else {
            self.error(def.span, "unknown implementation class");
        }
        for (j, d) in def.supers.iter().enumerate() {
            self.dictionary(d, &env);
            if let Some(class) = trait_def.and_then(|t| t.supers.get(j)) {
                self.dictionary_type(d, *class, &def.target);
            }
        }
        for (j, method) in def.methods.iter().enumerate() {
            // 型クラスの γ の番号を実装の β の後へ移す。同時置換なので対象 τ の β は移らない。
            if let Some(s) = trait_def
                .and_then(|t| t.methods.get(j))
                .and_then(|m| self.program.schemes.get(*m))
            {
                let mut tys = vec![def.target.clone()];
                for (offset, p) in s.type_params.iter().skip(1).enumerate() {
                    if let Some(index) = def
                        .type_params
                        .len()
                        .checked_add(offset)
                        .and_then(|n| u32::try_from(n).ok())
                    {
                        tys.push(parameter_arg(index, p.kind));
                    } else {
                        self.error(method.span, "method type parameter index overflow");
                    }
                }
                let expected = s.fn_ty().subst(&tys, &[]);
                if let Ty::Fn(f) = expected {
                    let actual_params: Vec<_> =
                        method.params.iter().map(|p| p.ty.clone()).collect();
                    if method.param_names != f.param_names
                        || actual_params.len() != f.params.len()
                        || !actual_params.iter().zip(&f.params).all(|(a, b)| a == b)
                        || method.ret != f.ret
                        || !method.eff.is_subset(&f.effects)
                    {
                        self.error(
                            method.span,
                            format!("implementation method differs from trait contract {f:?}"),
                        );
                    }
                }
                self.count(
                    method.span,
                    "method type parameters",
                    method.type_params.len(),
                    def.type_params
                        .len()
                        .saturating_add(s.type_params.len().saturating_sub(1)),
                );
                self.count(
                    method.span,
                    "method effect parameters",
                    method.effect_params.len(),
                    s.effect_params.len(),
                );
                let expected_constraints: Vec<_> =
                    s.class_constraints
                        .iter()
                        .skip(1)
                        .filter_map(|c| match at(&tys, c.param) {
                            Some(TypeArg::Ty(Ty::Param(p)))
                            | Some(TypeArg::Head(TyHead::Param(p))) => Some(ClassConstraint {
                                param: *p,
                                class: c.class,
                            }),
                            _ => None,
                        })
                        .collect();
                if method
                    .dict_params
                    .iter()
                    .map(|d| d.constraint)
                    .collect::<Vec<_>>()
                    != expected_constraints
                {
                    self.error(
                        method.span,
                        "implementation method dictionary constraints differ from trait contract",
                    );
                }
            } else {
                self.error(method.span, "missing trait method declaration");
            }
            if method.kind
                != (DefKind::Method {
                    impl_decl: def.impl_decl,
                    index: u32::try_from(j).unwrap_or(u32::MAX),
                })
            {
                self.error(
                    method.span,
                    "implementation methods are not in trait declaration order",
                );
            }
            self.definition(method, Some(def));
            self.name.clone_from(&def.name);
        }
    }

    /// C-Handle。完全に処理するエフェクトだけを handled(H) に含める。
    fn handle(&mut self, handle: &Handle<Comp>, comp: &Comp, env: &mut Env<'_>) {
        self.computation(&handle.body, env);
        self.flow(handle.body.origin, &handle.body.ty, &comp.ty);
        let failure = handle.clauses.iter().find_map(|c| c.failure_type.as_ref());
        if let Some(error_ty) = failure {
            if handle.clauses.len() != 1 {
                self.error(comp.origin, "mixed failure clauses");
            }
            let mut rest = handle.body.eff.clone();
            rest.failures.clear();
            let q = env.no_fail;
            if rest.vars.iter().any(|v| !q.contains(v)) {
                self.error(comp.origin, "failure Rest is not NoFail");
            }
            self.effects(handle.body.origin, &rest, &comp.eff);
            let mut upper = rest;
            upper.insert_failure(error_ty.clone());
            self.structural_effects(handle.body.origin, &handle.body.eff, &upper);
        } else {
            self.structural_effects(
                handle.body.origin,
                &handle.body.eff,
                &comp.eff.union(&handle.handled),
            );
        }
        let mut handled = EffectSet::empty();
        for op in &self.program.ops {
            if !op.failure
                && !self.program.issuer_effects.contains(&op.effect)
                && op.effect
                    != EffectName::Builtin(
                        BuiltinEffectId::STATE,
                        crate::types::builtin::RangeIndex::TOP,
                    )
                && self
                    .program
                    .ops
                    .iter()
                    .filter(|o| o.effect == op.effect)
                    .all(|o| handle.clauses.iter().any(|c| c.op == o.binding))
            {
                handled.insert_name(op.effect.clone());
                for atom in &handle.body.eff.names {
                    let matches = match (atom, &op.effect) {
                        (EffectName::Builtin(a, _), EffectName::Builtin(b, _)) => a == b,
                        (EffectName::User(a, _), EffectName::User(b, _)) => a == b,
                        (EffectName::Builtin(_, _), EffectName::User(_, _))
                        | (EffectName::User(_, _), EffectName::Builtin(_, _)) => false,
                    };
                    if matches {
                        handled.insert_name(atom.clone());
                    }
                }
            }
        }
        if handled != handle.handled {
            self.error(
                comp.origin,
                format!(
                    "expected handled effects {handled:?}, found {:?}",
                    handle.handled
                ),
            );
        }
        for clause in &handle.clauses {
            self.clause(clause, &handle.body.eff, comp, env);
        }
    }

    /// C-Handle の節。操作の型引数は節のノード番号で区別する剛体型である。
    fn clause(
        &mut self,
        clause: &Clause<Comp>,
        body_effect: &EffectSet,
        comp: &Comp,
        env: &mut Env<'_>,
    ) {
        let mark = env.updates.len();
        if let Some(t) = &clause.failure_type {
            self.rigid_scope(t, env, clause.span);
        }
        let old = env.clauses.insert(clause.node, clause.op);
        env.updates.push(Update::Clause(clause.node, old));
        // 節の環境には、束縛の個数だけでなく宣言された種類の列も置く。節の剛な
        // 範囲の変数の種類を、呼び出し先ではなく束縛元の宣言と照合するためである
        // （設計書 02-06「Core IR checker」）。
        let declared_kinds = self
            .program
            .range_signatures
            .get(clause.op)
            .map(|signature| signature.kinds.clone())
            .unwrap_or_default();
        let old_ranges = env.clause_ranges.insert(
            clause.node,
            ClauseRanges {
                count: clause.nranges,
                kinds: declared_kinds,
            },
        );
        env.updates
            .push(Update::ClauseRanges(clause.node, old_ranges));
        if clause.failure_type.is_some() {
            let existed = !env.failure_clauses.insert(clause.node);
            env.updates
                .push(Update::FailureClause(clause.node, existed));
        }
        if let Some(s) = self.program.schemes.get(clause.op) {
            let actual: Vec<_> = clause.dict_params.iter().map(|p| p.constraint).collect();
            if actual != s.class_constraints {
                self.error(
                    clause.span,
                    "clause dictionaries disagree with operation constraints",
                );
            }
            for p in &clause.dict_params {
                if env.dicts.contains_key(&p.var)
                    || env.clause_dicts.contains_key(&p.var)
                    || env.vars.contains_key(&p.var)
                {
                    self.error(clause.span, "clause dictionary variable is already bound");
                }
                let old = env.clause_dicts.insert(p.var, (clause.node, p.constraint));
                env.updates.push(Update::ClauseDict(p.var, old));
            }
            let tys: Vec<_> = s
                .type_params
                .iter()
                .enumerate()
                .filter_map(|(i, _)| {
                    u32::try_from(i).ok().map(|index| {
                        if index == 1
                            && let Some(t) = &clause.failure_type
                        {
                            return TypeArg::Ty(t.clone());
                        }
                        TypeArg::Ty(Ty::Rigid {
                            clause: clause.node,
                            index,
                        })
                    })
                })
                .collect();
            // 利用者の操作の節は、個数が 0 でも宣言した範囲パラメータの個数と
            // 照合する。範囲パラメータを持たない利用者の操作は表に項目が無いので、
            // 項目の無いことも「0 個を宣言した」として扱う。組み込みの操作だけが、
            // 保護本体の効果から一つの閉じた範囲を選ぶ経路を使う（設計書 01-06
            // 「Typing effect declarations and handlers (first release)」）。
            let user = self.user_declaration(clause.op);
            let signature = self.program.range_signatures.get(clause.op);
            let declared_count = signature.map_or(0, |signature| signature.range_count());
            if (user || clause.nranges > 0)
                && usize::try_from(clause.nranges).ok() != Some(declared_count)
            {
                self.error(
                    clause.span,
                    "clause range binding count disagrees with the operation signature",
                );
            }
            let ranges = if user || clause.nranges > 0 {
                // 節が束縛する範囲パラメータを、節に固有の剛な範囲の変数として
                // 操作の署名へ当てる。個数が食い違う IR でも、宣言の種類の列で
                // 具体化してから別の検査に委ねる。
                Some(
                    signature
                        .map(|signature| signature.kinds.as_slice())
                        .unwrap_or_default()
                        .iter()
                        .enumerate()
                        .filter_map(|(index, kind)| {
                            u32::try_from(index).ok().map(|index| {
                                crate::types::builtin::RangeIndex::clause_var(
                                    clause.node,
                                    index,
                                    *kind,
                                )
                            })
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                // 組み込みの操作だけが、保護本体の効果から選んだ閉じた範囲を使う。
                signature.map(|signature| {
                    signature
                        .clause_ranges(s, body_effect)
                        .into_iter()
                        .map(crate::types::builtin::RangeIndex::fixed_expr)
                        .collect::<Vec<_>>()
                })
            };
            let expected = self.instantiate(
                s,
                Some(clause.op),
                ranges.as_deref(),
                &TypeArgs {
                    tys,
                    effects: vec![],
                },
                env,
                clause.span,
            );
            if let Ty::Fn(f) = expected {
                self.count(
                    clause.span,
                    "clause parameters",
                    clause.params.len(),
                    f.params.len(),
                );
                for (p, t) in clause.params.iter().zip(&f.params) {
                    self.equal(clause.span, &p.ty, t);
                }
                self.equal(clause.span, &clause.cont.arg, &f.ret);
            }
        } else {
            self.error(clause.span, "missing clause operation scheme");
        }
        // 節の引数と継続の型は、この節が束縛した範囲の変数の内側でだけ使える。
        for p in &clause.params {
            self.range_scope(&p.ty, env, clause.span);
        }
        self.range_scope(&clause.cont.arg, env, clause.span);
        if let Some(t) = &clause.failure_type {
            self.range_scope(t, env, clause.span);
        }
        for p in &clause.params {
            env.bind(p);
        }
        if clause.failure_type.is_none() {
            env.updates.push(Update::Cont);
            env.conts.push((
                clause.cont.id,
                clause.cont.arg.clone(),
                comp.ty.clone(),
                comp.eff.clone(),
            ));
        }
        let is_failure = self
            .program
            .ops
            .iter()
            .find(|o| o.binding == clause.op)
            .is_some_and(|o| o.failure);
        if is_failure != clause.failure_type.is_some() {
            self.error(clause.span, "clause kind disagrees with operation");
        }
        env.hide_builders();
        self.computation(&clause.body, env);
        env.restore(mark);
        self.flow(clause.body.origin, &clause.body.ty, &comp.ty);
        self.clause_effects(clause.body.origin, &clause.body.eff, &comp.eff, clause.node);
    }

    /// C-Resume と C-Eff。結果の型は一致し、効果は周囲の一原子で覆える。
    fn resume(&mut self, cont: VarId, value: &CoreVal, comp: &Comp, env: &mut Env<'_>) {
        self.value(value, env);
        match env
            .conts
            .iter()
            .skip(env.cont_start)
            .rev()
            .find(|(v, _, _, _)| *v == cont)
        {
            Some((_, arg, ret, eff)) => {
                self.flow(value.origin, &value.ty, arg);
                self.equal(comp.origin, &comp.ty, ret);
                self.effects(comp.origin, eff, &comp.eff);
            }
            None => self.error(comp.origin, "continuation is not visible in this scope"),
        }
    }

    /// C-Match。各行の束縛と分岐の変数が一致すること、ガードの純粋性を検査する。
    fn match_comp(
        &mut self,
        value: &CoreVal,
        rows: &[MatchRow],
        arms: &[MatchArm],
        comp: &Comp,
        env: &mut Env<'_>,
    ) {
        self.value(value, env);
        for row in rows {
            let Some(arm) = at(arms, row.arm) else {
                self.error(comp.origin, "match arm index out of range");
                continue;
            };
            let mut vars = BTreeMap::new();
            let before = self.errors.len();
            self.pattern(&row.pattern, &value.ty, &mut vars, comp.origin);
            let expected: BTreeMap<_, _> = arm.vars.iter().map(|v| (v.id, v.ty.clone())).collect();
            // パターンの誤りから派生する束縛の不一致は重ねず、別の行の検査は続ける。
            if self.errors.len() == before && (vars != expected || expected.len() != arm.vars.len())
            {
                self.error(
                    comp.origin,
                    "pattern bindings differ from match arm variables",
                );
            }
        }
        let mut effects = EffectSet::empty();
        for arm in arms {
            let mark = env.updates.len();
            for p in &arm.vars {
                env.bind(p);
            }
            if let Some(guard) = &arm.guard {
                self.computation(guard, env);
                self.equal(
                    guard.origin,
                    &guard.ty,
                    &builtin(BuiltinTypeId::BOOLEAN, vec![]),
                );
                self.structural_effects(guard.origin, &guard.eff, &EffectSet::empty());
                effects = effects.union(&guard.eff);
            }
            self.computation(&arm.body, env);
            env.restore(mark);
            self.flow(arm.body.origin, &arm.body.ty, &comp.ty);
            effects = effects.union(&arm.body.eff);
        }
        self.effects(comp.origin, &effects, &comp.eff);
    }

    /// P-Wild・P-Var・P-Const・P-Con と範囲・リストのパターン。
    fn pattern(&mut self, pat: &CorePat, ty: &Ty, vars: &mut BTreeMap<VarId, Ty>, origin: Span) {
        match pat {
            CorePat::Wild => {}
            CorePat::Var(v) => self.pattern_var(*v, ty, vars, origin),
            CorePat::Const(c) => {
                if !matches!(
                    constant_type(c),
                    Ty::Con(
                        TyCon::Builtin(
                            BuiltinTypeId::INTEGER
                                | BuiltinTypeId::CHARACTER
                                | BuiltinTypeId::STRING
                                | BuiltinTypeId::BOOLEAN
                                | BuiltinTypeId::UNIT
                        ),
                        _,
                        _
                    )
                ) {
                    self.error(origin, "constant type is not permitted in a pattern");
                } else {
                    self.equal(origin, ty, &constant_type(c));
                }
            }
            CorePat::Ctor { adt, tag, args } => match ty {
                Ty::Con(TyCon::Adt(a), tys, _) if a == adt => {
                    match self.program.adts.field_types(*adt, *tag, tys) {
                        Some(fields) => {
                            self.count(origin, "constructor patterns", args.len(), fields.len());
                            for (p, t) in args.iter().zip(&fields) {
                                self.pattern(p, t, vars, origin);
                            }
                        }
                        None => self.error(origin, "unknown pattern constructor"),
                    }
                }
                // 篩型はコアの検査へ届かない。届いたら処理系の不具合として報告する。
                Ty::Refined(_) => self.error(origin, "refinement type reached the core checker"),
                Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                    self.error(origin, "constructor pattern does not match scrutinee type")
                }
            },
            CorePat::Range { lo, hi } => {
                if !matches!(
                    (lo, hi),
                    (Const::Int(_), Const::Int(_)) | (Const::Char(_), Const::Char(_))
                ) {
                    self.error(
                        origin,
                        "range endpoints must both be Integer or both be Character",
                    );
                } else {
                    self.equal(origin, ty, &constant_type(lo));
                }
            }
            CorePat::List {
                before,
                rest,
                after,
            } => match ty {
                Ty::Con(TyCon::Builtin(b), args, _)
                    if *b == BuiltinTypeId::LIST && args.len() == 1 =>
                {
                    if let Some(t) = args.first() {
                        for p in before.iter().chain(after) {
                            self.pattern(p, t, vars, origin);
                        }
                    }
                    if let Some(v) = rest.as_ref().and_then(|r| r.var) {
                        self.pattern_var(v, ty, vars, origin);
                    }
                }
                // 篩型はコアの検査へ届かない。届いたら処理系の不具合として報告する。
                Ty::Refined(_) => self.error(origin, "refinement type reached the core checker"),
                Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                    self.error(origin, "list pattern requires List with one type argument")
                }
            },
        }
    }

    /// P-Var・P-Con の束縛の一意性。
    fn pattern_var(&mut self, var: VarId, ty: &Ty, vars: &mut BTreeMap<VarId, Ty>, origin: Span) {
        if vars.insert(var, ty.clone()).is_some() {
            self.error(origin, "variable bound twice in one pattern");
        }
    }
}

#[cfg(test)]
mod tests {
    // check_program の出力を境界に、各規則の受理と一か所の破損の拒否を対にする。
    // 包含・環境・置換の検査漏れを捕まえる。準備を共有し、本番の差し込み口は増やさない
    // （設計書 07-03「Test design principles」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::{BindingMap, BytePos, Decimal, FileId, ModuleId};
    use crate::builtin_catalog::Capability;
    use crate::builtin_catalog::table::{equality_builtin, operator_builtin};
    use crate::builtin_catalog::{BuiltinId, lookup_builtin};
    use crate::types::builtin::RangeIndex;
    use crate::types::builtin::{find_builtin_effect, find_builtin_type};
    use crate::types::{AdtDef, AdtTable, ConstValue, CtorDef, FieldInfo, TraitDef, TypeSummary};

    const MAIN: BindingId = BindingId(0);
    const ID: BindingId = BindingId(1);
    const OPTION: BindingId = BindingId(10);
    const RECORD: BindingId = BindingId(11);
    const SHOW: BindingId = BindingId(20);
    const SUPER: BindingId = BindingId(21);
    const METHOD: BindingId = BindingId(22);
    const IMPL: NodeId = NodeId(30);
    const SUPER_IMPL: NodeId = NodeId(31);
    const OP: BindingId = BindingId(40);
    const CLAUSE: NodeId = NodeId(50);
    const DECL: BindingId = BindingId(60);
    const CONSTANT: BindingId = BindingId(70);

    fn span(n: u32) -> Span {
        Span {
            file: FileId(0),
            start: BytePos(n),
            end: BytePos(n + 1),
        }
    }
    fn int() -> Ty {
        builtin(BuiltinTypeId::INTEGER, vec![])
    }
    fn bool_ty() -> Ty {
        builtin(BuiltinTypeId::BOOLEAN, vec![])
    }
    fn list_ty(t: Ty) -> Ty {
        builtin(BuiltinTypeId::LIST, vec![t])
    }
    fn fn_ty(params: Vec<Ty>, ret: Ty, effects: EffectSet) -> Ty {
        Ty::Fn(Box::new(FnTy {
            param_names: (1..=params.len()).map(|i| format!("arg{i}")).collect(),
            params,
            ret,
            effects,
        }))
    }
    fn write() -> EffectSet {
        effect(EffectName::Builtin(
            find_builtin_effect(&["IO", "Console"], "Write").unwrap(),
            crate::types::builtin::RangeIndex::TOP,
        ))
    }
    fn effect(name: EffectName) -> EffectSet {
        let mut e = EffectSet::empty();
        e.insert_name(name);
        e
    }
    fn state() -> EffectSet {
        effect(EffectName::Builtin(
            BuiltinEffectId::STATE,
            crate::types::builtin::RangeIndex::TOP,
        ))
    }
    fn var(id: u32, ty: Ty) -> Var {
        Var {
            id: VarId(id),
            name: None,
            ty,
        }
    }
    fn val(kind: ValKind<Comp>, ty: Ty, pos: u32) -> CoreVal {
        Val {
            kind,
            ty,
            origin: span(pos),
        }
    }
    fn integer(pos: u32) -> CoreVal {
        val(ValKind::Const(Const::Int(1)), int(), pos)
    }
    fn boolean(pos: u32) -> CoreVal {
        val(ValKind::Const(Const::Bool(true)), bool_ty(), pos)
    }
    fn variable(id: u32, ty: Ty, pos: u32) -> CoreVal {
        val(ValKind::Var(VarId(id)), ty, pos)
    }
    fn comp(kind: CompKind, ty: Ty, eff: EffectSet, pos: u32) -> Comp {
        Comp {
            kind,
            ty,
            eff,
            origin: span(pos),
        }
    }
    fn ret(v: CoreVal) -> Comp {
        let ty = v.ty.clone();
        comp(CompKind::Return(v), ty, EffectSet::empty(), 100)
    }
    fn param(kind: ParamKind, constraint: Option<BuiltinConstraint>) -> TypeParamInfo {
        TypeParamInfo {
            name: "T".into(),
            kind,
            builtin: constraint,
        }
    }
    fn scheme(params: Vec<Ty>, ret: Ty, effects: EffectSet) -> Scheme {
        Scheme {
            no_fail: vec![],
            param_names: (1..=params.len()).map(|i| format!("arg{i}")).collect(),
            type_params: vec![],
            effect_params: vec![],
            class_constraints: vec![],
            params,
            ret,
            effects,
            wrote_io_all: false,
        }
    }
    fn definition(
        binding: BindingId,
        params: Vec<Var>,
        ret: Ty,
        eff: EffectSet,
        body: Comp,
    ) -> CoreDef {
        Def {
            param_names: (1..=params.len()).map(|i| format!("arg{i}")).collect(),
            binding,
            name: format!("f{}", binding.0),
            origin: DefOrigin::User,
            kind: DefKind::Fn,
            type_params: vec![],
            effect_params: vec![],
            dict_params: vec![],
            params,
            ret,
            eff,
            body,
            span: span(200 + binding.0),
            var_count: 100,
        }
    }
    fn add_def(p: &mut CoreProgram, d: CoreDef) {
        p.schemes.insert(
            d.binding,
            Scheme {
                no_fail: vec![],
                type_params: d
                    .type_params
                    .iter()
                    .map(|name| TypeParamInfo {
                        name: name.clone(),
                        kind: ParamKind::Value,
                        builtin: None,
                    })
                    .collect(),
                effect_params: d.effect_params.clone(),
                class_constraints: d.dict_params.iter().map(|d| d.constraint).collect(),
                ..scheme(
                    d.params.iter().map(|p| p.ty.clone()).collect(),
                    d.ret.clone(),
                    d.eff.clone(),
                )
            },
        );
        p.defs.push(d);
    }
    fn fixture() -> CoreProgram {
        let mut p = Program {
            defs: vec![],
            impls: vec![],
            consts: vec![],
            ops: vec![],
            issuer_effects: vec![],
            adts: AdtTable::default(),
            traits: BindingMap::new(),
            schemes: BindingMap::new(),
            range_signatures: BindingMap::new(),
            main: Some(MAIN),
            main_returns_result: false,
            body_count: 100,
        };
        p.adts.adts.insert(
            OPTION,
            AdtDef {
                extensible: false,
                binding: OPTION,
                name: "Option".into(),
                module: ModuleId(0),
                type_params: vec!["T".into()],
                ctors: vec![
                    CtorDef {
                        name: "None".into(),
                        binding: BindingId(12),
                        tag: 0,
                        fields: vec![],
                    },
                    CtorDef {
                        name: "Some".into(),
                        binding: BindingId(13),
                        tag: 1,
                        fields: vec![Ty::Param(0)],
                    },
                ],
                record: None,
                eq_summary: TypeSummary {
                    always: false,
                    depends_on: vec![0],
                },
                key_summary: TypeSummary {
                    always: false,
                    depends_on: vec![0],
                },
            },
        );
        p.adts.adts.insert(
            RECORD,
            AdtDef {
                extensible: false,
                binding: RECORD,
                name: "Record".into(),
                module: ModuleId(0),
                type_params: vec![],
                ctors: vec![CtorDef {
                    name: "Record".into(),
                    binding: BindingId(14),
                    tag: 0,
                    fields: vec![int()],
                }],
                record: Some(vec![FieldInfo {
                    name: "value".into(),
                    binding: BindingId(15),
                }]),
                eq_summary: TypeSummary::default(),
                key_summary: TypeSummary::default(),
            },
        );
        p
    }
    fn main_program(body: Comp, params: Vec<Var>, eff: EffectSet) -> CoreProgram {
        let mut p = fixture();
        add_def(&mut p, definition(MAIN, params, body.ty.clone(), eff, body));
        p
    }
    fn good(p: &CoreProgram) {
        assert_eq!(check_program(p), vec![]);
    }
    fn one(p: &CoreProgram, pos: u32, message: &str) {
        let errors = check_program(p);
        assert_eq!(errors.len(), 1, "{errors:#?}");
        assert_eq!(errors[0].origin, span(pos));
        assert!(errors[0].message.contains(message), "{errors:#?}");
        assert!(!errors[0].def.is_empty());
    }
    fn top(
        binding: BindingId,
        s: &Scheme,
        tys: Vec<TypeArg>,
        effects: Vec<EffectSet>,
        pos: u32,
    ) -> CoreVal {
        let ty = s.fn_ty().subst(&tys, &effects);
        val(
            ValKind::TopFn {
                def: binding,
                targs: TypeArgs { tys, effects },
                ranges: Vec::new(),
            },
            ty,
            pos,
        )
    }
    fn builtin_val(
        id: BuiltinId,
        s: &Scheme,
        tys: Vec<TypeArg>,
        decl: Option<BindingId>,
        pos: u32,
    ) -> CoreVal {
        let ty = s.fn_ty().subst(&tys, &[]);
        val(
            ValKind::Builtin {
                ranges: vec![],
                id,
                targs: TypeArgs {
                    tys,
                    effects: vec![],
                },
                info: BuiltinInfo {
                    class: Capability::Pure,
                    op: None,
                    decl,
                    intrinsic: None,
                },
            },
            ty,
            pos,
        )
    }
    fn app(func: CoreVal, args: Vec<CoreVal>, dicts: Vec<DictVal>, pos: u32) -> Comp {
        let Ty::Fn(f) = &func.ty else {
            panic!("fixture function required")
        };
        let (ty, eff) = (f.ret.clone(), f.effects.clone());
        comp(
            CompKind::App {
                func,
                dicts,
                args,
                exit_report: None,
            },
            ty,
            eff,
            pos,
        )
    }
    fn lambda(body: Comp, params: Vec<Var>, pos: u32) -> CoreVal {
        let ty = fn_ty(
            params.iter().map(|p| p.ty.clone()).collect(),
            body.ty.clone(),
            body.eff.clone(),
        );
        val(
            ValKind::Lambda(Box::new(Lambda {
                param_names: (1..=params.len()).map(|i| format!("arg{i}")).collect(),
                id: BodyId(0),
                params,
                body,
                span: span(pos),
            })),
            ty,
            pos,
        )
    }

    // 関門: 型のEqだけでは、検査器が同じ名前の添字を無視する退行を捕まえない。
    // 公開のcheck_programで受理と拒否を対にし、範囲変数・資源の非Topも同じ境界で断る。
    #[test]
    fn indexed_values_are_invariant_and_program_types_are_closed() {
        use crate::types::builtin::RangeIndex;
        use crate::types::scope::{PathPattern, Range};
        let indices = [
            RangeIndex::TOP,
            RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap())),
            RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap())),
        ];
        let ty = |id, ix| Ty::Con(TyCon::Builtin(id), vec![], ix);
        for a in &indices {
            for b in &indices {
                let input = ty(BuiltinTypeId::PATH_IN, a.clone());
                let output = ty(BuiltinTypeId::PATH_IN, b.clone());
                let p = main_program(
                    ret(variable(1, output, 1)),
                    vec![var(1, input)],
                    EffectSet::empty(),
                );
                assert_eq!(check_program(&p).is_empty(), a == b);
            }
        }
        let reader = find_builtin_type(&["IO", "File"], "Reader").unwrap();
        for t in [
            ty(BuiltinTypeId::PATH_IN, RangeIndex::var(0)),
            ty(BuiltinTypeId::IO_ERROR, indices[1].clone()),
            ty(reader, indices[1].clone()),
        ] {
            let p = main_program(
                ret(variable(1, t.clone(), 1)),
                vec![var(1, t)],
                EffectSet::empty(),
            );
            assert!(!check_program(&p).is_empty());
        }
    }

    // 関門: 原子に同じ未具体化の変数を両側へ残すと構造と被覆だけの照合は通る。
    // 公開の検査入口で確定プログラムへの漏れを拒否し、閉じた同名原子は受理する。
    #[test]
    fn program_effects_reject_uninstantiated_scope_variables() {
        use crate::types::builtin::RangeIndex;
        let read = crate::types::builtin::find_builtin_effect(&["IO", "File"], "Read").unwrap();
        for (index, valid) in [(RangeIndex::TOP, true), (RangeIndex::var(0), false)] {
            let effects = effect(EffectName::Builtin(read, index));
            let mut body = ret(integer(1));
            body.eff = effects.clone();
            let program = main_program(body, vec![], effects);
            assert_eq!(check_program(&program).is_empty(), valid);
        }
    }

    // 型の等号だけでは、Failの中で同じ不正な契約名を両側に持つ場合を見落とす。
    // 公開の検査入口で整形式の対を先に受理し、個数と重複だけを変えて拒否を確かめる。
    #[test]
    fn failure_types_require_well_formed_parameter_contracts() {
        for names in [vec!["first", "second"], vec!["first"], vec!["same", "same"]] {
            let inner = Ty::Fn(Box::new(FnTy {
                param_names: names.iter().map(|name| (*name).into()).collect(),
                params: vec![int(), int()],
                ret: int(),
                effects: EffectSet::empty(),
            }));
            let mut effects = EffectSet::empty();
            effects.insert_failure(inner);
            let ty = fn_ty(vec![], int(), effects);
            let p = main_program(
                ret(variable(1, ty.clone(), 1)),
                vec![var(1, ty)],
                EffectSet::empty(),
            );
            assert_eq!(check_program(&p).is_empty(), names == ["first", "second"]);
        }
    }

    #[test]
    fn polymorphic_values_applications_and_node_annotations() {
        let mut id = definition(
            ID,
            vec![var(0, Ty::Param(0))],
            Ty::Param(0),
            EffectSet::empty(),
            ret(variable(0, Ty::Param(0), 10)),
        );
        id.type_params.push("T".into());
        let mut p = fixture();
        add_def(&mut p, id);
        let s = p.schemes.get(ID).unwrap().clone();
        let body = app(
            top(ID, &s, vec![TypeArg::Ty(int())], vec![], 11),
            vec![integer(12)],
            vec![],
            13,
        );
        add_def(
            &mut p,
            definition(MAIN, vec![], int(), EffectSet::empty(), body),
        );
        good(&p);
        let mut broken = p.clone();
        let CompKind::App { args, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        args[0] = boolean(12);
        one(&broken, 12, "accepted");
        let mut broken = p.clone();
        let CompKind::App { func, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        func.ty = fn_ty(vec![int()], int(), write());
        broken.defs[1].body.eff = write();
        broken.defs[1].eff = write();
        broken.schemes.get(MAIN).unwrap();
        broken.schemes.insert(MAIN, scheme(vec![], int(), write()));
        one(&broken, 11, "expected");
        let mut broken = p.clone();
        let CompKind::App { func, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let ValKind::TopFn { targs, .. } = &mut func.kind else {
            panic!()
        };
        targs.effects.push(EffectSet::empty());
        one(&broken, 11, "effect arguments");
        let mut broken = p.clone();
        let CompKind::App { func, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let ValKind::TopFn { targs, .. } = &mut func.kind else {
            panic!()
        };
        targs.tys.push(TypeArg::Ty(bool_ty()));
        one(&broken, 11, "type arguments");
    }

    #[test]
    fn builtin_declarations_and_builtin_constraints() {
        let add = operator_builtin(OperatorKind::Add, BuiltinTypeId::INTEGER).unwrap();
        let s = builtin_scheme(add).unwrap();
        let p = main_program(
            app(
                builtin_val(add, &s, vec![], None, 10),
                vec![integer(11), integer(12)],
                vec![],
                13,
            ),
            vec![],
            EffectSet::empty(),
        );
        good(&p);
        let declared = lookup_builtin("Integer.toString").unwrap();
        let s = scheme(
            vec![int()],
            builtin(BuiltinTypeId::STRING, vec![]),
            EffectSet::empty(),
        );
        let mut p = main_program(
            app(
                builtin_val(declared, &s, vec![], Some(DECL), 20),
                vec![integer(21)],
                vec![],
                22,
            ),
            vec![],
            EffectSet::empty(),
        );
        p.schemes.insert(DECL, s);
        good(&p);
        let CompKind::App { func, .. } = &mut p.defs[0].body.kind else {
            panic!()
        };
        let ValKind::Builtin { info, .. } = &mut func.kind else {
            panic!()
        };
        info.decl = None;
        one(&p, 20, "missing builtin scheme");
        let eq = equality_builtin(false).unwrap();
        let s = builtin_scheme(eq).unwrap();
        let f = lambda(ret(integer(30)), vec![], 31);
        let p = main_program(
            app(
                builtin_val(eq, &s, vec![TypeArg::Ty(f.ty.clone())], None, 32),
                vec![f.clone(), f],
                vec![],
                33,
            ),
            vec![],
            EffectSet::empty(),
        );
        one(&p, 32, "Equality");
        let declared = lookup_builtin("List.sort").unwrap();
        let mut s = scheme(
            vec![list_ty(Ty::Param(0))],
            list_ty(Ty::Param(0)),
            EffectSet::empty(),
        );
        s.type_params
            .push(param(ParamKind::Value, Some(BuiltinConstraint::Ordered)));
        for (t, v, ok) in [(int(), integer(41), true), (bool_ty(), boolean(41), false)] {
            let items = val(ValKind::List(vec![v]), list_ty(t.clone()), 41);
            let mut p = main_program(
                app(
                    builtin_val(declared, &s, vec![TypeArg::Ty(t)], Some(DECL), 40),
                    vec![items],
                    vec![],
                    42,
                ),
                vec![],
                EffectSet::empty(),
            );
            p.schemes.insert(DECL, s.clone());
            if ok { good(&p) } else { one(&p, 40, "Ordered") }
        }
    }

    #[test]
    fn subsumption_only_widens_the_outer_function_effects() {
        let pure = fn_ty(vec![], int(), EffectSet::empty());
        let wide = fn_ty(vec![], int(), write());
        let f = lambda(ret(integer(10)), vec![], 11);
        let func = lambda(ret(integer(12)), vec![var(0, wide.clone())], 13);
        good(&main_program(
            app(func, vec![f.clone()], vec![], 14),
            vec![],
            EffectSet::empty(),
        ));
        let items = val(ValKind::List(vec![f.clone()]), list_ty(wide.clone()), 15);
        good(&main_program(
            ret(items.clone()),
            vec![],
            EffectSet::empty(),
        ));
        let nested = val(
            ValKind::List(vec![val(ValKind::List(vec![f]), list_ty(pure), 16)]),
            list_ty(list_ty(wide)),
            17,
        );
        one(
            &main_program(ret(nested), vec![], EffectSet::empty()),
            16,
            "accepted",
        );
        let body = comp(
            CompKind::Let {
                var: var(0, items.ty.clone()),
                bound: Box::new(ret(items)),
                body: Box::new(ret(integer(18))),
            },
            int(),
            EffectSet::empty(),
            19,
        );
        good(&main_program(body, vec![], EffectSet::empty()));
    }

    #[test]
    fn effect_contracts_and_escape_boundaries() {
        let f = variable(0, fn_ty(vec![], int(), write()), 10);
        let call = app(f, vec![], vec![], 11);
        let p = main_program(call, vec![var(0, fn_ty(vec![], int(), write()))], write());
        good(&p);
        let mut broken = p.clone();
        broken.defs[0].eff = EffectSet::empty();
        broken.schemes.insert(
            MAIN,
            scheme(
                vec![fn_ty(vec![], int(), write())],
                int(),
                EffectSet::empty(),
            ),
        );
        one(&broken, 11, "effects");
        let escape = comp(
            CompKind::Escape(integer(20)),
            bool_ty(),
            EffectSet::empty(),
            21,
        );
        let body = comp(
            CompKind::Let {
                var: var(1, bool_ty()),
                bound: Box::new(escape),
                body: Box::new(ret(integer(22))),
            },
            int(),
            EffectSet::empty(),
            23,
        );
        let p = main_program(body, vec![], EffectSet::empty());
        good(&p);
        let mut broken = p.clone();
        let CompKind::Let { bound, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        bound.kind = CompKind::Escape(boolean(20));
        one(&broken, 20, "accepted");
        let body = comp(
            CompKind::Lazy {
                id: BodyId(0),
                body: Box::new(comp(
                    CompKind::Escape(integer(30)),
                    int(),
                    EffectSet::empty(),
                    31,
                )),
            },
            builtin(BuiltinTypeId::LAZY, vec![int()]),
            EffectSet::empty(),
            32,
        );
        one(
            &main_program(body, vec![], EffectSet::empty()),
            30,
            "boundary",
        );
    }

    #[test]
    fn lazy_purity_and_resource_release_effects() {
        let body = comp(
            CompKind::Lazy {
                id: BodyId(0),
                body: Box::new(ret(integer(10))),
            },
            builtin(BuiltinTypeId::LAZY, vec![int()]),
            EffectSet::empty(),
            11,
        );
        good(&main_program(body, vec![], EffectSet::empty()));
        let body = comp(
            CompKind::Lazy {
                id: BodyId(0),
                body: Box::new(app(
                    variable(0, fn_ty(vec![], int(), write()), 12),
                    vec![],
                    vec![],
                    13,
                )),
            },
            builtin(BuiltinTypeId::LAZY, vec![int()]),
            EffectSet::empty(),
            14,
        );
        one(
            &main_program(
                body,
                vec![var(0, fn_ty(vec![], int(), write()))],
                EffectSet::empty(),
            ),
            13,
            "effects",
        );
        let resource = builtin(
            find_builtin_type(&["IO", "File"], "Reader").unwrap(),
            vec![],
        );
        let body = comp(
            CompKind::Use {
                resource: variable(0, resource.clone(), 20),
                body: Box::new(ret(integer(21))),
            },
            int(),
            state(),
            22,
        );
        let p = main_program(body, vec![var(0, resource)], state());
        good(&p);
        let mut broken = p.clone();
        let CompKind::Use { resource, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        *resource = integer(20);
        one(&broken, 20, "resource");
        let mut broken = p;
        broken.defs[0].body.eff = EffectSet::empty();
        one(&broken, 22, "effects");
    }

    #[test]
    fn lambda_effect_annotation_may_include_more_than_its_body() {
        let mut val = lambda(ret(integer(10)), vec![], 11);
        val.ty = fn_ty(vec![], int(), write());
        good(&main_program(ret(val), vec![], EffectSet::empty()));

        let mut val = lambda(
            app(
                variable(0, fn_ty(vec![], int(), write()), 12),
                vec![],
                vec![],
                13,
            ),
            vec![],
            14,
        );
        val.ty = fn_ty(vec![], int(), EffectSet::empty());
        let p = main_program(
            ret(val),
            vec![var(0, fn_ty(vec![], int(), write()))],
            EffectSet::empty(),
        );
        assert!(
            check_program(&p)
                .iter()
                .any(|e| e.message.contains("effects"))
        );
    }

    fn op_program(polymorphic: bool, constraint: Option<BuiltinConstraint>) -> CoreProgram {
        let mut p = fixture();
        let ty = if polymorphic { Ty::Param(0) } else { int() };
        let mut s = scheme(
            vec![ty.clone()],
            ty,
            effect(EffectName::User(
                BindingId(42),
                crate::types::builtin::RangeIndex::TOP,
            )),
        );
        if polymorphic {
            s.type_params.push(param(ParamKind::Value, constraint));
        }
        p.schemes.insert(OP, s);
        p.ops.push(OpDef {
            failure: false,
            param_names: (1..=1).map(|i| format!("arg{i}")).collect(),
            binding: OP,
            effect: EffectName::User(BindingId(42), crate::types::builtin::RangeIndex::TOP),
            name: "Log.echo".into(),
            arity: 1,
            builtin: None,
        });
        p
    }
    fn handled_program(polymorphic: bool) -> CoreProgram {
        let mut p = op_program(polymorphic, Some(BuiltinConstraint::Equality));
        let s = p.schemes.get(OP).unwrap();
        let ts = if polymorphic {
            vec![TypeArg::Ty(int())]
        } else {
            vec![]
        };
        let op = val(
            ValKind::Op {
                op: OP,
                targs: TypeArgs {
                    tys: ts.clone(),
                    effects: vec![],
                },
                ranges: vec![],
            },
            s.fn_ty().subst(&ts, &[]),
            10,
        );
        let body = app(op, vec![integer(11)], vec![], 12);
        let arg = if polymorphic {
            Ty::Rigid {
                clause: CLAUSE,
                index: 0,
            }
        } else {
            int()
        };
        let resume = comp(
            CompKind::Resume {
                cont: VarId(2),
                value: variable(1, arg.clone(), 13),
            },
            int(),
            EffectSet::empty(),
            14,
        );
        let clause = Clause {
            failure_type: None,
            id: BodyId(1),
            node: CLAUSE,
            op: OP,
            dict_params: vec![],
            nranges: 0,
            params: vec![var(1, arg.clone())],
            cont: ContVar { id: VarId(2), arg },
            tail_resumptive: true,
            body: resume,
            span: span(15),
        };
        let handle = Handle {
            id: BodyId(2),
            body,
            clauses: vec![clause],
            handled: effect(EffectName::User(
                BindingId(42),
                crate::types::builtin::RangeIndex::TOP,
            )),
        };
        add_def(
            &mut p,
            definition(
                MAIN,
                vec![],
                int(),
                EffectSet::empty(),
                comp(
                    CompKind::Handle(Box::new(handle)),
                    int(),
                    EffectSet::empty(),
                    16,
                ),
            ),
        );
        p
    }
    fn handler(p: &mut CoreProgram) -> &mut Handle<Comp> {
        let CompKind::Handle(h) = &mut p.defs[0].body.kind else {
            panic!()
        };
        h
    }

    #[test]
    fn operation_clause_dictionary_count_order_type_and_scope_are_checked() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, p) = desugar_files(
            &[(
                "main.bnt",
                r#"
import Benitoite.Trait
effect Render
 function render[T: Trait.Show & Trait.Order](value: T) -> String
end effect
function inspect() -> String
 return handle render(42) with
 case render(value) -> resume(Trait.Show.show(value))
 end handle
end function
"#,
            )],
            false,
        );
        good(&p);
        fn clause(p: &mut CoreProgram) -> &mut Clause<Comp> {
            let body = &mut p
                .defs
                .iter_mut()
                .find(|d| d.name.ends_with("inspect"))
                .unwrap()
                .body;
            let CompKind::Handle(h) = &mut body.kind else {
                panic!("expected handle")
            };
            &mut h.clauses[0]
        }
        for mutation in 0..6 {
            let mut broken = p.clone();
            let c = clause(&mut broken);
            match mutation {
                0 => {
                    c.dict_params.pop();
                }
                1 => c.dict_params.push(c.dict_params[0].clone()),
                2 => c.dict_params.swap(0, 1),
                3 => c.dict_params[0].constraint.param = 10,
                4 => c.node = NodeId(u32::MAX),
                5 => c.dict_params[1].var = c.dict_params[0].var,
                _ => unreachable!(),
            }
            assert!(!check_program(&broken).is_empty(), "mutation {mutation}");
        }
    }

    // 関門: 表層の診断を経由せず、固定 E と非再開性の改変を独立に拒否する。
    // golden の正例だけでは型付き表から IR を壊す退行を捕まえられない。
    #[test]
    fn failure_clause_error_type_kind_and_unavailable_continuation_are_checked() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, p) = desugar_files(
            &[(
                "main.bnt",
                r#"
import Benitoite.Unofficial.Failure
function inspect() -> Integer
 return handle Failure.raise(error: "error") with
 case Failure.raise(error) -> String.characterCount(error)
 end handle
end function
"#,
            )],
            false,
        );
        good(&p);
        fn clause(p: &mut CoreProgram) -> &mut Clause<Comp> {
            let body = &mut p
                .defs
                .iter_mut()
                .find(|d| d.name.ends_with("inspect"))
                .unwrap()
                .body;
            let CompKind::Handle(h) = &mut body.kind else {
                panic!("expected handle");
            };
            &mut h.clauses[0]
        }
        for mutation in 0..4 {
            let mut broken = p.clone();
            let c = clause(&mut broken);
            match mutation {
                0 => c.failure_type = None,
                1 => c.failure_type = Some(int()),
                2 => {
                    c.body.kind = CompKind::Resume {
                        cont: c.cont.id,
                        value: integer(13),
                    }
                }
                3 => {
                    c.failure_type = Some(Ty::Rigid {
                        clause: c.node,
                        index: 0,
                    })
                }
                _ => unreachable!(),
            }
            assert!(!check_program(&broken).is_empty(), "mutation {mutation}");
        }
    }

    // 節が束縛する範囲の個数を落とした IR を、独立した検査器が拒否する。
    // 節の範囲の変数は、節のノードと束縛の個数の内側でだけ使える。
    #[test]
    fn clause_range_variables_outside_their_binding_count_are_rejected() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, mut p) = desugar_files(
            &[(
                "main.bnt",
                "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Scope.PathIn[R]\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    bind q <- fetch(path: p)\n    ()\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: path)\n      resume(path)\n  end handle\nend function\n",
            )],
            false,
        );
        let def = p
            .defs
            .iter_mut()
            .find(|def| def.name == "handled")
            .unwrap_or_else(|| panic!("missing handled"));
        let CompKind::Handle(handle) = &mut def.body.kind else {
            panic!("expected handle")
        };
        handle.clauses[0].nranges = 0;
        let errors = check_program(&p);
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("outside its binding clause")),
            "{errors:#?}"
        );
    }

    // 節の外の計算の効果に節の範囲の変数の原子が現れたら、独立検査で拒否する。
    // 節の本体の効果は handle の式の効果へ Top に丸めて流れる（脱糖）。
    #[test]
    fn clause_range_atom_in_computation_effect_outside_the_clause_is_rejected() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, mut p) = desugar_files(
            &[(
                "main.bnt",
                "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\nend function\n",
            )],
            false,
        );
        good(&p);
        let def = p
            .defs
            .iter_mut()
            .find(|def| def.name == "handled")
            .unwrap_or_else(|| panic!("missing handled"));
        let CompKind::Handle(handle) = &def.body.kind else {
            panic!("expected handle")
        };
        let clause = handle.clauses[0].node;
        let def = p
            .defs
            .iter_mut()
            .find(|def| def.name == "handled")
            .unwrap_or_else(|| panic!("missing handled"));
        def.body.eff.names = vec![EffectName::Builtin(
            BuiltinEffectId::FILE_READ,
            crate::types::builtin::RangeIndex::clause_var(
                clause,
                0,
                crate::types::scope::Kind::Path,
            ),
        )];
        let errors = check_program(&p);
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("outside its binding clause")),
            "{errors:#?}"
        );
    }

    // 脱糖が本体の残りの効果を handle から落としても独立検査で拒否する。
    #[test]
    fn failure_handle_preserves_the_remaining_body_effects() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, mut p) = desugar_files(
            &[(
                "main.bnt",
                r#"
import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.Console
function inspect() -> Integer uses Console.Write
 return handle
 Console.writeLine("body")
 Failure.raise(error: "error")
 with
 case Failure.raise(error) -> String.characterCount(error)
 end handle
end function
"#,
            )],
            false,
        );
        good(&p);
        let body = &mut p
            .defs
            .iter_mut()
            .find(|d| d.name.ends_with("inspect"))
            .unwrap()
            .body;
        assert!(matches!(body.kind, CompKind::Handle(_)));
        assert!(!body.eff.names.is_empty());
        body.eff.names.clear();
        assert!(!check_program(&p).is_empty());
    }

    #[test]
    fn operation_application_uses_its_declaration() {
        let mut p = op_program(false, None);
        let s = p.schemes.get(OP).unwrap().clone();
        let body = app(
            val(
                ValKind::Op {
                    op: OP,
                    targs: TypeArgs::default(),
                    ranges: vec![],
                },
                s.fn_ty(),
                10,
            ),
            vec![integer(11)],
            vec![],
            12,
        );
        add_def(&mut p, definition(MAIN, vec![], int(), s.effects, body));
        good(&p);
        let CompKind::App { args, .. } = &mut p.defs[0].body.kind else {
            panic!()
        };
        args[0] = boolean(11);
        one(&p, 11, "accepted");
    }

    // 関門: 表層の仮署名だけでは通れない IR の節の非Top具体化を独立に守る。
    // C-Eff で狭い保護本体を与え、節の型の不一致と結果の範囲変数を検査する。
    #[test]
    fn scoped_clause_signature_uses_protected_body_and_rejects_wrong_index() {
        use crate::types::builtin::RangeIndex;
        use crate::types::scope::{Kind, PathPattern, Range};
        use crate::types::signature::{IoShape, RangeAdmission, RangeSignature};
        let narrow = Range::Path(PathPattern::parse("/data/a").unwrap());
        let read = |range| EffectName::Builtin(BuiltinEffectId::FILE_READ, range);
        let path = |range| Ty::Con(TyCon::Builtin(BuiltinTypeId::PATH_IN), vec![], range);
        let mut program = handled_program(false);
        // 保護本体の効果から一つの閉じた範囲を選ぶ経路は、組み込みの操作だけが使う。
        // 利用者の操作は節の束縛の個数と宣言を照合する（下の節の範囲の検査）。
        program.ops[0].builtin = Some(
            crate::builtin_catalog::lookup_builtin("Benitoite.IO.File.readTextIn")
                .unwrap_or_else(|| panic!("missing the builtin operation")),
        );
        program.schemes.insert(
            OP,
            scheme(
                vec![path(RangeIndex::var(0))],
                int(),
                effect(read(RangeIndex::var(0))),
            ),
        );
        program.range_signatures.insert(
            OP,
            RangeSignature {
                kinds: vec![Kind::Path],
                admission: RangeAdmission::Any,
                shape: IoShape::Single {
                    kind: Kind::Path,
                    position: 0,
                },
            },
        );
        program.ops[0].effect = read(RangeIndex::TOP);
        let handle = handler(&mut program);
        handle.body = comp(
            CompKind::Return(integer(10)),
            int(),
            effect(read(RangeIndex::fixed(narrow.clone()))),
            12,
        );
        handle.handled = effect(read(RangeIndex::TOP));
        handle
            .handled
            .insert_name(read(RangeIndex::fixed(narrow.clone())));
        handle.clauses[0].params[0].ty = path(RangeIndex::fixed(narrow));
        handle.clauses[0].cont.arg = int();
        handle.clauses[0].body = comp(
            CompKind::Resume {
                cont: VarId(2),
                value: integer(13),
            },
            int(),
            EffectSet::empty(),
            14,
        );
        good(&program);
        let mut broken = program.clone();
        handler(&mut broken).clauses[0].params[0].ty = path(RangeIndex::TOP);
        assert!(
            check_program(&broken)
                .iter()
                .any(|error| error.message.contains("expected "))
        );
        let mut broken = program;
        let mut scheme = broken.schemes.get(OP).unwrap().clone();
        scheme.ret = path(RangeIndex::var(0));
        broken.schemes.insert(OP, scheme);
        // 利用者の操作の結果型は、操作自身の範囲パラメータを含んでよい
        // （設計書 02-05「Representation of types and effects」）。節の継続の型が
        // 具体化した結果型と一致しないことを独立に拒否する。
        assert!(
            check_program(&broken)
                .iter()
                .any(|error| error.message.contains("expected "))
        );
    }

    #[test]
    fn handlers_resume_and_rigid_clause_parameters() {
        for poly in [false, true] {
            good(&handled_program(poly));
        }
        let p = handled_program(false);
        let mut broken = p.clone();
        handler(&mut broken).clauses[0].body = ret(boolean(13));
        one(&broken, 100, "accepted");
        let mut broken = p.clone();
        handler(&mut broken).clauses[0].body.kind = CompKind::Resume {
            cont: VarId(2),
            value: boolean(13),
        };
        one(&broken, 13, "accepted");
        let mut broken = p.clone();
        handler(&mut broken).handled = EffectSet::empty();
        // 本体は εM ⊆ ε ∪ handled を満たすよう、ハンドラの許可する ε を広げる。
        broken.defs[0].body.eff = effect(EffectName::User(
            BindingId(42),
            crate::types::builtin::RangeIndex::TOP,
        ));
        broken.defs[0].eff = broken.defs[0].body.eff.clone();
        handler(&mut broken).clauses[0].body.eff = broken.defs[0].eff.clone();
        broken
            .schemes
            .insert(MAIN, scheme(vec![], int(), broken.defs[0].eff.clone()));
        one(&broken, 16, "handled effects");
        let p = handled_program(true);
        let mut broken = p.clone();
        handler(&mut broken).clauses[0].cont.arg = int();
        handler(&mut broken).clauses[0].body.kind = CompKind::Resume {
            cont: VarId(2),
            value: integer(13),
        };
        one(&broken, 15, "expected");
        let mut broken = p;
        handler(&mut broken).clauses[0].params[0].ty = Ty::Rigid {
            clause: NodeId(999),
            index: 0,
        };
        handler(&mut broken).clauses[0].body = ret(integer(13));
        one(&broken, 15, "expected");
    }

    #[test]
    fn continuations_are_hidden_by_lambda_and_lazy_but_visible_in_nested_handlers() {
        let p = handled_program(false);
        for lazy_body in [false, true] {
            let mut broken = p.clone();
            let resume = handler(&mut broken).clauses[0].body.clone();
            let hidden = if lazy_body {
                comp(
                    CompKind::Lazy {
                        id: BodyId(8),
                        body: Box::new(resume),
                    },
                    builtin(BuiltinTypeId::LAZY, vec![int()]),
                    EffectSet::empty(),
                    20,
                )
            } else {
                ret(lambda(resume, vec![], 20))
            };
            handler(&mut broken).clauses[0].body = comp(
                CompKind::Let {
                    var: var(5, hidden.ty.clone()),
                    bound: Box::new(hidden),
                    body: Box::new(ret(integer(21))),
                },
                int(),
                EffectSet::empty(),
                22,
            );
            one(&broken, 14, "not visible");
        }
        let mut p = p;
        let outer_resume = handler(&mut p).clauses[0].body.clone();
        let nested = Handle {
            id: BodyId(8),
            body: outer_resume.clone(),
            clauses: vec![Clause {
                failure_type: None,
                id: BodyId(9),
                node: NodeId(51),
                op: OP,
                dict_params: vec![],
                nranges: 0,
                params: vec![var(6, int())],
                cont: ContVar {
                    id: VarId(7),
                    arg: int(),
                },
                tail_resumptive: true,
                body: outer_resume,
                span: span(24),
            }],
            handled: effect(EffectName::User(
                BindingId(42),
                crate::types::builtin::RangeIndex::TOP,
            )),
        };
        handler(&mut p).clauses[0].body = comp(
            CompKind::Handle(Box::new(nested)),
            int(),
            EffectSet::empty(),
            25,
        );
        good(&p);
    }

    #[test]
    fn rigid_parameters_use_the_operation_builtin_constraints() {
        let mut p = handled_program(true);
        let rigid = Ty::Rigid {
            clause: CLAUSE,
            index: 0,
        };
        let eq = equality_builtin(false).unwrap();
        let s = builtin_scheme(eq).unwrap();
        let equal = app(
            builtin_val(eq, &s, vec![TypeArg::Ty(rigid.clone())], None, 20),
            vec![variable(1, rigid.clone(), 21), variable(1, rigid, 22)],
            vec![],
            23,
        );
        let resume = handler(&mut p).clauses[0].body.clone();
        handler(&mut p).clauses[0].body = comp(
            CompKind::Let {
                var: var(4, bool_ty()),
                bound: Box::new(equal),
                body: Box::new(resume),
            },
            int(),
            EffectSet::empty(),
            24,
        );
        good(&p);
        p.schemes.insert(
            OP,
            Scheme {
                no_fail: vec![],
                type_params: vec![param(ParamKind::Value, None)],
                ..p.schemes.get(OP).unwrap().clone()
            },
        );
        one(&p, 20, "Equality");
    }

    fn dict(kind: DictKind, class: BindingId, arg: TypeArg, pos: u32) -> DictVal {
        DictVal {
            kind,
            class,
            arg,
            origin: span(pos),
        }
    }
    fn concrete_dict(pos: u32) -> DictVal {
        dict(
            DictKind::Impl {
                impl_decl: SUPER_IMPL,
                tys: vec![],
                args: vec![],
                ranges: vec![],
            },
            SUPER,
            TypeArg::Ty(int()),
            pos,
        )
    }
    fn dictionary_program() -> CoreProgram {
        let mut p = fixture();
        p.traits.insert(
            SUPER,
            TraitDef {
                binding: SUPER,
                name: "Super".into(),
                module: ModuleId(0),
                param_kind: ParamKind::Value,
                supers: vec![],
                methods: vec![BindingId(24)],
            },
        );
        p.traits.insert(
            SHOW,
            TraitDef {
                binding: SHOW,
                name: "Show".into(),
                module: ModuleId(0),
                param_kind: ParamKind::Value,
                supers: vec![SUPER],
                methods: vec![METHOD],
            },
        );
        // Show の対象は 0 番、メソッド自身の U は 1 番。実装では β の後に U が来る。
        let mut method_scheme = scheme(
            vec![Ty::Param(0), Ty::Param(1)],
            Ty::Param(1),
            EffectSet::empty(),
        );
        method_scheme.type_params =
            vec![param(ParamKind::Value, None), param(ParamKind::Value, None)];
        method_scheme.class_constraints = vec![
            ClassConstraint {
                param: 0,
                class: SHOW,
            },
            ClassConstraint {
                param: 1,
                class: SUPER,
            },
        ];
        p.schemes.insert(METHOD, method_scheme);
        let constraint = ClassConstraint {
            param: 0,
            class: SUPER,
        };
        let own = ClassConstraint {
            param: 1,
            class: SUPER,
        };
        let target = Ty::Con(
            TyCon::Adt(OPTION),
            vec![Ty::Param(0)],
            crate::types::builtin::RangeIndex::TOP,
        );
        let helper_body = ret(variable(0, Ty::Param(0), 10));
        let mut helper = definition(
            ID,
            vec![var(0, Ty::Param(0))],
            Ty::Param(0),
            EffectSet::empty(),
            helper_body,
        );
        helper.type_params = vec!["T".into()];
        helper.dict_params = vec![DictParam {
            var: VarId(1),
            constraint,
        }];
        add_def(&mut p, helper);
        let helper_scheme = p.schemes.get(ID).unwrap();
        let bound = app(
            top(
                ID,
                helper_scheme,
                vec![TypeArg::Ty(Ty::Param(1))],
                vec![],
                11,
            ),
            vec![variable(1, Ty::Param(1), 12)],
            vec![dict(
                DictKind::Param(VarId(3)),
                SUPER,
                TypeArg::Ty(Ty::Param(1)),
                13,
            )],
            14,
        );
        let own_impl_dict = dict(DictKind::ImplParam(0), SUPER, TypeArg::Ty(Ty::Param(0)), 15);
        let bound_impl = app(
            top(
                ID,
                helper_scheme,
                vec![TypeArg::Ty(Ty::Param(0))],
                vec![],
                16,
            ),
            vec![variable(2, Ty::Param(0), 17)],
            vec![own_impl_dict],
            18,
        );
        let method_body = comp(
            CompKind::Let {
                var: var(4, Ty::Param(0)),
                bound: Box::new(bound_impl),
                body: Box::new(bound),
            },
            Ty::Param(1),
            EffectSet::empty(),
            19,
        );
        let mut method = definition(
            BindingId(23),
            vec![var(0, target.clone()), var(1, Ty::Param(1))],
            Ty::Param(1),
            EffectSet::empty(),
            method_body,
        );
        // Option のパターンで実装の β の値を取り出し、ImplParam で制約を渡す。
        let extract = comp(
            CompKind::Match {
                scrutinee: variable(0, target.clone(), 20),
                rows: vec![MatchRow {
                    pattern: CorePat::Ctor {
                        adt: OPTION,
                        tag: 1,
                        args: vec![CorePat::Var(VarId(2))],
                    },
                    arm: 0,
                }],
                arms: vec![MatchArm {
                    vars: vec![var(2, Ty::Param(0))],
                    guard: None,
                    body: method.body,
                }],
            },
            Ty::Param(1),
            EffectSet::empty(),
            21,
        );
        method.body = extract;
        method.type_params = vec!["T".into(), "U".into()];
        method.dict_params = vec![DictParam {
            var: VarId(3),
            constraint: own,
        }];
        method.kind = DefKind::Method {
            impl_decl: IMPL,
            index: 0,
        };
        p.schemes.insert(
            method.binding,
            Scheme {
                no_fail: vec![],
                type_params: vec![param(ParamKind::Value, None), param(ParamKind::Value, None)],
                class_constraints: vec![constraint, own],
                ..scheme(
                    method.params.iter().map(|v| v.ty.clone()).collect(),
                    method.ret.clone(),
                    method.eff.clone(),
                )
            },
        );
        let mut super_scheme = scheme(vec![Ty::Param(0)], Ty::Param(0), EffectSet::empty());
        super_scheme.type_params = vec![param(ParamKind::Value, None)];
        super_scheme.class_constraints = vec![ClassConstraint {
            param: 0,
            class: SUPER,
        }];
        p.schemes.insert(BindingId(24), super_scheme);
        let mut super_int = definition(
            BindingId(25),
            vec![var(0, int())],
            int(),
            EffectSet::empty(),
            ret(variable(0, int(), 40)),
        );
        super_int.kind = DefKind::Method {
            impl_decl: SUPER_IMPL,
            index: 0,
        };
        p.schemes.insert(
            super_int.binding,
            scheme(vec![int()], int(), EffectSet::empty()),
        );
        let mut super_option = definition(
            BindingId(26),
            vec![var(
                0,
                Ty::Con(
                    TyCon::Adt(OPTION),
                    vec![Ty::Param(0)],
                    crate::types::builtin::RangeIndex::TOP,
                ),
            )],
            Ty::Con(
                TyCon::Adt(OPTION),
                vec![Ty::Param(0)],
                crate::types::builtin::RangeIndex::TOP,
            ),
            EffectSet::empty(),
            ret(variable(
                0,
                Ty::Con(
                    TyCon::Adt(OPTION),
                    vec![Ty::Param(0)],
                    crate::types::builtin::RangeIndex::TOP,
                ),
                41,
            )),
        );
        super_option.type_params = vec!["T".into()];
        super_option.kind = DefKind::Method {
            impl_decl: NodeId(32),
            index: 0,
        };
        p.schemes.insert(
            super_option.binding,
            Scheme {
                no_fail: vec![],
                type_params: vec![param(ParamKind::Value, None)],
                class_constraints: vec![constraint],
                ..scheme(
                    super_option.params.iter().map(|v| v.ty.clone()).collect(),
                    super_option.ret.clone(),
                    EffectSet::empty(),
                )
            },
        );
        let generic_super = NodeId(32);
        p.impls.push(ImplDef {
            impl_decl: SUPER_IMPL,
            class: SUPER,
            name: "Super[Integer]".into(),
            origin: DefOrigin::User,
            type_params: vec![],
            target: TypeArg::Ty(int()),
            dict_params: vec![],
            ranges: vec![],
            supers: vec![],
            methods: vec![super_int],
            span: span(201),
        });
        p.impls.push(ImplDef {
            impl_decl: generic_super,
            class: SUPER,
            name: "Super[Option[T]]".into(),
            origin: DefOrigin::User,
            type_params: vec!["T".into()],
            target: TypeArg::Ty(target.clone()),
            dict_params: vec![constraint],
            ranges: vec![],
            supers: vec![],
            methods: vec![super_option],
            span: span(202),
        });
        p.impls.push(ImplDef {
            impl_decl: IMPL,
            class: SHOW,
            name: "Show[Option[T]]".into(),
            origin: DefOrigin::User,
            type_params: vec!["T".into()],
            target: TypeArg::Ty(target),
            dict_params: vec![constraint],
            ranges: vec![],
            supers: vec![dict(
                DictKind::Impl {
                    impl_decl: generic_super,
                    tys: vec![TypeArg::Ty(Ty::Param(0))],
                    args: vec![dict(
                        DictKind::ImplParam(0),
                        SUPER,
                        TypeArg::Ty(Ty::Param(0)),
                        22,
                    )],
                    ranges: vec![],
                },
                SUPER,
                TypeArg::Ty(Ty::Con(
                    TyCon::Adt(OPTION),
                    vec![Ty::Param(0)],
                    crate::types::builtin::RangeIndex::TOP,
                )),
                23,
            )],
            methods: vec![method],
            span: span(203),
        });
        let target = Ty::Con(
            TyCon::Adt(OPTION),
            vec![int()],
            crate::types::builtin::RangeIndex::TOP,
        );
        let show = dict(
            DictKind::Impl {
                impl_decl: IMPL,
                tys: vec![TypeArg::Ty(int())],
                args: vec![concrete_dict(24)],
                ranges: vec![],
            },
            SHOW,
            TypeArg::Ty(target.clone()),
            25,
        );
        let option = val(
            ValKind::Ctor {
                adt: OPTION,
                tag: 1,
                tys: vec![int()],
                args: vec![integer(26)],
            },
            target.clone(),
            27,
        );
        let method_call = comp(
            CompKind::Method(Box::new(MethodCall {
                dict: show.clone(),
                method: 0,
                targs: TypeArgs {
                    tys: vec![TypeArg::Ty(int())],
                    effects: vec![],
                },
                ranges: vec![],
                dicts: vec![concrete_dict(28)],
                args: vec![option.clone(), integer(29)],
            })),
            int(),
            EffectSet::empty(),
            30,
        );
        let body = comp(
            CompKind::Let {
                var: var(0, int()),
                bound: Box::new(method_call),
                body: Box::new(app(
                    top(
                        ID,
                        p.schemes.get(ID).unwrap(),
                        vec![TypeArg::Ty(target.clone())],
                        vec![],
                        31,
                    ),
                    vec![option],
                    vec![dict(
                        DictKind::Super {
                            of: Box::new(show),
                            index: 0,
                        },
                        SUPER,
                        TypeArg::Ty(target),
                        32,
                    )],
                    33,
                )),
            },
            Ty::Con(
                TyCon::Adt(OPTION),
                vec![int()],
                crate::types::builtin::RangeIndex::TOP,
            ),
            EffectSet::empty(),
            34,
        );
        add_def(
            &mut p,
            definition(MAIN, vec![], body.ty.clone(), EffectSet::empty(), body),
        );
        p
    }

    #[test]
    fn dictionary_types_supertraits_scope_and_method_contracts() {
        let p = dictionary_program();
        good(&p);
        let mut broken = p.clone();
        let CompKind::Let { bound, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let CompKind::Method(call) = &mut bound.kind else {
            panic!()
        };
        call.dicts[0] = dict(
            DictKind::Impl {
                impl_decl: IMPL,
                tys: vec![TypeArg::Ty(int())],
                args: vec![concrete_dict(24)],
                ranges: vec![],
            },
            SHOW,
            TypeArg::Ty(Ty::Con(
                TyCon::Adt(OPTION),
                vec![int()],
                crate::types::builtin::RangeIndex::TOP,
            )),
            28,
        );
        one(&broken, 28, "Dict");
        let mut broken = p.clone();
        let CompKind::Let { body, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let CompKind::App { dicts, .. } = &mut body.kind else {
            panic!()
        };
        let DictKind::Super { index, .. } = &mut dicts[0].kind else {
            panic!()
        };
        *index = 99;
        one(&broken, 32, "index");
        let mut broken = p.clone();
        let CompKind::Let { bound, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let CompKind::Method(call) = &mut bound.kind else {
            panic!()
        };
        call.dicts[0].kind = DictKind::ImplParam(0);
        one(&broken, 28, "scope");
        let mut broken = p.clone();
        let CompKind::Let { body, .. } = &mut broken.defs[1].body.kind else {
            panic!()
        };
        let CompKind::App { func, .. } = &mut body.kind else {
            panic!()
        };
        let ty = Ty::Con(
            TyCon::Adt(OPTION),
            vec![int()],
            crate::types::builtin::RangeIndex::TOP,
        );
        *func = lambda(ret(variable(10, ty.clone(), 35)), vec![var(10, ty)], 31);
        one(&broken, 33, "dictionary arguments");
        let mut broken = p.clone();
        let method = &mut broken.impls[2].methods[0];
        method.eff = write();
        let binding = method.binding;
        let mut s = broken.schemes.get(binding).unwrap().clone();
        s.effects = write();
        broken.schemes.insert(binding, s);
        one(&broken, 223, "trait contract");
        let mut broken = p;
        let method = &mut broken.impls[2].methods[0];
        method.ret = bool_ty();
        method.body = ret(boolean(50));
        let binding = method.binding;
        let mut s = broken.schemes.get(binding).unwrap().clone();
        s.ret = bool_ty();
        broken.schemes.insert(binding, s);
        one(&broken, 223, "trait contract");
    }

    #[test]
    fn higher_kinded_dictionaries_substitute_constructor_heads() {
        let class = BindingId(80);
        let method_id = BindingId(81);
        let method_binding = BindingId(82);
        let mut p = fixture();
        p.traits.insert(
            class,
            TraitDef {
                binding: class,
                name: "Functor".into(),
                module: ModuleId(0),
                param_kind: ParamKind::Ctor { arity: 1 },
                supers: vec![],
                methods: vec![method_id],
            },
        );
        let mut s = scheme(
            vec![Ty::App(0, vec![Ty::Param(1)])],
            Ty::App(0, vec![Ty::Param(1)]),
            EffectSet::empty(),
        );
        s.type_params = vec![
            param(ParamKind::Ctor { arity: 1 }, None),
            param(ParamKind::Value, None),
        ];
        s.class_constraints = vec![ClassConstraint { param: 0, class }];
        p.schemes.insert(method_id, s);
        let option = Ty::Con(
            TyCon::Adt(OPTION),
            vec![Ty::Param(0)],
            crate::types::builtin::RangeIndex::TOP,
        );
        let mut m = definition(
            method_binding,
            vec![var(0, option.clone())],
            option.clone(),
            EffectSet::empty(),
            ret(variable(0, option, 10)),
        );
        m.type_params = vec!["T".into()];
        m.kind = DefKind::Method {
            impl_decl: IMPL,
            index: 0,
        };
        p.schemes.insert(
            m.binding,
            Scheme {
                no_fail: vec![],
                type_params: vec![param(ParamKind::Value, None)],
                ..scheme(
                    m.params.iter().map(|v| v.ty.clone()).collect(),
                    m.ret.clone(),
                    m.eff.clone(),
                )
            },
        );
        p.impls.push(ImplDef {
            impl_decl: IMPL,
            class,
            name: "Functor[Option]".into(),
            origin: DefOrigin::User,
            type_params: vec![],
            target: TypeArg::Head(TyHead::Con(TyCon::Adt(OPTION))),
            dict_params: vec![],
            ranges: vec![],
            supers: vec![],
            methods: vec![m],
            span: span(201),
        });
        let head = TypeArg::Head(TyHead::Con(TyCon::Adt(OPTION)));
        let option = Ty::Con(
            TyCon::Adt(OPTION),
            vec![int()],
            crate::types::builtin::RangeIndex::TOP,
        );
        let body = comp(
            CompKind::Method(Box::new(MethodCall {
                dict: dict(
                    DictKind::Impl {
                        impl_decl: IMPL,
                        tys: vec![],
                        args: vec![],
                        ranges: vec![],
                    },
                    class,
                    head,
                    11,
                ),
                method: 0,
                targs: TypeArgs {
                    tys: vec![TypeArg::Ty(int())],
                    effects: vec![],
                },
                ranges: vec![],
                dicts: vec![],
                args: vec![val(
                    ValKind::Ctor {
                        adt: OPTION,
                        tag: 0,
                        tys: vec![int()],
                        args: vec![],
                    },
                    option.clone(),
                    12,
                )],
            })),
            option,
            EffectSet::empty(),
            13,
        );
        add_def(
            &mut p,
            definition(MAIN, vec![], body.ty.clone(), EffectSet::empty(), body),
        );
        good(&p);
        let CompKind::Method(call) = &mut p.defs[0].body.kind else {
            panic!()
        };
        call.dict.arg = TypeArg::Head(TyHead::Con(TyCon::Builtin(BuiltinTypeId::LIST)));
        // 呼び出しの型も List に合わせ、辞書自身の対象の誤りだけを残す。
        call.args = vec![val(ValKind::List(vec![]), list_ty(int()), 12)];
        p.defs[0].body.ty = list_ty(int());
        p.defs[0].ret = list_ty(int());
        p.schemes
            .insert(MAIN, scheme(vec![], list_ty(int()), EffectSet::empty()));
        one(&p, 11, "Dict");
    }

    #[test]
    fn method_arguments_preserve_parameter_contracts() {
        let source = "import Benitoite.Trait\nfunction f(cb: function(value: Integer) -> Integer) -> List[Integer]\n return Trait.Functor.map(x: [], f: cb)\nend function";
        let (_, _, _, mut p) =
            crate::ir::desugar::test_support::desugar_files(&[("main.bnt", source)], false);
        good(&p);
        let d = p.defs.iter_mut().find(|d| d.name == "f").unwrap();
        let Ty::Fn(parameter) = &mut d.params[0].ty else {
            panic!()
        };
        parameter.param_names = vec!["other".into()];
        let mut scheme = p.schemes.get(d.binding).unwrap().clone();
        scheme.params[0] = d.params[0].ty.clone();
        p.schemes.insert(d.binding, scheme);
        let mut body = &mut d.body;
        let origin = loop {
            match &mut body.kind {
                CompKind::BuilderLet { .. } | CompKind::BuilderOp { .. } => {
                    panic!("unexpected builder in method fixture")
                }
                CompKind::Let {
                    var,
                    bound,
                    body: inner,
                } => {
                    if let Ty::Fn(ty) = &mut var.ty {
                        ty.param_names = vec!["other".into()];
                    }
                    if let Ty::Fn(ty) = &mut bound.ty {
                        ty.param_names = vec!["other".into()];
                    }
                    if let CompKind::Return(value) = &mut bound.kind
                        && let Ty::Fn(ty) = &mut value.ty
                    {
                        ty.param_names = vec!["other".into()];
                    }
                    body = inner;
                }
                CompKind::Method(call) => {
                    let arg = &mut call.args[1];
                    let Ty::Fn(ty) = &mut arg.ty else { panic!() };
                    assert_eq!(ty.param_names.len(), ty.params.len());
                    ty.param_names = vec!["other".into()];
                    break arg.origin;
                }
                CompKind::Return(_)
                | CompKind::App { .. }
                | CompKind::If { .. }
                | CompKind::Match { .. }
                | CompKind::Escape(_)
                | CompKind::Use { .. }
                | CompKind::Lazy { .. }
                | CompKind::Handle(_)
                | CompKind::Resume { .. } => panic!(),
            }
        };
        let errors = check_program(&p);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].origin, origin);
        assert!(errors[0].message.contains("expected a type accepted by"));
        assert!(errors[0].message.contains("\"value\""));
        assert!(errors[0].message.contains("\"other\""));
    }

    fn match_program(ty: Ty, value: CoreVal, rows: Vec<CorePat>, vars: Vec<Var>) -> CoreProgram {
        let body = comp(
            CompKind::Match {
                scrutinee: value,
                rows: rows
                    .into_iter()
                    .map(|pattern| MatchRow { pattern, arm: 0 })
                    .collect(),
                arms: vec![MatchArm {
                    vars: vars.clone(),
                    guard: Some(ret(boolean(20))),
                    body: ret(integer(21)),
                }],
            },
            int(),
            EffectSet::empty(),
            22,
        );
        let p = main_program(body, vec![var(0, ty)], EffectSet::empty());
        good(&p);
        p
    }

    #[test]
    fn pattern_alternatives_ranges_lists_and_guards() {
        let ty = list_ty(int());
        let pat = CorePat::List {
            before: vec![CorePat::Var(VarId(1))],
            rest: Some(ListRest {
                var: Some(VarId(2)),
            }),
            after: vec![CorePat::Range {
                lo: Const::Int(0),
                hi: Const::Int(9),
            }],
        };
        let p = match_program(
            ty.clone(),
            variable(0, ty.clone(), 10),
            vec![pat.clone(), pat],
            vec![var(1, int()), var(2, ty)],
        );
        let mut broken = p.clone();
        let CompKind::Match { rows, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        rows[1].pattern = CorePat::Wild;
        one(&broken, 22, "bindings");
        let mut broken = p.clone();
        let CompKind::Match { arms, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        arms[0].vars[1].ty = int();
        // 一つの行だけで rest の型の規則を確かめる。
        let CompKind::Match { rows, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        rows.pop();
        one(&broken, 22, "bindings");
        let mut broken = p;
        let CompKind::Match { arms, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        arms[0].guard.as_mut().unwrap().eff = write();
        broken.defs[0].body.eff = write();
        broken.defs[0].eff = write();
        broken
            .schemes
            .insert(MAIN, scheme(vec![list_ty(int())], int(), write()));
        one(&broken, 100, "effects");
        let p = match_program(
            int(),
            integer(10),
            vec![CorePat::Range {
                lo: Const::Int(0),
                hi: Const::Int(10),
            }],
            vec![],
        );
        let mut broken = p;
        let CompKind::Match { rows, .. } = &mut broken.defs[0].body.kind else {
            panic!()
        };
        rows[0].pattern = CorePat::Range {
            lo: Const::Char('a'),
            hi: Const::Char('z'),
        };
        one(&broken, 22, "expected");
        for c in [
            Const::Float(1.0),
            Const::Decimal(Decimal::new(1, 0).unwrap()),
            Const::Byte(1),
            Const::Int8(1),
            Const::Int16(1),
            Const::Int32(1),
            Const::UInt16(1),
            Const::UInt32(1),
            Const::UInt64(1),
            Const::Float32(1.0),
        ] {
            let ty = constant_type(&c);
            let mut p = main_program(
                comp(
                    CompKind::Match {
                        scrutinee: val(ValKind::Const(c.clone()), ty, 10),
                        rows: vec![MatchRow {
                            pattern: CorePat::Const(c),
                            arm: 0,
                        }],
                        arms: vec![MatchArm {
                            vars: vec![],
                            guard: None,
                            body: ret(integer(21)),
                        }],
                    },
                    int(),
                    EffectSet::empty(),
                    22,
                ),
                vec![],
                EffectSet::empty(),
            );
            one(&p, 22, "not permitted");
            let CompKind::Match { rows, .. } = &mut p.defs[0].body.kind else {
                panic!()
            };
            rows[0].pattern = CorePat::Wild;
            good(&p);
        }
        let ty = Ty::Con(
            TyCon::Adt(RECORD),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        );
        let value = val(
            ValKind::Ctor {
                adt: RECORD,
                tag: 0,
                tys: vec![],
                args: vec![integer(10)],
            },
            ty.clone(),
            11,
        );
        good(&match_program(
            ty,
            value,
            vec![CorePat::Ctor {
                adt: RECORD,
                tag: 0,
                args: vec![CorePat::Var(VarId(1))],
            }],
            vec![var(1, int())],
        ));
    }

    #[test]
    fn constant_definitions_and_references_are_pure() {
        let mut p = main_program(
            ret(val(ValKind::ConstRef(CONSTANT), int(), 10)),
            vec![],
            EffectSet::empty(),
        );
        p.consts.push(ConstDef {
            binding: CONSTANT,
            name: "answer".into(),
            ty: int(),
            body: ret(integer(11)),
            value: ConstValue::Integer(1),
            span: span(12),
            var_count: 0,
        });
        good(&p);
        p.consts[0].body.eff = write();
        one(&p, 100, "effects");
        let errors = check_program(&p);
        assert_eq!(errors[0].def, "answer");
    }

    #[test]
    fn all_independent_errors_are_reported_across_branches_and_definitions() {
        let p = main_program(
            comp(
                CompKind::If {
                    cond: boolean(10),
                    then_branch: Box::new(ret(integer(11))),
                    else_branch: Box::new(ret(integer(12))),
                },
                int(),
                EffectSet::empty(),
                13,
            ),
            vec![],
            EffectSet::empty(),
        );
        good(&p);
        let mut broken = p;
        let CompKind::If {
            then_branch,
            else_branch,
            ..
        } = &mut broken.defs[0].body.kind
        else {
            panic!()
        };
        then_branch.kind = CompKind::Return(variable(99, int(), 11));
        else_branch.kind = CompKind::Return(variable(98, int(), 12));
        add_def(
            &mut broken,
            definition(
                ID,
                vec![],
                int(),
                EffectSet::empty(),
                ret(variable(97, int(), 14)),
            ),
        );
        let errors = check_program(&broken);
        assert_eq!(errors.len(), 3, "{errors:#?}");
        assert_eq!(
            errors.iter().map(|e| e.origin).collect::<Vec<_>>(),
            vec![span(11), span(12), span(14)]
        );
        assert_eq!(
            errors.iter().map(|e| e.def.as_str()).collect::<Vec<_>>(),
            vec!["f0", "f0", "f1"]
        );
    }

    #[test]
    fn constrained_top_functions_check_equality_key_and_declaration_summaries() {
        let plain_fn = fn_ty(vec![], int(), EffectSet::empty());
        let opaque = builtin(BuiltinTypeId::REFERENCE, vec![int()]);
        let float = builtin(BuiltinTypeId::FLOAT, vec![]);
        let float32 = builtin(BuiltinTypeId::FLOAT32, vec![]);
        let option_float = Ty::Con(
            TyCon::Adt(OPTION),
            vec![float.clone()],
            crate::types::builtin::RangeIndex::TOP,
        );
        let option_fn = Ty::Con(
            TyCon::Adt(OPTION),
            vec![plain_fn.clone()],
            crate::types::builtin::RangeIndex::TOP,
        );
        for (constraint, ty, expected) in [
            (BuiltinConstraint::Equality, float, true),
            (BuiltinConstraint::Equality, float32.clone(), true),
            (BuiltinConstraint::Key, float32.clone(), false),
            (
                BuiltinConstraint::Key,
                Ty::Con(
                    TyCon::Adt(OPTION),
                    vec![float32],
                    crate::types::builtin::RangeIndex::TOP,
                ),
                false,
            ),
            (BuiltinConstraint::Equality, plain_fn, false),
            (BuiltinConstraint::Equality, opaque, false),
            (BuiltinConstraint::Equality, option_fn, false),
            (BuiltinConstraint::Key, option_float, false),
            (BuiltinConstraint::Key, list_ty(int()), true),
            (
                BuiltinConstraint::Key,
                Ty::Con(
                    TyCon::Adt(RECORD),
                    vec![],
                    crate::types::builtin::RangeIndex::TOP,
                ),
                true,
            ),
            (
                BuiltinConstraint::Key,
                builtin(BuiltinTypeId::BYTES, vec![]),
                true,
            ),
        ] {
            let mut p = fixture();
            let mut d = definition(
                ID,
                vec![var(0, Ty::Param(0))],
                Ty::Param(0),
                EffectSet::empty(),
                ret(variable(0, Ty::Param(0), 10)),
            );
            d.type_params = vec!["T".into()];
            add_def(&mut p, d);
            let mut s = p.schemes.get(ID).unwrap().clone();
            s.type_params[0].builtin = Some(constraint);
            p.schemes.insert(ID, s.clone());
            let body = app(
                top(ID, &s, vec![TypeArg::Ty(ty.clone())], vec![], 11),
                vec![variable(0, ty.clone(), 12)],
                vec![],
                13,
            );
            add_def(
                &mut p,
                definition(MAIN, vec![var(0, ty.clone())], ty, EffectSet::empty(), body),
            );
            if expected {
                good(&p)
            } else {
                one(&p, 11, "satisfy")
            }
        }
        for own in [
            Some(BuiltinConstraint::Key),
            Some(BuiltinConstraint::Equality),
            None,
        ] {
            let eq = equality_builtin(false).unwrap();
            let s = builtin_scheme(eq).unwrap();
            let body = app(
                builtin_val(eq, &s, vec![TypeArg::Ty(Ty::Param(0))], None, 20),
                vec![variable(0, Ty::Param(0), 21), variable(0, Ty::Param(0), 22)],
                vec![],
                23,
            );
            let mut p = main_program(body, vec![var(0, Ty::Param(0))], EffectSet::empty());
            p.defs[0].type_params = vec!["T".into()];
            let mut s = p.schemes.get(MAIN).unwrap().clone();
            s.type_params = vec![param(ParamKind::Value, own)];
            p.schemes.insert(MAIN, s);
            if own.is_some() {
                good(&p)
            } else {
                one(&p, 20, "Equality")
            }
        }
    }

    #[test]
    fn effect_arguments_substitute_inside_function_types_and_remain_distinct() {
        let mut s = scheme(
            vec![fn_ty(
                vec![],
                int(),
                EffectSet {
                    failures: vec![],
                    names: vec![],
                    vars: vec![crate::types::EffVar(0)],
                },
            )],
            int(),
            EffectSet {
                failures: vec![],
                names: vec![],
                vars: vec![crate::types::EffVar(0)],
            },
        );
        s.effect_params = vec!["E".into()];
        let mut p = fixture();
        let mut d = definition(
            ID,
            vec![var(0, s.params[0].clone())],
            int(),
            s.effects.clone(),
            app(variable(0, s.params[0].clone(), 10), vec![], vec![], 11),
        );
        d.effect_params = vec!["E".into()];
        add_def(&mut p, d);
        let callback = lambda(
            comp(CompKind::Return(integer(12)), int(), write(), 13),
            vec![],
            14,
        );
        let body = app(
            top(ID, &s, vec![], vec![write()], 15),
            vec![callback],
            vec![],
            16,
        );
        add_def(&mut p, definition(MAIN, vec![], int(), write(), body));
        good(&p);
        let mut broken = p;
        broken.defs[0].body.eff = EffectSet {
            failures: vec![],
            names: vec![],
            vars: vec![crate::types::EffVar(1)],
        };
        // 宣言だけの変更なら本体との包含だけが破れる。ノードの規則の効果は E0 なので、
        // 別のエフェクト変数 E1 を追加し、本体の規則は保つ。
        broken.defs[0].body.eff.insert_var(crate::types::EffVar(0));
        one(&broken, 11, "effects");
    }

    #[test]
    fn environment_handler_keeps_issuer_effect() {
        use crate::ir::desugar::test_support::desugar_files;
        // `handled` の `!issuesSelected` を、通常のソースから作る IR でも要求する
        // （設計書 07-04「Scope of the formalization with refinements」の HandlerContracts）。
        let (_, resolved, types, mut core) = desugar_files(
            &[(
                "main.bnt",
                r#"import Benitoite.Unofficial.IO.Process
function f() -> Result[String, IOError] uses Process.Environment
  return handle
    Process.workingDirectory()
  with
    case Process.arguments() -> resume([])
    case Process.scriptDirectory() -> resume("/fake")
    case Process.environmentVariable(name) -> resume(Result.Ok(Option.None))
    case Process.workingDirectory() -> resume(Result.Ok("/fake"))
  end handle
end function
"#,
            )],
            false,
        );
        good(&core);
        let environment = types
            .effects
            .get(resolved.stdlib("Benitoite.IO.Process.Environment").unwrap())
            .unwrap()
            .name
            .clone();
        let mut body = &mut core
            .defs
            .iter_mut()
            .find(|def| def.name == "f")
            .unwrap()
            .body;
        let handle = loop {
            match body {
                Comp {
                    kind: CompKind::Let { body: rest, .. },
                    ..
                } => body = rest,
                Comp {
                    kind: CompKind::Handle(handle),
                    ..
                } => break handle,
                _ => panic!("expected handle"),
            }
        };
        assert_eq!(handle.clauses.len(), 4);
        assert!(!handle.handled.names.contains(&environment));
        // 発行の効果を処理済みと偽った IR は、独立の再計算で拒否する。
        handle.handled.insert_name(environment);
        let errors = check_program(&core);
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("expected handled effects")),
            "{errors:#?}"
        );
    }

    #[test]
    fn handled_effects_require_every_operation_and_never_include_state() {
        let mut p = handled_program(false);
        let effect_name = EffectName::User(BindingId(42), crate::types::builtin::RangeIndex::TOP);
        p.ops.push(OpDef {
            failure: false,
            param_names: Vec::new(),
            binding: BindingId(41),
            effect: effect_name.clone(),
            name: "Log.other".into(),
            arity: 0,
            builtin: None,
        });
        p.schemes.insert(
            BindingId(41),
            scheme(vec![], int(), effect(effect_name.clone())),
        );
        handler(&mut p).handled = EffectSet::empty();
        p.defs[0].body.eff = effect(effect_name.clone());
        p.defs[0].eff = effect(effect_name.clone());
        handler(&mut p).clauses[0].body.eff = effect(effect_name.clone());
        p.schemes
            .insert(MAIN, scheme(vec![], int(), effect(effect_name.clone())));
        good(&p);
        handler(&mut p).handled = effect(effect_name.clone());
        one(&p, 16, "handled effects");
        handler(&mut p).handled = state();
        one(&p, 16, "handled effects");
    }

    #[test]
    fn rigid_parameters_cannot_escape_their_clause_scope() {
        let ty = Ty::Rigid {
            clause: CLAUSE,
            index: 0,
        };
        let p = main_program(
            ret(variable(0, ty.clone(), 10)),
            vec![var(0, ty)],
            EffectSet::empty(),
        );
        one(&p, 10, "visible clause");
    }

    #[test]
    fn deep_ir_is_checked_without_changing_the_thread_stack() {
        // Let の body と bound の両方向を、通常のスレッドのスタックで検査する。
        // GC を使わない IR の検査なので、構成によらず同じ深さを保つ（設計書 02-01「Function calls and the language implementation stack」）。
        for nested_bound in [false, true] {
            let mut body = ret(integer(10));
            let depth = 1000;
            for i in 0..depth {
                let (bound, rest) = if nested_bound {
                    (body, ret(variable(i, int(), 13)))
                } else {
                    (ret(integer(11)), body)
                };
                body = comp(
                    CompKind::Let {
                        var: var(i, int()),
                        bound: Box::new(bound),
                        body: Box::new(rest),
                    },
                    int(),
                    EffectSet::empty(),
                    12,
                );
            }
            good(&main_program(body, vec![], EffectSet::empty()));
        }
    }

    // 関門: 公開検査器で兄弟枝と右辺の局所束縛を独立に検査する。
    // 正しい脱糖結果だけでは、復元漏れによる不正 IR の受理を捕まえられない。
    #[test]
    fn local_scopes_restore_overwritten_and_absent_variables_even_after_errors() {
        for outer_bound in [false, true] {
            for invalid_bound in [false, true] {
                let bound = if invalid_bound {
                    ret(variable(9, bool_ty(), 31))
                } else {
                    ret(boolean(11))
                };
                let branch = comp(
                    CompKind::Let {
                        var: var(0, bool_ty()),
                        bound: Box::new(bound),
                        body: Box::new(ret(integer(12))),
                    },
                    int(),
                    EffectSet::empty(),
                    13,
                );
                let body = comp(
                    CompKind::If {
                        cond: boolean(10),
                        then_branch: Box::new(branch),
                        else_branch: Box::new(ret(variable(0, int(), 30))),
                    },
                    int(),
                    EffectSet::empty(),
                    14,
                );
                let p = main_program(
                    body,
                    if outer_bound {
                        vec![var(0, int())]
                    } else {
                        vec![]
                    },
                    EffectSet::empty(),
                );
                let errors = check_program(&p);
                let expected = [invalid_bound.then_some(31), (!outer_bound).then_some(30)]
                    .into_iter()
                    .flatten()
                    .map(span)
                    .collect::<Vec<_>>();
                assert_eq!(
                    errors.iter().map(|e| e.origin).collect::<Vec<_>>(),
                    expected,
                    "{errors:#?}"
                );
                assert!(
                    errors
                        .iter()
                        .all(|e| e.message.contains("unbound value variable"))
                );
            }
        }
        for outer_bound in [false, true] {
            for invalid_guard in [false, true] {
                let guard = if invalid_guard {
                    ret(variable(9, bool_ty(), 31))
                } else {
                    ret(boolean(11))
                };
                let body = comp(
                    CompKind::Match {
                        scrutinee: boolean(10),
                        rows: vec![
                            MatchRow {
                                pattern: CorePat::Var(VarId(0)),
                                arm: 0,
                            },
                            MatchRow {
                                pattern: CorePat::Wild,
                                arm: 1,
                            },
                        ],
                        arms: vec![
                            MatchArm {
                                vars: vec![var(0, bool_ty())],
                                guard: Some(guard),
                                body: ret(integer(12)),
                            },
                            MatchArm {
                                vars: vec![],
                                guard: None,
                                body: ret(variable(0, int(), 30)),
                            },
                        ],
                    },
                    int(),
                    EffectSet::empty(),
                    14,
                );
                let p = main_program(
                    body,
                    if outer_bound {
                        vec![var(0, int())]
                    } else {
                        vec![]
                    },
                    EffectSet::empty(),
                );
                let errors = check_program(&p);
                let expected = [invalid_guard.then_some(31), (!outer_bound).then_some(30)]
                    .into_iter()
                    .flatten()
                    .map(span)
                    .collect::<Vec<_>>();
                assert_eq!(
                    errors.iter().map(|e| e.origin).collect::<Vec<_>>(),
                    expected,
                    "{errors:#?}"
                );
                assert!(
                    errors
                        .iter()
                        .all(|e| e.message.contains("unbound value variable"))
                );
            }
        }
        let bound = comp(
            CompKind::Let {
                var: var(1, int()),
                bound: Box::new(ret(integer(11))),
                body: Box::new(ret(integer(12))),
            },
            int(),
            EffectSet::empty(),
            13,
        );
        let body = comp(
            CompKind::Let {
                var: var(2, int()),
                bound: Box::new(bound),
                body: Box::new(ret(variable(1, int(), 30))),
            },
            int(),
            EffectSet::empty(),
            14,
        );
        one(
            &main_program(body, vec![], EffectSet::empty()),
            30,
            "unbound value variable",
        );
    }

    // 関門: None の戻り先と、隠した継続を境界の復帰後に元へ戻す。
    // 不正な内側だけを検査する既存例では、後続の正しい resume の拒否を捕まえない。
    #[test]
    fn capture_boundaries_restore_return_and_continuations_after_a_rejected_body() {
        for lazy_body in [false, true] {
            let mut p = handled_program(false);
            let resume = handler(&mut p).clauses[0].body.clone();
            let hidden = if lazy_body {
                comp(
                    CompKind::Lazy {
                        id: BodyId(8),
                        body: Box::new(resume.clone()),
                    },
                    builtin(BuiltinTypeId::LAZY, vec![int()]),
                    EffectSet::empty(),
                    20,
                )
            } else {
                ret(lambda(resume.clone(), vec![], 20))
            };
            handler(&mut p).clauses[0].body = comp(
                CompKind::Let {
                    var: var(5, hidden.ty.clone()),
                    bound: Box::new(hidden),
                    body: Box::new(resume),
                },
                int(),
                EffectSet::empty(),
                22,
            );
            one(&p, 14, "not visible");
        }
        // lazy 内のラムダから戻っても R は none のままであり、lazy を出ると復元する。
        let lam = ret(lambda(ret(integer(11)), vec![], 12));
        let inside = comp(
            CompKind::Let {
                var: var(1, lam.ty.clone()),
                bound: Box::new(lam),
                body: Box::new(comp(
                    CompKind::Escape(integer(30)),
                    int(),
                    EffectSet::empty(),
                    31,
                )),
            },
            int(),
            EffectSet::empty(),
            13,
        );
        let lazy = comp(
            CompKind::Lazy {
                id: BodyId(8),
                body: Box::new(inside),
            },
            builtin(BuiltinTypeId::LAZY, vec![int()]),
            EffectSet::empty(),
            20,
        );
        let body = comp(
            CompKind::Let {
                var: var(2, lazy.ty.clone()),
                bound: Box::new(lazy),
                body: Box::new(comp(
                    CompKind::Escape(integer(40)),
                    int(),
                    EffectSet::empty(),
                    41,
                )),
            },
            int(),
            EffectSet::empty(),
            21,
        );
        one(
            &main_program(body, vec![], EffectSet::empty()),
            30,
            "outside a function boundary",
        );
    }

    #[test]
    fn implementation_dictionary_type_arguments_satisfy_builtin_constraints() {
        let mut p = fixture();
        p.traits.insert(
            SHOW,
            TraitDef {
                binding: SHOW,
                name: "Show".into(),
                module: ModuleId(0),
                param_kind: ParamKind::Value,
                supers: vec![],
                methods: vec![METHOD],
            },
        );
        let mut s = scheme(vec![Ty::Param(0)], Ty::Param(0), EffectSet::empty());
        s.type_params = vec![param(ParamKind::Value, None)];
        s.class_constraints = vec![ClassConstraint {
            param: 0,
            class: SHOW,
        }];
        p.schemes.insert(METHOD, s);
        let target = list_ty(Ty::Param(0));
        let mut method = definition(
            BindingId(23),
            vec![var(0, target.clone())],
            target.clone(),
            EffectSet::empty(),
            ret(variable(0, target.clone(), 10)),
        );
        method.type_params = vec!["T".into()];
        method.kind = DefKind::Method {
            impl_decl: IMPL,
            index: 0,
        };
        p.schemes.insert(
            method.binding,
            Scheme {
                no_fail: vec![],
                type_params: vec![param(ParamKind::Value, Some(BuiltinConstraint::Key))],
                ..scheme(vec![target.clone()], target.clone(), EffectSet::empty())
            },
        );
        p.impls.push(ImplDef {
            impl_decl: IMPL,
            class: SHOW,
            name: "Show[List[T]]".into(),
            origin: DefOrigin::User,
            type_params: vec!["T".into()],
            target: TypeArg::Ty(target),
            dict_params: vec![],
            ranges: vec![],
            supers: vec![],
            methods: vec![method],
            span: span(201),
        });
        for (ty, expected) in [
            (int(), true),
            (builtin(BuiltinTypeId::FLOAT, vec![]), false),
        ] {
            let mut program = p.clone();
            let list = list_ty(ty.clone());
            let body = comp(
                CompKind::Method(Box::new(MethodCall {
                    dict: dict(
                        DictKind::Impl {
                            impl_decl: IMPL,
                            tys: vec![TypeArg::Ty(ty)],
                            args: vec![],
                            ranges: vec![],
                        },
                        SHOW,
                        TypeArg::Ty(list.clone()),
                        11,
                    ),
                    method: 0,
                    targs: TypeArgs::default(),
                    ranges: vec![],
                    dicts: vec![],
                    args: vec![val(ValKind::List(vec![]), list.clone(), 12)],
                })),
                list,
                EffectSet::empty(),
                13,
            );
            add_def(
                &mut program,
                definition(MAIN, vec![], body.ty.clone(), EffectSet::empty(), body),
            );
            if expected {
                good(&program)
            } else {
                one(&program, 11, "Key")
            }
        }
    }
    // 型・エフェクトの添字を、固定の範囲から節の範囲の変数へ置き換える。
    // 範囲の実引数だけを変えた IR でも、引数の型まで同じ添字にそろえて
    // 他の検査に引っ掛からないようにする。
    fn replace_range_index(ty: &mut Ty, from: &RangeIndex, to: &RangeIndex) {
        match ty {
            Ty::Con(_, args, index) => {
                if index == from {
                    *index = to.clone();
                }
                for arg in args {
                    replace_range_index(arg, from, to);
                }
            }
            Ty::App(_, args) => {
                for arg in args {
                    replace_range_index(arg, from, to);
                }
            }
            Ty::Fn(function) => {
                replace_range_effects(&mut function.effects, from, to);
                for param in &mut function.params {
                    replace_range_index(param, from, to);
                }
                replace_range_index(&mut function.ret, from, to);
            }
            Ty::Refined(_) | Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }

    fn replace_range_effects(effects: &mut EffectSet, from: &RangeIndex, to: &RangeIndex) {
        for name in &mut effects.names {
            let index = match name {
                EffectName::Builtin(_, index) | EffectName::User(_, index) => index,
            };
            if index == from {
                *index = to.clone();
            }
        }
        for failure in &mut effects.failures {
            replace_range_index(failure, from, to);
        }
    }

    // 署名で使わない型実引数の中の、存在しない節の範囲の変数を拒否する。
    // 代入の後の型だけを見ると、この引数は署名に現れないので見落とす。
    #[test]
    fn unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected() {
        let unit = builtin(BuiltinTypeId::UNIT, vec![]);
        let phantom_binding = BindingId(46);
        let mut p = fixture();
        let mut phantom = definition(
            phantom_binding,
            vec![],
            unit.clone(),
            EffectSet::empty(),
            ret(val(ValKind::Const(Const::Unit), unit.clone(), 10)),
        );
        phantom.type_params = vec!["T".into()];
        add_def(&mut p, phantom);
        let phantom_scheme = p
            .schemes
            .get(phantom_binding)
            .cloned()
            .unwrap_or_else(|| panic!("missing phantom scheme"));
        let call = top(
            phantom_binding,
            &phantom_scheme,
            vec![TypeArg::Ty(int())],
            vec![],
            12,
        );
        let body = app(call, vec![], vec![], 13);
        add_def(
            &mut p,
            definition(MAIN, vec![], unit, EffectSet::empty(), body),
        );
        good(&p);
        let def = p
            .defs
            .iter_mut()
            .find(|def| def.binding == MAIN)
            .unwrap_or_else(|| panic!("missing main"));
        let CompKind::App { func, .. } = &mut def.body.kind else {
            panic!("expected app: {:?}", def.body.kind)
        };
        let ValKind::TopFn { targs, .. } = &mut func.kind else {
            panic!("expected top function: {:?}", func.kind)
        };
        targs.tys[0] = TypeArg::Ty(Ty::Con(
            TyCon::Builtin(BuiltinTypeId::PATH_IN),
            vec![],
            RangeIndex::clause_var(
                crate::base::NodeId(u32::MAX),
                0,
                crate::types::scope::Kind::Path,
            ),
        ));
        let errors = check_program(&p);
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("outside its binding clause")),
            "{errors:#?}"
        );
    }

    // 利用者の操作の節は、範囲パラメータが引数・結果に現れず 0 個の束縛でも、
    // 宣言した個数と照合する。組み込みの「保護本体の効果から選ぶ」経路へ
    // 入らないことを確かめる。
    #[test]
    fn user_operation_clause_without_its_declared_ranges_is_rejected() {
        use crate::ir::desugar::test_support::desugar_files;
        let with_range = "import Benitoite.Unofficial.Scope\neffect Source\n  function ping[range R: path]() -> Unit\nend effect\nfunction handled() -> Unit uses Source\n  handle\n    ()\n  with\n    case ping() -> resume(())\n  end handle\nend function\n";
        // 範囲パラメータを持たない利用者の操作は、範囲の表に項目が無い。項目が
        // 無いことも「0 個を宣言した」として照合する。
        let without_range = "import Benitoite.Unofficial.Scope\neffect Source\n  function ping() -> Unit\nend effect\nfunction handled() -> Unit uses Source\n  handle\n    ()\n  with\n    case ping() -> resume(())\n  end handle\nend function\n";
        for (what, source, nranges) in [
            ("declared range parameter erased", with_range, 0u32),
            ("no declared range parameter", without_range, 2u32),
        ] {
            let (_, _, _, mut p) = desugar_files(&[("main.bnt", source)], false);
            good(&p);
            let def = p
                .defs
                .iter_mut()
                .find(|def| def.name == "handled")
                .unwrap_or_else(|| panic!("missing handled"));
            let CompKind::Handle(handle) = &mut def.body.kind else {
                panic!("expected handle: {:?}", def.body.kind)
            };
            handle.clauses[0].nranges = nranges;
            let errors = check_program(&p);
            assert!(
                errors.iter().any(|error| error
                    .message
                    .contains("clause range binding count disagrees with the operation signature")),
                "{what}: {errors:#?}"
            );
        }
    }

    // 範囲の列を持つ直接の呼び出しを、節の本体の `Let` の連なりから探す。
    fn call_with_ranges(comp: &mut Comp) -> Option<&mut Comp> {
        let target = matches!(
            &comp.kind,
            CompKind::App { func, .. }
                if matches!(&func.kind, ValKind::TopFn { ranges, .. } if !ranges.is_empty())
        );
        if target {
            return Some(comp);
        }
        match &mut comp.kind {
            CompKind::Let { bound, body, .. } => {
                call_with_ranges(bound).or_else(|| call_with_ranges(body))
            }
            CompKind::BuilderLet { .. }
            | CompKind::BuilderOp { .. }
            | CompKind::Return(_)
            | CompKind::App { .. }
            | CompKind::Method(_)
            | CompKind::If { .. }
            | CompKind::Match { .. }
            | CompKind::Escape(_)
            | CompKind::Use { .. }
            | CompKind::Lazy { .. }
            | CompKind::Handle(_)
            | CompKind::Resume { .. } => None,
        }
    }

    // 節の範囲の変数の種類を、呼び出し先ではなく束縛元の宣言と照合する。
    // 範囲の実引数だけを、同じ節の別の位置の種類へ変えた IR を拒否する。
    #[test]
    fn clause_range_variable_with_the_wrong_declared_kind_is_rejected() {
        use crate::ir::desugar::test_support::desugar_files;
        let (_, _, _, mut p) = desugar_files(
            &[(
                "main.bnt",
                "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Network.Http\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\nfunction touch[range E: endpoint](f: function() -> Unit uses Http.Connect[E]) -> Unit uses Http.Connect[E]\n  ()\nend function\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses Http.Connect\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      touch(f: lambda() -> Unit uses Http.Connect[\"api.example.com\", 443]\n        ()\n      end lambda)\n      resume(())\n  end handle\nend function\n",
            )],
            false,
        );
        good(&p);
        let def = p
            .defs
            .iter_mut()
            .find(|def| def.name == "handled")
            .unwrap_or_else(|| panic!("missing handled"));
        let CompKind::Handle(handle) = &mut def.body.kind else {
            panic!("expected handle: {:?}", def.body.kind)
        };
        let clause = &mut handle.clauses[0];
        let clause_node = clause.node;
        let Some(call) = call_with_ranges(&mut clause.body) else {
            panic!("missing the ranged call")
        };
        let CompKind::App { func, args, .. } = &mut call.kind else {
            panic!("expected app: {:?}", call.kind)
        };
        let ValKind::TopFn { ranges, .. } = &mut func.kind else {
            panic!("expected top function: {:?}", func.kind)
        };
        let Some(from) = ranges.first().cloned() else {
            panic!("the call has no range argument")
        };
        let to = RangeIndex::clause_var(clause_node, 0, crate::types::scope::Kind::Endpoint);
        for range in ranges.iter_mut() {
            if range == &from {
                *range = to.clone();
            }
        }
        replace_range_index(&mut func.ty, &from, &to);
        replace_range_effects(&mut call.eff, &from, &to);
        for arg in args {
            replace_range_index(&mut arg.ty, &from, &to);
            if let ValKind::Lambda(lambda) = &mut arg.kind {
                replace_range_effects(&mut lambda.body.eff, &from, &to);
            }
        }
        let errors = check_program(&p);
        assert!(
            errors.iter().any(|error| error
                .message
                .contains("has a kind different from the operation's declared range parameter")),
            "{errors:#?}"
        );
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod exit_report_tests {
    // テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
    use super::*;
    use crate::ir::desugar::test_support::desugar_files;

    fn terminal(c: &mut Comp) -> &mut Comp {
        match c {
            Comp {
                kind: CompKind::Let { body, .. },
                ..
            } => terminal(body),
            _ => c,
        }
    }

    #[test]
    fn reports_require_canonical_exit_one_and_checked_strings() {
        let (_, _, _, mut core) = desugar_files(
            &[(
                "main.bnt",
                "import Benitoite.Unofficial.IO.Process\nfunction fail(cause: String, message: String) -> Unit uses Process.Exit\n Process.exit(1)\nend function\n",
            )],
            false,
        );
        let index = core
            .defs
            .iter()
            .position(|d| d.name == "fail")
            .expect("fail definition");
        let def = &mut core.defs[index];
        let body = terminal(&mut def.body);
        let CompKind::App {
            args, exit_report, ..
        } = &mut body.kind
        else {
            panic!("exit application");
        };
        args[0].kind = ValKind::Const(Const::Int(1));
        let value = |p: &Var| {
            Box::new(Val {
                kind: ValKind::Var(p.id),
                ty: p.ty.clone(),
                origin: body.origin,
            })
        };
        *exit_report = Some(ExitReportArgs {
            cause: value(&def.params[0]),
            message: Some(value(&def.params[1])),
        });
        assert!(
            check_program(&core).is_empty(),
            "{:?}\n{:#?}",
            check_program(&core),
            core.defs[index]
        );
        for change in 0..5 {
            let mut broken = core.clone();
            let def = &mut broken.defs[index];
            let body = terminal(&mut def.body);
            let CompKind::App {
                func,
                args,
                exit_report,
                ..
            } = &mut body.kind
            else {
                panic!("exit application");
            };
            let report = exit_report.as_mut().expect("report");
            let expected = match change {
                0 => {
                    args[0].kind = ValKind::Const(Const::Int(2));
                    "exit report requires canonical"
                }
                1 => {
                    *func = Val {
                        kind: ValKind::Var(VarId(900)),
                        ..func.clone()
                    };
                    "exit report requires canonical"
                }
                2 => {
                    report.cause.kind = ValKind::Const(Const::Int(4));
                    report.cause.ty = Ty::Con(
                        TyCon::Builtin(BuiltinTypeId::INTEGER),
                        vec![],
                        crate::types::builtin::RangeIndex::TOP,
                    );
                    "expected"
                }
                3 => {
                    let message = report.message.as_mut().expect("message");
                    message.kind = ValKind::Const(Const::Int(4));
                    message.ty = Ty::Con(
                        TyCon::Builtin(BuiltinTypeId::INTEGER),
                        vec![],
                        crate::types::builtin::RangeIndex::TOP,
                    );
                    "expected"
                }
                _ => {
                    report.cause.kind = ValKind::Var(VarId(900));
                    "unbound"
                }
            };
            let errors = check_program(&broken);
            assert!(
                errors.iter().any(|e| e.message.contains(expected)),
                "case {change}: {errors:?}"
            );
        }
    }
}
