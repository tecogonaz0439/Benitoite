//! 型検査の診断に埋める固定の文言（設計書 02-10「Message language」）。

pub(super) const MAIN_MODULE: &str = "main";
pub(super) const STANDARD_PACKAGE: &str = "Benitoite";
pub(super) const INTEGER_OVERFLOW: &str = "integer overflow";
pub(super) const DECIMAL_OVERFLOW: &str = "Decimal overflow";
pub(super) const DIVISION_BY_ZERO: &str = "division by zero";
pub(super) const INTEGER_TO_STRING: &str = "Integer.toString";
pub(super) const FLOAT_TO_STRING: &str = "Float.toString";
pub(super) const CHARACTER_TO_STRING: &str = "Character.toString";
pub(super) const FORMAT_EMPTY_TYPES: &str =
    "no types (sign and zero padding require a numeric type)";
pub(super) const COVERAGE_MATCH: &str = "this `match` covers every value";
pub(super) const COVERAGE_PATTERN: &str = "this pattern matches every value";
pub(super) fn type_declaration(name: &str, file: &str, line: u32, column: u32) -> String {
    format!("`{name}` is declared at {file}:{line}:{column}")
}
pub(super) fn future_shape(name: &str, record: bool) -> String {
    if record {
        format!("<future shape of {name}>")
    } else {
        format!("<future constructor of {name}>")
    }
}
pub(super) const TYPE_DEPTH: &str = " levels in a type";
pub(super) const TYPE_NODES: &str = " nodes in a type";

pub(super) fn numeric_suffix(ty: crate::types::builtin::BuiltinTypeId) -> Option<&'static str> {
    use crate::types::builtin::BuiltinTypeId as B;
    match ty {
        B::INTEGER => Some("s64"),
        B::FLOAT => Some("f64"),
        B::BYTE => Some("u8"),
        B::INTEGER8 => Some("s8"),
        B::INTEGER16 => Some("s16"),
        B::INTEGER32 => Some("s32"),
        B::UNSIGNED_INTEGER16 => Some("u16"),
        B::UNSIGNED_INTEGER32 => Some("u32"),
        B::UNSIGNED_INTEGER64 => Some("u64"),
        B::FLOAT32 => Some("f32"),
        _ => None,
    }
}

pub(super) fn const_string_limit(limit: u64) -> String {
    format!("the string would exceed the limit of {limit} bytes")
}
pub(super) fn const_list_limit(limit: u64) -> String {
    format!("the list would exceed the limit of {limit} elements")
}
pub(super) fn const_budget_limit(limit: usize) -> String {
    format!("the constants would exceed the budget of {limit} bytes")
}

/// 演算子の診断に示す綴り。理由の種類と既定値は呼ぶ側で決める。
pub(super) fn operator_spelling(op: super::infer::OpName) -> &'static str {
    use super::infer::OpName;
    use crate::syntax::ast::{BinOp, UnOp};
    match op {
        OpName::Un(UnOp::Neg) => "-",
        OpName::Un(UnOp::Not) => "not",
        OpName::Bin(b) => match b {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::IntDiv => "div",
            BinOp::Mod => "mod",
            BinOp::Eq => "=",
            BinOp::Ne => "<>",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "and",
            BinOp::Or => "or",
        },
    }
}
/// 戻り値の修正案に示す関数の呼び方。
pub(super) const FUNCTION: &str = "function";
/// 戻り値の修正案に示すラムダの呼び方。
pub(super) const LAMBDA: &str = "lambda";

pub(super) const USES_STATE: &str = " uses State";

