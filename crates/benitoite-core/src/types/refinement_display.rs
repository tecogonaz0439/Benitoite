//! 篩型の一番外の層の述語だけの表示（設計書 06-01「`ide` command line」の `hover` の `predicate`、
//! 02-10「Displaying types」）。型の表示と同じ決まりで述語を描き、束縛名と基の型を含めない。

use super::{Ty, TyNames, refinement_is_displayable, show_pred};

impl Ty {
    /// 一番外の篩の述語の表示（`v = a + d`）。篩でないか、述語を利用者の読める形にできない型は `None`。
    /// 束縛名は型の表示（`refinement(v: Integer) where v = a + d`）で読む。
    pub fn refinement_predicate(&self, names: &TyNames<'_>) -> Option<String> {
        let Ty::Refined(refined) = self else {
            return None;
        };
        if !refinement_is_displayable(refined.pred(), names, &[]) {
            return None;
        }
        let mut out = String::new();
        show_pred(
            refined.pred(),
            refined.binder().0.as_str(),
            names,
            &[],
            &mut out,
        );
        Some(out)
    }
}
