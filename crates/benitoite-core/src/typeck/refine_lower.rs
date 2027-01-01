//! 篩の述語の式を、型の項と述語へ写す（設計書 01-06「Scoped opaque standard types」）。
//!
//! 述語は通常の式として構文解析され、名前解決を通った後の木から、型が持てる項と述語の形だけを
//! 取り出す。項は変数・リテラル・欄の射影・measure・加算・単項負号・定数倍だけを持ち、
//! 述語は比較・論理・登録した判定の呼び出しだけを持つ。一般の関数呼び出しや条件分岐を含まない。
//! そこで表せない式は、利用者が書き直せる誤りとして返す。処理系の不具合（解決済みの名前が
//! 値でない、束縛の表に無い）は panic にせず、内部診断として返す。
//!
//! 型の章（設計書 01-06）は、型の中で任意の純粋な式を評価しないことと、measure の引数を
//! 変数か公開の射影の欄の連鎖に限ることを定める。この二つの制限をここで検査する。

use super::resolved_index::ResolvedIndex;
use crate::base::{BindingId, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};
use crate::resolve::BindingKind;
use crate::syntax::ast::{
    Arg, ArgValue, BinOp, BinaryExpr, CallExpr, Expr, Literal, NameExpr, NamedArg, UnOp,
};
use crate::syntax::token::{FloatSuffix, IntegerSuffix};
use crate::types::Ty;
use crate::types::builtin::BuiltinTypeId as B;
use crate::types::refine::{
    Comparison, ConName, FieldRef, FloatClass, FloatWidth, LogicBuiltin, Measure, Pred, Sort,
    SortCtx, SortError, SortSlot, SymbolRef, Term, TermVar, logic_app,
};

/// 項を写した結果。診断が大きいので `Box` に入れる（Clippy の `result_large_err`）。
type LowerResult = Result<Term, Box<Diagnostic>>;

/// 述語を写した結果。診断は項の場合と同じく `Box` に入れる。
type PredResult = Result<Pred, Box<Diagnostic>>;

/// 篩の中で欄の観測へ写す、標準の公開の射影。
pub(crate) struct PublicProjection {
    /// 公開の関数の完全名。
    pub function: &'static str,
    /// 欄を持つ record の完全名。
    pub record: &'static str,
    /// 欄の名前。
    pub field: &'static str,
    /// 公開の関数の宣言の引数名。
    pub parameter: &'static str,
}

/// 公開名と欄の対応を限定し、一般の純粋な関数の評価へ広げない
/// （設計書 01-06「Scoped opaque standard types」）。
pub(crate) const PUBLIC_PROJECTIONS: &[PublicProjection] = &[
    PublicProjection {
        function: "Benitoite.Range.minimum",
        record: "Benitoite.Range.CheckedInteger",
        field: "minimum",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.maximum",
        record: "Benitoite.Range.CheckedInteger",
        field: "maximum",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.value",
        record: "Benitoite.Range.CheckedInteger",
        field: "value",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.lengthMinimum",
        record: "Benitoite.Range.CheckedLength",
        field: "minimum",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.lengthMaximum",
        record: "Benitoite.Range.CheckedLength",
        field: "maximum",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.checkedLength",
        record: "Benitoite.Range.CheckedLength",
        field: "length",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.lengthValues",
        record: "Benitoite.Range.CheckedLength",
        field: "values",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.indexValue",
        record: "Benitoite.Range.CheckedIndex",
        field: "index",
        parameter: "checked",
    },
    PublicProjection {
        function: "Benitoite.Range.indexValues",
        record: "Benitoite.Range.CheckedIndex",
        field: "values",
        parameter: "checked",
    },
];

/// 述語の中の名前を、項の変数と欄の射影へ対応づける。
///
/// 番号の付け方は型の中の値の束縛の深さで決まるので、型を写す側が束縛ごとの番号を持つ。
/// 欄の射影は、宣言の束縛・構成子・欄の位置・結果の sort を型の表から引いて作る。
pub(crate) trait TermNames: SortCtx {
    /// 解決済みの値の名前に対応する項の変数。値でない名前は `None`。
    fn variable(&self, binding: BindingId) -> Option<TermVar>;
    /// 解決済みの欄の名前に対応する射影。欄でない名前は `None`。
    fn field(&self, binding: BindingId, receiver: Option<&Term>) -> Option<FieldRef>;
    /// data の構成子 `constructor` の `position` 番目の欄の射影。結果の sort は受け手の型引数を
    /// 代入して決める。引けないときは `None`。
    fn data_field(
        &self,
        _constructor: BindingId,
        _position: u32,
        _receiver: &Term,
    ) -> Option<FieldRef> {
        None
    }
    /// 項の名目型（data の束縛と型引数）。
    fn nominal(&self, term: &Term) -> Option<(BindingId, Vec<Ty>)>;
    /// 構成子の所属する data。
    fn constructor_data(&self, constructor: BindingId) -> Option<BindingId>;

    fn field_receiver_ok(&self, reference: &FieldRef, receiver: &Term) -> bool {
        self.nominal(receiver)
            .is_some_and(|(owner, _)| owner == reference.owner)
    }

    fn constructor_receiver_ok(&self, constructor: BindingId, receiver: &Term) -> bool {
        self.nominal(receiver)
            .zip(self.constructor_data(constructor))
            .is_some_and(|((owner, _), data)| owner == data)
    }
    /// 整数の値の変数の幅。整数でない変数は `None`。
    fn integer_width(&self, variable: &TermVar) -> Option<B>;
    /// 受け手 `receiver` の欄の整数の幅。多相の欄は受け手の型引数を代入して読む。整数でない欄は
    /// `None`。
    fn field_integer_width(&self, reference: &FieldRef, receiver: &Term) -> Option<B>;

    /// パターンの位置の定数の文字列式の値。写せない定数式は `Unknown` とし、
    /// 呼び出し側が変数の項の写しへ落とす。
    fn pattern_string(&self, _expression: &Expr) -> super::consts::PatternString {
        super::consts::PatternString::Unknown
    }

    /// 型の述語の中の正しいパターンでない値の診断。ソースと出どころが引ける文脈が作る。
    fn pattern_error(
        &self,
        expression: &Expr,
        pattern: &str,
        error: crate::string_pattern::ParseError,
        origins: &std::collections::BTreeSet<BindingId>,
    ) -> Box<Diagnostic> {
        Box::new(super::pattern_validity::invalid_pattern_diagnostic(
            None,
            expression,
            expression.span(),
            pattern,
            error,
            origins,
        ))
    }

    /// 正しいと分からないパターンの診断。定数の評価が別の診断で終わるときは
    /// `pattern_failure_has_constant_diagnostic` が真になり、ここへは来ない。
    fn pattern_unknown(&self, expression: &Expr) -> Box<Diagnostic> {
        Box::new(super::pattern_validity::unproved_pattern_diagnostic(
            None,
            expression.span(),
            &std::collections::BTreeSet::new(),
            false,
            false,
        ))
    }

    /// 評価に失敗した式の中の定数の本体が、定数の検査でも同じ失敗を報告するか。
    fn pattern_failure_has_constant_diagnostic(&self, _expression: &Expr) -> bool {
        false
    }

    /// 写したパターンの項の式の範囲を、左から順の表へ残す。
    fn record_pattern(&self, _term: &Term, _span: Span) {}
}

/// 述語の式 `expr` を項へ写す。写せない式は利用者向けの診断にする。
pub(crate) fn term(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    expr: &Expr,
) -> LowerResult {
    lower(resolved, names, expr)
}

/// 篩の述語の式 `expr` を `Pred` へ写す。写せない式は利用者向けの診断にする。
pub(crate) fn predicate(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    expr: &Expr,
) -> PredResult {
    lower_predicate(resolved, names, expr)
}

// 式の種類ごとの分岐が大きくなるので、再帰の入口を分ける（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn lower(resolved: &ResolvedIndex<'_>, names: &dyn TermNames, expr: &Expr) -> LowerResult {
    match expr {
        Expr::Paren(paren) => lower(resolved, names, &paren.inner),
        Expr::Lit(lit) => literal(&lit.lit, false, lit.span),
        Expr::Unit(_unit) => Ok(Term::Unit),
        Expr::Name(name) => lower_name(resolved, names, name),
        Expr::Call(call) => lower_call(resolved, names, call),
        Expr::Binary(binary) => lower_binary(resolved, names, binary),
        Expr::Unary(unary) => match unary.op {
            UnOp::Neg => lower_negated(resolved, names, &unary.operand),
            // `not` は述語の論理の側で写す。項としては持てない。
            UnOp::Not => Err(unsupported(unary.span, text::REFINEMENT_LOGIC)),
        },
        Expr::If(if_expr) => Err(unsupported(if_expr.span, text::REFINEMENT_IF)),
        Expr::Match(match_expr) => Err(unsupported(match_expr.span, text::REFINEMENT_MATCH)),
        Expr::Lambda(lambda) => Err(unsupported(lambda.span, text::REFINEMENT_LAMBDA)),
        Expr::Interp(interp) => Err(unsupported(interp.span, text::REFINEMENT_EXPRESSION)),
        Expr::List(list) => Err(unsupported(list.span, text::REFINEMENT_EXPRESSION)),
        Expr::Record(record) => Err(unsupported(record.span, text::REFINEMENT_EXPRESSION)),
        Expr::Pipe(pipe) => Err(unsupported(pipe.span, text::REFINEMENT_EXPRESSION)),
        Expr::Return(ret) => Err(unsupported(ret.span, text::REFINEMENT_EXPRESSION)),
        Expr::Try(try_expr) => Err(unsupported(try_expr.span, text::REFINEMENT_EXPRESSION)),
        Expr::Block(block) => Err(unsupported(block.span, text::REFINEMENT_EXPRESSION)),
        Expr::Lazy(lazy) => Err(unsupported(lazy.span, text::REFINEMENT_EXPRESSION)),
        Expr::With(with) => Err(unsupported(with.span, text::REFINEMENT_EXPRESSION)),
        Expr::Handle(handle) => Err(unsupported(handle.span, text::REFINEMENT_EXPRESSION)),
        Expr::Resume(resume) => Err(unsupported(resume.span, text::REFINEMENT_EXPRESSION)),
        Expr::Error(error) => Err(unsupported(error.span, text::REFINEMENT_EXPRESSION)),
    }
}

