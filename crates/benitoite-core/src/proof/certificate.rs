//! 証明書と反証の平らな配列（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `Linear`・`LinearStep`・`EqualityMode`・`EqProof`・`Refutation`・
//! `PreparedLeaf`・`Certificate` に一対一に対応する型を置く。`BuiltinLemma` は
//! Rust が出力して検査する 21 構成子に一対一に対応する。Lean の内部生成に使う
//! `valueBindingRefl`・`valueSlotTransfer` は出力しない
//! （設計書 01-12「Closed predicate evaluation and capture」）。
//! 証明書は証明書・反証・等号の三つの配列に節を平らに持ち、木に限る。子の番号は
//! 親の番号より小さく、各節は親から一度だけ参照され、根から全ての節に届き、
//! 配列をまたぐ参照は相手の配列の範囲内にある。木に限るのは、同じ節の成功を別の
//! 文脈で使い回す誤りを証明書の段で断つためである（設計書 01-12「Core calculus formalization with
//! refinements」）。
//!
//! 節を足す関数は節の生成を `create` で予約し、参照を `Operation::Edge` で数える。
//! 外から節の列を受ける `from_parts` と `set_root` は、節を `Operation::Node`、
//! 参照を `Operation::Edge` として `Phase::Input` で数えながら検査する。節ごとの
//! 印の配列は、確保の前に節の総数の分の `Operation::Element` を数える
//! （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。

use super::steps::{ActionSink, Cleanup, Operation, Phase, ProofStop, StepMeter};
use crate::proof::regex::RegexStateTree;
use crate::types::refine::{ConName, ErasedTy, FieldRef, Pred, Sort, Term};

/// 反証の節の番号。反証の配列の添字であり、別の配列の番号とは区別する。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RefIx(pub u32);

/// 証明書の節の番号。証明書の配列の添字であり、別の配列の番号とは区別する。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CertIx(pub u32);

/// 等号の証拠の節の番号。等号の配列の添字であり、別の配列の番号とは区別する。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct EqIx(pub u32);

/// 係数の列と定数を持つ線形式。Lean の `Linear` と同じく `Σ cᵢ·鍵ᵢ ≦ bound` を表す。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Linear {
    /// 鍵の表の順の係数。
    pub coefficients: Vec<i128>,
    /// 上端。
    pub bound: i128,
}

/// 線形の導出の一段。Lean の `LinearStep` と同じ 2 構成子を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LinearStep {
    /// 先行する線形の事実の非負結合。
    Combine {
        /// 事実の番号と非負の乗数。
        terms: Vec<(u32, i128)>,
        /// 期待する結果。
        expected: Linear,
    },
    /// 一つの事実を正の除数で丸める。
    Round {
        /// 元の事実の番号。
        source: u32,
        /// 正の除数。
        divisor: i128,
        /// 期待する結果。
        expected: Linear,
    },
}

/// 等号の意味。Lean の `EqualityMode` と同じ 2 構成子を持つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EqualityMode {
    /// 構造の一致。
    Structural,
    /// 整数への射影の一致。
    Integer,
}

/// 等号の証拠の節。Lean の `EqProof` と同じ 9 構成子を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EqNode {
    /// 反射。
    Refl,
    /// 左右の入れ替え。
    Symm(EqIx),
    /// 中央の項を経由する推移。
    Trans {
        /// 中央の項。
        middle: Term,
        /// 左の証拠。
        left: EqIx,
        /// 右の証拠。
        right: EqIx,
    },
    /// 両辺の和。
    Add(EqIx, EqIx),
    /// 両辺の負号。
    Neg(EqIx),
    /// 両辺の整数倍。
    Scale(i128, EqIx),
    /// 前提の等号。
    Hyp(u32),
    /// 欄の射影の等号。
    Field(EqIx),
    /// measure の等号。
    Measure(EqIx),
}

/// 登録済みの論理補題。Rust が出力して検査する 21 構成子を持つ。
/// Lean の内部生成に使う `valueBindingRefl`・`valueSlotTransfer` は出力しない
/// （設計書 01-12「Closed predicate evaluation and capture」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BuiltinLemma {
    /// 閉じた述語。
    Closed,
    /// 長さは負でない。
    LengthNonnegative,
    /// measure は負でない。
    MeasureNonnegative,
    /// 異なる真偽値。
    BooleanApart,
    /// 比較の補元。
    CompareComplement,
    /// 文字の集合の包含。
    CharactersSubset,
    /// 異なる構成子。
    ConstructorApart,
    /// 同じ観測。
    SameObservation,
    /// 数値の順序。
    ScalarOrder,
    /// 文字の符号位置の範囲。
    CharacterCodeRange,
    /// 文字の比較。
    CharacterCompare,
    /// 浮動小数点数の比較の分類。
    FloatCompareClass,
    /// 欄の値の関係。
    FieldAtom {
        /// 欄の値の sort。
        sort: Sort,
        /// 関係を結ぶ構成子の名前の列。
        constructors: Vec<ConName>,
    },
    /// 測度の関係。
    Measured,
    /// 要素を並べたリストの値の長さは要素の位置の数である（Lean の `listValueLength`）。
    ListValueLength,
    /// `dataEq` の反射性。
    DataEqRefl,
    /// 参照した `dataEq` の事実の列で、葉の述語の左辺から右辺までをつなぐ鎖。
    DataEqChain,
    /// 同じ閉じた深い見方を持つ二項の `dataEq`。
    DataEqClosed,
    /// `dataEq` の下での欄の合同。
    DataEqFieldCongr {
        /// 欄の射影。
        reference: FieldRef,
        /// 関係を結ぶ構成子の名前の列。
        constructors: Vec<ConName>,
    },
    /// 構成子の値の欄の射影。
    DataEqConstructedField {
        /// 欄の射影。
        reference: FieldRef,
        /// 関係を結ぶ構成子の名前の列。
        constructors: Vec<ConName>,
    },
    /// 0 でない定数の除数による整数の商と余りの関係。
    DivMod,
    /// 部分リストの長さが区間の幅に等しい。
    ListSliceLength,
    /// 部分リストの要素が元のリストの要素と要素の sort の関係を持つ。
    ListAtSlice {
        /// 要素の sort。
        sort: Sort,
        /// 関係を結ぶ構成子の名前の列。
        constructors: Vec<ConName>,
        /// 要素が data のときの data の名前と消した型引数。
        result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
    },
    /// 全体の部分リストが元のリストと観測の構造で等しい。
    ListSliceWhole,
    /// 正規表現の正負のパターンに同時に一致する文字列が無いことの証人。
    RegexUnsat {
        /// 正のパターンの文字列。
        pos: Vec<String>,
        /// 負のパターンの文字列。
        neg: Vec<String>,
        /// 到達する状態の証人。
        witness: Vec<RegexStateTree>,
    },
    /// 一致する文字列の長さの界。
    RegexLength {
        /// パターンの文字列。
        pattern: String,
    },
    /// 一致する文字列の文字の範囲。
    RegexChars {
        /// パターンの文字列。
        pattern: String,
        /// 許す文字の下限。
        lo: char,
        /// 許す文字の上限。
        hi: char,
    },
    /// 文字の範囲から UTF-8 のバイト数の界。
    CharactersBytes {
        /// 文字の下限。
        lo: char,
        /// 文字の上限。
        hi: char,
    },
    /// 一致が真ならパターンは正しい。
    RegexPatternOfMatch,
}

