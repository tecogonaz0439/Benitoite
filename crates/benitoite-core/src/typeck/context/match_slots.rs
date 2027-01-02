//! 照合する値のスロットの位置（設計書 02-05「Value terms and binding relations」）。

use super::{HashMap, NodeId, ValueCtx, ValueCtxEntry};
use std::borrow::Cow;

#[cfg(test)]
mod tests;

fn slots(contexts: &[ValueCtx]) -> impl Iterator<Item = (NodeId, usize)> + '_ {
    contexts.iter().enumerate().filter_map(|(position, ctx)| {
        if let ValueCtxEntry::Arg { call, index: 0, .. } = &ctx.entry {
            Some((*call, position))
        } else {
            None
        }
    })
}

pub(super) struct Positions(Option<HashMap<NodeId, Vec<usize>>>);

impl Positions {
    pub(super) fn new(contexts: &[ValueCtx], count: usize) -> Self {
        // 少数の照合では表を作る方が遅い。Range の連続した照合で差が逆転する点を使う。
        if count < 20 {
            return Self(None);
        }
        let mut index: HashMap<NodeId, Vec<usize>> = HashMap::new();
        for (call, position) in slots(contexts) {
            index.entry(call).or_default().push(position);
        }
        Self(Some(index))
    }

    // 同じ呼び出しを再び調べる場合も、節の位置を登録順に全て返す。
    pub(super) fn get(&self, contexts: &[ValueCtx], call: NodeId) -> Cow<'_, [usize]> {
        match &self.0 {
            Some(index) => Cow::Borrowed(index.get(&call).map_or(&[], Vec::as_slice)),
            None => Cow::Owned(
                slots(contexts)
                    .filter_map(|(id, position)| (id == call).then_some(position))
                    .collect(),
            ),
        }
    }
}