/// 契約の宣言順を、診断の名前の一覧でも維持する。
pub(super) fn parameter_names(names: &[String]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// E0711 に示す範囲パラメータの宣言。並びは呼ぶ側が作る。
pub(super) fn range_declaration(name: &str, kind: crate::types::scope::Kind) -> String {
    format!("range {name}: {}", super::decls::kind_label(kind))
}

/// 関数型の表示の前に付ける範囲パラメータの並び。範囲を持たない署名は変えない。
pub(super) fn with_range_declarations(ranges: &str, shown: String) -> String {
    if ranges.is_empty() {
        shown
    } else {
        format!("[{ranges}] {shown}")
    }
}

/// E0609 は探索・列挙・記憶のいずれの上限でも同じ拒否を示す。
pub(super) fn coverage_limits() -> String {
    use super::limits::{
        MAX_COVERAGE_ENUM_WORK, MAX_COVERAGE_KEY_BYTES, MAX_COVERAGE_MEMO_CELLS, MAX_COVERAGE_WORK,
    };
    format!(
        "{MAX_COVERAGE_WORK} search cells, {MAX_COVERAGE_ENUM_WORK} enumeration/key steps, {MAX_COVERAGE_MEMO_CELLS} memo cells, {MAX_COVERAGE_KEY_BYTES} key bytes"
    )
}

/// 必須判定の予算の超過の範囲と資源の語。
pub(super) const SCOPE_BUDGET_BODY: &str = "body";
pub(super) const SCOPE_BUDGET_WHOLE: &str = "whole";
pub(super) const SCOPE_BUDGET_OPERATIONS: &str = "operations";
pub(super) const OPERATION: &str = "operation";
pub(super) const SCOPE_BUDGET_ITEMS: &str = "items";

/// 局所解析の上限の値。三桁ごとに区切る（例: 65,536）。
pub(super) fn scope_budget_limit(limit: u64) -> String {
    let digits = limit.to_string();
    let mut shown = String::with_capacity(digits.len().saturating_add(digits.len() / 3));
    for (index, digit) in digits.chars().enumerate() {
        if index != 0 && (digits.len().saturating_sub(index)) % 3 == 0 {
            shown.push(',');
        }
        shown.push(digit);
    }
    shown
}

/// 番号付けの実装固有の上限。局所解析の四上限と区別して表示する。
pub(super) fn scope_numbering_limit(limit: u64) -> String {
    limit.to_string()
}

pub(super) const SCOPE_CONTRACT_ANNOTATION: &str =
    "the scope contract is required by this annotation";
pub(super) const SCOPE_SUCCESS_CHECK: &str = "the same successful checked value originates here";
pub(super) const SCOPE_LITERAL_SOURCE: &str =
    "the selected scope comes from literal check conditions";
pub(super) const SCOPE_UNKNOWN_CONDITIONS: &str =
    "the check conditions are not statically known at this call";
pub(super) const SCOPE_UNKNOWN_SOURCE: &str =
    "no local provenance for the same successful checked value at this call";
pub(super) const SCOPE_NUMBERING_SOURCE: &str =
    "numbering stopped; every Scope rule in this definition requires Top";
pub(super) const SCOPE_BUDGET_SOURCE: &str = "the final pass of local Scope analysis remains over budget; checked-value provenance was forgotten";
/// 全ての対象の範囲の語。範囲の字面と違い、逆引用符で囲まない。
pub(super) const SCOPE_TOP: &str = "Top (all targets)";
/// 範囲の並びの区切り。
const SCOPE_LIST_SEPARATOR: &str = ", ";
/// 実装のメソッドの定義の鍵の印（`source_input` の鍵の形）。
const IMPL_KEY: &str = "%impl:";

/// 既知の Top と並び自体の欠けを区別できるよう、Top も閉じた範囲として保持する
/// （設計書 02-10「JSON format」、06-01「Non-executing inspection report for main」）。
pub(super) fn diagnostic_scope_range(
    index: &crate::types::builtin::RangeIndex,
    variable_name: impl FnOnce() -> crate::types::RangeVariableName,
) -> crate::diag::data::ScopeRange {
    use crate::diag::data::ScopeRange;
    match index.range() {
        Some(range) => ScopeRange::Fixed(range.clone()),
        None => ScopeRange::Variable(variable_name()),
    }
}

/// 範囲の並びを注記に埋める形にする。範囲の字面は逆引用符で囲み、全ての対象は語で示す。
pub(super) fn scope_ranges_text(ranges: &[crate::diag::data::ScopeRange]) -> String {
    use crate::{diag::data::ScopeRange, types::scope::expr::RangeExpr};
    ranges
        .iter()
        .map(|range| match range {
            ScopeRange::Fixed(RangeExpr::TOP) => SCOPE_TOP.to_owned(),
            ScopeRange::Fixed(_) | ScopeRange::Variable(_) => format!("`{}`", range.suffix()),
        })
        .collect::<Vec<_>>()
        .join(SCOPE_LIST_SEPARATOR)
}

/// 人向けの文と JSON で同じ定義名を使う。実装の種類を人向けの文に埋めても、JSON の
/// 名前には含めない（設計書 02-10「JSON format」）。
pub(super) fn scope_definition(key: &str) -> (crate::diag::data::ScopeDefinition, String) {
    use crate::diag::data::ScopeDefinition;
    match key.split_once(IMPL_KEY) {
        Some((module, rest)) => {
            let method = match rest.rsplit_once(':') {
                Some((_, method)) => method,
                None => rest,
            };
            let name = if module.is_empty() {
                method.to_owned()
            } else {
                format!("{module}.{method}")
            };
            let display = scope_note("impl_method", &[("name", name.clone())]);
            (ScopeDefinition::ImplementMethod(name), display)
        }
        None => {
            let name = key.trim_start_matches('.');
            (ScopeDefinition::Named(name.to_owned()), format!("`{name}`"))
        }
    }
}

/// E0519 の組み立ての後に加える注記。値を解析から求めた後に、表の型板で文を作る。
pub(super) fn scope_note(key: &str, args: &[(&'static str, String)]) -> String {
    crate::diag::extra_text(crate::diag::DiagCode::E0519, key, args)
}

/// 範囲の許容の誤りを、同じ形で組み立てる。呼び出し元は操作の名前を渡す。
pub(super) fn scope_admission_diagnostic(
    effect: &str,
    span: crate::base::Span,
) -> crate::diag::Diagnostic {
    use crate::diag::data::{DiagData, ScopeData, ScopeReason, ScopeRole};
    let reason = ScopeReason::NotCovered;
    let mut diagnostic = crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0519)
        .arg("effect", effect)
        .primary_label(span, "scope_label")
        .note("scope_rule")
        .help("scope_rule")
        .build();
    diagnostic.data = Some(Box::new(DiagData::Scope(ScopeData {
        role: ScopeRole::Admission,
        reason,
        definition: None,
        surface_preorder: None,
        required: None,
        known: None,
        uncovered_atom: None,
        source: None,
        budget: Vec::new(),
    })));
    diagnostic
}

/// 範囲パラメータの範囲を一つに決められない位置の種類。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ScopeUndetermined {
    /// 範囲パラメータを持つ関数を値として使う位置。期待型が範囲を決めない。
    FunctionValue,
    /// 範囲パラメータを持つ関数の呼び出し。引数の型と結果の期待が範囲を決めない。
    Call,
}

/// 範囲が決まらない形の拒否を組み立てる。決まらない範囲を Top で補わずに断ったことを、
/// 覆われない形と区別して主文と注記で示し、機械の読み手には範囲の引数が決まらない理由を渡す
/// （設計書 01-06「Scoped opaque standard types」、02-10「Internal representation of diagnostics」の `undeterminedRange`）。
pub(super) fn scope_undetermined_diagnostic(
    effect: &str,
    span: crate::base::Span,
    position: ScopeUndetermined,
) -> crate::diag::Diagnostic {
    use crate::diag::data::{DiagData, ScopeData, ScopeReason, ScopeRole};
    let reason = ScopeReason::UndeterminedRange;
    let (note, help) = match position {
        ScopeUndetermined::FunctionValue => ("undetermined_value", "undetermined_value_help"),
        ScopeUndetermined::Call => ("undetermined_call", "undetermined_call_help"),
    };
    let mut diagnostic = crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0519)
        .arg("effect", effect)
        .primary_label(span, "undetermined_label")
        .note(note)
        .help(help)
        .build_variant("undetermined");
    diagnostic.data = Some(Box::new(DiagData::Scope(ScopeData {
        role: ScopeRole::Admission,
        reason,
        definition: None,
        surface_preorder: None,
        required: None,
        known: None,
        uncovered_atom: None,
        source: None,
        budget: Vec::new(),
    })));
    diagnostic
}

