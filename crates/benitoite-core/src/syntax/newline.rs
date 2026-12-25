//! 改行の判定（設計書 01-01「Line breaks as separators」、02-03「Processing flow」の工程 2）。
//! 閉じ方の誤りでは一致する開きまで戻し、診断は構文解析器に委ねる。

use super::lambda_bounds::Bounds;
use super::token::{Token, TokenKind, TokenValue, with_starts_clause};

#[derive(Clone, Copy)]
struct Opening {
    kind: TokenKind,
    depth: usize,
    /// 分岐の頭の括弧の深さ。内側の式の `if` とガードを区別する。
    guard: Option<usize>,
    short_line: Option<(u32, crate::base::BytePos)>,
    /// 篩の `{`。`}` がこの印の開きと下のブロックの `{` の開きのどれを閉じるかは、`close_brace`
    /// が決める（02-03「Processing flow」の工程 2）。
    refinement_brace: bool,
    /// 篩でないブロックの `{`。対応する `}` で降ろす。語のブロックを記した開きが最も内側の
    /// 間は括弧の中としないので、ブロックの中の文の区切りを残す。語のブロックを記さない開き
    /// は `}` を対応させるためだけに積み、最も内側の開きを見る判定では読み飛ばす（`innermost`。
    /// 02-03「Processing flow」の工程 2）。
    block_brace: bool,
    /// ブロックの `{` が語のブロックの始まりの `{` なら、その語の開きの位置。`}` でその語の
    /// 開きも降ろす（構文解析器の `eat_block_brace` と同じ位置の `{`）。
    owner: Option<usize>,
    /// 語のブロックの本体が `{` 無しに始まったか（`then`・`with` の後、文の区切りの後）。
    /// 始まった後の `{` は文の中の `{` で、語の開きの `{` ではない。
    body: bool,
}
impl Opening {
    fn new(kind: TokenKind, depth: usize) -> Self {
        Opening {
            kind,
            depth,
            guard: None,
            short_line: None,
            refinement_brace: false,
            block_brace: false,
            owner: None,
            body: false,
        }
    }
}

