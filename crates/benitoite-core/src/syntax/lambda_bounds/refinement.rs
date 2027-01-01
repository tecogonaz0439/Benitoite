//! ラムダの見出しの篩型 `refinement(x: T) where p` を読み飛ばす（設計書 02-03「Lambda boundary scan」、
//! 01-02「Lambdas」「Refinement types」）。短い形の述語は `uses`・`return`・行の終わり・同じ行の
//! `end refinement` で切る。長い形（`where` で行を終える形）は `end refinement` まで読む。

use super::Cursor;
use crate::syntax::token::{TokenKind as K, is_where};

impl Cursor<'_> {
    /// 篩型を一つ読み飛ばす。形を成さなければ `false` を返し、見出しを短い形と分類しない。
    pub(super) fn refinement_type(&mut self) -> bool {
        // 述語の中の篩型も同じ読み方で飛ばす。入れ子はループの積みで数え、Rust のスタックを増やさない。
        let mut open: Vec<(u32, bool)> = Vec::new();
        loop {
            if !self.refinement_head() {
                return false;
            }
            let Some(word) = self.ts.get(self.pos) else {
                return false;
            };
            let line = word.end_line;
            self.pos = self.pos.saturating_add(1);
            let long = self.ts.get(self.pos).is_some_and(|t| t.start_line > line);
            open.push((line, long));
            if open.len() > usize::try_from(super::super::parser::MAX_DEPTH).unwrap_or(usize::MAX) {
                return false;
            }
            // 最も内側の述語の終わりまで進める。内側の篩型に出会えば、積んで読み直す。
            loop {
                let Some(&(line, long)) = open.last() else {
                    return true;
                };
                let Some(t) = self.ts.get(self.pos) else {
                    return !long && open.len() == 1;
                };
                if t.kind == K::KwEnd
                    && self.ts.get(self.pos.saturating_add(1)).is_some_and(|next| {
                        next.kind == K::KwRefinement && (long || next.end_line == line)
                    })
                {
                    self.pos = self.pos.saturating_add(2);
                    open.pop();
                    continue;
                }
                if long {
                    if matches!(t.kind, K::Eof | K::StrMid | K::StrEnd) {
                        return false;
                    }
                } else if t.start_line > line
                    || matches!(
                        t.kind,
                        K::KwUses
                            | K::KwReturn
                            | K::KwEnd
                            | K::RParen
                            | K::RBracket
                            | K::Comma
                            | K::Eof
                            | K::StrMid
                            | K::StrEnd
                    )
                {
                    open.pop();
                    continue;
                }
                if t.kind == K::KwRefinement {
                    break;
                }
                self.pos = self
                    .pairs
                    .get(&self.pos)
                    .copied()
                    .unwrap_or(self.pos.saturating_add(1));
            }
        }
    }

    // `refinement(…)` と、その後の `where` の手前まで。
    fn refinement_head(&mut self) -> bool {
        self.eat(K::KwRefinement)
            && self.group(K::LParen)
            && self.ts.get(self.pos).is_some_and(|t| is_where(t))
    }
}
