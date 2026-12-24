//! マップと集合の定数の組み立て（設計書 02-07「Constant table」）。

use crate::runtime::heap::{Value, ValueCtx};
use crate::runtime::{Stop, map};

pub(super) fn map_constant<'e>(
    ctx: &mut ValueCtx<'e>,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    let (chunks, remainder) = args.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(invalid());
    }
    let pairs: Vec<_> = chunks.iter().map(|&[key, value]| (key, value)).collect();
    map::map_from_sorted(ctx, &pairs, "LOADK")
}
pub(super) fn set_constant<'e>(
    ctx: &mut ValueCtx<'e>,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    map::set_from_sorted(ctx, args, "LOADK")
}
fn invalid() -> Stop {
    Stop::Internal("map constant pair is incomplete".into())
}