pub(super) const FIXED_SCOPE_REQUIRED: &str = "unresolved range reached fixed scope analysis";

pub(super) const CHECKED_RECORD_REFINEMENT_MISSING: &str =
    "standard checked record has no nontrivial refinement";

pub(super) const CONDITION_TYPE_MISSING: &str = "checked condition expression has no inferred type";

// ---- 篩の判定の拒否（E0474）の注記（設計書 02-10「Refinement decision diagnostics」） ----

/// 篩の判定の拒否の注記に示す既知の事実の数の上限。超えた分は数だけを示す。
pub(super) const KNOWN_FACTS_LIMIT: usize = 8;
/// 反例の割り当ての表示の上限（`…` を含む）。値の表示の上限と同じ大きさにする
/// （設計書 06-04「Reporting results」）。
pub(super) const COUNTEREXAMPLE_BYTES: usize = 4096;
/// 既知の事実が無いときの語。
pub(super) const NO_KNOWN_FACTS: &str = "none beyond the types' value ranges";
/// 表示を上限で切ったことを示す印。
pub(super) const TRUNCATED: &str = "…";
/// 名前を引けない局所の呼び方。
pub(super) const UNNAMED_LOCAL: &str = "a local value";
/// 表示から消えた、隠れた束縛を読む層の注記。隠れた束縛は利用者が書いた名前を
/// 持たないので、型の表示では層ごと落ちる（設計書 02-10「Diagnostic codes」）。
pub(super) const HIDDEN_REFINEMENT_OMITTED: &str = "the destination type has a refinement that is omitted from this display because it refers to an unnamed intermediate value";
/// 反例の中の、名前を引けない関数型の前の引数。
const UNNAMED_PARAMETER: &str = "an earlier parameter of the function type";
/// 反例の後ろの変数を数だけで示す句（`, and 18446744073709551615 more`）が収まる
/// 大きさ。値を描く前にこの分を残し、割り当ての全体を上限の内に収める。
const COUNTEREXAMPLE_MORE_RESERVE: usize = 32;
/// 一つの値を描き始めるのに要る最小の大きさ。引用符・切った印・閉じる引用符と
/// 一文字の逃がし（`\u{10ffff}` の 10 バイト）が収まる。これより残りが少なければ、
/// 値を描かずに残りの変数を数で示す。
const COUNTEREXAMPLE_VALUE_MIN: usize = 24;
/// 空の bytes の値。
const EMPTY_BYTES: &str = "Bytes.empty()";
/// bytes の値の要素の並びの前後。
const BYTES_OPEN: &str = "Bytes.fromList([";
const BYTES_CLOSE: &str = "])";
/// 空の対応・集合の値（`Trait.Show` の Map・Set の書式）。
const EMPTY_MAP: &str = "Map.fromList([])";
const EMPTY_SET: &str = "Set.fromList([])";
/// 空の列の値。
const EMPTY_LIST: &str = "[]";
/// 値の並びの区切り。
const LIST_SEPARATOR: &str = ", ";

/// 篩の判定の拒否の行き先の位置。義務を作った位置から決める（設計書 02-10「Refinement decision diagnostics」）。
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum RefinePosition {
    /// 名前の分かる関数の呼び出しの引数。
    Argument { function: String, name: String },
    /// 関数の結果（本体の値と宣言した結果型）。
    Result { function: String },
    /// record の欄。
    Field { record: String, field: String },
    /// 構成子の引数。`index` は 1 から数える。
    ConstructorArgument { constructor: String, index: usize },
    /// 名前で示さない位置。制約の理由の種類で示す（束縛・定数の注釈、return、
    /// resume、引数の位置の名前を引けない呼び出しなど）。
    Annotation(super::infer::ReasonKind),
    /// 行き先の位置の中の、比べる向きが反対になる位置（関数型の引数の中・反変の型引数の
    /// 中）。中の位置は外の行き先の位置で示す。求める条件は元の値の側の型が持つ。
    Contravariant(Box<RefinePosition>),
    /// 等しさを求める不変の型引数。`ty` はその型引数を持つ型の表示、`index` は型引数の
    /// 位置（1 から数える。引けなければ `None`）である。
    Invariant { ty: String, index: Option<usize> },
    /// 関数型の効果の行。`effect` は覆われない効果の表示である。
    EffectRow { effect: String },
    /// 明示の `block` の出口で外へ出る値。
    BlockExit,
}

/// 篩の判定の拒否の主位置と行き先の位置。
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct RefineSite {
    pub span: crate::base::Span,
    pub position: RefinePosition,
}

/// 行き先が求める条件の示し方。
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum RequiredCondition {
    /// 頂上の篩の述語（型の表示と同じ書式）。
    Predicate(String),
    /// 頂上に篩の無い行き先の型（入れ子の篩を含む型の表示）。
    Type(String),
    /// 述語が名前で示せない値（引数のスロット・名前の無い局所）を読む。
    Hidden,
}

/// 表示する前提。描けた事実と、描けなかった事実の数を分けて持つ。
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct KnownFacts {
    pub shown: Vec<String>,
    pub hidden: usize,
}

/// `ProofOutcome` の外にある、義務の側の材料（求める条件・自己の名前・既知の事実）。
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct RefineCondition {
    pub required: RequiredCondition,
    /// 反例の自己（番号 0）を示す名前。求める条件の述語の束縛子と同じにする。
    pub binder: String,
    /// 関数型の中の葉で、自己より外の値の番号 `Bound(k)`（`k ≧ 1`）を示す引数の名前。
    /// `bounds[k - 1]` が `Bound(k)` の名前である（内側の引数が先）。
    pub bounds: Vec<String>,
    /// `None` は葉の前提を得られなかった場合か、判定の前に断った場合。
    pub facts: Option<KnownFacts>,
}

