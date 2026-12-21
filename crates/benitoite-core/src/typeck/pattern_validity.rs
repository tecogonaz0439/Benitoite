//! 型の述語の中の変数のパターンの検査と、正規表現のパターンの診断（設計書 01-06、02-10）。
//!
//! この検査は処理系だけの局所の検査である。証明の義務を作らず、証明書の照会や
//! 交換の書き出しへは現れない。処理系が受理するプログラムを減らすだけなので、
//! Lean との一致は保たれる。

use super::consts::PatternString;
use super::decls::{Decls, ValueContext};
use crate::base::{BindingId, NodeId, Span};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};
use crate::proof::outcome::Decision;
use crate::proof::query::{LogicQuery, StepLimit, VarSorts};
use crate::proof::regex::{regex_match_atom_signed, regex_pattern_atom_parts};
use crate::string_pattern::{
    self, DEPTH_LIMIT, ParseError, ParseErrorReason, REPEAT_LIMIT, RegexArena, SIZE_LIMIT,
};
use crate::syntax::ast::{Expr, Item, Literal, Module};
use crate::syntax::lexer::literal_char_span;
use crate::types::Ty;
use crate::types::refine::{
    Comparison, Pred, Sort, SortCtx, Term, TermVar, extend_conjuncts, regex_pattern_app,
};
use std::collections::BTreeSet;

/// 型の述語の検査で使う事実。束縛の型から開いた事実と、本体の枝の事実を合わせて持つ。
pub(super) struct PatternFacts<'a> {
    /// 束縛の型と枝の事実を、今の述語の番号に開いて並べたもの。
    pub(super) context: Vec<Pred>,
    /// 番号から sort を引く文脈。
    pub(super) values: &'a ValueContext,
}

/// 型の述語の `String.matches` のパターンが、正しいと分かる値だけであることを確かめる。
/// 示せない項と、その時の仮定の列を、述語の左から順に返す。
pub(super) fn unproved_patterns(pred: &Pred, facts: &PatternFacts<'_>) -> Vec<(Term, Vec<Pred>)> {
    enum Work<'a> {
        Visit(&'a Pred),
        Add(&'a Pred),
        Restore(usize),
    }
    let mut unproved = Vec::new();
    let mut assumed: Vec<Pred> = Vec::new();
    let mut stack = vec![Work::Visit(pred)];
    while let Some(work) = stack.pop() {
        match work {
            Work::Add(assumption) => assumed.push(assumption.clone()),
            Work::Restore(len) => assumed.truncate(len),
            Work::Visit(current) => match current {
                Pred::And(left, right) => {
                    stack.push(Work::Restore(assumed.len()));
                    stack.push(Work::Visit(right));
                    stack.push(Work::Add(left));
                    stack.push(Work::Visit(left));
                }
                Pred::Or(left, right) => {
                    stack.push(Work::Visit(right));
                    stack.push(Work::Visit(left));
                }
                Pred::Not(argument) => stack.push(Work::Visit(argument)),
                other @ (Pred::True
                | Pred::False
                | Pred::Eq(..)
                | Pred::Le(..)
                | Pred::Lt(..)
                | Pred::ObsEq(..)
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(_)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. }) => {
                    if let Some((_, pattern, _)) = regex_match_atom_signed(other) {
                        check_pattern(pattern, &assumed, facts, &mut unproved);
                    }
                }
            },
        }
    }
    unproved
}

fn check_pattern(
    pattern: &Term,
    assumed: &[Pred],
    facts: &PatternFacts<'_>,
    unproved: &mut Vec<(Term, Vec<Pred>)>,
) {
    if matches!(pattern, Term::String(_)) {
        return;
    }
    if positive_pattern_fact(pattern, assumed, facts) {
        return;
    }
    if prove_is_pattern(pattern, assumed, facts) {
        return;
    }
    unproved.push((pattern.clone(), assumed.to_vec()));
}

/// 連言を分けた中に、項 `pattern` についての正の `regexPattern` の原子があるか。
fn positive_pattern_fact(pattern: &Term, assumed: &[Pred], facts: &PatternFacts<'_>) -> bool {
    assumed
        .iter()
        .chain(facts.context.iter())
        .any(|fact| conjunct_has_positive_pattern(fact, pattern))
}

