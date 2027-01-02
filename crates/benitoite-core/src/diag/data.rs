//! 診断の機械向けの値（設計書 02-10「JSON format」）。
//!
//! 公開の診断の JSON の任意の欄 `data` に書く値である。比較の台本と試験が読む理由・定義名・
//! 先行順の番号・範囲の上限を、人向けの注記の文から読まずに済むよう、型の付いた値で持つ。
//! 文章の形式の描画は読まない。理由: 人向けの文に内部の語と番号を出さずに、機械の読み手へ
//! 同じ値を渡すためである。値の名前は JSON の値の字面であり、人向けの文ではないので、
//! この層に置く。判定の手続き（`proof`）にも型検査にも依存しない。

/// 診断に添える機械向けの値。符号ごとに形を決める。今は E0519 と E0601 が持つ。`Diagnostic` は
/// この値全体を一つの箱に置く（`Option<Box<DiagData>>`）ので、値の中では箱に置かない。値を持たない
/// 大多数の診断と、診断を値で返す再帰の枠を大きくしない（設計書 02-01「Function calls and the
/// language implementation stack」）。
#[derive(Clone, PartialEq, Debug)]
pub enum DiagData {
    /// E0519（Scope の必須の判定と範囲の被覆）の値。
    Scope(ScopeData),
    /// E0601（網羅しない `match`）の欠けた腕。
    MissingArms(MissingArmsData),
}

/// E0601 の欠けた腕（設計書 02-10「Suggestions」）。処理系は腕の本体を決められないので
/// 置き換えを付けず、読み手が本体を書いて一度の編集で腕を足せるよう、位置と書けるパターンを渡す。
#[derive(Clone, PartialEq, Debug)]
pub struct MissingArmsData {
    /// 腕を足す位置（長さ 0 の範囲）。`end match` の行の頭。一行の `match` では `end` の位置
    pub insert_at: crate::base::Span,
    /// 足す腕の行の頭に置く空白（最後の `case` の行の頭の空白）
    pub indent: String,
    /// 足す腕の行の終わりに置く改行（最後の `case` の行の改行。無ければ LF）
    pub line_ending: String,
    /// 足す腕の前に改行が要るか（`end` の前に同じ行の字句がある一行の `match`）
    pub new_line_before: bool,
    /// `match` の結果の型の表示（設計書 02-10「Displaying types」）。分からなければ `None`
    pub result_type: Option<String>,
    /// 今のモジュールで書けるパターン（足す順）
    pub patterns: Vec<String>,
    /// 全てのパターンを足せば網羅するか
    pub complete: bool,
}

/// 診断の範囲。閉じた範囲は構造を保ち、変数は宣言の名前で示す。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ScopeRange {
    /// 閉じた範囲。
    Fixed(crate::types::scope::expr::RangeExpr),
    /// 範囲変数。宣言名と同名の変数を区別する操作名を別々に持つ。
    Variable(crate::types::RangeVariableName),
}

impl ScopeRange {
    /// 人向けの文に埋める範囲の字面（設計書 02-10「Displaying types」）。
    pub fn suffix(&self) -> String {
        match self {
            Self::Fixed(range) => range.suffix(),
            Self::Variable(name) => format!("[{name}]"),
        }
    }
}

/// E0519 の定義名。機械の読み手が注記の文を分解せずに種類を区別できるようにする
/// （設計書 02-10「JSON format」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ScopeDefinition {
    /// 実装のメソッド以外の定義。
    Named(String),
    /// 実装のメソッド。実装を識別する内部の鍵は含めない。
    ImplementMethod(String),
}

impl ScopeDefinition {
    /// 利用者がソースで探せる定義名。主モジュールの先頭に点を付けない。
    pub fn name(&self) -> &str {
        match self {
            Self::Named(name) | Self::ImplementMethod(name) => name,
        }
    }
}

/// E0519 の機械向けの値。配列の `None` は範囲の並びが分からない場合に限り、Top は
/// 閉じた範囲の要素として持つ（設計書 02-10「JSON format」）。
#[derive(Clone, PartialEq, Debug)]
pub struct ScopeData {
    /// 拒否した判定の役割。
    pub role: ScopeRole,
    /// 拒否の理由。
    pub reason: ScopeReason,
    /// 拒否した呼び出しを囲む定義の名前。主モジュールの定義は先頭の点を付けない。
    /// Scope の規則の判定のほかは `None`。
    pub definition: Option<ScopeDefinition>,
    /// 表層の先行順の番号。番号付けが止まった定義と、Scope の規則の判定のほかは `None`。
    pub surface_preorder: Option<u64>,
    /// 契約（注釈）が求める範囲の並び。拡大は元と行き先の順。効果の被覆では周囲の同じ名前の
    /// 原子の範囲。分からない場合は `None`。
    pub required: Option<Vec<ScopeRange>>,
    /// 局所の規則が選んだ範囲の並び。効果の被覆では流入する原子の範囲。分からない場合は `None`。
    pub known: Option<Vec<ScopeRange>>,
    /// 覆われなかった効果の原子の表示。効果の被覆のほかは `None`。
    pub uncovered_atom: Option<String>,
    /// 選んだ範囲の出どころ。分からない場合は `None`。
    pub source: Option<ScopeSource>,
    /// 超えた解析の予算。超えていなければ空。
    pub budget: Vec<ScopeBudget>,
}