/// E0474 の注記を付ける。`outcome` は判定の結果を持つ箇所だけが渡す。判定の前に
/// 断った場合は、前提を表示できないという注記も、反例や候補不足の注記も付けない
/// （設計書 02-10「Refinement decision diagnostics」）。修正案は行き先の位置が分かる呼び出し側で付ける。
pub(crate) fn refine_failure(
    builder: crate::diag::DiagBuilder,
    outcome: Option<&crate::proof::outcome::ProofOutcome>,
    site: &RefineSite,
    names: &crate::types::TyNames<'_>,
    condition: Option<&RefineCondition>,
) -> crate::diag::DiagBuilder {
    use crate::proof::outcome::Decision;
    let mut builder = builder;
    if let Some(condition) =
        condition.filter(|_| !matches!(site.position, RefinePosition::Contravariant(_)))
    {
        builder = match &condition.required {
            RequiredCondition::Predicate(predicate) => builder
                .arg("predicate", predicate.as_str())
                .note("required"),
            RequiredCondition::Type(ty) => builder.arg("ty", ty.as_str()).note("required_type"),
            RequiredCondition::Hidden => builder.note("required_hidden"),
        };
    }
    // 比べる向きが反対の位置では、条件を求めるのは元の値の側の型である
    // （設計書 02-05「Diagnostic codes for refinement checking」）。
    let flipped = matches!(site.position, RefinePosition::Contravariant(_));
    if let Some(condition) = condition.filter(|_| flipped) {
        builder = match &condition.required {
            RequiredCondition::Predicate(predicate) => builder
                .arg("predicate", predicate.as_str())
                .note("required_flipped"),
            RequiredCondition::Type(ty) => builder.arg("ty", ty.as_str()).note("required_type"),
            RequiredCondition::Hidden => builder.note("required_flipped_hidden"),
        };
    }
    builder = match position_text(&site.position, names) {
        PositionText::RequiredBy(text) => builder.arg("position", text).note("position"),
        PositionText::Because(text) => builder.arg("because", text).note("because"),
    };
    if let Some(facts) = condition.and_then(|condition| condition.facts.as_ref()) {
        builder = builder.arg("facts", known_facts(facts)).note("known");
    } else if outcome.is_some() {
        builder = builder.note("known_unavailable");
    }
    let Some(outcome) = outcome else {
        return builder;
    };
    match &outcome.decision {
        Decision::Refuted(counterexample) => {
            let binder = condition.map_or("_", |condition| condition.binder.as_str());
            let bounds = condition.map_or(&[][..], |condition| condition.bounds.as_slice());
            builder = builder
                .arg(
                    "assignments",
                    assignments(&counterexample.assignment, binder, bounds, names),
                )
                .note("counterexample");
        }
        // 実現できなかった候補は反例と呼ばず、候補の鍵と値も示さない。理由の語だけを
        // 添える（設計書 01-12「Surface checking and acceptance with refinements」）。
        Decision::Unproved(candidate) => {
            builder = builder
                .arg("reason", candidate.reason.text())
                .note("unproved");
            // 値へ写せない形の鍵は、判定の手続きが扱えない形（未対応）である。候補の
            // 不足と分けて示す（設計書 02-10「Refinement decision diagnostics」）。
            if candidate.reason == crate::proof::outcome::UnrealizedReason::UnsupportedKey {
                builder = builder.note("unsupported");
            }
        }
        // 打ち切り（E0475・E0481）・受理・処理系の不具合はこの符号にならない。
        Decision::Unknown(_) | Decision::Proved { .. } | Decision::Rejected(_) => {}
    }
    builder
}

/// 型の位置の中の葉の E0474 を組み立てる。`refine_failure` の注記の後、行き先の位置の
/// 注記の直後に、外側から順に型の位置の注記を置く。入れ子の位置を最外の位置で
/// 代えずに、通った位置を全て示す（設計書 02-05「Diagnostic codes for refinement checking」）。
pub(crate) fn refine_failure_in(
    builder: crate::diag::DiagBuilder,
    outcome: Option<&crate::proof::outcome::ProofOutcome>,
    site: &RefineSite,
    names: &crate::types::TyNames<'_>,
    condition: Option<&RefineCondition>,
    path: &[super::refine_check::TypeStep],
) -> crate::diag::Diagnostic {
    use super::refine_check::TypeStep;
    use crate::types::{Ty, TyCon, builtin::BuiltinTypeId, variance::Variance};
    let mut builder = refine_failure(builder, outcome, site, names, condition);
    if outcome.is_some() {
        // 値全体にかける検査では型引数を変えられない。要素として取り出せる位置だけ
        // 別の案内を示す（設計書 02-10「Refinement decision diagnostics」）。
        builder = match path {
            [] => builder.help("check").help("annotate"),
            [
                TypeStep::TypeArgument {
                    container: Ty::Con(TyCon::Builtin(BuiltinTypeId::LIST), ..),
                    index: 0,
                    variance: Variance::Covariant,
                },
            ] => builder.help("check_elements"),
            _ => builder,
        };
    }
    let mut diagnostic = builder.build();
    // 求める条件の注記（条件を渡したときだけ一つ）と位置の注記（常に一つ）の後に置く。
    let at = usize::from(condition.is_some())
        .saturating_add(1)
        .min(diagnostic.notes.len());
    let steps = path_notes(path, names);
    diagnostic.notes.splice(at..at, steps);
    diagnostic
}

/// 構造の分解が断った義務の注記（E0401・E0454）。行き先の位置、外側から順の型の
/// 位置、断った比較の種類を、E0474 と同じ語で示す（設計書 02-05「Diagnostic codes for refinement
/// checking」）。
pub(crate) fn mismatch_notes(
    site: &RefineSite,
    path: &[super::refine_check::TypeStep],
    point: &super::refine_check::MismatchPoint,
    names: &crate::types::TyNames<'_>,
) -> Vec<String> {
    use super::refine_check::MismatchPoint as M;
    let mut notes = vec![position_note(&site.position, names)];
    notes.extend(path_notes(path, names));
    let last = match point {
        M::Invariant {
            container, index, ..
        } => Some(position_note(
            &RefinePosition::Invariant {
                ty: container.show(names),
                index: index.map(|index| index.saturating_add(1)),
            },
            names,
        )),
        M::Effects { missing } => Some(position_note(
            &RefinePosition::EffectRow {
                effect: show_effects(missing, names),
            },
            names,
        )),
        M::Failure { .. } => Some(position_note(
            &RefinePosition::Annotation(super::infer::ReasonKind::FailureType),
            names,
        )),
        M::RangeIndex { container } => Some(refine_extra(
            "range_index",
            &[("container", container.show(names))],
        )),
        M::Shape | M::Names => None,
    };
    notes.extend(last);
    notes
}