/// 改行の印ごとに、NEWLINE を置くか空白として捨てるかを決める（01-01「Line breaks as separators」）。
/// 入力は `lex` の字句の列。出力は `LineBreak` を含まない。連続する NEWLINE は一つにまとめる。
pub fn resolve_newlines(tokens: Vec<Token>) -> Vec<Token> {
    use TokenKind as K;
    let bounds = Bounds::new(&tokens);
    let mut output: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut stack: Vec<Opening> = Vec::new();
    let mut previous = None;
    let mut die_message_depths = Vec::new();
    let mut previous_ends_die = false;
    let mut previous_is_end_word = false;
    let mut depth = 0usize;
    let mut strings = Vec::new();
    let mut input = tokens.iter().peekable();
    while let Some(token) = input.next() {
        let mut token = token.clone();
        let kind = token.kind;
        // 補間内の未対応の括弧・ブロックを外側へ漏らさない。
        // 文字列全体は外側では一つの値になる（02-03「Nested interpolation」）。
        if kind == K::StrStart {
            strings.push((
                std::mem::take(&mut stack),
                depth,
                std::mem::take(&mut die_message_depths),
            ));
            depth = 0;
            previous = None;
            previous_ends_die = false;
            previous_is_end_word = false;
            output.push(token);
            continue;
        }
        if matches!(kind, K::StrMid | K::StrEnd) {
            stack.clear();
            depth = 0;
            die_message_depths.clear();
            previous = None;
            previous_ends_die = false;
            previous_is_end_word = false;
            if kind == K::StrEnd {
                if let Some((saved, saved_depth, saved_die)) = strings.pop() {
                    stack = saved;
                    depth = saved_depth;
                    die_message_depths = saved_die;
                }
                previous = Some(K::StringLit);
            }
            output.push(token);
            continue;
        }
        if let Some(i) = stack.iter().position(|o| {
            o.short_line.is_some_and(|(line, boundary)| {
                token.span.start >= boundary
                    || token.start_line > line
                    || kind == K::LineBreak && token.end_line > line
            })
        }) {
            stack.truncate(i);
            depth = stack.last().map_or(0, |o| o.depth);
        }
        if kind == K::LineBreak {
            while input.peek().is_some_and(|t| t.kind == K::LineBreak) {
                input.next();
            }
            let next = input.peek().map(|t| t.kind);
            // 閉じの `}` が無い篩の `{` で、ファイルの終わりまで改行を捨てないようにする。
            // 篩の述語の続きにならない語で次の行が始まれば、開きを閉じたものとして扱い、
            // 続く文と宣言の区切りを残す（設計書 02-03「Error recovery」）。閉じの無い
            // 開きが重なっていれば、最も内側が篩でなくなるまで降ろす。降ろした開きは消さず、
            // 語のブロックを記さないブロックの `{` の開きに替える。構文解析器はこの `{` を文の中で
            // 閉じの無い `{` として数え、後の `}` をその閉じとして読むので、後の `}` が外側の
            // ブロックの `{` の開きを降ろさないようにする。
            while let Some(index) = innermost(&stack)
                && stack.get(index).is_some_and(|o| o.refinement_brace)
                && starts_statement(input.peek().copied(), input.clone().nth(1))
            {
                let outer = index
                    .checked_sub(1)
                    .and_then(|below| stack.get(below))
                    .map_or(0, |o| o.depth);
                if let Some(entry) = stack.get_mut(index) {
                    entry.refinement_brace = false;
                    entry.block_brace = true;
                    entry.owner = None;
                }
                for entry in stack.get_mut(index..).unwrap_or_default() {
                    entry.depth = outer;
                }
                depth = outer;
            }
            let in_parens = innermost(&stack)
                .and_then(|index| stack.get(index))
                .is_some_and(|o| matches!(o.kind, K::LParen | K::LBracket) || o.refinement_brace);
            // return の値は同じ物理行で始める。括弧内と次行の演算子でも
            // この区切りを消さない（設計書 01-01「Line breaks as separators」）。
            let keep = previous == Some(K::KwReturn)
                || previous_ends_die && !in_parens
                || previous.is_some()
                    && !in_parens
                    && (previous_is_end_word || !previous.is_some_and(continues_after))
                    && !next.is_some_and(continues_before);
            if keep && output.last().is_none_or(|t| t.kind != K::Newline) {
                token.kind = K::Newline;
                output.push(token);
                // 語のブロックの中の文の区切りの後は、本体が始まっている。
                if let Some(top) = innermost_mut(&mut stack).filter(|o| is_block_word(o.kind)) {
                    top.body = true;
                }
            }
            continue;
        }
        let ends_die =
            kind == K::KwDie || kind == K::RParen && die_message_depths.last() == Some(&depth);
        let end_word = previous == Some(K::KwEnd) && is_keyword(kind);
        if end_word {
            close(&mut stack, kind, &mut depth);
            if kind == K::KwFunction {
                close_function_braces(&mut stack, &mut depth);
            }
        } else {
            if matches!(kind, K::LParen | K::LBracket) {
                depth = depth.saturating_add(1);
                if kind == K::LParen
                    && previous == Some(K::KwDie)
                    && output
                        .last()
                        .is_some_and(|t| t.end_line == token.start_line)
                {
                    die_message_depths.push(depth);
                }
                stack.push(Opening::new(kind, depth));
            } else if kind == K::RParen {
                close(&mut stack, K::LParen, &mut depth);
                die_message_depths.retain(|d| *d <= depth);
            } else if kind == K::RBracket {
                close(&mut stack, K::LBracket, &mut depth);
            } else if kind == K::BadSymbol && symbol_is(&token, "{") {
                // 篩の `{` かを構文解析器の `refinement_ahead` に近い形で先に見る。
                // 篩は型の直後にだけ書けるので、直前が型の終わりになりうる字句のときだけ
                // 開きにする。直後が改行か `}` ならブロックの `{` として開きにしない。
                // ここで決めるのは改行を読み飛ばす範囲だけで、篩としての受理は構文解析器が
                // 決める（02-03「Type parsing」）。
                if refinement_brace_ahead(output.last(), input.peek().copied()) {
                    depth = depth.saturating_add(1);
                    stack.push(Opening {
                        refinement_brace: true,
                        ..Opening::new(kind, depth)
                    });
                } else {
                    // 篩でない `{` はブロックの `{` として積み、対応する `}` で降ろす。積まないと、
                    // 括弧の中で `}` の後の改行の扱いが閉じた構文の開きで決まる（02-03「Error recovery」）。
                    let owner = brace_owner(&stack, previous);
                    stack.push(Opening {
                        block_brace: true,
                        owner,
                        ..Opening::new(kind, depth)
                    });
                }
            } else if kind == K::BadSymbol && symbol_is(&token, "}") {
                let rest = tokens
                    .get(tokens.len().saturating_sub(input.len())..)
                    .unwrap_or_default();
                close_brace(&mut stack, &mut depth, rest);
            } else if kind == K::KwCase {
                // `match x {` と `} with` の後の節では、最も内側はブロックの `{` の開きか語の開きである。
                let arms = innermost(&stack)
                    .and_then(|index| stack.get(index))
                    .and_then(|o| o.owner.map_or(Some(o), |owner| stack.get(owner)))
                    .is_some_and(|o| matches!(o.kind, K::KwMatch | K::KwHandle));
                if let Some(top) = innermost_mut(&mut stack).filter(|_| arms) {
                    top.guard = Some(depth);
                }
            } else if matches!(kind, K::KwThen | K::KwElse) {
                // `then` と `else` の後は `if` の本体である。`else {` の `{` は `brace_owner` が
                // 直前の `else` で語の開きの `{` とする。
                if let Some(top) = innermost_mut(&mut stack).filter(|o| o.kind == K::KwIf) {
                    top.body = true;
                }
            } else if kind == K::Arrow {
                if let Some(top) = innermost_mut(&mut stack).filter(|o| o.guard == Some(depth)) {
                    top.guard = None;
                }
            } else if kind == K::KwIf {
                let guard = innermost(&stack)
                    .and_then(|index| stack.get(index))
                    .is_some_and(|o| o.guard == Some(depth));
                if previous == Some(K::KwElse) {
                    // `else if` の頭は、続く `{` か `then` まで本体の前である。
                    if let Some(top) = innermost_mut(&mut stack).filter(|o| o.kind == K::KwIf) {
                        top.body = false;
                    }
                } else if !guard {
                    stack.push(Opening::new(kind, depth));
                }
            } else if kind == K::KwWith {
                let next = input
                    .clone()
                    .find(|t| t.kind != K::LineBreak)
                    .map(|t| t.kind);
                if let Some(top) =
                    innermost_mut(&mut stack).filter(|o| matches!(o.kind, K::KwMatch | K::KwHandle))
                {
                    top.body = true;
                }
                if next != Some(K::KwCase) {
                    stack.push(Opening::new(kind, depth));
                }
            } else if matches!(
                kind,
                K::KwLambda | K::KwMatch | K::KwBlock | K::KwLazy | K::KwHandle
            ) {
                stack.push(Opening {
                    short_line: bounds
                        .get(&token)
                        .filter(|b| !b.explicit)
                        .map(|b| (b.line, b.boundary)),
                    ..Opening::new(kind, depth)
                });
            }
        }
        previous_ends_die = ends_die;
        previous = Some(kind);
        previous_is_end_word = end_word;
        output.push(token);
    }
    output
}

