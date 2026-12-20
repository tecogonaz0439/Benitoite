//! 型の述語に書いた定数の式の書き出し。

use super::super::exchange::{Required, Surface, bin_name, constant, tagged};
use benitoite_core::base::NodeId;
use benitoite_core::builtin_catalog::{self, table};
use benitoite_core::pipeline::CheckedProgram;
use benitoite_core::resolve::BindingKind;
use benitoite_core::syntax::ast as a;
use benitoite_core::syntax::token::{FloatSuffix, IntegerSuffix};
use benitoite_core::types::builtin::{BuiltinTypeId, RangeIndex};
use benitoite_core::types::{ConstValue, Ty, TyCon};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn literal_builtin(l: &a::Literal) -> BuiltinTypeId {
    match l {
        a::Literal::Int { .. } => BuiltinTypeId::INTEGER,
        a::Literal::Float(_) => BuiltinTypeId::FLOAT,
        a::Literal::WidthInt { suffix, .. } => match suffix {
            IntegerSuffix::S8 => BuiltinTypeId::INTEGER8,
            IntegerSuffix::S16 => BuiltinTypeId::INTEGER16,
            IntegerSuffix::S32 => BuiltinTypeId::INTEGER32,
            IntegerSuffix::S64 => BuiltinTypeId::INTEGER,
            IntegerSuffix::U8 => BuiltinTypeId::BYTE,
            IntegerSuffix::U16 => BuiltinTypeId::UNSIGNED_INTEGER16,
            IntegerSuffix::U32 => BuiltinTypeId::UNSIGNED_INTEGER32,
            IntegerSuffix::U64 => BuiltinTypeId::UNSIGNED_INTEGER64,
        },
        a::Literal::WidthFloat { suffix, .. } => match suffix {
            FloatSuffix::F32 => BuiltinTypeId::FLOAT32,
            FloatSuffix::F64 => BuiltinTypeId::FLOAT,
        },
        a::Literal::Decimal(_) => BuiltinTypeId::DECIMAL,
        a::Literal::Str(_) => BuiltinTypeId::STRING,
        a::Literal::Char(_) => BuiltinTypeId::CHARACTER,
        a::Literal::Bool(_) => BuiltinTypeId::BOOLEAN,
    }
}

fn literal_under_parens(mut e: &a::Expr) -> Option<&a::LitExpr> {
    loop {
        match e {
            a::Expr::Paren(paren) => e = &paren.inner,
            a::Expr::Lit(lit) => return Some(lit),
            a::Expr::Interp(_)
            | a::Expr::Name(_)
            | a::Expr::Unit(_)
            | a::Expr::List(_)
            | a::Expr::Call(_)
            | a::Expr::Record(_)
            | a::Expr::Binary(_)
            | a::Expr::Unary(_)
            | a::Expr::Pipe(_)
            | a::Expr::If(_)
            | a::Expr::Match(_)
            | a::Expr::Lambda(_)
            | a::Expr::Return(_)
            | a::Expr::Try(_)
            | a::Expr::Block(_)
            | a::Expr::Lazy(_)
            | a::Expr::With(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_)
            | a::Expr::Error(_) => return None,
        }
    }
}

