//! 未対応の葉と幅付き字句（設計書 01-12「Budgeted expressions and flow for interval analysis」）。

use super::*;
use crate::typeck::interval::input::SurfaceForm;

impl Approx {
    pub(super) fn unknown_leaf() -> Self {
        Self {
            unsupported: true,
            ..Self::any_value()
        }
    }

    pub(super) fn unknown_form(form: SurfaceForm) -> Self {
        if form.childless_value() {
            Self::unknown_leaf()
        } else {
            Self::unknown()
        }
    }

    // Lean の widthLiteral と同じく値域外を Bottom に正規化せず、正常値だけを未知にする。
    pub(super) fn width_literal(kind: IntKind, value: i128) -> Self {
        if kind.min() <= value && value <= kind.max() {
            Self::integer_kind(kind, Interval::normalize_kind(kind, value, value))
        } else {
            Self::unknown_leaf()
        }
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn unknown_value(&self, node: NodeId) -> Result<Approx, IdentityStop> {
        let index =
            usize::try_from(self.current_occurrence).map_err(|_| IdentityStop::NumberOverflow)?;
        let occurrence = self
            .identity
            .occurrences
            .get(index)
            .ok_or(IdentityStop::Unmapped(node))?;
        Ok(Approx::unknown_form(occurrence.form))
    }
}

#[cfg(test)]
mod tests;