fn is_keyword(kind: TokenKind) -> bool {
    use TokenKind as K;
    matches!(
        kind,
        K::KwAnd
            | K::KwBind
            | K::KwCase
            | K::KwConst
            | K::KwData
            | K::KwDie
            | K::KwDiv
            | K::KwDo
            | K::KwEffect
            | K::KwElse
            | K::KwEnd
            | K::KwFalse
            | K::KwFunction
            | K::KwHandle
            | K::KwIf
            | K::KwImplement
            | K::KwImport
            | K::KwLambda
            | K::KwBlock
            | K::KwLazy
            | K::KwMatch
            | K::KwMod
            | K::KwNot
            | K::KwOr
            | K::KwPublic
            | K::KwRecord
            | K::KwResume
            | K::KwReturn
            | K::KwShadow
            | K::KwThen
            | K::KwTrait
            | K::KwTrue
            | K::KwTry
            | K::KwType
            | K::KwUses
            | K::KwWith
    )
}

/// 篩の開き `{` を、構文解析器が篩として読む形のときだけ開きにする。篩は型の直後に
/// だけ書けるので、直前が型を終えうる字句（名前の型・`]`・`)`）のときに限る。直後が
/// 改行・ファイルの終わり・字句の誤り・`}` なら、型注釈の後のブロックである
/// （types::refinement_ahead）。
fn refinement_brace_ahead(previous: Option<&Token>, next: Option<&Token>) -> bool {
    previous.is_some_and(|token| {
        matches!(
            token.kind,
            TokenKind::UpperIdent | TokenKind::KwDie | TokenKind::RParen | TokenKind::RBracket
        )
    }) && next.is_some_and(|token| {
        !matches!(
            token.kind,
            TokenKind::LineBreak | TokenKind::Eof | TokenKind::Error
        ) && !symbol_is(token, "}")
    })
}

/// 行の始めの字句が、式の続きでなく文か宣言を始めるか。篩の述語は式なので、最も内側の
/// 開きが篩の `{` である位置にこれらの語は来ない（内側の `if`・`match`・`lambda` などは
/// 別の開きとして積まれ、述語の中の `else` は内側の `if` の上に来る）。`record` は小文字の
/// 名前にも使えるので、大文字の名前が続く宣言の形に限る（01-01「Keywords」）。
fn starts_statement(next: Option<&Token>, after: Option<&Token>) -> bool {
    use TokenKind as K;
    next.is_some_and(|token| {
        matches!(
            token.kind,
            K::KwReturn
                | K::KwBind
                | K::KwShadow
                | K::KwEnd
                | K::KwElse
                | K::KwCase
                | K::KwImport
                | K::KwPublic
                | K::At
                | K::KwFunction
                | K::KwConst
                | K::KwData
                | K::KwType
                | K::KwTrait
                | K::KwImplement
                | K::KwEffect
        ) || (token.kind == K::KwRecord && after.is_some_and(|t| t.kind == K::UpperIdent))
    })
}