/// 型の位置の段を数えて、比べる向きが反対かを返す（反対の段が奇数個）。
pub(crate) fn path_is_flipped(path: &[super::refine_check::TypeStep]) -> bool {
    use super::refine_check::TypeStep as S;
    use crate::types::variance::Variance;
    let opposite = path
        .iter()
        .filter(|step| match step {
            S::Parameter { .. } => true,
            S::TypeArgument { variance, .. } => *variance == Variance::Contravariant,
            S::Result => false,
        })
        .count();
    opposite % 2 == 1
}

/// 型の位置の各段の注記。外側が先。
fn path_notes(
    path: &[super::refine_check::TypeStep],
    names: &crate::types::TyNames<'_>,
) -> Vec<String> {
    use super::refine_check::TypeStep as S;
    use crate::types::variance::Variance;
    path.iter()
        .map(|step| match step {
            S::Parameter { name } => refine_extra("in_parameter", &[("name", name.clone())]),
            S::Result => refine_extra("in_result", &[]),
            S::TypeArgument {
                container,
                index,
                variance,
            } => {
                let args = [
                    ("index", index.saturating_add(1).to_string()),
                    ("container", container.show(names)),
                ];
                // 鍵は呼び出しごとに字面で書く。全ての鍵が表にあることを、lib の試験が
                // この関数の字面から列挙して確かめる。
                if *variance == Variance::Contravariant {
                    refine_extra("in_type_argument_opposite", &args)
                } else {
                    refine_extra("in_type_argument", &args)
                }
            }
        })
        .collect()
}

/// 行き先の位置の注記を、E0474 の `position`・`because` の型板で一つの文にする。
fn position_note(position: &RefinePosition, names: &crate::types::TyNames<'_>) -> String {
    match position_text(position, names) {
        PositionText::RequiredBy(text) => refine_extra("position", &[("position", text)]),
        PositionText::Because(text) => text,
    }
}