fn lower_name(resolved: &ResolvedIndex<'_>, names: &dyn TermNames, name: &NameExpr) -> LowerResult {
    let Some(binding) = binding_of(resolved, name.id) else {
        return Err(internal("refinement name is not resolved"));
    };
    if let Some(variable) = names.variable(binding) {
        return Ok(Term::Var(variable));
    }
    let Some(info) = resolved.output.bindings.get(binding) else {
        return Err(internal("refinement name has no binding"));
    };
    match info.kind {
        BindingKind::Field { .. } => Err(unsupported(name.span, text::REFINEMENT_FIELD_VALUE)),
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. } => Err(unsupported(name.span, text::REFINEMENT_FUNCTION_VALUE)),
        BindingKind::Const => Err(unsupported(name.span, text::REFINEMENT_CONSTANT_VALUE)),
        BindingKind::Data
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
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => Err(internal("refinement name is not a value")),
    }
}

#[inline(never)]
fn lower_call(resolved: &ResolvedIndex<'_>, names: &dyn TermNames, call: &CallExpr) -> LowerResult {
    let Expr::Name(callee) = call.callee.as_ref() else {
        return Err(unsupported(call.span, text::REFINEMENT_FUNCTION_CALL));
    };
    let Some(binding) = binding_of(resolved, callee.id) else {
        return Err(internal("refinement call is not resolved"));
    };
    if let Some((measure, parameter)) = measure_of(resolved, binding) {
        let Some(argument) = checked_single_argument(call, parameter)? else {
            return Err(unsupported(call.span, text::REFINEMENT_ONE_ARGUMENT));
        };
        let argument = measure_argument(resolved, names, argument)?;
        return Ok(Term::Measure(measure, Box::new(argument)));
    }
    if let Some((field_binding, parameter)) = projection_field_binding(resolved, binding)? {
        return lower_field_call(resolved, names, call, field_binding, parameter);
    }
    if let Some((constructor, position, parameter)) = data_projection(resolved, binding)? {
        let Some(argument) = checked_single_argument(call, parameter)? else {
            return Err(unsupported(call.span, text::REFINEMENT_ONE_ARGUMENT));
        };
        let argument = lower(resolved, names, argument)?;
        return data_field_term(names, constructor, position, argument)
            .ok_or_else(|| unsupported(call.span, text::REFINEMENT_FIELD_VALUE));
    }
    if resolved
        .output
        .bindings
        .get(binding)
        .is_some_and(|info| matches!(info.kind, BindingKind::Field { .. }))
    {
        return lower_field_call(
            resolved,
            names,
            call,
            binding,
            crate::base::parameter_names::VALUE,
        );
    }
    Err(unsupported(call.span, text::REFINEMENT_FUNCTION_CALL))
}

/// 大きな項と欄の局所を再帰の呼び出しの枠から分ける
/// （設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn lower_field_call(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    call: &CallExpr,
    binding: BindingId,
    parameter: &str,
) -> LowerResult {
    let Some(argument) = checked_single_argument(call, parameter)? else {
        return Err(unsupported(call.span, text::REFINEMENT_ONE_ARGUMENT));
    };
    let argument = lower(resolved, names, argument)?;
    let Some(field) = names.field(binding, Some(&argument)) else {
        return Err(unsupported(call.span, text::REFINEMENT_FIELD_VALUE));
    };
    if !names.field_receiver_ok(&field, &argument) {
        return Err(unsupported(call.span, text::REFINEMENT_FIELD_VALUE));
    }
    Ok(Term::Field(field, Box::new(argument)))
}

/// 綴りではなく標準の束縛を照合するので、利用者の同名の関数は対象にならない。
/// 対象の標準の宣言があるのに欄が欠ける場合は、義務を落とさず内部診断にする。
#[inline(never)]
fn projection_field_binding(
    resolved: &ResolvedIndex<'_>,
    binding: BindingId,
) -> Result<Option<(BindingId, &'static str)>, Box<Diagnostic>> {
    let Some(projection) = PUBLIC_PROJECTIONS.iter().find(|projection| {
        resolved
            .standard_names(binding)
            .contains(&projection.function)
    }) else {
        return Ok(None);
    };
    let record = resolved
        .output
        .stdlib(projection.record)
        .ok_or_else(|| internal("refinement public projection has no record"))?;
    let field = resolved
        .output
        .bindings
        .iter()
        .find_map(|(id, info)| {
            (info.name == projection.field
                && matches!(info.kind, BindingKind::Field { record: owner, .. } if owner == record))
            .then_some(id)
        })
        .ok_or_else(|| internal("refinement public projection has no field"))?;
    Ok(Some((field, projection.parameter)))
}

/// 標準の組の要素の取り出しの表の行（構成子・位置・引数名）。表の構成子が標準に無ければ
/// 内部診断にする。
fn data_projection(
    resolved: &ResolvedIndex<'_>,
    binding: BindingId,
) -> Result<Option<(BindingId, u32, &'static str)>, Box<Diagnostic>> {
    let Some(projection) = super::refine_projections::data_projection(resolved.output, binding)
    else {
        return Ok(None);
    };
    let constructor =
        super::refine_projections::projection_constructor(resolved.output, projection)
            .ok_or_else(|| internal("refinement data projection has no constructor"))?;
    Ok(Some((
        constructor,
        projection.position,
        projection.parameter,
    )))
}

/// 受け手 `receiver` の構成子の欄の項。受け手の型が構成子の data でなければ `None`。
fn data_field_term(
    names: &dyn TermNames,
    constructor: BindingId,
    position: u32,
    receiver: Term,
) -> Option<Term> {
    let field = names.data_field(constructor, position, &receiver)?;
    names
        .constructor_receiver_ok(constructor, &receiver)
        .then(|| Term::Field(field, Box::new(receiver)))
}

/// measure の引数の欄の連鎖の一段。
enum MeasureStep {
    /// record の欄の束縛。
    Field(BindingId),
    /// data の構成子とその欄の位置。
    Data(BindingId, u32),
}

/// measure の引数を、変数か公開の射影の欄の連鎖だけから作る。
///
/// 入れ子の measure や関数呼び出しは、項の形ではなく制限の理由で断る。引数の欄の連鎖は
/// `Term::Field` の入れ子にする。これは measure の入れ子ではない。
fn measure_argument(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    expr: &Expr,
) -> LowerResult {
    let mut steps: Vec<MeasureStep> = Vec::new();
    let mut cursor = expr;
    loop {
        if let Expr::Paren(paren) = cursor {
            cursor = &paren.inner;
            continue;
        }
        if let Expr::Name(name) = cursor {
            let Some(binding) = binding_of(resolved, name.id) else {
                return Err(internal("refinement name is not resolved"));
            };
            let Some(variable) = names.variable(binding) else {
                // 篩の束縛と引数は、写す側が必ず番号へ置く。欠けていれば文脈の作り方の誤りである。
                if resolved.output.bindings.get(binding).is_some_and(|info| {
                    matches!(
                        info.kind,
                        BindingKind::Local(_) | BindingKind::RefinementBinder
                    )
                }) {
                    return Err(internal("refinement name is not a value"));
                }
                return Err(nested_measure(name.span));
            };
            // 欄の結果の sort は受け手の型引数で決まるので、変数から外へ向かって作る。
            let mut value = Term::Var(variable);
            for step in steps.iter().rev() {
                value = match step {
                    MeasureStep::Field(binding) => {
                        let Some(field) = names.field(*binding, Some(&value)) else {
                            return Err(unsupported(expr.span(), text::REFINEMENT_FIELD_VALUE));
                        };
                        if !names.field_receiver_ok(&field, &value) {
                            return Err(unsupported(expr.span(), text::REFINEMENT_FIELD_VALUE));
                        }
                        Term::Field(field, Box::new(value))
                    }
                    MeasureStep::Data(constructor, position) => {
                        data_field_term(names, *constructor, *position, value)
                            .ok_or_else(|| unsupported(expr.span(), text::REFINEMENT_FIELD_VALUE))?
                    }
                };
            }
            return Ok(value);
        }
        let Expr::Call(call) = cursor else {
            return Err(nested_measure(cursor.span()));
        };
        let Expr::Name(callee) = call.callee.as_ref() else {
            return Err(nested_measure(call.span));
        };
        let Some(binding) = binding_of(resolved, callee.id) else {
            return Err(internal("refinement call is not resolved"));
        };
        let (step, parameter) = if let Some((field_binding, parameter)) =
            projection_field_binding(resolved, binding)?
        {
            (MeasureStep::Field(field_binding), parameter)
        } else if let Some((constructor, position, parameter)) = data_projection(resolved, binding)?
        {
            (MeasureStep::Data(constructor, position), parameter)
        } else if resolved
            .output
            .bindings
            .get(binding)
            .is_some_and(|info| matches!(info.kind, BindingKind::Field { .. }))
        {
            (
                MeasureStep::Field(binding),
                crate::base::parameter_names::VALUE,
            )
        } else {
            // 欄でない呼び出しも、measure の引数としては同じ制限に当たる。
            return Err(nested_measure(call.span));
        };
        let Some(argument) = checked_single_argument(call, parameter)? else {
            return Err(nested_measure(call.span));
        };
        steps.push(step);
        cursor = argument;
    }
}