fn symbol_is(token: &Token, symbol: &str) -> bool {
    token.kind == TokenKind::BadSymbol
        && matches!(&token.value, TokenValue::Symbol(s) if s == symbol)
}

/// `{` で始めうる語のブロック（02-03「Error recovery」の、構文解析器が始まりの `{` を
/// 開きとして読む構文。関数の本体の `{` は語の開きを積まない）。
fn is_block_word(kind: TokenKind) -> bool {
    use TokenKind as K;
    matches!(
        kind,
        K::KwLambda | K::KwBlock | K::KwLazy | K::KwWith | K::KwHandle | K::KwIf | K::KwMatch
    )
}

/// 篩でない `{` が語のブロックの始まりの `{` なら、その語の開きの位置を返す。構文解析器が
/// 開きとして読む位置（`block`・`lazy`・`handle` と `with … do` の直後、`else` の直後、
/// `if` の条件と `match` の対象の後、ラムダの見出しの後）に限り、本体が始まった後の `{` と
/// `then {`・腕の `-> {` は含めない（構文解析器の `eat_block_brace` と `claim_brace`）。
fn brace_owner(stack: &[Opening], previous: Option<TokenKind>) -> Option<usize> {
    use TokenKind as K;
    let index = innermost(stack)?;
    let top = stack.get(index)?;
    let opens = if matches!(top.kind, K::KwBlock | K::KwLazy | K::KwHandle) {
        previous == Some(top.kind)
    } else if top.kind == K::KwWith {
        previous == Some(K::KwDo)
    } else if top.kind == K::KwIf {
        previous == Some(K::KwElse) || !top.body
    } else {
        matches!(top.kind, K::KwLambda | K::KwMatch) && !top.body
    };
    opens.then_some(index)
}

/// 最も内側の開きの位置。語のブロックを記さないブロックの `{` の開き（`g() {`、関数の本体の
/// `{`、閉じの無い `{` など）は、`}` を対応させるためだけに積むので読み飛ばす。その中の改行
/// の扱いと分岐の頭の判定は、外側の開きで決まる（02-03「Processing flow」の工程 2）。
fn innermost(stack: &[Opening]) -> Option<usize> {
    stack
        .iter()
        .rposition(|o| !(o.block_brace && o.owner.is_none()))
}

fn innermost_mut(stack: &mut [Opening]) -> Option<&mut Opening> {
    innermost(stack).and_then(|index| stack.get_mut(index))
}

/// 最も内側の括弧（丸括弧・角括弧・篩の開き）より上の位置。ブロックの `{` の開きのうち、
/// これより下のものは括弧の外の開きなので、`end function` では降ろさない。
fn above_innermost_delimiter(stack: &[Opening]) -> usize {
    stack
        .iter()
        .rposition(|o| {
            matches!(o.kind, TokenKind::LParen | TokenKind::LBracket) || o.refinement_brace
        })
        .map_or(0, |index| index.saturating_add(1))
}

/// 最も内側の括弧か語のブロックの開き（`is_block_word`）より上の位置。`}` はこれより下の
/// ブロックの `{` の開きを閉じない。構文解析器は、`{` で開いていない語のブロックの中の `}` を
/// その語のブロックの閉じの誤りとして読み、外側のブロックの `{` の閉じとしない。
fn above_innermost_delimiter_or_block_word(stack: &[Opening]) -> usize {
    stack
        .iter()
        .rposition(|o| {
            matches!(o.kind, TokenKind::LParen | TokenKind::LBracket)
                || o.refinement_brace
                || is_block_word(o.kind)
        })
        .map_or(0, |index| index.saturating_add(1))
}

