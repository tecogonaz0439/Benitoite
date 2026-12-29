//! 確定型の述語が参照する局所（設計書 02-05「Post-body checks」）。

use super::{BindingId, Ty, collect_pred_terms, collect_term_locals};

#[cfg(test)]
mod tests;

// lift は値の番号を変えない。collect_ty_locals と同じ順に子と項を取り出し、
// 単独の型やその篩なら、基へ進むための作業列も確保しない。
pub(super) fn collect(mut ty: &Ty, out: &mut Vec<BindingId>) {
    let mut pending = Vec::new();
    loop {
        match ty {
            Ty::Refined(refined) => {
                let mut terms = Vec::new();
                collect_pred_terms(refined.pred(), &mut terms);
                while let Some(term) = terms.pop() {
                    collect_term_locals(term, out);
                }
                ty = refined.base();
                continue;
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            Ty::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
        let Some(next) = pending.pop() else {
            break;
        };
        ty = next;
    }
}