fn constant_literal(l: &a::Literal, negative: bool) -> Result<ConstValue, String> {
    let unavailable = || "pattern constant literal is not representable".to_owned();
    Ok(match l {
        a::Literal::Str(s) => {
            if negative {
                return Err(unavailable());
            }
            ConstValue::String(s.clone())
        }
        a::Literal::Char(c) => {
            if negative {
                return Err(unavailable());
            }
            ConstValue::Character(*c)
        }
        a::Literal::Bool(b) => {
            if negative {
                return Err(unavailable());
            }
            ConstValue::Boolean(*b)
        }
        a::Literal::Int { radix, digits }
        | a::Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::S64,
        } => {
            let magnitude = u64::from_str_radix(digits, *radix).map_err(|_| unavailable())?;
            let value = if negative {
                if magnitude == 1_u64 << 63 {
                    i64::MIN
                } else {
                    i64::try_from(magnitude)
                        .ok()
                        .and_then(i64::checked_neg)
                        .ok_or_else(unavailable)?
                }
            } else {
                i64::try_from(magnitude).map_err(|_| unavailable())?
            };
            ConstValue::Integer(value)
        }
        a::Literal::Float(s)
        | a::Literal::WidthFloat {
            text: s,
            suffix: FloatSuffix::F64,
        } => {
            let value = s
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(unavailable)?;
            ConstValue::Float(if negative { -value } else { value })
        }
        a::Literal::WidthInt {
            radix,
            digits,
            suffix: IntegerSuffix::U8,
        } => {
            if negative {
                return Err(unavailable());
            }
            let value = u64::from_str_radix(digits, *radix)
                .ok()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(unavailable)?;
            ConstValue::Byte(value)
        }
        a::Literal::WidthInt {
            radix,
            digits,
            suffix,
        } => {
            let magnitude = u64::from_str_radix(digits, *radix).map_err(|_| unavailable())?;
            let signed = if negative {
                if magnitude == 1_u64 << 63 {
                    Some(i128::from(i64::MIN))
                } else {
                    i128::from(magnitude).checked_neg()
                }
            } else {
                Some(i128::from(magnitude))
            };
            match suffix {
                IntegerSuffix::S8 => ConstValue::Integer8(
                    signed
                        .and_then(|n| i8::try_from(n).ok())
                        .ok_or_else(unavailable)?,
                ),
                IntegerSuffix::S16 => ConstValue::Integer16(
                    signed
                        .and_then(|n| i16::try_from(n).ok())
                        .ok_or_else(unavailable)?,
                ),
                IntegerSuffix::S32 => ConstValue::Integer32(
                    signed
                        .and_then(|n| i32::try_from(n).ok())
                        .ok_or_else(unavailable)?,
                ),
                IntegerSuffix::U16 => {
                    if negative {
                        return Err(unavailable());
                    }
                    ConstValue::UnsignedInteger16(
                        u16::try_from(magnitude).map_err(|_| unavailable())?,
                    )
                }
                IntegerSuffix::U32 => {
                    if negative {
                        return Err(unavailable());
                    }
                    ConstValue::UnsignedInteger32(
                        u32::try_from(magnitude).map_err(|_| unavailable())?,
                    )
                }
                IntegerSuffix::U64 => {
                    if negative {
                        return Err(unavailable());
                    }
                    ConstValue::UnsignedInteger64(magnitude)
                }
                IntegerSuffix::S64 | IntegerSuffix::U8 => return Err(unavailable()),
            }
        }
        a::Literal::WidthFloat {
            suffix: FloatSuffix::F32,
            text,
        } => {
            let value = text
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(unavailable)?;
            ConstValue::Float32(if negative { -value } else { value })
        }
        a::Literal::Decimal(s) => {
            let value = benitoite_core::base::Decimal::parse_literal(s)
                .map(|v| if negative { v.negate() } else { v })
                .ok_or_else(unavailable)?;
            ConstValue::Decimal(value)
        }
    })
}

type PatternConstantExprs<'a> = BTreeMap<NodeId, &'a a::Expr>;

fn pattern_constant_expressions<'a>(p: &'a CheckedProgram) -> PatternConstantExprs<'a> {
    let mut found = BTreeMap::new();
    for module in &p.asts {
        if let Some(uses) = &module.file_uses {
            index_uses(uses, &mut found);
        }
        for decl in &module.decls {
            index_item(&decl.item, &mut found);
        }
    }
    found
}

