//! Decimal と Byte の命令（設計書 01-04「Decimal (first release)」「Byte (first release)」、
//! 02-08「Value representation」、02-07「Instructions」）。

use super::{Instr, NoGcCtx, Slot, Stop, Value, arithmetic, missing, read_one};
use benitoite_core::base::Decimal;

pub(super) fn constant<'e>(
    ctx: &mut NoGcCtx<'e>,
    mantissa: i128,
    scale: u8,
) -> Result<Value<'e>, Stop> {
    let d = Decimal::new(mantissa, scale).ok_or_else(|| missing("invalid Decimal constant"))?;
    Ok(ctx.alloc_decimal(d))
}

fn decimal_pair<'e>(
    window: &mut [Slot],
    ctx: &NoGcCtx<'e>,
    instr: Instr,
) -> Result<[Decimal; 2], Stop> {
    let [a, b] = super::read_pair(ctx, window, instr.b(), instr.c())?;
    Ok([
        ctx.decimal(a)
            .ok_or_else(|| missing("Decimal operand required"))?,
        ctx.decimal(b)
            .ok_or_else(|| missing("Decimal operand required"))?,
    ])
}

/// 単項の Decimal 演算を行う。種類の判定は呼び出し元の振り分けだけで行う。
#[inline(never)]
pub(super) fn negate<'e>(
    window: &mut [Slot],
    ctx: &mut NoGcCtx<'e>,
    instr: Instr,
) -> Result<Value<'e>, Stop> {
    let value = read_one(ctx, window, instr.b())?;
    let d = ctx
        .decimal(value)
        .ok_or_else(|| missing("Decimal operand required"))?;
    Ok(ctx.alloc_decimal(d.negate()))
}

/// 振り分けで選んだ Decimal の算術を、確保せずに読んだ被演算子へ適用する。
#[inline(never)]
pub(super) fn arithmetic<'e>(
    window: &mut [Slot],
    ctx: &mut NoGcCtx<'e>,
    instr: Instr,
    operation: impl FnOnce(
        Decimal,
        Decimal,
    ) -> Result<Decimal, benitoite_core::base::decimal::DecimalError>,
) -> Result<Value<'e>, Stop> {
    let [a, b] = decimal_pair(window, ctx, instr)?;
    let result = operation(a, b).map_err(arithmetic::decimal_error)?;
    Ok(ctx.alloc_decimal(result))
}

/// 振り分けで選んだ Decimal の比較を行う。
#[inline(never)]
pub(super) fn compare<'e>(
    window: &mut [Slot],
    ctx: &NoGcCtx<'e>,
    instr: Instr,
    operation: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<Value<'e>, Stop> {
    let [a, b] = decimal_pair(window, ctx, instr)?;
    Ok(Value::Bool(operation(a.cmp_num(b))))
}
