//! 層のセルを変数の番号順、型の位置順に割り当てる（設計書 02-05「Determining refinement layers」）。

use super::{Class, LayerState, Owner, flatten};
use std::ops::Range;

#[cfg(test)]
mod tests;

/// 所有者ごとのセル番号の半開区間。芯がそろうまではどの所有者にもセルがない。
#[derive(Default)]
pub(super) struct Cells(Vec<Range<usize>>);

impl LayerState {
    pub(super) fn assign_cells(&mut self) {
        debug_assert!(self.cells.0.is_empty() && self.classes.is_empty());
        self.cells.0.reserve(self.shapes.len());
        // shapes は vars の全ての番号を昇順に持つ。類を結んでもセル番号は変えない。
        for (Owner::Variable(variable), shape) in &self.shapes {
            debug_assert_eq!(usize::try_from(*variable), Ok(self.cells.0.len()));
            let start = self.classes.len();
            for _ in 0..flatten(shape).len() {
                self.classes.push(Class {
                    parent: self.classes.len(),
                    ..Class::default()
                });
            }
            self.cells.0.push(start..self.classes.len());
        }
    }
}

impl Cells {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn ids(&self, Owner::Variable(variable): Owner) -> Range<usize> {
        usize::try_from(variable)
            .ok()
            .and_then(|index| self.0.get(index))
            .cloned()
            .unwrap_or_default()
    }

    pub(super) fn get(&self, owner: Owner, position: usize) -> Option<usize> {
        self.ids(owner).nth(position)
    }

    /// 類の先頭を選ぶときも割り当てと同じ順に読む。
    pub(super) fn iter(&self) -> impl Iterator<Item = ((Owner, usize), usize)> + '_ {
        (0..=u32::MAX).zip(&self.0).flat_map(|(variable, ids)| {
            ids.clone()
                .enumerate()
                .map(move |(position, id)| ((Owner::Variable(variable), position), id))
        })
    }
}
