//! 展開の前の索引。
//!
//! 名前解決と型検査の間の二つの展開（`SourceLocation.here()` の展開と、値でない引数を隠れた局所の
//! 束縛へ出す展開）は、AST と名前解決の表を書き換える。展開の後の AST から索引を作ると、消えた
//! `here` の名前が抜け、隠れた束縛 `$1` が混じるので、展開の前に索引を作る
//! （設計書 02-04「Pre-expansion of source location expressions」）。
//! 名前解決の表は写さない。二つの展開は表に足すだけで、消しも書き換えもしないからである。

use crate::base::{BindingId, IdGen};

/// 展開の前に控えた索引。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreExpansionIndex {
    /// 展開の前の束縛の番号の次の番号。展開が作った束縛は、これ以上の番号を持つ
    /// （番号は増やすだけで振る）
    first_expanded_binding: u32,
}

impl PreExpansionIndex {
    /// 展開を始める前の番号の状態から、索引を作る。
    pub(crate) fn before_expansion(ids: &IdGen) -> Self {
        Self {
            first_expanded_binding: ids.binding_count(),
        }
    }

    /// 展開が作った束縛（隠れた局所の束縛と、展開が足した欄の束縛）か。
    /// `outline` と `hover` の局所の一覧から除くために使う。
    pub fn is_expanded_binding(&self, binding: BindingId) -> bool {
        binding.0 >= self.first_expanded_binding
    }
}