fn conjunct_has_positive_pattern(fact: &Pred, pattern: &Term) -> bool {
    let mut pending = vec![fact];
    while let Some(current) = pending.pop() {
        match current {
            Pred::And(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            other @ (Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::ObsEq(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(_)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::Or(..)
            | Pred::Not(_)) => {
                if let Some(term) = regex_pattern_atom_parts(other)
                    && term == pattern
                {
                    return true;
                }
            }
        }
    }
    false
}

/// 仮定と文脈の事実を前提にして、`isPattern(pattern)` を示す照会を既定の上限で一度だけ試す。
fn prove_is_pattern(pattern: &Term, assumed: &[Pred], facts: &PatternFacts<'_>) -> bool {
    let mut premises = Vec::with_capacity(assumed.len().saturating_add(facts.context.len()));
    premises.extend(assumed.iter().cloned());
    premises.extend(facts.context.iter().cloned());
    let goal = Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: regex_pattern_app(pattern.clone()),
        right: Term::Boolean(true),
    };
    let mut variables = BTreeSet::new();
    for premise in &premises {
        collect_pred_vars(premise, &mut variables);
    }
    collect_pred_vars(&goal, &mut variables);
    let mut sorts = VarSorts::new();
    for variable in variables {
        let sort = match &variable {
            TermVar::Bound(index) => facts.values.bound(*index),
            TermVar::Local(id) => facts.values.local(*id),
            TermVar::ArgSlot { call, index } => facts.values.arg_slot(*call, *index),
        };
        if let Some(sort) = sort {
            if sorts.insert(variable, sort).is_err() {
                return false;
            }
        } else {
            return false;
        }
    }
    let query = LogicQuery {
        premises,
        goal,
        sorts,
    };
    matches!(
        crate::proof::decide::decide(&query, StepLimit::default_limit()),
        Ok(outcome) if matches!(outcome.decision, Decision::Proved { .. })
    )
}

fn collect_pred_vars(pred: &Pred, out: &mut BTreeSet<TermVar>) {
    let mut preds = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(right);
                preds.push(left);
            }
            Pred::Not(argument) => preds.push(argument),
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right)
            | Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Var(variable) => {
                out.insert(variable.clone());
            }
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => terms.push(inner),
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::DataValue { fields: items, .. } => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().chain(values.iter()).flatten());
            }
            Term::App { arguments, .. } => {
                terms.extend(arguments.iter().flatten());
            }
            Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
}

/// 述語の中に、値の束縛の番号（`TermVar::Bound`）が残るか。
pub(super) fn pred_has_bound(pred: &Pred) -> bool {
    let mut variables = BTreeSet::new();
    collect_pred_vars(pred, &mut variables);
    variables
        .iter()
        .any(|variable| matches!(variable, TermVar::Bound(_)))
}

/// 項が本体の局所（`TermVar::Local`）を読むか。
pub(super) fn term_mentions_local(term: &Term) -> bool {
    let mut terms = vec![term];
    while let Some(term) = terms.pop() {
        match term {
            Term::Var(TermVar::Local(_)) => return true,
            Term::Var(TermVar::Bound(_) | TermVar::ArgSlot { .. }) => {}
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => terms.push(inner),
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::DataValue { fields: items, .. } => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().chain(values.iter()).flatten());
            }
            Term::App { arguments, .. } => {
                terms.extend(arguments.iter().flatten());
            }
            Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    false
}

/// 左から先に書いた `matches` の右側に `isPattern` の条件がある形か。
pub(super) fn order_hint_needed(pred: &Pred, unproved: &[Term]) -> bool {
    let Pred::And(left, right) = pred else {
        return false;
    };
    let left_has_match = unproved.iter().any(|term| pred_contains_match(left, term));
    left_has_match
        && unproved
            .iter()
            .any(|term| pred_contains_pattern(right, term))
}