/// 検査に渡す葉。Lean の `PreparedLeaf` と同じ欄を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreparedLeaf {
    /// 葉の述語。
    pub predicate: Pred,
    /// 使う登録済みの論理補題。
    pub lemma: BuiltinLemma,
    /// 補題の引数。
    pub arguments: Vec<Term>,
    /// 参照する事実の番号。
    pub references: Vec<u32>,
}

/// 反証の節。Lean の `Refutation` と同じ 9 構成子を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RefutationNode {
    /// 待ちの先頭を読む。
    Consume(RefIx),
    /// 選言の待ちを左右に分ける。
    Cases(RefIx, RefIx),
    /// 線形の導出を足して続ける。
    Derive(LinearStep, RefIx),
    /// 線形の事実で閉じる。
    CloseLinear(u32),
    /// 符号の違う同じ原子で閉じる。
    CloseAtom {
        /// 正の原子の事実の番号。
        positive: u32,
        /// 負の原子の事実の番号。
        negative: u32,
    },
    /// 整数の分枝。
    Split {
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。
        cut: i128,
        /// 左の枝。
        left: RefIx,
        /// 右の枝。
        right: RefIx,
    },
    /// 待ちの先頭を捨てる。
    DiscardTodo(RefIx),
    /// 事実の一つを捨てる。
    DiscardFact(u32, RefIx),
    /// 登録済みの論理補題を足して続ける。
    Builtin(Box<PreparedLeaf>, RefIx),
}

/// 証明書の節。Lean の `Certificate` と同じ 7 構成子を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CertificateNode {
    /// 前提の一つを使う。
    Use(u32),
    /// 葉の問い合わせを閉じる。
    Leaf(Box<PreparedLeaf>),
    /// 等号で述語を書き換える。
    Substitute {
        /// 書き換える述語。値の束縛の番号 0 が穴である。
        predicate: Box<Pred>,
        /// 穴に入れる前の項。
        left: Box<Term>,
        /// 穴に入れる後の項。
        right: Box<Term>,
        /// 等号の証拠の節。
        eq: EqIx,
        /// 書き換えた述語の証明書の節。
        proof: CertIx,
        /// 等号の意味。
        mode: EqualityMode,
    },
    /// 連言の先頭を読む。
    Consume(CertIx),
    /// 選言を左右に分ける。
    Cases(CertIx, CertIx),
    /// 連言の先頭を捨てる。
    Discard(CertIx),
    /// 反証で閉じる。
    Refute(RefIx),
}

/// 証明書の不正の理由。
///
/// Lean の raw の検査器は理由を持たない `false` を返すので、この構成子は処理系だけの
/// 詳細である。受理と拒否の別は Lean と一致させる（設計書 01-12「Core calculus formalization with
/// refinements」）。`Internal` だけは Lean に対応する構成子が無く、処理系の内部の不具合を
/// 分類するために置く。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Malformation {
    /// 同じ配列の子の番号が親の番号以上である（循環と将来の節）。
    ForwardChild,
    /// 同じ節を二つの位置から参照している。
    SharedChild,
    /// 根から届かない節がある。
    UnreachableNode,
    /// 配列をまたぐ参照が相手の配列の範囲外である。
    CrossReferenceOutOfRange,
    /// 証明書の根が無いか、根の番号が証明書の配列の範囲外である。
    MissingRoot,
    /// 前提の番号が範囲外である。
    ReferenceOutOfRange,
    /// 事実の番号が範囲外である。
    FactOutOfRange,
    /// 鍵の番号が範囲外である。
    KeyOutOfRange,
    /// 事実の種類が規則に合わない。
    WrongFactKind,
    /// 待ちの形が規則に合わない。
    WrongTodoShape,
    /// 空の待ちを読もうとした。
    EmptyTodo,
    /// 係数の列の幅が鍵の数と違う。
    LengthMismatch,
    /// 結合の乗数が負である。
    NegativeMultiplier,
    /// 丸めの除数が正でない。
    NonPositiveDivisor,
    /// 丸めの結果が整除の規則に合わない。
    BadRounding,
    /// 導出の結果が期待と違う。
    ExpectedMismatch,
    /// 閉じる事実が矛盾でない。
    NotContradiction,
    /// 閉じる原子が同じでない。
    AtomMismatch,
    /// 述語を否定標準形にできなかった。
    NormalizeFailed,
    /// 葉の raw の検査が通らない。
    LeafRejected,
    /// 等号の証拠の raw の検査が通らない。
    EqProofRejected,
    /// 置換の位置が規則に合わない。
    RewritePosition,
    /// 使う前提の述語が結論の位置の述語と違う。
    UsePredicateMismatch,
    /// 証明書の結論が問い合わせの結論と違う。
    GoalMismatch,
    /// 探索・実現・入口の内部の不具合（Lean に無い。処理系の不具合の分類）。
    ///
    /// `ProofStop::Malformed` は、入口の節の数の溢れ、探索の枝の戻しの不一致、
    /// 実現の文字列の数え直しの不一致などの処理系の内部の不具合を表す。検査器の
    /// 拒否と同じ `Rejected` に置くのは、Lean の `classify` が `.stopped .malformed`
    /// を `.rejected` へ写すためである（設計書 01-12「Core calculus formalization with refinements」）。
    Internal,
}

/// 検査の失敗。理由による拒否と、計上による停止を区別する。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CheckFailure {
    /// 証明書が不正である。
    Malformed(Malformation),
    /// 計上が止まった。`ProofStop::Malformed` はここに入れない。
    Stopped(ProofStop),
}

