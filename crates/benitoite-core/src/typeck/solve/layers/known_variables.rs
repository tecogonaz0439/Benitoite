//! 固定の層を既に与えた変数を、芯の同値類ではなく変数自身の番号で区別する。

use super::ITy;

#[cfg(test)]
mod tests;

pub(super) struct KnownVariables(Vec<bool>);

impl KnownVariables {
    pub(super) fn new(count: usize) -> Self {
        Self(vec![false; count])
    }

    pub(super) fn mark(&mut self, ty: &ITy) {
        if let ITy::Var(variable) = ty
            && let Ok(index) = usize::try_from(variable.0)
            && let Some(mark) = self.0.get_mut(index)
        {
            *mark = true;
        }
    }

    pub(super) fn contains(&self, index: usize) -> bool {
        self.0.get(index).copied().unwrap_or(false)
    }
}
