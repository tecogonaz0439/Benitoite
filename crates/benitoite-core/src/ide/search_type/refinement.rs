//! 問い合わせの篩型 `refinement(x: T) where p`。照合に述語を使わない（規則 4）ので、`where` から述語の
//! 終わりまでを一つの字句にして読み飛ばし、篩型を基の型として照合する。

use super::{Parser, QueryError, QueryType, Tok, skip_string};

/// 添字 `start`〜`end` の語が篩型の `where` なら、述語の終わりの次の文字の添字。引数の名前
/// （`where: Integer`）の `where` と、述語の無い `where`（直後が閉じの記号・`uses`・`end refinement`・
/// 問い合わせの終わり）は `None`（後者は解析が誤りにする）。述語は、
/// 括弧の外の `,`・`)`・`]`、括弧の外の語 `uses`、問い合わせの終わりの前で終わり、括弧の外に
/// `end refinement` を書けばその後で終わる（設計書 01-02「Refinement types」の短い形と長い形の閉じ方）。
/// 文字列と文字のリテラルの中の記号は数えない。
pub(super) fn where_end(chars: &[(usize, char)], start: usize, end: usize) -> Option<usize> {
    if word(chars, start, end) != "where" {
        return None;
    }
    let next = chars
        .get(end..)
        .unwrap_or_default()
        .iter()
        .find(|(_, c)| !c.is_whitespace());
    if next.is_none_or(|(_, c)| matches!(c, ':' | ')' | ',' | ']')) {
        return None;
    }
    // 述語の無い `where`（直後が `uses` か `end refinement`）も誤りにする。
    let first = skip_spaces(chars, end);
    let first_end = word_end(chars, first);
    match word(chars, first, first_end).as_str() {
        "uses" => return None,
        "end" => {
            let second = skip_spaces(chars, first_end);
            if word(chars, second, word_end(chars, second)) == "refinement" {
                return None;
            }
        }
        _ => {}
    }
    let mut nesting = 0_usize;
    let mut index = end;
    while let Some(&(_, c)) = chars.get(index) {
        match c {
            '(' | '[' | '{' => nesting = nesting.saturating_add(1),
            ')' | ']' | '}' | ',' if nesting == 0 => return Some(index),
            ')' | ']' | '}' => nesting = nesting.saturating_sub(1),
            '"' => {
                index = skip_string(chars, index).unwrap_or(chars.len());
                continue;
            }
            '\'' => {
                index = skip_char(chars, index).unwrap_or(chars.len());
                continue;
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let after = word_end(chars, index);
                let found = word(chars, index, after);
                if nesting == 0 && found == "uses" {
                    return Some(index);
                }
                if nesting == 0 && found == "end" {
                    let second = skip_spaces(chars, after);
                    let second_end = word_end(chars, second);
                    if word(chars, second, second_end) == "refinement" {
                        return Some(second_end);
                    }
                }
                index = after;
                continue;
            }
            _ => {}
        }
        index = index.saturating_add(1);
    }
    Some(index)
}

// 文字のリテラル `'…'` の終わりの次の添字。
fn skip_char(chars: &[(usize, char)], start: usize) -> Option<usize> {
    let mut index = start.saturating_add(1);
    loop {
        match chars.get(index)?.1 {
            '\'' => return Some(index.saturating_add(1)),
            '\\' => index = index.saturating_add(2),
            _ => index = index.saturating_add(1),
        }
    }
}

fn word_end(chars: &[(usize, char)], start: usize) -> usize {
    let mut end = start;
    while chars
        .get(end)
        .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
    {
        end = end.saturating_add(1);
    }
    end
}

fn skip_spaces(chars: &[(usize, char)], start: usize) -> usize {
    let mut index = start;
    while chars.get(index).is_some_and(|(_, c)| c.is_whitespace()) {
        index = index.saturating_add(1);
    }
    index
}

fn word(chars: &[(usize, char)], start: usize, end: usize) -> String {
    chars
        .get(start..end)
        .unwrap_or_default()
        .iter()
        .map(|(_, c)| *c)
        .collect()
}

impl Parser<'_> {
    /// `refinement` `(` 名前 `:` 型 `)` `where …`。束縛名は省けない。結果は基の型と同じに照合する。
    pub(super) fn refinement(&mut self, depth: u32) -> Result<QueryType, QueryError> {
        self.depth(depth)?;
        self.bump();
        self.expect(&Tok::LParen, "`(`")?;
        if !matches!(self.peek().tok, Tok::Ident(_)) || self.peek_second() != &Tok::Colon {
            return Err(self.error("a name followed by `:`"));
        }
        self.bump();
        self.bump();
        let base = self.ty(depth.saturating_add(1))?;
        self.expect(&Tok::RParen, "`)`")?;
        if matches!(&self.peek().tok, Tok::Ident(word) if word == "where") {
            self.bump();
            return Err(self.error("a refinement condition"));
        }
        self.expect(&Tok::Where, "`where`")?;
        Ok(base)
    }
}

#[cfg(test)]
mod tests;