fn pred_contains_match(pred: &Pred, term: &Term) -> bool {
    let mut pending = vec![pred];
    while let Some(current) = pending.pop() {
        match current {
            Pred::And(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            other @ (Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::ObsEq(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(_)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::Or(..)
            | Pred::Not(_)) => {
                if let Some((_, pattern, _)) = regex_match_atom_signed(other)
                    && pattern == term
                {
                    return true;
                }
            }
        }
    }
    false
}

fn pred_contains_pattern(pred: &Pred, term: &Term) -> bool {
    let mut pending = vec![pred];
    while let Some(current) = pending.pop() {
        match current {
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            Pred::Not(argument) => pending.push(argument),
            other @ (Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::ObsEq(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(_)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }) => {
                if let Some(pattern) = regex_pattern_atom_parts(other)
                    && pattern == term
                {
                    return true;
                }
            }
        }
    }
    false
}

/// 失敗した葉の行き先の篩が、値そのものについての正の `regexPattern` の原子だけでできているか。
pub(super) fn leaf_is_pattern_goal(
    outcome: &super::RefineOutcome,
    site: u32,
    variances: &crate::base::BindingMap<Vec<crate::types::variance::Variance>>,
) -> bool {
    let to = if site == u32::MAX {
        &outcome.to
    } else {
        let Some(leaf) = super::refine_check::failing_site(outcome, variances, site) else {
            return false;
        };
        return leaf_is_pattern_type(&leaf.to);
    };
    leaf_is_pattern_type(to)
}

pub(super) fn leaf_is_pattern_type(to: &Ty) -> bool {
    let Ty::Refined(refined) = to else {
        return false;
    };
    let mut leaves = Vec::new();
    extend_conjuncts(&mut leaves, refined.pred());
    !leaves.is_empty()
        && leaves
            .iter()
            .all(|leaf| regex_pattern_atom_parts(leaf) == Some(&Term::Var(TermVar::Bound(0))))
}

/// 診断の位置に使う式を、モジュールの宣言から探す。節点の番号があればそれで、
/// 無ければソースの範囲で探す。
pub(super) fn find_value_expr(asts: &[Module], span: Span, node: Option<NodeId>) -> Option<&Expr> {
    if let Some(node) = node
        && let Some(found) = scan_modules(asts, &|expr| expr.id() == node)
        && !is_hidden_binding_name(found)
    {
        return Some(found);
    }
    scan_modules(asts, &|expr| {
        expr.span() == span && !is_hidden_binding_name(expr)
    })
}

/// 処理系が引数を文へ出すときに作る隠れた束縛の名前か。元の式の範囲を持つ
/// 隠れた束縛の右辺を残りの探索で見つける。
fn is_hidden_binding_name(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Name(name)
            if name
                .path
                .last()
                .is_some_and(|segment| {
                    segment
                        .text
                        .starts_with(crate::pipeline::hoist::HIDDEN_PREFIX)
                })
    )
}

fn scan_modules<'a>(asts: &'a [Module], matches: &dyn Fn(&Expr) -> bool) -> Option<&'a Expr> {
    for module in asts {
        for top in &module.decls {
            let found = match &top.item {
                Item::Const(c) => scan_expr(&c.value, matches),
                Item::Fn(f) => f.body.as_ref().and_then(|body| scan_block(body, matches)),
                Item::Impl(implementation) => implementation.fns.iter().find_map(|method| {
                    method
                        .decl
                        .body
                        .as_ref()
                        .and_then(|body| scan_block(body, matches))
                }),
                Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => None,
            };
            if found.is_some() {
                return found;
            }
        }
    }
    None
}

fn scan_expr<'a>(root: &'a Expr, matches: &dyn Fn(&Expr) -> bool) -> Option<&'a Expr> {
    let mut found = None;
    super::consts::visit_expr(root, &mut |expr| {
        if found.is_none() && matches(expr) {
            found = Some(expr);
        }
    });
    found
}

fn scan_block<'a>(
    block: &'a crate::syntax::ast::Block,
    matches: &dyn Fn(&Expr) -> bool,
) -> Option<&'a Expr> {
    let mut found = None;
    super::consts::visit_block(block, &mut |expr| {
        if found.is_none() && matches(expr) {
            found = Some(expr);
        }
    });
    found
}

