//! 葉の問い合わせと steps の上限（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 判定の手続きが読む入力を固定する。問い合わせは前提の並び・結論・値の変数の
//! sort を持ち、前提は並びの順に読む。問い合わせを作る仕事は判定の手続きの外に
//! あり、steps に数えない。数えるのは判定の入口の入力の走査である
//! （設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 上限は値と出どころの組で持つ。関数の指定は継承した値より優先し、0 の指定は
//! 構文解析が断るはずの値なので、ここでも受け付けない（設計書 01-12「Surface checking
//! and acceptance with refinements」）。

use crate::base::{BindingId, NodeId, Span};
use crate::types::refine::{FieldRef, Pred, Sort, SortCtx, SortError, Term, TermVar};
use std::collections::{BTreeMap, BTreeSet};

/// 葉の問い合わせ一つ（Lean の `LogicCertificate.result` の前提と結論）。
///
/// 前提は並びの順に読み、連言へ組み直してから検査する。`sorts` は問い合わせに
/// 現れる値の変数の sort であり、前提と結論の sort の検査に使う。
#[derive(Clone, PartialEq, Debug)]
pub struct LogicQuery {
    /// 前提の述語。並びの順に読む。
    pub premises: Vec<Pred>,
    /// 示す結論の述語。
    pub goal: Pred,
    /// 問い合わせに現れる値の変数の sort。
    pub sorts: VarSorts,
}

impl LogicQuery {
    /// 元の式に現れる整数射影の候補を、呼び出し側の構成子宣言と照合する。
    ///
    /// `declared` は所有者と構成子、欄の個数・位置、宣言した欄の整数 sort を
    /// 照合する。項の構造と選んだ項の sort は簡約時に検査する。
    #[doc(hidden)]
    pub fn check_integer_projection_declarations(
        &mut self,
        mut declared: impl FnMut(&FieldRef, usize) -> bool,
    ) {
        self.sorts.integer_projections.clear();
        let mut preds: Vec<_> = self.premises.iter().chain([&self.goal]).collect();
        let mut terms = Vec::new();
        while let Some(pred) = preds.pop() {
            match pred {
                Pred::And(left, right) | Pred::Or(left, right) => {
                    preds.push(right);
                    preds.push(left);
                }
                Pred::Not(argument) => preds.push(argument),
                Pred::Eq(left, right)
                | Pred::Le(left, right)
                | Pred::Lt(left, right)
                | Pred::ObsEq(_, left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Pred::True
                | Pred::False
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(_)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. } => {}
            }
        }
        while let Some(term) = terms.pop() {
            match term {
                Term::Add(left, right) => {
                    terms.push(right);
                    terms.push(left);
                }
                Term::Neg(argument) | Term::Scale(_, argument) => terms.push(argument),
                Term::Field(reference, receiver) => {
                    if let Some((count, selected)) =
                        super::projection::constructed_slot(reference, receiver)
                        && declared(reference, count)
                    {
                        self.sorts
                            .integer_projections
                            .insert(ProjectionField::new(reference, count));
                        terms.push(selected);
                    }
                }
                Term::Var(_)
                | Term::Integer(_)
                | Term::Character(_)
                | Term::Float64(_)
                | Term::Float32(_)
                | Term::Decimal { .. }
                | Term::Boolean(_)
                | Term::Unit
                | Term::String(_)
                | Term::ListValue(_)
                | Term::BytesValue(_)
                | Term::MapValue { .. }
                | Term::SetValue(_)
                | Term::DataValue { .. }
                | Term::TargetValue(_)
                | Term::Measure(..)
                | Term::App { .. } => {}
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct ProjectionField {
    owner: BindingId,
    constructor: BindingId,
    position: u32,
    count: usize,
}

impl ProjectionField {
    fn new(reference: &FieldRef, count: usize) -> Self {
        Self {
            owner: reference.owner,
            constructor: reference.constructor,
            position: reference.position,
            count,
        }
    }
}

/// 問い合わせに現れる値の変数の sort。
///
/// 三つの変数の形（型の中の束縛・本体の局所の束縛・呼び出しの引数）を一つの表で
/// 持ち、`SortCtx` として項の sort の検査に答える。同じ変数を違う sort で二度
/// 入れることは問い合わせを作った側の不具合なので、`insert` が断る。
///
/// 表の鍵の順序は `TermVar` の手書きの `Ord` を使う。これは問い合わせを作る側の
/// 仕事であり、探索の数える比較とは別で、steps に数えない（設計書 01-12「Surface
/// checking and acceptance with refinements」）。
///
/// sort を持たない値（型パラメータ・関数などの値）は `readable` に入れる。Lean の `Pred.Sorted`
/// は列・対応・集合・データの値の位置の中の変数に sort を求めず、参照できること
/// （`Ctx.Readable`）だけを求めるので、その位置からだけ参照できる（設計書 02-05
/// 「Connecting refinement obligations to decision」）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct VarSorts {
    entries: BTreeMap<TermVar, Sort>,
    readable: BTreeSet<TermVar>,
    integer_projections: BTreeSet<ProjectionField>,
}

impl VarSorts {
    /// 空の表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 変数の sort を入れる。同じ変数に違う sort を入れようとしたら断る。
    pub fn insert(&mut self, var: TermVar, sort: Sort) -> Result<(), QueryError> {
        if let Some(existing) = self.entries.get(&var)
            && *existing != sort
        {
            return Err(QueryError::ConflictingSort(var));
        }
        self.entries.insert(var, sort);
        Ok(())
    }

    /// sort を持たないが参照できる変数を入れる。sort の検査では、値の位置の中からの
    /// 参照だけを認め、sort を求める位置では従来どおり `UnboundVar` で断る。
    pub fn insert_readable(&mut self, var: TermVar) {
        self.readable.insert(var);
    }

    pub(super) fn has_integer_projections(&self) -> bool {
        !self.integer_projections.is_empty()
    }

    pub(super) fn approves_integer_projection(&self, reference: &FieldRef, count: usize) -> bool {
        self.integer_projections
            .contains(&ProjectionField::new(reference, count))
    }

    /// 変数の sort。入っていなければ `None`。
    pub fn get(&self, var: &TermVar) -> Option<Sort> {
        self.entries.get(var).cloned()
    }
}

impl SortCtx for VarSorts {
    fn bound(&self, index: u32) -> Option<Sort> {
        self.get(&TermVar::Bound(index))
    }

    fn local(&self, id: BindingId) -> Option<Sort> {
        self.get(&TermVar::Local(id))
    }

    fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> {
        self.get(&TermVar::ArgSlot { call, index })
    }

    fn readable(&self, var: &TermVar) -> bool {
        self.entries.contains_key(var) || self.readable.contains(var)
    }
}

/// 問い合わせを作る段の誤り。判定の手続きの結果ではなく、入口の入力の不具合である。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum QueryError {
    /// 前提か結論が sort の検査を通らない（問い合わせを作った側の不具合。Lean の
    /// `LeCertificate.check` の `Pred.Sorted` に当たる条件）。
    IllSorted(SortError),
    /// 同じ変数に違う sort を二度入れた。
    ConflictingSort(TermVar),
    /// 関数の `@proofSteps` が 0（構文解析が断るはずの値）。
    ZeroFunctionLimit,
    /// 文脈の型の篩に、自身以外の値の束縛の番号が残る。
    OpenContext,
}

/// 一つの条件あたりの steps の既定の上限。
///
/// 測定した入力では候補間に受理差がなく、実スクリプトの一問い合わせの最大使用数にも
/// 余裕があったため、100,000 steps を維持する（設計書 02-05「Decision limits and steps accounting」）。
/// この値を下げる変更は互換性の破壊として扱う。
pub const DEFAULT_PROOF_STEPS: u64 = 100_000;

/// steps の上限の出どころ。どの指定が効いたかを診断と JSON に出すために持つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LimitSource {
    /// 関数の `@proofSteps` の指定。元位置を持ち、値は `StepLimit::value` にある。
    Function(Span),
    /// コマンドラインの指定。
    CommandLine,
    /// 入口のパッケージの指定。
    EntryPackage,
    /// 依存のパッケージの指定。
    DependencyPackage,
    /// 既定値。
    Default,
}

impl LimitSource {
    /// 人向けの短い英語の説明。関数の指定の元位置は `Function` の欄が持つ。
    pub fn text(self) -> &'static str {
        super::text::limit_source(self)
    }
}