/// 拒否した判定の役割。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScopeRole {
    /// 検査（`Scope.checkPathIn` など）の必須の判定。
    Check,
    /// 射影（`Scope.pathInValue` など）の必須の判定。
    Projection,
    /// 明示の拡大（`Scope.widenPathIn` など）の必須の判定。
    Widen,
    /// 効果の被覆。
    Effect,
    /// 範囲付きの呼び出しの範囲の許容。
    Admission,
}

impl ScopeRole {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Projection => "projection",
            Self::Widen => "widen",
            Self::Effect => "effect",
            Self::Admission => "admission",
        }
    }
}

/// 拒否の理由（設計書 02-10「Internal representation of diagnostics」、01-12「Domain and covering of operation target ranges」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScopeReason {
    /// 既知の範囲を契約が覆わない。
    NotCovered,
    /// 同じ名前の閉じた原子が複数あり、どの一原子も覆わない。
    AtomicCoverOnly,
    /// 由来が分からず、全ての対象を求める。
    UnknownSource,
    /// 解析の予算を超え、全ての対象を求める。
    BudgetExceeded,
    /// 許容する範囲の引数を一つに決められない。
    UndeterminedRange,
}

impl ScopeReason {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::NotCovered => "notCovered",
            Self::AtomicCoverOnly => "atomicCoverOnly",
            Self::UnknownSource => "unknownSource",
            Self::BudgetExceeded => "budgetExceeded",
            Self::UndeterminedRange => "undeterminedRange",
        }
    }
}

/// 選んだ範囲の出どころ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScopeSource {
    /// 検査の条件のリテラル。
    LiteralConditions,
    /// 検査の条件が静的に分からない。
    UnknownConditions,
    /// 同じ成功値の局所の由来が無い。
    NoProvenance,
    /// 番号付けが止まり、全ての規則が全ての対象を求める。
    NumberingStopped,
    /// 局所の解析の最後の段が予算を超え、由来を忘れた。
    AnalysisBudget,
    /// 呼び出しか式から流れ込む効果。
    EffectFlow,
    /// 同じ定義の中の成功した検査。
    SuccessfulCheck,
}

impl ScopeSource {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::LiteralConditions => "literalConditions",
            Self::UnknownConditions => "unknownConditions",
            Self::NoProvenance => "noProvenance",
            Self::NumberingStopped => "numberingStopped",
            Self::AnalysisBudget => "analysisBudget",
            Self::EffectFlow => "effectFlow",
            Self::SuccessfulCheck => "successfulCheck",
        }
    }
}

/// 超えた予算一つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScopeBudget {
    pub analysis: BudgetAnalysis,
    pub resource: BudgetResource,
    pub scope: BudgetScope,
    pub limit: u64,
}

/// 予算を超えた解析。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BudgetAnalysis {
    /// `checkPathIn`・`checkRequestIn` の由来の解析。
    Legacy,
    /// At の成功値の解析。
    At,
    /// 番号付け（処理系だけの資源の上限）。
    Numbering,
}

impl BudgetAnalysis {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::At => "at",
            Self::Numbering => "numbering",
        }
    }
}

/// 超えた資源。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BudgetResource {
    /// 操作の回数。
    Operations,
    /// 保持する項目の数。
    Items,
    /// 番号付けのイベントの数。
    Events,
}

impl BudgetResource {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::Operations => "operations",
            Self::Items => "items",
            Self::Events => "events",
        }
    }
}

/// 上限の範囲。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BudgetScope {
    /// 一つの本体。
    Body,
    /// 囲む定義の中で、入れ子の本体を含む全体。
    Whole,
}

impl BudgetScope {
    /// JSON の値の字面。
    pub fn name(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Whole => "whole",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DiagData;

    // 診断の欄 `data` は、値の種類が増えてもポインタ一つの大きさ（64 ビットの機械で 8 バイト）に
    // 収まる。箱の niche で `None` を表すので、`Option` の判別の欄が付かない。
    #[test]
    fn the_data_field_of_a_diagnostic_is_one_pointer() {
        assert_eq!(
            std::mem::size_of::<Option<Box<DiagData>>>(),
            std::mem::size_of::<usize>()
        );
    }
}