fn index_item<'a>(item: &'a a::Item, out: &mut PatternConstantExprs<'a>) {
    match item {
        a::Item::Fn(f) => {
            for param in &f.params {
                if let Some(ty) = &param.ty {
                    index_type(ty, out);
                }
            }
            index_type(&f.ret, out);
            if let Some(uses) = &f.uses {
                index_uses(uses, out);
            }
            if let Some(body) = &f.body {
                index_block(body, out, false);
            }
        }
        a::Item::Const(c) => {
            index_type(&c.ty, out);
            index_expr(&c.value, out, false);
        }
        a::Item::Data(d) => {
            for variant in &d.variants {
                for field in &variant.fields {
                    index_type(field, out);
                }
            }
        }
        a::Item::Alias(alias) => {
            for param in &alias.value_params {
                if let Some(ty) = &param.ty {
                    index_type(ty, out);
                }
            }
            index_type(&alias.ty, out);
        }
        a::Item::Record(record) => {
            for field in &record.fields {
                index_type(&field.ty, out);
            }
        }
        a::Item::Trait(trait_decl) => {
            for method in &trait_decl.methods {
                for param in &method.params {
                    if let Some(ty) = &param.ty {
                        index_type(ty, out);
                    }
                }
                index_type(&method.ret, out);
                if let Some(uses) = &method.uses {
                    index_uses(uses, out);
                }
            }
        }
        a::Item::Effect(effect) => {
            for op in &effect.ops {
                for param in &op.params {
                    if let Some(ty) = &param.ty {
                        index_type(ty, out);
                    }
                }
                index_type(&op.ret, out);
            }
        }
        a::Item::Impl(implementation) => {
            index_type(&implementation.target, out);
            for function in &implementation.fns {
                for param in &function.decl.params {
                    if let Some(ty) = &param.ty {
                        index_type(ty, out);
                    }
                }
                index_type(&function.decl.ret, out);
                if let Some(uses) = &function.decl.uses {
                    index_uses(uses, out);
                }
                if let Some(body) = &function.decl.body {
                    index_block(body, out, false);
                }
            }
        }
        a::Item::ExternalType(_) | a::Item::Error(_) => {}
    }
}

fn index_uses<'a>(uses: &'a a::UsesList, out: &mut PatternConstantExprs<'a>) {
    for effect in &uses.effects {
        if let Some(args) = &effect.args {
            for ty in args {
                index_type(ty, out);
            }
        }
    }
}

fn index_type<'a>(ty: &'a a::TypeExpr, out: &mut PatternConstantExprs<'a>) {
    match ty {
        a::TypeExpr::Named(named) => {
            for arg in &named.args {
                index_type(arg, out);
            }
            if let Some(args) = &named.value_args {
                for arg in args {
                    index_arg(arg, out, false);
                }
            }
        }
        a::TypeExpr::Fn(function) => {
            for param in &function.params {
                index_type(param, out);
            }
            index_type(&function.ret, out);
            if let Some(uses) = &function.uses {
                index_uses(uses, out);
            }
        }
        a::TypeExpr::Paren(paren) => index_type(&paren.inner, out),
        a::TypeExpr::Refined(refined) => {
            index_type(&refined.base, out);
            index_expr(&refined.pred, out, true);
        }
        a::TypeExpr::Error(_) => {}
    }
}

fn index_arg<'a>(arg: &'a a::Arg, out: &mut PatternConstantExprs<'a>, index: bool) {
    match arg {
        a::Arg::Expr(expr) => index_expr(expr, out, index),
        a::Arg::Named(named) => {
            if let a::ArgValue::Expr(expr) = &named.value {
                index_expr(expr, out, index);
            }
        }
        a::Arg::Placeholder(_) => {}
    }
}

fn index_block<'a>(block: &'a a::Block, out: &mut PatternConstantExprs<'a>, index: bool) {
    for stmt in &block.stmts {
        match stmt {
            a::Stmt::Bind(bind) => {
                if let Some(ty) = &bind.ty {
                    index_type(ty, out);
                }
                index_expr(&bind.value, out, index);
            }
            a::Stmt::Expr(expr) => index_expr(expr, out, index),
            a::Stmt::Error(_) => {}
        }
    }
}

