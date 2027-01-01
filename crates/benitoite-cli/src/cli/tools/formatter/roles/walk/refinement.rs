//! 篩型 `refinement(x: T) where p` の字句の役割（設計書 06-03「Indentation」「Inter-token spacing」）。
//! 長い形の述語の行は `refinement` の行より一段深く、`end refinement` は `refinement` の行と同じ段に
//! 置く（`end` で閉じたラムダと同じ）。`refinement(` は呼び出しと同じく密着させ、括弧の中の束縛名と
//! 基の型は括弧の要素として置く。

use super::{Place, Walker};
use benitoite_core::syntax::ast::RefinedType;
use benitoite_core::syntax::token::TokenKind;

impl Walker<'_> {
    /// `refinement` で始まる篩型なら役割を決めて `true` を返す。古い形は呼び出し側が扱う。
    pub(super) fn keyword_refinement(&mut self, t: &RefinedType) -> bool {
        let Some(open) = self.first(t.span) else {
            return false;
        };
        if self.kind(open) != Some(TokenKind::KwRefinement) {
            return false;
        }
        if let Some(paren) = self.next_is(open, TokenKind::LParen)
            && self.open_bracket(paren, true).is_some()
        {
            self.element(t.binder.span.to(t.base.span()), Place::Deeper(paren));
        }
        self.ty(&t.base);
        // 長い形と同じ行の閉じはどちらも span の最後の字句が `end refinement` の `refinement` である。
        // 短い形の述語が `end if` などで終わるときは、その `end` をこの篩の閉じとしない。
        if self.last(t.span).and_then(|i| self.kind(i)) == Some(TokenKind::KwRefinement) {
            self.open_end(open, t.span);
        }
        self.element(t.pred.span(), Place::Deeper(open));
        self.expr(&t.pred);
        true
    }
}