/// `}` は、最も内側の括弧か語のブロックの開きより上のブロックの `{` の開きのうち最も内側を
/// 閉じ、無ければ最も内側の篩の開きを閉じる。括弧の外と、`{` で開いていない語のブロックの外の
/// ブロックの `{` の開きは閉じない（括弧の中の余分な `}` で括弧を降ろさず、内側の語のブロック
/// を閉じ損ねた `}` で外側のブロックを降ろさない）。語のブロックの始まりの `{` なら、その語の
/// 開きも降ろす。ただし `if` の `} else` と `handle` の `} with`（節の始まりの `with`）では、
/// 続きが同じ構文なので語の開きを残す。`rest` は `}` の後の字句（02-03「Processing flow」の
/// 工程 2）。
fn close_brace(stack: &mut Vec<Opening>, depth: &mut usize, rest: &[Token]) {
    use TokenKind as K;
    let bound = above_innermost_delimiter_or_block_word(stack);
    let block = stack
        .iter()
        .rposition(|o| o.block_brace)
        .filter(|index| *index >= bound);
    let Some(index) = block.or_else(|| stack.iter().rposition(|o| o.refinement_brace)) else {
        return;
    };
    let owner = stack.get(index).and_then(|o| o.owner);
    stack.truncate(index);
    if let Some(owner) = owner {
        let next = rest.iter().position(|t| t.kind != K::LineBreak);
        let after = next.and_then(|i| rest.get(i..)).unwrap_or_default();
        let kind = stack.get(owner).map(|o| o.kind);
        let continues = kind == Some(K::KwIf) && after.first().is_some_and(|t| t.kind == K::KwElse)
            || kind == Some(K::KwHandle) && with_starts_clause(after);
        if !continues {
            stack.truncate(owner);
        }
    }
    *depth = stack.last().map_or(0, |o| o.depth);
}

/// `end function` は、関数の中で開いた語のブロックを記さないブロックの `{` の開き（関数の本体の
/// `{` と閉じの無い `{`）を降ろす。関数の開きは積まないので、こうしないと後の宣言の余分な `}`
/// がこの開きに対応する。最も内側の括弧より下の開きは降ろさない。
fn close_function_braces(stack: &mut Vec<Opening>, depth: &mut usize) {
    let bound = above_innermost_delimiter(stack);
    if let Some(index) = stack
        .iter()
        .enumerate()
        .skip(bound)
        .find(|(_, o)| o.block_brace && o.owner.is_none())
        .map(|(index, _)| index)
    {
        stack.truncate(index);
        *depth = stack.last().map_or(0, |o| o.depth);
    }
}

fn close(stack: &mut Vec<Opening>, kind: TokenKind, depth: &mut usize) {
    if let Some(index) = stack.iter().rposition(|o| o.kind == kind) {
        stack.truncate(index);
        *depth = stack.last().map_or(0, |o| o.depth);
    }
}

fn continues_after(kind: TokenKind) -> bool {
    use TokenKind as K;
    matches!(
        kind,
        K::Plus
            | K::Minus
            | K::Star
            | K::Slash
            | K::KwDiv
            | K::KwMod
            | K::Eq
            | K::NotEq
            | K::Lt
            | K::Le
            | K::Gt
            | K::Ge
            | K::KwAnd
            | K::KwOr
            | K::PipeGt
            | K::KwNot
            | K::Arrow
            | K::LeftArrow
            | K::Colon
            | K::Comma
            | K::Dot
            | K::LParen
            | K::LBracket
            | K::Amp
            | K::KwBind
            | K::KwCase
            | K::KwConst
            | K::KwData
            | K::KwDo
            | K::KwEffect
            | K::KwElse
            | K::KwFunction
            | K::KwHandle
            | K::KwIf
            | K::KwImplement
            | K::KwImport
            | K::KwLambda
            | K::KwBlock
            | K::KwLazy
            | K::KwMatch
            | K::KwPublic
            | K::KwShadow
            | K::KwThen
            | K::KwTrait
            | K::KwTry
            | K::KwType
            | K::KwUses
            | K::KwWith
    )
}