/// 証明書・反証・等号の三つの配列と根を持つ証明書。木に限る。
///
/// 節の生成は `push_*` が行い、根は `set_root` が決める。`from_parts` は外から
/// 受けた節の列に同じ検査を当ててから根を決める。
#[derive(Clone, Debug, Default)]
pub struct CertificateTree {
    refutations: Vec<RefutationNode>,
    certificates: Vec<CertificateNode>,
    equalities: Vec<EqNode>,
    root: Option<CertIx>,
    /// `push_*` が作った節の予約の番号。一時の木を捨てるときに破棄する。
    ///
    /// 番号は証明書の中身ではないので、木の比較には使わない。
    reservations: Vec<u64>,
}

impl PartialEq for CertificateTree {
    /// 節と根が同じなら等しい。予約の番号は計上器の状態であり、証明書の中身では
    /// ないので比べない。
    fn eq(&self, other: &Self) -> bool {
        self.refutations == other.refutations
            && self.certificates == other.certificates
            && self.equalities == other.equalities
            && self.root == other.root
    }
}

impl Eq for CertificateTree {}

/// 同じ配列の中で子が親より前にあることを確かめる。
fn check_earlier_child(child: u32, parent: u32) -> Result<(), Malformation> {
    if child < parent {
        Ok(())
    } else {
        Err(Malformation::ForwardChild)
    }
}

/// 節を一度だけ参照することを、節ごとの印で確かめる。
///
/// 範囲外の番号は、配列をまたぐ参照の範囲外として拒否する。同じ配列の子は
/// 呼ぶ側が先に `check_earlier_child` で確かめる。
fn mark_referenced(seen: &mut [bool], index: u32) -> Result<(), Malformation> {
    let Ok(index) = usize::try_from(index) else {
        return Err(Malformation::CrossReferenceOutOfRange);
    };
    match seen.get_mut(index) {
        Some(slot) if *slot => Err(Malformation::SharedChild),
        Some(slot) => {
            *slot = true;
            Ok(())
        }
        None => Err(Malformation::CrossReferenceOutOfRange),
    }
}

/// 反証の節が参照する同じ配列の子。
fn refutation_children(node: &RefutationNode) -> (Option<RefIx>, Option<RefIx>) {
    match node {
        RefutationNode::Consume(next) => (Some(*next), None),
        RefutationNode::Cases(left, right) => (Some(*left), Some(*right)),
        RefutationNode::Derive(_, next) => (Some(*next), None),
        RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => (None, None),
        RefutationNode::Split { left, right, .. } => (Some(*left), Some(*right)),
        RefutationNode::DiscardTodo(next) => (Some(*next), None),
        RefutationNode::DiscardFact(_, next) => (Some(*next), None),
        RefutationNode::Builtin(_, next) => (Some(*next), None),
    }
}

/// 証明書の節が参照する子。同じ配列の証明書の子を二つまでと、配列をまたぐ反証と
/// 等号の子を返す。
fn certificate_children(
    node: &CertificateNode,
) -> (Option<CertIx>, Option<CertIx>, Option<RefIx>, Option<EqIx>) {
    match node {
        CertificateNode::Use(_) | CertificateNode::Leaf(_) => (None, None, None, None),
        CertificateNode::Substitute { eq, proof, .. } => (Some(*proof), None, None, Some(*eq)),
        CertificateNode::Consume(next) => (Some(*next), None, None, None),
        CertificateNode::Cases(left, right) => (Some(*left), Some(*right), None, None),
        CertificateNode::Discard(next) => (Some(*next), None, None, None),
        CertificateNode::Refute(reference) => (None, None, Some(*reference), None),
    }
}

/// 等号の節が参照する同じ配列の子。
fn equality_children(node: &EqNode) -> (Option<EqIx>, Option<EqIx>) {
    match node {
        EqNode::Refl | EqNode::Hyp(_) => (None, None),
        EqNode::Symm(proof) => (Some(*proof), None),
        EqNode::Trans { left, right, .. } => (Some(*left), Some(*right)),
        EqNode::Add(left, right) => (Some(*left), Some(*right)),
        EqNode::Neg(proof) => (Some(*proof), None),
        EqNode::Scale(_, proof) => (Some(*proof), None),
        EqNode::Field(proof) => (Some(*proof), None),
        EqNode::Measure(proof) => (Some(*proof), None),
    }
}

impl CertificateTree {
    /// 空の証明書。
    pub fn new() -> Self {
        Self::default()
    }

    /// 結果として残らない木を捨て、節ごとの予約を破棄する。
    ///
    /// 分枝の一時の木と組み立て前の中間の木は、結果として残らない。その節の予約を
    /// `with_meter` の終わりまで残すと、使わない予約が上限を占める。木を消費して
    /// 節ごとに破棄する（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
    pub(crate) fn discard_reservations<S: ActionSink>(
        self,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        for id in self.reservations {
            meter.destroy_reserved(id, Cleanup::StackEntry)?;
        }
        Ok(())
    }