/// E0474 の表の注記の型板を埋める。型の位置の語は E0474 の表に一度だけ置き、
/// E0401・E0454 の注記も同じ型板から作る。
///
/// 鍵が表に無ければ鍵の名前が文になるので、呼び出しは鍵を字面で書き、全ての鍵が
/// E0474 の表にあることを lib の試験（`refine_note_keys_are_in_the_tables`）が確かめる。
fn refine_extra(key: &str, args: &[(&'static str, String)]) -> String {
    let info = crate::diag::DiagCode::E0474.info();
    let template = info
        .extras
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map_or(key, |(_, template)| *template);
    crate::diag::codes::fill_template(template, args)
}

/// 効果の集合を関数型の `uses` の後と同じ書式で示す。表示の関数を一つに保つため、
/// 効果だけを持つ関数型を描いて `uses` の後を取り出す。
fn show_effects(effects: &crate::types::EffectSet, names: &crate::types::TyNames<'_>) -> String {
    use crate::types::{FnTy, Ty, TyCon};
    let function = |effects: crate::types::EffectSet| {
        Ty::Fn(Box::new(FnTy {
            param_names: Vec::new(),
            params: Vec::new(),
            ret: Ty::Con(
                TyCon::Builtin(crate::types::builtin::BuiltinTypeId::UNIT),
                Vec::new(),
                crate::types::builtin::RangeIndex::TOP,
            ),
            effects,
        }))
        .show(names)
    };
    let bare = function(crate::types::EffectSet::empty());
    let full = function(effects.clone());
    full.strip_prefix(bare.as_str())
        .and_then(|rest| rest.strip_prefix(USES_SEPARATOR))
        .map_or(full.clone(), str::to_owned)
}

/// 関数型の表示で効果の並びの前に置く語（`types` の表示と同じ）。
const USES_SEPARATOR: &str = " uses ";

/// 判定の手続きを打ち切った拒否（E0475・E0481）を組み立てる。
///
/// steps の超過と係数の表現外は符号を分ける。上限を上げれば結果が変わりうるのは
/// steps の超過だけなので、上限を上げる修正案と `@proofSteps` の補助の位置は
/// E0475 にだけ付ける（設計書 02-05「Diagnostic codes for refinement checking」）。どちらにも使用数・
/// 上限・出どころ・計上の版の四項目を示し、上限が葉の問い合わせ一つあたりである
/// ことを同じ「proof query」の語で示す（02-05「Decision limits and steps accounting」）。
/// 証明書の内部の番号は報告が持たないので出ない。
///
/// `attribute_allowed` は、義務を持つ本体の宣言に `@proofSteps` を書けるかを表す。
/// 定数などの書けない宣言には、構文の誤りになる修正案を付けず、その宣言では上限を
/// 指定できないことを注記で示す（設計書 02-05「Decision limits and steps accounting」）。
pub(crate) fn proof_cut_off(
    span: crate::base::Span,
    reason: crate::proof::outcome::UnknownReason,
    report: &crate::proof::outcome::ProofReport<'_>,
    attribute_allowed: bool,
) -> crate::diag::DiagBuilder {
    use crate::diag::{DiagBuilder, DiagCode};
    use crate::proof::outcome::UnknownReason;
    let code = match reason {
        UnknownReason::StepsExhausted => DiagCode::E0475,
        UnknownReason::CoefficientRepresentation => DiagCode::E0481,
    };
    let builder = DiagBuilder::new(code)
        .primary(span)
        .arg("used", report.used.to_string())
        .arg("limit", report.limit.to_string())
        .arg("source", report.source.text())
        .arg("version", report.version);
    match reason {
        UnknownReason::StepsExhausted => {
            let mut builder = builder.note("steps").note("per_query");
            if let crate::proof::query::LimitSource::Function(attribute) = report.source {
                builder = builder.secondary(attribute, "function_limit");
            }
            if !attribute_allowed {
                return builder.note("no_attribute").help("annotate").help("split");
            }
            builder.help("annotate").help("split").help("raise_limit")
        }
        UnknownReason::CoefficientRepresentation => builder
            .note("representation")
            .note("steps")
            .help("split")
            .help("constants"),
    }
}

/// 位置の示し方。名前で示す位置は `required by …` の句、理由の種類で示す位置は
/// 型の不一致（E0401）と同じ文にする。
enum PositionText {
    RequiredBy(String),
    Because(String),
}

fn position_text(position: &RefinePosition, names: &crate::types::TyNames<'_>) -> PositionText {
    match position {
        RefinePosition::Contravariant(inner) => position_text(inner, names),
        RefinePosition::Invariant {
            ty,
            index: Some(index),
        } => PositionText::RequiredBy(format!(
            "type argument {index} of `{ty}`, which must be equal"
        )),
        RefinePosition::Invariant { ty, index: None } => {
            PositionText::RequiredBy(format!("the type arguments of `{ty}`, which must be equal"))
        }
        RefinePosition::EffectRow { effect } => PositionText::RequiredBy(format!(
            "the effects of the function type, which must cover `{effect}`"
        )),
        RefinePosition::Argument { function, name } => {
            PositionText::RequiredBy(format!("argument `{name}` of `{function}`"))
        }
        RefinePosition::Result { function } => {
            PositionText::RequiredBy(format!("the result of `{function}`"))
        }
        RefinePosition::Field { record, field } => {
            PositionText::RequiredBy(format!("field `{field}` of `{record}`"))
        }
        RefinePosition::ConstructorArgument { constructor, index } => {
            PositionText::RequiredBy(format!("argument {index} of constructor `{constructor}`"))
        }
        RefinePosition::Annotation(kind) => reason_position(kind, names),
        RefinePosition::BlockExit => {
            PositionText::RequiredBy("the value leaving a `block`".to_owned())
        }
    }
}

/// 制約の理由の種類ごとの位置の文。型の不一致の理由の文（E0401 の `because_*`）が
/// ある種類はその文を使い、無い種類は位置の句を示す。全ての種類を挙げ、対応の無い
/// 種類を残さない。
fn reason_position(
    kind: &super::infer::ReasonKind,
    names: &crate::types::TyNames<'_>,
) -> PositionText {
    use super::infer::ReasonKind as K;
    // 鍵が表に無ければ鍵の名前が文になる。全ての鍵が E0401 の表にあることを lib の
    // 試験（`refine_note_keys_are_in_the_tables`）が確かめる。
    let because = |key: &str, args: &[(&'static str, String)]| {
        let info = crate::diag::DiagCode::E0401.info();
        let template = info
            .extras
            .iter()
            .find(|(candidate, _)| *candidate == key)
            .map_or(key, |(_, template)| *template);
        PositionText::Because(crate::diag::codes::fill_template(template, args))
    };
    let phrase = |text: &str| PositionText::RequiredBy(text.to_owned());
    match kind {
        K::CallArg { index } => because("because_call_arg", &[("index", index.to_string())]),
        K::ScopeResult => because("because_scope_result", &[]),
        K::IfCondition | K::MatchGuard => because("because_condition", &[]),
        K::IfBranches => because("because_if_branches", &[]),
        K::IfNoElse => because("because_if_no_else", &[]),
        K::MatchArms => because("because_match_arms", &[]),
        K::Pattern => because("because_pattern", &[]),
        K::Alternatives => because("because_alternatives", &[]),
        K::ListElement => because("because_list", &[]),
        K::ListSpread => because("because_spread", &[]),
        K::BindAnnotation => because("because_bind_annotation", &[]),
        K::ConstValue => because("because_const_annotation", &[]),
        K::Return => because("because_return", &[]),
        K::LambdaReturn => because("because_lambda_return", &[]),
        K::RecordBase => because("because_update", &[]),
        K::RecordField { field } => match names.bindings.get(*field) {
            // record 全体の篩の葉で、欄を読まないもの。
            Some(binding) if binding.kind == crate::resolve::BindingKind::Record => {
                PositionText::RequiredBy(format!("the refinement of record `{}`", binding.name))
            }
            Some(binding) => because("because_field", &[("field", binding.name.clone())]),
            None => because("because_field", &[("field", "_".to_owned())]),
        },
        K::Operands { op } => because(
            "because_operands",
            &[("op", operator_spelling(*op).to_owned())],
        ),
        K::Logic { op } => because(
            "because_logic",
            &[("op", operator_spelling(*op).to_owned())],
        ),
        K::Operator { op } => because(
            "because_int_operands",
            &[("op", operator_spelling(*op).to_owned())],
        ),
        K::Resume => because("because_resume", &[]),
        K::HandleBody | K::HandleClause => because("because_handle", &[]),
        K::Call => phrase("the result type of the call"),
        K::FnBody => phrase("the declared result type of the function"),
        K::LambdaUses | K::FnUses | K::CallEffect => phrase("the declared effects"),
        K::ExprStmt => phrase("an expression statement, which must have type `Unit`"),
        K::Interp => phrase("a string interpolation"),
        K::InterpFormat => phrase("a formatted string interpolation"),
        K::BuiltinParam { name } | K::ParamBound { name } => {
            PositionText::RequiredBy(format!("a constraint on a type parameter of `{name}`"))
        }
        K::ClassUse { .. } | K::ImplSuper { .. } => phrase("a type class constraint"),
        K::Try => phrase("the operand of `try`"),
        K::WithResource => phrase("the resource of `with`"),
        K::WithState => phrase("the release of the resource of `with`"),
        K::DieMessage => phrase("the message of `die`"),
        K::LazyBody => phrase("the body of `lazy`"),
        K::FailureType => phrase("the error type of `Failure.Fail`, which must be equal"),
    }
}

/// 浮動小数点数の単一値を表す関係だけを短く示す。左右の値が同じ分類に属するという
/// 連言を全て照合して、利用者が書いた別の条件を落とさない（設計書 02-10「Refinement decision diagnostics」）。
/// 元の篩では関係が一つの連言に、束縛の型を開いた前提では連言の葉の列になる。
pub(super) fn float_singleton(
    premises: &[crate::types::refine::Pred],
) -> Option<(crate::types::refine::Pred, &[crate::types::refine::Pred])> {
    use crate::proof::steps::{NoRecord, Phase, with_meter};
    use crate::types::refine::{Comparison, FloatWidth, Pred, Sort, Term};
    let (first, rest) = premises.split_first()?;
    let mut head = first;
    while let Pred::And(left, _) = head {
        head = left;
    }
    let Pred::Or(eq, _) = head else {
        return None;
    };
    let Pred::Compare {
        sort,
        op: Comparison::Eq,
        left,
        right,
    } = eq.as_ref()
    else {
        return None;
    };
    let (width, special) = match (sort, right) {
        (Sort::Float64, Term::Float64(bits)) => {
            let value = f64::from_bits(*bits);
            (FloatWidth::Binary64, float_singleton_class(value))
        }
        (Sort::Float32, Term::Float32(bits)) => {
            let value = f32::from_bits(*bits);
            (
                FloatWidth::Binary32,
                float_singleton_class(f64::from(value)),
            )
        }
        _ => return None,
    };
    let (relation, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
        crate::proof::builtin::field::field_relation(
            sort,
            &[],
            None,
            left,
            right,
            Phase::Normalize,
            meter,
        )
    });
    let relation = relation.ok()?;
    let mut conjuncts = Vec::new();
    crate::types::refine::extend_conjuncts(&mut conjuncts, &relation);
    let rest = if matches!(first, Pred::And(..)) {
        if *first != relation && *first != crate::types::refine::and_of_conjuncts(conjuncts) {
            return None;
        }
        rest
    } else {
        premises.strip_prefix(conjuncts.as_slice())?
    };
    // IEEE の等号は NaN と符号付きのゼロの分類を保存しないため、等号の代わりに分類を示す。
    let shown = if let Some(class) = special {
        Pred::FloatClass {
            width,
            class,
            value: left.clone(),
        }
    } else {
        eq.as_ref().clone()
    };
    Some((shown, rest))
}

fn float_singleton_class(value: f64) -> Option<crate::types::refine::FloatClass> {
    use crate::types::refine::FloatClass;
    if value.is_nan() {
        Some(FloatClass::Nan)
    } else if value == 0.0 {
        Some(if value.is_sign_negative() {
            FloatClass::NegativeZero
        } else {
            FloatClass::PositiveZero
        })
    } else {
        None
    }
}

/// 既知の事実の一覧。上限を超えた分と描けなかった分は数だけを示す。
fn known_facts(facts: &KnownFacts) -> String {
    let mut parts: Vec<String> = facts
        .shown
        .iter()
        .take(KNOWN_FACTS_LIMIT)
        .map(|fact| format!("`{fact}`"))
        .collect();
    let more = facts.shown.len().saturating_sub(KNOWN_FACTS_LIMIT);
    if more != 0 {
        parts.push(and_more(more));
    }
    if facts.hidden != 0 {
        parts.push(hidden_facts_phrase(facts.hidden));
    }
    if parts.is_empty() {
        NO_KNOWN_FACTS.to_owned()
    } else {
        parts.join(", ")
    }
}

/// 描けなかった事実（引数のスロットや名前の無い値を読む事実）の数の句。
pub(crate) fn hidden_facts_phrase(hidden: usize) -> String {
    format!("{hidden} that refer to call arguments or unnamed values")
}

/// 篩の義務の行き先の位置の句（E0474 の位置の注記に埋める句と同じ文）。コードの探索の検査
/// （`benitoite ide obligations`）が、判定の後に義務ごとに控える。
pub(crate) fn site_phrase(position: &RefinePosition, names: &crate::types::TyNames<'_>) -> String {
    match position_text(position, names) {
        PositionText::RequiredBy(text) | PositionText::Because(text) => text,
    }
}

/// 反例の割り当てを、名前と値の組の並びで返す。名前と値の描き方は E0474 の反例の注記と同じで、
/// 値一つを注記の全体の上限の内に描く。コードの探索の検査が、判定の後に義務ごとに控える。
pub(crate) fn counterexample_pairs(
    assignment: &[(crate::types::refine::TermVar, crate::types::refine::Term)],
    binder: &str,
    bounds: &[String],
    names: &crate::types::TyNames<'_>,
) -> Vec<(String, String)> {
    assignment
        .iter()
        .map(|(variable, value)| {
            (
                counterexample_name(variable, binder, bounds, names),
                counterexample_value(value, COUNTEREXAMPLE_BYTES, names),
            )
        })
        .collect()
}

/// 反例の割り当てを `name = value` の並びで示す。
///
/// 値は `Trait.Show` と同じ書式で描き、文字と文字列は Show の逃がしを使う（設計書
/// 03-06「Standard type classes (first release)」）。割り当ての全体を値の書き出しの
/// 上限の内に収める（設計書 06-04「Reporting results」）。長い値は Scope の失敗の Show と
/// 同じく、引用符と完成した逃がしを残して中身を縮め、印を置く（設計書 03-06
/// 「Scope」）。上限に収まらない後ろの変数は落とさず数で示す。値は判定の結果を
/// 参照で読んで描き、複製しないので、描く仕事は判定の steps に入らない（設計書
/// 01-12「Surface checking and acceptance with refinements」）。
fn assignments(
    assignment: &[(crate::types::refine::TermVar, crate::types::refine::Term)],
    binder: &str,
    bounds: &[String],
    names: &crate::types::TyNames<'_>,
) -> String {
    let mut out = String::new();
    let total = assignment.len();
    for (index, (variable, value)) in assignment.iter().enumerate() {
        let separator = if index == 0 { "" } else { LIST_SEPARATOR };
        let name = counterexample_name(variable, binder, bounds, names);
        // 後ろに変数が残るなら、数で示す句の余地を残す。
        let reserve = if index.saturating_add(1) < total {
            COUNTEREXAMPLE_MORE_RESERVE
        } else {
            0
        };
        let used = out
            .len()
            .saturating_add(separator.len())
            .saturating_add(name.len())
            .saturating_add(ASSIGN.len())
            .saturating_add(reserve);
        let budget = COUNTEREXAMPLE_BYTES.saturating_sub(used);
        if budget < COUNTEREXAMPLE_VALUE_MIN {
            out.push_str(separator);
            out.push_str(&and_more(total.saturating_sub(index)));
            break;
        }
        out.push_str(separator);
        out.push_str(&name);
        out.push_str(ASSIGN);
        out.push_str(&counterexample_value(value, budget, names));
    }
    out
}

/// 割り当ての名前と値の間の語。
const ASSIGN: &str = " = ";

/// 反例の変数の名前。自己は求める条件の束縛子、局所は束縛の名前、関数型の前の
/// 引数はその引数の名前で示す。`Bound(k)` は依存列の内側から数えた番号であり、
/// 引数の位置ではないので、番号を文に出さない（設計書 02-05「Structural decomposition of refinement obligations」）。
fn counterexample_name(
    variable: &crate::types::refine::TermVar,
    binder: &str,
    bounds: &[String],
    names: &crate::types::TyNames<'_>,
) -> String {
    use crate::types::refine::TermVar;
    match variable {
        TermVar::Bound(0) => binder.to_owned(),
        TermVar::Bound(depth) => usize::try_from(*depth)
            .ok()
            .and_then(|depth| depth.checked_sub(1))
            .and_then(|index| bounds.get(index))
            .filter(|name| !name.is_empty())
            .map_or_else(|| UNNAMED_PARAMETER.to_owned(), Clone::clone),
        TermVar::Local(id) => crate::types::show_local_name(*id, names)
            .unwrap_or(UNNAMED_LOCAL)
            .to_owned(),
        TermVar::ArgSlot { index, .. } => {
            format!("argument {} of the call", index.saturating_add(1))
        }
    }
}

/// 反例の値を `budget` バイト以内で描く。
///
/// 反例の実現の段が作る値（整数・文字・文字列・各 byte が 0 の bytes・空の列・
/// 対応・集合）は利用者が書ける式の形で示す。bytes は Show を持たないので、
/// 同じ値を作る `Bytes.fromList` の式で示す。実現の段が作らない形は型の表示と
/// 同じ書式で描いて切る。
fn counterexample_value(
    value: &crate::types::refine::Term,
    budget: usize,
    names: &crate::types::TyNames<'_>,
) -> String {
    use crate::types::refine::Term;
    match value {
        Term::Integer(value) => value.to_string(),
        Term::Character(value) => quoted(std::iter::once(*value), '\'', budget),
        Term::String(value) => quoted(value.chars(), '"', budget),
        Term::BytesValue(bytes) if bytes.is_empty() => EMPTY_BYTES.to_owned(),
        Term::BytesValue(bytes) => bounded_items(
            BYTES_OPEN,
            bytes.iter().map(|byte| format!("0x{byte:02x}u8")),
            BYTES_CLOSE,
            budget,
        ),
        Term::ListValue(items) if items.is_empty() => EMPTY_LIST.to_owned(),
        Term::MapValue { keys, values } if keys.is_empty() && values.is_empty() => {
            EMPTY_MAP.to_owned()
        }
        Term::SetValue(items) if items.is_empty() => EMPTY_SET.to_owned(),
        // 実現の段が作らない形と、空でない集まり。
        Term::Var(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::ListValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..)
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. } => {
            truncate_display(crate::types::show_refinement_term(value, names), budget)
        }
    }
}

/// 文字の並びを Show の逃がしで引用して描く。`budget` に収まらなければ、完成した
/// 逃がしの後で切って印を置き、引用符を閉じる。
///
/// 後ろに文字が残る間は印と閉じる引用符の余地を残して書くので、切ったときも全体が
/// `budget` の内に収まる（呼ぶ側は `COUNTEREXAMPLE_VALUE_MIN` 以上を渡す）。
fn quoted(chars: impl Iterator<Item = char>, quote: char, budget: usize) -> String {
    let mut out = String::new();
    out.push(quote);
    let mut escaped = String::new();
    let mut chars = chars.peekable();
    while let Some(c) = chars.next() {
        escaped.clear();
        crate::base::literal::escape_into(&mut escaped, c, quote);
        let mark = if chars.peek().is_some() {
            TRUNCATED.len()
        } else {
            0
        };
        let needed = out
            .len()
            .saturating_add(escaped.len())
            .saturating_add(mark)
            .saturating_add(quote.len_utf8());
        if needed > budget {
            out.push_str(TRUNCATED);
            break;
        }
        out.push_str(&escaped);
    }
    out.push(quote);
    out
}

/// 要素の並びを `open`・`close` で囲んで描く。`budget` に収まらなければ、要素の
/// 区切りの後に印を置いて閉じる。`quoted` と同じく、後ろに要素が残る間は印と閉じの
/// 余地を残して書く。
fn bounded_items(
    open: &str,
    items: impl Iterator<Item = String>,
    close: &str,
    budget: usize,
) -> String {
    let mut out = String::from(open);
    let mut items = items.peekable();
    let mut first = true;
    while let Some(item) = items.next() {
        let separator = if first { "" } else { LIST_SEPARATOR };
        let mark = if items.peek().is_some() {
            LIST_SEPARATOR.len().saturating_add(TRUNCATED.len())
        } else {
            0
        };
        let needed = out
            .len()
            .saturating_add(separator.len())
            .saturating_add(item.len())
            .saturating_add(mark)
            .saturating_add(close.len());
        if needed > budget {
            if !first {
                out.push_str(LIST_SEPARATOR);
            }
            out.push_str(TRUNCATED);
            break;
        }
        out.push_str(separator);
        out.push_str(&item);
        first = false;
    }
    out.push_str(close);
    out
}

/// 上限で示さなかった項目の数の句。
pub(super) fn and_more(count: usize) -> String {
    format!("and {count} more")
}

/// 表示を上限のバイト数で切り、切ったことを印で示す。文字の途中では切らない。
fn truncate_display(mut text: String, limit: usize) -> String {
    if text.len() <= limit {
        return text;
    }
    let mut end = limit.saturating_sub(TRUNCATED.len());
    while end != 0 && !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    text.truncate(end);
    text.push_str(TRUNCATED);
    text
}
