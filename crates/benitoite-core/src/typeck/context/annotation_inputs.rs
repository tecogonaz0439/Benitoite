//! 本体の型注釈から読む局所の値（設計書 02-05「Declaration checks」）。

use super::{BindingId, Body, ITy, Sort, Ty, ValueContext, itu_sort_width_head};
use crate::resolve::BindingKind;
use crate::syntax::ast::{Expr, TypeExpr};
use crate::types::builtin::BuiltinTypeId;
use std::collections::{BTreeMap, btree_map::Entry};

#[cfg(test)]
mod tests;

impl Body<'_, '_> {
    pub(super) fn annotation_entry(
        &self,
        binding: BindingId,
        ty: &ITy,
    ) -> (BindingId, Ty, Option<Sort>, bool) {
        // 未解決のパターンの型変数ではなく、記録済みの右辺又は宣言の型を読む。
        let ty = self.annotation_source_type(ty);
        // 未確定の型変数は finalize すると Unit になる。先に sort を求め、
        // sort が無い場合も束縛を残して、観測した位置で E0469 を報告する。
        let sort = itu_sort_width_head(&self.solver, &ty).map(|(sort, _)| sort);
        let ty = self.solver.finalize(&ty, self.decls.resolved);
        (binding, ty, sort, true)
    }

    /// 基が値を読まず、述語が名前でしか局所を読まない場合だけ文脈を絞る。
    /// 呼び出しや別名など、構文から参照を列挙できない場合は全件の収集に戻す。
    #[inline(never)]
    pub(super) fn integer_annotation_values(&self, ty: &TypeExpr) -> Option<ValueContext> {
        let TypeExpr::Refined(refined) = ty else {
            return None;
        };
        let TypeExpr::Named(base) = refined.base.as_ref() else {
            return None;
        };
        if !base.args.is_empty()
            || base.value_args.is_some()
            || base.scope.is_some()
            || !matches!(
                self.decls.resolved.binding_of_ref(base.id)?.kind,
                BindingKind::BuiltinType(BuiltinTypeId::INTEGER)
            )
        {
            return None;
        }
        let binder = self.decls.binding(refined.id)?;
        let mut inputs = BTreeMap::new();
        let mut pending = vec![refined.pred.as_ref()];
        while let Some(expr) = pending.pop() {
            match expr {
                Expr::Name(name) => {
                    let id = self.decls.reference(name.id)?;
                    if id != binder
                        && let Entry::Vacant(entry) = inputs.entry(id)
                    {
                        entry.insert(self.locals.get(id)?);
                    }
                }
                Expr::Lit(_) => {}
                Expr::Paren(paren) => pending.push(&paren.inner),
                Expr::Unary(unary) => pending.push(&unary.operand),
                Expr::Binary(binary) => {
                    pending.push(&binary.rhs);
                    pending.push(&binary.lhs);
                }
                Expr::Interp(_)
                | Expr::Unit(_)
                | Expr::List(_)
                | Expr::Call(_)
                | Expr::Record(_)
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
                | Expr::Error(_) => return None,
            }
        }
        // 局所は Local(binding) のままなので、ほかの局所を除いても番号は変わらない。
        // 全参照を確認してから、全件のときと同じ番号順で一度ずつ変換する。
        Some(ValueContext::from_outer(
            inputs
                .into_iter()
                .map(|(binding, ty)| self.annotation_entry(binding, ty)),
        ))
    }
}