fn index_expr<'a>(e: &'a a::Expr, out: &mut PatternConstantExprs<'a>, index: bool) {
    if index {
        out.insert(e.id(), e);
    }
    match e {
        a::Expr::Lit(_) | a::Expr::Unit(_) | a::Expr::Name(_) | a::Expr::Error(_) => {}
        a::Expr::Paren(paren) => index_expr(&paren.inner, out, index),
        a::Expr::List(list) => {
            for elem in &list.elems {
                match elem {
                    a::ListElem::Expr(expr) => index_expr(expr, out, index),
                    a::ListElem::Spread(spread) => index_expr(&spread.expr, out, index),
                }
            }
        }
        a::Expr::Call(call) => {
            index_expr(&call.callee, out, index);
            for arg in &call.args {
                index_arg(arg, out, index);
            }
        }
        a::Expr::Record(record) => {
            if let Some(base) = &record.base {
                index_expr(base, out, index);
            }
            for field in &record.fields {
                index_expr(&field.value, out, index);
            }
        }
        a::Expr::Binary(binary) => {
            index_expr(&binary.lhs, out, index);
            index_expr(&binary.rhs, out, index);
        }
        a::Expr::Unary(unary) => index_expr(&unary.operand, out, index),
        a::Expr::Pipe(pipe) => {
            index_expr(&pipe.lhs, out, index);
            index_expr(&pipe.rhs, out, index);
        }
        a::Expr::If(if_expr) => {
            index_if(if_expr, out, index);
        }
        a::Expr::Match(matched) => {
            index_expr(&matched.scrutinee, out, index);
            for arm in &matched.arms {
                if let Some(guard) = &arm.guard {
                    index_expr(guard, out, index);
                }
                index_block(&arm.body, out, index);
            }
        }
        a::Expr::Lambda(lambda) => {
            for param in &lambda.params {
                if let Some(ty) = &param.ty {
                    index_type(ty, out);
                }
            }
            if let Some(ret) = &lambda.ret {
                index_type(ret, out);
            }
            if let Some(uses) = &lambda.uses {
                index_uses(uses, out);
            }
            index_block(&lambda.body, out, index);
        }
        a::Expr::Return(ret) => index_expr(&ret.value, out, index),
        a::Expr::Try(tried) => {
            index_expr(&tried.value, out, index);
            if let a::TryAction::Die {
                message: Some(message),
                ..
            } = &tried.action
            {
                index_expr(message, out, index);
            }
        }
        a::Expr::Block(block) => index_block(&block.body, out, index),
        a::Expr::Lazy(lazy) => index_block(&lazy.body, out, index),
        a::Expr::With(with) => {
            for bind in &with.binds {
                index_expr(&bind.value, out, index);
            }
            index_block(&with.body, out, index);
        }
        a::Expr::Handle(handle) => {
            index_block(&handle.body, out, index);
            for clause in &handle.clauses {
                index_block(&clause.body, out, index);
            }
        }
        a::Expr::Resume(resume) => index_expr(&resume.value, out, index),
        a::Expr::Interp(interp) => {
            for segment in &interp.segments {
                index_expr(&segment.expr, out, index);
            }
        }
    }
}

fn index_if<'a>(if_expr: &'a a::IfExpr, out: &mut PatternConstantExprs<'a>, index: bool) {
    index_expr(&if_expr.cond, out, index);
    index_block(&if_expr.then_block, out, index);
    if let Some(branch) = &if_expr.else_branch {
        match branch {
            a::ElseBranch::Block(block) => index_block(block, out, index),
            a::ElseBranch::If(nested) => index_if(nested, out, index),
        }
    }
}

/// 型の述語に書いた定数の式と値を、元のソースの順（式のノード番号の順）に並べる。
pub(crate) fn pattern_constants_json(p: &CheckedProgram) -> Result<Vec<Value>, String> {
    let expressions = pattern_constant_expressions(p);
    let mut rows = Vec::new();
    for (id, value) in p.types.predicate_pattern_constants.iter() {
        let expression = expressions
            .get(&id)
            .ok_or_else(|| format!("missing pattern constant expression: {id:?}"))?;
        let mut surface = Surface::new(p, None, Vec::new());
        surface.closed_constant = true;
        let inner = surface.pattern_constant_expr(expression)?;
        rows.push(json!({"inner":inner,"value":value.as_ref()}));
    }
    Ok(rows)
}

