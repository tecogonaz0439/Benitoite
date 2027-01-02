//! 義務の位置から外側へ辿る値の文脈（設計書 02-05「Post-body checks」）。

use super::{ValueCtx, ValueCtxEntry, ValueCtxId};

#[cfg(test)]
mod tests;

// 除外する節は元の表の位置で指定する。鎖を辿った順の番号とは異なる。
pub(super) fn iter(
    contexts: &[ValueCtx],
    start: ValueCtxId,
) -> impl Iterator<Item = (usize, &ValueCtxEntry)> {
    let mut current = Some(start);
    std::iter::from_fn(move || {
        let index = usize::try_from(current.take()?.0).ok()?;
        let node = contexts.get(index)?;
        current = node.parent;
        Some((index, &node.entry))
    })
}