/// 一つの条件あたりの steps の上限と、その出どころ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StepLimit {
    /// 上限の値。
    pub value: u64,
    /// 上限の出どころ。
    pub source: LimitSource,
}

impl StepLimit {
    /// 既定の上限。値は `DEFAULT_PROOF_STEPS`、出どころは `Default`。
    pub fn default_limit() -> Self {
        Self {
            value: DEFAULT_PROOF_STEPS,
            source: LimitSource::Default,
        }
    }

    /// 関数の指定（値と元位置）があればそれを優先する（設計書 01-12「Surface checking
    /// and acceptance with refinements」）。0 は `QueryError::ZeroFunctionLimit`。
    ///
    /// この関数は渡された指定だけを見る。関数ごとの指定の引き当ては、型検査の側の
    /// 写しが `ProofSteps` の値と元位置を渡して行う。指定の無い関数は、継承した
    /// 上限をそのまま使う。
    pub fn for_function(
        function: Option<(u64, Span)>,
        inherited: StepLimit,
    ) -> Result<StepLimit, QueryError> {
        match function {
            None => Ok(inherited),
            Some((0, _)) => Err(QueryError::ZeroFunctionLimit),
            Some((value, span)) => Ok(StepLimit {
                value,
                source: LimitSource::Function(span),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    // 三つの変数の形への sort の答えと、関数の上限の上書きを確かめる。テストの
    // 失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::{BytePos, FileId};
    use crate::typeck::refine_query::function_limit;
    use crate::typeck::{ProofSteps, TypeckOutput};

    /// 試験に使うソース上の位置。
    fn span() -> Span {
        Span {
            file: FileId(0),
            start: BytePos(10),
            end: BytePos(12),
        }
    }

    /// 三つの変数の形の全てに sort を入れ、`SortCtx` の入口が同じ答えを返し、
    /// `get` も同じ答えを返すことを確かめる。表に無い変数は `None` である。
    #[test]
    fn var_sorts_answer_all_three_variable_forms() {
        let mut sorts = VarSorts::new();
        assert!(sorts.insert(TermVar::Bound(1), Sort::Integer).is_ok());
        assert!(
            sorts
                .insert(TermVar::Local(BindingId(7)), Sort::String)
                .is_ok()
        );
        assert!(
            sorts
                .insert(
                    TermVar::ArgSlot {
                        call: NodeId(3),
                        index: 2,
                    },
                    Sort::Boolean,
                )
                .is_ok()
        );

        assert_eq!(sorts.bound(1), Some(Sort::Integer));
        assert_eq!(
            sorts.local(BindingId(7)),
            Some(Sort::String),
            "本体の局所の束縛は local から引く"
        );
        assert_eq!(
            sorts.arg_slot(NodeId(3), 2),
            Some(Sort::Boolean),
            "呼び出しの引数は arg_slot から引く"
        );

        assert_eq!(sorts.get(&TermVar::Bound(1)), Some(Sort::Integer));
        assert_eq!(sorts.get(&TermVar::Local(BindingId(7))), Some(Sort::String));
        assert_eq!(
            sorts.get(&TermVar::ArgSlot {
                call: NodeId(3),
                index: 2,
            }),
            Some(Sort::Boolean)
        );

        assert_eq!(sorts.bound(0), None);
        assert_eq!(sorts.local(BindingId(7)), Some(Sort::String));
        assert_eq!(sorts.local(BindingId(8)), None);
        assert_eq!(sorts.arg_slot(NodeId(3), 1), None);
        assert_eq!(sorts.arg_slot(NodeId(4), 2), None);

        // 別の変数の形は同じ番号でも別の変数である。
        assert_eq!(
            sorts.insert(TermVar::Bound(1), Sort::String),
            Err(QueryError::ConflictingSort(TermVar::Bound(1)))
        );
        assert_eq!(sorts.bound(1), Some(Sort::Integer));
        // 同じ sort の入れ直しは答えを変えない。
        assert!(sorts.insert(TermVar::Bound(1), Sort::Integer).is_ok());
        assert_eq!(sorts.bound(1), Some(Sort::Integer));
    }

    /// 関数の指定が継承した上限より優先され、指定が無ければ継承した値がそのまま
    /// 残り、0 の指定は断られることを確かめる。
    #[test]
    fn function_limit_overrides_inherited() {
        let inherited = StepLimit {
            value: 1_000,
            source: LimitSource::CommandLine,
        };
        let specified = LimitSource::Function(span());

        let overridden = StepLimit::for_function(Some((25, span())), inherited).unwrap();
        assert_eq!(
            overridden,
            StepLimit {
                value: 25,
                source: specified,
            }
        );

        let untouched = StepLimit::for_function(None, inherited).unwrap();
        assert_eq!(untouched, inherited);

        assert_eq!(
            StepLimit::for_function(Some((0, span())), inherited),
            Err(QueryError::ZeroFunctionLimit)
        );

        // 既定の上限も、指定が無ければそのまま継承される。
        let default = StepLimit::default_limit();
        assert_eq!(
            StepLimit::for_function(None, default).unwrap(),
            StepLimit {
                value: DEFAULT_PROOF_STEPS,
                source: LimitSource::Default,
            }
        );

        // 型検査の出力の `ProofSteps` の表から、宣言の束縛を鍵にして引く行。
        // 型検査の側の写しが、指定の値と元位置だけを `StepLimit::for_function` へ
        // 渡すことを確かめる（設計書 01-12「Surface checking and acceptance with refinements」）。
        let def = BindingId(11);
        let mut output = TypeckOutput::default();
        output.proof_steps.insert(
            def,
            ProofSteps {
                value: 25,
                span: span(),
            },
        );
        assert_eq!(
            function_limit(&output.proof_steps, def, inherited).unwrap(),
            StepLimit {
                value: 25,
                source: LimitSource::Function(span()),
            }
        );
        let no_attribute = BindingId(12);
        assert_eq!(
            function_limit(&output.proof_steps, no_attribute, inherited).unwrap(),
            inherited,
            "指定の無い関数は継承した上限と出どころを保つ"
        );
        assert_eq!(
            function_limit(&output.proof_steps, no_attribute, default).unwrap(),
            default,
            "継承した上限が既定でも、出どころを既定のまま保つ"
        );
        let zero = BindingId(13);
        output.proof_steps.insert(
            zero,
            ProofSteps {
                value: 0,
                span: span(),
            },
        );
        assert_eq!(
            function_limit(&output.proof_steps, zero, inherited),
            Err(QueryError::ZeroFunctionLimit),
            "0 の指定は既定値へ落とさない"
        );
    }
}
