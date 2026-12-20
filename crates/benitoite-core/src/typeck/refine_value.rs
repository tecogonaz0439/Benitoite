//! 値の式の項の候補と、確定した型の幅での項の決定（設計書 02-05「Constraint generation」）。
//!
//! Lean の `S/Desugar.lean` の `Expr.valueOf?` と `S/Syntax.lean` の `Val.toTerm?` に当たる。
//! 値の式かどうかは、篩を導入する位置（`S/CheckInfer.lean` の `coerceExpr` の `E_Refine`）を
//! 決めるのに使う。値を新しい変数へ束縛する位置（呼び出しの引数・リストの要素・record の欄・
//! 演算子の被演算子・文字列補間）では候補を渡さない。
use super::context::Body;
use super::infer::ITy;
use crate::base::BindingId;
use crate::resolve::BindingKind;
use crate::syntax::ast::{Arg, ArgValue, CallExpr, Expr, ListElem, RecordExpr, UnOp};
use crate::types::builtin::BuiltinTypeId;
use crate::types::refine::{self, ConName, Term, TermVar};
use crate::types::{ConstValue, Ty, TyCon};

/// 値の式の項の候補。幅の決まる整数と浮動小数点のリテラルは、確定した型を待って項にする。
#[derive(Clone, PartialEq, Debug)]
pub(super) enum ValueCandidate {
    /// 式だけで項が決まる値（局所の名前・Unit・引数の無い構成子・文字などのリテラル）。
    Term(refine::Term),
    /// 整数のリテラル。値は幅に収まるかを確かめずに持つ。
    Integer(i128),
    /// 負号の付いた整数のリテラル。値は負号を含む。
    NegInteger(i128),
    /// 浮動小数点のリテラルのビット列。幅は確定した型で決める。
    Float(u64),
    /// 十進の小数のリテラル。
    Decimal { coefficient: i128, scale: u32 },
    /// 呼び出しの引数だけで使うリストの値。一般の値の式の候補には含めない。
    ArgumentList(Vec<ValueCandidate>),
}

/// Lean の `Expr.argValueOf?`。リストの要素には `valueOf?` の値だけを許し、
/// 入れ子のリスト・展開・計算を値として扱わない（設計書 01-12「Calls」）。
/// 構成子の呼出しと record の構成は引数の位置では値にしない（Lean の
/// `argValueOf?` と同じく、束縛して渡す形になる）。束縛した引数の関係の項は
/// この関数では作らず、呼び出し側が `value_candidate` から作る。
#[inline(never)]
pub(super) fn argument_candidate(ctx: &Body<'_, '_>, e: &Expr) -> Option<ValueCandidate> {
    if matches!(strip_parens(e), Expr::Call(_) | Expr::Record(_)) {
        return None;
    }
    field_candidate(ctx, e)
}

/// 構成子の呼出しと record の構成の欄の位置の値（Lean の `Expr.fieldValueOf?`）。
/// リストの要素には `valueOf?` の値だけを許す。
#[inline(never)]
fn field_candidate(ctx: &Body<'_, '_>, e: &Expr) -> Option<ValueCandidate> {
    let Expr::List(list) = strip_parens(e) else {
        return value_candidate(ctx, e);
    };
    let mut elements = Vec::with_capacity(list.elems.len());
    for element in &list.elems {
        let ListElem::Expr(element) = element else {
            return None;
        };
        elements.push(value_candidate(ctx, element)?);
    }
    Some(ValueCandidate::ArgumentList(elements))
}