fn lower_binary(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> LowerResult {
    match binary.op {
        BinOp::Add | BinOp::Sub => lower_sum(resolved, names, binary),
        BinOp::Mul => lower_mul(resolved, names, binary),
        BinOp::IntDiv | BinOp::Mod => lower_div_mod(resolved, names, binary),
        BinOp::Div => Err(operator_error(binary.span, binary.op)),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            Err(unsupported(binary.span, text::REFINEMENT_COMPARISON))
        }
        BinOp::And | BinOp::Or => Err(unsupported(binary.span, text::REFINEMENT_LOGIC)),
    }
}

/// 整数の `div`・`mod` の除数を、閉じた整数の式から読む。
fn constant_integer(term: &Term) -> Option<i128> {
    match term {
        Term::Integer(value) => Some(*value),
        Term::Add(left, right) => {
            Some(constant_integer(left)?.checked_add(constant_integer(right)?)?)
        }
        Term::Neg(inner) => Some(constant_integer(inner)?.checked_neg()?),
        Term::Scale(coefficient, inner) => Some(coefficient.checked_mul(constant_integer(inner)?)?),
        Term::App { head, arguments } => match head.symbol {
            SymbolRef::Builtin(LogicBuiltin::IntDiv) => constant_div_mod(arguments, true),
            SymbolRef::Builtin(LogicBuiltin::IntMod) => constant_div_mod(arguments, false),
            SymbolRef::Defined(_) | SymbolRef::Param(_) | SymbolRef::Builtin(_) => None,
        },
        Term::Var(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..) => None,
    }
}

fn constant_div_mod(arguments: &[Option<Term>], divide: bool) -> Option<i128> {
    let [Some(left), Some(right)] = arguments else {
        return None;
    };
    let left = constant_integer(left)?;
    let right = constant_integer(right)?;
    if right == 0 || right == i128::MIN {
        return None;
    }
    if divide {
        left.checked_div(right)
    } else {
        left.checked_rem(right)
    }
}