fn continues_before(kind: TokenKind) -> bool {
    use TokenKind as K;
    matches!(
        kind,
        K::Plus
            | K::Star
            | K::Slash
            | K::KwDiv
            | K::KwMod
            | K::Eq
            | K::NotEq
            | K::Lt
            | K::Le
            | K::Gt
            | K::Ge
            | K::KwAnd
            | K::KwOr
            | K::PipeGt
            | K::Dot
            | K::Arrow
            | K::LeftArrow
            | K::KwThen
            | K::KwElse
            | K::KwDo
    )
}

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::base::FileId;
    use crate::syntax::lexer::lex;
    use TokenKind as K;

    // 補間内の未対応の括弧やブロックで外側の文の改行を消さない契約を守る。
    // 既存の平坦な補間の例では、入れ子から外側への状態の漏れを検出できない。
    #[test]
    fn interpolation_state_does_not_change_surrounding_newlines() {
        for inner in [
            "(",
            "[",
            "if",
            "lambda() x",
            "die(",
            "end block",
            "<-8",
            "#^",
        ] {
            for expression in [
                format!("\"${{n:{inner}}}\""),
                format!("\"${{\"${{n:{inner}}}\"}}\""),
            ] {
                for newline in ["\n", "\r\n"] {
                    let src = format!("function f() -> Unit\n{expression}\n()\nend function\n")
                        .replace('\n', newline);
                    assert_newlines(&src, &[1, 2, 3, 4]);
                }
            }
        }
    }

    /// 物理的な行の番号で残す改行を指定し、公開の二つの工程をつないで確かめる。
    fn assert_newlines(src: &str, lines: &[usize]) -> Vec<Token> {
        let lexed = lex(FileId(7), src.as_bytes());
        assert_eq!(lexed.diagnostics, [], "{src}");
        let breaks: Vec<_> = lexed
            .tokens
            .iter()
            .filter(|t| t.kind == K::LineBreak)
            .map(|t| t.span)
            .collect();
        let expected: Vec<_> = lines.iter().map(|line| breaks[line - 1]).collect();
        let output = resolve_newlines(lexed.tokens);
        assert_eq!(
            output
                .iter()
                .filter(|t| t.kind == K::Newline)
                .map(|t| t.span)
                .collect::<Vec<_>>(),
            expected,
            "{src}"
        );
        assert!(output.iter().all(|t| t.kind != K::LineBreak));
        assert!(
            output
                .windows(2)
                .all(|w| w[0].kind != K::Newline || w[1].kind != K::Newline)
        );
        assert_eq!(output.last().unwrap().kind, K::Eof);
        output
    }

    #[test]
    fn continuation_and_new_statement_boundaries() {
        for src in [
            "bind total <- price\n  * quantity",
            "lines\n  |> f",
            "a,\n b",
            "T: A &\nB",
            "f(\na,\nb\n)",
            "[\na,\nb\n]",
        ] {
            assert_newlines(src, &[]);
        }
        for (src, lines) in [
            ("return\n  x", vec![1]),
            ("return\n+ x", vec![1]),
            ("return\n|> f", vec![1]),
            ("return\n(x)", vec![1]),
            ("(return\n x)", vec![1]),
            ("[return\n x]", vec![1]),
            ("return // comment\r\n\r\n// next\r\n+ x", vec![1]),
            ("return x +\n y", vec![]),
            ("return (\n x\n)", vec![]),
            ("return f(\n x\n)", vec![]),
            ("x\n-y", vec![1]),
            ("x\nnot y", vec![1]),
            ("x\nwith", vec![1]),
            ("x\n+ y", vec![]),
            ("x +\ny", vec![]),
            ("x -\ny", vec![]),
            ("x\ndo", vec![]),
            ("match x\nwith", vec![1]),
            ("end if\nfoo()", vec![1]),
            ("end function\nfoo()", vec![1]),
            ("die\nnext", vec![1]),
            ("die // comment\r\nnext", vec![1]),
        ] {
            assert_newlines(src, &lines);
        }
        let out = assert_newlines("\n// c\na\n\n// d\n b\n", &[3, 6]);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [K::LowerIdent, K::Newline, K::LowerIdent, K::Newline, K::Eof]
        );
    }

    #[test]
    fn lexical_spec_examples() {
        let cases: &[(&str, &[usize])] = &[
            ("bind total <- price\n  * quantity\n", &[2]),
            (
                "bind n <- lines\n  |> List.filter(p: lambda(value) return value <> \"\" end lambda)\n  |> List.length\n",
                &[3],
            ),
            (
                "if ready then\n  start()\nelse\n  wait()\nend if\n",
                &[4, 5],
            ),
            (
                "match response with\n  case Result.Ok(body) -> body\n  case Result.Error(message) ->\n    Console.writeLine(message)\n    \"\"\nend match\n",
                &[2, 4, 5, 6],
            ),
            (
                "List.forEach(xs: items, f: lambda(value)\n  bind name <- Item.name(value)\n  Console.writeLine(name)\nend lambda)\n",
                &[1, 2, 3, 4],
            ),
            (
                "function double(x: Integer)\n  -> Integer\n  return x * 2\nend function\n",
                &[2, 3, 4],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn with_scopes_and_handler_arms() {
        let cases: &[(&str, &[usize])] = &[
            (
                "(match x with\n case a -> f()\n case b -> g()\nend match)\nnext",
                &[2, 3, 4],
            ),
            (
                "(handle\n f()\nwith\n case E.op(x) ->\n  f(x)\n  g(x)\nend handle)\nnext",
                &[2, 5, 6, 7],
            ),
            (
                "(with r = open() do\n f(r)\n g(r)\nend with)\nnext",
                &[2, 3, 4],
            ),
            ("(lazy\n f()\n g()\nend lazy)\nnext", &[2, 3, 4]),
            (
                "match x with\n// comment\n case a -> a\nend match\nnext",
                &[3, 4],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn guards_parenthesized_if_and_else_if() {
        let cases: &[(&str, &[usize])] = &[
            (
                "(match x with\n case n if n > 0 ->\n  f(n)\n end match)\nnext",
                &[3, 4],
            ),
            (
                "match x with\n case n if (if a then\n  b\n else\n  c\n end if) ->\n f(n)\nend match",
                &[5, 7],
            ),
            (
                "(if a then\n f()\nelse if b then\n g()\nelse\n h()\nend if)\nnext",
                &[6, 7],
            ),
            (
                "match x with\n case n if f(lambda(x)\n  bind y <- x\n  return y\n end lambda) ->\n f(n)\nend match",
                &[2, 3, 4, 6],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn malformed_closings_and_lexical_errors_do_not_break_resolution() {
        for (src, expected) in [
            (
                "(lazy\n f()\nend if\n g()\nend lazy)\nnext",
                vec![2, 3, 4, 5],
            ),
            ("(if a then\n [x\nend if\ny)\nnext", vec![4]),
            ("(a\n]\nb)\nnext", vec![3]),
            ("a)\nb]\nc\nend lambda\nd", vec![1, 2, 3, 4]),
            ("a ==\nb\n{\nc", vec![1, 2, 3]),
        ] {
            assert_newlines(src, &expected);
        }
        // 閉じの無い篩の `{` の後でも、文と宣言を始める語の前の改行を残す。
        // 述語の続きの行（`n > 0}`）と、内側の括弧の中の行は今までどおり捨てる。
        for (src, expected) in [
            (
                "if (x > 0) { return x\nreturn 0\nend function\nfunction g",
                vec![1, 2, 3],
            ),
            (
                "Point { x: 1,\ny: 2\n()\nend function\nfunction g",
                vec![3, 4],
            ),
            ("f(x: Integer{n |\nn > 0}) -> Integer\nreturn x", vec![2]),
            ("T{n | f(a,\nreturn)}\nx", vec![2]),
            ("T{n | n\nrecord}\nreturn x", vec![2]),
            ("T{n | n\nrecord Point\nx", vec![1, 2]),
            ("T{n | n\n@test\nx", vec![1, 2]),
            // 閉じの無い開きが重なれば、全て降ろす。`else` の枝の文の区切りも残し、
            // `else` の前の改行は今までどおり捨てる。
            ("T{n | U{m | m\nreturn 0", vec![1]),
            (
                "if (x > 0) { return x\nelse\ng()\ng()\nend if\nreturn 0",
                vec![3, 4, 5],
            ),
            // 述語の中の `else` は内側の `if` の上に来るので、篩の開きを降ろさない。
            ("T{n | if n > 0 then true\nelse false end if}\nx", vec![2]),
            // `else if` の連なりでも、先頭の `if` が最も内側の積みに残る。`else` の前の改行は
            // 捨て、`end if` の前と篩の後の改行だけを残す。
            (
                "T{n | if n > 0 then true\nelse if n = 0 then false\nelse true\nend if}\nx",
                vec![3, 4],
            ),
        ] {
            assert_newlines(src, &expected);
        }
        let out = resolve_newlines(lex(FileId(0), b"007\nx").tokens);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [K::Error, K::Newline, K::LowerIdent, K::Eof]
        );
        let out = assert_newlines("\"${x}\"\ny", &[1]);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [
                K::StrStart,
                K::LowerIdent,
                K::StrEnd,
                K::Newline,
                K::LowerIdent,
                K::Eof
            ]
        );
    }

    #[test]
    fn block_braces_close_with_their_construct() {
        // 括弧とリストの中で、語のブロックの始まりの `{` を `}` で閉じた後の改行は、括弧の中の
        // 改行として捨てる。ブロックの中の文の区切りは残す（02-03「Error recovery」）。
        let cases: &[(&str, &[usize])] = &[
            ("f(\nlambda(x) {\nreturn x\n}\n)\nnext", &[2, 3, 5]),
            ("[\nblock {\n1\n}\n]\nnext", &[2, 3, 5]),
            ("(\nblock {\n1\n}\n- 2\n)\nnext", &[2, 3, 6]),
            ("f(lazy {\nbind a <- 1\na\n}\n)\nnext", &[1, 2, 3, 5]),
            ("f(with r = 1 do {\nr\n}\n)\nnext", &[1, 2, 4]),
            (
                "f(match x {\ncase 1 -> 1\ncase _ -> 0\n}\n)\nnext",
                &[1, 2, 3, 5],
            ),
            ("apply(g: lambda(x: Integer) { return x })\nnext", &[1]),
            // 内側のラムダの `}` は、内側のラムダだけを閉じる。
            (
                "f(block {\nbind g <- lambda(x) {\nreturn x\n}\ng(1)\n}\n)\nnext",
                &[1, 2, 3, 4, 5, 7],
            ),
            // `} else` と `} with` の後は同じ構文が続くので、語の開きを残す（`else` の枝と
            // 節の中の文の区切りを残す）。
            (
                "f(if (c) {\nx\n} else\ny\nz\nend if)\nnext",
                &[1, 2, 4, 5, 6],
            ),
            ("f(if (c) {\nx\n}\nelse {\ny\n}\n)\nnext", &[1, 2, 4, 5, 7]),
            (
                "f(handle {\nx\n}\nwith\ncase E.op() -> 1\nend handle)\nnext",
                &[1, 2, 3, 5, 6],
            ),
            (
                "f(handle {\nx\n} with\ncase E.op() -> 1\nend handle)\nnext",
                &[1, 2, 4, 5],
            ),
            // 資源の `with` は節を始めないので、`handle` の開きを降ろす。
            (
                "f(handle {\nx\n}\nwith r = 1 do\nr\nend with)\nnext",
                &[1, 2, 5, 6],
            ),
            // `then {` と腕の `-> {` の `{` は語の開きの `{` でないので、`}` は語の開きを残す。
            (
                "f(if c then {\nbind a <- 1\na\n}\nend if)\nnext",
                &[1, 2, 3, 4, 5],
            ),
            (
                "f(match x with\ncase 1 -> {\na\n}\ncase _ -> 0\nend match)\nnext",
                &[2, 3, 4, 5, 6],
            ),
            // 本体が始まった後の文の中の `{` も、語の開きを閉じない。
            (
                "f(block\ng() {\nx\n}\ny\nend block)\nnext",
                &[2, 3, 4, 5, 6],
            ),
            // 関数の本体の `{` は語の開きを持たないので、中の文の区切りを残す。
            (
                "function f() -> Integer {\nbind a <- 1\nreturn a\n}\nnext",
                &[1, 2, 3, 4],
            ),
            // `else if` の `{` も語の開きの `{` で、`} else` の後に `if` の開きを残し、最後の `}`
            // で降ろす。
            (
                "f(if (a) {\n1\n} else if (b) {\n2\n} else {\n3\n}\n)\nnext",
                &[1, 2, 3, 4, 5, 6, 8],
            ),
            // `match x {` の中のガード付きの腕。ガードの `if` を積まない。
            (
                "f(match x {\ncase n if n > 0 -> 1\ncase _ -> 0\n}\n)\nnext",
                &[1, 2, 3, 5],
            ),
            // 末尾の `else` の無い `else if` の連なり。`else if` の `{` も語の開きの `{` なので、
            // 最後の `}` で `if` の開きを降ろす。
            (
                "f(if (a) {\n1\n} else if (b) {\n2\n}\n)\nnext",
                &[1, 2, 3, 4, 6],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn braces_without_a_keyword_block_keep_the_surrounding_delimiters() {
        // 語のブロックを記さない `{`（閉じの無い `{`、関数の本体の `{`）は、括弧の中の改行の扱い
        // を変えない。括弧の中の余分な `}` は、括弧の外の `{` の開きに対応させない。
        // `end function` は関数の中の `{` の開きを降ろす（02-03「Processing flow」の工程 2）。
        let cases: &[(&str, &[usize])] = &[
            ("[\n1 {,\n2\n]\nnext", &[4]),
            (
                "f() {\nreturn 1\nend function\n[\n1 },\n2\n]\nnext",
                &[1, 2, 3, 7],
            ),
            ("g() {\n[\n1 },\n2\n]\n}\nnext", &[1, 5, 6]),
            (
                "(\nf() {\nend function\nlambda(x)\nx }\ny\nend lambda",
                &[4, 5, 6],
            ),
            // `with` の後の改行を読み飛ばした先が資源の束縛なら、節を始めないので `handle` の
            // 開きを降ろす（構文解析器と同じ区別。token::with_starts_clause）。
            (
                "f(handle {\nx\n}\nwith\nr = 1 do\nr\nend with\n)\nnext",
                &[1, 2, 6, 8],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn braces_inside_a_block_keep_the_enclosing_block_open() {
        // `{` で開いていない語のブロックの中の `}` と、文の始まりで篩でなくなった `{` の閉じの
        // `}` は、外側の `block {` の開きを降ろさない。ブロックの中の文の区切りを残し、
        // `end block` の後の `]` の前の改行は捨てる（02-03「Processing flow」の工程 2）。
        let cases: &[(&str, &[usize])] = &[
            (
                "[\nblock {\nif true then\n1\n}\n2\nend block\n]\nnext",
                &[2, 4, 5, 6, 8],
            ),
            (
                "[\nblock {\nPoint { x: 1\nbind a <- 1 }\n1\n2\nend block\n]\nnext",
                &[2, 3, 4, 5, 6, 8],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }
}
