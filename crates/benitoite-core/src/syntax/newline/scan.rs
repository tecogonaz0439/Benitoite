use super::super::lambda_bounds::Bounds;
use super::super::token::{
    Token, TokenKind, TokenValue, brace_after_result, brace_refinement_ahead, with_starts_clause,
};
use super::refinement;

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
    /// `refinement` の直後の `(`。対応する `)` の後の `where` が長い形の述語を始めるかを決める。
    refinement_head: bool,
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
            refinement_head: false,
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
    // 直前の `)` が `refinement` の直後の `(` を閉じたか。
    let mut closed_refinement_head = false;
    let mut strings = Vec::new();
    let mut input = tokens.into_iter();
    while let Some(mut token) = input.next() {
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
            while input
                .as_slice()
                .first()
                .is_some_and(|t| t.kind == K::LineBreak)
            {
                input.next();
            }
            let rest = input.as_slice();
            let next = rest.first().map(|t| t.kind);
            // 閉じの `}` が無い篩の `{` で、ファイルの終わりまで改行を捨てないようにする。
            // 篩の述語の続きにならない語で次の行が始まれば、開きを閉じたものとして扱い、
            // 続く文と宣言の区切りを残す（設計書 02-03「Error recovery」）。閉じの無い
            // 開きが重なっていれば、最も内側が篩でなくなるまで降ろす。降ろした開きは消さず、
            // 語のブロックを記さないブロックの `{` の開きに替える。構文解析器はこの `{` を文の中で
            // 閉じの無い `{` として数え、後の `}` をその閉じとして読むので、後の `}` が外側の
            // ブロックの `{` の開きを降ろさないようにする。
            while let Some(index) = innermost(&stack)
                && stack.get(index).is_some_and(|o| {
                    o.refinement_brace
                        && !refinement::closes_long_form(o.kind, rest.first(), rest.get(1))
                })
                && starts_statement(rest.first(), rest.get(1))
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
        let top = innermost(&stack).and_then(|i| stack.get(i)).map(|o| o.kind);
        if end_word && refinement::closes(kind, top) {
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
                stack.push(Opening {
                    refinement_head: refinement::opens_head(kind, previous),
                    ..Opening::new(kind, depth)
                });
            } else if kind == K::RParen {
                let head = stack.iter().rfind(|o| o.kind == K::LParen);
                closed_refinement_head = head.is_some_and(|o| o.refinement_head);
                close(&mut stack, K::LParen, &mut depth);
                die_message_depths.retain(|d| *d <= depth);
            } else if kind == K::RBracket {
                close(&mut stack, K::LBracket, &mut depth);
            } else if previous == Some(K::RParen)
                && closed_refinement_head
                && refinement::long_form_where(output.last(), &token, input.as_slice().first())
            {
                // 長い形の述語は `end refinement` まで括弧と同じく改行を読み飛ばし、閉じが無ければ
                // 篩の `{` と同じく文と宣言を始める語の前で降ろす（02-03「Processing flow」の工程 2）。
                depth = depth.saturating_add(1);
                stack.push(Opening {
                    refinement_brace: true,
                    ..Opening::new(K::KwRefinement, depth)
                });
            } else if kind == K::BadSymbol && symbol_is(&token, "{") {
                // 篩の `{` かを構文解析器の `refinement_ahead` に近い形で先に見る。
                // 篩は型の直後にだけ書けるので、直前が型の終わりになりうる字句のときだけ
                // 開きにする。直後が改行か `}` ならブロックの `{` として開きにしない。
                // ここで決めるのは改行を読み飛ばす範囲だけで、篩としての受理は構文解析器が
                // 決める（02-03「Type parsing」）。
                if refinement_brace_ahead(&output, &token, input.as_slice()) {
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
                close_brace(&mut stack, &mut depth, input.as_slice());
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
                    .as_slice()
                    .iter()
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
            | K::KwRefinement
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
/// だけ書けるので、直前が型を終えうる字句（名前の型・`]`・`)`・`end refinement` の `refinement`）の
/// ときに限る。`{` の後の形は
/// 構文解析器と同じ判定（`token::brace_refinement_ahead`）で見る。篩と読まない `{` は、型注釈の
/// 後のブロックである。
fn refinement_brace_ahead(output: &[Token], open: &Token, rest: &[Token]) -> bool {
    output.last().is_some_and(|token| {
        matches!(
            token.kind,
            TokenKind::UpperIdent
                | TokenKind::KwDie
                | TokenKind::RParen
                | TokenKind::RBracket
                | TokenKind::KwRefinement
        )
    }) && brace_refinement_ahead(open, rest, brace_after_result(open, output.iter().rev()))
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
    let brace = || refinement::brace(stack.iter().map(|o| (o.kind, o.refinement_brace)));
    let Some(index) = block.or_else(brace) else {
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