/// 篩の中の整数の `div`・`mod` は、除数が 0 でない整数の定数の式のときだけ受ける。
fn lower_div_mod(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> LowerResult {
    let left = lower(resolved, names, &binary.lhs)?;
    let right = lower(resolved, names, &binary.rhs)?;
    match term_sort(&left, names) {
        Some(Sort::Integer) => {}
        Some(found) => {
            return Err(sort_error(
                SortError::Mismatch {
                    expected: Sort::Integer,
                    found,
                },
                binary.span,
            ));
        }
        None => return Err(sort_error(SortError::NoSort, binary.span)),
    }
    if let Ok(Some(width)) = term_width(&left, names) {
        check_term_literals(&right, width, binary.span)?;
    }
    let Some(divisor) = constant_integer(&right) else {
        return Err(operator_error(binary.span, binary.op));
    };
    if divisor == 0 || divisor == i128::MIN {
        return Err(operator_error(binary.span, binary.op));
    }
    let builtin = if binary.op == BinOp::IntDiv {
        LogicBuiltin::IntDiv
    } else {
        LogicBuiltin::IntMod
    };
    Ok(logic_app(builtin, left, Term::Integer(divisor)))
}

/// `+` と `-` の連なりを、長さで再帰を積まないように明示の積み重ねで下りる。
fn lower_sum(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> LowerResult {
    let mut pending: Vec<(&Expr, bool)> = Vec::new();
    pending.push((&binary.rhs, matches!(binary.op, BinOp::Sub)));
    pending.push((&binary.lhs, false));
    let mut terms: Vec<Term> = Vec::new();
    while let Some((cursor, negated)) = pending.pop() {
        if let Expr::Paren(paren) = cursor {
            pending.push((&paren.inner, negated));
            continue;
        }
        if let Expr::Binary(binary) = cursor
            && matches!(binary.op, BinOp::Add)
        {
            pending.push((&binary.rhs, negated));
            pending.push((&binary.lhs, negated));
            continue;
        }
        if let Expr::Binary(binary) = cursor
            && matches!(binary.op, BinOp::Sub)
        {
            pending.push((&binary.rhs, !negated));
            pending.push((&binary.lhs, negated));
            continue;
        }
        // 減算の右辺は、書かれたリテラルをその幅で先に検査する。単項の負号のように
        // 符号を字句へ畳むのは、直接付いた `-` の場合だけである。
        let value = lower(resolved, names, cursor)?;
        let value = if negated { negate(value)? } else { value };
        terms.push(value);
    }
    let mut values = terms.into_iter();
    let Some(mut value) = values.next() else {
        return Err(internal("refinement sum has no operand"));
    };
    for next in values {
        value = Term::Add(Box::new(value), Box::new(next));
    }
    Ok(value)
}

/// `*` は片方が整数のリテラルのときだけ、定数倍として受ける。
fn lower_mul(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> LowerResult {
    let left = lower(resolved, names, &binary.lhs)?;
    let right = lower(resolved, names, &binary.rhs)?;
    match (left, right) {
        (Term::Integer(coefficient), argument) | (argument, Term::Integer(coefficient)) => {
            Ok(Term::Scale(coefficient, Box::new(argument)))
        }
        (_, _) => Err(operator_error(binary.span, BinOp::Mul)),
    }
}

/// 単項の `-`。括弧を挟まずリテラルに直接付く負号だけを、幅の検査を符号込みで行うために
/// 字句の側で畳む。括弧を挟む形は、内側のリテラルを書かれた幅で検査してから符号を反転する。
fn lower_negated(resolved: &ResolvedIndex<'_>, names: &dyn TermNames, expr: &Expr) -> LowerResult {
    if let Expr::Lit(lit) = expr {
        return literal(&lit.lit, true, lit.span);
    }
    let value = lower(resolved, names, expr)?;
    negate(value)
}

/// 項の符号を反転する。整数・浮動小数点数・十進の小数のリテラルは、値の側で符号を畳む。
fn negate(value: Term) -> LowerResult {
    match value {
        Term::Integer(integer) => integer
            .checked_neg()
            .map(Term::Integer)
            .ok_or_else(|| internal("refinement negation overflows")),
        Term::Float64(bits) => {
            let value = f64::from_bits(bits);
            Ok(Term::Float64((-value).to_bits()))
        }
        Term::Float32(bits) => {
            let value = f32::from_bits(bits);
            Ok(Term::Float32((-value).to_bits()))
        }
        Term::Decimal { coefficient, scale } => coefficient
            .checked_neg()
            .map(|coefficient| Term::Decimal { coefficient, scale })
            .ok_or_else(|| internal("refinement negation overflows")),
        other @ (Term::Var(_)
        | Term::Character(_)
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..)
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. }) => Ok(Term::Neg(Box::new(other))),
    }
}

/// 述語の式を `Pred` へ写す。
///
/// `and`・`or` の同じ演算子の連なりは長さで積み重なるので、再帰で下りずに明示の
/// 積み重ねで葉まで下りる（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn lower_predicate(resolved: &ResolvedIndex<'_>, names: &dyn TermNames, expr: &Expr) -> PredResult {
    match expr {
        Expr::Paren(paren) => lower_predicate(resolved, names, &paren.inner),
        Expr::Lit(lit) => predicate_literal(lit),
        Expr::Call(call) => lower_predicate_call(resolved, names, call),
        Expr::Binary(binary) => lower_predicate_binary(resolved, names, binary),
        Expr::Unary(unary) => match unary.op {
            UnOp::Not => Ok(Pred::Not(Box::new(lower_predicate(
                resolved,
                names,
                &unary.operand,
            )?))),
            UnOp::Neg => Err(unsupported(unary.span, text::REFINEMENT_NON_PREDICATE)),
        },
        Expr::If(if_expr) => Err(unsupported(if_expr.span, text::REFINEMENT_IF)),
        Expr::Match(match_expr) => Err(unsupported(match_expr.span, text::REFINEMENT_MATCH)),
        Expr::Lambda(lambda) => Err(unsupported(lambda.span, text::REFINEMENT_LAMBDA)),
        Expr::Interp(interp) => Err(unsupported(interp.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Name(name) => Err(unsupported(name.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Unit(unit) => Err(unsupported(unit.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::List(list) => Err(unsupported(list.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Record(record) => Err(unsupported(record.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Pipe(pipe) => Err(unsupported(pipe.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Return(ret) => Err(unsupported(ret.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Try(try_expr) => Err(unsupported(try_expr.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Block(block) => Err(unsupported(block.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Lazy(lazy) => Err(unsupported(lazy.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::With(with) => Err(unsupported(with.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Handle(handle) => Err(unsupported(handle.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Resume(resume) => Err(unsupported(resume.span, text::REFINEMENT_NON_PREDICATE)),
        Expr::Error(error) => Err(unsupported(error.span, text::REFINEMENT_NON_PREDICATE)),
    }
}

fn predicate_literal(lit: &crate::syntax::ast::LitExpr) -> PredResult {
    match &lit.lit {
        Literal::Bool(true) => Ok(Pred::True),
        Literal::Bool(false) => Ok(Pred::False),
        Literal::Int { .. }
        | Literal::Float(_)
        | Literal::WidthInt { .. }
        | Literal::WidthFloat { .. }
        | Literal::Decimal(_)
        | Literal::Str(_)
        | Literal::Char(_) => Err(unsupported(lit.span, text::REFINEMENT_NON_PREDICATE)),
    }
}

fn lower_predicate_binary(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> PredResult {
    match binary.op {
        BinOp::And | BinOp::Or => lower_logic(resolved, names, binary),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            lower_comparison(resolved, names, binary)
        }
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::IntDiv | BinOp::Mod => {
            Err(unsupported(binary.span, text::REFINEMENT_NON_PREDICATE))
        }
    }
}

/// 同じ演算子の `and`・`or` の連なりを、左から順に積み直す。
fn lower_logic(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> PredResult {
    let op = binary.op;
    let mut pending: Vec<&Expr> = vec![&binary.rhs, &binary.lhs];
    let mut leaves: Vec<Pred> = Vec::new();
    while let Some(cursor) = pending.pop() {
        if let Some(inner) = logic_spine(cursor, op) {
            pending.push(&inner.rhs);
            pending.push(&inner.lhs);
        } else {
            leaves.push(lower_predicate(resolved, names, cursor)?);
        }
    }
    let mut values = leaves.into_iter();
    let Some(mut value) = values.next() else {
        return Err(internal("refinement logic has no operand"));
    };
    for next in values {
        value = match op {
            BinOp::And => Pred::And(Box::new(value), Box::new(next)),
            BinOp::Or => Pred::Or(Box::new(value), Box::new(next)),
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::IntDiv
            | BinOp::Mod
            | BinOp::Eq
            | BinOp::Ne
            | BinOp::Lt
            | BinOp::Le
            | BinOp::Gt
            | BinOp::Ge => return Err(internal("refinement logic has no operator")),
        };
    }
    Ok(value)
}

fn logic_spine(mut expr: &Expr, op: BinOp) -> Option<&BinaryExpr> {
    loop {
        if let Expr::Paren(paren) = expr {
            expr = &paren.inner;
            continue;
        }
        if let Expr::Binary(binary) = expr
            && binary.op == op
        {
            return Some(binary);
        }
        return None;
    }
}

/// 比較を、整数の比較（`Eq`・`Le`・`Lt`）とその他の sort の比較（`Compare`）に分ける。
///
/// 整数の `>`・`>=`・`!=` は、それぞれ左右を入れ替えた `Lt`・`Le` と `Not(Eq)` にする。
/// Lean の `Pred` は整数に `Compare` を持たず、`Comparison.Allowed` も整数を許さない。
fn lower_comparison(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    binary: &BinaryExpr,
) -> PredResult {
    let left = lower(resolved, names, &binary.lhs)?;
    let right = lower(resolved, names, &binary.rhs)?;
    let left_sort = term_sort(&left, names)
        .ok_or_else(|| unsupported(binary.lhs.span(), text::REFINEMENT_NON_PREDICATE))?;
    let right_sort = term_sort(&right, names)
        .ok_or_else(|| unsupported(binary.rhs.span(), text::REFINEMENT_NON_PREDICATE))?;
    let op = comparison_of(binary.op)
        .ok_or_else(|| internal("refinement comparison has no operator"))?;
    let both_integer = left_sort == Sort::Integer && right_sort == Sort::Integer;
    if both_integer {
        check_comparison_widths(&binary.lhs, &binary.rhs, &left, &right, names, binary.span)?;
    }
    let predicate = if both_integer {
        match op {
            Comparison::Eq => Pred::Eq(left, right),
            Comparison::Ne => Pred::Not(Box::new(Pred::Eq(left, right))),
            Comparison::Lt => Pred::Lt(left, right),
            Comparison::Le => Pred::Le(left, right),
            Comparison::Gt => Pred::Lt(right, left),
            Comparison::Ge => Pred::Le(right, left),
        }
    } else {
        let sort = if left_sort == Sort::Integer {
            right_sort
        } else {
            left_sort
        };
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    };
    check_predicate_sorts(&predicate, names, binary.span)?;
    Ok(predicate)
}

fn comparison_of(op: BinOp) -> Option<Comparison> {
    match op {
        BinOp::Eq => Some(Comparison::Eq),
        BinOp::Ne => Some(Comparison::Ne),
        BinOp::Lt => Some(Comparison::Lt),
        BinOp::Le => Some(Comparison::Le),
        BinOp::Gt => Some(Comparison::Gt),
        BinOp::Ge => Some(Comparison::Ge),
        BinOp::Add
        | BinOp::Sub
        | BinOp::Mul
        | BinOp::Div
        | BinOp::IntDiv
        | BinOp::Mod
        | BinOp::And
        | BinOp::Or => None,
    }
}

/// 比較の形を選ぶための項の sort。欄は宣言された結果の sort を使い、受け手の sort は
/// ここでは検査しない（その検査は sort の検査の側で行う）。`Measure`・算術は整数である。
fn term_sort(term: &Term, sorts: &dyn SortCtx) -> Option<Sort> {
    match term {
        Term::Var(TermVar::Bound(index)) => sorts.bound(*index),
        Term::Var(TermVar::Local(id)) => sorts.local(*id),
        Term::Var(TermVar::ArgSlot { .. }) => None,
        Term::Integer(_) => Some(Sort::Integer),
        Term::Character(_) => Some(Sort::Character),
        Term::Float64(_) => Some(Sort::Float64),
        Term::Float32(_) => Some(Sort::Float32),
        Term::Decimal { .. } => Some(Sort::Decimal),
        Term::Boolean(_) => Some(Sort::Boolean),
        Term::Unit => Some(Sort::Unit),
        Term::String(_) => Some(Sort::String),
        Term::ListValue(_) => Some(Sort::List),
        Term::BytesValue(_) => Some(Sort::Bytes),
        Term::MapValue { .. } => Some(Sort::Map),
        Term::SetValue(_) => Some(Sort::Set),
        Term::DataValue { .. } => Some(Sort::Data),
        Term::TargetValue(target) => Some(Sort::Target(target.kind())),
        Term::Field(reference, _) => Some(reference.result.clone()),
        Term::Measure(_, _) => Some(Sort::Integer),
        Term::Add(..) | Term::Neg(_) | Term::Scale(..) => Some(Sort::Integer),
        // 記号の適用は、署名の結果が fixed で、各引数が署名の引数の sort を持つとき
        // その sort を持つ（Lean の `Term.Shape` の `app`）。
        Term::App { head, arguments } => {
            if !crate::types::refine::symbol_sig_ok(&head.symbol, &head.sig)
                || head.sig.arguments.len() != arguments.len()
            {
                return None;
            }
            let SortSlot::Fixed(sort) = &head.sig.result else {
                return None;
            };
            let valid = head
                .sig
                .arguments
                .iter()
                .zip(arguments.iter())
                .all(|(slot, argument)| match (slot, argument) {
                    (SortSlot::Fixed(expected), Some(argument)) => {
                        term_sort(argument, sorts).as_ref() == Some(expected)
                    }
                    (_, Some(argument)) => term_sort(argument, sorts).is_some(),
                    (_, None) => true,
                });
            valid.then(|| sort.clone())
        }
    }
}

/// 述語の sort を検査し、`SortError` を利用者向けの診断にする。
fn check_predicate_sorts(
    predicate: &Pred,
    names: &dyn TermNames,
    span: Span,
) -> Result<(), Box<Diagnostic>> {
    predicate
        .check_sorts(names)
        .map_err(|error| sort_error(error, span))
}

fn sort_error(error: SortError, span: Span) -> Box<Diagnostic> {
    match error {
        SortError::Mismatch { expected, found } => Box::new(
            DiagBuilder::new(DiagCode::E0401)
                .arg("expected", text::sort_name(&expected))
                .arg("found", text::sort_name(&found))
                .primary(span)
                .build(),
        ),
        SortError::ComparisonNotAllowed { sort, op } => Box::new(
            DiagBuilder::new(DiagCode::E0406)
                .arg("ty", text::sort_name(&sort))
                .arg("op", comparison_spelling(&op))
                .primary(span)
                .build(),
        ),
        SortError::NoSort => internal("refinement predicate has no sort"),
        SortError::UnboundVar(_) => internal("refinement predicate has an unbound variable"),
    }
}

fn comparison_spelling(op: &Comparison) -> &'static str {
    let op = match op {
        Comparison::Eq => BinOp::Eq,
        Comparison::Ne => BinOp::Ne,
        Comparison::Lt => BinOp::Lt,
        Comparison::Le => BinOp::Le,
        Comparison::Gt => BinOp::Gt,
        Comparison::Ge => BinOp::Ge,
    };
    text::operator_spelling(crate::typeck::infer::OpName::Bin(op))
}

/// 比較の両辺の整数の幅を照合する。幅の違う値を比べるには暗黙の変換が要るので拒む。
fn check_comparison_widths(
    left_expr: &Expr,
    right_expr: &Expr,
    left: &Term,
    right: &Term,
    names: &dyn TermNames,
    span: Span,
) -> Result<(), Box<Diagnostic>> {
    let left_width = term_width(left, names)
        .map_err(|(expected, found)| integer_width_error(span, expected, found))?;
    let right_width = term_width(right, names)
        .map_err(|(expected, found)| integer_width_error(span, expected, found))?;
    let left_literal = integer_literal_operand(left_expr, left);
    let right_literal = integer_literal_operand(right_expr, right);
    match (left_width, right_width) {
        (Some(left_width), Some(right_width)) => {
            if left_width != right_width {
                return Err(integer_width_error(span, left_width, right_width));
            }
            check_literal_width(left_literal, left_width, span)?;
            check_literal_width(right_literal, left_width, span)?;
            check_term_literals(left, left_width, span)?;
            check_term_literals(right, left_width, span)?;
            check_expr_literal_widths(left_expr, left_width, span)?;
            check_expr_literal_widths(right_expr, left_width, span)
        }
        (Some(width), None) => {
            check_literal_width(right_literal, width, span)?;
            check_term_literals(left, width, span)?;
            check_term_literals(right, width, span)?;
            check_expr_literal_widths(left_expr, width, span)?;
            check_expr_literal_widths(right_expr, width, span)
        }
        (None, Some(width)) => {
            check_literal_width(left_literal, width, span)?;
            check_term_literals(left, width, span)?;
            check_term_literals(right, width, span)?;
            check_expr_literal_widths(left_expr, width, span)?;
            check_expr_literal_widths(right_expr, width, span)
        }
        (None, None) => {
            // 両辺に幅の分かる変数が無いときは、明示した接尾辞の幅を比べる。型のない
            // リテラルは相手の明示した幅に合わせ、幅が無ければ既定の Integer の比較とする。
            let left_explicit = explicit_width_of(left_expr)
                .map_err(|(expected, found)| integer_width_error(span, expected, found))?;
            let right_explicit = explicit_width_of(right_expr)
                .map_err(|(expected, found)| integer_width_error(span, expected, found))?;
            match (left_explicit, right_explicit) {
                (Some(left_width), Some(right_width)) if left_width != right_width => {
                    Err(integer_width_error(span, left_width, right_width))
                }
                (Some(width), _) | (_, Some(width)) => {
                    check_literal_width(left_literal, width, span)?;
                    check_literal_width(right_literal, width, span)?;
                    check_term_literals(left, width, span)?;
                    check_term_literals(right, width, span)?;
                    check_expr_literal_widths(left_expr, width, span)?;
                    check_expr_literal_widths(right_expr, width, span)
                }
                (None, None) => Ok(()),
            }
        }
    }
}

fn term_width(term: &Term, names: &dyn TermNames) -> Result<Option<B>, (B, B)> {
    match term {
        Term::Var(variable) => Ok(names.integer_width(variable)),
        Term::Integer(_) => Ok(None),
        Term::Field(reference, receiver) => Ok(names.field_integer_width(reference, receiver)),
        Term::Measure(_, _) => Ok(Some(B::INTEGER)),
        Term::Add(left, right) => match (term_width(left, names)?, term_width(right, names)?) {
            (Some(left), Some(right)) if left == right => Ok(Some(left)),
            (Some(left), Some(right)) => Err((left, right)),
            (Some(width), None) | (None, Some(width)) => Ok(Some(width)),
            (None, None) => Ok(None),
        },
        Term::Neg(inner) | Term::Scale(_, inner) => term_width(inner, names),
        Term::App { head, arguments }
            if matches!(
                head.symbol,
                SymbolRef::Builtin(LogicBuiltin::IntDiv | LogicBuiltin::IntMod)
            ) =>
        {
            let [Some(left), Some(right)] = arguments.as_slice() else {
                return Ok(None);
            };
            match (term_width(left, names)?, term_width(right, names)?) {
                (Some(left), Some(right)) if left == right => Ok(Some(left)),
                (Some(left), Some(right)) => Err((left, right)),
                (Some(width), None) | (None, Some(width)) => Ok(Some(width)),
                (None, None) => Ok(None),
            }
        }
        Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::App { .. } => Ok(None),
    }
}

fn integer_literal_operand(expr: &Expr, term: &Term) -> Option<(i128, Option<B>)> {
    let Term::Integer(value) = term else {
        return None;
    };
    Some((*value, literal_source_width(expr)))
}

fn literal_source_width(expr: &Expr) -> Option<B> {
    match expr {
        Expr::Paren(paren) => literal_source_width(&paren.inner),
        Expr::Unary(unary) if unary.op == UnOp::Neg => literal_source_width(&unary.operand),
        Expr::Lit(lit) => match &lit.lit {
            Literal::WidthInt { suffix, .. } => Some(width_for_suffix(*suffix)),
            Literal::Int { .. }
            | Literal::Float(_)
            | Literal::WidthFloat { .. }
            | Literal::Decimal(_)
            | Literal::Str(_)
            | Literal::Char(_)
            | Literal::Bool(_) => None,
        },
        Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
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

fn explicit_width_of(expr: &Expr) -> Result<Option<B>, (B, B)> {
    match expr {
        Expr::Paren(paren) => explicit_width_of(&paren.inner),
        Expr::Unary(unary) if unary.op == UnOp::Neg => explicit_width_of(&unary.operand),
        Expr::Lit(lit) => match &lit.lit {
            Literal::WidthInt { suffix, .. } => Ok(Some(width_for_suffix(*suffix))),
            Literal::Int { .. }
            | Literal::Float(_)
            | Literal::WidthFloat { .. }
            | Literal::Decimal(_)
            | Literal::Str(_)
            | Literal::Char(_)
            | Literal::Bool(_) => Ok(None),
        },
        Expr::Binary(binary)
            if matches!(
                binary.op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IntDiv | BinOp::Mod
            ) =>
        {
            match (
                explicit_width_of(&binary.lhs)?,
                explicit_width_of(&binary.rhs)?,
            ) {
                (Some(left), Some(right)) if left == right => Ok(Some(left)),
                (Some(left), Some(right)) => Err((left, right)),
                (Some(width), None) | (None, Some(width)) => Ok(Some(width)),
                (None, None) => Ok(None),
            }
        }
        Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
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
        | Expr::Error(_) => Ok(None),
    }
}

fn width_for_suffix(suffix: IntegerSuffix) -> B {
    match suffix {
        IntegerSuffix::S8 => B::INTEGER8,
        IntegerSuffix::S16 => B::INTEGER16,
        IntegerSuffix::S32 => B::INTEGER32,
        IntegerSuffix::S64 => B::INTEGER,
        IntegerSuffix::U8 => B::BYTE,
        IntegerSuffix::U16 => B::UNSIGNED_INTEGER16,
        IntegerSuffix::U32 => B::UNSIGNED_INTEGER32,
        IntegerSuffix::U64 => B::UNSIGNED_INTEGER64,
    }
}

fn fits_integer_width(value: i128, width: B) -> bool {
    match width {
        B::INTEGER => i64::try_from(value).is_ok(),
        B::INTEGER8 => i8::try_from(value).is_ok(),
        B::INTEGER16 => i16::try_from(value).is_ok(),
        B::INTEGER32 => i32::try_from(value).is_ok(),
        B::BYTE => u8::try_from(value).is_ok(),
        B::UNSIGNED_INTEGER16 => u16::try_from(value).is_ok(),
        B::UNSIGNED_INTEGER32 => u32::try_from(value).is_ok(),
        B::UNSIGNED_INTEGER64 => u64::try_from(value).is_ok(),
        _ => true,
    }
}

fn check_literal_width(
    literal: Option<(i128, Option<B>)>,
    expected: B,
    span: Span,
) -> Result<(), Box<Diagnostic>> {
    let Some((value, source)) = literal else {
        return Ok(());
    };
    if let Some(source) = source
        && source != expected
    {
        return Err(integer_width_error(span, expected, source));
    }
    if fits_integer_width(value, expected) {
        Ok(())
    } else {
        Err(integer_width_error(
            span,
            expected,
            source.unwrap_or(B::INTEGER),
        ))
    }
}

/// 算術の項の中の整数の定数も、比較の幅に収まることを確かめる。
fn check_term_literals(term: &Term, width: B, span: Span) -> Result<(), Box<Diagnostic>> {
    match term {
        Term::Integer(value) => {
            if fits_integer_width(*value, width) {
                Ok(())
            } else {
                Err(integer_width_error(span, width, B::INTEGER))
            }
        }
        Term::Add(left, right) => {
            check_term_literals(left, width, span)?;
            check_term_literals(right, width, span)
        }
        Term::Neg(inner) | Term::Scale(_, inner) => check_term_literals(inner, width, span),
        Term::App { arguments, .. } => {
            for argument in arguments.iter().flatten() {
                check_term_literals(argument, width, span)?;
            }
            Ok(())
        }
        Term::Var(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..) => Ok(()),
    }
}

/// 算術の式の中の接尾辞付きのリテラルも、比較の幅と同じであることを確かめる。
fn check_expr_literal_widths(expr: &Expr, width: B, span: Span) -> Result<(), Box<Diagnostic>> {
    match expr {
        Expr::Paren(paren) => check_expr_literal_widths(&paren.inner, width, span),
        Expr::Lit(lit) => match &lit.lit {
            Literal::WidthInt { suffix, .. } => {
                let source = width_for_suffix(*suffix);
                if source == width {
                    Ok(())
                } else {
                    Err(integer_width_error(span, width, source))
                }
            }
            Literal::Int { .. }
            | Literal::Float(_)
            | Literal::WidthFloat { .. }
            | Literal::Decimal(_)
            | Literal::Str(_)
            | Literal::Char(_)
            | Literal::Bool(_) => Ok(()),
        },
        Expr::Unary(unary) if unary.op == UnOp::Neg => {
            check_expr_literal_widths(&unary.operand, width, span)
        }
        Expr::Binary(binary) if matches!(binary.op, BinOp::Add | BinOp::Sub | BinOp::Mul) => {
            check_expr_literal_widths(&binary.lhs, width, span)?;
            check_expr_literal_widths(&binary.rhs, width, span)
        }
        Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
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
        | Expr::Error(_) => Ok(()),
    }
}

fn integer_width_error(span: Span, expected: B, found: B) -> Box<Diagnostic> {
    Box::new(
        DiagBuilder::new(DiagCode::E0401)
            .arg("expected", expected.display_name().unwrap_or_default())
            .arg("found", found.display_name().unwrap_or_default())
            .arg("suffix", text::numeric_suffix(expected).unwrap_or_default())
            .primary(span)
            .help("numeric_width")
            .build(),
    )
}

fn lower_predicate_call(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    call: &CallExpr,
) -> PredResult {
    let Expr::Name(callee) = call.callee.as_ref() else {
        return Err(unsupported(call.span, text::REFINEMENT_FUNCTION_CALL));
    };
    let Some(binding) = binding_of(resolved, callee.id) else {
        return Err(internal("refinement call is not resolved"));
    };
    if let Some(info) = resolved.output.bindings.get(binding)
        && let BindingKind::Tester { constructor } = info.kind
    {
        let Some(argument) = checked_single_argument(call, crate::base::parameter_names::VALUE)?
        else {
            return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
        };
        let value = term(resolved, names, argument)?;
        if !names.constructor_receiver_ok(constructor, &value) {
            return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
        }
        let predicate = Pred::ConstructorIs {
            value,
            constructor: ConName::declared(constructor),
        };
        check_predicate_sorts(&predicate, names, call.span)?;
        return Ok(predicate);
    }
    let Some(full_name) = standard_name(resolved, binding) else {
        return Err(unsupported(call.span, text::REFINEMENT_FUNCTION_CALL));
    };
    let Some(kind) = predicate_call(full_name) else {
        return Err(unsupported(call.span, text::REFINEMENT_FUNCTION_CALL));
    };
    match kind {
        PredicateCall::Float { width, classes } => {
            let parameter = float_parameter(&width);
            let Some(argument) = checked_single_argument(call, parameter)? else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let value = term(resolved, names, argument)?;
            let predicate = float_class_predicate(width, classes, value);
            check_predicate_sorts(&predicate, names, call.span)?;
            Ok(predicate)
        }
        PredicateCall::CharactersIn => {
            let Some(arguments) = checked_named_arguments(call, &["text", "minimum", "maximum"])?
            else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let [text, minimum, maximum] = arguments.as_slice() else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let text_span = text.span();
            let text = lower(resolved, names, text)?;
            if term_sort(&text, names).is_none() {
                return Err(unsupported(text_span, text::REFINEMENT_NON_PREDICATE));
            }
            let Some(lo) = character_literal(minimum) else {
                return Err(unsupported(
                    minimum.span(),
                    text::REFINEMENT_CHARACTER_LITERAL,
                ));
            };
            let Some(hi) = character_literal(maximum) else {
                return Err(unsupported(
                    maximum.span(),
                    text::REFINEMENT_CHARACTER_LITERAL,
                ));
            };
            let predicate = Pred::CharactersIn { text, lo, hi };
            check_predicate_sorts(&predicate, names, call.span)?;
            Ok(predicate)
        }
        PredicateCall::PathMatches | PredicateCall::HostMatches => {
            let (kind, parameters) = match kind {
                PredicateCall::PathMatches => {
                    (crate::types::scope::Kind::Path, ["pattern", "path"])
                }
                PredicateCall::HostMatches => {
                    (crate::types::scope::Kind::Host, ["pattern", "host"])
                }
                PredicateCall::Float { .. }
                | PredicateCall::CharactersIn
                | PredicateCall::Matches
                | PredicateCall::IsPattern => {
                    return Err(internal("refinement member has no kind"));
                }
            };
            let Some(arguments) = checked_named_arguments(call, &parameters)? else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let [pattern, value] = arguments.as_slice() else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let Some(pattern_text) = string_literal(pattern) else {
                return Err(unsupported(
                    pattern.span(),
                    text::REFINEMENT_PATTERN_LITERAL,
                ));
            };
            let value = lower(resolved, names, value)?;
            let range = match kind {
                crate::types::scope::Kind::Path => {
                    if !pattern_text.starts_with('/') {
                        return Err(relative_pattern(pattern.span()));
                    }
                    let pattern = crate::types::scope::PathPattern::parse(pattern_text)
                        .map_err(|_| unsupported(pattern.span(), text::REFINEMENT_PATTERN))?;
                    crate::types::scope::Range::Path(pattern)
                }
                crate::types::scope::Kind::Host => {
                    let pattern = crate::types::scope::HostPattern::parse(pattern_text)
                        .map_err(|_| unsupported(pattern.span(), text::REFINEMENT_PATTERN))?;
                    crate::types::scope::Range::Host(pattern)
                }
                crate::types::scope::Kind::Endpoint => {
                    return Err(internal("refinement member has no endpoint range"));
                }
            };
            let predicate = Pred::Member { kind, value, range };
            check_predicate_sorts(&predicate, names, call.span)?;
            Ok(predicate)
        }
        PredicateCall::Matches => {
            let Some(arguments) = checked_named_arguments(call, &["text", "pattern"])? else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let [text, pattern] = arguments.as_slice() else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let text_span = text.span();
            let pattern_span = pattern.span();
            let text = lower(resolved, names, text)?;
            let pattern = lower_pattern(resolved, names, pattern, true)?;
            if term_sort(&text, names).is_none() {
                return Err(unsupported(text_span, text::REFINEMENT_NON_PREDICATE));
            }
            if term_sort(&pattern, names).is_none() {
                return Err(unsupported(pattern_span, text::REFINEMENT_NON_PREDICATE));
            }
            let predicate = Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: crate::types::refine::regex_match_app(text, pattern),
                right: Term::Boolean(true),
            };
            check_predicate_sorts(&predicate, names, call.span)?;
            Ok(predicate)
        }
        PredicateCall::IsPattern => {
            let Some(argument) = checked_single_argument(call, "text")? else {
                return Err(unsupported(call.span, text::REFINEMENT_PREDICATE_ARGUMENTS));
            };
            let argument_span = argument.span();
            let pattern = lower_pattern(resolved, names, argument, false)?;
            if term_sort(&pattern, names).is_none() {
                return Err(unsupported(argument_span, text::REFINEMENT_NON_PREDICATE));
            }
            let predicate = Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: crate::types::refine::regex_pattern_app(pattern),
                right: Term::Boolean(true),
            };
            check_predicate_sorts(&predicate, names, call.span)?;
            Ok(predicate)
        }
    }
}

/// パターンの引数を項へ写す。定数の文字列式は値を計算して `Term::String` にし、
/// 定数でない式（変数など）は通常の項の写しへ落とす。
fn lower_pattern(
    resolved: &ResolvedIndex<'_>,
    names: &dyn TermNames,
    expression: &Expr,
    check: bool,
) -> LowerResult {
    match names.pattern_string(expression) {
        super::consts::PatternString::Known { value, origins } => {
            if check {
                let mut arena = crate::string_pattern::RegexArena::new();
                if let Err(error) = crate::string_pattern::parse(&mut arena, &value) {
                    return Err(names.pattern_error(expression, &value, error, &origins));
                }
            }
            let term = Term::String(std::sync::Arc::from(value));
            names.record_pattern(&term, expression.span());
            Ok(term)
        }
        super::consts::PatternString::Unknown => {
            let term = term(resolved, names, expression)?;
            names.record_pattern(&term, expression.span());
            Ok(term)
        }
        super::consts::PatternString::BudgetExceeded | super::consts::PatternString::Invalid => {
            if names.pattern_failure_has_constant_diagnostic(expression) {
                let term = Term::String(std::sync::Arc::from(""));
                names.record_pattern(&term, expression.span());
                Ok(term)
            } else {
                Err(names.pattern_unknown(expression))
            }
        }
    }
}

/// 一引数の呼び出しのラベルを宣言の引数名と照合する。位置指定の引数はそのまま受ける。
fn checked_single_argument<'a>(
    call: &'a CallExpr,
    parameter: &str,
) -> Result<Option<&'a Expr>, Box<Diagnostic>> {
    if let [Arg::Named(named)] = call.args.as_slice()
        && named.name.text != parameter
    {
        return Err(named_argument_error(named, &[parameter], Some(parameter)));
    }
    Ok(single_argument(call))
}

/// 名前付きの呼び出しのラベルを宣言の引数名と照合する。未知のラベルがあれば E0451 にし、
/// 唯一の未知のラベルと唯一の未指定の引数名が対応するときは名札の置き換えの修正案を付ける。
fn checked_named_arguments<'a>(
    call: &'a CallExpr,
    parameters: &[&str],
) -> Result<Option<Vec<&'a Expr>>, Box<Diagnostic>> {
    let mut known: Vec<&str> = Vec::new();
    let mut unknown: Vec<&NamedArg> = Vec::new();
    for argument in &call.args {
        if let Arg::Named(named) = argument {
            if parameters.contains(&named.name.text.as_str()) {
                known.push(named.name.text.as_str());
            } else {
                unknown.push(named);
            }
        }
    }
    if let Some(first) = unknown.first() {
        let missing: Vec<&str> = parameters
            .iter()
            .copied()
            .filter(|parameter| !known.contains(parameter))
            .collect();
        let suggested = if unknown.len() == 1 && missing.len() == 1 {
            missing.first().copied()
        } else {
            None
        };
        return Err(named_argument_error(first, parameters, suggested));
    }
    Ok(named_arguments(call, parameters))
}

/// 未知の引数名の診断。宣言の引数名の一覧と、一意に決まるときの置き換えの編集を付ける。
fn named_argument_error(
    named: &NamedArg,
    parameters: &[&str],
    suggested: Option<&str>,
) -> Box<Diagnostic> {
    let names = parameters
        .iter()
        .map(|parameter| format!("`{parameter}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut diagnostic = DiagBuilder::new(DiagCode::E0451)
        .arg("name", &named.name.text)
        .arg("names", names)
        .primary(named.name.span)
        .note("available");
    if let Some(suggested) = suggested {
        diagnostic = diagnostic.arg("suggested", suggested).help_edits(
            "rename",
            vec![Edit {
                span: named.name.span,
                replacement: suggested.to_string(),
            }],
        );
    }
    Box::new(diagnostic.build())
}

/// 名前付きの引数を、宣言順の引数の並びへ戻す。二つ以上の引数は名前付きで書く
/// （設計書 01-02「Named arguments and function types」）。
fn named_arguments<'a>(call: &'a CallExpr, parameters: &[&str]) -> Option<Vec<&'a Expr>> {
    let mut slots: Vec<Option<&'a Expr>> = vec![None; parameters.len()];
    for argument in &call.args {
        let Arg::Named(named) = argument else {
            return None;
        };
        let index = parameters
            .iter()
            .position(|parameter| *parameter == named.name.text)?;
        let slot = slots.get_mut(index)?;
        if slot.is_some() {
            return None;
        }
        let ArgValue::Expr(value) = &named.value else {
            return None;
        };
        *slot = Some(value);
    }
    slots.into_iter().collect()
}

fn string_literal(expr: &Expr) -> Option<&str> {
    let mut cursor = expr;
    loop {
        if let Expr::Paren(paren) = cursor {
            cursor = &paren.inner;
            continue;
        }
        if let Expr::Lit(lit) = cursor {
            return match &lit.lit {
                Literal::Str(text) => Some(text.as_str()),
                Literal::Int { .. }
                | Literal::Float(_)
                | Literal::WidthInt { .. }
                | Literal::WidthFloat { .. }
                | Literal::Decimal(_)
                | Literal::Char(_)
                | Literal::Bool(_) => None,
            };
        }
        return None;
    }
}

fn character_literal(expr: &Expr) -> Option<char> {
    let mut cursor = expr;
    loop {
        if let Expr::Paren(paren) = cursor {
            cursor = &paren.inner;
            continue;
        }
        if let Expr::Lit(lit) = cursor {
            return match &lit.lit {
                Literal::Char(character) => Some(*character),
                Literal::Int { .. }
                | Literal::Float(_)
                | Literal::WidthInt { .. }
                | Literal::WidthFloat { .. }
                | Literal::Decimal(_)
                | Literal::Str(_)
                | Literal::Bool(_) => None,
            };
        }
        return None;
    }
}

/// 標準ライブラリの解決済みの宣言の完全名。
fn standard_name<'a>(resolved: &ResolvedIndex<'a>, binding: BindingId) -> Option<&'a str> {
    resolved.standard_name(binding)
}

enum PredicateCall {
    Float {
        width: FloatWidth,
        classes: &'static [FloatClass],
    },
    CharactersIn,
    PathMatches,
    HostMatches,
    Matches,
    IsPattern,
}

fn predicate_call(full_name: &str) -> Option<PredicateCall> {
    if let Some(rest) = full_name.strip_prefix("Benitoite.")
        && let Some((module, name)) = rest.split_once('.')
        && let Some((width, classes)) = float_classes_of(module, name)
    {
        return Some(PredicateCall::Float { width, classes });
    }
    match full_name {
        "Benitoite.String.charactersIn" => Some(PredicateCall::CharactersIn),
        "Benitoite.Scope.pathMatches" => Some(PredicateCall::PathMatches),
        "Benitoite.Scope.hostMatches" => Some(PredicateCall::HostMatches),
        "Benitoite.String.matches" => Some(PredicateCall::Matches),
        "Benitoite.String.isPattern" => Some(PredicateCall::IsPattern),
        _ => None,
    }
}

const FLOAT_NAN: &[FloatClass] = &[FloatClass::Nan];
const FLOAT_FINITE: &[FloatClass] = &[FloatClass::Finite];
const FLOAT_INFINITE: &[FloatClass] = &[FloatClass::PositiveInfinity, FloatClass::NegativeInfinity];
const FLOAT_POSITIVE_INFINITY: &[FloatClass] = &[FloatClass::PositiveInfinity];
const FLOAT_NEGATIVE_INFINITY: &[FloatClass] = &[FloatClass::NegativeInfinity];
const FLOAT_POSITIVE_ZERO: &[FloatClass] = &[FloatClass::PositiveZero];
const FLOAT_NEGATIVE_ZERO: &[FloatClass] = &[FloatClass::NegativeZero];

/// Float・Float32 の分類の名前の表。Lean の `floatClassesOf` と `floatWidthOf` の
/// 一対一の対応を、この一つの表に置く。
pub(crate) fn float_classes_of(
    module: &str,
    name: &str,
) -> Option<(FloatWidth, &'static [FloatClass])> {
    let width = match module {
        "Float" => FloatWidth::Binary64,
        "Float32" => FloatWidth::Binary32,
        _ => return None,
    };
    let classes = match name {
        "isNaN" => FLOAT_NAN,
        "isFinite" => FLOAT_FINITE,
        "isInfinite" => FLOAT_INFINITE,
        "isPositiveInfinity" => FLOAT_POSITIVE_INFINITY,
        "isNegativeInfinity" => FLOAT_NEGATIVE_INFINITY,
        "isPositiveZero" => FLOAT_POSITIVE_ZERO,
        "isNegativeZero" => FLOAT_NEGATIVE_ZERO,
        _ => return None,
    };
    Some((width, classes))
}

fn float_class_predicate(width: FloatWidth, classes: &'static [FloatClass], value: Term) -> Pred {
    let Some((last, rest)) = classes.split_last() else {
        return Pred::False;
    };
    let mut predicate = Pred::FloatClass {
        width: width.clone(),
        class: last.clone(),
        value: value.clone(),
    };
    for class in rest.iter().rev() {
        predicate = Pred::Or(
            Box::new(Pred::FloatClass {
                width: width.clone(),
                class: class.clone(),
                value: value.clone(),
            }),
            Box::new(predicate),
        );
    }
    predicate
}

/// リテラルを項へ写す。`negative` は直接付いた単項の `-` を表し、幅の検査に含める。
fn literal(literal: &Literal, negative: bool, span: Span) -> LowerResult {
    match literal {
        Literal::Int { radix, digits }
        | Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S64,
        } => integer_value(digits, *radix, negative, IntegerSuffix::S64, span),
        Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S8,
        } => integer_value(digits, *radix, negative, IntegerSuffix::S8, span),
        Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S16,
        } => integer_value(digits, *radix, negative, IntegerSuffix::S16, span),
        Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S32,
        } => integer_value(digits, *radix, negative, IntegerSuffix::S32, span),
        Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::U8,
        } => {
            if negative {
                return Err(negation_error(span, B::BYTE));
            }
            let value = u64::from_str_radix(digits, *radix)
                .ok()
                .and_then(|magnitude| u8::try_from(magnitude).ok());
            match value {
                Some(value) => Ok(Term::Integer(i128::from(value))),
                None => Err(width_error(DiagCode::E0446, B::BYTE, span)),
            }
        }
        Literal::WidthInt {
            radix,
            digits,
            suffix,
        } => {
            let ty = match suffix {
                IntegerSuffix::S8 => B::INTEGER8,
                IntegerSuffix::S16 => B::INTEGER16,
                IntegerSuffix::S32 => B::INTEGER32,
                IntegerSuffix::U8 => B::BYTE,
                IntegerSuffix::U16 => B::UNSIGNED_INTEGER16,
                IntegerSuffix::U32 => B::UNSIGNED_INTEGER32,
                IntegerSuffix::U64 => B::UNSIGNED_INTEGER64,
                IntegerSuffix::S64 => B::INTEGER,
            };
            if negative
                && matches!(
                    suffix,
                    IntegerSuffix::U8
                        | IntegerSuffix::U16
                        | IntegerSuffix::U32
                        | IntegerSuffix::U64
                )
            {
                return Err(negation_error(span, ty));
            }
            let Some(magnitude) = u64::from_str_radix(digits, *radix).ok() else {
                return Err(width_error(DiagCode::E0447, ty, span));
            };
            let value = i128::from(magnitude);
            let value = if negative {
                value.checked_neg()
            } else {
                Some(value)
            };
            let Some(value) = value else {
                return Err(width_error(DiagCode::E0447, ty, span));
            };
            let fits = match suffix {
                IntegerSuffix::S8 => i8::try_from(value).is_ok(),
                IntegerSuffix::S16 => i16::try_from(value).is_ok(),
                IntegerSuffix::S32 => i32::try_from(value).is_ok(),
                IntegerSuffix::U16 => u16::try_from(value).is_ok(),
                IntegerSuffix::U32 => u32::try_from(value).is_ok(),
                IntegerSuffix::U64 => u64::try_from(value).is_ok(),
                IntegerSuffix::S64 | IntegerSuffix::U8 => false,
            };
            if fits {
                Ok(Term::Integer(value))
            } else {
                Err(width_error(DiagCode::E0447, ty, span))
            }
        }
        Literal::Float(text)
        | Literal::WidthFloat {
            text,
            suffix: FloatSuffix::F64,
        } => {
            let value = text
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .map(|value| if negative { -value } else { value });
            match value {
                Some(value) => Ok(Term::Float64(value.to_bits())),
                None => Err(simple_error(DiagCode::E0409, span)),
            }
        }
        Literal::WidthFloat {
            text,
            suffix: FloatSuffix::F32,
        } => {
            let value = text
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite())
                .map(|value| if negative { -value } else { value });
            match value {
                Some(value) => Ok(Term::Float32(value.to_bits())),
                None => Err(simple_error(DiagCode::E0448, span)),
            }
        }
        Literal::Decimal(text) => {
            let value = crate::base::decimal::Decimal::parse_literal(text)
                .map(|value| if negative { value.negate() } else { value });
            let code = if text
                .split_once('.')
                .is_some_and(|(_, fraction)| fraction.len() > 28)
            {
                DiagCode::E0420
            } else {
                DiagCode::E0421
            };
            match value {
                Some(value) => Ok(Term::Decimal {
                    coefficient: value.mantissa(),
                    scale: u32::from(value.scale()),
                }),
                None => Err(simple_error(code, span)),
            }
        }
        Literal::Str(text) => {
            if negative {
                return Err(negation_error(span, B::STRING));
            }
            Ok(Term::String(std::sync::Arc::from(text.as_str())))
        }
        Literal::Char(character) => {
            if negative {
                return Err(negation_error(span, B::CHARACTER));
            }
            Ok(Term::Character(*character))
        }
        Literal::Bool(value) => {
            if negative {
                return Err(negation_error(span, B::BOOLEAN));
            }
            Ok(Term::Boolean(*value))
        }
    }
}

/// 符号付きの整数のリテラルを、幅込みで項にする。
fn integer_value(
    digits: &str,
    radix: u32,
    negative: bool,
    suffix: IntegerSuffix,
    span: Span,
) -> LowerResult {
    let (ty, code) = match suffix {
        IntegerSuffix::S8 => (B::INTEGER8, DiagCode::E0447),
        IntegerSuffix::S16 => (B::INTEGER16, DiagCode::E0447),
        IntegerSuffix::S32 => (B::INTEGER32, DiagCode::E0447),
        IntegerSuffix::S64 => (B::INTEGER, DiagCode::E0408),
        IntegerSuffix::U8 | IntegerSuffix::U16 | IntegerSuffix::U32 | IntegerSuffix::U64 => {
            (B::INTEGER, DiagCode::E0447)
        }
    };
    let Some(magnitude) = u64::from_str_radix(digits, radix).ok() else {
        return Err(width_error(code, ty, span));
    };
    let magnitude = i128::from(magnitude);
    let value = if negative {
        magnitude.checked_neg()
    } else {
        Some(magnitude)
    };
    let Some(value) = value else {
        return Err(width_error(code, ty, span));
    };
    let fits = match suffix {
        IntegerSuffix::S8 => i8::try_from(value).is_ok(),
        IntegerSuffix::S16 => i16::try_from(value).is_ok(),
        IntegerSuffix::S32 => i32::try_from(value).is_ok(),
        IntegerSuffix::S64 => i64::try_from(value).is_ok(),
        IntegerSuffix::U8 => u8::try_from(value).is_ok(),
        IntegerSuffix::U16 => u16::try_from(value).is_ok(),
        IntegerSuffix::U32 => u32::try_from(value).is_ok(),
        IntegerSuffix::U64 => u64::try_from(value).is_ok(),
    };
    if fits {
        Ok(Term::Integer(value))
    } else {
        Err(width_error(code, ty, span))
    }
}

fn single_argument(call: &CallExpr) -> Option<&Expr> {
    let [argument] = call.args.as_slice() else {
        return None;
    };
    argument.expr()
}

fn binding_of(resolved: &ResolvedIndex<'_>, node: crate::base::NodeId) -> Option<BindingId> {
    resolved.output.refs.get(node).copied()
}

/// measure の呼び出しの名前を、標準ライブラリの解決済みの宣言から引く。引数名も返す。
fn measure_of(resolved: &ResolvedIndex<'_>, binding: BindingId) -> Option<(Measure, &'static str)> {
    // 同じ束縛に複数の完全名があれば、完全名の昇順で最初に measure の名前であるものを使う。
    resolved
        .standard_names(binding)
        .iter()
        .find_map(|name| measure_name(name))
}

/// 標準ライブラリの measure の名前と宣言の引数名。Lean の `Measure` の構成子と同じ組にする。
fn measure_name(full_name: &str) -> Option<(Measure, &'static str)> {
    match full_name {
        "Benitoite.String.byteLength" => Some((Measure::StringBytes, "s")),
        "Benitoite.String.characterCount" => Some((Measure::StringCharacters, "s")),
        "Benitoite.List.length" => Some((Measure::ListLength, "xs")),
        "Benitoite.Bytes.length" => Some((Measure::BytesLength, "b")),
        "Benitoite.Map.size" => Some((Measure::MapSize, "m")),
        "Benitoite.Set.size" => Some((Measure::SetSize, "s")),
        "Benitoite.Character.toInteger" => Some((Measure::CharacterCode, "c")),
        _ => None,
    }
}

/// Float の分類の関数の宣言の引数名。
fn float_parameter(width: &FloatWidth) -> &'static str {
    match width {
        FloatWidth::Binary64 => "x",
        FloatWidth::Binary32 => "n",
    }
}

#[cold]
#[inline(never)]
fn unsupported(span: Span, reason: impl Into<String>) -> Box<Diagnostic> {
    Box::new(
        DiagBuilder::new(DiagCode::E0469)
            .arg("reason", reason)
            .primary(span)
            .build(),
    )
}

// 篩の中の pattern は起点を持たない絶対形だけである。起点からの相対形は、実行時に
// 起点の表と照らす At の入口（`Scope.checkPathInAt`）で確かめる（設計書 03-06「Scope」）。
#[cold]
#[inline(never)]
fn relative_pattern(span: Span) -> Box<Diagnostic> {
    Box::new(
        DiagBuilder::new(DiagCode::E0469)
            .arg("reason", text::REFINEMENT_RELATIVE_PATTERN)
            .primary(span)
            .help("relative_path")
            .build(),
    )
}

#[cold]
#[inline(never)]
fn nested_measure(span: Span) -> Box<Diagnostic> {
    Box::new(DiagBuilder::new(DiagCode::E0470).primary(span).build())
}

#[cold]
#[inline(never)]
fn operator_error(span: Span, op: BinOp) -> Box<Diagnostic> {
    let symbol = text::operator_spelling(crate::typeck::infer::OpName::Bin(op));
    unsupported(span, text::refinement_operator(symbol))
}

#[cold]
#[inline(never)]
fn negation_error(span: Span, ty: B) -> Box<Diagnostic> {
    let operation = text::operator_spelling(crate::typeck::infer::OpName::Un(UnOp::Neg));
    Box::new(
        DiagBuilder::new(DiagCode::E0405)
            .arg("op", operation)
            .arg("ty", ty.display_name().unwrap_or_default())
            .primary(span)
            .build(),
    )
}

#[cold]
#[inline(never)]
fn width_error(code: DiagCode, ty: B, span: Span) -> Box<Diagnostic> {
    let mut diagnostic = DiagBuilder::new(code).primary(span);
    if matches!(code, DiagCode::E0408 | DiagCode::E0446) {
        diagnostic = diagnostic.note("range");
    }
    if matches!(code, DiagCode::E0447) {
        let (minimum, maximum) = integer_range(ty);
        diagnostic = diagnostic
            .arg("ty", ty.display_name().unwrap_or_default())
            .arg("minimum", minimum)
            .arg("maximum", maximum)
            .note("range");
    }
    Box::new(diagnostic.build())
}

fn integer_range(ty: B) -> (String, String) {
    match ty {
        B::INTEGER8 => (i8::MIN.to_string(), i8::MAX.to_string()),
        B::INTEGER16 => (i16::MIN.to_string(), i16::MAX.to_string()),
        B::INTEGER32 => (i32::MIN.to_string(), i32::MAX.to_string()),
        B::UNSIGNED_INTEGER16 => (u16::MIN.to_string(), u16::MAX.to_string()),
        B::UNSIGNED_INTEGER32 => (u32::MIN.to_string(), u32::MAX.to_string()),
        B::UNSIGNED_INTEGER64 => (u64::MIN.to_string(), u64::MAX.to_string()),
        _ => (String::new(), String::new()),
    }
}

#[cold]
#[inline(never)]
fn simple_error(code: DiagCode, span: Span) -> Box<Diagnostic> {
    Box::new(DiagBuilder::new(code).primary(span).build())
}

#[cold]
#[inline(never)]
fn internal(message: &'static str) -> Box<Diagnostic> {
    Box::new(internal_diagnostic(
        "check",
        message,
        None,
        FaultThread::Stage,
    ))
}

/// 篩の述語に書けない式の理由。診断の型板の `{reason}` に埋める。
mod text {
    use crate::types::refine::Sort;

    pub(super) const REFINEMENT_EXPRESSION: &str = "this expression";
    pub(super) const REFINEMENT_FUNCTION_CALL: &str = "a function call";
    pub(super) const REFINEMENT_FUNCTION_VALUE: &str = "a function value";
    pub(super) const REFINEMENT_FIELD_VALUE: &str = "a field or measure used as a value";
    pub(super) const REFINEMENT_CONSTANT_VALUE: &str = "a constant";
    pub(super) const REFINEMENT_IF: &str = "an `if` expression";
    pub(super) const REFINEMENT_MATCH: &str = "a `match` expression";
    pub(super) const REFINEMENT_LAMBDA: &str = "a lambda";
    pub(super) const REFINEMENT_LOGIC: &str = "a logical connective";
    pub(super) const REFINEMENT_COMPARISON: &str = "a comparison";
    pub(super) const REFINEMENT_ONE_ARGUMENT: &str =
        "a call to a field or measure takes one argument";
    pub(super) const REFINEMENT_NON_PREDICATE: &str = "a value that is not a predicate";
    pub(super) const REFINEMENT_PREDICATE_ARGUMENTS: &str =
        "the arguments of this predicate do not match its contract";
    pub(super) const REFINEMENT_PATTERN_LITERAL: &str =
        "the pattern of this predicate must be a string literal";
    pub(super) const REFINEMENT_PATTERN: &str =
        "the pattern cannot be normalized to a closed absolute pattern";
    pub(super) const REFINEMENT_RELATIVE_PATTERN: &str = "a relative path pattern";
    pub(super) const REFINEMENT_CHARACTER_LITERAL: &str =
        "the bounds of this predicate must be character literals";

    pub(super) fn operator_spelling(op: crate::typeck::infer::OpName) -> &'static str {
        crate::typeck::text::operator_spelling(op)
    }

    pub(super) fn numeric_suffix(ty: crate::types::builtin::BuiltinTypeId) -> Option<&'static str> {
        crate::typeck::text::numeric_suffix(ty)
    }

    pub(super) fn sort_name(sort: &Sort) -> &'static str {
        match sort {
            Sort::Integer => "Integer",
            Sort::Character => "Character",
            Sort::Float64 => "Float",
            Sort::Float32 => "Float32",
            Sort::Decimal => "Decimal",
            Sort::Boolean => "Boolean",
            Sort::Unit => "Unit",
            Sort::String => "String",
            Sort::List => "List",
            Sort::Bytes => "Bytes",
            Sort::Map => "Map",
            Sort::Set => "Set",
            Sort::Data => "data",
            Sort::Target(kind) => match kind {
                crate::types::scope::Kind::Path => "Scope.PathIn",
                crate::types::scope::Kind::Host => "Scope.HostIn",
                crate::types::scope::Kind::Endpoint => "Scope.EndpointIn",
            },
        }
    }

    pub(super) fn refinement_operator(symbol: &str) -> String {
        format!("the operator `{symbol}`")
    }
}