impl Surface<'_> {
    /// 型の述語に書いた定数の文字列式を、通常の式と同じ形で書き出す。
    /// ここに現れる式は型検査で値の計算にだけ使うので、式の型の表を引かずに型を求める。
    fn pattern_constant_expr(&mut self, e: &a::Expr) -> Result<Value, String> {
        match e {
            a::Expr::Lit(lit) => {
                let value = constant_literal(&lit.lit, false)?;
                Ok(tagged("literal", json!({"value":constant(&value)?})))
            }
            a::Expr::Unit(_) => Ok(json!("unit")),
            a::Expr::Paren(paren) => Ok(tagged(
                "paren",
                json!({"inner":self.pattern_constant_expr(&paren.inner)?}),
            )),
            a::Expr::Name(name) => self.name(name, &[]),
            a::Expr::Unary(unary) if unary.op == a::UnOp::Neg => {
                if let Some(lit) = literal_under_parens(&unary.operand) {
                    let value = constant_literal(&lit.lit, true)?;
                    return match &lit.lit {
                        a::Literal::Decimal(_) => {
                            let ConstValue::Decimal(decimal) = value else {
                                return Err("pattern constant Decimal negation".to_owned());
                            };
                            let positive = decimal.negate();
                            Ok(tagged(
                                "negDecimal",
                                json!({"mantissa":positive.mantissa().to_string(),
                                    "scale":positive.scale()}),
                            ))
                        }
                        a::Literal::Float(_)
                        | a::Literal::WidthFloat {
                            suffix: FloatSuffix::F64,
                            ..
                        } => {
                            let ConstValue::Float(value) = value else {
                                return Err("pattern constant Float negation".to_owned());
                            };
                            Ok(tagged(
                                "negFloat",
                                json!({"bits":value.to_bits().to_string()}),
                            ))
                        }
                        a::Literal::WidthFloat {
                            suffix: FloatSuffix::F32,
                            ..
                        } => {
                            let ConstValue::Float32(value) = value else {
                                return Err("pattern constant Float32 negation".to_owned());
                            };
                            Ok(tagged("negFloat32", json!({"bits":value.to_bits()})))
                        }
                        a::Literal::WidthInt {
                            suffix: IntegerSuffix::S8,
                            ..
                        } => {
                            let ConstValue::Integer8(value) = value else {
                                return Err("pattern constant Integer8 negation".to_owned());
                            };
                            Ok(tagged(
                                "negInteger8",
                                json!({"magnitude":value.unsigned_abs()}),
                            ))
                        }
                        a::Literal::WidthInt {
                            suffix: IntegerSuffix::S16,
                            ..
                        } => {
                            let ConstValue::Integer16(value) = value else {
                                return Err("pattern constant Integer16 negation".to_owned());
                            };
                            Ok(tagged(
                                "negInteger16",
                                json!({"magnitude":value.unsigned_abs()}),
                            ))
                        }
                        a::Literal::WidthInt {
                            suffix: IntegerSuffix::S32,
                            ..
                        } => {
                            let ConstValue::Integer32(value) = value else {
                                return Err("pattern constant Integer32 negation".to_owned());
                            };
                            Ok(tagged(
                                "negInteger32",
                                json!({"magnitude":value.unsigned_abs()}),
                            ))
                        }
                        a::Literal::Int { .. }
                        | a::Literal::WidthInt { .. }
                        | a::Literal::Str(_)
                        | a::Literal::Char(_)
                        | a::Literal::Bool(_) => {
                            Ok(tagged("literal", json!({"value":constant(&value)?})))
                        }
                    };
                }
                let operand_ty = self.pattern_constant_type(&unary.operand)?.base().clone();
                let operand = self.ty(&operand_ty)?;
                let inner = self.pattern_constant_expr(&unary.operand)?;
                Ok(tagged("neg", json!({"operand":operand,"inner":inner})))
            }
            a::Expr::Binary(binary) => {
                let lhs = self.pattern_constant_expr(&binary.lhs)?;
                let rhs = self.pattern_constant_expr(&binary.rhs)?;
                let operand_ty = self.pattern_constant_type(&binary.lhs)?.base().clone();
                let operand = self.ty(&operand_ty)?;
                Ok(tagged(
                    "binary",
                    json!({"op":bin_name(binary.op),"operand":operand,"lhs":lhs,"rhs":rhs}),
                ))
            }
            a::Expr::Interp(interp) => {
                let mut parts = vec![tagged("text", json!({"value":interp.head}))];
                let mut es = Vec::new();
                let mut converters = Vec::new();
                for segment in &interp.segments {
                    es.push(self.pattern_constant_expr(&segment.expr)?);
                    let ty = self.pattern_constant_type(&segment.expr)?.base().clone();
                    let Ty::Con(TyCon::Builtin(b), args, _) = &ty else {
                        return Err(format!("non-basic interpolation type: {ty:?}"));
                    };
                    if !args.is_empty() {
                        return Err("pattern constant interpolation arguments".to_owned());
                    }
                    if let Some(spec) = &segment.format {
                        use a::{FormatAlign as A, FormatKind as K, FormatSign as S};
                        let kind = match spec.kind {
                            K::Default => "default",
                            K::D => "d",
                            K::B => "b",
                            K::O => "o",
                            K::X => "x",
                            K::UpperX => "X",
                            K::F => "f",
                            K::S => "s",
                            K::C => "c",
                        };
                        let align = match spec.align {
                            A::Default => "default",
                            A::Left => "left",
                            A::Right => "right",
                            A::Center => "center",
                        };
                        let sign = match spec.sign {
                            S::Default => "default",
                            S::Plus => "plus",
                        };
                        let (_, name) = table::FORMAT
                            .iter()
                            .find(|(t, _)| t == b)
                            .required("pattern constant formatted interpolation")?;
                        parts.push(tagged(
                            "formatted",
                            json!({"ty":self.ty(&ty)?,"spec":{
                            "kind":kind,"align":align,"sign":sign,"alternate":spec.alternate,
                            "zero":spec.zero,"width":spec.width,"precision":spec.precision}}),
                        ));
                        converters.push(tagged(
                            "primName",
                            json!({"name":name,"tys":[],"effs":[],"ranges":[]}),
                        ));
                    } else if *b == BuiltinTypeId::STRING {
                        parts.push(json!("stringExpr"));
                    } else {
                        let id = table::interpolation_builtin(*b)
                            .required("pattern constant interpolation")?;
                        let name = builtin_catalog::builtin_decl(id)
                            .required("pattern constant interpolation")?
                            .name;
                        parts.push(tagged("converted", json!({"ty":self.ty(&ty)?})));
                        converters.push(tagged(
                            "primName",
                            json!({"name":name,"tys":[],"effs":[],"ranges":[]}),
                        ));
                    }
                    parts.push(tagged("text", json!({"value":segment.tail})));
                }
                Ok(tagged(
                    "interpolation",
                    json!({"parts":parts,"es":es,"converters":converters}),
                ))
            }
            a::Expr::Error(error) => Err(format!(
                "pattern constant error expression: {:?}",
                error.span
            )),
            a::Expr::List(_)
            | a::Expr::Call(_)
            | a::Expr::Record(_)
            | a::Expr::Unary(_)
            | a::Expr::Pipe(_)
            | a::Expr::If(_)
            | a::Expr::Match(_)
            | a::Expr::Lambda(_)
            | a::Expr::Return(_)
            | a::Expr::Try(_)
            | a::Expr::Block(_)
            | a::Expr::Lazy(_)
            | a::Expr::With(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_) => Err("unexpected expression in a pattern constant".to_owned()),
        }
    }
    fn pattern_constant_type(&self, e: &a::Expr) -> Result<Ty, String> {
        let builtin = |id| Ty::Con(TyCon::Builtin(id), Vec::new(), RangeIndex::TOP);
        match e {
            a::Expr::Paren(paren) => self.pattern_constant_type(&paren.inner),
            a::Expr::Lit(lit) => Ok(builtin(literal_builtin(&lit.lit))),
            a::Expr::Unit(_) => Ok(builtin(BuiltinTypeId::UNIT)),
            a::Expr::Interp(_) => Ok(builtin(BuiltinTypeId::STRING)),
            a::Expr::Name(name) => {
                let binding = self.reference(name.id)?;
                let info = self
                    .p
                    .resolved
                    .bindings
                    .get(binding)
                    .required("pattern constant name binding")?;
                if matches!(info.kind, BindingKind::Const) {
                    return Ok(self
                        .p
                        .types
                        .decl_types
                        .get(binding)
                        .required("pattern constant name type")?
                        .ret
                        .base()
                        .clone());
                }
                Err("pattern constant name is not a constant".to_owned())
            }
            a::Expr::Unary(unary) => self.pattern_constant_type(&unary.operand),
            a::Expr::Binary(binary) => self.pattern_constant_type(&binary.lhs),
            a::Expr::List(_)
            | a::Expr::Call(_)
            | a::Expr::Record(_)
            | a::Expr::Pipe(_)
            | a::Expr::If(_)
            | a::Expr::Match(_)
            | a::Expr::Lambda(_)
            | a::Expr::Return(_)
            | a::Expr::Try(_)
            | a::Expr::Block(_)
            | a::Expr::Lazy(_)
            | a::Expr::With(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_)
            | a::Expr::Error(_) => self
                .p
                .types
                .expr_types
                .get(e.id())
                .map(|ty| ty.base().clone())
                .required("pattern constant expression type"),
        }
    }
}