    /// 反証の節を足し、その番号を返す。
    ///
    /// 子の番号が親の番号以上なら `ForwardChild`、配列をまたぐ参照が範囲外なら
    /// `CrossReferenceOutOfRange`、同じ節を一つの節から二度参照したら
    /// `SharedChild` で断る。節の生成は `create` で予約し、予約は `with_meter` の
    /// 終わりの一括の破棄で数える。根を決めた後の追加は `UnreachableNode` で断る。
    pub fn push_refutation<S: ActionSink>(
        &mut self,
        node: RefutationNode,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<RefIx, Malformation>, ProofStop> {
        let Ok(index) = u32::try_from(self.refutations.len()) else {
            return Err(ProofStop::Malformed);
        };
        if self.root.is_some() {
            return Ok(Err(Malformation::UnreachableNode));
        }
        let (first, second) = refutation_children(&node);
        if let (Some(left), Some(right)) = (first, second)
            && left == right
        {
            return Ok(Err(Malformation::SharedChild));
        }
        for child in [first, second].into_iter().flatten() {
            meter.work(Phase::Input, Operation::Edge)?;
            if let Err(malformation) = check_earlier_child(child.0, index) {
                return Ok(Err(malformation));
            }
        }
        let reservation = meter.create(Cleanup::StackEntry)?;
        self.reservations.push(reservation.id());
        self.refutations.push(node);
        Ok(Ok(RefIx(index)))
    }

    /// 証明書の節を足し、その番号を返す。
    ///
    /// 同じ配列の子は親より前でなければならず、配列をまたぐ反証と等号の子は相手の
    /// 配列の範囲内でなければならない。同じ節を一つの節から二度参照したら
    /// `SharedChild` で断る。別の節からの二度目の参照は、根を決めるときの全体の
    /// 検査で `SharedChild` になる。
    pub fn push_certificate<S: ActionSink>(
        &mut self,
        node: CertificateNode,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<CertIx, Malformation>, ProofStop> {
        let Ok(index) = u32::try_from(self.certificates.len()) else {
            return Err(ProofStop::Malformed);
        };
        if self.root.is_some() {
            return Ok(Err(Malformation::UnreachableNode));
        }
        let (first, second, reference, equality) = certificate_children(&node);
        if let (Some(left), Some(right)) = (first, second)
            && left == right
        {
            return Ok(Err(Malformation::SharedChild));
        }
        for child in [first, second].into_iter().flatten() {
            meter.work(Phase::Input, Operation::Edge)?;
            if let Err(malformation) = check_earlier_child(child.0, index) {
                return Ok(Err(malformation));
            }
        }
        if let Some(reference) = reference {
            meter.work(Phase::Input, Operation::Edge)?;
            let in_range = match usize::try_from(reference.0) {
                Ok(reference) => reference < self.refutations.len(),
                Err(_) => false,
            };
            if !in_range {
                return Ok(Err(Malformation::CrossReferenceOutOfRange));
            }
        }
        if let Some(equality) = equality {
            meter.work(Phase::Input, Operation::Edge)?;
            let in_range = match usize::try_from(equality.0) {
                Ok(equality) => equality < self.equalities.len(),
                Err(_) => false,
            };
            if !in_range {
                return Ok(Err(Malformation::CrossReferenceOutOfRange));
            }
        }
        let reservation = meter.create(Cleanup::StackEntry)?;
        self.reservations.push(reservation.id());
        self.certificates.push(node);
        Ok(Ok(CertIx(index)))
    }

    /// 等号の節を足し、その番号を返す。
    ///
    /// 子の番号が親の番号以上なら `ForwardChild`、同じ節を一つの節から二度参照したら
    /// `SharedChild` で断る。根を決めた後の追加は `UnreachableNode` で断る。
    pub fn push_equality<S: ActionSink>(
        &mut self,
        node: EqNode,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<EqIx, Malformation>, ProofStop> {
        let Ok(index) = u32::try_from(self.equalities.len()) else {
            return Err(ProofStop::Malformed);
        };
        if self.root.is_some() {
            return Ok(Err(Malformation::UnreachableNode));
        }
        let (first, second) = equality_children(&node);
        if let (Some(left), Some(right)) = (first, second)
            && left == right
        {
            return Ok(Err(Malformation::SharedChild));
        }
        for child in [first, second].into_iter().flatten() {
            meter.work(Phase::Input, Operation::Edge)?;
            if let Err(malformation) = check_earlier_child(child.0, index) {
                return Ok(Err(malformation));
            }
        }
        let reservation = meter.create(Cleanup::StackEntry)?;
        self.reservations.push(reservation.id());
        self.equalities.push(node);
        Ok(Ok(EqIx(index)))
    }

    /// 根を決め、届かない節が無いことを確かめる。
    ///
    /// 三つの配列の全ての節を `Phase::Input` で数えながら、子の番号・一度だけの
    /// 参照・配列をまたぐ範囲・根からの到達を検査する。失敗したときは根を変えない。
    pub fn set_root<S: ActionSink>(
        &mut self,
        root: CertIx,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<(), Malformation>, ProofStop> {
        match self.validate(root, meter)? {
            Ok(()) => {
                self.root = Some(root);
                Ok(Ok(()))
            }
            Err(malformation) => Ok(Err(malformation)),
        }
    }

    /// 根。決まっていなければ `None`。
    pub fn root(&self) -> Option<CertIx> {
        self.root
    }

    /// 反証の節を番号から引く。O(1) の読み出しなので計上しない。
    pub fn refutation(&self, ix: RefIx) -> Option<&RefutationNode> {
        let index = usize::try_from(ix.0).ok()?;
        self.refutations.get(index)
    }

    /// 証明書の節を番号から引く。O(1) の読み出しなので計上しない。
    pub fn certificate(&self, ix: CertIx) -> Option<&CertificateNode> {
        let index = usize::try_from(ix.0).ok()?;
        self.certificates.get(index)
    }

    /// 等号の節を番号から引く。O(1) の読み出しなので計上しない。
    pub fn equality(&self, ix: EqIx) -> Option<&EqNode> {
        let index = usize::try_from(ix.0).ok()?;
        self.equalities.get(index)
    }

    /// 外から受けた節の列に `push_*` と同じ木の規則を当てて、根を決めた証明書を返す。
    ///
    /// 反証・証明書・等号の順に全ての節を `Phase::Input` で数えながら検査し、
    /// 失敗したら節を返さずに理由を返す（節の列はそのまま捨てる）。
    pub fn from_parts<S: ActionSink>(
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        root: CertIx,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<Self, Malformation>, ProofStop> {
        let mut tree = Self {
            refutations,
            certificates,
            equalities,
            root: None,
            reservations: Vec::new(),
        };
        match tree.validate(root, meter)? {
            Ok(()) => {
                tree.root = Some(root);
                Ok(Ok(tree))
            }
            Err(malformation) => Ok(Err(malformation)),
        }
    }

    /// 節の総数。木なので展開の節の数と同じである。
    pub fn node_count(&self) -> u64 {
        let total = self
            .refutations
            .len()
            .saturating_add(self.certificates.len())
            .saturating_add(self.equalities.len());
        // 64 ビットの対象では `usize` は `u64` に収まる。収まらない対象でも、
        // 計上の上限を超える大きさなので飽和させる。
        u64::try_from(total).unwrap_or(u64::MAX)
    }

    /// 三つの配列の全ての節に木の規則を当てる。
    ///
    /// 同じ配列の子は親より前、配列をまたぐ参照は相手の配列の範囲内、各節は
    /// 一度だけ参照、根から全ての節に届くことを要求する。参照は全て子から親へ
    /// 向かうので、根以外の節が一度だけ参照されていれば、親を辿って根に着く。
    fn validate<S: ActionSink>(
        &self,
        root: CertIx,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Result<(), Malformation>, ProofStop> {
        if u32::try_from(self.refutations.len()).is_err()
            || u32::try_from(self.certificates.len()).is_err()
            || u32::try_from(self.equalities.len()).is_err()
        {
            return Err(ProofStop::Malformed);
        }
        // 節ごとの印の配列を、確保の前に節の総数の分だけ数える。上限が尽きたら
        // 確保しない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        let total = self
            .refutations
            .len()
            .saturating_add(self.certificates.len())
            .saturating_add(self.equalities.len());
        let total_count = u64::try_from(total).map_err(|_| ProofStop::Malformed)?;
        meter.work_many(Phase::Input, Operation::Element, total_count)?;
        let mut refutations_seen = vec![false; self.refutations.len()];
        let mut certificates_seen = vec![false; self.certificates.len()];
        let mut equalities_seen = vec![false; self.equalities.len()];

        for (position, node) in self.refutations.iter().enumerate() {
            meter.work(Phase::Input, Operation::Node)?;
            let Ok(parent) = u32::try_from(position) else {
                return Err(ProofStop::Malformed);
            };
            let (first, second) = refutation_children(node);
            for child in [first, second].into_iter().flatten() {
                meter.work(Phase::Input, Operation::Edge)?;
                if let Err(malformation) = check_earlier_child(child.0, parent) {
                    return Ok(Err(malformation));
                }
                if let Err(malformation) = mark_referenced(&mut refutations_seen, child.0) {
                    return Ok(Err(malformation));
                }
            }
        }

        for (position, node) in self.certificates.iter().enumerate() {
            meter.work(Phase::Input, Operation::Node)?;
            let Ok(parent) = u32::try_from(position) else {
                return Err(ProofStop::Malformed);
            };
            let (first, second, reference, equality) = certificate_children(node);
            for child in [first, second].into_iter().flatten() {
                meter.work(Phase::Input, Operation::Edge)?;
                if let Err(malformation) = check_earlier_child(child.0, parent) {
                    return Ok(Err(malformation));
                }
                if let Err(malformation) = mark_referenced(&mut certificates_seen, child.0) {
                    return Ok(Err(malformation));
                }
            }
            if let Some(reference) = reference {
                meter.work(Phase::Input, Operation::Edge)?;
                if let Err(malformation) = mark_referenced(&mut refutations_seen, reference.0) {
                    return Ok(Err(malformation));
                }
            }
            if let Some(equality) = equality {
                meter.work(Phase::Input, Operation::Edge)?;
                if let Err(malformation) = mark_referenced(&mut equalities_seen, equality.0) {
                    return Ok(Err(malformation));
                }
            }
        }

        for (position, node) in self.equalities.iter().enumerate() {
            meter.work(Phase::Input, Operation::Node)?;
            let Ok(parent) = u32::try_from(position) else {
                return Err(ProofStop::Malformed);
            };
            let (first, second) = equality_children(node);
            for child in [first, second].into_iter().flatten() {
                meter.work(Phase::Input, Operation::Edge)?;
                if let Err(malformation) = check_earlier_child(child.0, parent) {
                    return Ok(Err(malformation));
                }
                if let Err(malformation) = mark_referenced(&mut equalities_seen, child.0) {
                    return Ok(Err(malformation));
                }
            }
        }

        let Ok(root_index) = usize::try_from(root.0) else {
            return Ok(Err(Malformation::MissingRoot));
        };
        if root_index >= self.certificates.len() {
            return Ok(Err(Malformation::MissingRoot));
        }

        for referenced in &refutations_seen {
            meter.work(Phase::Input, Operation::Node)?;
            if !referenced {
                return Ok(Err(Malformation::UnreachableNode));
            }
        }
        for (position, referenced) in certificates_seen.iter().enumerate() {
            meter.work(Phase::Input, Operation::Node)?;
            let expected = position != root_index;
            if *referenced != expected {
                return Ok(Err(Malformation::UnreachableNode));
            }
        }
        for referenced in &equalities_seen {
            meter.work(Phase::Input, Operation::Node)?;
            if !referenced {
                return Ok(Err(Malformation::UnreachableNode));
            }
        }
        Ok(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    // 木の規則・構成子の数・長い鎖の破棄を確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::nnf::{NnfIx, NnfNode};
    use crate::proof::steps::{NoRecord, with_meter};

    /// 欄を持たない葉。木の規則の検査は葉の述語を読まない。
    fn closed_leaf() -> PreparedLeaf {
        PreparedLeaf {
            predicate: Pred::True,
            lemma: BuiltinLemma::Closed,
            arguments: Vec::new(),
            references: Vec::new(),
        }
    }

    /// 空の線形式。
    fn empty_linear() -> Linear {
        Linear {
            coefficients: Vec::new(),
            bound: 0,
        }
    }

    /// 等号で述語を書き換える節。木の規則の検査は述語の中身を読まない。
    fn substitute(proof: CertIx, eq: EqIx) -> CertificateNode {
        CertificateNode::Substitute {
            predicate: Box::new(Pred::True),
            left: Box::new(Term::Integer(0)),
            right: Box::new(Term::Integer(0)),
            eq,
            proof,
            mode: EqualityMode::Structural,
        }
    }

    /// 木の規則の一行。`lean` は比べる Lean の規則又は表の行である。
    struct TreeRow {
        name: &'static str,
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        root: CertIx,
        expected: Result<(), Malformation>,
        lean: &'static str,
    }

    /// 三つの配列の木の規則を、自分・後ろ・二度の参照・届かない節・配列をまたぐ
    /// 範囲外・根の範囲外の行で確かめる。期待は検査器の反例の表の第1節の行に合わせる。
    ///
    /// 表の外に、証明書と等号の後ろの参照（第1節の行 2 と同じ規則）と、三つの配列を
    /// またいで正しい木（受理の対照）を足した。比べる入口は `CertificateTree::from_parts`
    /// と、`push_*` で一節ずつ足して `set_root` する経路の二つであり、両方の受理・拒否が
    /// 一致することを確かめる。`push_*` が途中で断った行は、その時点の拒否を期待にする。
    /// 証明書の節は反証と等号を参照するので、二つ目の経路では反証・等号・証明書の順に
    /// 足す。
    #[test]
    fn tree_rules_reject_malformed_arrays() {
        let rows = vec![
            TreeRow {
                name: "refutation_self",
                refutations: vec![RefutationNode::Consume(RefIx(0))],
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行1（Refutation は帰納型で循環を表せない）",
            },
            TreeRow {
                name: "refutation_forward",
                refutations: vec![RefutationNode::Cases(RefIx(1), RefIx(0))],
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行2（将来の節）",
            },
            TreeRow {
                name: "certificate_self",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Consume(CertIx(0))],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行3（Certificate は帰納型）",
            },
            TreeRow {
                name: "certificate_forward",
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Cases(CertIx(0), CertIx(2)),
                ],
                equalities: Vec::new(),
                root: CertIx(1),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行2 と同じ規則（将来の節）",
            },
            TreeRow {
                name: "equality_self",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: vec![EqNode::Symm(EqIx(0))],
                root: CertIx(0),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行4（EqProof は帰納型）",
            },
            TreeRow {
                name: "equality_forward",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: vec![EqNode::Refl, EqNode::Add(EqIx(0), EqIx(2))],
                root: CertIx(0),
                expected: Err(Malformation::ForwardChild),
                lean: "反例の表 第1節 行2 と同じ規則（将来の節）",
            },
            TreeRow {
                name: "certificate_shared_child",
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Cases(CertIx(0), CertIx(0)),
                ],
                equalities: Vec::new(),
                root: CertIx(1),
                expected: Err(Malformation::SharedChild),
                lean: "反例の表 第1節 行5（同じ節を左右で使い回す）",
            },
            TreeRow {
                name: "equality_shared_child",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: vec![
                    EqNode::Refl,
                    EqNode::Trans {
                        middle: Term::Integer(0),
                        left: EqIx(0),
                        right: EqIx(0),
                    },
                ],
                root: CertIx(0),
                expected: Err(Malformation::SharedChild),
                lean: "反例の表 第1節 行6（等号の節の使い回し）",
            },
            TreeRow {
                name: "refutation_shared_child",
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Cases(RefIx(0), RefIx(0)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(1))],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::SharedChild),
                lean: "反例の表 第1節 行7（反証の節の使い回し）",
            },
            TreeRow {
                name: "certificate_unreachable",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: CertIx(1),
                expected: Err(Malformation::UnreachableNode),
                lean: "反例の表 第1節 行8（届かない節）",
            },
            TreeRow {
                name: "refutation_unreachable",
                refutations: vec![RefutationNode::CloseLinear(0)],
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::UnreachableNode),
                lean: "反例の表 第1節 行8 と同じ規則（反証の届かない節）",
            },
            TreeRow {
                name: "equality_unreachable",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: vec![EqNode::Refl],
                root: CertIx(0),
                expected: Err(Malformation::UnreachableNode),
                lean: "反例の表 第1節 行8 と同じ規則（等号の届かない節）",
            },
            TreeRow {
                name: "refutation_shared_across_arrays",
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                ],
                certificates: vec![
                    CertificateNode::Refute(RefIx(0)),
                    CertificateNode::Refute(RefIx(1)),
                    CertificateNode::Cases(CertIx(0), CertIx(1)),
                ],
                equalities: Vec::new(),
                root: CertIx(2),
                expected: Err(Malformation::SharedChild),
                lean: "反例の表 第1節 行11 と同じ規則（配列をまたいだ反証の節の使い回し）",
            },
            TreeRow {
                name: "refutation_cross_out_of_range",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Refute(RefIx(3))],
                equalities: Vec::new(),
                root: CertIx(0),
                expected: Err(Malformation::CrossReferenceOutOfRange),
                lean: "反例の表 第1節 行9（配列をまたぐ範囲外）",
            },
            TreeRow {
                name: "equality_cross_out_of_range",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), substitute(CertIx(0), EqIx(5))],
                equalities: Vec::new(),
                root: CertIx(1),
                expected: Err(Malformation::CrossReferenceOutOfRange),
                lean: "反例の表 第1節 行10（等号の配列をまたぐ範囲外）",
            },
            TreeRow {
                name: "equality_shared_across_certificates",
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Use(0),
                    substitute(CertIx(0), EqIx(0)),
                    substitute(CertIx(1), EqIx(0)),
                    CertificateNode::Cases(CertIx(2), CertIx(3)),
                ],
                equalities: vec![EqNode::Refl],
                root: CertIx(4),
                expected: Err(Malformation::SharedChild),
                lean: "反例の表 第1節 行11（配列をまたいだ同じ節の使い回し）",
            },
            TreeRow {
                name: "root_out_of_range",
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: CertIx(5),
                expected: Err(Malformation::MissingRoot),
                lean: "反例の表 第1節 行12（根の範囲外）",
            },
            TreeRow {
                name: "valid_tree",
                refutations: vec![RefutationNode::CloseLinear(0)],
                certificates: vec![
                    CertificateNode::Use(0),
                    substitute(CertIx(0), EqIx(0)),
                    CertificateNode::Refute(RefIx(0)),
                    CertificateNode::Cases(CertIx(1), CertIx(2)),
                ],
                equalities: vec![EqNode::Refl],
                root: CertIx(3),
                expected: Ok(()),
                lean: "受理の対照（三つの配列と配列をまたぐ参照が揃う木）",
            },
        ];

        for row in rows {
            let name = row.name;
            let root = row.root;
            let expected = row.expected;
            let node_count = u64::try_from(
                row.refutations.len() + row.certificates.len() + row.equalities.len(),
            )
            .unwrap();

            // 一つ目の入口: 外から受けた節の列を `from_parts` に通す。
            let (from_parts, usage, _log) = with_meter(100_000, NoRecord, |meter| {
                CertificateTree::from_parts(
                    row.refutations.clone(),
                    row.certificates.clone(),
                    row.equalities.clone(),
                    row.root,
                    meter,
                )
            });
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            let from_parts_outcome = match from_parts {
                Ok(Ok(tree)) => {
                    assert_eq!(tree.root(), Some(root), "{name}: 根");
                    assert_eq!(tree.node_count(), node_count, "{name}: 節の数");
                    Ok(())
                }
                Ok(Err(malformation)) => Err(malformation),
                Err(stop) => panic!("{name}: 計上が止まった: {stop:?}"),
            };
            assert_eq!(
                from_parts_outcome,
                expected,
                "{name}: from_parts の受理・拒否（{lean}）",
                lean = row.lean
            );

            // 二つ目の入口: `push_*` で一節ずつ足して `set_root` する。証明書の節は
            // 反証と等号を参照するので、反証・等号・証明書の順に足す。
            let (pushed, pushed_usage, _log) = with_meter(
                100_000,
                NoRecord,
                |meter| -> Result<Result<CertificateTree, Malformation>, ProofStop> {
                    let mut tree = CertificateTree::new();
                    for node in row.refutations.clone() {
                        match tree.push_refutation(node, meter)? {
                            Ok(_) => {}
                            Err(malformation) => return Ok(Err(malformation)),
                        }
                    }
                    for node in row.equalities.clone() {
                        match tree.push_equality(node, meter)? {
                            Ok(_) => {}
                            Err(malformation) => return Ok(Err(malformation)),
                        }
                    }
                    for node in row.certificates.clone() {
                        match tree.push_certificate(node, meter)? {
                            Ok(_) => {}
                            Err(malformation) => return Ok(Err(malformation)),
                        }
                    }
                    match tree.set_root(root, meter)? {
                        Ok(()) => Ok(Ok(tree)),
                        Err(malformation) => Ok(Err(malformation)),
                    }
                },
            );
            assert_eq!(pushed_usage.reserved, 0, "{name}: 終わりの予約数（push）");
            let pushed_outcome = match pushed {
                Ok(Ok(tree)) => {
                    assert_eq!(tree.root(), Some(root), "{name}: 根（push）");
                    assert_eq!(tree.node_count(), node_count, "{name}: 節の数（push）");
                    Ok(())
                }
                Ok(Err(malformation)) => Err(malformation),
                Err(stop) => panic!("{name}: 計上が止まった（push）: {stop:?}"),
            };
            assert_eq!(
                pushed_outcome,
                expected,
                "{name}: push の受理・拒否（{lean}）",
                lean = row.lean
            );
            assert_eq!(
                from_parts_outcome, pushed_outcome,
                "{name}: 二つの入口の受理・拒否の一致"
            );
        }
    }

    /// 証明書の節の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn certificate_node_rank(node: &CertificateNode) -> u32 {
        match node {
            CertificateNode::Use(_) => 0,
            CertificateNode::Leaf(_) => 1,
            CertificateNode::Substitute { .. } => 2,
            CertificateNode::Consume(_) => 3,
            CertificateNode::Cases(..) => 4,
            CertificateNode::Discard(_) => 5,
            CertificateNode::Refute(_) => 6,
        }
    }

    /// 反証の節の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn refutation_node_rank(node: &RefutationNode) -> u32 {
        match node {
            RefutationNode::Consume(_) => 0,
            RefutationNode::Cases(..) => 1,
            RefutationNode::Derive(..) => 2,
            RefutationNode::CloseLinear(_) => 3,
            RefutationNode::CloseAtom { .. } => 4,
            RefutationNode::Split { .. } => 5,
            RefutationNode::DiscardTodo(_) => 6,
            RefutationNode::DiscardFact(..) => 7,
            RefutationNode::Builtin(..) => 8,
        }
    }

    /// 線形の導出の一段の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn linear_step_rank(step: &LinearStep) -> u32 {
        match step {
            LinearStep::Combine { .. } => 0,
            LinearStep::Round { .. } => 1,
        }
    }

    /// 等号の節の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn eq_node_rank(node: &EqNode) -> u32 {
        match node {
            EqNode::Refl => 0,
            EqNode::Symm(_) => 1,
            EqNode::Trans { .. } => 2,
            EqNode::Add(..) => 3,
            EqNode::Neg(_) => 4,
            EqNode::Scale(..) => 5,
            EqNode::Hyp(_) => 6,
            EqNode::Field(_) => 7,
            EqNode::Measure(_) => 8,
        }
    }

    /// 登録済みの論理補題の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn builtin_lemma_rank(lemma: &BuiltinLemma) -> u32 {
        match lemma {
            BuiltinLemma::Closed => 0,
            BuiltinLemma::LengthNonnegative => 1,
            BuiltinLemma::MeasureNonnegative => 2,
            BuiltinLemma::BooleanApart => 3,
            BuiltinLemma::CompareComplement => 4,
            BuiltinLemma::CharactersSubset => 5,
            BuiltinLemma::ConstructorApart => 6,
            BuiltinLemma::SameObservation => 7,
            BuiltinLemma::ScalarOrder => 8,
            BuiltinLemma::CharacterCodeRange => 9,
            BuiltinLemma::CharacterCompare => 10,
            BuiltinLemma::FloatCompareClass => 11,
            BuiltinLemma::FieldAtom { .. } => 12,
            BuiltinLemma::Measured => 13,
            // Lean の宣言では `valueBindingRefl`・`valueSlotTransfer` の後の 16 番目である。
            // Rust はその二つを持たないので、番号は Rust の宣言の順で数える。
            BuiltinLemma::ListValueLength => 14,
            BuiltinLemma::DataEqRefl => 15,
            BuiltinLemma::DataEqChain => 16,
            BuiltinLemma::DataEqClosed => 17,
            BuiltinLemma::DataEqFieldCongr { .. } => 18,
            BuiltinLemma::DataEqConstructedField { .. } => 19,
            BuiltinLemma::DivMod => 20,
            BuiltinLemma::ListSliceLength => 21,
            BuiltinLemma::ListAtSlice { .. } => 22,
            BuiltinLemma::ListSliceWhole => 23,
            BuiltinLemma::RegexUnsat { .. } => 24,
            BuiltinLemma::RegexLength { .. } => 25,
            BuiltinLemma::RegexChars { .. } => 26,
            BuiltinLemma::CharactersBytes { .. } => 27,
            BuiltinLemma::RegexPatternOfMatch => 28,
        }
    }

    /// 否定標準形の節の構成子の番号。宣言の順に全ての構成子を列挙する。
    fn nnf_node_rank(node: &NnfNode) -> u32 {
        match node {
            NnfNode::Truth => 0,
            NnfNode::Falsity => 1,
            NnfNode::Linear(_) => 2,
            NnfNode::Literal { .. } => 3,
            NnfNode::And(..) => 4,
            NnfNode::Or(..) => 5,
        }
    }

    /// 標本の構成子の番号が 0 から `expected - 1` まで重複なく揃うことを確かめる。
    fn assert_ranks<T>(name: &str, expected: u32, values: &[T], rank: impl Fn(&T) -> u32) {
        assert_eq!(
            u32::try_from(values.len()).unwrap(),
            expected,
            "{name}: 標本の数が Lean の構成子の数と違う"
        );
        let mut ranks: Vec<u32> = values.iter().map(rank).collect();
        ranks.sort_unstable();
        let expected_ranks: Vec<u32> = (0..expected).collect();
        assert_eq!(ranks, expected_ranks, "{name}: 構成子の番号が揃わない");
    }

    /// Lean の構成子の数を、型ごとの `match` の列挙と標本の番号で確かめる。
    ///
    /// 比べる Lean の宣言は `LinearStep`・`EqProof`・`BuiltinLemma`・`Refutation`・
    /// `Certificate`・`NNF` である。構成子を足したら `match` の腕と標本を足す必要があり、
    /// 標本の数が増えればこの試験が落ちる。
    #[test]
    fn constructor_counts_match_lean() {
        let linear = empty_linear();
        assert_ranks(
            "CertificateNode",
            7,
            &[
                CertificateNode::Use(0),
                CertificateNode::Leaf(Box::new(closed_leaf())),
                substitute(CertIx(0), EqIx(0)),
                CertificateNode::Consume(CertIx(0)),
                CertificateNode::Cases(CertIx(0), CertIx(1)),
                CertificateNode::Discard(CertIx(0)),
                CertificateNode::Refute(RefIx(0)),
            ],
            certificate_node_rank,
        );
        assert_ranks(
            "RefutationNode",
            9,
            &[
                RefutationNode::Consume(RefIx(0)),
                RefutationNode::Cases(RefIx(0), RefIx(1)),
                RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: Vec::new(),
                        expected: linear.clone(),
                    },
                    RefIx(0),
                ),
                RefutationNode::CloseLinear(0),
                RefutationNode::CloseAtom {
                    positive: 0,
                    negative: 1,
                },
                RefutationNode::Split {
                    key: 0,
                    cut: 0,
                    left: RefIx(0),
                    right: RefIx(1),
                },
                RefutationNode::DiscardTodo(RefIx(0)),
                RefutationNode::DiscardFact(0, RefIx(0)),
                RefutationNode::Builtin(Box::new(closed_leaf()), RefIx(0)),
            ],
            refutation_node_rank,
        );
        assert_ranks(
            "LinearStep",
            2,
            &[
                LinearStep::Combine {
                    terms: Vec::new(),
                    expected: linear.clone(),
                },
                LinearStep::Round {
                    source: 0,
                    divisor: 1,
                    expected: linear.clone(),
                },
            ],
            linear_step_rank,
        );
        assert_ranks(
            "EqNode",
            9,
            &[
                EqNode::Refl,
                EqNode::Symm(EqIx(0)),
                EqNode::Trans {
                    middle: Term::Integer(0),
                    left: EqIx(0),
                    right: EqIx(1),
                },
                EqNode::Add(EqIx(0), EqIx(1)),
                EqNode::Neg(EqIx(0)),
                EqNode::Scale(0, EqIx(0)),
                EqNode::Hyp(0),
                EqNode::Field(EqIx(0)),
                EqNode::Measure(EqIx(0)),
            ],
            eq_node_rank,
        );
        assert_ranks(
            "BuiltinLemma",
            29,
            &[
                BuiltinLemma::Closed,
                BuiltinLemma::LengthNonnegative,
                BuiltinLemma::MeasureNonnegative,
                BuiltinLemma::BooleanApart,
                BuiltinLemma::CompareComplement,
                BuiltinLemma::CharactersSubset,
                BuiltinLemma::ConstructorApart,
                BuiltinLemma::SameObservation,
                BuiltinLemma::ScalarOrder,
                BuiltinLemma::CharacterCodeRange,
                BuiltinLemma::CharacterCompare,
                BuiltinLemma::FloatCompareClass,
                BuiltinLemma::FieldAtom {
                    sort: Sort::Integer,
                    constructors: Vec::new(),
                },
                BuiltinLemma::Measured,
                BuiltinLemma::ListValueLength,
                BuiltinLemma::DataEqRefl,
                BuiltinLemma::DataEqChain,
                BuiltinLemma::DataEqClosed,
                BuiltinLemma::DataEqFieldCongr {
                    reference: FieldRef {
                        owner: crate::base::BindingId(1),
                        constructor: crate::base::BindingId(2),
                        position: 0,
                        result: Sort::Integer,
                    },
                    constructors: Vec::new(),
                },
                BuiltinLemma::DataEqConstructedField {
                    reference: FieldRef {
                        owner: crate::base::BindingId(1),
                        constructor: crate::base::BindingId(2),
                        position: 0,
                        result: Sort::Integer,
                    },
                    constructors: Vec::new(),
                },
                BuiltinLemma::DivMod,
                BuiltinLemma::ListSliceLength,
                BuiltinLemma::ListAtSlice {
                    sort: Sort::Integer,
                    constructors: Vec::new(),
                    result_data: None,
                },
                BuiltinLemma::ListSliceWhole,
                BuiltinLemma::RegexUnsat {
                    pos: Vec::new(),
                    neg: Vec::new(),
                    witness: Vec::new(),
                },
                BuiltinLemma::RegexLength {
                    pattern: String::new(),
                },
                BuiltinLemma::RegexChars {
                    pattern: String::new(),
                    lo: 'a',
                    hi: 'z',
                },
                BuiltinLemma::CharactersBytes { lo: 'a', hi: 'z' },
                BuiltinLemma::RegexPatternOfMatch,
            ],
            builtin_lemma_rank,
        );
        assert_ranks(
            "NnfNode",
            6,
            &[
                NnfNode::Truth,
                NnfNode::Falsity,
                NnfNode::Linear(linear),
                NnfNode::Literal {
                    atom: Pred::True,
                    negative: false,
                },
                NnfNode::And(NnfIx(0), NnfIx(1)),
                NnfNode::Or(NnfIx(0), NnfIx(1)),
            ],
            nnf_node_rank,
        );
    }

    /// 長い `Consume` の鎖を組み立てて根を決め、破棄する。節は平らな配列にあり、
    /// 子を `Box` で持たないので、破棄は長さの分だけ反復して進む。
    ///
    /// gc-stress では鎖を 10,000 節にする。上限は `u64::MAX` で走らせ、使用数が
    /// 入力の節の数以上であることを確かめる（入口で止まった実行を成功としない）。
    #[test]
    #[ignore = "long: 1,000,000 節の Consume の鎖の組み立てと破棄"]
    fn long_chain_drops_without_recursion() {
        let length: u32 = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        let (tree, usage, _log) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            let mut previous: Option<CertIx> = None;
            for _ in 0..length {
                let node = match previous {
                    Some(previous) => CertificateNode::Consume(previous),
                    None => CertificateNode::Use(0),
                };
                let Ok(Ok(index)) = tree.push_certificate(node, meter) else {
                    panic!("正しい鎖の節を足せなかった");
                };
                previous = Some(index);
            }
            let Some(root) = previous else {
                panic!("空の鎖");
            };
            match tree.set_root(root, meter) {
                Ok(Ok(())) => {}
                Ok(Err(malformation)) => panic!("正しい鎖を拒否した: {malformation:?}"),
                Err(stop) => panic!("正しい鎖の検査で止まった: {stop:?}"),
            }
            tree
        });
        assert_eq!(tree.node_count(), u64::from(length), "節の数");
        assert_eq!(tree.root(), Some(CertIx(length - 1)), "根");
        assert!(
            usage.used >= u64::from(length),
            "使用数 {} が節の数 {} より少ない",
            usage.used,
            length
        );
        drop(tree);
    }
}