fn direct_string_literal(expression: &Expr) -> Option<Span> {
    let mut cursor = expression;
    loop {
        match cursor {
            Expr::Paren(paren) => cursor = &paren.inner,
            Expr::Lit(lit) => {
                return matches!(lit.lit, Literal::Str(_)).then_some(lit.span);
            }
            Expr::Interp(_)
            | Expr::Name(_)
            | Expr::Unit(_)
            | Expr::List(_)
            | Expr::Call(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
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
}

/// 直接書いたリテラルの字句の範囲から、解析器の文字の位置をソースの範囲へ写す。
pub(super) fn pattern_char_span(decls: &Decls<'_>, literal: Span, position: usize) -> Option<Span> {
    let source = std::str::from_utf8(decls.sources.get(literal.file)?.text()).ok()?;
    literal_char_span(source, literal, position)
}

fn literal_source<'a>(decls: &'a Decls<'_>, literal: Span) -> Option<&'a str> {
    std::str::from_utf8(decls.sources.get(literal.file)?.text()).ok()
}

fn pattern_help_key(reason: ParseErrorReason, pattern: &str, error: &ParseError) -> &'static str {
    match reason {
        ParseErrorReason::Malformed => "help_malformed",
        ParseErrorReason::NestedQuantifier => "help_nested",
        ParseErrorReason::SizeLimit => "help_size",
        ParseErrorReason::DepthLimit => "help_depth",
        ParseErrorReason::RepeatLimit => "help_repeat",
        ParseErrorReason::OutsideDialect => {
            let chars: Vec<char> = pattern.chars().collect();
            let position = error.position;
            let current = chars.get(position).copied();
            let previous = position
                .checked_sub(1)
                .and_then(|index| chars.get(index).copied());
            if previous == Some('\\') {
                match current {
                    Some('d') if !in_character_class(&chars, position.saturating_sub(1)) => {
                        "help_dialect_digit"
                    }
                    Some('w') if !in_character_class(&chars, position.saturating_sub(1)) => {
                        "help_dialect_word"
                    }
                    Some('s') if !in_character_class(&chars, position.saturating_sub(1)) => {
                        "help_dialect_space"
                    }
                    _ => "help_dialect_other",
                }
            } else if matches!(current, Some('&' | '~'))
                && current.is_some_and(|c| chars.get(position.saturating_add(1)) == Some(&c))
            {
                "help_dialect_set"
            } else if (current == Some('^') && position == 0)
                || (current == Some('$') && position.saturating_add(1) == chars.len())
            {
                "help_dialect_anchors"
            } else {
                "help_dialect_other"
            }
        }
    }
}

fn in_character_class(chars: &[char], upto: usize) -> bool {
    let mut inside = false;
    let mut index = 0usize;
    while index < upto {
        match chars.get(index) {
            Some('\\') => index = index.saturating_add(2),
            Some('[') if !inside => {
                inside = true;
                index = index.saturating_add(1);
            }
            Some(']') if inside => {
                inside = false;
                index = index.saturating_add(1);
            }
            Some(_) => index = index.saturating_add(1),
            None => break,
        }
    }
    inside
}

/// 直前の連続する `\` の数が奇数なら、その文字はエスケープされている。
fn is_escaped(chars: &[char], index: usize) -> bool {
    let mut backslashes = 0usize;
    let mut probe = index;
    while probe > 0 {
        probe = probe.saturating_sub(1);
        if chars.get(probe) == Some(&'\\') {
            backslashes = backslashes.saturating_add(1);
        } else {
            break;
        }
    }
    backslashes & 1 == 1
}

fn escape_source_text(decoded: &str, raw: bool) -> String {
    if raw {
        return decoded.to_string();
    }
    let mut text = String::new();
    for c in decoded.chars() {
        match c {
            '\\' => text.push_str("\\\\"),
            '"' => text.push_str("\\\""),
            '$' => text.push_str("\\$"),
            c => text.push(c),
        }
    }
    text
}

fn pattern_edits(decls: &Decls<'_>, literal: Span, pattern: &str, error: &ParseError) -> Vec<Edit> {
    let Some(source) = literal_source(decls, literal) else {
        return Vec::new();
    };
    let raw = source
        .as_bytes()
        .get(usize::try_from(literal.start.0).unwrap_or(usize::MAX))
        == Some(&b'r');
    let chars: Vec<char> = pattern.chars().collect();
    let replacement = |start: usize, end: usize, text: &str| -> Option<Edit> {
        if start >= end || end > chars.len() {
            return None;
        }
        let first = literal_char_span(source, literal, start)?;
        let last = literal_char_span(source, literal, end.saturating_sub(1))?;
        Some(Edit {
            span: Span {
                file: first.file,
                start: first.start,
                end: last.end,
            },
            replacement: text.to_string(),
        })
    };
    let apply = |operations: &[(usize, usize, String)]| -> Vec<Edit> {
        let mut candidate = String::new();
        let mut cursor = 0usize;
        for (start, end, text) in operations {
            if *start < cursor || *start >= *end || *end > chars.len() {
                return Vec::new();
            }
            candidate.extend(chars.iter().skip(cursor).take(start.saturating_sub(cursor)));
            candidate.push_str(text);
            cursor = *end;
        }
        candidate.extend(chars.iter().skip(cursor));
        if parse_pattern_text(&candidate).is_err() {
            return Vec::new();
        }
        let mut edits = Vec::with_capacity(operations.len());
        for (start, end, text) in operations {
            let escaped = escape_source_text(text, raw);
            let Some(edit) = replacement(*start, *end, &escaped) else {
                return Vec::new();
            };
            edits.push(edit);
        }
        edits
    };
    match error.reason {
        ParseErrorReason::OutsideDialect => {
            let mut operations: Vec<(usize, usize, String)> = Vec::new();
            let mut inside_class = false;
            let mut index = 0usize;
            while let Some(&c) = chars.get(index) {
                if c == '\\' {
                    let next = chars.get(index.saturating_add(1)).copied();
                    if !inside_class {
                        let decoded = match next {
                            Some('d') => Some("[0-9]"),
                            Some('w') => Some("[A-Za-z0-9_]"),
                            Some('s') => Some("[ \\t\\n\\r]"),
                            _ => None,
                        };
                        if let Some(decoded) = decoded {
                            let end = index.saturating_add(2);
                            if end <= chars.len() {
                                operations.push((index, end, decoded.to_string()));
                                index = end;
                                continue;
                            }
                        }
                    }
                    index = index.saturating_add(2);
                    continue;
                }
                if c == '[' && !inside_class {
                    inside_class = true;
                } else if c == ']' && inside_class {
                    inside_class = false;
                }
                index = index.saturating_add(1);
            }
            if chars.first() == Some(&'^') {
                operations.push((0, 1, String::new()));
            }
            if chars.last() == Some(&'$') {
                let last = chars.len().saturating_sub(1);
                let mut backslashes = 0usize;
                let mut probe = last;
                while probe > 0 {
                    probe = probe.saturating_sub(1);
                    if chars.get(probe) == Some(&'\\') {
                        backslashes = backslashes.saturating_add(1);
                    } else {
                        break;
                    }
                }
                if backslashes & 1 == 0 {
                    operations.push((last, chars.len(), String::new()));
                }
            }
            operations.sort_by_key(|(start, _, _)| *start);
            apply(&operations)
        }
        ParseErrorReason::NestedQuantifier => {
            let start = error.position;
            if !matches!(chars.get(start), Some('*' | '+' | '?'))
                || is_escaped(&chars, start)
                || in_character_class(&chars, start)
            {
                return Vec::new();
            }
            // 重ねた記号の並びだけを消す。直前の記号との組が、意味を変えない組のときだけ消す。
            let removable = |previous: char, current: char| {
                matches!(
                    (previous, current),
                    ('*', '*' | '+' | '?') | ('+', '+' | '?') | ('?', '?')
                )
            };
            let mut operations: Vec<(usize, usize, String)> = Vec::new();
            let mut index = start;
            let mut previous = start
                .checked_sub(1)
                .and_then(|index| chars.get(index).copied());
            while let Some(&current) = chars.get(index) {
                if !matches!(current, '*' | '+' | '?')
                    || is_escaped(&chars, index)
                    || in_character_class(&chars, index)
                {
                    break;
                }
                let Some(previous_char) = previous else {
                    break;
                };
                if !removable(previous_char, current) {
                    return Vec::new();
                }
                operations.push((index, index.saturating_add(1), String::new()));
                previous = Some(current);
                index = index.saturating_add(1);
            }
            if operations.is_empty() {
                return Vec::new();
            }
            apply(&operations)
        }
        ParseErrorReason::Malformed
        | ParseErrorReason::SizeLimit
        | ParseErrorReason::DepthLimit
        | ParseErrorReason::RepeatLimit => Vec::new(),
    }
}

fn parse_pattern_text(pattern: &str) -> Result<(), ParseError> {
    let mut arena = RegexArena::new();
    string_pattern::parse(&mut arena, pattern).map(|_| ())
}

pub(super) fn reason_text(reason: ParseErrorReason) -> String {
    match reason {
        ParseErrorReason::Malformed => "malformed pattern".to_string(),
        ParseErrorReason::NestedQuantifier => "repetition operators cannot be stacked".to_string(),
        ParseErrorReason::OutsideDialect => {
            "pattern uses syntax outside the supported dialect".to_string()
        }
        ParseErrorReason::SizeLimit => {
            format!("pattern exceeds the size limit of {SIZE_LIMIT}")
        }
        ParseErrorReason::DepthLimit => {
            format!("pattern exceeds the nesting depth limit of {DEPTH_LIMIT}")
        }
        ParseErrorReason::RepeatLimit => {
            format!("repetition count exceeds the limit of {REPEAT_LIMIT}")
        }
    }
}

pub(super) fn unproved_reason_text() -> &'static str {
    "cannot prove that the pattern value is valid"
}

/// 解析器の誤りから E0482 を組み立てる。
pub(super) fn invalid_pattern_diagnostic(
    decls: Option<&Decls<'_>>,
    expression: &Expr,
    primary_fallback: Span,
    pattern: &str,
    error: ParseError,
    origins: &BTreeSet<BindingId>,
) -> Diagnostic {
    let literal = direct_string_literal(expression);
    let primary = if let Some(literal_span) = literal {
        decls
            .and_then(|decls| pattern_char_span(decls, literal_span, error.position))
            .unwrap_or(literal_span)
    } else {
        primary_fallback
    };
    let mut builder = DiagBuilder::new(DiagCode::E0482)
        .arg("reason", reason_text(error.reason))
        .primary(primary);
    if literal.is_none()
        && let Some(decls) = decls
    {
        builder = super::checked_args::origin_labels_uncached(decls, builder, origins);
    }
    let key = pattern_help_key(error.reason, pattern, &error);
    let edits = match (decls, literal) {
        (Some(decls), Some(literal_span)) => pattern_edits(decls, literal_span, pattern, &error),
        _ => Vec::new(),
    };
    builder = if edits.is_empty() {
        builder.help(key)
    } else {
        builder.help_edits(key, edits)
    };
    builder.build()
}

/// 正しいと分からないパターンの E0482 を組み立てる。
pub(super) fn unproved_pattern_diagnostic(
    decls: Option<&Decls<'_>>,
    primary: Span,
    origins: &BTreeSet<BindingId>,
    constant_type_help: bool,
    order_hint: bool,
) -> Diagnostic {
    let mut builder = DiagBuilder::new(DiagCode::E0482)
        .arg("reason", unproved_reason_text())
        .primary(primary);
    if let Some(decls) = decls {
        builder = super::checked_args::origin_labels_uncached(decls, builder, origins);
    }
    if constant_type_help {
        builder = builder.help("help_const_type");
    } else {
        builder = builder.help("help_unknown");
        if order_hint {
            builder = builder.help("help_order");
        }
    }
    builder.build()
}

/// 普通の式の義務がパターンの正しさだけで失敗したときの診断。
pub(super) fn ordinary_pattern_diagnostic(
    decls: &Decls<'_>,
    expression: Option<&Expr>,
    primary: Span,
) -> Diagnostic {
    let Some(expression) = expression else {
        return unproved_pattern_diagnostic(Some(decls), primary, &BTreeSet::new(), false, false);
    };
    match super::consts::pattern_string(decls, expression) {
        PatternString::Known { value, origins } => {
            if let Err(error) = parse_pattern_text(&value) {
                invalid_pattern_diagnostic(
                    Some(decls),
                    expression,
                    expression.span(),
                    &value,
                    error,
                    &origins,
                )
            } else {
                unproved_pattern_diagnostic(Some(decls), expression.span(), &origins, true, false)
            }
        }
        PatternString::Unknown | PatternString::BudgetExceeded | PatternString::Invalid => {
            unproved_pattern_diagnostic(
                Some(decls),
                expression.span(),
                &BTreeSet::new(),
                false,
                false,
            )
        }
    }
}

/// 値が定数の式で、解析に失敗するときだけ、`ordinary_pattern_diagnostic` と同じ
/// E0482 を返す。正しいパターンや値の分からない式には `None` を返す。
pub(super) fn invalid_constant_pattern_diagnostic(
    decls: &Decls<'_>,
    expression: Option<&Expr>,
) -> Option<Diagnostic> {
    let expression = expression?;
    let PatternString::Known { value, origins } = super::consts::pattern_string(decls, expression)
    else {
        return None;
    };
    let error = parse_pattern_text(&value).err()?;
    Some(invalid_pattern_diagnostic(
        Some(decls),
        expression,
        expression.span(),
        &value,
        error,
        &origins,
    ))
}