/// 元の式が Lean の値の式（`S/Desugar.lean` の `Expr.valueOf?`）なら、その項の候補を返す。
/// 括弧は Lean の `E_Paren` の `exprAs` と同じく中の式として見る。
pub(super) fn value_candidate(ctx: &Body<'_, '_>, e: &Expr) -> Option<ValueCandidate> {
    match strip_parens(e) {
        Expr::Name(name) => name_candidate(ctx, name.id),
        Expr::Unit(_) => Some(ValueCandidate::Term(Term::Unit)),
        Expr::Lit(literal) => ctx
            .decls
            .out
            .lit_values
            .get(literal.id)
            .and_then(|value| literal_candidate(value, false)),
        Expr::Unary(unary) if unary.op == UnOp::Neg => ctx
            .decls
            .out
            .lit_values
            .get(unary.id)
            .and_then(|value| literal_candidate(value, true)),
        Expr::Call(call) => constructor_candidate(ctx, call),
        Expr::Record(record) => record_candidate(ctx, record),
        Expr::Interp(_)
        | Expr::Paren(_)
        | Expr::List(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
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
        | Expr::Error(_) => None,
    }
}

/// 値の候補。候補が無く、行き先がパターンを読むときだけ、文字列の定数式の値を使う。
#[inline(never)]
pub(super) fn value_candidate_for(
    ctx: &mut Body<'_, '_>,
    e: &Expr,
    to: Option<&ITy>,
) -> Option<ValueCandidate> {
    let value = value_candidate(ctx, e);
    if value.is_none() && to.is_some_and(ITy::reads_pattern) {
        return use_pattern_constant(ctx, e);
    }
    value
}

/// パターンを読む目標へ流す式の定数の文字列の候補。リテラル・定数の名前・文字列の
/// 連結・補間で作った文字列の定数式を評価し、`Term::String` の候補にする。
/// 値の計算の上限は定数の検査と同じ（`typeck::consts::pattern_string`）。
/// 計算できた式には、核への下ろしと交換の書き出しのため、受け取った節の印を付ける。
pub(super) fn use_pattern_constant(ctx: &mut Body<'_, '_>, e: &Expr) -> Option<ValueCandidate> {
    if let Some(value) = ctx.decls.out.pattern_constants.get(e.id()).cloned() {
        return Some(ValueCandidate::Term(Term::String(value)));
    }
    if let Some(binding) = constant_name_binding(ctx, e)
        && let Some(value) = ctx.decls.out.pattern_constant_cache.get(binding).cloned()
    {
        ctx.decls
            .out
            .pattern_constants
            .insert(e.id(), std::sync::Arc::<str>::clone(&value));
        return Some(ValueCandidate::Term(Term::String(value)));
    }
    let super::consts::PatternString::Known { value, .. } =
        super::consts::pattern_string(ctx.decls, e)
    else {
        return None;
    };
    let value: std::sync::Arc<str> = value.into();
    if let Some(binding) = constant_name_binding(ctx, e) {
        ctx.decls
            .out
            .pattern_constant_cache
            .insert(binding, std::sync::Arc::<str>::clone(&value));
    }
    ctx.decls
        .out
        .pattern_constants
        .insert(e.id(), std::sync::Arc::<str>::clone(&value));
    Some(ValueCandidate::Term(Term::String(value)))
}

/// 括弧を除いた式が定数の名前なら、その束縛を返す。
fn constant_name_binding(ctx: &Body<'_, '_>, mut e: &Expr) -> Option<BindingId> {
    while let Expr::Paren(paren) = e {
        e = &paren.inner;
    }
    let Expr::Name(name) = e else {
        return None;
    };
    let binding = ctx.decls.reference(name.id)?;
    matches!(
        ctx.decls.resolved.bindings.get(binding)?.kind,
        BindingKind::Const
    )
    .then_some(binding)
}

/// 呼出しの頭が構成子の名前なら、その束縛を返す。
fn constructor_binding(ctx: &Body<'_, '_>, call: &CallExpr) -> Option<BindingId> {
    let Expr::Name(name) = call.callee.as_ref() else {
        return None;
    };
    let binding = ctx.decls.reference(name.id)?;
    if ctx.decls.invalid.contains(&binding) {
        return None;
    }
    match ctx.decls.resolved.bindings.get(binding)?.kind {
        BindingKind::Ctor { .. } => Some(binding),
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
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
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => None,
    }
}

/// 名前のノードで具体化した構成子の欄の型の列（型付けの後にだけ得られる）。
fn instantiated_params(
    ctx: &Body<'_, '_>,
    node: crate::base::NodeId,
    binding: BindingId,
) -> Option<Vec<Ty>> {
    let scheme = ctx.decls.out.decl_types.get(binding)?;
    let (args, effects) = ctx.type_args.get(node)?;
    Some(
        scheme
            .params
            .iter()
            .map(|param| {
                let ty = super::context::substitute(param, args, effects);
                ctx.solver.finalize(&ty, ctx.decls.resolved)
            })
            .collect(),
    )
}

/// 全ての引数が欄の位置の値である構成子の呼出しの候補（Lean の `Expr.valueOf?` の `.conCall`）。
/// 欄の整数などの幅は、具体化した欄の型で決めて項にする。
#[inline(never)]
fn constructor_candidate(ctx: &Body<'_, '_>, call: &CallExpr) -> Option<ValueCandidate> {
    let Expr::Name(name) = call.callee.as_ref() else {
        return None;
    };
    let binding = constructor_binding(ctx, call)?;
    let scheme = ctx.decls.out.decl_types.get(binding)?;
    if scheme.params.len() != call.args.len() {
        return None;
    }
    let params = instantiated_params(ctx, name.id, binding)?;
    let mut fields = vec![None; scheme.params.len()];
    for (source, arg) in call.args.iter().enumerate() {
        let (position, value) = match arg {
            Arg::Expr(value) => (source, value),
            Arg::Named(named) => {
                let ArgValue::Expr(value) = &named.value else {
                    return None;
                };
                (
                    scheme
                        .param_names
                        .iter()
                        .position(|name| name == &named.name.text)?,
                    value,
                )
            }
            Arg::Placeholder(_) => return None,
        };
        let slot = fields.get_mut(position)?;
        if slot.is_some() {
            return None;
        }
        let candidate = field_candidate(ctx, value)?;
        *slot = Some(value_term(&candidate, params.get(position)?)?);
    }
    Some(ValueCandidate::Term(Term::DataValue {
        constructor: ConName::declared(binding),
        fields,
    }))
}

/// 全ての欄が欄の位置の値である record の構成の候補（Lean の `Expr.valueOf?` の `.record`）。
/// 更新の形は値にしない。欄の幅は具体化した欄の型で決める。
#[inline(never)]
fn record_candidate(ctx: &Body<'_, '_>, record: &RecordExpr) -> Option<ValueCandidate> {
    if record.base.is_some() {
        return None;
    }
    let id = ctx.decls.reference(record.id)?;
    if ctx.decls.invalid.contains(&id) {
        return None;
    }
    let adt = ctx.decls.out.adts.get(id)?;
    let declared = adt.record.clone()?;
    let ctor = adt.ctors.first()?;
    let params = instantiated_params(ctx, record.id, ctor.binding)?;
    if params.len() != declared.len() {
        return None;
    }
    let mut fields = vec![None; declared.len()];
    for field in &record.fields {
        let position = declared.iter().position(|f| f.name == field.name.text)?;
        let slot = fields.get_mut(position)?;
        if slot.is_some() {
            return None;
        }
        let candidate = field_candidate(ctx, &field.value)?;
        *slot = Some(value_term(&candidate, params.get(position)?)?);
    }
    // 欠けた欄のある構成は型検査で断られるため、値の候補にしない。
    if fields.iter().any(|field| field.is_none()) {
        return None;
    }
    Some(ValueCandidate::Term(Term::DataValue {
        constructor: ConName::declared(ctor.binding),
        fields,
    }))
}

/// 候補を確定した型の幅で項にする。幅が決まらない・幅に収まらないなら None。
///
/// 型が篩型なら基の型で幅を決める。`Term` の候補は式だけで項が決まっているので、
/// 型を見ずにそのまま返す。
pub(super) fn value_term(candidate: &ValueCandidate, ty: &Ty) -> Option<refine::Term> {
    match candidate {
        ValueCandidate::Term(term) => Some(term.clone()),
        ValueCandidate::Integer(value) | ValueCandidate::NegInteger(value) => {
            let builtin = number_builtin(ty)?;
            integer_fits(*value, builtin).then_some(Term::Integer(*value))
        }
        ValueCandidate::Float(bits) => match number_builtin(ty)? {
            BuiltinTypeId::FLOAT => Some(Term::Float64(*bits)),
            BuiltinTypeId::FLOAT32 => u32::try_from(*bits).ok().map(Term::Float32),
            _ => None,
        },
        ValueCandidate::Decimal { coefficient, scale } => {
            (number_builtin(ty)? == BuiltinTypeId::DECIMAL).then_some(Term::Decimal {
                coefficient: *coefficient,
                scale: *scale,
            })
        }
        ValueCandidate::ArgumentList(elements) => argument_list_term(elements, ty),
    }
}

/// リストの値は期待する List の要素型で検査する。幅が決まらない要素や List でない
/// 期待を、空のリストや既定の整数へ置き換えない（設計書 01-12「Calls」）。
#[inline(never)]
fn argument_list_term(elements: &[ValueCandidate], ty: &Ty) -> Option<Term> {
    let Ty::Con(TyCon::Builtin(builtin), arguments, _) = ty.base() else {
        return None;
    };
    if *builtin != BuiltinTypeId::LIST {
        return None;
    }
    let [element_type] = arguments.as_slice() else {
        return None;
    };
    let mut terms = Vec::with_capacity(elements.len());
    for element in elements {
        terms.push(Some(value_term(element, element_type)?));
    }
    Some(Term::ListValue(terms))
}

/// 括弧を剥がした式。Lean の `stripParens` と同じく、値の式を中の式として見る。
fn strip_parens(mut e: &Expr) -> &Expr {
    while let Expr::Paren(paren) = e {
        e = &paren.inner;
    }
    e
}

/// 名前の式の候補。局所の値と、引数の無い構成子だけを値の式とする。
fn name_candidate(ctx: &Body<'_, '_>, node: crate::base::NodeId) -> Option<ValueCandidate> {
    let binding = ctx.decls.reference(node)?;
    match ctx.decls.resolved.bindings.get(binding)?.kind {
        BindingKind::Local(_) => {
            // この本体で型を持つ局所だけを値とする。宣言やほかの本体の束縛は値でない。
            ctx.locals.get(binding)?;
            Some(ValueCandidate::Term(Term::Var(TermVar::Local(binding))))
        }
        BindingKind::Ctor { .. } => {
            if ctx.decls.invalid.contains(&binding) {
                return None;
            }
            // 引数の無い構成子は値の式である（Lean の `nullCon`）。引数を持つ構成子の
            // 名前は関数の値であり、値の式ではない。
            let scheme = ctx.decls.out.decl_types.get(binding)?;
            scheme
                .params
                .is_empty()
                .then_some(ValueCandidate::Term(Term::DataValue {
                    constructor: ConName::declared(binding),
                    fields: Vec::new(),
                }))
        }
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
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
        | BindingKind::RefinementBinder => None,
    }
}

/// 型検査が決めたリテラルの値から候補を作る。幅の決まらない整数と浮動小数点だけを
/// 候補の形で持ち、文字・文字列・真偽値・Unit は項まで決める。
fn literal_candidate(value: &ConstValue, negative: bool) -> Option<ValueCandidate> {
    let integer = |value: i128| {
        Some(if negative {
            ValueCandidate::NegInteger(value)
        } else {
            ValueCandidate::Integer(value)
        })
    };
    match value {
        ConstValue::Integer(value) => integer(i128::from(*value)),
        ConstValue::Integer8(value) => integer(i128::from(*value)),
        ConstValue::Integer16(value) => integer(i128::from(*value)),
        ConstValue::Integer32(value) => integer(i128::from(*value)),
        ConstValue::UnsignedInteger16(value) => integer(i128::from(*value)),
        ConstValue::UnsignedInteger32(value) => integer(i128::from(*value)),
        ConstValue::UnsignedInteger64(value) => integer(i128::from(*value)),
        ConstValue::Byte(value) => integer(i128::from(*value)),
        ConstValue::Float(value) => Some(ValueCandidate::Float(value.to_bits())),
        ConstValue::Float32(value) => Some(ValueCandidate::Float(u64::from(value.to_bits()))),
        ConstValue::Decimal(value) => Some(ValueCandidate::Decimal {
            coefficient: value.mantissa(),
            scale: u32::from(value.scale()),
        }),
        ConstValue::Character(value) => Some(ValueCandidate::Term(Term::Character(*value))),
        ConstValue::Boolean(value) => Some(ValueCandidate::Term(Term::Boolean(*value))),
        ConstValue::String(value) => Some(ValueCandidate::Term(Term::String(
            std::sync::Arc::from(value.as_str()),
        ))),
        ConstValue::Unit => Some(ValueCandidate::Term(Term::Unit)),
        ConstValue::Ctor { .. } | ConstValue::List(_) | ConstValue::Map(_) | ConstValue::Set(_) => {
            None
        }
    }
}

/// 整数の値を型の幅に収める。篩型は基の型で見る。
fn number_builtin(ty: &Ty) -> Option<BuiltinTypeId> {
    match ty {
        Ty::Refined(refined) => number_builtin(refined.base()),
        Ty::Con(TyCon::Builtin(builtin), args, _) if args.is_empty() => Some(*builtin),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
    }
}

/// 整数の値が型の幅に収まるか。幅の無い型（Float・Decimal など）は偽。
fn integer_fits(value: i128, builtin: BuiltinTypeId) -> bool {
    match builtin {
        BuiltinTypeId::INTEGER => i64::try_from(value).is_ok(),
        BuiltinTypeId::INTEGER8 => i8::try_from(value).is_ok(),
        BuiltinTypeId::INTEGER16 => i16::try_from(value).is_ok(),
        BuiltinTypeId::INTEGER32 => i32::try_from(value).is_ok(),
        BuiltinTypeId::UNSIGNED_INTEGER16 => u16::try_from(value).is_ok(),
        BuiltinTypeId::UNSIGNED_INTEGER32 => u32::try_from(value).is_ok(),
        BuiltinTypeId::UNSIGNED_INTEGER64 => u64::try_from(value).is_ok(),
        BuiltinTypeId::BYTE => u8::try_from(value).is_ok(),
        _ => false,
    }
}
